#![allow(
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    reason = "the test includes generated task ABIs verbatim rather than exposing a library API"
)]

use std::{
    future::Future,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    task::{Context, Poll},
};

#[derive(Clone, Debug)]
pub struct TerraneError;

fn terrane_time_deadline_expired(_deadline: &terrane_int_support::Int) -> bool {
    false
}

#[expect(
    dead_code,
    reason = "this fixture embeds the complete native task ABI but exercises cancellation and group cleanup"
)]
mod native_group_drop {
    use super::TerraneError;
    include!("../src/runtime/time_inactive.rs");
    include!("../src/runtime/async_native.rs");
    include!("../src/runtime/async_destructor.rs");
    include!("../src/runtime/tasks_native_parallel.rs");
    include!("../src/runtime/task_groups_native.rs");

    #[derive(Default)]
    struct WakeCounter(std::sync::atomic::AtomicUsize);

    impl std::task::Wake for WakeCounter {
        fn wake(self: std::sync::Arc<Self>) {
            self.wake_by_ref();
        }

        fn wake_by_ref(self: &std::sync::Arc<Self>) {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }

    #[test]
    fn finalizer_waiters_follow_depth_and_release_cancelled_waits() {
        use std::{
            sync::{Arc, atomic::Ordering},
            task::{Context, Waker},
        };

        let state = Arc::new(TerraneFinalizerState::new());
        let outer = state.register();
        let inner = state.register();
        let mut first = std::pin::pin!(state.reaches(1));
        let mut last = std::pin::pin!(state.reaches(0));
        let mut abandoned = Box::pin(state.reaches(0));
        let wake = || {
            let counter = Arc::new(WakeCounter::default());
            (Waker::from(counter.clone()), counter)
        };
        let (a, a_count) = wake();
        let (b, b_count) = wake();
        let (c, c_count) = wake();
        assert!(
            first
                .as_mut()
                .poll(&mut Context::from_waker(&a))
                .is_pending()
        );
        assert!(
            last.as_mut()
                .poll(&mut Context::from_waker(&b))
                .is_pending()
        );
        assert!(
            abandoned
                .as_mut()
                .poll(&mut Context::from_waker(&c))
                .is_pending()
        );
        drop(abandoned);
        drop(inner);
        assert_eq!(c_count.0.load(Ordering::Relaxed), 0);
        assert_eq!(a_count.0.load(Ordering::Relaxed), 1);
        assert_eq!(b_count.0.load(Ordering::Relaxed), 1);
        assert!(first.as_mut().poll(&mut Context::from_waker(&a)).is_ready());
        assert!(
            last.as_mut()
                .poll(&mut Context::from_waker(&b))
                .is_pending()
        );
        let late = state.reaches(0);
        drop(outer);
        assert_eq!(b_count.0.load(Ordering::Relaxed), 2);
        assert!(last.as_mut().poll(&mut Context::from_waker(&b)).is_ready());
        assert!(
            std::pin::pin!(late)
                .poll(&mut Context::from_waker(&a))
                .is_ready()
        );
    }

    #[test]
    fn cancellation_releases_dropped_waiter() {
        use std::{sync::Arc, task::Context};

        let cancellation = TerraneCancellation::new();
        let current = Arc::new(WakeCounter::default());
        let current_waker = std::task::Waker::from(current.clone());
        let mut waiter = Box::pin(cancellation.cancelled());
        assert!(
            waiter
                .as_mut()
                .poll(&mut Context::from_waker(&current_waker))
                .is_pending()
        );
        drop(waiter);
        assert_eq!(
            Arc::strong_count(&current),
            2,
            "abandoned waiter is unlinked"
        );
        cancellation.cancel();
        assert_eq!(current.0.load(std::sync::atomic::Ordering::Relaxed), 0);
    }

    #[test]
    fn cancellation_wakes_current_waker() {
        use std::{sync::Arc, task::Context};

        let cancellation = TerraneCancellation::new();
        let previous = Arc::new(WakeCounter::default());
        let current = Arc::new(WakeCounter::default());
        let previous_waker = std::task::Waker::from(previous.clone());
        let current_waker = std::task::Waker::from(current.clone());
        let mut waiter = Box::pin(cancellation.cancelled());
        assert!(
            waiter
                .as_mut()
                .poll(&mut Context::from_waker(&previous_waker))
                .is_pending()
        );
        assert!(
            waiter
                .as_mut()
                .poll(&mut Context::from_waker(&current_waker))
                .is_pending()
        );
        cancellation.cancel();
        assert_eq!(previous.0.load(std::sync::atomic::Ordering::Relaxed), 0);
        assert_eq!(current.0.load(std::sync::atomic::Ordering::Relaxed), 1);
        assert!(
            waiter
                .as_mut()
                .poll(&mut Context::from_waker(&current_waker))
                .is_ready()
        );
    }

    #[test]
    fn cancellation_broadcasts_and_stays_requested() {
        use std::{sync::Arc, task::Context};

        let cancellation = TerraneCancellation::new();
        let counters: Vec<_> = (0..32).map(|_| Arc::new(WakeCounter::default())).collect();
        let wakers: Vec<_> = counters
            .iter()
            .cloned()
            .map(std::task::Waker::from)
            .collect();
        let mut waiters: Vec<_> = (0..32)
            .map(|_| Box::pin(cancellation.cancelled()))
            .collect();
        for (waiter, waker) in waiters.iter_mut().zip(&wakers) {
            assert!(
                waiter
                    .as_mut()
                    .poll(&mut Context::from_waker(waker))
                    .is_pending()
            );
        }
        cancellation.cancel();
        cancellation.cancel();
        for ((waiter, waker), counter) in waiters.iter_mut().zip(&wakers).zip(&counters) {
            assert_eq!(counter.0.load(std::sync::atomic::Ordering::Relaxed), 1);
            assert!(
                waiter
                    .as_mut()
                    .poll(&mut Context::from_waker(waker))
                    .is_ready()
            );
        }
        let mut late = Box::pin(cancellation.cancelled());
        assert!(
            late.as_mut()
                .poll(&mut Context::from_waker(&wakers[0]))
                .is_ready()
        );
    }

    #[test]
    fn cancellation_registration_race_smoke() {
        use std::{sync::Arc, task::Context};

        // Scheduling does not guarantee the check/subscribe window is exercised.
        // The notification-generation/flag ordering provides the no-lost-wakeup proof.
        for _ in 0..64 {
            let cancellation = TerraneCancellation::new();
            let counter = Arc::new(WakeCounter::default());
            let waker = std::task::Waker::from(counter.clone());
            let mut waiter = Box::pin(cancellation.cancelled());
            let barrier = std::sync::Barrier::new(2);
            std::thread::scope(|scope| {
                let cancel = scope.spawn(|| {
                    barrier.wait();
                    cancellation.cancel();
                });
                barrier.wait();
                let pending = waiter
                    .as_mut()
                    .poll(&mut Context::from_waker(&waker))
                    .is_pending();
                cancel.join().expect("cancelling thread completes");
                if pending {
                    assert_ne!(counter.0.load(std::sync::atomic::Ordering::Relaxed), 0);
                    assert!(
                        waiter
                            .as_mut()
                            .poll(&mut Context::from_waker(&waker))
                            .is_ready()
                    );
                }
            });
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn drop_group_cancels_before_cleanup() {
        let proof = async {
            let (parent_continued, parent_continued_rx) = tokio::sync::oneshot::channel();
            let (child_started, child_started_rx) = tokio::sync::oneshot::channel();
            let (child_finalizer_entered, child_finalizer_entered_rx) =
                tokio::sync::oneshot::channel();
            let (release_finalizer, release_finalizer_rx) = tokio::sync::oneshot::channel();
            let (child_finalizer_finished, child_finalizer_finished_rx) =
                tokio::sync::oneshot::channel();

            let (finish_parent, finish_parent_rx) = tokio::sync::oneshot::channel();
            let boundary = __terrane_async_entry(async move {
                let group = TerraneTaskGroup::<()>::new();
                let scope = group.scope();
                group.spawn(TerraneScopedTask::spawn(async move {
                    let _ = child_started.send(());
                    scope.cancellation.cancelled().await;
                    let _ = child_finalizer_entered.send(());
                    let _ = release_finalizer_rx.await;
                    let _ = child_finalizer_finished.send(());
                    TerraneTaskResult::Cancelled
                }));
                child_started_rx
                    .await
                    .expect("child starts before group drop");
                drop(group);
                parent_continued
                    .send(())
                    .expect("parent observes continuation before cleanup");
                finish_parent_rx
                    .await
                    .expect("parent remains alive until drop cancellation is observed");
            });
            tokio::pin!(boundary);

            tokio::select! {
                () = &mut boundary => panic!("parent cannot finish before the continuation gate"),
                continued = parent_continued_rx => continued.expect("parent continues after group drop"),
            }
            tokio::select! {
                () = &mut boundary => panic!("parent must remain alive while drop cancellation is observed"),
                entered = child_finalizer_entered_rx => entered.expect("drop requests cancellation promptly"),
            }
            finish_parent
                .send(())
                .expect("parent remains suspended after drop cancellation");
            std::future::poll_fn(|context| {
                assert!(
                    boundary.as_mut().poll(context).is_pending(),
                    "boundary must join the gated child cleanup"
                );
                std::task::Poll::Ready(())
            })
            .await;
            release_finalizer
                .send(())
                .expect("child finalizer is still waiting");
            boundary.await;
            child_finalizer_finished_rx
                .await
                .expect("boundary returns only after child finalizer completes");
        };
        tokio::time::timeout(std::time::Duration::from_secs(5), proof)
            .await
            .expect("group drop and joined cleanup must make progress");
    }
}
include!("../src/runtime/async.rs");
include!("../src/runtime/async_destructor.rs");
include!("../src/runtime/async_cancellable.rs");
include!("../src/runtime/tasks_threaded.rs");

struct ReadyAfterCancellation {
    reached_await: Option<mpsc::Sender<()>>,
    cancelled: Arc<AtomicBool>,
}

impl Future for ReadyAfterCancellation {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<Self::Output> {
        if let Some(reached_await) = self.reached_await.take() {
            reached_await.send(()).expect("test receiver remains live");
        }
        while !self.cancelled.load(Ordering::Acquire) {
            std::thread::yield_now();
        }
        Poll::Ready(())
    }
}

struct ReadyOnRePoll {
    polled: bool,
    cancelled: Arc<AtomicBool>,
}

impl Future for ReadyOnRePoll {
    type Output = i32;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if self.polled {
            Poll::Ready(7)
        } else {
            self.polled = true;
            self.cancelled.store(true, Ordering::Release);
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[test]
fn ready_woken_completion_wins_over_cancellation_before_repoll() {
    let cancelled = Arc::new(AtomicBool::new(false));
    let future = ReadyOnRePoll {
        polled: false,
        cancelled: cancelled.clone(),
    };

    assert_eq!(
        __terrane_block_on_cancellable(future, || cancelled.load(Ordering::Acquire)),
        Some(7)
    );
}

#[test]
fn running_child_keeps_ready_await_completion_after_scope_cancellation() {
    let scope = TerraneTaskScope::new(None);
    let cancelled = scope.cancelled.clone();
    let (reached_await, child_is_waiting) = mpsc::channel();
    let progressed_after_await = Arc::new(AtomicBool::new(false));
    let child_progress = progressed_after_await.clone();
    let child_scope = scope.clone();

    let child = TerraneScopedTask::spawn(move || {
        let future = async move {
            __terrane_await(ReadyAfterCancellation {
                reached_await: Some(reached_await),
                cancelled,
            })
            .await;
            child_progress.store(true, Ordering::Release);
        };
        match __terrane_block_on_cancellable(future, move || child_scope.should_cancel()) {
            Some(()) => TerraneTaskResult::Completed(()),
            None => TerraneTaskResult::Cancelled,
        }
    });

    child_is_waiting
        .recv()
        .expect("child reaches its await before cancellation");
    scope.cancel();
    let outcome = scope.join(child);

    assert!(outcome.completed);
    assert!(outcome.cancelled);
    assert!(outcome.value.is_some());
    assert!(outcome.error.is_none());
    assert!(progressed_after_await.load(Ordering::Acquire));
}
