use super::{
    Availability, ChangeImpact, ImpactedCaller, ImpactedTest, NodeId, ProtocolError, RESULT_LIMIT,
    View, callee_span, check_cancelled, visit_calls,
};
use crate::semantics::{ObjectKind, method_contract_with_safety};
use crate::syntax::SyntaxKind;
use crate::testing::TestTier;
use crate::tooling::{batch::non_call_references, descriptor_lineage, function_value_type};
use crate::{SourceRole, Span};
use std::collections::{BTreeSet, HashMap, VecDeque};

impl View<'_> {
    pub(super) fn impact(&self, id: NodeId) -> Result<ChangeImpact, ProtocolError> {
        let mut result = ChangeImpact {
            target: self.item(id),
            callers: Vec::new(),
            tests: Vec::new(),
            unscoped_calls: Vec::new(),
            non_call_references: Vec::new(),
            possible_calls: Vec::new(),
            possible_implementations: Vec::new(),
            limitations: vec!["Only explicit checked Terrane calls in this snapshot establish paths. Native code, external runners and unanalysed dependants can add coverage.".into()],
            complete: true,
        };
        let mut remaining = RESULT_LIMIT;
        self.paths(id, &mut result, &mut remaining)?;
        if let Some(sites) = self.graph.unscoped.get(&id) {
            for &site in sites {
                check_cancelled(self.cancelled)?;
                if remaining == 0 {
                    result.complete = false;
                    break;
                }
                remaining -= 1;
                result.unscoped_calls.push(self.graph.location(site));
            }
            result.unscoped_calls.sort_unstable();
        }
        let has_value_use = self.value_uses(id, &mut result, &mut remaining)?;
        self.dispatch(id, &mut result, &mut remaining)?;
        if has_value_use {
            result.limitations.push("Indirect sites have a compatible callable signature; value flow to them is not proven. They do not establish caller or test paths.".into());
            if let Some(signature) = function_value_type(self.contract(id)) {
                for &index in &self.graph.indirect_units {
                    let unit = &self.semantic.units[index];
                    visit_calls(unit, self.cancelled, |node, _| {
                        if node.kind == SyntaxKind::CallExpression
                            && unit.indirect_call_accepts(node, &signature)
                        {
                            if remaining == 0 {
                                result.complete = false;
                            } else {
                                remaining -= 1;
                                result
                                    .possible_calls
                                    .push(self.graph.location(callee_span(node)));
                            }
                        }
                        Ok(())
                    })?;
                }
            }
        }
        if !result.complete && remaining == 0 {
            result.limitations.push(format!(
                "Results truncated at {RESULT_LIMIT} evidence items, counting each test path step."
            ));
        }
        result.possible_calls.sort_unstable();
        result.possible_calls.dedup();
        result
            .possible_implementations
            .sort_unstable_by(|a, b| a.selection.cmp(&b.selection));
        Ok(result)
    }

    fn test_cases(&self) -> Result<HashMap<Span, String>, ProtocolError> {
        let tier = self.semantic.units.iter().find_map(|unit| match unit.role {
            SourceRole::UnitTest => Some(TestTier::Unit),
            SourceRole::IntegrationTest => Some(TestTier::Integration),
            SourceRole::EndToEndTest => Some(TestTier::EndToEnd),
            SourceRole::Production | SourceRole::Bundled => None,
        });
        let Some(tier) = tier else {
            return Ok(HashMap::new());
        };
        let cases =
            crate::compiler::discover_checked_cases(self.semantic, tier).map_err(|failure| {
                let diagnostic = &failure[0];
                ProtocolError::new(
                    "invalid-test-tier",
                    format!("{}: {}", diagnostic.code, diagnostic.message),
                )
            })?;
        Ok(cases
            .into_iter()
            .map(|case| (case.source_span, case.identity))
            .collect())
    }

    /// A single predecessor per vertex keeps a deep chain linear until a test
    /// actually needs its witness. Charge the entire witness before copying it.
    fn paths(
        &self,
        root: NodeId,
        result: &mut ChangeImpact,
        remaining: &mut usize,
    ) -> Result<(), ProtocolError> {
        let mut cases = self.test_cases()?;
        let mut queue = VecDeque::from([(root, 0usize)]);
        let mut seen = HashMap::<NodeId, Option<(NodeId, usize)>>::from([(root, None)]);
        while let Some((id, distance)) = queue.pop_front() {
            check_cancelled(self.cancelled)?;
            if let Some(identity) = cases.remove(&self.contract(id).span) {
                if distance >= *remaining {
                    result.complete = false;
                    *remaining = 0;
                    return Ok(());
                }
                *remaining -= distance + 1;
                let mut path = Vec::with_capacity(distance + 1);
                let mut current = id;
                while let Some((next, index)) = seen[&current] {
                    path.push(result.callers[index].item.clone());
                    current = next;
                }
                path.push(result.target.clone());
                result.tests.push(ImpactedTest { identity, path });
            }
            for &(caller, _) in &self.graph.nodes[id].incoming {
                check_cancelled(self.cancelled)?;
                let std::collections::hash_map::Entry::Vacant(entry) = seen.entry(caller) else {
                    continue;
                };
                if *remaining == 0 {
                    result.complete = false;
                    return Ok(());
                }
                *remaining -= 1;
                entry.insert(Some((id, result.callers.len())));
                result.callers.push(ImpactedCaller {
                    item: self.item(caller),
                    distance: distance + 1,
                });
                queue.push_back((caller, distance + 1));
            }
        }
        Ok(())
    }

    fn value_uses(
        &self,
        id: NodeId,
        result: &mut ChangeImpact,
        remaining: &mut usize,
    ) -> Result<bool, ProtocolError> {
        let (references, complete) = non_call_references(
            self.snapshot,
            self.graph.nodes[id].selection,
            *remaining,
            |span| !self.graph.selections.contains_key(&span),
            self.cancelled,
        )?;
        result.complete &= complete;
        let Availability::Known(references) = references else {
            result.complete = false;
            result
                .limitations
                .push("Non-call references are unavailable for this declaration.".into());
            return Ok(false);
        };
        *remaining -= references.len();
        result.non_call_references = references;
        let mut has_value_use = false;
        for location in &result.non_call_references {
            check_cancelled(self.cancelled)?;
            let file = self.snapshot.documents[&location.uri].source.id();
            let span = Span::new(file, location.span.start, location.span.end);
            let upper = Span::new(file, span.start, usize::MAX);
            if !self
                .graph
                .imports
                .range(..=upper)
                .next_back()
                .is_some_and(|import| import.file == file && span.end <= import.end)
            {
                has_value_use = true;
                break;
            }
        }
        Ok(has_value_use)
    }

    /// Only interface slots are uncertain. A call checked against a concrete
    /// receiver must not become an incoming call on every sibling override.
    fn dispatch(
        &self,
        id: NodeId,
        result: &mut ChangeImpact,
        remaining: &mut usize,
    ) -> Result<(), ProtocolError> {
        let function = self.contract(id);
        let Some(owner) = function.owner_identity.as_ref().and_then(|identity| {
            self.semantic
                .find_nominal_descriptor(identity, |candidate| candidate.identity == *identity)
        }) else {
            return Ok(());
        };
        let is_interface = owner.kind == ObjectKind::Interface;
        let owner_name = owner.identity.qualified();
        let lineage = (!is_interface).then(|| descriptor_lineage(self.semantic, owner));
        let mut included = BTreeSet::new();
        for unit in &self.semantic.units {
            check_cancelled(self.cancelled)?;
            if !self.graph.uris.contains_key(&unit.source.id()) {
                continue;
            }
            for candidate in unit
                .descriptors
                .iter()
                .filter(|candidate| candidate.span.file == unit.source.id())
            {
                check_cancelled(self.cancelled)?;
                let related = if let Some(lineage) = &lineage {
                    candidate.kind == ObjectKind::Interface
                        && lineage.contains(&candidate.identity.qualified())
                } else {
                    candidate.kind != ObjectKind::Interface
                        && descriptor_lineage(self.semantic, candidate).contains(&owner_name)
                };
                if !related {
                    continue;
                }
                let Some(other) = method_contract_with_safety(
                    self.semantic,
                    &candidate.identity,
                    &function.name,
                    function.is_static,
                    function.is_unsafe,
                )
                .and_then(|contract| self.graph.declarations.get(&contract.span).copied()) else {
                    continue;
                };
                if id == other
                    || !included.insert(other)
                    || !self
                        .contract(other)
                        .owner_identity
                        .as_ref()
                        .is_some_and(|identity| {
                            self.semantic
                                .find_nominal_descriptor(identity, |descriptor| {
                                    descriptor.identity == *identity
                                })
                                .is_some_and(|descriptor| {
                                    (descriptor.kind == ObjectKind::Interface) != is_interface
                                })
                        })
                {
                    continue;
                }
                if is_interface {
                    if *remaining == 0 {
                        result.complete = false;
                        return Ok(());
                    }
                    *remaining -= 1;
                    result.possible_implementations.push(self.item(other));
                } else {
                    let scoped = self.graph.nodes[other]
                        .incoming
                        .iter()
                        .map(|&(_, site)| site);
                    let unscoped = self
                        .graph
                        .unscoped
                        .get(&other)
                        .into_iter()
                        .flatten()
                        .copied();
                    for site in scoped.chain(unscoped) {
                        check_cancelled(self.cancelled)?;
                        if *remaining == 0 {
                            result.complete = false;
                            return Ok(());
                        }
                        *remaining -= 1;
                        result.possible_calls.push(self.graph.location(site));
                    }
                }
            }
        }
        if is_interface || !result.possible_calls.is_empty() {
            result.limitations.push(
                "Interface dispatch is not a proven call to a specific implementation.".into(),
            );
        }
        Ok(())
    }
}
