use super::{
    BTreeMap, BTreeSet, SemanticPackage, SemanticUnit, Span, SyntaxKind, SyntaxNode, TypedBinding,
    ValueType, lexical_reference_declaration, node_text, retargetable_reference,
};

#[derive(Default)]
struct UseEnds {
    any: Option<Span>,
    direct: Option<Span>,
}

impl UseEnds {
    fn record(&mut self, origin: Span, site: Span, closure: usize) {
        if self.any.is_none_or(|last| last.start <= site.start) {
            self.any = Some(site);
        }
        // Captures keep the callable's carrier live; a lexical
        // read inside it is not itself a direct use.
        if closure <= origin.start
            && site.start >= origin.end
            && self.direct.is_none_or(|last| last.start <= site.start)
        {
            self.direct = Some(site);
        }
    }
}

pub(super) struct ReferenceUses<'a> {
    observers: BTreeMap<Span, &'a TypedBinding>,
    dependents: BTreeMap<Span, Vec<&'a TypedBinding>>,
    uses: BTreeMap<Span, UseEnds>,
    captured: BTreeSet<Span>,
}

impl<'a> ReferenceUses<'a> {
    pub(super) fn new(package: &SemanticPackage, unit: &'a SemanticUnit) -> Self {
        let mut observers = BTreeMap::new();
        let mut dependents = BTreeMap::<_, Vec<_>>::new();
        let mut uses = BTreeMap::new();
        let mut captured = BTreeSet::new();
        if unit.reference_provenance.is_empty() && unit.reference_assignment_provenance.is_empty() {
            return Self {
                observers,
                dependents,
                uses,
                captured,
            };
        }
        let file = unit.source.id();
        let mut bindings = BTreeMap::new();
        let mut by_name = BTreeMap::<_, Vec<_>>::new();
        for binding in &unit.typed_bindings {
            bindings.entry(binding.span).or_insert(binding);
            if matches!(
                binding.value_type,
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            ) {
                observers.entry(binding.span).or_insert(binding);
            }
            by_name
                .entry(binding.name.as_str())
                .or_default()
                .push(binding);
        }
        for (&(start, end), loan) in &unit.reference_provenance {
            let observer = Span { file, start, end };
            uses.insert(observer, UseEnds::default());
            if let Some(parent) = loan.parent_observer
                && let Some(&binding) = bindings.get(&observer)
            {
                dependents.entry(parent).or_default().push(binding);
            }
        }
        for version in &unit.reference_assignment_provenance {
            uses.entry(version.assignment).or_default();
        }
        let mut retargets = BTreeSet::new();
        collect_retargets(
            package,
            unit,
            &unit.tree.root,
            &mut retargets,
            &mut captured,
        );
        visit(&unit.tree.root, 0, &mut |node, closure| {
            #[cfg(test)]
            READ_VISITS.set(READ_VISITS.get() + 1);
            let key = (node.span.file, node.span.start, node.span.end);
            let name = node_text(&unit.source, node);
            let binding = || {
                unit.flow_binding_ids
                    .get(&key)
                    .and_then(|span| bindings.get(span).copied())
                    .or_else(|| {
                        by_name
                            .get(name)?
                            .iter()
                            .rev()
                            .copied()
                            .find(|binding| binding.is_visible_at(file, node.span.start))
                    })
            };
            let mut note = |origin: Span| {
                if let Some(ends) = uses.get_mut(&origin) {
                    ends.record(origin, node.span, closure);
                }
            };
            if let Some(origins) = unit.flow_read_bindings.get(&key) {
                if !retargets.contains(&node.span) || !retargetable_reference(binding()) {
                    for origin in origins {
                        note(*origin);
                    }
                }
            } else {
                let binding = binding();
                if retargets.contains(&node.span) && retargetable_reference(binding) {
                    return;
                }
                if let Some(origin) = lexical_reference_declaration(package, unit, node, binding) {
                    note(origin);
                }
            }
        });
        Self {
            observers,
            dependents,
            uses,
            captured,
        }
    }

    pub(super) fn binding(&self, span: Span) -> Option<&'a TypedBinding> {
        self.observers.get(&span).copied()
    }

    pub(super) fn is_captured(&self, observer: Span) -> bool {
        self.captured.contains(&observer)
    }

    pub(super) fn dependents(&self, observer: Span) -> &[&'a TypedBinding] {
        self.dependents.get(&observer).map_or(&[], Vec::as_slice)
    }

    pub(super) fn last_direct_use(&self, observer: Span) -> Option<Span> {
        self.uses.get(&observer)?.direct
    }

    pub(super) fn has_read_at_or_after(&self, observer: Span, position: usize) -> bool {
        self.uses
            .get(&observer)
            .and_then(|ends| ends.any)
            .is_some_and(|last| last.start >= position)
    }
}

fn collect_retargets(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    retargets: &mut BTreeSet<Span>,
    captured: &mut BTreeSet<Span>,
) {
    if node.kind == SyntaxKind::AnonymousFunction
        && let Some(contract) = super::super::bindings::callback_contract(package, unit, node)
    {
        captured.extend(contract.captures.iter().filter_map(|name| {
            package
                .resolve_name_at(unit, node.span.start, name)
                .and_then(|symbol| symbol.declaration_span)
        }));
    }
    if node.kind == SyntaxKind::Assignment
        && let Some(target) = node.children.first()
    {
        retargets.insert(target.span);
    }
    for child in &node.children {
        collect_retargets(package, unit, child, retargets, captured);
    }
}

fn visit(node: &SyntaxNode, closure: usize, record: &mut impl FnMut(&SyntaxNode, usize)) {
    let closure = if node.kind == SyntaxKind::AnonymousFunction {
        closure.max(node.span.start)
    } else {
        closure
    };
    match node.kind {
        SyntaxKind::Name => record(node, closure),
        SyntaxKind::ForTarget => return,
        _ => (),
    }
    for child in &node.children {
        visit(child, closure, record);
    }
}

#[cfg(test)]
thread_local! {
    pub(super) static READ_VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
