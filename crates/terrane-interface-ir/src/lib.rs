//! A source-independent Terrane interface. Rust-only projection gaps are separate
//! from the interface: a Terrane documentation reader need not interpret them.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod rust_surface;
mod rust_types;
mod terrane;
pub use rust_surface::project_rustdoc;
pub use terrane::{read_terrane, render_terrane};

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interface {
    pub namespaces: BTreeMap<String, Namespace>,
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

/// Versioned wire envelope, separate from producer metadata and projection gaps.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Artifact<T> {
    format: Format,
    interface: T,
}

#[derive(Serialize, Deserialize)]
enum Format {
    #[serde(rename = "terrane-interface/1")]
    V1,
}

/// Encode a deterministic artifact for tooling, independent of its producer.
pub fn write_artifact(ir: &Interface) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&Artifact {
        format: Format::V1,
        interface: ir,
    })
}

/// Read a versioned artifact, rejecting unknown formats rather than guessing semantics.
pub fn read_artifact(input: &str) -> Result<Interface, serde_json::Error> {
    serde_json::from_str::<Artifact<Interface>>(input).map(|a| a.interface)
}

pub(crate) use terrane::identifier as valid_ident;
