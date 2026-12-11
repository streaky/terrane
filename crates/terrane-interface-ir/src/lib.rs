//! A Terrane interface with optional source bodies. Rust-only projection gaps are
//! separate from the interface: a Terrane documentation reader need not interpret them.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod rust_surface;
mod rust_types;
mod terrane;
mod yaml_emit;
mod yaml_model;
mod yaml_parse;
pub use rust_surface::{project_rustdoc, project_rustdoc_with_dependencies};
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
    /// Remove optional source bodies from all functions and methods in place.
    ///
    /// Call this on both interfaces before comparing their contracts. Ordinary
    /// equality includes source bodies.
    pub fn strip_bodies(&mut self) {
        for namespace in self.namespaces.values_mut() {
            for declaration in namespace.declarations.values_mut() {
                match &mut declaration.kind {
                    Kind::Function(function) => function.body = None,
                    Kind::Class(owner) | Kind::Interface(owner) => {
                        for method in owner.methods.values_mut() {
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
    Class(Owner),
    Interface(Owner),
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    pub implements: Vec<Type>,
    pub generics: Vec<Generic>,
    pub associated: BTreeSet<String>,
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
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Projection {
    pub interface: Interface,
    pub gaps: Vec<Gap>,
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
