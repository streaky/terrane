use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use crate::compilation_progress::{timing_enabled, write_timing_record};
use crate::rust_interop::projection::ProjectionBatch;
use crate::semantics::source_call_interface::SourceCallCache;
use crate::shared_cache::{self, Kind};
use crate::syntax::{SyntaxNode, SyntaxTree};
use crate::{SourceFile, Span};

thread_local! {
    static BATCH: RefCell<Option<Batch>> = const { RefCell::new(None) };
}

/// Share validated source and Rust dependency preparation with CLI and editor
/// processes as well as the current thread's batch. This does not enable reuse
/// of completed package analyses or generated code.
pub fn with_shared_check_batch<T>(action: impl FnOnce() -> T) -> T {
    let _shared = shared_cache::preparation_scope();
    with_check_batch(action)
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
                    source_interface_hits: batch.source_calls.hits,
                    source_interface_productions: batch.source_calls.productions,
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
    source_interface_hits: usize,
    source_interface_productions: usize,
}

#[derive(Default)]
struct Batch {
    sources: SourceCache,
    projection: ProjectionBatch,
    source_calls: SourceCallCache,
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

pub(crate) fn with_source_call_cache<T>(
    action: impl FnOnce(&mut SourceCallCache) -> T,
) -> Option<T> {
    BATCH.with(|batch| {
        batch
            .borrow_mut()
            .as_mut()
            .map(|batch| action(&mut batch.source_calls))
    })
}

#[derive(Clone)]
pub(crate) struct PreparedSource {
    pub(crate) tree: Arc<SyntaxTree>,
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
        let tree = Arc::make_mut(&mut self.tree);
        rebind_node(&mut tree.root, file);
        for token in &mut tree.lexed.tokens {
            token.span.file = file;
        }
        for trivia in &mut tree.lexed.trivia {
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

#[derive(Clone, Copy)]
pub(crate) enum SourceCacheClass {
    Authored,
    Dependency,
    Bundled,
}

impl SourceCacheClass {
    fn limits(self) -> (usize, usize) {
        // Reserve capacity for late core imports and shared dependency sources.
        // Together the classes retain at most 256 entries and 512 KiB of source text.
        match self {
            Self::Authored => (64, 64 * 1024),
            Self::Dependency => (128, 256 * 1024),
            Self::Bundled => (64, 192 * 1024),
        }
    }
}

#[derive(Default)]
struct SourceUsage {
    count: usize,
    bytes: usize,
}

#[derive(Default)]
struct SourceCache {
    // Modes use separate maps for allocation-free &str lookup. Admission class
    // does not affect parsing, so identical sources can still share across classes.
    modes: [HashMap<Arc<str>, PreparedSource>; 2],
    usage: [SourceUsage; 3],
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

    fn insert(
        &mut self,
        source: &SourceFile,
        mode: usize,
        class: SourceCacheClass,
        prepared: &PreparedSource,
    ) {
        let (max_count, max_bytes) = class.limits();
        let usage = &mut self.usage[class as usize];
        let bytes = source.text().len();
        // Keep admitted inputs rather than evicting each just before the next
        // root scans its dependencies in the same order.
        if usage.count == max_count || bytes > max_bytes - usage.bytes {
            return;
        }
        usage.count += 1;
        usage.bytes += bytes;
        self.modes[mode].insert(source.shared_text(), prepared.clone());
    }
}

pub(crate) fn prepare_source<E>(
    source: &SourceFile,
    allow_implicit_script_namespace: bool,
    class: SourceCacheClass,
    prepare: impl FnOnce() -> Result<PreparedSource, E>,
) -> Result<PreparedSource, E> {
    let mode = usize::from(allow_implicit_script_namespace);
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
            batch.sources.insert(source, mode, class, &prepared);
        }
    });
    Ok(prepared)
}

/// A source entry holds independent snapshots for parsing and normalized sites.
/// Never upgrade while holding a shared lock: another reader may be rebuilding.
pub(crate) fn source_snapshot<T>(
    canonical: &Path,
    name: &str,
    load: impl Fn(&Path) -> Option<T>,
    produce: impl FnOnce(Option<&Path>) -> T,
) -> T {
    let slot = canonical.as_os_str().as_encoded_bytes();
    if let Ok(reader) = shared_cache::read(Kind::Source, slot)
        && let Some(hit) = load(&reader.path().join(name))
    {
        return hit;
    }
    let Ok(writer) = shared_cache::lock(Kind::Source, slot) else {
        return produce(None);
    };
    let path = writer.path().join(name);
    load(&path).unwrap_or_else(|| produce(Some(&path)))
}

#[cfg(test)]
pub(crate) fn source_hits() -> Option<usize> {
    BATCH.with(|batch| batch.borrow().as_ref().map(|batch| batch.sources.hits))
}
