//! Authored static storage is allocated per effective class, not per declaration.
//! Ordinary reads and writes retain a slot or an offset into the class whose
//! body is being emitted. Native constants do not allocate storage.
use std::collections::{BTreeMap, HashMap};

use super::{
    DescriptorContract, EffectiveObjectField, ObjectIdentity, ObjectKind, SemanticPackage,
    SemanticUnit, class_designator_identity, diagnostics::node_text,
    objects::effective_fields_matching, ungrouped_expression,
};
use crate::{
    Span,
    rust_interop::projection::ProjectedConstant,
    syntax::{SyntaxKind, SyntaxNode},
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSlotId(pub(crate) usize);

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StaticLayout {
    first: usize,
    len: usize,
}

impl StaticLayout {
    pub(crate) fn is_empty(self) -> bool {
        self.len == 0
    }

    pub(crate) fn slots(self) -> impl ExactSizeIterator<Item = StaticSlotId> {
        (self.first..self.first + self.len).map(StaticSlotId)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticAccess {
    pub(crate) lexical: StaticSlotId,
    self_offset: Option<usize>,
}

impl StaticAccess {
    pub(crate) fn resolve(self, current: StaticLayout) -> StaticSlotId {
        let Some(offset) = self.self_offset else {
            return self.lexical;
        };
        // Composition installs the base first and replaces overrides in place.
        // Derived classes therefore preserve the entire base slot prefix.
        assert!(
            offset < current.len,
            "effective class must contain its inherited slot"
        );
        StaticSlotId(current.first + offset)
    }
}

#[derive(Clone, Copy, Debug)]
struct FieldPosition {
    unit: usize,
    owner: usize,
    field: usize,
}

#[derive(Debug, Default)]
pub(crate) struct StaticSlots {
    layouts: BTreeMap<ObjectIdentity, StaticLayout>,
    declarations: Vec<(ObjectIdentity, FieldPosition)>,
    // A native constant has no lexical slot from which to derive an offset.
    // Only a source class that replaces one needs an entry here.
    projected_overrides: HashMap<usize, HashMap<String, StaticSlotId>>,
}

impl StaticSlots {
    pub(crate) fn layout(&self, owner: &ObjectIdentity) -> StaticLayout {
        self.layouts.get(owner).copied().unwrap_or_default()
    }

    pub(crate) fn projected_override(
        &self,
        owner: &ObjectIdentity,
        name: &str,
    ) -> Option<StaticSlotId> {
        let first = self.layouts.get(owner)?.first;
        self.projected_overrides.get(&first)?.get(name).copied()
    }

    pub(crate) fn declarations<'a>(
        &'a self,
        package: &'a SemanticPackage,
    ) -> impl ExactSizeIterator<Item = (&'a ObjectIdentity, EffectiveObjectField<'a>)> {
        self.declarations
            .iter()
            .map(move |(owner, source)| (owner, source.get(package)))
    }

    pub(crate) fn field<'a>(
        &self,
        package: &'a SemanticPackage,
        id: StaticSlotId,
    ) -> EffectiveObjectField<'a> {
        self.declarations[id.0].1.get(package)
    }
}

impl SemanticPackage {
    fn static_root<'a>(&'a self, mut object: &'a DescriptorContract) -> &'a DescriptorContract {
        while let Some(base) = &object.base {
            let Some(parent) = self.find_nominal_descriptor(base, |_| true) else {
                break;
            };
            object = parent;
        }
        object
    }

    pub(crate) fn projected_constant(
        &self,
        object: &DescriptorContract,
        name: &str,
    ) -> Option<&ProjectedConstant> {
        let owner = &self.static_root(object).identity;
        self.projection.constant_for_native(
            &owner.namespace,
            &owner.name,
            owner.native_projection.as_deref(),
            name,
        )
    }
}

impl FieldPosition {
    fn get(self, package: &SemanticPackage) -> EffectiveObjectField<'_> {
        let unit = &package.units[self.unit];
        let owner = &unit.descriptors[self.owner];
        EffectiveObjectField {
            unit,
            owner,
            field: &owner.fields[self.field],
        }
    }
}

impl SemanticUnit {
    pub(crate) fn static_access(&self, node: &SyntaxNode) -> Option<StaticAccess> {
        let node = ungrouped_expression(node);
        if node.kind != SyntaxKind::StaticMemberExpression {
            return None;
        }
        self.static_accesses.get(&node.span).copied()
    }
}

type SlotNames<'a> = HashMap<&'a str, HashMap<(&'a str, &'a str, bool), (StaticSlotId, usize)>>;

fn declarations(
    package: &SemanticPackage,
) -> impl Iterator<Item = (usize, usize, &DescriptorContract)> {
    package
        .units
        .iter()
        .enumerate()
        .filter(|(_, unit)| !(unit.bundled && unit.namespace.starts_with("/deps/")))
        .flat_map(|(unit, source)| {
            source
                .descriptors
                .iter()
                .enumerate()
                .filter_map(move |(owner, object)| {
                    (object.span.file == source.source.id()
                        && object.name == object.identity.name
                        // Traits cannot declare `static`, but a `constant` field
                        // also needs a source position for each using class.
                        && matches!(object.kind, ObjectKind::Class | ObjectKind::Trait)
                        && object.identity.native_projection.is_none())
                    .then_some((unit, owner, object))
                })
        })
}

/// Bind after normalization and lexical binding inference, before ownership checks.
/// Positions refer to the canonical source, never to a unit's imported alias copy.
pub(super) fn register(package: &mut SemanticPackage) {
    let mut sources = HashMap::new();
    for (unit, owner, object) in declarations(package) {
        for (field, declaration) in object.fields.iter().enumerate() {
            if declaration.is_static {
                sources.insert(declaration.span, FieldPosition { unit, owner, field });
            }
        }
    }
    if sources.is_empty() {
        return;
    }
    let mut slots = StaticSlots::default();
    let mut names = SlotNames::new();
    for (_, _, object) in declarations(package) {
        if object.kind != ObjectKind::Class
            || (object.base.is_none()
                && object.traits.is_empty()
                && !object.fields.iter().any(|f| f.is_static))
        {
            continue;
        }
        let owner = &object.identity;
        let first = slots.declarations.len();
        let native_base = object
            .base
            .as_ref()
            .map(|_| package.static_root(object))
            .filter(|root| root.identity.namespace.starts_with("/deps/"));
        // Native constants have no slot. Exclude them before composition, so
        // the first authored replacement appends rather than shifting a base slot.
        for field in effective_fields_matching(package, object, |field| {
            field.is_static && !field.is_projected_constant()
        }) {
            let position = sources[&field.span];
            let id = StaticSlotId(slots.declarations.len());
            if native_base.is_some_and(|base| base.static_members.contains(&field.name)) {
                slots
                    .projected_overrides
                    .entry(first)
                    .or_default()
                    .insert(field.name.clone(), id);
            }
            names
                .entry(&field.field.name)
                .or_default()
                .insert(owner.nominal_key(), (id, id.0 - first));
            slots.declarations.push((owner.clone(), position));
        }
        let len = slots.declarations.len() - first;
        if len != 0 {
            slots
                .layouts
                .insert(owner.clone(), StaticLayout { first, len });
        }
    }
    if names.is_empty() {
        return;
    }
    let uses = package
        .units
        .iter()
        .map(|unit| bind_unit(unit, &names))
        .collect::<Vec<_>>();
    for (unit, accesses) in package.units.iter_mut().zip(uses) {
        unit.static_accesses = accesses;
    }
    package.static_slots = std::sync::Arc::new(slots);
}

fn bind_unit(unit: &SemanticUnit, names: &SlotNames<'_>) -> HashMap<Span, StaticAccess> {
    let mut accesses = HashMap::new();
    let mut pending = vec![&unit.tree.root];
    while let Some(node) = pending.pop() {
        pending.extend(&node.children);
        if node.kind != SyntaxKind::StaticMemberExpression {
            continue;
        }
        let [receiver, member] = node.children.as_slice() else {
            continue;
        };
        let Some(owners) = names.get(node_text(&unit.source, member)) else {
            continue;
        };
        let Some(identity) = class_designator_identity(unit, receiver) else {
            continue;
        };
        let Some(&(lexical, offset)) = owners.get(&identity.nominal_key()) else {
            continue;
        };
        let self_offset = receiver
            .type_designator_head()
            .is_some_and(|head| node_text(&unit.source, head) == "self")
            .then_some(offset);
        accesses.insert(
            node.span,
            StaticAccess {
                lexical,
                self_offset,
            },
        );
    }
    accesses
}
