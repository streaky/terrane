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
        let mixed_factories = package.units.iter().any(|unit| {
            unit.local_functions()
                .any(|method| method.static_class_result == StaticClassResult::Mixed)
        });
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
            // A mixed factory returns the nominal base even when a branch
            // constructs the effective class. Its inherited body supplies a
            // real upcast even when no caller writes that conversion.
            if mixed_factories && class.base.is_some() {
                for method in super::effective_object_methods(&package.units[unit], class) {
                    if method.static_class_result == StaticClassResult::Mixed
                        && let Some(owner) = &method.owner_identity
                        && owner != child
                        && classes.contains_key(owner)
                    {
                        children
                            .entry(owner.clone())
                            .or_default()
                            .insert((unit, index));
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

/// The declaration selected in a base-class slot must admit every error
/// produced by an override. Use nominal edges here: the physical carrier
/// inventory can still gain cross-namespace upcasts during final validation.
pub(in crate::semantics) fn override_effect_edges(
    package: &SemanticPackage,
) -> BTreeSet<(Span, Span)> {
    let classes = package
        .units
        .iter()
        .flat_map(|unit| {
            unit.descriptors
                .iter()
                .filter(|class| {
                    class.kind == ObjectKind::Class && class.span.file == unit.source.id()
                })
                .map(move |class| (&class.identity, (unit, class)))
        })
        .collect::<BTreeMap<_, _>>();
    let mut edges = BTreeSet::new();
    for (unit, class) in classes.values().copied() {
        if class.traits.is_empty() && class.methods.is_empty() {
            continue;
        }
        let Some((base_unit, base)) = class
            .base
            .as_ref()
            .and_then(|base| classes.get(base))
            .copied()
        else {
            continue;
        };
        let methods = super::effective_object_methods(unit, class)
            .into_iter()
            .filter(|method| {
                !method.is_static && !matches!(method.name.as_str(), "construct" | "destruct")
            })
            .map(|method| ((method.name.as_str(), method.is_unsafe), method.span))
            .collect::<BTreeMap<_, _>>();
        for inherited in super::effective_object_methods(base_unit, base)
            .into_iter()
            .filter(|method| !method.is_static)
        {
            if let Some(&overriding) = methods.get(&(inherited.name.as_str(), inherited.is_unsafe))
                && inherited.span != overriding
            {
                edges.insert((inherited.span, overriding));
            }
        }
    }
    edges
}
