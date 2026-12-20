//! Snapshot-local analysis state and opt-in, isolated test views of a declaration.

use super::{
    Availability, ChangeImpact, DiagnosticProjection, EditorSource, ImpactedTest, Location,
    ProtocolError, Snapshot, SnapshotOptions, ToolingEngine, canonical_path, serialization_error,
    uri_path,
};
use crate::testing::TestTier;
use crate::{SourceFile, SourceRole};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Arc;

pub(super) fn project<T: Serialize>(
    result: Result<T, ProtocolError>,
) -> Result<serde_json::Value, ProtocolError> {
    serde_json::to_value(result?).map_err(serialization_error)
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
            &BTreeMap::new(),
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
        overlays: &BTreeMap<String, Arc<str>>,
        canceled: impl Fn() -> bool,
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
                for &tier in snapshot.package.testing.roots.keys() {
                    if canceled() {
                        return Err(ProtocolError::new("canceled", "change impact was canceled"));
                    }
                    let view = if include_tests {
                        match snapshot.tier_impact(
                            tier,
                            &change.target.selection,
                            overlays,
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
    fn tier_sources(
        &self,
        tier: TestTier,
        overlays: &BTreeMap<String, Arc<str>>,
    ) -> Result<Option<Vec<EditorSource>>, ProtocolError> {
        let package = &self.package;
        let mut paths = BTreeMap::new();
        let mut tests = BTreeMap::new();
        for (uri, text) in overlays {
            let Some(path) = uri_path(uri).map(|path| canonical_path(&path)) else {
                continue;
            };
            if path
                .strip_prefix(&package.root)
                .ok()
                .and_then(|path| package.testing.tier_for_source(path))
                == Some(tier)
            {
                paths.insert(path.clone(), uri);
                tests.insert(
                    path.clone(),
                    SourceFile::from_shared(0, path, Arc::clone(text)),
                );
            }
        }
        let Some(units) = crate::testing::test_units(package, Some(tier), &mut tests)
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
        // Feed only the selected tier plus the *captured* production sources. The
        // normal snapshot loader still checks membership, containment and profile.
        let mut sources = Vec::with_capacity(package.units.len() + units.len());
        let uris = self
            .documents
            .iter()
            .map(|(uri, document)| (document.source.id(), uri))
            .collect::<std::collections::HashMap<_, _>>();
        for unit in &package.units {
            let uri = uris[&unit.source.id()];
            sources.push(EditorSource {
                uri: uri.clone(),
                source: unit.source.clone(),
            });
        }
        for unit in units {
            let source = unit.source;
            sources.push(if let Some(&uri) = paths.get(source.path()) {
                EditorSource {
                    uri: uri.clone(),
                    source,
                }
            } else {
                EditorSource::from_file(source)
            });
        }
        Ok(Some(sources))
    }

    fn tier_impact(
        &self,
        tier: TestTier,
        target: &Location,
        overlays: &BTreeMap<String, Arc<str>>,
        canceled: &dyn Fn() -> bool,
    ) -> Result<TierImpact, ProtocolError> {
        let Some(sources) = self.tier_sources(tier, overlays)? else {
            return Ok(TierImpact::empty(tier, "empty"));
        };
        // One transient graph at a time. Its consumers and source leases belong
        // to this engine, not to a live document or to the build inventory.
        let mut view = ToolingEngine::new(1, usize::MAX);
        if canceled() {
            return Err(ProtocolError::new("canceled", "change impact was canceled"));
        }
        //# SECURITY-BEGIN [editor.workspace-consumers]
        // A tier is part of this exact manifest; never accept a permission
        // override or a replacement manifest from an impact request.
        let metadata = view.open_editor_snapshot(
            sources,
            self.manifest.clone(),
            None,
            SnapshotOptions {
                semantic: true,
                testing: true,
                allow_consumer_execution: self.allow_consumer_execution,
                ..SnapshotOptions::default()
            },
        )?;
        //# SECURITY-END [editor.workspace-consumers]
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
