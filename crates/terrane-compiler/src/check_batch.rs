use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Instant;

use crate::compilation_progress::{timing_enabled, write_timing_record};
use crate::rust_interop::projection::ProjectionBatch;
use crate::syntax::{SyntaxNode, SyntaxTree};
use crate::{SourceFile, Span};

thread_local! {
    static BATCH: RefCell<Option<Batch>> = const { RefCell::new(None) };
}

/// Reuse source and dependency preparation across checks on the calling thread.
///
/// Every check still analyzes its own package and produces its own diagnostics.
/// Nested calls share the outer batch; cached preparation is dropped when the
/// outer call returns or unwinds. Persistent compilation-cache policy is unchanged.
pub fn with_check_batch<T>(action: impl FnOnce() -> T) -> T {
    struct Reset(Option<Instant>);
    impl Drop for Reset {
        fn drop(&mut self) {
            let batch = BATCH.with(|batch| batch.replace(None));
            if let (Some(started), Some(batch)) = (self.0, batch) {
                write_timing_record(&BatchTiming {
                    phase: "check_batch",
                    package: "",
                    outcome: if std::thread::panicking() {
                        "unwind"
                    } else {
                        "complete"
                    },
                    elapsed_ns: started.elapsed().as_nanos(),
                    source_hits: batch.sources.hits,
                    source_misses: batch.sources.misses,
                    source_hit_bytes: batch.sources.hit_bytes,
                    projection_hits: batch.projection.hits(),
                    projection_misses: batch.projection.misses(),
                });
            }
        }
    }

    let _reset = BATCH.with(|batch| {
        let mut batch = batch.borrow_mut();
        if batch.is_some() {
            None
        } else {
            *batch = Some(Batch::default());
            Some(Reset(timing_enabled().then(Instant::now)))
        }
    });
    action()
}

#[derive(serde::Serialize)]
struct BatchTiming {
    phase: &'static str,
    package: &'static str,
    outcome: &'static str,
    elapsed_ns: u128,
    source_hits: usize,
    source_misses: usize,
    source_hit_bytes: usize,
    projection_hits: usize,
    projection_misses: usize,
}

#[derive(Default)]
struct Batch {
    sources: SourceCache,
    projection: ProjectionBatch,
}

pub(crate) fn with_projection_cache<T>(
    action: impl FnOnce(&mut ProjectionBatch) -> T,
) -> Option<T> {
    BATCH.with(|batch| {
        batch
            .borrow_mut()
            .as_mut()
            .map(|batch| action(&mut batch.projection))
    })
}

#[derive(Clone)]
pub(crate) struct PreparedSource {
    pub(crate) tree: SyntaxTree,
    pub(crate) namespace: String,
    pub(crate) enclosing_function_spans: BTreeMap<usize, Option<Span>>,
    pub(crate) unsafe_rust_spans: Vec<Span>,
}

impl PreparedSource {
    // All cached spans are source-local. Do not transplant the first case's
    // source ID into another package; the current SourceFile is kept separately.
    fn rebind(&mut self, file: u32) {
        fn rebind_node(node: &mut SyntaxNode, file: u32) {
            node.span.file = file;
            if let Some(documentation) = &mut node.documentation {
                documentation.body_span.file = file;
            }
            for child in node
                .children
                .iter_mut()
                .chain(&mut node.annotation_applications)
                .chain(&mut node.modifier_applications)
            {
                rebind_node(child, file);
            }
        }

        if self.tree.root.span.file == file {
            return;
        }
        rebind_node(&mut self.tree.root, file);
        for token in &mut self.tree.lexed.tokens {
            token.span.file = file;
        }
        for trivia in &mut self.tree.lexed.trivia {
            trivia.span.file = file;
        }
        for span in self
            .enclosing_function_spans
            .values_mut()
            .flatten()
            .chain(&mut self.unsafe_rust_spans)
        {
            span.file = file;
        }
    }
}

// Fixtures scan dependencies in similar order. Once full, retain admitted inputs:
// evicting the oldest during the next scan can discard every input just before reuse.
const MAX_SOURCE_BYTES: usize = 512 * 1024;
const MAX_SOURCES: usize = 256;

#[derive(Default)]
struct SourceCache {
    // Modes use separate maps to allow an exact, allocation-free &str lookup.
    modes: [HashMap<Arc<str>, PreparedSource>; 4],
    count: usize,
    bytes: usize,
    hits: usize,
    misses: usize,
    hit_bytes: usize,
}

impl SourceCache {
    fn get(&mut self, source: &SourceFile, mode: usize) -> Option<PreparedSource> {
        let Some(entry) = self.modes[mode].get(source.text()) else {
            self.misses += 1;
            return None;
        };
        self.hits += 1;
        self.hit_bytes += source.text().len();
        Some(entry.clone())
    }

    fn insert(&mut self, source: &SourceFile, mode: usize, prepared: &PreparedSource) {
        let bytes = source.text().len();
        if self.count == MAX_SOURCES || bytes > MAX_SOURCE_BYTES - self.bytes {
            return;
        }
        self.count += 1;
        self.bytes += bytes;
        self.modes[mode].insert(source.shared_text(), prepared.clone());
    }
}

pub(crate) fn prepare_source<E>(
    source: &SourceFile,
    generated_projection: bool,
    allow_implicit_script_namespace: bool,
    prepare: impl FnOnce() -> Result<PreparedSource, E>,
) -> Result<PreparedSource, E> {
    let mode = usize::from(generated_projection) * 2 + usize::from(allow_implicit_script_namespace);
    let Some(cached) = BATCH.with(|batch| {
        batch
            .borrow_mut()
            .as_mut()
            .map(|batch| batch.sources.get(source, mode))
    }) else {
        return prepare();
    };
    if let Some(mut prepared) = cached {
        prepared.rebind(source.id());
        return Ok(prepared);
    }

    let prepared = prepare()?;
    BATCH.with(|batch| {
        if let Some(batch) = batch.borrow_mut().as_mut() {
            batch.sources.insert(source, mode, &prepared);
        }
    });
    Ok(prepared)
}

#[cfg(test)]
pub(crate) fn source_hits() -> Option<usize> {
    BATCH.with(|batch| batch.borrow().as_ref().map(|batch| batch.sources.hits))
}
