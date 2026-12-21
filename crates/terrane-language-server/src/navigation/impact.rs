use super::{Admission, Backend, Query, available, calls::item_for, failure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use terrane_compiler::tooling::{
    Availability, CallItem, ChangeImpact, ImpactOverlays, ImpactedTest, TierImpact,
};
use tower_lsp_server::jsonrpc::{Error, Result};
use tower_lsp_server::ls_types::{Position, ProgressToken, TextDocumentIdentifier};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImpactParams {
    text_document: TextDocumentIdentifier,
    position: Position,
    version: Option<i32>,
    include_tests: Option<bool>,
    include_dependants: Option<bool>,
    work_done_token: Option<ProgressToken>,
}

impl Backend {
    /// Report checked callers, possible uses and candidate tests, including
    /// evidence from open dependants and isolated test tiers when requested.
    ///
    /// # Errors
    /// Returns a request error for a stale revision, invalid position or cancellation.
    pub async fn change_impact(&self, params: ImpactParams) -> Result<Value> {
        let anchor = &params.text_document.uri;
        self.tracked(
            anchor,
            "Find change impact",
            params.work_done_token,
            |trace| async move {
                let query = self.current(anchor, params.version, trace.clone()).await?;
                let offset = query.selected(params.position)?;
                let include_tests = params.include_tests.unwrap_or(true);
                let include_dependants = params.include_dependants.unwrap_or(true);
                let overlays = if include_tests {
                    self.documents
                        .read()
                        .await
                        .iter()
                        .map(|(uri, document)| (uri.to_string(), document.text.clone()))
                        .collect::<BTreeMap<_, _>>()
                } else {
                    BTreeMap::new()
                };
                let others = if include_dependants {
                    trace.phase("resolving-target");
                    let selected = self
                        .run(query.clone(), Admission::Queue, move |query| {
                            query
                                .engine()?
                                .call_item_cancellable(
                                    query.id(),
                                    query.anchor.as_str(),
                                    offset,
                                    || query.trace.canceled(),
                                )
                                .map_err(|error| failure(&error))
                        })
                        .await?;
                    if let Availability::Known(target) = selected {
                        self.dependants(&query, &target.selection, &trace).await?
                    } else {
                        Vec::new()
                    }
                } else {
                    Vec::new()
                };
                self.run(query, Admission::Queue, move |query| {
                    trace.phase(if include_tests {
                        "checking-callers-and-tests"
                    } else {
                        "checking-callers"
                    });
                    let overlays: ImpactOverlays = overlays.into_iter().collect();
                    let (mut response, target) =
                        query.impact(query.anchor.as_str(), offset, include_tests, &overlays)?;
                    let mut dependants = Vec::new();
                    if let Some(target) = target {
                        for other in others {
                            let assessment = other.impact(
                                &target.selection.uri,
                                target.selection.span.start,
                                include_tests,
                                &overlays,
                            );
                            let mut result = match assessment {
                                Ok((result, Some(selected)))
                                    if selected.selection == target.selection =>
                                {
                                    result
                                }
                                Ok((result, None)) => result,
                                Ok(_) => return Err(Error::content_modified()),
                                Err(error) => json!({"complete": false, "error": error}),
                            };
                            result["anchor"] = json!(other.anchor);
                            if result["complete"] != true {
                                response["complete"] = Value::Bool(false);
                            }
                            dependants.push(result);
                        }
                    }
                    response["dependants"] = Value::Array(dependants);
                    response["dependantScope"] = json!(if include_dependants {
                        "open-packages"
                    } else {
                        "not-requested"
                    });
                    Ok(response)
                })
                .await
            },
        )
        .await
    }
}

impl Query {
    fn impact(
        &self,
        uri: &str,
        offset: usize,
        include_tests: bool,
        overlays: &ImpactOverlays,
    ) -> Result<(Value, Option<CallItem>)> {
        let report = self
            .engine()?
            .impact_report(self.id(), uri, offset, include_tests, overlays, || {
                self.trace.canceled()
            })
            .map_err(|error| failure(&error))?;
        let mut response = self.header();
        response["complete"] = Value::Bool(report.complete);
        let mut selected = None;
        response["impact"] = available(report.impact, |change| {
            let result = self.change(&change)?;
            selected = Some(change.target);
            Ok(result)
        })?;
        response["testTiers"] = Value::Array(report.test_tiers.iter().map(|tier| {
            let mut result = json!({"tier": tier.tier, "state": tier.state, "error": tier.error, "snapshotId": tier.snapshot_id, "complete": tier.complete});
            result["tests"] = self.tests(&tier.tests, Some(tier))?;
            Ok(result)
        }).collect::<Result<_>>()?);
        Ok((response, selected))
    }

    fn change(&self, change: &ChangeImpact) -> Result<Value> {
        let mut result = json!({
            "target": self.item(&change.target)?, "complete": change.complete, "limitations": change.limitations,
            "nonCallReferences": self.locations(&change.non_call_references)?,
            "unscopedCalls": self.locations(&change.unscoped_calls)?,
            "possibleCalls": self.locations(&change.possible_calls)?,
        });
        result["callers"] = Value::Array(
            change
                .callers
                .iter()
                .map(|caller| {
                    Ok(json!({"distance": caller.distance, "item": self.item(&caller.item)?}))
                })
                .collect::<Result<_>>()?,
        );
        result["possibleImplementations"] = Value::Array(
            change
                .possible_implementations
                .iter()
                .map(|item| Ok(json!(self.item(item)?)))
                .collect::<Result<_>>()?,
        );
        result["tests"] = self.tests(&change.tests, None)?;
        Ok(result)
    }

    fn tests(&self, tests: &[ImpactedTest], tier: Option<&TierImpact>) -> Result<Value> {
        tests
            .iter()
            .map(|test| {
                if self.trace.canceled() {
                    return Err(Error::request_cancelled());
                }
                let path = test
                    .path
                    .iter()
                    .map(|item| {
                        if let Some(tier) = tier {
                            let source = tier
                                .source(&item.selection.uri)
                                .ok_or_else(Error::content_modified)?;
                            item_for(source, item, &self.encoding)
                        } else {
                            self.item(item)
                        }
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(json!({"identity": test.identity, "path": path}))
            })
            .collect::<Result<Vec<_>>>()
            .map(Value::Array)
    }
}
