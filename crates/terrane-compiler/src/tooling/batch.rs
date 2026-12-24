use std::collections::{BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::{
    Availability, DiagnosticProjection, Location, ParsedDocument, ProtocolError, PublicSpan,
    SemanticTarget, Snapshot, ToolingEngine, calls, declaration_location, is_error, is_member_span,
    node_text, project_diagnostic, projected_interfaces, resolve_name_span, selected_invocation,
    semantic_fact_unavailable, target_at,
};
use crate::Span;
use crate::semantics::parallel;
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
    shards: Vec<ReferenceShard>,
    aliases: HashMap<Box<str>, Vec<Box<str>>>,
}

#[derive(Debug, Default)]
struct ReferenceShard {
    names: HashMap<Box<str>, Vec<Span>>,
    invocations: HashMap<Span, Vec<Span>>,
    parents: HashMap<Span, usize>,
    links: Vec<ParentLink>,
    files: HashMap<u32, (String, usize)>,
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
    partial: bool,
    index: &'a mut ReferenceShard,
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
            selected_invocation(self.semantic, self.unit, node)
                .map(|function| {
                    let site = calls::callee_span(node);
                    self.index
                        .invocations
                        .entry(function.span)
                        .or_default()
                        .push(site);
                    site
                })
                .or_else(|| {
                    (self.partial
                        && crate::syntax::call_is_unsafe(node)
                        && !node.children.is_empty())
                    .then(|| calls::callee_span(node))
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
                if node.kind == SyntaxKind::ObjectImport
                    || is_member_span(node, child.span)
                    || (self.partial && node.kind == SyntaxKind::FunctionDeclaration)
                {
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

impl ReferenceShard {
    // Memoize only paths selected by this search. Replaying each path from
    // the root independently would still take quadratic time on long chains.
    fn context<'a>(
        &self,
        root: &'a SyntaxNode,
        id: usize,
        resolved: &mut HashMap<usize, &'a SyntaxNode>,
    ) -> &'a SyntaxNode {
        if let Some(&node) = resolved.get(&id) {
            return node;
        }
        let node = match self.links[id] {
            ParentLink::Root => root,
            ParentLink::Child { parent, index } => {
                let parent = self.context(root, parent, resolved);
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
}

impl ReferenceIndex {
    fn build(
        snapshot: &Snapshot,
        semantic: &crate::SemanticPackage,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> Result<Self, ProtocolError> {
        let visible: HashMap<_, _> = semantic
            .units
            .iter()
            .enumerate()
            .filter(|(_, unit)| !unit.source_path.starts_with("<terrane>"))
            .map(|(id, unit)| (unit.source.id(), id))
            .collect();
        let sources: Vec<_> = snapshot
            .documents
            .iter()
            .filter_map(|(uri, document)| {
                Some((uri, document, *visible.get(&document.source.id())?))
            })
            .collect();
        let shards = parallel::map_chunks(&sources, snapshot.bytes, |chunk| {
            let mut shard = ReferenceShard::default();
            for &(uri, document, id) in chunk {
                let unit = &semantic.units[id];
                shard.files.insert(document.source.id(), (uri.clone(), id));
                Indexer {
                    document,
                    semantic,
                    unit,
                    cancelled,
                    partial: snapshot.semantic_invalid,
                    index: &mut shard,
                }
                .visit(
                    snapshot.navigation_root(document, unit),
                    None,
                    ParentLink::Root,
                )?;
            }
            Ok::<_, ProtocolError>(shard)
        })
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
        let mut index = Self {
            shards,
            aliases: HashMap::new(),
        };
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
                    .filter(|unit| visible.contains_key(&unit.source.id()))
                    .flat_map(|unit| {
                        unit.scopes
                            .iter()
                            .flat_map(|scope| &scope.symbols.local)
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
                && index
                    .shards
                    .iter()
                    .any(|shard| shard.names.contains_key(name))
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
    origin: Option<Span>,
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
            && let Some(&id) = existing.iter().find(|&&id| {
                self.targets[id].function == function
                    && self.targets[id].origin == target.declaration_span
            })
        {
            return id;
        }
        let id = self.targets.len();
        self.targets.push(Target {
            declaration: declaration_location(snapshot, &target),
            name: target.name,
            function,
            origin: target.declaration_span,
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
        include: impl Fn(Span) -> bool + Sync,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> Result<Hits<'a>, ProtocolError> {
        let mut hits = Hits::new(limit);
        if !self
            .targets
            .iter()
            .any(|target| target.first_reference.is_some())
        {
            return Ok(hits);
        }
        let Some(semantic) = snapshot.navigation_bindings() else {
            return Ok(hits);
        };
        let index = snapshot.reference_index.get_or_build(cancelled, || {
            ReferenceIndex::build(snapshot, semantic, cancelled)
        })?;
        checkpoint(cancelled)?;
        let names = self.spellings(index);
        // Checked calls are direct lookups. Only fan out a warm search when
        // there is substantial unresolved candidate work left to do.
        let work = if index.shards.len() > 1 {
            index
                .shards
                .iter()
                .map(|shard| {
                    names
                        .iter()
                        .filter_map(|name| shard.names.get(*name))
                        .map(|sites| std::mem::size_of_val(sites.as_slice()))
                        .sum::<usize>()
                })
                .sum()
        } else {
            0
        };
        let search = |shard: &'a ReferenceShard, hits: &mut Hits<'a>| {
            self.search_shard(snapshot, shard, &names, &include, cancelled, hits)
        };
        if parallel::worker_count(index.shards.len(), work) < 2 {
            for shard in &index.shards {
                search(shard, &mut hits)?;
            }
        } else {
            let partitions = parallel::map_ordered(index.shards.iter(), work, |shard| {
                let mut local = Hits::new(limit);
                search(shard, &mut local)?;
                Ok::<_, ProtocolError>(local)
            });
            // One bounded prefix per worker suffices for the global prefix.
            for partition in partitions {
                let local = partition?;
                hits.truncated.extend(local.truncated);
                for hit in local.uses {
                    checkpoint(cancelled)?;
                    hits.insert(hit);
                }
            }
        }
        Ok(hits)
    }

    fn search_shard<'a>(
        &self,
        snapshot: &'a Snapshot,
        index: &'a ReferenceShard,
        names: &HashSet<&str>,
        include: &impl Fn(Span) -> bool,
        cancelled: &dyn Fn() -> bool,
        hits: &mut Hits<'a>,
    ) -> Result<(), ProtocolError> {
        for target in &self.targets {
            let (Some(rank), Some(function)) = (target.first_reference, target.function) else {
                continue;
            };
            if let Some(sites) = index.invocations.get(&function) {
                for &span in sites {
                    checkpoint(cancelled)?;
                    if include(span) {
                        hits.insert((rank, &index.files[&span.file].0, span.start, span.end));
                    }
                }
            }
        }
        let mut resolved = HashMap::new();
        for &spelling in names {
            let Some(candidates) = index.names.get(spelling) else {
                continue;
            };
            for &span in candidates {
                checkpoint(cancelled)?;
                if !include(span) {
                    continue;
                }
                let (uri, id) = &index.files[&span.file];
                let document = &snapshot.documents[uri];
                let unit = &snapshot
                    .navigation_bindings()
                    .expect("indexed bindings")
                    .units[*id];
                let parent = index.parents.get(&span).map(|&id| {
                    index.context(snapshot.navigation_root(document, unit), id, &mut resolved)
                });
                let Some(candidate) = resolve_name_span(snapshot, document, unit, span, parent)
                else {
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
                    if target.origin != candidate.declaration_span {
                        continue;
                    }
                    let uri = document.identity.uri.as_str();
                    if target.declaration.as_ref().is_some_and(|location| {
                        location.uri == uri && location.span == PublicSpan::from(span)
                    }) {
                        continue;
                    }
                    hits.insert((rank, uri, span.start, span.end));
                }
            }
        }
        Ok(())
    }
}

/// A single bounded prefix in first-request order suffices: later duplicate
/// items and optional declarations can only reduce the remaining budget.
struct Hits<'a> {
    limit: usize,
    uses: BTreeSet<(usize, &'a str, usize, usize)>,
    truncated: HashSet<usize>,
}

impl<'a> Hits<'a> {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            uses: BTreeSet::new(),
            truncated: HashSet::new(),
        }
    }

    fn insert(&mut self, hit: (usize, &'a str, usize, usize)) {
        self.uses.insert(hit);
        if self.uses.len() > self.limit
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
    include: impl Fn(Span) -> bool + Sync,
    cancelled: &(dyn Fn() -> bool + Sync),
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
        cancelled: impl Fn() -> bool + Sync,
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
        if snapshot.semantic_invalid && locations.is_empty() {
            return Ok(Availability::Invalid);
        }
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
        cancelled: impl Fn() -> bool + Sync,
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
                complete: !snapshot.semantic_invalid,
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
                            answer.complete = complete && !snapshot.semantic_invalid;
                            if snapshot.semantic_invalid && complete && locations.is_empty() {
                                answer.references = Some(Availability::Invalid);
                            } else if complete || !locations.is_empty() {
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
            index.shards.iter().map(|shard| shard.links.len()).sum::<usize>()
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
        assert!(
            matches!(&result.items[0].definition, Some(Availability::Known(site)) if site.span.start == text.find("main").unwrap())
        );
        assert!(!result.complete && !result.items[0].complete);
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
    fn namespace_statements_do_not_mask_inherited_definitions() {
        let parent = "namespace app\nfunction answer int;\n    return 42\n";
        let child = "namespace app/sub\nprint; 'bare'\nfunction main;\n    print; (answer;)\n";
        let (engine, id) = open(&[(URI, child), (LIB, parent)]);
        let definition = engine
            .definition(&id, URI, child.find("answer").unwrap())
            .unwrap();
        assert!(
            matches!(&definition, Availability::Known(site) if site.uri == LIB && site.span.start == parent.find("answer").unwrap()),
            "{definition:?}"
        );
    }

    #[test]
    fn damaged_bindings_do_not_expose_ancestor_references() {
        let parent = "namespace app\nfunction answer int;\n    return 1\nfunction outer int;\n    return answer;\n";
        let child = "namespace app/sub\nfunction main;\n    _ = answer;\n    _ = intact;\nfunction intact int;\n    return 7\n";
        let child_uri = "file:///workspace/sub.trn";
        for (item_text, known_child) in [
            ("function answer int;\n    return 2", true),
            ("function answer int;\n    return missing-name", true),
            ("function answer int;\n    return 'unfinished", false),
            ("from /app/lib import answer as", false),
            ("import /missing", false),
            ("import /other", false),
            ("from /other import answer", false),
            ("function ;", false),
        ] {
            let broken = format!("namespace app/sub\n{item_text}\n");
            let damaged = if item_text.contains("/other") {
                "namespace other\npublic function answer int;\n    return 'unfinished\n"
            } else {
                "namespace other\npublic function answer int;\n    return 4\n"
            };
            let (engine, id) = open(&[
                (URI, parent),
                (child_uri, child),
                (LIB, &broken),
                (
                    "file:///workspace/exports.trn",
                    "namespace app/lib\npublic function answer int;\n    return 3\n",
                ),
                ("file:///workspace/damaged.trn", damaged),
            ]);
            let use_at = child.find("answer").unwrap();
            let result = engine
                .batch_query(
                    &id,
                    &[
                        item("use", child_uri, use_at),
                        item("outer", URI, parent.find("answer").unwrap()),
                        item("intact", child_uri, child.find("intact").unwrap()),
                    ],
                    &[],
                    None,
                )
                .unwrap();
            let selected = &result.items[0];
            if known_child {
                assert!(
                    matches!(&selected.definition, Some(Availability::Known(site)) if site.uri == LIB),
                    "{item_text}: {selected:?}"
                );
                assert_eq!(known(selected)[0].uri, child_uri);
                assert_eq!(known(selected)[0].span.start, use_at);
            } else {
                assert_eq!(
                    selected.definition,
                    Some(Availability::Invalid),
                    "{item_text}"
                );
                assert_eq!(
                    selected.references,
                    Some(Availability::Invalid),
                    "{item_text}"
                );
                assert!(!selected.complete);
            }
            let outer = known(&result.items[1]);
            assert_eq!(outer.len(), 1, "{item_text}: {outer:?}");
            assert_eq!(outer[0].uri, URI);
            assert_eq!(outer[0].span.start, parent.rfind("answer").unwrap());
            assert!(
                matches!(&result.items[2].definition, Some(Availability::Known(site)) if site.uri == child_uri && site.span.start == child.rfind("intact").unwrap()),
                "{item_text}: {result:?}"
            );
        }
    }

    #[test]
    fn recovery_excludes_shadowed_ambiguous_and_broken_names() {
        let app = concat!(
            "namespace app\n",
            "function first;\n    _ = answer;\n",
            "function echo; answer int\n    print; answer\n",
            "function collision; answer int, answer int\n    _ = answer\n",
            "function shadow;\n    answer int = 2\n    _ = answer\n",
            "function bad;\n    print; 'unfinished\n",
        );
        let lib = "namespace app\nfunction answer int;\n    return 42\n";
        let (engine, id) = open(&[(URI, app), (LIB, lib)]);
        let offset = app.find("answer").unwrap();
        let found = engine.references(&id, URI, offset).unwrap();
        let Availability::Known(sites) = found else {
            panic!("{found:?}")
        };
        assert_eq!(
            sites
                .iter()
                .filter(|site| site.uri == URI)
                .map(|site| site.span.start)
                .collect::<Vec<_>>(),
            [offset]
        );
        let parameter_use = app.find("print; answer").unwrap() + "print; ".len();
        let parameter = engine.definition(&id, URI, parameter_use).unwrap();
        assert!(
            matches!(&parameter, Availability::Known(site) if site.uri == URI && site.span.start == app.find("answer int").unwrap()),
            "{parameter:?}"
        );
        let collision = app.find("_ = answer\n").unwrap() + 4;
        assert_eq!(
            engine.definition(&id, URI, collision).unwrap(),
            Availability::Invalid
        );
        let shadow = engine
            .definition(&id, URI, app.rfind("answer").unwrap())
            .unwrap();
        assert!(
            matches!(&shadow, Availability::Known(site) if site.uri == URI && site.span.start == app.rfind("answer int").unwrap()),
            "{shadow:?}"
        );
        assert_eq!(
            engine
                .definition(&id, URI, app.find("bad").unwrap())
                .unwrap(),
            Availability::Invalid
        );

        let duplicate = format!("{lib}function answer int;\n    return 0\n");
        let (engine, id) = open(&[(URI, app), (LIB, &duplicate)]);
        assert_eq!(
            engine.definition(&id, URI, offset).unwrap(),
            Availability::Invalid
        );
        assert_eq!(
            engine.references(&id, URI, offset).unwrap(),
            Availability::Invalid
        );

        let constants = "namespace app\nconstant fixed int = 1\nconstant fixed int = 2\nfunction use;\n    _ = answer;\n    _ = fixed\n";
        let (engine, id) = open(&[(URI, constants), (LIB, lib)]);
        assert!(
            matches!(engine.definition(&id, URI, constants.find("answer").unwrap()).unwrap(),
            Availability::Known(site) if site.uri == LIB)
        );
        assert_eq!(
            engine
                .definition(&id, URI, constants.rfind("fixed").unwrap())
                .unwrap(),
            Availability::Invalid
        );
    }

    #[test]
    fn parallel_search_respects_order_limits_and_cancellation() {
        // Enough source bytes and unresolved candidates for both parallel
        // paths; the malformed function prevents checked-call shortcuts.
        const USES: usize = 512;
        let documents = (0..8)
            .map(|index| {
                (
                    format!("file:///workspace/{index}.trn"),
                    format!(
                        "namespace app\nfunction use{index};\n{}",
                        "    _ = answer;\n".repeat(USES)
                    ),
                )
            })
            .collect::<Vec<_>>();
        let lib = "namespace app\nfunction answer int;\n    return 42\nfunction broken;\n    print; 'unfinished\n";
        let mut sources = vec![(LIB, lib)];
        sources.extend(
            documents
                .iter()
                .rev()
                .map(|(uri, text)| (uri.as_str(), text.as_str())),
        );
        let (engine, id) = open(&sources);
        let selected = item("answer", LIB, lib.find("answer").unwrap());
        let checks = std::sync::atomic::AtomicUsize::new(0);
        let error = engine
            .batch_query_cancellable(&id, std::slice::from_ref(&selected), &[], None, || {
                checks.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 40
            })
            .unwrap_err();
        assert_eq!(error.code, "canceled");
        let result = engine
            .batch_query(&id, std::slice::from_ref(&selected), &[], Some(USES + 2))
            .unwrap();
        assert!(!result.complete);
        let sites = known(&result.items[0]);
        assert_eq!(sites.len(), USES + 2);
        assert_eq!(sites[0].uri, documents[0].0);
        assert_eq!(
            sites[USES - 1].span.start,
            documents[0].1.rfind("answer").unwrap()
        );
        assert_eq!(sites[USES].uri, documents[1].0);
        assert_eq!(
            sites[USES].span.start,
            documents[1].1.find("answer").unwrap()
        );
        let all = engine.batch_query(&id, &[selected], &[], None).unwrap();
        assert_eq!(known(&all.items[0]).len(), documents.len() * USES);
        assert_eq!(&known(&all.items[0])[..USES + 2], sites);
    }

    #[test]
    fn canceled_search_does_not_publish_partial_hits() {
        let text =
            "namespace app\nfunction value int;\n    return 1\nfunction main;\n    _ = value;\n";
        let (engine, snapshot) = open(&[(URI, text)]);
        let offset = text.find("value").unwrap();
        let count = std::sync::atomic::AtomicUsize::new(0);
        let canceled = engine.reference_locations(&snapshot, URI, offset, true, || {
            count.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 4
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
