//! Class carriers contain namespace-local descendants and subtypes explicitly
//! converted into them. Merely loading another namespace cannot add a variant.
use super::super::prelude::*;
use std::sync::{Arc, Mutex};

pub(in crate::semantics) type ClassUpcasts = Mutex<BTreeSet<(ObjectIdentity, ObjectIdentity)>>;

type ClassPosition = (usize, usize);

#[derive(Debug)]
pub(in crate::semantics) struct ClassDispatch {
    children: BTreeMap<ObjectIdentity, BTreeSet<ClassPosition>>,
}

pub(in crate::semantics) fn record_class_upcast(
    unit: &SemanticUnit,
    expected: &ValueType,
    actual: &ValueType,
) {
    match (expected, actual) {
        (_, ValueType::Union(arms)) => {
            for arm in arms {
                record_class_upcast(unit, expected, arm);
            }
        }
        (ValueType::Union(arms), _) => {
            if let Some(arm) = arms
                .iter()
                .find(|arm| value_types_compatible(&unit.descriptors, arm, actual))
            {
                record_class_upcast(unit, arm, actual);
            }
        }
        (ValueType::Object(base), ValueType::Object(child))
            // Aliases and re-exports can name the same native storage from
            // different namespaces without following any inheritance edge.
            if !value_types_compatible(&[], expected, actual) =>
        {
            unit.class_upcasts
                .get_or_init(Arc::default)
                .lock()
                .expect("class upcast inventory lock")
                .insert((base.clone(), child.clone()));
        }
        _ => {}
    }
}

impl ClassDispatch {
    fn new(package: &SemanticPackage) -> Self {
        let classes = package
            .units
            .iter()
            .enumerate()
            .flat_map(|(unit_index, unit)| {
                unit.descriptors
                    .iter()
                    .enumerate()
                    .filter(move |(_, object)| {
                        object.span.file == unit.source.id() && object.kind == ObjectKind::Class
                    })
                    .map(move |(index, object)| (&object.identity, (unit_index, index)))
            })
            .collect::<BTreeMap<_, _>>();
        let mut children = BTreeMap::<_, BTreeSet<_>>::new();
        let mut factory_carriers = BTreeMap::new();
        if classes.iter().any(|(&identity, &(unit, index))| {
            package.units[unit].descriptors[index]
                .base
                .as_ref()
                .is_some_and(|base| base.namespace != identity.namespace)
        }) {
            for unit in &package.units {
                let methods = unit
                    .local_functions()
                    .filter(|method| method.is_static && method.owner_identity.is_some())
                    .map(|method| (method.span, method))
                    .collect::<BTreeMap<_, _>>();
                if methods.is_empty() {
                    continue;
                }
                let mut pending = vec![&unit.tree.root];
                while let Some(node) = pending.pop() {
                    if node.kind == SyntaxKind::FunctionDeclaration {
                        if let Some(&method) = methods.get(&node.span)
                            && let Some(body) = node
                                .children
                                .iter()
                                .find(|child| child.kind == SyntaxKind::Block)
                        {
                            let carriers =
                                super::static_factory_carriers(package, unit, method, body);
                            if !carriers.is_empty() {
                                factory_carriers.insert(method.span, carriers);
                            }
                        }
                    } else {
                        pending.extend(&node.children);
                    }
                }
            }
        }
        for (&child, &(unit, index)) in &classes {
            let class = &package.units[unit].descriptors[index];
            if let Some(base) = &class.base
                && base.namespace == child.namespace
                && classes.contains_key(base)
            {
                children
                    .entry(base.clone())
                    .or_default()
                    .insert((unit, index));
            }
            if !factory_carriers.is_empty() && class.base.is_some() {
                for method in super::effective_object_methods(&package.units[unit], class) {
                    if let Some(carriers) = factory_carriers.get(&method.span) {
                        for owner in carriers {
                            if owner != child && classes.contains_key(owner) {
                                children
                                    .entry(owner.clone())
                                    .or_default()
                                    .insert((unit, index));
                            }
                        }
                    }
                }
            }
        }
        for unit in &package.units {
            let Some(upcasts) = unit.class_upcasts.get() else {
                continue;
            };
            for (base, child) in &*upcasts.lock().expect("class upcast inventory lock") {
                if classes.contains_key(base)
                    && let Some(&position) = classes.get(child)
                {
                    children.entry(base.clone()).or_default().insert(position);
                }
            }
        }
        Self { children }
    }
}

impl SemanticPackage {
    pub(in crate::semantics) fn class_dispatch_edges(
        &self,
    ) -> impl Iterator<Item = (&ObjectIdentity, &DescriptorContract)> {
        self.class_dispatch
            .get_or_init(|| Arc::new(ClassDispatch::new(self)))
            .children
            .iter()
            .flat_map(move |(base, children)| {
                children
                    .iter()
                    .map(move |&(unit, index)| (base, &self.units[unit].descriptors[index]))
            })
    }

    pub(crate) fn class_has_dispatch_variants(&self, class: &ObjectIdentity) -> bool {
        self.class_dispatch
            .get_or_init(|| Arc::new(ClassDispatch::new(self)))
            .children
            .contains_key(class)
    }

    pub(crate) fn class_dispatch_descendants(
        &self,
        class: &ObjectIdentity,
    ) -> Vec<&DescriptorContract> {
        let index = self
            .class_dispatch
            .get_or_init(|| Arc::new(ClassDispatch::new(self)));
        let Some(children) = index.children.get(class) else {
            return Vec::new();
        };
        let mut pending = Vec::from_iter(children.iter().copied());
        let mut visited = BTreeSet::new();
        let mut descendants = Vec::new();
        while let Some(position @ (unit, index_in_unit)) = pending.pop() {
            if !visited.insert(position) {
                continue;
            }
            let child = &self.units[unit].descriptors[index_in_unit];
            descendants.push(child);
            if let Some(children) = index.children.get(&child.identity) {
                pending.extend(children.iter().copied());
            }
        }
        descendants.sort_unstable_by(|left, right| left.identity.cmp(&right.identity));
        descendants
    }
}

/// A composed method body can back unrelated virtual slots. Qualify inherited
/// trait methods by the receiving class declaration, not by a type application.
pub(in crate::semantics) type TraitSlot = (Span, Span);
pub(in crate::semantics) type TraitSlotEffects = BTreeMap<TraitSlot, BTreeSet<String>>;

#[derive(Default)]
pub(in crate::semantics) struct OverrideEffectEdges {
    pub(in crate::semantics) declarations: BTreeMap<Span, BTreeSet<TraitSlot>>,
    pub(in crate::semantics) traits: BTreeMap<TraitSlot, BTreeSet<TraitSlot>>,
}

impl OverrideEffectEdges {
    /// A concrete class future can run any override of its selected slot.
    /// A trait body, unlike a class declaration, may back unrelated slots.
    pub(in crate::semantics) fn visit_overrides(
        &self,
        unit: &SemanticUnit,
        head: &SyntaxNode,
        method: &FunctionContract,
        mut visit: impl FnMut(Span),
    ) {
        let Some(children) = self.declarations.get(&method.span).or_else(|| {
            if self.traits.is_empty() {
                return None;
            }
            let receiver =
                super::super::namespaces::instance_call_identity(unit, head.children.first()?)?;
            self.traits.get(&trait_slot(unit, &receiver, method)?)
        }) else {
            return;
        };
        let mut pending = Vec::from_iter(children);
        while let Some(slot) = pending.pop() {
            if slot.1 != method.span {
                visit(slot.1);
            }
            if let Some(children) = self
                .declarations
                .get(&slot.1)
                .or_else(|| self.traits.get(slot))
            {
                pending.extend(children);
            }
        }
    }

    pub(in crate::semantics) fn trait_slots_bottom_up(&self) -> Vec<TraitSlot> {
        let mut ordered = Vec::with_capacity(self.traits.len());
        let mut visited = BTreeSet::new();
        let mut pending = Vec::new();
        for &slot in self.traits.keys() {
            if visited.contains(&slot) {
                continue;
            }
            pending.push((slot, false));
            while let Some((slot, expanded)) = pending.pop() {
                if expanded {
                    ordered.push(slot);
                } else if visited.insert(slot)
                    && let Some(children) = self.traits.get(&slot)
                {
                    pending.push((slot, true));
                    pending.extend(children.iter().map(|&child| (child, false)));
                }
            }
        }
        ordered
    }
}

impl SemanticUnit {
    pub(crate) fn has_trait_slot_effects(&self) -> bool {
        !self.trait_slot_effects.is_empty()
    }

    pub(crate) fn trait_slot_errors(
        &self,
        receiver: &ObjectIdentity,
        method: &FunctionContract,
    ) -> Option<&BTreeSet<String>> {
        if self.trait_slot_effects.is_empty() {
            return None;
        }
        let slot = trait_slot(self, receiver, method)?;
        self.trait_slot_effects.get(&slot)
    }

    pub(crate) fn trait_call_throws(&self, callee: &SyntaxNode, method: &FunctionContract) -> bool {
        if self.trait_slot_effects.is_empty() || method.is_static {
            return false;
        }
        let Some(member) = callee.type_designator_head() else {
            return false;
        };
        member.kind == SyntaxKind::MemberExpression
            && member.children.first().is_some_and(|receiver| {
                super::super::namespaces::instance_call_identity(self, receiver)
                    .is_some_and(|identity| self.trait_slot_errors(&identity, method).is_some())
            })
    }
}

impl SemanticPackage {
    pub(crate) fn trait_carrier_throws(
        &self,
        unit: &SemanticUnit,
        receiver: &ValueType,
        method: &FunctionContract,
    ) -> bool {
        match receiver {
            ValueType::Reference(item)
            | ValueType::MutableReference(item)
            | ValueType::SharedReference(item) => {
                self.trait_carrier_throws(unit, item.value_type_ref(), method)
            }
            ValueType::Object(identity) => {
                unit.trait_slot_errors(identity, method).is_some()
                    && self
                        .find_nominal_descriptor(identity, |object| {
                            object.kind == ObjectKind::Class
                        })
                        .is_some_and(|class| self.class_has_dispatch_variants(&class.identity))
            }
            _ => false,
        }
    }
}

pub(in crate::semantics) fn trait_slot(
    unit: &SemanticUnit,
    receiver: &ObjectIdentity,
    method: &FunctionContract,
) -> Option<TraitSlot> {
    if method.is_static {
        return None;
    }
    let class = super::super::member_inference::descriptor_contract(unit, receiver)?;
    (class.kind == ObjectKind::Class).then_some((class.span, method.span))
}

fn dispatchable_methods<'a>(
    unit: &'a SemanticUnit,
    class: &DescriptorContract,
) -> BTreeMap<(&'a str, bool), &'a FunctionContract> {
    super::effective_object_methods(unit, class)
        .into_iter()
        .filter(|method| {
            !method.is_static && !matches!(method.name.as_str(), "construct" | "destruct")
        })
        .map(|method| ((method.name.as_str(), method.is_unsafe), method))
        .collect()
}

/// Include every overriding body when checking escaping errors and async
/// transfer. The physical carrier inventory can still gain cross-namespace
/// upcasts during final validation, so both analyses need nominal edges.
pub(in crate::semantics) fn override_effect_edges(
    package: &SemanticPackage,
) -> OverrideEffectEdges {
    let classes = package
        .units
        .iter()
        .flat_map(|unit| {
            unit.descriptors
                .iter()
                .filter(|class| {
                    class.kind == ObjectKind::Class && class.span.file == unit.source.id()
                })
                .map(move |class| (class.identity.nominal_key(), (unit, class)))
        })
        .collect::<BTreeMap<_, _>>();
    let mut edges = OverrideEffectEdges::default();
    let parent =
        |class: &DescriptorContract| classes.get(&class.base.as_ref()?.nominal_key()).copied();
    for (unit, class) in classes.values().copied() {
        if class.methods.is_empty() && class.traits.is_empty() {
            continue;
        }
        let Some((base_unit, base)) = parent(class) else {
            continue;
        };
        let child_methods = dispatchable_methods(unit, class);
        for (name, inherited) in dispatchable_methods(base_unit, base) {
            let Some(overriding) = child_methods.get(&name) else {
                continue;
            };
            if inherited.span == overriding.span {
                continue;
            }
            let overriding = (class.span, overriding.span);
            if inherited
                .owner_identity
                .as_ref()
                .and_then(|owner| {
                    super::super::member_inference::descriptor_contract(base_unit, owner)
                })
                .is_some_and(|owner| owner.kind == ObjectKind::Trait)
            {
                edges
                    .traits
                    .entry((base.span, inherited.span))
                    .or_default()
                    .insert(overriding);
                // Materialize inherited slots only along paths that actually
                // have an override, and share each path prefix across siblings.
                let mut class = base;
                while let Some((parent_unit, ancestor)) = parent(class) {
                    if (!class.traits.is_empty() || class.methods.contains(name.0))
                        && super::super::member_inference::object_method_contract_with_safety(
                            parent_unit,
                            &ancestor.identity,
                            name.0,
                            false,
                            name.1,
                        )
                        .is_none_or(|method| method.span != inherited.span)
                    {
                        break;
                    }
                    if !edges
                        .traits
                        .entry((ancestor.span, inherited.span))
                        .or_default()
                        .insert((class.span, inherited.span))
                    {
                        break;
                    }
                    class = ancestor;
                }
            } else {
                edges
                    .declarations
                    .entry(inherited.span)
                    .or_default()
                    .insert(overriding);
            }
        }
    }
    edges
}
