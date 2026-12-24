use super::{
    Availability, Location, ParsedDocument, ProtocolError, Snapshot, ToolingEngine,
    function_identity, nearest_name, resolve_semantic_target, semantic_fact_unavailable,
};
use crate::syntax::{SyntaxKind, SyntaxNode};
use crate::{FunctionContract, SemanticPackage, SemanticUnit, Span};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

mod impact;
#[cfg(test)]
mod tests;

const RESULT_LIMIT: usize = 10_000;
const GRAPH_LIMIT: usize = 250_000;

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct CallItem {
    pub name: String,
    pub identity: String,
    pub declaration: Location,
    pub selection: Location,
    pub method: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct CallGroup {
    pub item: CallItem,
    pub sites: Vec<Location>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ImpactedCaller {
    pub item: CallItem,
    pub distance: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ImpactedTest {
    pub identity: String,
    /// Shortest checked path, from the discovered test to the target (inclusive).
    pub path: Vec<CallItem>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ChangeImpact {
    pub target: CallItem,
    pub callers: Vec<ImpactedCaller>,
    pub tests: Vec<ImpactedTest>,
    /// Checked calls to the target without a callable caller, e.g. namespace initializers.
    pub unscoped_calls: Vec<Location>,
    pub non_call_references: Vec<Location>,
    pub possible_calls: Vec<Location>,
    pub possible_implementations: Vec<CallItem>,
    pub limitations: Vec<String>,
    /// Completeness of the bounded direct evidence, not a guarantee of test coverage.
    pub complete: bool,
}

// Node numbers never leave the snapshot. Even closed generic calls use the
// original declaration's file-qualified span; namespace copies are not nodes.
type NodeId = usize;
type Edge = (NodeId, Span);

#[derive(Clone, Debug)]
struct Callable {
    unit: usize,
    contract: usize,
    selection: Span,
    incoming: Vec<Edge>,
    outgoing: Vec<Edge>,
}

#[derive(Debug, Default)]
pub(super) struct CallGraph {
    nodes: Vec<Callable>,
    declarations: HashMap<Span, NodeId>,
    // None distinguishes non-source and indirect invocations from body positions.
    selections: HashMap<Span, Option<NodeId>>,
    unscoped: HashMap<NodeId, Vec<Span>>,
    uris: HashMap<u32, String>,
    imports: BTreeSet<Span>,
    indirect_units: BTreeSet<usize>,
}

fn check_cancelled(cancelled: &dyn Fn() -> bool) -> Result<(), ProtocolError> {
    if cancelled() {
        return Err(ProtocolError::new("canceled", "request was canceled"));
    }
    Ok(())
}

fn result_limit() -> ProtocolError {
    ProtocolError::new(
        "result-limit",
        "call hierarchy exceeds the analysis or result limit",
    )
}

pub(super) fn callee_span(call: &SyntaxNode) -> Span {
    let mut head = &call.children[0];
    if head.kind == SyntaxKind::ConstructionExpression {
        head = head.children.first().unwrap_or(head);
    }
    let head = head.type_designator_head().unwrap_or(head);
    if matches!(
        head.kind,
        SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression
    ) {
        return head.children.last().map_or(head.span, |member| member.span);
    }
    head.span
}

/// Traverse the checked tree, including nested functions, without searching all
/// enclosing contracts for every invocation. Never attribute a closure to its creator.
fn visit_calls(
    unit: &SemanticUnit,
    cancelled: &dyn Fn() -> bool,
    mut visit: impl FnMut(&SyntaxNode, Option<Span>) -> Result<(), ProtocolError>,
) -> Result<(), ProtocolError> {
    let mut stack = vec![(&unit.tree.root, None)];
    while let Some((node, mut enclosing)) = stack.pop() {
        check_cancelled(cancelled)?;
        let declaration = matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        );
        if declaration {
            enclosing = Some(node.span);
        }
        if matches!(
            node.kind,
            SyntaxKind::CallExpression | SyntaxKind::ObjectImport
        ) || declaration
        {
            visit(node, enclosing)?;
        }
        stack.extend(node.children.iter().rev().map(|child| (child, enclosing)));
    }
    Ok(())
}

impl CallGraph {
    fn build(
        snapshot: &Snapshot,
        semantic: &SemanticPackage,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, ProtocolError> {
        let mut graph = Self {
            uris: snapshot
                .documents
                .iter()
                .map(|(uri, doc)| (doc.source.id(), uri.clone()))
                .collect(),
            ..Self::default()
        };
        for (index, unit) in semantic.units.iter().enumerate() {
            check_cancelled(cancelled)?;
            if !graph.uris.contains_key(&unit.source.id()) {
                continue;
            }
            for (contract, function) in unit.functions.iter().enumerate() {
                let span = function.span;
                if span.file != unit.source.id() {
                    continue;
                }
                let std::collections::hash_map::Entry::Vacant(entry) =
                    graph.declarations.entry(span)
                else {
                    continue;
                };
                if graph.nodes.len() >= GRAPH_LIMIT {
                    return Err(result_limit());
                }
                entry.insert(graph.nodes.len());
                graph.nodes.push(Callable {
                    unit: index,
                    contract,
                    selection: Span::new(span.file, span.start, span.start),
                    incoming: Vec::new(),
                    outgoing: Vec::new(),
                });
            }
        }
        for (index, unit) in semantic.units.iter().enumerate() {
            if !graph.uris.contains_key(&unit.source.id()) {
                continue;
            }
            visit_calls(unit, cancelled, |node, enclosing| {
                if graph.selections.len() + graph.imports.len() >= GRAPH_LIMIT {
                    return Err(result_limit());
                }
                if node.kind == SyntaxKind::ObjectImport {
                    graph.imports.insert(node.span);
                    return Ok(());
                }
                let caller = enclosing.and_then(|span| graph.declarations.get(&span).copied());
                if node.kind != SyntaxKind::CallExpression {
                    if let Some(id) = caller {
                        let selection = node
                            .children
                            .iter()
                            .find(|child| child.kind == SyntaxKind::Name)
                            .map_or(graph.nodes[id].selection, |name| name.span);
                        graph.nodes[id].selection = selection;
                        graph.selections.insert(selection, Some(id));
                    }
                    return Ok(());
                }
                let site = callee_span(node);
                let checked = unit.checked_callee_at(semantic, node.span);
                if checked.is_none() && unit.checked_native_call_at(node.span).is_none() {
                    graph.indirect_units.insert(index);
                }
                let target = checked.and_then(|(function, _, record)| {
                    if record {
                        None
                    } else {
                        graph.declarations.get(&function.span).copied()
                    }
                });
                graph.selections.insert(site, target);
                if let Some(to) = target {
                    if let Some(from) = caller {
                        graph.nodes[from].outgoing.push((to, site));
                        graph.nodes[to].incoming.push((from, site));
                    } else {
                        graph.unscoped.entry(to).or_default().push(site);
                    }
                }
                Ok(())
            })?;
        }
        Ok(graph)
    }

    fn location(&self, span: Span) -> Location {
        Location {
            uri: self.uris[&span.file].clone(),
            span: span.into(),
        }
    }
}

struct View<'a> {
    snapshot: &'a Snapshot,
    graph: &'a CallGraph,
    semantic: &'a SemanticPackage,
    cancelled: &'a (dyn Fn() -> bool + Sync),
}

impl View<'_> {
    fn contract(&self, id: NodeId) -> &FunctionContract {
        let node = &self.graph.nodes[id];
        &self.semantic.units[node.unit].functions[node.contract]
    }

    fn item(&self, id: NodeId) -> CallItem {
        let function = self.contract(id);
        CallItem {
            name: function.name.clone(),
            identity: function_identity(self.semantic, function),
            declaration: self.graph.location(function.span),
            selection: self.graph.location(self.graph.nodes[id].selection),
            method: function.owner.is_some(),
        }
    }

    fn select(&self, document: &ParsedDocument, offset: usize) -> Availability<NodeId> {
        if let Some(name) = nearest_name(&document.tree.root, offset) {
            if let Some(id) = self.graph.selections.get(&name.span) {
                return id.map_or(Availability::Unsupported, Availability::Known);
            }
            if let Some(target) = resolve_semantic_target(self.snapshot, document, name)
                && let Some(function) = target.function
            {
                return self
                    .graph
                    .declarations
                    .get(&function.span)
                    .copied()
                    .map_or(Availability::Unsupported, Availability::Known);
            }
        }
        let point = Span::new(document.source.id(), offset, offset);
        self.semantic
            .units
            .iter()
            .find(|unit| unit.source.id() == point.file)
            .and_then(|unit| unit.containing_function(point))
            .and_then(|function| self.graph.declarations.get(&function.span).copied())
            .map_or(Availability::Unresolved, Availability::Known)
    }

    fn groups(&self, edges: &[Edge]) -> Result<Vec<CallGroup>, ProtocolError> {
        if edges.len() > RESULT_LIMIT {
            return Err(result_limit());
        }
        let mut grouped = BTreeMap::<_, Vec<Location>>::new();
        for &(other, site) in edges {
            check_cancelled(self.cancelled)?;
            grouped
                .entry(other)
                .or_default()
                .push(self.graph.location(site));
        }
        let mut groups = Vec::with_capacity(grouped.len());
        for (id, mut sites) in grouped {
            check_cancelled(self.cancelled)?;
            sites.sort_unstable();
            groups.push(CallGroup {
                item: self.item(id),
                sites,
            });
        }
        groups.sort_unstable_by(|a, b| a.item.selection.cmp(&b.item.selection));
        Ok(groups)
    }
}

impl ToolingEngine {
    fn query_calls<T>(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
        cancelled: &(dyn Fn() -> bool + Sync),
        query: impl FnOnce(&View<'_>, NodeId) -> Result<T, ProtocolError>,
    ) -> Result<Availability<T>, ProtocolError> {
        check_cancelled(cancelled)?;
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        if !document.source.text().is_char_boundary(offset) {
            return Err(ProtocolError::new(
                "invalid-position",
                "position must be a UTF-8 byte boundary within the source",
            ));
        }
        let Some(semantic) = &snapshot.semantic else {
            return Ok(semantic_fact_unavailable(snapshot));
        };
        let graph = snapshot.call_graph.get_or_build(cancelled, || {
            let graph = CallGraph::build(snapshot, semantic, cancelled)?;
            check_cancelled(cancelled)?;
            Ok(graph)
        })?;
        check_cancelled(cancelled)?;
        let view = View {
            snapshot,
            graph,
            semantic,
            cancelled,
        };
        Ok(match view.select(document, offset) {
            Availability::Known(id) => Availability::Known(query(&view, id)?),
            Availability::Unsupported => Availability::Unsupported,
            _ => Availability::Unresolved,
        })
    }

    /// Select a source callable at its declaration, invocation, use or body.
    ///
    /// # Errors
    /// Returns an error for an invalid snapshot, source, position or graph size.
    pub fn call_item(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Availability<CallItem>, ProtocolError> {
        self.call_item_cancellable(snapshot_id, uri, offset, || false)
    }

    /// # Errors
    /// As [`Self::call_item`], or `canceled` when interrupted.
    pub fn call_item_cancellable(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
        cancelled: impl Fn() -> bool + Sync,
    ) -> Result<Availability<CallItem>, ProtocolError> {
        self.query_calls(snapshot_id, uri, offset, &cancelled, |view, id| {
            Ok(view.item(id))
        })
    }

    /// # Errors
    /// As [`Self::call_item`], or `result-limit` rather than a partial hierarchy.
    pub fn incoming_calls(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Availability<Vec<CallGroup>>, ProtocolError> {
        self.incoming_calls_cancellable(snapshot_id, uri, offset, || false)
    }

    /// # Errors
    /// As [`Self::incoming_calls`], or `canceled` when interrupted.
    pub fn incoming_calls_cancellable(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
        cancelled: impl Fn() -> bool + Sync,
    ) -> Result<Availability<Vec<CallGroup>>, ProtocolError> {
        self.query_calls(snapshot_id, uri, offset, &cancelled, |view, id| {
            view.groups(&view.graph.nodes[id].incoming)
        })
    }

    /// # Errors
    /// As [`Self::call_item`], or `result-limit` rather than a partial hierarchy.
    pub fn outgoing_calls(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Availability<Vec<CallGroup>>, ProtocolError> {
        self.outgoing_calls_cancellable(snapshot_id, uri, offset, || false)
    }

    /// # Errors
    /// As [`Self::outgoing_calls`], or `canceled` when interrupted.
    pub fn outgoing_calls_cancellable(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
        cancelled: impl Fn() -> bool + Sync,
    ) -> Result<Availability<Vec<CallGroup>>, ProtocolError> {
        self.query_calls(snapshot_id, uri, offset, &cancelled, |view, id| {
            view.groups(&view.graph.nodes[id].outgoing)
        })
    }

    /// Report callers and candidate tests in this checked snapshot only.
    ///
    /// # Errors
    /// As [`Self::call_item`], or when test discovery or reference lookup fails.
    pub fn change_impact(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Availability<ChangeImpact>, ProtocolError> {
        self.change_impact_cancellable(snapshot_id, uri, offset, || false)
    }

    /// # Errors
    /// As [`Self::change_impact`], or `canceled` when interrupted.
    pub fn change_impact_cancellable(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
        cancelled: impl Fn() -> bool + Sync,
    ) -> Result<Availability<ChangeImpact>, ProtocolError> {
        self.query_calls(snapshot_id, uri, offset, &cancelled, |view, id| {
            view.impact(id)
        })
    }
}
