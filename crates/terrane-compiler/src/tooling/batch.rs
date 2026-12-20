use std::collections::{BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::{
    Availability, DiagnosticProjection, Location, ParsedDocument, ProtocolError, PublicSpan,
    SemanticTarget, Snapshot, ToolingEngine, calls, declaration_location, is_error, is_member_span,
    node_text, project_diagnostic, projected_interfaces, resolve_name_span, selected_invocation,
    semantic_fact_unavailable, target_at,
};
use crate::Span;
use crate::syntax::{SyntaxKind, SyntaxNode};

pub const MAX_BATCH_ITEMS: usize = 256;
pub const DEFAULT_BATCH_LOCATIONS: usize = 4_096;
pub const MAX_BATCH_LOCATIONS: usize = 16_384;

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BatchItem {
    pub id: String,
    pub uri: String,
    #[serde(deserialize_with = "batch_offset")]
    pub offset: usize,
    #[serde(default)]
    pub definition: bool,
    #[serde(default)]
    pub references: bool,
    #[serde(default)]
    pub include_declaration: bool,
}

// Numeric offsets outside the host's range cannot point into a source. Keep
// them out of range so normal per-item validation reports invalid-position
// rather than rejecting the entire wire request (including its diagnostics).
fn batch_offset<'de, D: serde::Deserializer<'de>>(input: D) -> Result<usize, D::Error> {
    Ok(serde_json::Number::deserialize(input)?
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(usize::MAX))
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct BatchResult {
    pub items: Vec<BatchAnswer>,
    pub diagnostics: Vec<BatchDiagnostics>,
    pub complete: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct BatchAnswer {
    pub id: String,
    pub definition: Option<Availability<Location>>,
    pub references: Option<Availability<Vec<Location>>>,
    pub complete: bool,
    pub error: Option<ProtocolError>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct BatchDiagnostics {
    pub uri: String,
    pub diagnostics: Vec<DiagnosticProjection>,
    pub error: Option<ProtocolError>,
}

fn checkpoint(cancelled: &dyn Fn() -> bool) -> Result<(), ProtocolError> {
    if cancelled() {
        Err(ProtocolError::new("canceled", "query was canceled"))
    } else {
        Ok(())
    }
}

/// Index checked invocations by declaration, not spelling. For unselected
/// names only imports and member selectors need syntax context. Share their
/// ancestor links so a left-associated expression retains each edge once.
#[derive(Debug, Default)]
pub(super) struct ReferenceIndex {
    names: HashMap<Box<str>, Vec<Span>>,
    invocations: HashMap<Span, Vec<Span>>,
    parents: HashMap<Span, usize>,
    links: Vec<ParentLink>,
    aliases: HashMap<Box<str>, Vec<Box<str>>>,
    uris: HashMap<u32, String>,
}

#[derive(Debug)]
enum ParentLink {
    Root,
    Child { parent: usize, index: usize },
}

struct Indexer<'a> {
    document: &'a ParsedDocument,
    semantic: &'a crate::SemanticPackage,
    unit: &'a crate::SemanticUnit,
    cancelled: &'a dyn Fn() -> bool,
    index: &'a mut ReferenceIndex,
}

impl Indexer<'_> {
    fn visit(
        &mut self,
        node: &SyntaxNode,
        enclosing_site: Option<Span>,
        link: ParentLink,
    ) -> Result<(), ProtocolError> {
        checkpoint(self.cancelled)?;
        let selected = if node.kind == SyntaxKind::CallExpression {
            selected_invocation(self.semantic, self.unit, node).map(|function| {
                let site = calls::callee_span(node);
                self.index
                    .invocations
                    .entry(function.span)
                    .or_default()
                    .push(site);
                site
            })
        } else {
            enclosing_site
        };
        let parent = self.index.links.len();
        self.index.links.push(link);
        let mut needed = false;
        for (index, child) in node.syntax_children().enumerate() {
            if child.kind == SyntaxKind::Name
                && child.name_override.is_none()
                && Some(child.span) != selected
            {
                let name = node_text(&self.document.source, child);
                if let Some(spans) = self.index.names.get_mut(name) {
                    spans.push(child.span);
                } else {
                    self.index.names.insert(name.into(), vec![child.span]);
                }
                if node.kind == SyntaxKind::ObjectImport || is_member_span(node, child.span) {
                    self.index.parents.insert(child.span, parent);
                    needed = true;
                }
            }
            self.visit(child, selected, ParentLink::Child { parent, index })?;
        }
        // A retained descendant also needs this link. Drop entire branches
        // without selectors or imports as the traversal unwinds.
        if !needed && self.index.links.len() == parent + 1 {
            self.index.links.pop();
        }
        Ok(())
    }
}

impl ReferenceIndex {
    // Memoize only paths selected by this search. Replaying each path from
    // the root independently would still take quadratic time on long chains.
    fn context<'a>(
        &self,
        document: &'a ParsedDocument,
        id: usize,
        resolved: &mut HashMap<usize, &'a SyntaxNode>,
    ) -> &'a SyntaxNode {
        if let Some(&node) = resolved.get(&id) {
            return node;
        }
        let node = match self.links[id] {
            ParentLink::Root => &document.tree.root,
            ParentLink::Child { parent, index } => {
                let parent = self.context(document, parent, resolved);
                parent
                    .children
                    .get(index)
                    .or_else(|| parent.syntax_children().nth(index))
                    .expect("indexed child of immutable snapshot")
            }
        };
        resolved.insert(id, node);
        node
    }

    fn build(
        snapshot: &Snapshot,
        semantic: &crate::SemanticPackage,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, ProtocolError> {
        let mut index = Self::default();
        let visible: HashMap<_, _> = semantic
            .units
            .iter()
            .filter(|unit| !unit.source_path.starts_with("<terrane>"))
            .map(|unit| (unit.source.id(), unit))
            .collect();
        for (uri, document) in &snapshot.documents {
            if let Some(unit) = visible.get(&document.source.id()) {
                index.uris.insert(document.source.id(), uri.clone());
                Indexer {
                    document,
                    semantic,
                    unit,
                    cancelled,
                    index: &mut index,
                }
                .visit(&document.tree.root, None, ParentLink::Root)?;
            }
        }
        // Most scope entries are ordinary declarations. Retain only alternate
        // spellings and import bindings, not every complete symbol or contract.
        for (spelling, symbol) in semantic
            .namespaces
            .values()
            .flat_map(|namespace| &namespace.symbols)
            .chain(
                semantic
                    .units
                    .iter()
                    .filter(|unit| index.uris.contains_key(&unit.source.id()))
                    .flat_map(|unit| {
                        unit.scopes
                            .iter()
                            .flat_map(|scope| &scope.symbols)
                            .flat_map(|(name, symbols)| {
                                symbols.iter().map(move |symbol| (name, symbol))
                            })
                    }),
            )
        {
            checkpoint(cancelled)?;
            let name = spelling.strip_prefix("unsafe::").unwrap_or(spelling);
            if (name != symbol.name
                || symbol.binding_span.is_some() && symbol.binding_span != symbol.declaration_span)
                && index.names.contains_key(name)
            {
                index
                    .aliases
                    .entry(symbol.identity.as_str().into())
                    .or_default()
                    .push(name.into());
            }
        }
        Ok(index)
    }
}

struct Target {
    name: String,
    function: Option<Span>,
    declaration: Option<Location>,
    first_reference: Option<usize>,
}

#[derive(Default)]
struct Plan {
    targets: Vec<Target>,
    identities: HashMap<String, Vec<usize>>,
    positions: HashMap<(u32, usize), Option<usize>>,
}

impl Plan {
    fn intern(&mut self, snapshot: &Snapshot, target: SemanticTarget) -> usize {
        let function = target.function.as_ref().map(|function| function.span);
        if let Some(existing) = self.identities.get(&target.identity)
            && let Some(&id) = existing
                .iter()
                .find(|&&id| self.targets[id].function == function)
        {
            return id;
        }
        let id = self.targets.len();
        self.targets.push(Target {
            declaration: declaration_location(snapshot, &target),
            name: target.name,
            function,
            first_reference: None,
        });
        self.identities.entry(target.identity).or_default().push(id);
        id
    }

    fn select(
        &mut self,
        snapshot: &Snapshot,
        item: &BatchItem,
        rank: usize,
    ) -> Result<Option<usize>, ProtocolError> {
        let document = snapshot.document(&item.uri)?;
        projected_interfaces::validate_position(document, item.offset)?;
        let key = (document.source.id(), item.offset);
        let id = if let Some(id) = self.positions.get(&key) {
            *id
        } else {
            let id = target_at(snapshot, document, item.offset)
                .map(|target| self.intern(snapshot, target));
            self.positions.insert(key, id);
            id
        };
        if let Some(id) = id
            && (item.references || !item.definition)
        {
            self.targets[id].first_reference.get_or_insert(rank);
        }
        Ok(id)
    }

    fn spellings<'a>(&'a self, index: &'a ReferenceIndex) -> HashSet<&'a str> {
        let mut names: HashSet<_> = self
            .targets
            .iter()
            .filter(|target| target.first_reference.is_some())
            .map(|target| target.name.as_str())
            .collect();
        for (identity, ids) in &self.identities {
            if ids
                .iter()
                .any(|&id| self.targets[id].first_reference.is_some())
                && let Some(aliases) = index.aliases.get(identity.as_str())
            {
                names.extend(aliases.iter().map(AsRef::as_ref));
            }
        }
        names
    }

    fn search<'a>(
        &self,
        snapshot: &'a Snapshot,
        limit: usize,
        include: impl Fn(Span) -> bool,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Hits<'a>, ProtocolError> {
        let mut hits = Hits::default();
        if !self
            .targets
            .iter()
            .any(|target| target.first_reference.is_some())
        {
            return Ok(hits);
        }
        let Some(semantic) = &snapshot.semantic else {
            return Ok(hits);
        };
        let index = snapshot.reference_index.get_or_build(cancelled, || {
            ReferenceIndex::build(snapshot, semantic, cancelled)
        })?;
        checkpoint(cancelled)?;
        for target in &self.targets {
            let (Some(rank), Some(function)) = (target.first_reference, target.function) else {
                continue;
            };
            if let Some(sites) = index.invocations.get(&function) {
                for &span in sites {
                    checkpoint(cancelled)?;
                    if include(span) {
                        hits.insert((rank, &index.uris[&span.file], span.start, span.end), limit);
                    }
                }
            }
        }
        let mut resolved = HashMap::new();
        for spelling in self.spellings(index) {
            let Some(candidates) = index.names.get(spelling) else {
                continue;
            };
            for &span in candidates {
                checkpoint(cancelled)?;
                if !include(span) {
                    continue;
                }
                let document = &snapshot.documents[&index.uris[&span.file]];
                let parent = index
                    .parents
                    .get(&span)
                    .map(|&id| index.context(document, id, &mut resolved));
                let Some(candidate) = resolve_name_span(snapshot, document, span, parent) else {
                    continue;
                };
                let Some(ids) = self.identities.get(&candidate.identity) else {
                    continue;
                };
                for &id in ids {
                    let target = &self.targets[id];
                    let Some(rank) = target.first_reference else {
                        continue;
                    };
                    if let (Some(expected), Some(actual)) = (target.function, &candidate.function)
                        && expected != actual.span
                    {
                        continue;
                    }
                    let uri = document.identity.uri.as_str();
                    if target.declaration.as_ref().is_some_and(|location| {
                        location.uri == uri && location.span == PublicSpan::from(span)
                    }) {
                        continue;
                    }
                    hits.insert((rank, uri, span.start, span.end), limit);
                }
            }
        }
        Ok(hits)
    }
}

/// A single bounded prefix in first-request order suffices: later duplicate
/// items and optional declarations can only reduce the remaining budget.
#[derive(Default)]
struct Hits<'a> {
    uses: BTreeSet<(usize, &'a str, usize, usize)>,
    truncated: HashSet<usize>,
}

impl<'a> Hits<'a> {
    fn insert(&mut self, hit: (usize, &'a str, usize, usize), limit: usize) {
        self.uses.insert(hit);
        if self.uses.len() > limit
            && let Some((rank, ..)) = self.uses.pop_last()
        {
            self.truncated.insert(rank);
        }
    }

    fn project(
        &self,
        rank: usize,
        declaration: Option<&Location>,
        remaining: &mut usize,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(Vec<Location>, bool), ProtocolError> {
        let mut locations = Vec::new();
        let mut complete = !self.truncated.contains(&rank);
        for &(_, uri, start, end) in self.uses.range((rank, "", 0, 0)..(rank + 1, "", 0, 0)) {
            if locations.len() == *remaining {
                complete = false;
                break;
            }
            checkpoint(cancelled)?;
            locations.push(Location {
                uri: uri.to_owned(),
                span: PublicSpan { start, end },
            });
        }
        if let Some(declaration) = declaration {
            let at = locations.partition_point(|location| location < declaration);
            if locations.len() == *remaining {
                complete = false;
                if at < *remaining {
                    locations.pop();
                }
            }
            if at < *remaining {
                locations.insert(at, declaration.clone());
            }
        }
        *remaining -= locations.len();
        Ok((locations, complete))
    }
}

/// Call hierarchy already knows the checked call sites. Exclude these before
/// semantic resolution and before accounting for the non-call result budget.
pub(super) fn non_call_references(
    snapshot: &Snapshot,
    span: Span,
    limit: usize,
    include: impl Fn(Span) -> bool,
    cancelled: &dyn Fn() -> bool,
) -> Result<(Availability<Vec<Location>>, bool), ProtocolError> {
    checkpoint(cancelled)?;
    let target = snapshot
        .documents
        .values()
        .find(|document| document.source.id() == span.file)
        .and_then(|document| target_at(snapshot, document, span.start));
    let Some(target) = target else {
        return Ok((semantic_fact_unavailable(snapshot), false));
    };
    let mut plan = Plan::default();
    let id = plan.intern(snapshot, target);
    plan.targets[id].first_reference = Some(0);
    let hits = plan.search(snapshot, limit, include, cancelled)?;
    let mut remaining = limit;
    let (locations, complete) = hits.project(0, None, &mut remaining, cancelled)?;
    Ok((Availability::Known(locations), complete))
}

impl ToolingEngine {
    /// Like `references`, with explicit declaration inclusion and cancellation
    /// during indexing, resolution and projection.
    ///
    /// # Errors
    /// Returns a protocol error for cancellation, expired snapshots or unknown sources.
    pub fn reference_locations(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
        include_declaration: bool,
        cancelled: impl Fn() -> bool,
    ) -> Result<Availability<Vec<Location>>, ProtocolError> {
        checkpoint(&cancelled)?;
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        let Some(target) = target_at(snapshot, document, offset) else {
            return Ok(semantic_fact_unavailable(snapshot));
        };
        let mut plan = Plan::default();
        let id = plan.intern(snapshot, target);
        plan.targets[id].first_reference = Some(0);
        let hits = plan.search(snapshot, usize::MAX, |_| true, &cancelled)?;
        let mut remaining = usize::MAX;
        let declaration = plan.targets[id]
            .declaration
            .as_ref()
            .filter(|_| include_declaration);
        let (locations, _) = hits.project(0, declaration, &mut remaining, &cancelled)?;
        Ok(Availability::Known(locations))
    }

    /// Resolve labelled queries on one snapshot, sharing the reference search.
    /// `limit` budgets reference locations across answers in request order.
    ///
    /// # Errors
    /// Returns an error for expired snapshots or excessive request bounds.
    pub fn batch_query(
        &self,
        snapshot_id: &str,
        items: &[BatchItem],
        diagnostics: &[String],
        limit: Option<usize>,
    ) -> Result<BatchResult, ProtocolError> {
        self.batch_query_cancellable(snapshot_id, items, diagnostics, limit, || false)
    }

    /// Like `batch_query`, without returning partial results on cancellation.
    ///
    /// # Errors
    /// Returns an error for cancellation, expired snapshots or excessive request bounds.
    pub fn batch_query_cancellable(
        &self,
        snapshot_id: &str,
        items: &[BatchItem],
        diagnostics: &[String],
        limit: Option<usize>,
        cancelled: impl Fn() -> bool,
    ) -> Result<BatchResult, ProtocolError> {
        let mut remaining = limit.unwrap_or(DEFAULT_BATCH_LOCATIONS);
        if items.len() > MAX_BATCH_ITEMS
            || diagnostics.len() > MAX_BATCH_ITEMS
            || remaining > MAX_BATCH_LOCATIONS
        {
            return Err(ProtocolError::new(
                "invalid-batch",
                format!(
                    "expected at most {MAX_BATCH_ITEMS} items, {MAX_BATCH_ITEMS} diagnostic sources and {MAX_BATCH_LOCATIONS} reference locations"
                ),
            ));
        }
        checkpoint(&cancelled)?;
        let snapshot = self.snapshot(snapshot_id)?;
        let mut plan = Plan::default();
        let mut selected = Vec::with_capacity(items.len());
        for (rank, item) in items.iter().enumerate() {
            checkpoint(&cancelled)?;
            selected.push(plan.select(snapshot, item, rank));
        }
        let hits = plan.search(snapshot, remaining, |_| true, &cancelled)?;
        let mut answers = Vec::with_capacity(items.len());
        for (item, selection) in items.iter().zip(selected) {
            checkpoint(&cancelled)?;
            let mut answer = BatchAnswer {
                id: item.id.clone(),
                definition: None,
                references: None,
                complete: true,
                error: None,
            };
            match selection {
                Err(error) => {
                    answer.complete = false;
                    answer.error = Some(error);
                }
                Ok(id) => {
                    let target = id.map(|id| &plan.targets[id]);
                    if item.definition || !item.references {
                        answer.definition = Some(target.map_or_else(
                            || semantic_fact_unavailable(snapshot),
                            |target| {
                                target
                                    .declaration
                                    .clone()
                                    .map_or(Availability::Unresolved, Availability::Known)
                            },
                        ));
                    }
                    if item.references || !item.definition {
                        if let Some(target) = target
                            && let Some(rank) = target.first_reference
                        {
                            let declaration = target
                                .declaration
                                .as_ref()
                                .filter(|_| item.include_declaration);
                            let (locations, complete) =
                                hits.project(rank, declaration, &mut remaining, &cancelled)?;
                            answer.complete = complete;
                            if complete || !locations.is_empty() {
                                answer.references = Some(Availability::Known(locations));
                            }
                        } else {
                            answer.references = Some(semantic_fact_unavailable(snapshot));
                        }
                    }
                }
            }
            answers.push(answer);
        }
        let diagnostics = Self::batch_diagnostics(snapshot, diagnostics, &cancelled)?;
        let complete = answers.iter().all(|answer| answer.complete)
            && diagnostics.iter().all(|source| source.error.is_none());
        Ok(BatchResult {
            items: answers,
            diagnostics,
            complete,
        })
    }

    fn batch_diagnostics(
        snapshot: &Snapshot,
        uris: &[String],
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<BatchDiagnostics>, ProtocolError> {
        let mut seen = HashSet::new();
        let mut remaining = MAX_BATCH_LOCATIONS;
        let mut result = Vec::new();
        for uri in uris {
            checkpoint(cancelled)?;
            let document = snapshot.document(uri);
            let canonical = document
                .as_ref()
                .map_or(uri, |document| &document.identity.uri);
            if !seen.insert(canonical) {
                continue;
            }
            let (diagnostics, error) = match document {
                Ok(document) => {
                    let mut projections = diagnostics_for(snapshot, document);
                    let diagnostics = projections.by_ref().take(remaining).collect::<Vec<_>>();
                    let error = projections.next().map(|_| {
                        ProtocolError::new("diagnostic-limit", "batch diagnostic limit reached")
                    });
                    (diagnostics, error)
                }
                Err(error) => (Vec::new(), Some(error)),
            };
            remaining -= diagnostics.len();
            result.push(BatchDiagnostics {
                uri: uri.clone(),
                diagnostics,
                error,
            });
        }
        Ok(result)
    }
}

pub(super) fn diagnostics_for<'a>(
    snapshot: &'a Snapshot,
    document: &'a ParsedDocument,
) -> impl Iterator<Item = DiagnosticProjection> + 'a {
    let blocker = snapshot
        .analysis_blocker
        .as_ref()
        .filter(|_| snapshot.semantic_invalid && !document.diagnostics.iter().any(is_error));
    document
        .diagnostics
        .iter()
        .map(project_diagnostic)
        .chain(blocker.cloned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tooling::{SnapshotOptions, SourceInput};

    const URI: &str = "file:///workspace/app.trn";
    const LIB: &str = "file:///workspace/library.trn";

    fn open(sources: &[(&str, &str)]) -> (ToolingEngine, String) {
        let mut engine = ToolingEngine::default();
        let metadata = engine
            .open_snapshot(
                sources
                    .iter()
                    .map(|&(uri, text)| SourceInput {
                        uri: uri.to_owned(),
                        text: text.to_owned(),
                    })
                    .collect(),
                None,
                None,
                SnapshotOptions {
                    semantic: true,
                    ..SnapshotOptions::default()
                },
            )
            .unwrap();
        (engine, metadata.snapshot_id)
    }

    fn item(id: &str, uri: &str, offset: usize) -> BatchItem {
        BatchItem {
            id: id.to_owned(),
            uri: uri.to_owned(),
            offset,
            definition: false,
            references: false,
            include_declaration: false,
        }
    }

    fn known(answer: &BatchAnswer) -> &[Location] {
        let Some(Availability::Known(locations)) = &answer.references else {
            panic!("expected references, got {answer:?}");
        };
        locations
    }

    #[test]
    fn long_sums_share_selector_contexts() {
        let links = [24, 48].map(|count| {
            let text = format!(
                "namespace app\nclass counter\n    value int = 0\nfunction main;\n    item = instance counter;\n    total int = {}item.value\n",
                "item.value + ".repeat(count - 1)
            );
            let (engine, snapshot) = open(&[(URI, &text)]);
            let target = item("field", URI, text.find(".value").unwrap() + 1);
            let result = engine.batch_query(&snapshot, &[target], &[], None).unwrap();
            assert!(result.complete);
            let references = known(&result.items[0]);
            assert_eq!(references.len(), count);
            for (location, (at, selector)) in references.iter().zip(text.match_indices(".value")) {
                assert_eq!(location.uri, URI);
                assert_eq!(location.span, PublicSpan { start: at + 1, end: at + selector.len() });
            }
            let index = engine.snapshots[&snapshot].reference_index
                .get_or_build(&|| false, || panic!("missing reference index")).unwrap();
            eprintln!("{count} selectors: {} shared links, {} parent entries", index.links.len(), index.parents.len());
            index.links.len()
        });
        assert!(links[1] <= 2 * links[0], "retained links: {links:?}");
    }

    #[test]
    fn safe_and_unsafe_uses_select_distinct_declarations() {
        let text =
            include_str!("../../../../tests/conformance/run/unsafe-declaration-contracts/case.trn");
        let (engine, snapshot) = open(&[(URI, text)]);
        let positions = text
            .match_indices("choose")
            .map(|(offset, _)| offset)
            .collect::<Vec<_>>();
        let (declarations, uses) = positions.split_at(4);
        assert_eq!(uses.len(), 4);
        let items = uses
            .iter()
            .map(|&at| item("call", URI, at))
            .collect::<Vec<_>>();
        let batch = engine.batch_query(&snapshot, &items, &[], None).unwrap();
        for ((&declaration, &site), answer) in declarations.iter().zip(uses).zip(&batch.items) {
            let Availability::Known(definition) = engine.definition(&snapshot, URI, site).unwrap()
            else {
                panic!("no definition for {site}: {batch:?}")
            };
            assert_eq!(definition.span.start, declaration);
            assert_eq!(answer.definition, Some(Availability::Known(definition)));
            let references = known(answer);
            assert_eq!(references.len(), 1);
            assert_eq!(references[0].span.start, site);
            assert_eq!(
                engine
                    .reference_locations(&snapshot, URI, declaration, false, || false)
                    .unwrap(),
                Availability::Known(references.to_vec())
            );
            let Availability::Known(incoming) =
                engine.incoming_calls(&snapshot, URI, site).unwrap()
            else {
                panic!("no hierarchy at {site}")
            };
            assert_eq!(incoming[0].sites, references);
        }
    }

    #[test]
    fn reference_budgets_at_zero_default_and_maximum() {
        let text = format!(
            "namespace app\nfunction main;\n    value = 1\n{}",
            "    print; value\n".repeat(64)
        );
        let (engine, snapshot) = open(&[(URI, &text)]);
        let target = item("local", URI, text.find("value").unwrap());
        let mut items = vec![target; MAX_BATCH_ITEMS];
        let zero = engine
            .batch_query(&snapshot, &items[..1], &[], Some(0))
            .unwrap();
        assert!(!zero.complete && !zero.items[0].complete);
        assert_eq!(zero.items[0].references, None);
        let exact = engine
            .batch_query(&snapshot, &items[..64], &[], None)
            .unwrap();
        assert!(exact.complete);
        assert_eq!(
            known(&exact.items[63])[63].span.start,
            text.rfind("value").unwrap()
        );
        let over = engine
            .batch_query(&snapshot, &items[..65], &[], None)
            .unwrap();
        assert_eq!(over.items[..64], exact.items);
        assert!(!over.complete && !over.items[64].complete);
        assert_eq!(over.items[64].references, None);
        let full = engine
            .batch_query(&snapshot, &items, &[], Some(MAX_BATCH_LOCATIONS))
            .unwrap();
        assert!(full.complete);
        assert_eq!(known(&full.items[255]).len(), 64);
        items[255].include_declaration = true;
        let over = engine
            .batch_query(&snapshot, &items, &[], Some(MAX_BATCH_LOCATIONS))
            .unwrap();
        assert!(!over.complete && !over.items[255].complete);
        assert_eq!(
            known(&over.items[255])[0].span.start,
            text.find("value").unwrap()
        );
        assert_eq!(
            &known(&over.items[255])[1..],
            &known(&full.items[255])[..63]
        );
        items.push(item("overflow", URI, 0));
        assert_eq!(
            engine
                .batch_query(&snapshot, &items, &[], None)
                .unwrap_err()
                .code,
            "invalid-batch"
        );
    }

    #[test]
    fn diagnostics_budget_is_global_and_independent() {
        let (mut engine, snapshot) = open(&[
            (URI, "namespace app\nfunction main;\n    _ = missing\n"),
            (LIB, "namespace library\n"),
        ]);
        let selected = engine.snapshots.get_mut(&snapshot).unwrap();
        let documents = &mut std::sync::Arc::get_mut(selected).unwrap().documents;
        let errors = &mut documents.get_mut(URI).unwrap().diagnostics;
        // Duplicate a real diagnostic rather than checking thousands of bogus declarations.
        let diagnostic = errors[0].clone();
        errors.resize(MAX_BATCH_LOCATIONS, diagnostic.clone());
        documents.get_mut(LIB).unwrap().diagnostics = vec![diagnostic];
        let mut inputs = vec![URI.to_owned(); MAX_BATCH_ITEMS];
        let exact = engine
            .batch_query(&snapshot, &[], &inputs, Some(0))
            .unwrap();
        assert!(exact.complete);
        assert_eq!(exact.diagnostics.len(), 1);
        assert_eq!(exact.diagnostics[0].diagnostics.len(), MAX_BATCH_LOCATIONS);
        inputs[255] = LIB.to_owned();
        let over = engine
            .batch_query(&snapshot, &[], &inputs, Some(0))
            .unwrap();
        assert!(!over.complete);
        assert_eq!(over.diagnostics[0], exact.diagnostics[0]);
        assert_eq!(
            over.diagnostics[1].error.as_ref().unwrap().code,
            "diagnostic-limit"
        );
        assert_eq!(over.diagnostics[1].diagnostics.len(), 0);
        inputs.push(LIB.to_owned());
        assert_eq!(
            engine
                .batch_query(&snapshot, &[], &inputs, None)
                .unwrap_err()
                .code,
            "invalid-batch"
        );
    }

    #[test]
    fn aliases_share_targets_but_not_shadowed_uses() {
        let library = "namespace library\npublic function Answer int;\n    return 42\n";
        let app = "namespace app\nfrom /library import Answer as local-name\nfunction inspect;\n    _ = local-name;\n";
        let other = "file:///workspace/other.trn";
        let shadow = "namespace other\nfunction local-name int;\n    return 1\nfunction main;\n    local-name int = 2\n    local int = local-name\n";
        let (engine, snapshot) = open(&[(LIB, library), (URI, app), (other, shadow)]);
        let mut export = item("export", LIB, library.find("Answer").unwrap());
        export.include_declaration = true;
        let alias = item("alias", URI, app.rfind("local-name").unwrap());
        let local = item("local", other, shadow.rfind("local-name").unwrap());
        let result = engine
            .batch_query(
                &snapshot,
                &[export.clone(), alias.clone(), local.clone()],
                &[],
                None,
            )
            .unwrap();
        assert!(result.complete);
        let [first, second, third] = result.items.as_slice() else {
            panic!()
        };
        assert_eq!(first.definition, second.definition);
        assert_eq!(
            first.references,
            Some(engine.references(&snapshot, URI, alias.offset).unwrap())
        );
        assert!(
            known(first)
                .iter()
                .any(|location| location.uri == LIB && location.span.start == export.offset)
        );
        assert!(known(second).iter().all(|location| location.uri == URI));
        assert!(
            known(second)
                .iter()
                .any(|location| location.span.start == alias.offset)
        );
        assert!(
            known(second)
                .iter()
                .any(|location| location.span.start == app.find("Answer").unwrap())
        );
        assert_eq!(
            known(third),
            &[Location {
                uri: other.to_owned(),
                span: PublicSpan {
                    start: local.offset,
                    end: local.offset + "local-name".len()
                },
            }]
        );
    }

    #[test]
    fn bounded_results_distinguish_truncation_from_zero() {
        let text = "namespace app\nfunction answer int;\n    return 1\nfunction main;\n    _ = answer;\n    _ = answer;\n";
        let (engine, snapshot) = open(&[(URI, text)]);
        let mut first = item("first", URI, text.find("answer").unwrap());
        first.include_declaration = true;
        let mut duplicate = first.clone();
        duplicate.id = "duplicate".into();
        duplicate.include_declaration = false;
        let mut last = duplicate.clone();
        last.id = "last".into();
        let unused = item("unused", URI, text.find("main").unwrap());
        let result = engine
            .batch_query(&snapshot, &[first, duplicate, last, unused], &[], Some(4))
            .unwrap();
        let [first, duplicate, last, unused] = result.items.as_slice() else {
            panic!()
        };
        assert!(!result.complete);
        assert!(first.complete);
        assert_eq!(known(first).len(), 3);
        assert_eq!(known(duplicate), &known(first)[1..2]);
        assert!(!duplicate.complete);
        assert!(!last.complete);
        assert_eq!(last.references, None);
        assert!(unused.complete);
        assert_eq!(known(unused), &[]);
        assert_eq!(
            engine
                .batch_query(&snapshot, &[], &[], Some(MAX_BATCH_LOCATIONS + 1))
                .unwrap_err()
                .code,
            "invalid-batch"
        );
    }

    #[test]
    fn bad_positions_do_not_mask_valid_or_unresolved_answers() {
        let text = "namespace app\n# café\nfunction main;\n    _ = 1\n";
        let (engine, snapshot) = open(&[(URI, text)]);
        let mut valid = item("valid", URI, text.find("main").unwrap());
        valid.definition = true;
        let items = [
            item("invalid", URI, text.find('é').unwrap() + 1),
            item("outside", LIB, 0),
            item("literal", URI, text.find('1').unwrap()),
            valid,
        ];
        let result = engine
            .batch_query(
                &snapshot,
                &items,
                &[LIB.into(), URI.into(), URI.into()],
                None,
            )
            .unwrap();
        let [invalid, outside, literal, valid] = result.items.as_slice() else {
            panic!()
        };
        assert!(!result.complete);
        assert_eq!(invalid.error.as_ref().unwrap().code, "invalid-position");
        assert_eq!(outside.error.as_ref().unwrap().code, "unknown-source");
        assert_eq!(literal.references, Some(Availability::Unresolved));
        assert!(matches!(valid.definition, Some(Availability::Known(_))));
        assert_eq!(valid.references, None);
        assert_eq!(result.diagnostics.len(), 2);
        assert_eq!(
            result.diagnostics[0].error.as_ref().unwrap().code,
            "unknown-source"
        );
        assert_eq!(result.diagnostics[1].uri, URI);
        assert!(result.diagnostics[1].error.is_none());
    }

    #[test]
    fn invalid_semantics_keep_source_diagnostics() {
        let text = "namespace app\nfunction main;\n    _ = missing\n";
        let (engine, snapshot) = open(&[(URI, text)]);
        let query = item("blocked", URI, text.find("main").unwrap());
        let result = engine
            .batch_query(&snapshot, &[query], &[URI.into(), URI.into()], None)
            .unwrap();
        assert_eq!(result.items[0].references, Some(Availability::Invalid));
        assert_eq!(result.items[0].definition, Some(Availability::Invalid));
        let [source] = result.diagnostics.as_slice() else {
            panic!()
        };
        assert!(source.diagnostics[0].message.contains("missing"));
        assert_eq!(
            source.diagnostics,
            engine.editor_diagnostics(&snapshot, URI).unwrap()
        );
    }

    #[test]
    fn canceled_search_does_not_publish_partial_hits() {
        let text =
            "namespace app\nfunction value int;\n    return 1\nfunction main;\n    _ = value;\n";
        let (engine, snapshot) = open(&[(URI, text)]);
        let offset = text.find("value").unwrap();
        let count = std::cell::Cell::new(0);
        let canceled = engine.reference_locations(&snapshot, URI, offset, true, || {
            count.set(count.get() + 1);
            count.get() > 4
        });
        assert_eq!(canceled.unwrap_err().code, "canceled");
        let Availability::Known(found) = engine.references(&snapshot, URI, offset).unwrap() else {
            panic!()
        };
        assert_eq!(
            found
                .iter()
                .map(|location| location.span.start)
                .collect::<Vec<_>>(),
            [offset, text.rfind("value").unwrap()]
        );
    }

    #[test]
    fn concrete_calls_do_not_count_as_interface_references() {
        let text = "namespace app\ninterface shape\n    function area int;\nclass square implements shape\n    function area int;\n        return 1\nfunction main;\n    item = instance square;\n    result int = item.area;\n";
        let (engine, snapshot) = open(&[(URI, text)]);
        let interface = item("interface", URI, text.find("area").unwrap());
        let implementation = item(
            "implementation",
            URI,
            text.find("area int;\n        return").unwrap(),
        );
        let result = engine
            .batch_query(&snapshot, &[interface, implementation], &[], Some(1))
            .unwrap();
        assert!(result.complete);
        let [contract, concrete] = result.items.as_slice() else {
            panic!()
        };
        assert_eq!(known(contract), &[]);
        let start = text.rfind("area").unwrap();
        assert_eq!(
            known(concrete),
            &[Location {
                uri: URI.to_owned(),
                span: PublicSpan {
                    start,
                    end: start + "area".len()
                },
            }]
        );
    }
}
