//! Authored call declarations cross into checking as body-free interface IR.
//! Current source locations and body-derived effects belong to the checking run.

use std::collections::{BTreeMap, BTreeSet};

use terrane_interface_ir::native::DeclarationId;
use terrane_interface_ir::{Function, Param, Receiver, Type};

use super::contracts::analyze_function_contract;
use super::diagnostics::node_text;
use super::model::{
    ElementType, FunctionContract, ObjectIdentity, ParameterContract, SemanticFailure,
    SemanticUnit, TaskTransferability, ValueType,
};
use super::types::{declared_value_type, validate_scalar_union_declaration};
use crate::syntax::{SyntaxKind, SyntaxNode};
use crate::{InvocationMode, ScalarType, Span};

#[derive(Default)]
pub(crate) struct SourceCallCache {
    declarations: BTreeMap<(String, DeclarationId), SourceCallable>,
    pub(crate) hits: usize,
    pub(crate) productions: usize,
}

// The signature is the cache fingerprint; visibility is outside `Function`.
// Namespace resolution still owns symbol visibility and import aliases.
struct SourceCallable {
    function: Function,
    exported: bool,
}

impl SourceCallable {
    fn publish(contract: &FunctionContract) -> Option<Self> {
        Some(Self {
            exported: contract.exported,
            function: Function {
                receiver: Receiver::Free,
                generics: Vec::new(),
                params: contract
                    .parameters
                    .iter()
                    .map(|parameter| {
                        Some(Param {
                            ty: project_type(parameter.value_type.as_ref()?)?,
                            name: parameter.name.clone(),
                        })
                    })
                    .collect::<Option<_>>()?,
                result: contract
                    .return_type
                    .as_ref()
                    .map_or(Some(None), |result| project_type(result).map(Some))?,
                throws: None,
                is_async: false,
                body: None,
            },
        })
    }

    fn for_site(&self, site: &DeclarationSite<'_>) -> FunctionContract {
        FunctionContract {
            name: site.name.to_owned(),
            span: site.span,
            owner: None,
            owner_identity: None,
            is_anonymous: false,
            projected_provided: false,
            generic_parameters: Vec::new(),
            captures: Vec::new(),
            parameters: self
                .function
                .params
                .iter()
                .zip(site.parameters)
                .map(|(parameter, syntax)| ParameterContract {
                    name: parameter.name.clone(),
                    span: syntax.span,
                    value_type: Some(consume_type(&parameter.ty)),
                    optional: false,
                    mutable: false,
                    variadic: false,
                })
                .collect(),
            return_type: self.function.result.as_ref().map(consume_type),
            exported: self.exported,
            thrown_types: Vec::new(),
            escaping_throwables: BTreeSet::new(),
            throws: false,
            is_async: self.function.is_async,
            is_unsafe: false,
            task_transferability: TaskTransferability::Transferable,
            async_result_lenders: None,
            async_writer_lenders: Vec::new(),
            is_static: false,
            static_class_result: super::model::StaticClassResult::Declared,
            written_invocation_mode: InvocationMode::Shared,
            exact_invocation_mode: InvocationMode::Shared,
            execution_requirements: crate::execution::ExecutionRequirements::default(),
        }
    }
}

struct DeclarationSite<'a> {
    name: &'a str,
    span: Span,
    result: Option<&'a SyntaxNode>,
    parameters: &'a [SyntaxNode],
    exported: bool,
}

impl<'a> DeclarationSite<'a> {
    fn find(unit: &'a SemanticUnit, node: &'a SyntaxNode) -> Option<Self> {
        if unit.bundled
            || node.kind != SyntaxKind::FunctionDeclaration
            || !node.modifier_applications.is_empty()
            || node.children.iter().any(|child| {
                !matches!(
                    child.kind,
                    SyntaxKind::Visibility
                        | SyntaxKind::Name
                        | SyntaxKind::TypeExpression
                        | SyntaxKind::ParameterList
                        | SyntaxKind::Block
                )
            })
        {
            return None;
        }
        let child = |kind| node.children.iter().find(|child| child.kind == kind);
        let parameters =
            child(SyntaxKind::ParameterList).map_or(&[][..], |list| list.children.as_slice());
        if !parameters.iter().all(|parameter| {
            matches!(parameter.children.as_slice(), [name, ty]
                if name.kind == SyntaxKind::Name && ty.kind == SyntaxKind::TypeExpression)
        }) {
            return None;
        }
        Some(Self {
            name: node_text(&unit.source, child(SyntaxKind::Name)?),
            span: node.span,
            result: child(SyntaxKind::TypeExpression),
            parameters,
            exported: child(SyntaxKind::Visibility)
                .is_some_and(|visibility| node_text(&unit.source, visibility) == "public"),
        })
    }

    fn matches(
        &self,
        unit: &SemanticUnit,
        aliases: &BTreeMap<String, ScalarType>,
        contract: &FunctionContract,
    ) -> bool {
        let matches_type = |syntax, expected: Option<&ValueType>| {
            // Resolve against today's imports and lexical scope; identical written
            // names are not enough. Invalid annotations go through the ordinary
            // declaration checker so diagnostic order and locations stay intact.
            validate_scalar_union_declaration(unit, syntax, aliases).is_ok()
                && declared_value_type(unit, syntax, aliases)
                    .is_ok_and(|actual| Some(&actual) == expected)
        };
        let result_matches = match (self.result, contract.return_type.as_ref()) {
            (Some(syntax), expected) => matches_type(syntax, expected),
            (None, expected) => expected.is_none(),
        };
        result_matches
            && self
                .parameters
                .iter()
                .zip(&contract.parameters)
                .all(|(syntax, parameter)| {
                    node_text(&unit.source, &syntax.children[0]) == parameter.name
                        && matches_type(&syntax.children[1], parameter.value_type.as_ref())
                })
    }
}

pub(super) fn check_top_level(
    package: &str,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    aliases: &BTreeMap<String, ScalarType>,
) -> Result<FunctionContract, SemanticFailure> {
    let Some(site) = DeclarationSite::find(unit, node) else {
        return analyze_function_contract(unit, node, aliases, false);
    };
    let key = (
        package.to_owned(),
        DeclarationId::function(&unit.namespace, site.name),
    );
    if let Some(contract) = crate::check_batch::with_source_call_cache(|cache| {
        let published = cache.declarations.get(&key)?;
        if site.exported != published.exported
            || site.parameters.len() != published.function.params.len()
        {
            return None;
        }
        let contract = published.for_site(&site);
        if !site.matches(unit, aliases, &contract) {
            return None;
        }
        cache.hits += 1;
        Some(contract)
    })
    .flatten()
    {
        return Ok(contract);
    }
    // Only successful declaration analysis can publish an interface. Non-IR
    // signatures keep the full compiler contract; no type information is erased.
    let checked = analyze_function_contract(unit, node, aliases, false)?;
    let Some(published) = SourceCallable::publish(&checked) else {
        return Ok(checked);
    };
    let contract = published.for_site(&site);
    debug_assert_eq!(
        contract, checked,
        "source interface projection must be lossless"
    );
    crate::check_batch::with_source_call_cache(|cache| {
        cache.productions += 1;
        // Admission is bounded; replace an existing declaration on a semantic edit.
        if cache.declarations.len() < 256 || cache.declarations.contains_key(&key) {
            cache.declarations.insert(key, published);
        }
    });
    Ok(contract)
}

fn project_type(value: &ValueType) -> Option<Type> {
    Some(match value {
        ValueType::Scalar(scalar) => Type::Named(scalar.source_name().to_owned()),
        ValueType::Optional(inner) => Type::Optional(Box::new(project_type(inner)?)),
        ValueType::List(inner) => Type::List(Box::new(project_type(inner.value_type_ref())?)),
        ValueType::Reference(inner) => Type::Ref(Box::new(project_type(inner.value_type_ref())?)),
        ValueType::MutableReference(inner) => {
            Type::MutRef(Box::new(project_type(inner.value_type_ref())?))
        }
        ValueType::Object(identity)
            if !identity.is_unsafe
                && !identity.namespace.starts_with("/deps/")
                && identity.native_projection.is_none()
                && identity.native_arguments.is_empty()
                && identity.native_parameters.is_empty()
                && identity.application.is_none() =>
        {
            let path = format!("{}/{}", identity.namespace, identity.name);
            if identity.type_arguments.is_empty() {
                Type::Named(path)
            } else {
                Type::Apply(
                    path,
                    identity
                        .type_arguments
                        .iter()
                        .map(project_type)
                        .collect::<Option<_>>()?,
                )
            }
        }
        _ => return None,
    })
}

fn consume_type(ty: &Type) -> ValueType {
    let nominal = |path: &str| {
        let (namespace, name) = path.rsplit_once('/').expect("published nominal path");
        ObjectIdentity::new(namespace, name)
    };
    match ty {
        Type::Named(path) if path.starts_with('/') => ValueType::Object(nominal(path)),
        Type::Named(scalar) => {
            ValueType::Scalar(ScalarType::from_source_name(scalar).expect("published scalar name"))
        }
        Type::Apply(path, arguments) => ValueType::Object(
            nominal(path).with_type_arguments(arguments.iter().map(consume_type).collect()),
        ),
        Type::Optional(inner) => ValueType::Optional(Box::new(consume_type(inner))),
        Type::List(inner) => ValueType::List(ElementType::new(consume_type(inner))),
        Type::Ref(inner) => ValueType::Reference(ElementType::new(consume_type(inner))),
        Type::MutRef(inner) => ValueType::MutableReference(ElementType::new(consume_type(inner))),
        Type::Associated(..) | Type::Callable(_) => {
            unreachable!("not published by the source call producer")
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Package, SourceFile, SourceRole, SourceUnit, compile_package, with_check_batch};

    fn package(argument: &str, library: &str, library_id: u32) -> Package {
        let mut package = Package::implicit(
            "ordinary-interface/app.trn",
            format!(
                "namespace app\nfrom /library import accept as evaluate, unrelated\n\
                 function main;\n    print; (evaluate; {argument}), (unrelated;)\n"
            ),
        );
        let relative_path = std::path::PathBuf::from("library.trn");
        package.units.push(SourceUnit {
            source: SourceFile::new(
                library_id,
                package.root.join(&relative_path),
                library.to_owned(),
            ),
            relative_path,
            expected_namespace: Some("/library".to_owned()),
            prelude: true,
            role: SourceRole::Production,
        });
        package
    }

    fn assert_bad_argument(argument: &str, library: &str, library_id: u32) {
        let failure = compile_package(&package(argument, library, library_id)).unwrap_err();
        let (source, diagnostic) = failure.located_diagnostics().next().unwrap();
        assert_eq!(
            source.path(),
            std::path::Path::new("ordinary-interface/app.trn")
        );
        let primary = diagnostic.primary.unwrap();
        assert_eq!(primary.file, source.id());
        assert_eq!(&source.text()[primary.start..primary.end], argument);
        assert_eq!(diagnostic.code, "T0012");
    }

    #[test]
    fn caller_edits_reuse_declarations() {
        let library = concat!(
            "namespace library\n",
            "@[doc; Original consumer documentation.]\n",
            "public function accept int; n int\n",
            "    return n\n",
            "public function unrelated int;\n",
            "    return 7\n",
        );
        let edited_library = library
            .replace("Original consumer documentation.", "Revised docs.")
            .replace("return n", "return n + 1");
        let changed_type = edited_library
            .replace("n int", "n string")
            .replace("return n + 1", "return 17");
        let counts = || {
            crate::check_batch::with_source_call_cache(|cache| (cache.productions, cache.hits))
                .unwrap()
        };

        with_check_batch(|| {
            compile_package(&package("40 + 2", library, 7)).unwrap();
            assert_eq!(counts(), (3, 0));
            compile_package(&package("6 * 7", library, 7)).unwrap();
            assert_eq!(counts(), (3, 3));
            assert_bad_argument("'wrong type'", library, 7);
            assert_eq!(counts(), (3, 6));

            let edited = package("6 * 7", &edited_library, 19);
            let semantic = crate::semantics::analyze(&edited).unwrap();
            let provider = semantic
                .units
                .iter()
                .find(|unit| unit.namespace == "/library")
                .unwrap();
            let accept = provider
                .functions
                .iter()
                .find(|item| item.name == "accept")
                .unwrap();
            assert_eq!(accept.span.file, 19);
            assert_eq!(
                accept.span.start,
                edited_library.find("public function accept").unwrap()
            );
            let parameter = accept.parameters[0].span;
            assert_eq!(parameter.file, 19);
            assert_eq!(&edited_library[parameter.start..parameter.end], "n int");
            assert_eq!(counts(), (3, 9));

            assert_bad_argument("6 * 7", &changed_type, 23);
            assert_eq!(counts(), (4, 11));

            compile_package(&package("'new type'", &changed_type, 23)).unwrap();
            assert_eq!(counts(), (4, 14));
        });
    }
}
