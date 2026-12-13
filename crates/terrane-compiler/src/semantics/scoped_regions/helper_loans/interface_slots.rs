//! Closed-world source interface slots. Use the same implementation selection
//! as conformance checking, including inherited methods and safe/unsafe pairs.
use super::{
    FunctionContract, ObjectIdentity, ObjectKind, SemanticPackage, Span, aggregate_loans,
    writer_item,
};
use crate::semantics::objects::{effective_method, effective_object_interfaces};
use std::collections::BTreeMap;

pub(super) fn collect(package: &SemanticPackage) -> Vec<(ObjectIdentity, Span, Vec<Span>)> {
    let mut slots = BTreeMap::<_, Vec<(&FunctionContract, Vec<Span>)>>::new();
    for unit in package.units.iter().filter(|unit| !unit.bundled) {
        for interface in unit.descriptors.iter().filter(|object| {
            object.kind == ObjectKind::Interface && object.span.file == unit.source.id()
        }) {
            for method in unit.functions.iter().filter(|method| {
                !method.is_static
                    && !method.is_async
                    && method.owner_identity.as_ref() == Some(&interface.identity)
            }) {
                if method
                    .return_type
                    .as_ref()
                    .is_some_and(|ty| aggregate_loans::may_contain_loan(package, ty, false))
                    || method
                        .parameters
                        .iter()
                        .filter_map(writer_item)
                        .any(|ty| aggregate_loans::may_contain_loan(package, ty, false))
                {
                    slots
                        .entry(interface.identity.base())
                        .or_default()
                        .push((method, Vec::new()));
                }
            }
        }
    }
    if slots.is_empty() {
        return Vec::new();
    }
    for unit in package.units.iter().filter(|unit| !unit.bundled) {
        for class in unit.descriptors.iter().filter(|object| {
            object.kind == ObjectKind::Class
                && object.span.file == unit.source.id()
                && (!object.interfaces.is_empty() || object.base.is_some())
        }) {
            for identity in effective_object_interfaces(package, class) {
                let Some(methods) = slots.get_mut(&identity.base()) else {
                    continue;
                };
                for (slot, bodies) in methods {
                    if let Some(body) = effective_method(unit, class, &slot.name, slot.is_unsafe) {
                        bodies.push(body.span);
                    }
                }
            }
        }
    }
    slots
        .into_values()
        .flatten()
        .filter_map(|(slot, bodies)| {
            (!bodies.is_empty()).then(|| (slot.owner_identity.clone().unwrap(), slot.span, bodies))
        })
        .collect()
}
