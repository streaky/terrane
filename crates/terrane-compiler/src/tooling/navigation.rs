//! Snapshot-local analysis state and opt-in, isolated test views of a declaration.

use super::{
    Availability, ChangeImpact, ComposedSources, DiagnosticProjection, ImpactedTest, Location,
    ParsedDocument, ProtocolError, Snapshot, SnapshotOptions, ToolingEngine, canonical_path,
    path_uri, serialization_error, uri_path,
};
use crate::testing::TestTier;
use crate::{SourceFile, SourceRole};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(super) fn project<T: Serialize>(
    result: Result<T, ProtocolError>,
) -> Result<serde_json::Value, ProtocolError> {
    serde_json::to_value(result?).map_err(serialization_error)
}

/// Request-local index. All dependant graphs share the same captured buffers.
/// Filesystem resolution belongs on the query worker.
#[derive(Default)]
pub struct ImpactOverlays(BTreeMap<PathBuf, (String, Arc<str>)>);

impl FromIterator<(String, Arc<str>)> for ImpactOverlays {
    fn from_iter<I: IntoIterator<Item = (String, Arc<str>)>>(inputs: I) -> Self {
        Self(
            inputs
                .into_iter()
                .filter_map(|(uri, text)| {
                    let path = canonical_path(&uri_path(&uri)?);
                    Some((path, (uri, text)))
                })
                .collect(),
        )
    }
}

#[derive(Default)]
struct TierOverlays<'a> {
    uris: BTreeMap<&'a Path, &'a str>,
    sources: BTreeMap<PathBuf, SourceFile>,
}

impl ImpactOverlays {
    fn for_package(&self, package: &crate::Package) -> BTreeMap<TestTier, TierOverlays<'_>> {
        let mut result = BTreeMap::<_, TierOverlays<'_>>::new();
        for (path, (uri, text)) in self
            .0
            .range::<PathBuf, _>(&package.root..)
            .take_while(|(path, _)| path.starts_with(&package.root))
        {
            let Some(tier) = path
                .strip_prefix(&package.root)
                .ok()
                .and_then(|relative| package.testing.tier_for_source(relative))
            else {
                continue;
            };
            let entry = result.entry(tier).or_default();
            entry.uris.insert(path, uri);
            entry.sources.insert(
                path.clone(),
                SourceFile::from_shared(0, path.clone(), Arc::clone(text)),
            );
        }
        result
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnalysisState {
    Ready,
    Blocked,
    NotYetAnalyzed,
}

#[derive(Clone, Debug, Serialize)]
pub struct AnalysisScope {
    pub package: Option<String>,
    pub manifest: Option<String>,
    pub tier: Option<&'static str>,
    pub profile: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AnalysisStatus {
    pub state: AnalysisState,
    pub scope: AnalysisScope,
    pub blocker: Option<DiagnosticProjection>,
}

#[derive(Debug, Serialize)]
pub struct ImpactReport {
    pub analysis: AnalysisStatus,
    pub impact: Availability<ChangeImpact>,
    pub test_tiers: Vec<TierImpact>,
    pub complete: bool,
}

/// A path's positions belong to the tier in which the test was discovered, not
/// necessarily a file in the production graph. Keep only the referenced texts.
#[derive(Debug, Serialize)]
pub struct TierImpact {
    pub tier: &'static str,
    pub state: &'static str,
    pub snapshot_id: Option<String>,
    pub tests: Vec<ImpactedTest>,
    pub error: Option<ProtocolError>,
    pub complete: bool,
    #[serde(skip)]
    sources: BTreeMap<String, SourceFile>,
}

impl TierImpact {
    #[must_use]
    pub fn source(&self, uri: &str) -> Option<&SourceFile> {
        self.sources.get(uri)
    }

    fn empty(tier: TestTier, state: &'static str) -> Self {
        Self {
            tier: tier.name(),
            state,
            snapshot_id: None,
            tests: Vec::new(),
            error: None,
            complete: state == "empty",
            sources: BTreeMap::new(),
        }
    }
}

impl ToolingEngine {
    /// Match the actual URI captured for a buffer, never a filesystem alias
    /// of a separately edited document.
    #[must_use]
    pub fn exact_snapshot_source(&self, snapshot_id: &str, uri: &str) -> Option<&SourceFile> {
        Some(&self.snapshots.get(snapshot_id)?.documents.get(uri)?.source)
    }

    /// Returns exact, immutable source bytes and line boundaries, including for unopened files.
    ///
    /// # Errors
    /// Returns a protocol error for an expired snapshot or an unrelated URI.
    pub fn snapshot_source(
        &self,
        snapshot_id: &str,
        uri: &str,
    ) -> Result<&SourceFile, ProtocolError> {
        Ok(&self.snapshot(snapshot_id)?.document(uri)?.source)
    }

    /// Tests exact membership of an already composed dependency. This lookup
    /// performs no filesystem scan or implicit refresh of the caller package.
    #[must_use]
    pub fn is_dependency_source(&self, snapshot_id: &str, uri: &str) -> bool {
        self.snapshots.get(snapshot_id).is_some_and(|snapshot| {
            snapshot.documents.get(uri).is_some_and(|document| {
                snapshot
                    .package
                    .library_source_ids
                    .contains(&document.source.id())
            })
        })
    }

    /// Exact dependency URIs for retaining open-package membership without
    /// pinning the syntax, semantic graph, or any source bytes.
    pub fn dependency_sources(&self, snapshot_id: &str) -> impl Iterator<Item = &str> {
        self.snapshots
            .get(snapshot_id)
            .into_iter()
            .flat_map(|snapshot| {
                snapshot.documents.iter().filter_map(|(uri, document)| {
                    snapshot
                        .package
                        .library_source_ids
                        .contains(&document.source.id())
                        .then_some(uri.as_str())
                })
            })
    }

    /// Returns semantic availability independently of any particular symbol lookup.
    ///
    /// # Errors
    /// Returns a protocol error for an expired snapshot.
    pub fn analysis_status(&self, snapshot_id: &str) -> Result<AnalysisStatus, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let state = if snapshot.semantic_invalid {
            AnalysisState::Blocked
        } else if snapshot.semantic.is_some() {
            AnalysisState::Ready
        } else {
            AnalysisState::NotYetAnalyzed
        };
        let tier = snapshot
            .package
            .units
            .iter()
            .find_map(|unit| match unit.role {
                SourceRole::UnitTest => Some(TestTier::Unit.name()),
                SourceRole::IntegrationTest => Some(TestTier::Integration.name()),
                SourceRole::EndToEndTest => Some(TestTier::EndToEnd.name()),
                SourceRole::Production | SourceRole::Bundled => None,
            });
        Ok(AnalysisStatus {
            state,
            scope: AnalysisScope {
                package: snapshot
                    .manifest
                    .as_ref()
                    .map(|_| snapshot.package.identity.clone()),
                manifest: snapshot.manifest.as_ref().map(|input| input.uri.clone()),
                tier,
                profile: snapshot.package.profile.name.clone(),
            },
            blocker: snapshot.analysis_blocker.clone(),
        })
    }

    pub(super) fn query_impact(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
        include_tests: bool,
    ) -> Result<serde_json::Value, ProtocolError> {
        project(self.impact_report(
            snapshot_id,
            uri,
            offset,
            include_tests,
            &ImpactOverlays::default(),
            || false,
        ))
    }

    /// Computes change impact and, for a production package, discovers candidate
    /// tests in each configured tier. No runner is built or executed. Test views
    /// inherit the original manifest and consumer permission, never the caller's.
    ///
    /// # Errors
    /// Returns a lookup or cancellation error. A broken test tier is reported
    /// independently and cannot erase the production callers or other tiers.
    pub fn impact_report(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
        include_tests: bool,
        overlays: &ImpactOverlays,
        canceled: impl Fn() -> bool + Sync,
    ) -> Result<ImpactReport, ProtocolError> {
        let analysis = self.analysis_status(snapshot_id)?;
        let mut impact = self.change_impact_cancellable(snapshot_id, uri, offset, &canceled)?;
        let snapshot = self.snapshot(snapshot_id)?;
        let mut test_tiers = Vec::new();
        if let Availability::Known(change) = &mut impact
            && snapshot.manifest.is_some()
            && analysis.scope.tier.is_none()
        {
            // A suite is a separate package, not a test tier of this graph.
            // Never grant it permission inherited from the outer manifest.
            if let Some(suite) = &snapshot.package.testing.suite {
                change.limitations.push(format!(
                    "The selected test suite `{}` has a separate package graph. Open that package to include its tests.",
                    suite.display()
                ));
                change.complete = false;
            } else {
                let mut by_tier = if include_tests {
                    overlays.for_package(&snapshot.package)
                } else {
                    BTreeMap::new()
                };
                for &tier in snapshot.package.testing.roots.keys() {
                    if canceled() {
                        return Err(ProtocolError::new("canceled", "change impact was canceled"));
                    }
                    let view = if include_tests {
                        match snapshot.tier_impact(
                            tier,
                            &change.target.selection,
                            by_tier.remove(&tier).unwrap_or_default(),
                            &canceled,
                        ) {
                            Ok(view) => view,
                            Err(error) if error.code == "canceled" => return Err(error),
                            Err(error) => TierImpact {
                                error: Some(error),
                                ..TierImpact::empty(tier, "blocked")
                            },
                        }
                    } else {
                        TierImpact::empty(tier, "skipped")
                    };
                    test_tiers.push(view);
                }
            }
        }
        let complete = matches!(&impact, Availability::Known(change) if change.complete)
            && test_tiers.iter().all(|view| view.complete);
        Ok(ImpactReport {
            analysis,
            impact,
            test_tiers,
            complete,
        })
    }
}

impl Snapshot {
    fn compose_tier(
        &self,
        tier: TestTier,
        mut overlays: TierOverlays<'_>,
    ) -> Result<Option<ComposedSources>, ProtocolError> {
        let Some(units) =
            crate::testing::test_units(&self.package, Some(tier), &mut overlays.sources)
                .map_err(|errors| {
                    ProtocolError::new(
                        "invalid-test-tier",
                        errors
                            .into_iter()
                            .map(|error| error.diagnostic.message)
                            .collect::<Vec<_>>()
                            .join("; "),
                    )
                })?
                .remove(&tier)
        else {
            return Ok(None);
        };
        // Reopening the manifest would rediscover changed dependencies and
        // misclassify the captured library sources as additional root units.
        let mut package = self.package.clone();
        let production: HashSet<_> = package.units.iter().map(|unit| unit.source.id()).collect();
        let mut documents = self
            .documents
            .iter()
            .filter(|(_, doc)| production.contains(&doc.source.id()))
            .map(|(uri, doc)| (uri.clone(), doc.clone()))
            .collect::<BTreeMap<_, _>>();
        for unit in &units {
            let source = &unit.source;
            let uri = overlays
                .uris
                .get(source.path())
                .map_or_else(|| path_uri(source.path()), |uri| (*uri).to_owned());
            documents.insert(
                uri.clone(),
                ParsedDocument::parse(source.clone(), uri, false),
            );
        }
        crate::testing::attach_tests(&mut package, units);
        //# SECURITY-BEGIN [editor.workspace-consumers]
        // Test tiers inherit only this captured package's permission. A suite
        // has its own manifest and must be opened in its own context.
        let options = SnapshotOptions {
            semantic: true,
            testing: true,
            allow_consumer_execution: self.allow_consumer_execution,
            ..SnapshotOptions::default()
        };
        //# SECURITY-END [editor.workspace-consumers]
        Ok(Some(ComposedSources {
            id: format!("{}:{}", self.metadata.snapshot_id, tier.name()),
            documents,
            package,
            manifest: self.manifest.clone(),
            lock: None,
            options,
        }))
    }

    fn tier_impact(
        &self,
        tier: TestTier,
        target: &Location,
        overlays: TierOverlays<'_>,
        canceled: &(dyn Fn() -> bool + Sync),
    ) -> Result<TierImpact, ProtocolError> {
        let _shared = crate::shared_cache::preparation_scope();
        let Some(inputs) = self.compose_tier(tier, overlays)? else {
            return Ok(TierImpact::empty(tier, "empty"));
        };
        // One transient graph at a time. Its consumers and source leases belong
        // to this engine, not to a live document or to the build inventory.
        let mut view = ToolingEngine::new(1, usize::MAX);
        if canceled() {
            return Err(ProtocolError::new("canceled", "change impact was canceled"));
        }
        let metadata = view.check_composed(inputs, None, |_| {})?;
        let id = &metadata.snapshot_id;
        let status = view.analysis_status(id)?;
        if let Some(blocker) = status.blocker {
            return Err(ProtocolError::new(&blocker.code, blocker.message));
        }
        let Availability::Known(change) =
            view.change_impact_cancellable(id, &target.uri, target.span.start, canceled)?
        else {
            return Err(ProtocolError::new(
                "unavailable-target",
                "declaration is not available in this test tier",
            ));
        };
        if change.target.selection != *target {
            return Err(ProtocolError::new(
                "unavailable-target",
                "declaration changed in this test tier",
            ));
        }
        let mut sources = BTreeMap::new();
        for item in change.tests.iter().flat_map(|test| &test.path) {
            let uri = &item.selection.uri;
            if !sources.contains_key(uri) {
                sources.insert(uri.clone(), view.snapshot_source(id, uri)?.clone());
            }
        }
        Ok(TierImpact {
            tier: tier.name(),
            state: "ready",
            snapshot_id: Some(metadata.snapshot_id),
            tests: change.tests,
            complete: change.complete,
            error: None,
            sources,
        })
    }
}
