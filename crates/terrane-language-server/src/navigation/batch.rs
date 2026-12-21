use super::{Admission, Backend, Query, available, failure};
use crate::tooling_lsp_diagnostic;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use terrane_compiler::tooling::{
    BatchAnswer, BatchDiagnostics, BatchItem, MAX_BATCH_ITEMS, ProtocolError,
};
use tower_lsp_server::jsonrpc::{Error, Result};
use tower_lsp_server::ls_types::{Position, ProgressToken, TextDocumentIdentifier, Uri};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BatchParams {
    text_document: TextDocumentIdentifier,
    version: Option<i32>,
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    diagnostics: Vec<Uri>,
    limit: Option<usize>,
    wait_ms: Option<u32>,
    work_done_token: Option<ProgressToken>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Item {
    id: String,
    uri: Option<Uri>,
    version: Option<i32>,
    position: Position,
    #[serde(default)]
    definition: bool,
    #[serde(default)]
    references: bool,
    #[serde(default)]
    include_declaration: bool,
}

impl Backend {
    async fn check_batch_version(&self, uri: &Uri, expected: Option<i32>) -> Result<()> {
        if let Some(version) = expected
            && self
                .documents
                .read()
                .await
                .get(uri)
                .is_none_or(|doc| doc.version != version)
        {
            return Err(Error::content_modified());
        }
        Ok(())
    }

    /// Answer related questions against one overlay-consistent snapshot. `waitMs`
    /// bounds preparation; zero also refuses to queue for a query worker.
    ///
    /// # Errors
    /// Returns a request error for excessive bounds, a canceled query, an
    /// out-of-date anchor or busy workers on a zero-wait request. Errors
    /// specific to one item are returned in place.
    pub async fn batch_query(&self, mut params: BatchParams) -> Result<Value> {
        if params.items.len() > MAX_BATCH_ITEMS || params.diagnostics.len() > MAX_BATCH_ITEMS {
            return Err(Error::invalid_params(format!(
                "at most {MAX_BATCH_ITEMS} items and diagnostic sources"
            )));
        }
        let anchor = params.text_document.uri.clone();
        self.tracked(
            &anchor,
            "Batch query",
            params.work_done_token.take(),
            |trace| async move {
                let uri = &params.text_document.uri;
                self.check_batch_version(uri, params.version).await?;
                let document = self.wait_for_document(uri, params.wait_ms).await;
                let Some(document) = document.filter(|doc| doc.view.is_some()) else {
                    let status = self.status_for(uri).await;
                    self.check_batch_version(uri, params.version).await?;
                    return Ok(json!({"complete": false, "status": status}));
                };
                if params
                    .version
                    .is_some_and(|version| document.version != version)
                {
                    return Err(Error::content_modified());
                }
                let versions = {
                    let docs = self.documents.read().await;
                    params
                        .items
                        .iter()
                        .filter(|item| item.version.is_some())
                        .filter_map(|item| {
                            let uri = item.uri.as_ref().unwrap_or(uri);
                            let doc = docs.get(uri)?;
                            Some((uri.clone(), (doc.version, doc.text.clone())))
                        })
                        .collect::<HashMap<_, _>>()
                };
                let query = self.query(uri.clone(), document, trace);
                let admission = if params.wait_ms == Some(0) {
                    Admission::Immediate
                } else {
                    Admission::Queue
                };
                self.run(query, admission, move |query| query.batch(params, versions))
                    .await
            },
        )
        .await
    }
}

impl Query {
    fn batch(
        &self,
        params: BatchParams,
        mut versions: HashMap<Uri, (i32, Arc<str>)>,
    ) -> Result<Value> {
        self.trace.phase("resolving-symbols");
        // Versions belong to open URIs, not canonical files. Check each buffer
        // once, off the transport task, even when many items share it.
        let view = self.engine()?;
        versions.retain(|uri, (_, text)| {
            view.exact_snapshot_source(self.id(), uri.as_str())
                .is_some_and(|source| source.text() == text.as_ref())
        });
        let mut selected = Vec::with_capacity(params.items.len());
        let mut errors = Vec::new();
        for (index, item) in params.items.into_iter().enumerate() {
            let uri = item.uri.as_ref().unwrap_or(&self.anchor);
            let offset = if item.version.is_some_and(|version| {
                versions
                    .get(uri)
                    .is_none_or(|(actual, _)| *actual != version)
            }) {
                Err(ProtocolError::new(
                    "stale-version",
                    "the requested version does not match this snapshot's captured buffer",
                ))
            } else {
                self.offset(uri.as_str(), item.position)
            };
            match offset {
                Ok(offset) => selected.push(BatchItem {
                    id: item.id,
                    uri: uri.to_string(),
                    offset,
                    definition: item.definition,
                    references: item.references,
                    include_declaration: item.include_declaration,
                }),
                Err(error) => errors.push((
                    index,
                    BatchAnswer {
                        id: item.id,
                        definition: None,
                        references: None,
                        complete: false,
                        error: Some(error),
                    },
                )),
            }
        }
        let diagnostics = params
            .diagnostics
            .iter()
            .map(|uri| uri.to_string())
            .collect::<Vec<_>>();
        let mut result = view
            .batch_query_cancellable(self.id(), &selected, &diagnostics, params.limit, || {
                self.trace.canceled()
            })
            .map_err(|error| failure(&error))?;
        self.trace.phase("converting-locations");
        for (index, error) in errors {
            result.items.insert(index, error);
            result.complete = false;
        }
        let mut response = self.header();
        response["complete"] = Value::Bool(result.complete);
        response["items"] = Value::Array(
            result
                .items
                .into_iter()
                .map(|item| {
                    let mut answer =
                        json!({ "id": item.id, "complete": item.complete, "error": item.error });
                    if let Some(fact) = item.definition {
                        answer["definition"] =
                            available(fact, |location| Ok(json!(self.location(&location)?)))?;
                    }
                    if let Some(fact) = item.references {
                        answer["references"] = available(fact, |locations| {
                            locations
                                .iter()
                                .map(|location| Ok(json!(self.location(location)?)))
                                .collect::<Result<Vec<_>>>()
                                .map(Value::Array)
                        })?;
                    }
                    Ok(answer)
                })
                .collect::<Result<_>>()?,
        );
        response["diagnostics"] = self.batch_diagnostics(result.diagnostics)?;
        Ok(response)
    }

    fn batch_diagnostics(&self, groups: Vec<BatchDiagnostics>) -> Result<Value> {
        let view = self.engine()?;
        Ok(Value::Array(
            groups
                .into_iter()
                .map(|group| {
                    let mut answer = json!({ "uri": group.uri, "error": group.error });
                    let diagnostics = if group.diagnostics.is_empty() {
                        Vec::new()
                    } else {
                        let source = view
                            .snapshot_source(self.id(), &group.uri)
                            .map_err(|error| failure(&error))?;
                        group
                            .diagnostics
                            .iter()
                            .map(|item| {
                                json!(tooling_lsp_diagnostic(source.text(), item, &self.encoding))
                            })
                            .collect()
                    };
                    answer["diagnostics"] = Value::Array(diagnostics);
                    Ok(answer)
                })
                .collect::<Result<_>>()?,
        ))
    }
}
