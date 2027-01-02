use std::sync::Mutex;

const MIN_ITEMS: usize = 4;
const MIN_WORK: usize = 64 * 1024;
const MAX_WORKERS: usize = 8;
const WORKER_STACK_SIZE: usize = 8 * 1024 * 1024;

/// Run independent work in parallel and return results in input order.
pub(crate) fn map_ordered<I, T>(
    jobs: I,
    work: usize,
    operation: impl Fn(I::Item) -> T + Sync,
) -> Vec<T>
where
    I: ExactSizeIterator + Send,
    T: Send,
{
    let workers = worker_count(jobs.len(), work);
    map_with_workers(jobs, workers, operation)
}

/// A bounded set of independently searchable partitions. Small packages
/// stay on the caller's thread with just one index.
pub(crate) fn map_chunks<S: Sync, T: Send>(
    sources: &[S],
    work: usize,
    operation: impl Fn(&[S]) -> T + Sync,
) -> Vec<T> {
    let workers = worker_count(sources.len(), work);
    let width = sources.len().div_ceil(workers).max(1);
    map_with_workers(sources.chunks(width), workers, operation)
}

fn map_with_workers<I, T>(
    jobs: I,
    workers: usize,
    operation: impl Fn(I::Item) -> T + Sync,
) -> Vec<T>
where
    I: ExactSizeIterator + Send,
    T: Send,
{
    if workers < 2 {
        return jobs.map(operation).collect();
    }
    let mut results = std::iter::repeat_with(|| None)
        .take(jobs.len())
        .collect::<Vec<_>>();
    let Ok(()) = for_each_parallel(jobs.zip(&mut results), workers, |(job, slot)| {
        *slot = Some(operation(job));
        Ok::<_, std::convert::Infallible>(())
    });
    results
        .into_iter()
        .map(|r| r.expect("semantic analysis result missing"))
        .collect()
}

/// Preserve serial short-circuiting for small batches and select the first
/// source-ordered failure, not the first worker to report a failure.
pub(super) fn try_for_each_unit<U: Send, E: Send>(
    mut jobs: impl ExactSizeIterator<Item = U> + Send,
    work: usize,
    operation: impl Fn(U) -> Result<(), E> + Sync,
) -> Result<(), E> {
    let workers = worker_count(jobs.len(), work);
    if workers < 2 {
        return jobs.try_for_each(operation);
    }
    for_each_parallel(jobs, workers, operation)
}

pub(super) fn source_work(units: &[super::SemanticUnit]) -> usize {
    units.iter().map(|unit| unit.source.text().len()).sum()
}

pub(crate) fn worker_count(len: usize, work: usize) -> usize {
    #[cfg(test)]
    let work_limit_active = crate::semantics::expressions::inference_work_limit_active();
    #[cfg(not(test))]
    let work_limit_active = false;
    if len < MIN_ITEMS || work < MIN_WORK || work_limit_active {
        return 1;
    }
    std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(MAX_WORKERS)
        .min(len)
}

/// Claims are in source order. Once a worker fails, every earlier unit has
/// already been claimed. Let those finish and select their first error without
/// assigning any more work, or allocating a result slot per validation.
fn for_each_parallel<I, E>(
    jobs: I,
    workers: usize,
    operation: impl Fn(I::Item) -> Result<(), E> + Sync,
) -> Result<(), E>
where
    I: ExactSizeIterator + Send,
    E: Send,
{
    let cache_enabled = crate::cache_scope::enabled();
    let references = crate::shared_cache::project_references();
    let reporting = crate::compilation_progress::reporting();
    let queue = Mutex::new((jobs.enumerate(), None::<(usize, E)>));
    let run = || loop {
        let (index, job) = {
            let mut queue = queue.lock().expect("semantic work queue poisoned");
            if queue.1.is_some() {
                break;
            }
            let Some(job) = queue.0.next() else { break };
            job
        };
        if let Err(error) = operation(job) {
            let mut queue = queue.lock().expect("semantic work queue poisoned");
            if queue.1.as_ref().is_none_or(|(first, _)| index < *first) {
                queue.1 = Some((index, error));
            }
            break;
        }
    };
    std::thread::scope(|scope| {
        for worker in 0..workers {
            let run = &run;
            let references = references.clone();
            if std::thread::Builder::new()
                .stack_size(WORKER_STACK_SIZE)
                .spawn_scoped(scope, move || {
                    let _references = crate::shared_cache::inherit_references(references);
                    crate::cache_scope::with_enabled(cache_enabled, || {
                        crate::compilation_progress::with_reporting(reporting, run);
                    });
                })
                .is_err()
            {
                if worker == 0 {
                    // No job has been claimed; let the caller do the whole batch.
                    run();
                }
                break;
            }
        }
    });
    match queue.into_inner().expect("semantic work queue poisoned").1 {
        Some((_, error)) => Err(error),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn errors_stop_claims_and_keep_source_order() {
        let claimed = AtomicUsize::new(0);
        let both_claimed = Barrier::new(2);
        let result = super::for_each_parallel(0..64, 2, |unit| {
            claimed.fetch_add(1, Ordering::Relaxed);
            if unit < 2 {
                both_claimed.wait();
                Err(unit)
            } else {
                Ok(())
            }
        });
        assert_eq!(result, Err(0));
        assert_eq!(claimed.into_inner(), 2);
    }
}
