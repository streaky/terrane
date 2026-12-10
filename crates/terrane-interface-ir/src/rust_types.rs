use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{
    self as rust, Abi, Attribute, GenericArg, GenericArgs, GenericBound, GenericParamDefKind,
    Generics, Id, ItemEnum, ItemKind, Path, TraitBoundModifier, Visibility, WherePredicate,
};
use terrane_ir_interop::callback::{self, Invocation, OwningCarrier};
use terrane_ir_interop::scalar::Primitive;
use terrane_ir_interop::standard::{ResultParts, StandardOwner, TypeArguments};

use crate::{Function, Generic, Param, Receiver, Type, valid_ident};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Native {
    Option,
    Result,
    Vec,
    String,
    Sized,
}

pub(crate) struct Converter<'a> {
    document: &'a rust::Crate,
    names: &'a BTreeMap<Id, String>,
    owner: Option<Id>,
    impl_generics: Option<&'a Generics>,
}

impl<'a> Converter<'a> {
    pub(crate) fn new(document: &'a rust::Crate, names: &'a BTreeMap<Id, String>) -> Self {
        Self {
            document,
            names,
            owner: None,
            impl_generics: None,
        }
    }

    pub(crate) fn with_owner(&self, owner: Id) -> Self {
        Self {
            owner: Some(owner),
            ..*self
        }
    }

    pub(crate) fn with_impl_generics(&self, generics: &'a Generics) -> Self {
        Self {
            impl_generics: Some(generics),
            ..*self
        }
    }

    pub(crate) fn function(
        &self,
        function: &rust::Function,
        in_owner: bool,
    ) -> Result<Function, String> {
        let header = &function.header;
        if header.is_unsafe {
            return Err("unsafe functions have no interface representation".to_owned());
        }
        if header.is_const {
            return Err("const functions have no interface representation".to_owned());
        }
        if function.sig.is_c_variadic || header.abi != Abi::Rust {
            return Err("non-Rust ABI or variadic function".to_owned());
        }

        let scope = Some(&function.generics);
        let generics = self.project_generics(&function.generics, true)?;
        let mut inputs = function.sig.inputs.as_slice();
        let mut loans = InputLoans::default();
        let mut receiver = if in_owner {
            Receiver::Static
        } else {
            Receiver::Free
        };
        if in_owner
            && let Some(((name, ty), rest)) = inputs.split_first()
            && name == "self"
        {
            inputs = rest;
            use terrane_ir_interop::receiver::{NativeReceiver, classify};
            receiver = match classify(ty, &self.document.paths) {
                Some(NativeReceiver::Consuming) => Receiver::Consuming,
                Some(NativeReceiver::Borrowed { lifetime, mutable }) => {
                    loans.record(lifetime, mutable, scope)?;
                    if mutable {
                        Receiver::Mutable
                    } else {
                        Receiver::Shared
                    }
                }
                Some(NativeReceiver::Boxed) => {
                    return Err("boxed self receiver has no interface representation".to_owned());
                }
                None => return Err("unsupported typed Rust receiver".to_owned()),
            };
        }

        let mut params = Vec::with_capacity(inputs.len());
        for (name, ty) in inputs {
            if name == "_" || !valid_ident(name) {
                return Err(format!(
                    "parameter `{name}` is not a representable binding name"
                ));
            }
            loans.direct = matches!(ty, rust::Type::BorrowedRef { .. });
            let ty = self.convert(ty, scope, &mut Borrows::Input(&mut loans))?;
            params.push(Param {
                name: name.clone(),
                ty,
            });
        }

        let mut output = function.sig.output.as_ref();
        let mut throws = None;
        if let Some(rust::Type::ResolvedPath(path)) = output
            && self.native(path) == Some(Native::Result)
        {
            let args = path_args(path.args.as_deref())?;
            let Some(ResultParts {
                success,
                error: Some(error),
            }) = TypeArguments::Exact(args).result_parts()
            else {
                return Err("Rust Result requires success and error type arguments".to_owned());
            };
            output = Some(success);
            throws = Some(self.convert(error, scope, &mut Borrows::Forbidden)?);
        }
        let result = match output {
            None => None,
            Some(ty) if is_unit(ty) => None,
            Some(ty) => Some(self.convert_result(ty, scope, loans.lender)?),
        };
        Ok(Function {
            receiver,
            generics,
            params,
            result,
            throws,
            is_async: header.is_async,
            body: None,
        })
    }

    fn convert_result<'r>(
        &self,
        ty: &'r rust::Type,
        scope: Option<&Generics>,
        lender: Option<Lender<'r>>,
    ) -> Result<Type, String> {
        if let rust::Type::Primitive(name) = ty {
            return named_primitive(name, |primitive| {
                primitive
                    .result_only_spelling()
                    .or_else(|| primitive.exact_spelling())
            });
        }
        // Option's owned payload is converted at the same boundary.
        // Do not propagate scalar adaptation into loans or arbitrary applications.
        if let rust::Type::ResolvedPath(path) = ty
            && let Ok([GenericArg::Type(inner)]) = path_args(path.args.as_deref())
            && let Some(spelling) = result_only_scalar(inner)
            && self.native(path) == Some(Native::Option)
        {
            return Ok(Type::Optional(Box::new(named(spelling))));
        }
        self.convert(ty, scope, &mut Borrows::Output(lender))
    }

    pub(crate) fn generics(&self, generics: &Generics) -> Result<Vec<Generic>, String> {
        self.project_generics(generics, false)
    }

    fn project_generics(
        &self,
        generics: &Generics,
        callable: bool,
    ) -> Result<Vec<Generic>, String> {
        let mut projected = Vec::new();
        for param in &generics.params {
            match &param.kind {
                GenericParamDefKind::Type {
                    bounds,
                    default: None,
                    is_synthetic: false,
                } => {
                    projected.push(Generic {
                        name: param.name.clone(),
                        bounds: self.project_bounds(bounds, Some(generics))?,
                    });
                }
                GenericParamDefKind::Lifetime { outlives } if callable && outlives.is_empty() => {}
                GenericParamDefKind::Lifetime { .. } => {
                    return Err(format!(
                        "unrepresentable lifetime parameter `{}`",
                        param.name
                    ));
                }
                GenericParamDefKind::Const { .. } => {
                    return Err(format!("unrepresentable const generic `{}`", param.name));
                }
                GenericParamDefKind::Type { bounds, .. } => {
                    if let Some(reason) = self.callback_bound_gap(bounds) {
                        return Err(reason);
                    }
                    return Err(format!(
                        "default or synthetic Rust generic `{}`",
                        param.name
                    ));
                }
            }
        }
        for predicate in &generics.where_predicates {
            match predicate {
                WherePredicate::BoundPredicate {
                    type_: rust::Type::Generic(name),
                    bounds,
                    generic_params,
                } if generic_params.is_empty() => {
                    let Some(param) = projected.iter_mut().find(|param| param.name == *name) else {
                        return Err(format!("where predicate on nonlocal generic `{name}`"));
                    };
                    for bound in self.project_bounds(bounds, Some(generics))? {
                        if !param.bounds.contains(&bound) {
                            param.bounds.push(bound);
                        }
                    }
                }
                _ => return Err("unrepresentable Rust where predicate".to_owned()),
            }
        }
        if let Some(param) = projected.iter().find(|param| param.bounds.len() > 1) {
            return Err(format!(
                "multiple bounds for `{}` have no lossless interface spelling",
                param.name
            ));
        }
        Ok(projected)
    }

    fn project_bounds(
        &self,
        bounds: &[GenericBound],
        scope: Option<&Generics>,
    ) -> Result<Vec<Type>, String> {
        if let Some(reason) = self.callback_bound_gap(bounds) {
            return Err(reason);
        }
        let mut projected = Vec::new();
        for bound in bounds {
            let GenericBound::TraitBound {
                trait_,
                generic_params,
                modifier: TraitBoundModifier::None,
            } = bound
            else {
                return Err("nonplain Rust trait bound cannot be represented".to_owned());
            };
            if !generic_params.is_empty() {
                return Err("higher-ranked Rust trait bound cannot be represented".to_owned());
            }
            // All admitted generic values are sized, as Rust type parameters are by default.
            if self.native(trait_) == Some(Native::Sized) && trait_.args.is_none() {
                continue;
            }
            let bound = self.resolved(trait_, scope, &mut Borrows::Forbidden)?;
            if !projected.contains(&bound) {
                projected.push(bound);
            }
        }
        Ok(projected)
    }

    fn call_trait(&self, path: &Path) -> Option<Invocation> {
        let summary = self.native_summary(path)?;
        if summary.kind != ItemKind::Trait {
            return None;
        }
        Invocation::from_path(summary.path.iter().map(String::as_str))
    }

    fn callback_bound_gap(&self, bounds: &[GenericBound]) -> Option<String> {
        let (_, _, invocation) = callback::first_bound(bounds, |path| self.call_trait(path))?;
        Some(format!(
            "Rust `{}` callback bound has no lossless interface representation",
            invocation.trait_name()
        ))
    }

    fn plain_alias_target(&self, path: &Path) -> Option<&'a rust::Type> {
        let ItemEnum::TypeAlias(alias) = &self.document.index.get(&path.id)?.inner else {
            return None;
        };
        (alias.generics.params.is_empty()
            && alias.generics.where_predicates.is_empty()
            && path_args(path.args.as_deref()).ok()?.is_empty())
        .then_some(&alias.type_)
    }

    // Diagnose callback carriers behind transparent, non-generic aliases without
    // promising general type alias projection or emitting a weaker signature.
    fn owning_callback_gap<'r>(&'r self, mut path: &'r Path) -> Option<String> {
        let mut aliases = BTreeSet::new();
        let mut optional = false;
        loop {
            if let Some(alias) = self.plain_alias_target(path) {
                let rust::Type::ResolvedPath(target) = alias else {
                    return None;
                };
                if !aliases.insert(path.id) {
                    return None;
                }
                path = target;
                continue;
            }
            let summary = self.native_summary(path)?;
            let segments = || summary.path.iter().map(String::as_str);
            let [GenericArg::Type(pointee)] = path_args(path.args.as_deref()).ok()? else {
                return None;
            };
            if summary.kind == ItemKind::Enum
                && StandardOwner::from_path(segments()) == Some(StandardOwner::Option)
                && let rust::Type::ResolvedPath(inner) = pointee
            {
                optional = true;
                path = inner;
                continue;
            }
            if summary.kind != ItemKind::Struct {
                return None;
            }
            let carrier = OwningCarrier::from_path(segments())?;
            let mut pointee = pointee;
            while let rust::Type::ResolvedPath(alias) = pointee {
                if !aliases.insert(alias.id) {
                    return None;
                }
                pointee = self.plain_alias_target(alias)?;
            }
            let rust::Type::DynTrait(dynamic) = pointee else {
                return None;
            };
            let (call_trait, invocation) = dynamic
                .traits
                .iter()
                .find_map(|poly| Some((&poly.trait_, self.call_trait(&poly.trait_)?)))?;
            if !carrier.permits(invocation) {
                return Some(format!(
                    "Rust `Arc<dyn {}>` callback requires an exclusive owning carrier",
                    invocation.trait_name()
                ));
            }
            let has_marker = |name| {
                dynamic.traits.iter().any(|poly| {
                    self.native_summary(&poly.trait_).is_some_and(|summary| {
                        summary.kind == ItemKind::Trait
                            && callback::is_marker_trait(
                                summary.path.iter().map(String::as_str),
                                name,
                            )
                    })
                })
            };
            let send = if has_marker("Send") { " + Send" } else { "" };
            let sync = if has_marker("Sync") { " + Sync" } else { "" };
            let optional = if optional { "optional " } else { "" };
            let loans = if callback::signature(call_trait)
                .is_some_and(|(inputs, _)| inputs.iter().any(callback::is_direct_borrow))
            {
                " with borrowed invocation inputs"
            } else {
                ""
            };
            return Some(format!(
                "Rust {optional}`{}<dyn {}{send}{sync}>` callback carrier{loans} has no lossless interface representation",
                carrier.name(),
                invocation.trait_name()
            ));
        }
    }

    fn convert<'r>(
        &self,
        ty: &'r rust::Type,
        scope: Option<&Generics>,
        borrows: &mut Borrows<'_, 'r>,
    ) -> Result<Type, String> {
        match ty {
            rust::Type::Generic(name) => Ok(Type::Named(name.clone())),
            rust::Type::Primitive(name) => named_primitive(name, Primitive::exact_spelling),
            rust::Type::ResolvedPath(path) => self.resolved(path, scope, borrows),
            rust::Type::BorrowedRef {
                lifetime,
                is_mutable,
                type_,
            } => {
                borrows.record(lifetime.as_deref(), *is_mutable, scope)?;
                let target = if !is_mutable
                    && matches!(type_.as_ref(), rust::Type::Primitive(name) if name == "str")
                {
                    named("string")
                } else {
                    self.convert(type_, scope, borrows)?
                };
                let target = Box::new(target);
                Ok(if *is_mutable {
                    Type::MutRef(target)
                } else {
                    Type::Ref(target)
                })
            }
            rust::Type::QualifiedPath {
                name,
                args,
                self_type,
                trait_,
            } => {
                if args.is_some() {
                    return Err(format!(
                        "generic associated type `{name}` cannot be represented"
                    ));
                }
                let (rust::Type::Generic(base), Some(trait_)) = (self_type.as_ref(), trait_) else {
                    return Err(format!(
                        "associated type `{name}` lacks a representable trait-bound base"
                    ));
                };
                if !self.association_matches(base, name, trait_, scope) {
                    return Err(format!(
                        "cannot preserve the defining trait of `{base}::{name}`"
                    ));
                }
                Ok(Type::Associated(Box::new(named(base)), name.clone()))
            }
            rust::Type::DynTrait(_) => Err("Rust trait objects cannot be represented".to_owned()),
            rust::Type::FunctionPointer(_) => {
                Err("Rust function pointers cannot be represented".to_owned())
            }
            rust::Type::Tuple(_) => {
                Err("Rust tuple or nested unit cannot be represented".to_owned())
            }
            rust::Type::Slice(_) => Err("Rust slices cannot be represented".to_owned()),
            rust::Type::Array { .. } => Err("Rust fixed arrays cannot be represented".to_owned()),
            rust::Type::Pat { .. } => Err("Rust pattern types cannot be represented".to_owned()),
            rust::Type::ImplTrait(bounds) => Err(self
                .callback_bound_gap(bounds)
                .unwrap_or_else(|| "opaque Rust impl Trait cannot be represented".to_owned())),
            rust::Type::Infer => Err("inferred Rust type cannot be represented".to_owned()),
            rust::Type::RawPointer { .. } => {
                Err("Rust raw pointers cannot be represented".to_owned())
            }
        }
    }

    fn resolved<'r>(
        &self,
        path: &'r Path,
        scope: Option<&Generics>,
        borrows: &mut Borrows<'_, 'r>,
    ) -> Result<Type, String> {
        let args = path_args(path.args.as_deref())?;
        if let Some(reason) = self.owning_callback_gap(path) {
            return Err(reason);
        }
        match self.native(path) {
            Some(Native::String) if args.is_empty() => return Ok(named("string")),
            Some(Native::Option) => {
                let element = TypeArguments::Exact(args).optional_value().ok_or_else(|| {
                    format!("`{}` requires exactly one Rust type argument", path.path)
                })?;
                let element = self.convert(element, scope, borrows)?;
                if matches!(element, Type::Optional(_)) {
                    return Err("nested Option distinguishes two absence states that Terrane cannot express".to_owned());
                }
                return Ok(Type::Optional(Box::new(element)));
            }
            Some(Native::Vec) => {
                let [GenericArg::Type(element)] = args else {
                    return Err(format!(
                        "`{}` requires exactly one Rust type argument",
                        path.path
                    ));
                };
                let primitive = match element {
                    rust::Type::Primitive(name) => Some(name.as_str()),
                    _ => None,
                };
                if terrane_ir_interop::VectorSurface::from_primitive(primitive)
                    == terrane_ir_interop::VectorSurface::Bytes
                {
                    return Ok(named("bytes"));
                }
                return Ok(Type::List(Box::new(self.convert(element, scope, borrows)?)));
            }
            Some(Native::Result) => {
                return Err(
                    "Rust Result is only representable as a direct function return".to_owned(),
                );
            }
            _ => {}
        }

        let name = self
            .names
            .get(&path.id)
            .ok_or_else(|| format!("Rust type `{}` has no projected declaration", path.path))?;
        if args.is_empty() {
            return Ok(named(name));
        }
        let mut arguments = Vec::with_capacity(args.len());
        for arg in args {
            let GenericArg::Type(ty) = arg else {
                return Err(format!(
                    "lifetime, const, or inferred arguments of `{}` cannot be represented",
                    path.path
                ));
            };
            arguments.push(self.convert(ty, scope, borrows)?);
        }
        Ok(Type::Apply(name.clone(), arguments))
    }

    fn native_summary(&self, path: &Path) -> Option<&'a rust::ItemSummary> {
        let summary = self.document.paths.get(&path.id)?;
        if self
            .document
            .index
            .get(&self.document.root)
            .is_some_and(|root| root.crate_id == summary.crate_id)
        {
            return None;
        }
        Some(summary)
    }

    fn native(&self, path: &Path) -> Option<Native> {
        let summary = self.native_summary(path)?;
        if summary.kind == ItemKind::Struct
            && terrane_ir_interop::is_standard_vec(summary.path.iter().map(String::as_str))
        {
            return Some(Native::Vec);
        }
        match (
            StandardOwner::from_path(summary.path.iter().map(String::as_str)),
            summary.kind,
        ) {
            (Some(StandardOwner::Option), ItemKind::Enum) => return Some(Native::Option),
            (Some(StandardOwner::Result), ItemKind::Enum) => return Some(Native::Result),
            (Some(StandardOwner::String), ItemKind::Struct) => return Some(Native::String),
            _ => {}
        }
        let [root, module, name] = summary.path.as_slice() else {
            return None;
        };
        match (root.as_str(), module.as_str(), name.as_str(), summary.kind) {
            ("core" | "std", "marker", "Sized", ItemKind::Trait) => Some(Native::Sized),
            _ => None,
        }
    }

    fn owner_generics(&self) -> Option<&Generics> {
        match &self.document.index.get(&self.owner?)?.inner {
            ItemEnum::Struct(owner) => Some(&owner.generics),
            ItemEnum::Trait(owner) => Some(&owner.generics),
            _ => None,
        }
    }

    fn trait_has_associated(&self, id: Id, name: &str) -> bool {
        let Some(ItemEnum::Trait(trait_)) = self.document.index.get(&id).map(|item| &item.inner)
        else {
            return false;
        };
        trait_.items.iter().any(|id| {
            self.document.index.get(id).is_some_and(|item| {
                item.name.as_deref() == Some(name)
                    && valid_ident(name)
                    && matches!(item.visibility, Visibility::Public | Visibility::Default)
                    && !item.attrs.iter().any(|attr| matches!(attr, Attribute::Other(text) if text == "#[doc(hidden)]"))
                    && matches!(&item.inner, ItemEnum::AssocType { generics, bounds, type_: None, .. }
                        if generics.params.is_empty() && generics.where_predicates.is_empty() && bounds.is_empty())
            })
        })
    }

    fn association_matches(
        &self,
        base: &str,
        name: &str,
        trait_: &Path,
        scope: Option<&Generics>,
    ) -> bool {
        if base == "Self" {
            return self.owner == Some(trait_.id)
                && self.trait_has_associated(trait_.id, name)
                && (trait_.args.is_none() || self.owner_generics().is_some_and(|owner| {
                    path_args(trait_.args.as_deref()).is_ok_and(|args| {
                        args.len() == owner.params.len() && args.iter().zip(&owner.params).all(|(arg, param)| {
                            matches!(arg, GenericArg::Type(rust::Type::Generic(name)) if *name == param.name)
                        })
                    })
                }));
        }
        // The IR stores `T::Assoc` without a trait qualifier. Recover it only if
        // there is exactly one instantiation of a bound that defines this slot.
        let mut defining = None::<&Path>;
        let enclosing = self.impl_generics.or_else(|| self.owner_generics());
        for generics in [scope, enclosing].into_iter().flatten() {
            let inline = generics
                .params
                .iter()
                .filter_map(|param| match &param.kind {
                    GenericParamDefKind::Type { bounds, .. } if param.name == base => Some(bounds),
                    _ => None,
                });
            let where_bounds =
                generics
                    .where_predicates
                    .iter()
                    .filter_map(|predicate| match predicate {
                        WherePredicate::BoundPredicate {
                            type_: rust::Type::Generic(name),
                            bounds,
                            generic_params,
                        } if name == base && generic_params.is_empty() => Some(bounds),
                        _ => None,
                    });
            for bound in inline.chain(where_bounds).flatten() {
                let GenericBound::TraitBound {
                    trait_,
                    generic_params,
                    modifier: TraitBoundModifier::None,
                } = bound
                else {
                    continue;
                };
                if generic_params.is_empty() && self.trait_has_associated(trait_.id, name) {
                    if defining.is_some_and(|old| old.id != trait_.id || old.args != trait_.args) {
                        return false;
                    }
                    defining = Some(trait_);
                }
            }
        }
        defining.is_some_and(|bound| {
            bound.id == trait_.id && (trait_.args.is_none() || bound.args == trait_.args)
        })
    }
}

fn named(name: &str) -> Type {
    Type::Named(name.to_owned())
}

fn is_unit(ty: &rust::Type) -> bool {
    matches!(ty, rust::Type::Tuple(items) if items.is_empty())
        || matches!(ty, rust::Type::Primitive(name) if name == "unit" || name == "()")
}

fn named_primitive(
    name: &str,
    spelling: impl FnOnce(Primitive) -> Option<&'static str>,
) -> Result<Type, String> {
    Primitive::classify(name)
        .and_then(spelling)
        .map(named)
        .ok_or_else(|| format!("Rust primitive `{name}` has no faithful Terrane type"))
}

fn result_only_scalar(ty: &rust::Type) -> Option<&'static str> {
    let rust::Type::Primitive(name) = ty else {
        return None;
    };
    Primitive::classify(name)?.result_only_spelling()
}

fn path_args(args: Option<&GenericArgs>) -> Result<&[GenericArg], String> {
    match args {
        None => Ok(&[]),
        Some(GenericArgs::AngleBracketed { args, constraints }) if constraints.is_empty() => {
            Ok(args)
        }
        Some(GenericArgs::AngleBracketed { .. }) => {
            Err("associated generic equality or bound cannot be represented".to_owned())
        }
        _ => Err("Rust callable or return-type generic notation cannot be represented".to_owned()),
    }
}

#[derive(Clone, Copy)]
struct Lender<'a> {
    lifetime: Option<&'a str>,
    mutable: bool,
}

// V1 has no loan identities. Independent inputs can elide their lifetimes;
// an escaping borrow needs a single direct lender, including a borrowed self.
struct InputLoans<'a> {
    named: BTreeSet<&'a str>,
    direct: bool,
    seen: bool,
    lender: Option<Lender<'a>>,
}

impl Default for InputLoans<'_> {
    fn default() -> Self {
        Self {
            named: BTreeSet::new(),
            direct: true,
            seen: false,
            lender: None,
        }
    }
}

impl<'a> InputLoans<'a> {
    fn record(
        &mut self,
        lifetime: Option<&'a str>,
        mutable: bool,
        scope: Option<&Generics>,
    ) -> Result<(), String> {
        let lifetime = lifetime.filter(|name| *name != "'_");
        if let Some(name) = lifetime {
            let bound_here = scope.is_some_and(|generics| {
                generics.params.iter().any(|param| {
                    param.name == name && matches!(param.kind, GenericParamDefKind::Lifetime { .. })
                })
            });
            if !bound_here {
                return Err(format!(
                    "input lifetime `{name}` is not an erasable callable lifetime"
                ));
            }
            if !self.named.insert(name) {
                return Err(format!(
                    "shared lifetime constraint `{name}` cannot be represented"
                ));
            }
        }
        self.lender = (!self.seen && self.direct).then_some(Lender { lifetime, mutable });
        self.seen = true;
        Ok(())
    }
}

enum Borrows<'s, 'a> {
    Forbidden,
    Input(&'s mut InputLoans<'a>),
    Output(Option<Lender<'a>>),
}

impl<'a> Borrows<'_, 'a> {
    fn record(
        &mut self,
        lifetime: Option<&'a str>,
        mutable: bool,
        scope: Option<&Generics>,
    ) -> Result<(), String> {
        let lifetime = lifetime.filter(|name| *name != "'_");
        match self {
            Self::Forbidden => Err(
                "borrow outside a callable input or success result cannot be represented"
                    .to_owned(),
            ),
            Self::Input(loans) => loans.record(lifetime, mutable, scope),
            Self::Output(Some(lender))
                if (!mutable || lender.mutable)
                    && (lifetime.is_none() || lender.lifetime == lifetime) =>
            {
                Ok(())
            }
            Self::Output(_) => Err(
                "borrowed Rust result needs one unambiguous, matching input or receiver lender"
                    .to_owned(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> rust::Crate {
        rust::Crate {
            root: Id(0),
            crate_version: None,
            includes_private: false,
            index: Default::default(),
            paths: Default::default(),
            external_crates: Default::default(),
            target: rust::Target {
                triple: "test".into(),
                target_features: Vec::new(),
            },
            format_version: rust::FORMAT_VERSION,
        }
    }

    fn callable(inputs: Vec<(String, rust::Type)>, output: rust::Type) -> rust::Function {
        rust::Function {
            sig: rust::FunctionSignature {
                inputs,
                output: Some(output),
                is_c_variadic: false,
            },
            generics: Generics {
                params: Vec::new(),
                where_predicates: Vec::new(),
            },
            header: rust::FunctionHeader {
                is_const: false,
                is_unsafe: false,
                is_async: false,
                abi: Abi::Rust,
            },
            has_body: true,
            default_unstable: None,
        }
    }

    fn path(id: Id, name: &str, arguments: Vec<rust::Type>) -> rust::Type {
        rust::Type::ResolvedPath(Path {
            id,
            path: name.to_owned(),
            args: Some(Box::new(GenericArgs::AngleBracketed {
                args: arguments.into_iter().map(GenericArg::Type).collect(),
                constraints: Vec::new(),
            })),
        })
    }

    fn summary(path: [&str; 3], kind: ItemKind) -> rust::ItemSummary {
        rust::ItemSummary {
            crate_id: 1,
            path: path.map(str::to_owned).to_vec(),
            kind,
        }
    }

    #[test]
    fn a_user_trait_named_fn_remains_an_ordinary_bound() {
        let mut doc = document();
        doc.paths.insert(
            Id(1),
            summary(["sample", "operations", "Fn"], ItemKind::Trait),
        );
        let names = BTreeMap::from([(Id(1), "/sample/Fn".to_owned())]);
        let converter = Converter::new(&doc, &names);
        let mut function = callable(
            vec![("value".to_owned(), rust::Type::Generic("F".to_owned()))],
            rust::Type::Primitive("bool".to_owned()),
        );
        function.generics.params.push(rust::GenericParamDef {
            name: "F".to_owned(),
            kind: GenericParamDefKind::Type {
                bounds: vec![GenericBound::TraitBound {
                    trait_: Path {
                        path: "Fn".to_owned(),
                        id: Id(1),
                        args: None,
                    },
                    generic_params: Vec::new(),
                    modifier: TraitBoundModifier::None,
                }],
                default: None,
                is_synthetic: false,
            },
        });
        let projected = converter.function(&function, false).unwrap();
        assert_eq!(projected.generics[0].bounds, vec![named("/sample/Fn")]);
    }

    #[test]
    fn rustdoc_identity_separates_aliased_native_and_user_result() {
        let mut doc = document();
        doc.paths
            .insert(Id(1), summary(["core", "result", "Result"], ItemKind::Enum));
        doc.paths.insert(
            Id(2),
            summary(["sample", "result", "Result"], ItemKind::Enum),
        );
        doc.paths
            .insert(Id(3), summary(["alloc", "vec", "Vec"], ItemKind::Struct));
        let names = BTreeMap::from([(Id(2), "/sample/Result".to_owned())]);
        let converter = Converter::new(&doc, &names);
        let ok = path(
            Id(3),
            "Items",
            vec![rust::Type::Primitive("i64".to_owned())],
        );
        let args = vec![ok, rust::Type::Primitive("u32".to_owned())];

        let native = callable(Vec::new(), path(Id(1), "Outcome", args.clone()));
        let projected = converter.function(&native, false).unwrap();
        let list = Type::List(Box::new(named("int64")));
        assert_eq!(projected.result, Some(list.clone()));
        assert_eq!(projected.throws, Some(named("uint32")));

        let local = callable(Vec::new(), path(Id(2), "Result", args));
        let projected = converter.function(&local, false).unwrap();
        assert_eq!(
            projected.result,
            Some(Type::Apply(
                "/sample/Result".to_owned(),
                vec![list, named("uint32")]
            ))
        );
        assert_eq!(projected.throws, None);
    }

    #[test]
    fn nested_option_cannot_lose_a_distinct_absence_state() {
        let mut doc = document();
        doc.paths
            .insert(Id(1), summary(["core", "option", "Option"], ItemKind::Enum));
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let inner = path(
            Id(1),
            "Option",
            vec![rust::Type::Primitive("bool".to_owned())],
        );
        let signature = callable(Vec::new(), path(Id(1), "Maybe", vec![inner]));
        assert!(
            converter
                .function(&signature, false)
                .unwrap_err()
                .contains("absence states")
        );
    }

    #[test]
    fn optional_success_and_option_of_result_are_distinct() {
        let mut doc = document();
        doc.paths
            .insert(Id(1), summary(["std", "option", "Option"], ItemKind::Enum));
        doc.paths
            .insert(Id(2), summary(["std", "result", "Result"], ItemKind::Enum));
        doc.paths.insert(
            Id(3),
            summary(["std", "string", "String"], ItemKind::Struct),
        );
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let optional = |value| path(Id(1), "Maybe", vec![value]);
        let result = |value| {
            path(
                Id(2),
                "Outcome",
                vec![value, rust::Type::Primitive("u32".to_owned())],
            )
        };
        let text = path(Id(3), "OwnedText", Vec::new());
        let direct = callable(Vec::new(), result(optional(text.clone())));
        let projected = converter.function(&direct, false).unwrap();
        assert_eq!(
            projected.result,
            Some(Type::Optional(Box::new(named("string"))))
        );
        assert_eq!(projected.throws, Some(named("uint32")));

        let nested = callable(Vec::new(), optional(result(text)));
        assert!(
            converter
                .function(&nested, false)
                .unwrap_err()
                .contains("only representable as a direct function return")
        );
    }

    #[test]
    fn char_adaptation_is_limited_to_owned_success_values() {
        let mut doc = document();
        doc.paths
            .insert(Id(1), summary(["core", "option", "Option"], ItemKind::Enum));
        doc.paths
            .insert(Id(2), summary(["core", "result", "Result"], ItemKind::Enum));
        doc.paths.insert(
            Id(3),
            summary(["sample", "option", "Option"], ItemKind::Struct),
        );
        let names = BTreeMap::from([(Id(3), "/sample/Option".to_owned())]);
        let converter = Converter::new(&doc, &names);
        let char_ = rust::Type::Primitive("char".to_owned());
        let optional = path(Id(1), "Maybe", vec![char_.clone()]);
        let bool_ = rust::Type::Primitive("bool".to_owned());
        let result = path(Id(2), "Outcome", vec![optional.clone(), bool_.clone()]);
        for (output, expected) in [
            (char_.clone(), named("string")),
            (optional.clone(), Type::Optional(Box::new(named("string")))),
            (result, Type::Optional(Box::new(named("string")))),
        ] {
            let projected = converter
                .function(&callable(Vec::new(), output), false)
                .unwrap();
            assert_eq!(projected.result, Some(expected));
        }

        for input in [char_.clone(), optional] {
            let signature = callable(vec![("value".to_owned(), input)], char_.clone());
            assert!(
                converter
                    .function(&signature, false)
                    .unwrap_err()
                    .contains("primitive `char`")
            );
        }

        let lender = vec![("value".to_owned(), borrow("'_", true, bool_.clone()))];
        for output in [
            path(Id(2), "Outcome", vec![bool_, char_.clone()]),
            path(Id(3), "Option", vec![char_.clone()]),
            borrow("'_", false, char_.clone()),
            borrow("'_", true, char_),
        ] {
            let signature = callable(lender.clone(), output);
            assert!(
                converter
                    .function(&signature, false)
                    .unwrap_err()
                    .contains("primitive `char`")
            );
        }
    }

    fn borrow(lifetime: &str, is_mutable: bool, pointee: rust::Type) -> rust::Type {
        rust::Type::BorrowedRef {
            lifetime: Some(lifetime.to_owned()),
            is_mutable,
            type_: Box::new(pointee),
        }
    }

    #[test]
    fn only_a_unique_matching_loan_can_escape_the_signature() {
        let doc = document();
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let scalar = rust::Type::Primitive("u8".to_owned());
        let output = borrow("'a", true, scalar.clone());
        let inputs = vec![("lender".to_owned(), output.clone())];
        let mut signature = callable(inputs, output);
        signature.generics.params.push(rust::GenericParamDef {
            name: "'a".to_owned(),
            kind: GenericParamDefKind::Lifetime {
                outlives: Vec::new(),
            },
        });
        let projected = converter.function(&signature, false).unwrap();
        assert_eq!(
            projected.result,
            Some(Type::MutRef(Box::new(named("uint8"))))
        );

        signature
            .sig
            .inputs
            .push(("other".to_owned(), borrow("'_", false, scalar.clone())));
        assert!(
            converter
                .function(&signature, false)
                .unwrap_err()
                .contains("lender")
        );

        signature.sig.inputs.pop();
        signature.sig.output = Some(borrow("'static", false, scalar));
        assert!(
            converter
                .function(&signature, false)
                .unwrap_err()
                .contains("lender")
        );
    }

    #[test]
    fn self_placeholder_lifetime_is_elided_without_losing_mutability() {
        let doc = document();
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let signature = callable(
            vec![(
                "self".to_owned(),
                borrow("'_", true, rust::Type::Generic("Self".to_owned())),
            )],
            borrow("'_", false, rust::Type::Primitive("str".to_owned())),
        );
        let projected = converter.function(&signature, true).unwrap();
        assert_eq!(projected.receiver, Receiver::Mutable);
        assert_eq!(projected.result, Some(Type::Ref(Box::new(named("string")))));
    }
}
