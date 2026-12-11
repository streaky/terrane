//! Native constant declarations, before either consumer chooses a representation.

use rustdoc_types::{Impl, Item, ItemEnum, Type, Visibility};

/// A public inherent Rust constant belongs to the impl's written owner, not
/// necessarily the whole nominal family. `value_type` can refer to that owner as `Self`.
#[derive(Clone, Copy)]
pub struct AssociatedConstant<'a> {
    pub name: &'a str,
    pub owner: &'a Type,
    pub value_type: &'a Type,
    initializer: Option<&'a str>,
}

impl<'a> AssociatedConstant<'a> {
    #[must_use]
    pub fn of(implementation: &'a Impl, item: &'a Item) -> Option<Self> {
        if implementation.trait_.is_some()
            || implementation.is_negative
            || implementation.is_synthetic
            || item.visibility != Visibility::Public
        {
            return None;
        }
        let ItemEnum::AssocConst { type_, value, .. } = &item.inner else {
            return None;
        };
        Some(Self {
            name: item.name.as_deref()?,
            owner: &implementation.for_,
            value_type: type_,
            initializer: value.as_deref().filter(|value| *value != "_"),
        })
    }

    /// Rustdoc emits `_` when it withholds the expression; that is not a value.
    #[must_use]
    pub fn initializer(self) -> Option<&'a str> {
        self.initializer
    }

    /// An applied owner needs qualified-path syntax to produce a value, not a call.
    #[must_use]
    pub fn native_access(self, rendered_owner: &str) -> String {
        let name = self.name;
        if rendered_owner.contains('<') {
            format!("<{rendered_owner}>::{name}")
        } else {
            format!("{rendered_owner}::{name}")
        }
    }
}

#[must_use]
pub fn projected_name(name: &str) -> String {
    name.split('_')
        .map(|segment| {
            if segment.chars().all(|character| character.is_ascii_digit()) {
                format!("n{segment}")
            } else {
                segment.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("-")
}
