//! Public Rust binding identity, callable admission and expression-macro contracts.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::{self, Display};

use rustdoc_types::{
    Attribute, Crate, FunctionSignature, GenericArg, GenericArgs, GenericParamDef, Id, Item,
    ItemEnum, ItemKind, ItemSummary, Path, Type, TypeAlias, Use, Visibility,
};

use crate::binders::TypeParameter;
use crate::loans::Reference;

#[must_use]
pub fn is_doc_hidden(item: &Item) -> bool {
    item.attrs
        .iter()
        .any(|attr| matches!(attr, Attribute::Other(text) if text == "#[doc(hidden)]"))
}

#[must_use]
pub fn is_documented_public(item: &Item) -> bool {
    item.visibility == Visibility::Public && !is_doc_hidden(item)
}

/// Namespace paths do not consume the declaration name used by a value at the same path.
#[must_use]
pub fn is_module(item: &Item) -> bool {
    matches!(item.inner, ItemEnum::Module(_))
}

#[must_use]
pub fn prefers_public_path(current: &str, candidate: &str, separator: &str) -> bool {
    let rank = |path: &str| {
        (
            path.split(separator).any(|part| part == "prelude"),
            path.matches(separator).count(),
        )
    };
    (rank(candidate), candidate) < (rank(current), current)
}

/// One foreign binding targets the defining document's identity, not the facade spelling.
#[must_use]
pub fn external_target(document: &Crate, crate_id: u32, target: Id) -> Option<&ItemSummary> {
    document
        .paths
        .get(&target)
        .filter(|item| item.crate_id != crate_id)
}

#[must_use]
pub fn expands_descendants(import: &Use, target: &ItemSummary) -> bool {
    import.is_glob || target.kind == ItemKind::Module
}

/// Relocate only a complete Rust path prefix, never a sibling with the same initial text.
#[must_use]
pub fn reexport_path(
    owner_path: &str,
    canonical_prefix: &str,
    public_prefix: &str,
) -> Option<String> {
    if owner_path == canonical_prefix {
        Some(public_prefix.to_owned())
    } else {
        let suffix = owner_path
            .strip_prefix(canonical_prefix)?
            .strip_prefix("::")?;
        Some(format!("{public_prefix}::{suffix}"))
    }
}

pub fn alias_parameters(alias: &TypeAlias) -> impl Iterator<Item = Option<TypeParameter<'_>>> {
    alias
        .generics
        .params
        .iter()
        .map(TypeParameter::from_parameter)
}

pub struct AliasBinders<V> {
    pub bindings: BTreeMap<String, V>,
    pub parameters: Vec<String>,
    pub defaults: Vec<Option<V>>,
}

/// A default selects an omitted application slot; it does not substitute into the
/// declaration's template or override an explicit application argument.
pub fn bind_alias_declaration<V>(
    alias: &TypeAlias,
    mut generic: impl FnMut(&str) -> V,
    mut project_default: impl FnMut(&Type, &BTreeMap<String, V>) -> Option<V>,
) -> Option<AliasBinders<V>> {
    let mut bindings = BTreeMap::new();
    let mut names = Vec::with_capacity(alias.generics.params.len());
    let mut defaults = Vec::with_capacity(alias.generics.params.len());
    for parameter in alias_parameters(alias) {
        let parameter = parameter?;
        let default = match parameter.default {
            Some(default) => Some(project_default(default, &bindings)?),
            None => None,
        };
        bindings.insert(parameter.name.to_owned(), generic(parameter.name));
        names.push(parameter.name.to_owned());
        defaults.push(default);
    }
    Some(AliasBinders {
        bindings,
        parameters: names,
        defaults,
    })
}

/// Apply the document's type slots in order. Explicit arguments are evaluated
/// in the caller's scope; defaults can refer to already bound alias slots.
/// Applications without type slots keep the caller's scope untouched. An
/// owned scope can be reused when installing new bindings.
///
/// # Errors
/// Returns an error for a missing required slot or when the producer cannot
/// project the selected argument or default.
pub fn bind_alias_application<'bindings, 'native, V: Clone>(
    parameters: &[GenericParamDef],
    arguments: impl Iterator<Item = &'native Type>,
    mut bindings: Cow<'bindings, BTreeMap<String, V>>,
    mut project: impl FnMut(&Type, &BTreeMap<String, V>) -> Result<V, String>,
) -> Result<Cow<'bindings, BTreeMap<String, V>>, String> {
    let mut parameters = parameters
        .iter()
        .filter_map(TypeParameter::from_parameter)
        .peekable();
    let mut arguments = arguments.fuse();
    // Stage explicit arguments before any shadowing. Keep the common single
    // argument inline; do not allocate a staging buffer for zero or one.
    let mut explicit = std::iter::from_fn(|| {
        parameters.peek()?;
        let argument = arguments.next()?;
        let name = parameters.next()?.name;
        Some(project(argument, &bindings).map(|value| (name, value)))
    });
    if let Some((name, value)) = explicit.next().transpose()? {
        let rest = explicit.collect::<Result<Vec<_>, _>>()?;
        let bindings = bindings.to_mut();
        bindings.insert(name.to_owned(), value);
        bindings.extend(
            rest.into_iter()
                .map(|(name, value)| (name.to_owned(), value)),
        );
    }
    for parameter in parameters {
        let default = parameter.default.ok_or_else(|| {
            format!(
                "type alias parameter `{}` has no argument or default",
                parameter.name
            )
        })?;
        let value = project(default, &bindings)?;
        bindings.to_mut().insert(parameter.name.to_owned(), value);
    }
    Ok(bindings)
}

/// Follow aliases by document-local identity, not by the spelling `Result`.
/// The producer binds the application in its own type system.
///
/// # Errors
/// Returns an error for a recursive alias, an unavailable definition, or a
/// binding rejected by the producer.
pub fn expand_output_alias<'a, V>(
    mut output: &'a Type,
    index: &'a HashMap<Id, Item, impl std::hash::BuildHasher>,
    paths: &HashMap<Id, ItemSummary, impl std::hash::BuildHasher>,
    mut bindings: V,
    mut bind: impl FnMut(&Path, &TypeAlias, V) -> Result<V, String>,
) -> Result<(&'a Type, V), String> {
    let mut visited = BTreeSet::new();
    while let Type::ResolvedPath(path) = output {
        let Some(Item {
            inner: ItemEnum::TypeAlias(alias),
            ..
        }) = index.get(&path.id)
        else {
            if let Some(summary) = paths.get(&path.id)
                && summary.kind == ItemKind::TypeAlias
                && crate::standard::ReturnContainer::from_path(
                    summary.path.iter().map(String::as_str),
                )
                .is_none()
            {
                return Err(format!(
                    "output type alias `{}` has no available unambiguous definition in its defining Rustdoc document",
                    summary.path.join("::")
                ));
            }
            break;
        };
        if !visited.insert(path.id) {
            return Err("recursive Rust type alias in projected output".to_owned());
        }
        bindings = bind(path, alias, bindings)?;
        output = &alias.type_;
    }
    Ok((output, bindings))
}

/// The native conversion declaration, distinct from an inherent `from` member.
pub struct NativeFrom;

impl NativeFrom {
    pub const MEMBER: &str = "from";
    pub const TRAIT: &str = "::core::convert::From";

    /// Offer a use-site-checked fallback only for a closed nominal owner with
    /// no member already occupying the conversion name.
    #[must_use]
    pub fn offers_checked_fallback<'a>(
        closed_owner: bool,
        mut members: impl Iterator<Item = &'a str>,
    ) -> bool {
        closed_owner && !members.any(|name| name == Self::MEMBER)
    }

    /// Identify the source of a documented standard `From` implementation.
    #[must_use]
    pub fn argument<'a>(trait_: &'a Path, summary: &ItemSummary) -> Option<&'a Type> {
        if !summary
            .path
            .iter()
            .flat_map(|part| part.split("::"))
            .eq(["core", "convert", "From"])
        {
            return None;
        }
        let Some(GenericArgs::AngleBracketed { args, .. }) = trait_.args.as_deref() else {
            return None;
        };
        match args.as_slice() {
            [GenericArg::Type(source)] => Some(source),
            _ => None,
        }
    }
}

/// The call bridge can invoke a fixed signature regardless of its declared ABI.
/// Its fixed argument list cannot express an open native variadic tail.
///
/// # Errors
/// Returns an error for a C-variadic signature.
pub fn require_fixed_arity(signature: &FunctionSignature) -> Result<(), &'static str> {
    if signature.is_c_variadic {
        return Err("C-variadic functions are unavailable to Terrane");
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StaticInput {
    Ordinary,
    TextLiteral,
    UnsupportedReference,
}

impl StaticInput {
    pub fn classify<'a>(
        reference: Reference<'a>,
        alias: impl FnMut(&rustdoc_types::Path) -> Option<&'a Type>,
    ) -> Self {
        if !reference.loan.is_static() {
            Self::Ordinary
        } else if reference.is_shared_text_after_aliases(alias) {
            Self::TextLiteral
        } else {
            Self::UnsupportedReference
        }
    }
}

/// Rust decides the admitted token patterns, evaluation and result of an
/// expression macro. Its declaration does not describe an eager function.
#[derive(Clone, Copy)]
pub struct ExpressionMacro;

impl ExpressionMacro {
    #[must_use]
    pub fn declaration(item: &Item) -> Option<Self> {
        matches!(item.inner, ItemEnum::Macro(_)).then_some(Self)
    }

    #[must_use]
    pub fn reexport(document: &Crate, import: &Use) -> Option<Self> {
        let target = import.id.filter(|_| !import.is_glob)?;
        if document
            .index
            .get(&target)
            .and_then(Self::declaration)
            .is_some()
            || document
                .paths
                .get(&target)
                .is_some_and(|item| item.kind == ItemKind::Macro)
        {
            Some(Self)
        } else {
            None
        }
    }

    #[must_use]
    pub fn namespace(self, parent: &str) -> String {
        format!("{parent}/macros")
    }

    #[must_use]
    pub fn interface_gap(self) -> &'static str {
        "native expression macro expands expression tokens; its operands and result are not an ordinary callable signature"
    }

    /// Keep operand expressions inside the invocation so Rust expansion controls
    /// whether, when, and how often each expression is evaluated.
    #[must_use]
    pub fn invoke<'a>(self, path: &'a str, operands: &'a [String]) -> impl Display + 'a {
        fmt::from_fn(move |formatter| {
            write!(formatter, "{path}!(")?;
            if let Some((first, rest)) = operands.split_first() {
                formatter.write_str(first)?;
                for operand in rest {
                    write!(formatter, ", {operand}")?;
                }
            }
            formatter.write_str(")")
        })
    }

    /// Borrow the original place inside the expansion, never a converted copy.
    #[must_use]
    pub fn borrowed_operand(self, place: impl Display, mutable: bool) -> String {
        let qualifier = if mutable { "mut " } else { "" };
        format!("&{qualifier}{place}")
    }

    /// Nested expansions and intermediate native producers in a jointly proven
    /// graph must stay in that graph instead of requiring detached concrete types.
    #[must_use]
    pub fn forwards_native_tokens(
        self,
        nested_macro: bool,
        joint_graph: bool,
        native_producer: impl FnOnce() -> bool,
    ) -> bool {
        nested_macro || (joint_graph && native_producer())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_bind_explicit_in_caller_and_defaults_in_alias() {
        let generic = |name: &str| Type::Generic(name.to_owned());
        let parameter = |name: &str, default| GenericParamDef {
            name: name.to_owned(),
            kind: rustdoc_types::GenericParamDefKind::Type {
                bounds: Vec::new(),
                default,
                is_synthetic: false,
            },
        };
        let parameters = [
            parameter("T", None),
            parameter("U", None),
            parameter("V", Some(generic("T"))),
        ];
        let arguments = [Type::Primitive("bool".to_owned()), generic("T")];
        let caller = BTreeMap::from([("T".to_owned(), "i64")]);
        let project = |ty: &Type, scope: &BTreeMap<String, &'static str>| match ty {
            Type::Primitive(name) if name == "bool" => Ok("bool"),
            Type::Generic(name) => scope.get(name).copied().ok_or_else(|| name.clone()),
            _ => Err("unexpected alias argument".to_owned()),
        };
        let bindings = bind_alias_application(
            &parameters,
            arguments.iter(),
            Cow::Borrowed(&caller),
            project,
        )
        .unwrap();
        assert_eq!(
            (bindings["T"], bindings["U"], bindings["V"]),
            ("bool", "i64", "bool")
        );
        assert_eq!(caller["T"], "i64");
    }

    #[test]
    fn alias_without_type_slots_keeps_borrowed_scope() {
        let caller = BTreeMap::from([("T".to_owned(), 7)]);
        let lifetime = GenericParamDef {
            name: "'a".to_owned(),
            kind: rustdoc_types::GenericParamDefKind::Lifetime {
                outlives: Vec::new(),
            },
        };
        let bindings = bind_alias_application(
            &[lifetime],
            std::iter::empty(),
            Cow::Borrowed(&caller),
            |_, _| unreachable!("a lifetime does not bind a type slot"),
        )
        .unwrap();
        assert!(matches!(bindings, Cow::Borrowed(scope) if scope["T"] == 7));
    }
}
