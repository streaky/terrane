use super::ProtocolError;
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

/// One builder per snapshot index, with lock-free reads after publication.
/// Cancellation is a predicate (not a signal), so waiters recheck it even
/// when the worker is still inside a long compiler operation.
#[derive(Debug, Default)]
pub(super) struct QueryIndex<T> {
    ready: OnceLock<T>,
    building: Mutex<bool>,
    finished: Condvar,
}

struct Builder<'a, T>(&'a QueryIndex<T>);

impl<T> Drop for Builder<'_, T> {
    fn drop(&mut self) {
        *self.0.building.lock().expect("index state") = false;
        self.0.finished.notify_all();
    }
}

impl<T> QueryIndex<T> {
    pub(super) fn get_or_build(
        &self,
        cancelled: &dyn Fn() -> bool,
        build: impl FnOnce() -> Result<T, ProtocolError>,
    ) -> Result<&T, ProtocolError> {
        if let Some(index) = self.ready.get() {
            return Ok(index);
        }
        let mut building = self.building.lock().expect("index state");
        while *building && !cancelled() {
            (building, _) = self
                .finished
                .wait_timeout(building, Duration::from_millis(10))
                .expect("index state");
        }
        if cancelled() {
            return Err(ProtocolError::new("canceled", "index query was canceled"));
        }
        if let Some(index) = self.ready.get() {
            return Ok(index);
        }
        *building = true;
        drop(building);
        let _builder = Builder(self);
        let index = build()?;
        Ok(self.ready.get_or_init(|| index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn cancellation_releases_a_waiter_not_the_builder() {
        let index = QueryIndex::<usize>::default();
        std::thread::scope(|scope| {
            let (start, started) = mpsc::channel();
            let (resume, release) = mpsc::channel();
            let shared = &index;
            let builder = scope.spawn(move || {
                shared.get_or_build(&|| false, || {
                    start.send(()).unwrap();
                    release.recv().unwrap();
                    Ok(27)
                })
            });
            started.recv().unwrap();
            let (reply, result) = mpsc::channel();
            scope.spawn(move || {
                let waiting = std::cell::Cell::new(false);
                let response = shared.get_or_build(&|| waiting.replace(true), || Ok(13));
                reply.send(response).unwrap();
            });
            // Always release before asserting, even if a regression held the lock.
            let canceled = result.recv_timeout(Duration::from_secs(3));
            resume.send(()).unwrap();
            assert_eq!(canceled.unwrap().unwrap_err().code, "canceled");
            assert_eq!(builder.join().unwrap(), Ok(&27));
            assert_eq!(index.get_or_build(&|| false, || Ok(13)), Ok(&27));
        });
    }
}
