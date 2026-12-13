//! Ordered class storage and explicit construction contracts.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::{Owner, Param, Type};

/// An exposed instance field, static field, or class constant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub name: String,
    /// `Optional` at the outermost level marks an omittable native
    /// construction field. Nested `Optional` describes payloads only.
    pub ty: Type,
    pub access: FieldAccess,
    pub docs: Option<String>,
}

/// Instance and static storage are writable; a constant is read-only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FieldAccess {
    Instance,
    Static,
    Constant,
}

/// An explicit `construct` declaration, distinct from methods and from
/// construction inferred from an ordered list of instance fields.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constructor {
    pub docs: Option<String>,
    pub params: Vec<Param>,
    pub throws: Option<Type>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

pub(crate) fn validate(owner: &Owner, is_interface: bool) -> Result<(), String> {
    if is_interface && (!owner.fields.is_empty() || owner.constructor.is_some()) {
        return Err("interface declarations cannot have fields or constructors".into());
    }
    if owner.methods.contains_key("construct") {
        return Err("declare `construct` as a constructor, not a method".into());
    }
    let mut names = BTreeSet::new();
    for field in &owner.fields {
        if !names.insert(&field.name) {
            return Err(format!("duplicate field `{}`", field.name));
        }
    }
    if let Some(constructor) = &owner.constructor {
        names.clear();
        for param in &constructor.params {
            if !names.insert(&param.name) {
                return Err(format!("duplicate constructor parameter `{}`", param.name));
            }
        }
    }
    Ok(())
}
