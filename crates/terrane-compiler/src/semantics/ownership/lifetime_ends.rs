use super::{
    BTreeMap, BTreeSet, InvocationMode, ReferenceProvenance, SemanticPackage, SemanticUnit, Span,
    SyntaxKind, SyntaxNode, native_await_consumed_name, node_text, owner_place_path,
    typed_member_call, unary_operator_text,
};

/// Lifetime-ending operations in lexical traversal order, indexed by owner.
/// Reference validation still decides which clause and provenance can reach a read.
pub(super) struct LifetimeEnds {
    ends: BTreeMap<(Span, bool), Vec<Span>>,
}

impl LifetimeEnds {
    pub(super) fn new(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        provenances: &BTreeMap<(usize, usize), ReferenceProvenance>,
    ) -> Self {
        let owners: BTreeSet<_> = provenances
            .values()
            .chain(
                unit.reference_assignment_provenance
                    .iter()
                    .map(|version| &version.provenance),
            )
            .map(|provenance| provenance.owner)
            .collect();
        if owners.is_empty() {
            return Self {
                ends: BTreeMap::new(),
            };
        }
        let reference_owners: BTreeSet<_> = unit
            .typed_bindings
            .iter()
            .filter_map(|binding| {
                binding
                    .value_type
                    .is_ordinary_reference()
                    .then_some(binding.span)
            })
            .collect();
        let mut ends = BTreeMap::new();
        let mut record = |node: &SyntaxNode| {
            #[cfg(test)]
            LIFETIME_VISITS.set(LIFETIME_VISITS.get() + 1);
            let replaced = unit.flow_replacements.get(&node.span).copied();
            let target = lifetime_target(package, unit, node);
            let root = target.and_then(root_name);
            let flow = root
                .and_then(|root| unit.flow_binding_ids.get(&site_key(root.span)))
                .copied();
            let lexical = root.and_then(|root| {
                package
                    .resolve_name_at(unit, root.span.start, node_text(&unit.source, root))
                    .and_then(|symbol| symbol.declaration_span)
            });
            let mut candidates = [replaced, flow, lexical];
            candidates.sort_unstable();
            for (i, candidate) in candidates.iter().enumerate() {
                let Some(owner) = *candidate else { continue };
                if (i > 0 && candidates[i - 1] == *candidate) || !owners.contains(&owner) {
                    continue;
                }
                let call = node.kind == SyntaxKind::CallExpression;
                let borrower = lexical
                    .and_then(|span| provenances.get(&(span.start, span.end)))
                    .is_some_and(|loan| loan.owner == owner);
                let replaced = replaced == Some(owner);
                let outright = (call || !borrower)
                    && (replaced
                        || (!call
                            && lexical == Some(owner)
                            && target
                                .and_then(|target| {
                                    owner_place_path(package, unit, target, owner, provenances)
                                })
                                .is_some_and(|path| path.is_empty())));
                if outright {
                    ends.entry((owner, false))
                        .or_insert_with(Vec::new)
                        .push(node.span);
                }
                // Calls through a borrowed lender do not end its lifetime. Writes
                // through an observer are not writes to its lender's storage.
                let mutation = if call && reference_owners.contains(&owner) {
                    replaced
                } else {
                    !borrower && (outright || lexical == Some(owner) || flow == Some(owner))
                };
                if mutation {
                    ends.entry((owner, true))
                        .or_insert_with(Vec::new)
                        .push(node.span);
                }
            }
        };
        visit(&unit.tree.root, &mut record);
        for sites in ends.values_mut() {
            sites.sort_by_key(|site| site.start);
        }
        Self { ends }
    }

    pub(super) fn first(
        &self,
        owner: Span,
        after: usize,
        within: Span,
        mutations_end_lifetime: bool,
    ) -> Option<Span> {
        let sites = self.ends.get(&(owner, mutations_end_lifetime))?;
        let index = sites.partition_point(|site| site.start < after.max(within.start));
        sites[index..]
            .iter()
            .copied()
            .take_while(|site| site.start <= within.end)
            .find(|site| site.end <= within.end)
    }
}

fn site_key(span: Span) -> (u32, usize, usize) {
    (span.file, span.start, span.end)
}

fn visit(node: &SyntaxNode, record: &mut impl FnMut(&SyntaxNode)) {
    record(node);
    for child in &node.children {
        visit(child, record);
    }
}

fn root_name(mut node: &SyntaxNode) -> Option<&SyntaxNode> {
    loop {
        match node.kind {
            SyntaxKind::MemberExpression
            | SyntaxKind::IndexExpression
            | SyntaxKind::GroupExpression => {
                node = node.children.first()?;
            }
            _ => return (node.kind == SyntaxKind::Name).then_some(node),
        }
    }
}

fn lifetime_target<'a>(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &'a SyntaxNode,
) -> Option<&'a SyntaxNode> {
    match node.kind {
        SyntaxKind::Binding | SyntaxKind::Assignment | SyntaxKind::PostfixExpression => {
            node.children.first()
        }
        SyntaxKind::UnaryExpression => match unary_operator_text(unit, node).as_deref() {
            Some("move") => node.children.last(),
            Some("await") => node
                .children
                .last()
                .and_then(|operand| native_await_consumed_name(unit, node, operand)),
            _ => None,
        },
        SyntaxKind::CallExpression => {
            let (receiver, ty, member) = typed_member_call(unit, node.children.first()?)?;
            let family = member
                .split_once('.')
                .map_or(member.as_str(), |(family, _)| family);
            (super::super::diagnostics::member_invocation_mode_at(
                package, unit, receiver, &ty, family,
            ) == InvocationMode::Mutable)
                .then_some(receiver)
        }
        _ => None,
    }
}

#[cfg(test)]
thread_local! {
    static LIFETIME_VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[test]
fn independent_views_scale() {
    let fixture =
        include_str!("../../../../../tests/conformance/run/aggregate-loan-view-mutable/case.trn");
    let (prefix, remainder) = fixture.split_once("    stash ").unwrap();
    let (stores, suffix) = remainder.split_once("    if flag").unwrap();
    let work = |count| {
        let mut source = prefix.to_owned();
        for index in 0..count {
            source.push_str(
                &format!("    stash {stores}")
                    .replace("stash", &format!("stash{index}"))
                    .replace("view", &format!("view{index}")),
            );
        }
        source.push_str("    if flag");
        source.push_str(suffix);
        let reads = &super::reference_uses::READ_VISITS;
        LIFETIME_VISITS.set(0);
        reads.set(0);
        crate::compile("independent-view-work.trn", source).unwrap();
        [LIFETIME_VISITS.get(), reads.get()]
    };
    let small = work(4);
    let medium = work(12);
    let large = work(20);
    for ((small, medium), large) in small.into_iter().zip(medium).zip(large) {
        assert!(small > 0 && medium > small);
        assert_eq!(large - medium, medium - small);
    }
}
