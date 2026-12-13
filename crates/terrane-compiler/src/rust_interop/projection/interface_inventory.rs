//! Presentation metadata published with the interface, without exposing the native binding ABI.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    ProjectedItem, ProjectedKind, Projection, RequirementKnowledge, checked_calls::CallableKind,
    namespace_for_rust_path, native_nominals::RecordBinding,
};
use crate::semantics::native_declarations::{BindingDeclarations, NativeNominal};
use crate::semantics::{FunctionContract, ValueType};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct NativeInterfaceInventory {
    items: BTreeMap<String, Vec<NativeInterfaceItem>>,
    declined: BTreeMap<String, Vec<NativeInterfaceDecline>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    nominals: BTreeMap<String, BTreeMap<String, NativeNominal>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NativeInterfaceItem {
    pub name: String,
    pub origin: String,
    pub docs: Option<String>,
    pub is_callable: bool,
    pub is_unsafe: bool,
    pub chain_only: bool,
    pub execution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macro_signature: Option<terrane_interface_ir::MacroSignature>,
    signature: Option<NativeInterfaceSignature>,
    variants: Vec<NativeInterfaceVariant>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NativeInterfaceDecline {
    pub name: String,
    pub origin: String,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct NativeInterfaceSignature {
    construction: bool,
    parameters: Vec<NativeInterfaceParameter>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NativeInterfaceParameter {
    pub name: String,
    pub value_type: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct NativeInterfaceVariant {
    pub(crate) name: String,
    pub(crate) parameters: Vec<NativeInterfaceParameter>,
}

impl From<&super::ProjectedEnumVariant> for NativeInterfaceVariant {
    fn from(variant: &super::ProjectedEnumVariant) -> Self {
        Self {
            name: variant.name.clone(),
            parameters: variant
                .fields
                .iter()
                .map(|field| NativeInterfaceParameter {
                    name: field.name.clone(),
                    value_type: field.ty.terrane_name(),
                })
                .collect(),
        }
    }
}

impl NativeInterfaceInventory {
    pub(crate) fn is_empty(&self) -> bool {
        self.items.is_empty() && self.declined.is_empty() && self.nominals.is_empty()
    }

    pub(crate) fn produce(projection: &Projection) -> Self {
        #[cfg(test)]
        super::work::editor_interface_production();
        let mut inventory = Self::default();
        let declarations = BindingDeclarations::new(projection);
        for dependency in &projection.dependencies {
            for item in &dependency.items {
                let nominal = declarations.nominal(item).ok().flatten();
                let mut declaration = NativeInterfaceItem {
                    name: item.name.clone(),
                    origin: item.rust_path.clone(),
                    docs: item.docs.clone(),
                    is_callable: false,
                    is_unsafe: false,
                    chain_only: false,
                    execution: None,
                    macro_signature: None,
                    signature: None,
                    variants: Vec::new(),
                };
                match &item.kind {
                    ProjectedKind::Function(function) => {
                        declaration.is_callable = true;
                        declaration.is_unsafe = function.is_unsafe;
                        declaration.chain_only = function.chain_role.is_some();
                        declaration.execution = function.execution_requirements.map(|requirements| {
                            format!(
                                "async Terrane task; runtime context {}; wake support {}; transfer {}",
                                requirement_label(requirements.runtime_context),
                                requirement_label(requirements.wake_support),
                                requirement_label(requirements.transfer),
                            )
                        });
                        let kind = if function.is_unsafe {
                            CallableKind::UnsafeFunction
                        } else {
                            CallableKind::Function
                        };
                        declaration.signature =
                            published_signature(projection, item, function, kind);
                    }
                    ProjectedKind::Macro(signature) => {
                        declaration.is_callable = true;
                        declaration.macro_signature = Some(*signature);
                    }
                    ProjectedKind::ForeignType {
                        methods,
                        constructor,
                        ..
                    } => {
                        declaration.chain_only =
                            methods.iter().any(|method| method.chain_role.is_some());
                        declaration.signature = published_constructor_signature(
                            projection,
                            item,
                            constructor.as_ref(),
                            nominal.as_ref(),
                        );
                    }
                    ProjectedKind::Interface(interface) => {
                        declaration.is_unsafe = interface.is_unsafe;
                    }
                    ProjectedKind::Enum { variants, .. } => {
                        declaration.variants =
                            variants.iter().map(NativeInterfaceVariant::from).collect();
                    }
                }
                if let Some(nominal) = nominal {
                    inventory
                        .nominals
                        .entry(item.namespace.clone())
                        .or_default()
                        .insert(item.name.clone(), nominal);
                }
                inventory
                    .items
                    .entry(item.namespace.clone())
                    .or_default()
                    .push(declaration);
            }
            for item in &dependency.declined {
                let name = item
                    .rust_path
                    .rsplit("::")
                    .next()
                    .expect("split produces one element");
                inventory
                    .declined
                    .entry(namespace_for_rust_path(dependency, &item.rust_path))
                    .or_default()
                    .push(NativeInterfaceDecline {
                        name: name.to_owned(),
                        origin: item.rust_path.clone(),
                        reason: item.reason.clone(),
                    });
            }
        }
        inventory
    }

    #[must_use]
    pub fn items(&self, namespace: &str) -> &[NativeInterfaceItem] {
        self.items.get(namespace).map_or(&[], Vec::as_slice)
    }

    #[must_use]
    pub fn declines(&self, namespace: &str) -> &[NativeInterfaceDecline] {
        self.declined.get(namespace).map_or(&[], Vec::as_slice)
    }

    #[must_use]
    pub fn item(&self, namespace: Option<&str>, name: &str) -> Option<&NativeInterfaceItem> {
        unique_match(&self.items, namespace, |item| item.name == name)
    }

    #[must_use]
    pub fn decline(&self, namespace: Option<&str>, name: &str) -> Option<&NativeInterfaceDecline> {
        unique_match(&self.declined, namespace, |item| item.name == name)
    }

    pub(crate) fn nominal(&self, namespace: &str, name: &str) -> Option<&NativeNominal> {
        self.nominals.get(namespace)?.get(name)
    }
}

fn unique_match<'a, T>(
    index: &'a BTreeMap<String, Vec<T>>,
    namespace: Option<&str>,
    matches: impl Fn(&T) -> bool,
) -> Option<&'a T> {
    fn single<'a, T>(mut candidates: impl Iterator<Item = &'a T>) -> Option<&'a T> {
        let first = candidates.next()?;
        candidates.next().is_none().then_some(first)
    }
    if let Some(namespace) = namespace {
        single(index.get(namespace)?.iter().filter(|item| matches(item)))
    } else {
        single(index.values().flatten().filter(|item| matches(item)))
    }
}

impl NativeInterfaceItem {
    #[must_use]
    pub fn parameters(&self, construction: bool) -> Option<&[NativeInterfaceParameter]> {
        let signature = self
            .signature
            .as_ref()
            .filter(|signature| signature.construction == construction)?;
        Some(&signature.parameters)
    }

    pub(crate) fn variants(&self) -> &[NativeInterfaceVariant] {
        &self.variants
    }
}

fn published_signature(
    projection: &Projection,
    item: &ProjectedItem,
    function: &super::ProjectedFunction,
    kind: CallableKind,
) -> Option<NativeInterfaceSignature> {
    let construction = kind == CallableKind::Constructor;
    let owner = construction.then_some(item.name.as_str());
    projection
        .checked_calls
        .declaration_for(&item.namespace, owner, function, kind)
        .map(|contract| signature(contract, construction))
}

fn published_constructor_signature(
    projection: &Projection,
    item: &ProjectedItem,
    constructor: Option<&super::ProjectedFunction>,
    nominal: Option<&NativeNominal>,
) -> Option<NativeInterfaceSignature> {
    if let Some(constructor) = constructor {
        return published_signature(projection, item, constructor, CallableKind::Constructor);
    }
    RecordBinding::from_item(item)?;
    nominal.map(implicit_record_signature)
}

fn signature(contract: &FunctionContract, construction: bool) -> NativeInterfaceSignature {
    NativeInterfaceSignature {
        construction,
        parameters: contract
            .parameters
            .iter()
            .map(|parameter| NativeInterfaceParameter {
                name: parameter.name.clone(),
                value_type: parameter
                    .value_type
                    .as_ref()
                    .map_or_else(|| "unresolved".to_owned(), signature_type),
            })
            .collect(),
    }
}

fn implicit_record_signature(nominal: &NativeNominal) -> NativeInterfaceSignature {
    NativeInterfaceSignature {
        construction: true,
        parameters: nominal
            .instance_fields()
            .map(|(name, value_type)| NativeInterfaceParameter {
                name: name.to_owned(),
                value_type: signature_type(value_type),
            })
            .collect(),
    }
}

fn signature_type(value: &ValueType) -> String {
    match value {
        ValueType::TypeParameter(_) | ValueType::ProjectedGeneric(_) => "inferred".to_owned(),
        ValueType::Optional(inner) => format!("{}|none", signature_type(inner)),
        ValueType::List(item) => format!("list of {}", signature_type(item.value_type_ref())),
        _ => value.to_string(),
    }
}

fn requirement_label(knowledge: RequirementKnowledge) -> &'static str {
    match knowledge {
        RequirementKnowledge::Required => "required",
        RequirementKnowledge::NotRequired => "not required",
        RequirementKnowledge::Unknown => "unknown",
    }
}
