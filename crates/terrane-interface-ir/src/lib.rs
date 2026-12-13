//! A Terrane interface with optional source bodies. Rust-only projection gaps are
//! separate from the interface: a Terrane documentation reader need not interpret them.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod descriptor;
mod macros;
pub mod native;
mod rust_surface;
mod rust_types;
mod terrane;
mod yaml_emit;
mod yaml_model;
mod yaml_parse;
pub use descriptor::{Constructor, Field, FieldAccess};
pub use macros::{
    BoundMacro, MacroEvaluation, MacroOperand, MacroResult, MacroSignature, NativeMacroBinding,
    PublicMacro,
};
pub use rust_surface::{
    project_rustdoc, project_rustdoc_macro_bindings, project_rustdoc_with_dependencies,
};
pub use terrane::{read_terrane, render_terrane};

/// One defining document from the root's resolved native graph. Providing the
/// document lets projection follow reexports; it does not grant caller visibility.
pub struct RustdocDependency {
    /// Key in the root document's `external_crates` table.
    pub crate_id: u32,
    pub document: rustdoc_types::Crate,
    /// Absolute Terrane namespace if callers may name this dependency directly.
    pub namespace: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interface {
    pub namespaces: BTreeMap<String, Namespace>,
}

impl Interface {
    /// Remove optional source bodies from functions, methods, and constructors.
    ///
    /// Call this on both interfaces before comparing their contracts. Ordinary
    /// equality includes source bodies.
    pub fn strip_bodies(&mut self) {
        for namespace in self.namespaces.values_mut() {
            for declaration in namespace.declarations.values_mut() {
                match &mut declaration.kind {
                    Kind::Function(function) => function.body = None,
                    Kind::Macro(_) => {}
                    Kind::Class(owner) | Kind::Interface(owner) => {
                        if let Some(constructor) = &mut owner.constructor {
                            constructor.body = None;
                        }
                        for method in owner.methods.values_mut() {
                            method.function.body = None;
                        }
                    }
                    Kind::Enum(enumeration) => {
                        for method in enumeration.methods.values_mut() {
                            method.function.body = None;
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Namespace {
    /// Local binding to its absolute Terrane path, including the imported name.
    pub imports: BTreeMap<String, String>,
    pub declarations: BTreeMap<String, Declaration>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    pub docs: Option<String>,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Function(Function),
    Macro(MacroSignature),
    Class(Owner),
    Interface(Owner),
    Enum(Enum),
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "openness and native capabilities are independent interface facts"
)]
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enum {
    pub generics: Vec<Generic>,
    /// Matching must include a fallback when the public cases are not exhaustive.
    pub open: bool,
    pub comparable: bool,
    pub copyable: bool,
    pub cloneable: bool,
    pub displayable: bool,
    /// Declaration order, independent of the cases' spellings.
    pub variants: Vec<EnumVariant>,
    pub methods: BTreeMap<String, Method>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnumVariant {
    pub name: String,
    pub docs: Option<String>,
    pub shape: EnumVariantShape,
    /// The nominal wrapper accepted and returned by the projected variant operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload_record: Option<Type>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum EnumVariantShape {
    /// A case literal, not an integer discriminant or a zero-field payload record.
    Unit,
    Tuple {
        fields: Vec<Type>,
        /// Single-field constructor input when different from the matched field.
        construct_from: Option<Type>,
        /// Single-field consuming extraction when different from the matched field.
        extract_as: Option<Type>,
    },
    Named(Vec<Param>),
}

impl EnumVariantShape {
    pub(crate) fn types(&self) -> impl Iterator<Item = &Type> {
        let (positional, named, construct_from, extract_as) = match self {
            Self::Unit => (&[][..], &[][..], None, None),
            Self::Tuple {
                fields,
                construct_from,
                extract_as,
            } => (
                fields.as_slice(),
                &[][..],
                construct_from.as_ref(),
                extract_as.as_ref(),
            ),
            Self::Named(fields) => (&[][..], fields.as_slice(), None, None),
        };
        positional
            .iter()
            .chain(named.iter().map(|field| &field.ty))
            .chain(construct_from)
            .chain(extract_as)
    }

    pub(crate) fn for_each_type_mut(&mut self, mut visit: impl FnMut(&mut Type)) {
        match self {
            Self::Unit => {}
            Self::Tuple {
                fields,
                construct_from,
                extract_as,
            } => {
                fields
                    .iter_mut()
                    .chain(construct_from)
                    .chain(extract_as)
                    .for_each(visit);
            }
            Self::Named(fields) => fields.iter_mut().for_each(|field| visit(&mut field.ty)),
        }
    }
}

impl Enum {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let mut parameters = BTreeSet::new();
        for generic in &self.generics {
            if !terrane::declaration_name(&generic.name) || !parameters.insert(&generic.name) {
                return Err(format!(
                    "invalid or duplicate enum generic `{}`",
                    generic.name
                ));
            }
        }
        let mut names = BTreeSet::new();
        for variant in &self.variants {
            if !terrane::declaration_name(&variant.name) || !names.insert(variant.name.as_str()) {
                return Err(format!(
                    "invalid or duplicate enum variant `{}`",
                    variant.name
                ));
            }
            if let Some(record) = &variant.payload_record {
                let aggregate = match &variant.shape {
                    EnumVariantShape::Unit => false,
                    EnumVariantShape::Tuple { fields, .. } => fields.len() != 1,
                    EnumVariantShape::Named(_) => true,
                };
                if !aggregate || !matches!(record, Type::Named(_) | Type::Apply(_, _)) {
                    return Err(format!(
                        "enum variant `{}`: only aggregate payloads may have a nominal payload record",
                        variant.name
                    ));
                }
            }
            match &variant.shape {
                EnumVariantShape::Tuple {
                    fields,
                    construct_from,
                    extract_as,
                } if fields.len() != 1 && (construct_from.is_some() || extract_as.is_some()) => {
                    return Err(format!(
                        "enum variant `{}`: boundary types require exactly one positional field",
                        variant.name
                    ));
                }
                EnumVariantShape::Named(fields) => {
                    let mut names = BTreeSet::new();
                    for field in fields {
                        if !terrane::declaration_name(&field.name)
                            || !names.insert(field.name.as_str())
                        {
                            return Err(format!(
                                "enum variant `{}`: invalid or duplicate field `{}`",
                                variant.name, field.name
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        for (name, method) in &self.methods {
            if !terrane::function_name(name)
                || method.function.receiver == Receiver::Free
                || (method.function.receiver == Receiver::Static && names.contains(name.as_str()))
            {
                return Err(format!("invalid or conflicting enum method `{name}`"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    pub implements: Vec<Type>,
    pub generics: Vec<Generic>,
    pub associated: BTreeSet<String>,
    /// Exposed storage in public declaration order; never keyed by field name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// Explicit construction, when present; not an ordinary method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constructor: Option<Constructor>,
    pub methods: BTreeMap<String, Method>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Method {
    pub docs: Option<String>,
    pub function: Function,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Function {
    pub receiver: Receiver,
    pub generics: Vec<Generic>,
    pub params: Vec<Param>,
    pub result: Option<Type>,
    pub throws: Option<Type>,
    pub is_async: bool,
    /// Source for a top-level function or class method, indented relative to its
    /// first nonblank line. Lines are separated by LF, with no terminal LF.
    /// `None` is signature-only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Receiver {
    Free,
    Static,
    Shared,
    Mutable,
    Consuming,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generic {
    pub name: String,
    pub bounds: Vec<Type>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Param {
    pub name: String,
    pub ty: Type,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Type {
    Named(String),
    Apply(String, Vec<Type>),
    Associated(Box<Type>, String),
    Ref(Box<Type>),
    MutRef(Box<Type>),
    Optional(Box<Type>),
    List(Box<Type>),
    Callable(Box<CallableType>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallableType {
    pub parameters: Vec<Type>,
    pub result: Option<Type>,
    pub throws: Option<Type>,
    pub mode: CallableMode,
    pub is_async: bool,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CallableMode {
    #[default]
    Shared,
    Mutable,
    Once,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Projection {
    pub interface: Interface,
    pub gaps: Vec<Gap>,
    /// Native selection candidates; never declarations or executable bindings.
    #[serde(skip_serializing_if = "native::requirements::NativeRequirements::is_empty")]
    pub requirements: native::requirements::NativeRequirements,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gap {
    pub path: String,
    pub reason: String,
}

/// Write the ordered native path/reason records using the same YAML scalar rules as interfaces.
///
/// # Errors
///
/// Returns an error if the gap records cannot be encoded in the YAML profile.
pub fn write_gap_report(gaps: &[Gap]) -> Result<String, String> {
    let records = serde_json::to_value(gaps).map_err(|err| err.to_string())?;
    yaml_emit::emit(&records)
}

/// Serialize native candidate requirements separately from admitted declarations.
///
/// # Errors
/// Returns an error if the records exceed the supported YAML profile.
pub fn write_native_requirements(
    requirements: &native::requirements::NativeRequirements,
) -> Result<String, String> {
    yaml_emit::emit(&serde_json::json!({
        "format": "terrane-native-requirements/1",
        "requirements": requirements,
    }))
}

/// Decode candidate evidence. A successful decode is not native selection.
///
/// # Errors
/// Rejects unsupported versions and malformed records.
pub fn read_native_requirements(
    input: &str,
) -> Result<native::requirements::NativeRequirements, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Artifact {
        format: String,
        requirements: native::requirements::NativeRequirements,
    }
    let record: Artifact =
        serde_json::from_value(yaml_parse::parse(input)?).map_err(|error| error.to_string())?;
    if record.format != "terrane-native-requirements/1" {
        return Err(format!(
            "unsupported native requirements format: {}",
            record.format
        ));
    }
    Ok(record.requirements)
}

/// Write the deterministic, human-readable Terrane interface YAML profile.
///
/// # Errors
///
/// Returns an error if the interface cannot be encoded in the YAML profile.
pub fn write_artifact(ir: &Interface) -> Result<String, String> {
    yaml_emit::emit(&yaml_model::encode(ir)?)
}

/// Read one strict YAML interface document. Scalar meaning comes from the IR field,
/// not implicit YAML scalar resolution. Native gap reports are separate.
///
/// # Errors
///
/// Returns an error for malformed YAML, unsupported YAML features, or invalid interface data.
pub fn read_artifact(input: &str) -> Result<Interface, String> {
    yaml_model::decode(yaml_parse::parse(input)?)
}

pub(crate) fn has_non_lf_line_breaks(text: &str) -> bool {
    text.contains(['\r', '\x0b', '\x0c', '\u{85}', '\u{2028}', '\u{2029}'])
}

pub(crate) fn validate_body(body: &str) -> Result<(), String> {
    if has_non_lf_line_breaks(body) {
        return Err("source body must use LF line breaks".into());
    }
    if body.ends_with('\n') {
        return Err("source body must not end with LF".into());
    }
    let indented = terrane::leading_body_code_is_indented(body).ok_or_else(|| {
        "source body must not be empty or whitespace-only or contain only comments".to_owned()
    })?;
    if indented {
        return Err("source body's first code line must be unindented".into());
    }
    Ok(())
}
