//! Presentation metadata published with the interface, without exposing the native binding ABI.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    ProjectedItem, ProjectedKind, Projection, RequirementKnowledge,
    checked_calls::PublishedSignature, namespace_for_rust_path, native_nominals::RecordBinding,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    invocation: Option<crate::InvocationMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    completion: Option<CompletionRestriction>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    members: BTreeMap<String, Vec<NativeInterfaceItem>>,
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
    result: Option<String>,
    is_static: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
enum CompletionRestriction {
    ConditionalFactory,
    ConstructionOnly,
    ScopedAwait,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NativeInterfaceParameter {
    pub name: String,
    pub value_type: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) optional: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) variadic: bool,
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
                    optional: false,
                    variadic: false,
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
                let mut declaration = NativeInterfaceItem::new(
                    item.name.clone(),
                    item.rust_path.clone(),
                    item.docs.clone(),
                );
                match &item.kind {
                    ProjectedKind::Function(function) => {
                        declaration.record_function(function);
                        declaration.signature = projection
                            .checked_calls
                            .free_declaration(&item.namespace, &item.name)
                            .map(|contract| signature(contract, false));
                    }
                    ProjectedKind::Macro(signature) => {
                        declaration.is_callable = true;
                        declaration.macro_signature = Some(*signature);
                    }
                    ProjectedKind::ForeignType {
                        methods,
                        static_methods,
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
                        declaration.record_methods(projection, item, methods, static_methods);
                    }
                    ProjectedKind::Interface(interface) => {
                        declaration.is_unsafe = interface.is_unsafe;
                    }
                    ProjectedKind::Enum {
                        variants,
                        methods,
                        static_methods,
                        ..
                    } => {
                        declaration.variants =
                            variants.iter().map(NativeInterfaceVariant::from).collect();
                        declaration.record_methods(projection, item, methods, static_methods);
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
    fn new(name: String, origin: String, docs: Option<String>) -> Self {
        Self {
            name,
            origin,
            docs,
            is_callable: false,
            is_unsafe: false,
            chain_only: false,
            execution: None,
            macro_signature: None,
            invocation: None,
            completion: None,
            members: BTreeMap::new(),
            signature: None,
            variants: Vec::new(),
        }
    }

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
    pub(crate) fn result(&self) -> Option<&str> {
        self.signature.as_ref()?.result.as_deref()
    }

    pub(crate) fn member(&self, name: &str, is_static: bool) -> Option<&Self> {
        let mut matches = self
            .members
            .get(name)?
            .iter()
            .filter(|member| member.is_static_member(is_static));
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }

    pub(crate) fn members(&self, is_static: bool) -> impl Iterator<Item = &Self> {
        self.members
            .keys()
            .filter_map(move |name| self.member(name, is_static))
    }

    fn is_static_member(&self, is_static: bool) -> bool {
        self.signature
            .as_ref()
            .is_some_and(|signature| signature.is_static == is_static)
    }

    /// The published call form, before caller-specific substitutions.
    #[must_use]
    pub fn call_form(&self) -> Option<String> {
        use std::fmt::Write as _;
        if self.macro_signature.is_some() {
            return Some(format!("{}; native expression macro", self.name));
        }
        let signature = self.signature.as_ref()?;
        let mut form = String::new();
        if signature.construction {
            form.push_str("instance ");
        }
        let _ = write!(form, "{};", self.name);
        for (index, parameter) in signature.parameters.iter().enumerate() {
            form.push_str(if index == 0 { " " } else { ", " });
            let _ = write!(
                form,
                "{}{} {}{}",
                parameter.name,
                if parameter.optional { "?" } else { "" },
                parameter.value_type,
                if parameter.variadic { "..." } else { "" },
            );
        }
        if let Some(result) = &signature.result {
            let _ = write!(form, " -> {result}");
        }
        Some(form)
    }

    /// Source obligations independent of a particular argument substitution.
    pub fn requirements(&self) -> impl Iterator<Item = &str> {
        [
            self.is_unsafe.then_some("unsafe contract; explicit acknowledgement required"),
            self.chain_only.then_some("chain-only; must terminate within one expression"),
            self.invocation.and_then(|mode| match mode {
                crate::InvocationMode::Mutable => Some("requires mutable access to the original receiver"),
                crate::InvocationMode::Consuming => Some("consumes the receiver"),
                crate::InvocationMode::Shared => None,
            }),
            self.execution.as_deref(),
            self.completion.map(|restriction| match restriction {
                CompletionRestriction::ConditionalFactory => "construction checks the selected inputs; awaiting the result has separate requirements",
                CompletionRestriction::ConstructionOnly => "construction checks the selected inputs; completion is not projected",
                CompletionRestriction::ScopedAwait => "the receiver is lent until this operation completes; await in the same expression",
            }),
        ]
        .into_iter()
        .flatten()
    }

    fn record_methods(
        &mut self,
        projection: &Projection,
        item: &ProjectedItem,
        methods: &[super::ProjectedFunction],
        static_methods: &[super::ProjectedFunction],
    ) {
        let slots = projection.checked_calls.nominal_slots(item);
        let mut overloads = BTreeMap::new();
        // Match the publication order: a name can have both receiver kinds.
        for function in methods.iter().chain(static_methods) {
            let Some(signature) = slots
                .and_then(|slots| slots.members.get(&function.name))
                .and_then(|slots| {
                    if let [slot] = slots.as_slice() {
                        return Some(slot);
                    }
                    let next = overloads.entry(&function.name).or_insert(0);
                    let slot = slots.get(*next);
                    *next += 1;
                    slot
                })
                .and_then(|slot| {
                    projection
                        .checked_calls
                        .member_signature(item, &function.name, slot)
                })
                .and_then(|published| match published {
                    PublishedSignature::Scalar(source) => scalar_signature(source),
                    PublishedSignature::Contract(source, _) => Some(signature(source, false)),
                })
            else {
                continue;
            };
            let origin = function
                .native_path
                .clone()
                .unwrap_or_else(|| format!("{}::{}", item.rust_path, function.name));
            let mut member = NativeInterfaceItem::new(function.name.clone(), origin, None);
            member.record_function(function);
            member.signature = Some(signature);
            self.members
                .entry(member.name.clone())
                .or_default()
                .push(member);
        }
    }

    fn record_function(&mut self, function: &super::ProjectedFunction) {
        self.is_callable = true;
        self.is_unsafe = function.is_unsafe;
        self.chain_only = function.chain_role.is_some();
        self.invocation = function.receiver.map(|receiver| match receiver {
            super::Receiver::MutableBorrow => crate::InvocationMode::Mutable,
            receiver if receiver.consumes() => crate::InvocationMode::Consuming,
            _ => crate::InvocationMode::Shared,
        });
        self.execution = function.execution_requirements.map(|requirements| {
            format!(
                "async Terrane task; runtime context {}; wake support {}; transfer {}",
                requirement_label(requirements.runtime_context),
                requirement_label(requirements.wake_support),
                requirement_label(requirements.transfer),
            )
        });
        self.completion = if let Some(factory) = &function.conditional_factory {
            Some(if factory.awaitability.is_empty() {
                CompletionRestriction::ConstructionOnly
            } else {
                CompletionRestriction::ConditionalFactory
            })
        } else {
            function
                .scoped_await
                .as_ref()
                .map(|_| CompletionRestriction::ScopedAwait)
        };
    }
}

fn scalar_signature(
    source: &terrane_interface_ir::native::CallableSignature,
) -> Option<NativeInterfaceSignature> {
    fn named_type(ty: &terrane_interface_ir::Type) -> Option<&str> {
        match ty {
            terrane_interface_ir::Type::Named(name) => Some(name),
            _ => None,
        }
    }
    Some(NativeInterfaceSignature {
        construction: false,
        parameters: source
            .params
            .iter()
            .map(|parameter| {
                Some(NativeInterfaceParameter {
                    name: parameter.name.clone(),
                    value_type: named_type(&parameter.ty)?.to_owned(),
                    optional: false,
                    variadic: false,
                })
            })
            .collect::<Option<_>>()?,
        result: source
            .result
            .as_ref()
            .and_then(named_type)
            .map(str::to_owned),
        is_static: false,
    })
}

fn published_constructor_signature(
    projection: &Projection,
    item: &ProjectedItem,
    constructor: Option<&super::ProjectedFunction>,
    nominal: Option<&NativeNominal>,
) -> Option<NativeInterfaceSignature> {
    if constructor.is_some() {
        let slot = projection
            .checked_calls
            .nominal_slots(item)?
            .constructor
            .as_ref()?;
        let PublishedSignature::Contract(contract, _) =
            projection
                .checked_calls
                .member_signature(item, "construct", slot)?
        else {
            return None;
        };
        return Some(signature(contract, true));
    }
    RecordBinding::from_item(item)?;
    nominal.map(implicit_record_signature)
}

fn signature(contract: &FunctionContract, construction: bool) -> NativeInterfaceSignature {
    NativeInterfaceSignature {
        construction,
        result: contract.return_type.as_ref().map(signature_type),
        is_static: contract.is_static,
        parameters: contract
            .parameters
            .iter()
            .map(|parameter| NativeInterfaceParameter {
                name: parameter.name.clone(),
                value_type: parameter
                    .value_type
                    .as_ref()
                    .map_or_else(|| "unresolved".to_owned(), signature_type),
                optional: parameter.optional,
                variadic: parameter.variadic,
            })
            .collect(),
    }
}

fn implicit_record_signature(nominal: &NativeNominal) -> NativeInterfaceSignature {
    NativeInterfaceSignature {
        construction: true,
        result: None,
        is_static: false,
        parameters: nominal
            .instance_fields()
            .map(|(name, value_type)| NativeInterfaceParameter {
                name: name.to_owned(),
                value_type: signature_type(value_type),
                optional: false,
                variadic: false,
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
