//! Opt-in, synchronous progress for the existing compiler pipeline.
//!
//! Reporting is scoped to the calling thread so library and language-server callers stay
//! silent, including after a reported compilation returns an error or unwinds.
//!
//! `TERRANE_COMPILER_TIMINGS=1` independently emits selected phase timings as JSON
//! records prefixed with `terrane-timing ` on stderr.

use std::cell::Cell;
use std::fmt::Display;
use std::io::Write as _;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

thread_local! {
    static REPORTING: Cell<bool> = const { Cell::new(false) };
}

struct ReportingScope(bool);

impl Drop for ReportingScope {
    fn drop(&mut self) {
        REPORTING.set(self.0);
    }
}

/// Runs an action with live internal compilation progress and wall-clock timings on stderr.
///
/// Reporting applies only to this thread and is restored when the action returns or unwinds.
/// Ordinary compilation APIs remain silent unless called inside this scope.
pub fn with_compilation_progress<T>(action: impl FnOnce() -> T) -> T {
    let _scope = ReportingScope(REPORTING.replace(true));
    action()
}
pub(crate) fn reporting() -> bool {
    REPORTING.get()
}

pub(crate) fn with_reporting<T>(reporting: bool, action: impl FnOnce() -> T) -> T {
    let _scope = ReportingScope(REPORTING.replace(reporting));
    action()
}

pub(crate) fn note(message: &'static str, target: impl Display) {
    if REPORTING.get() {
        eprintln!("  Compilation [{target}]: {message}");
    }
}

/// Capture an identity before mutating its owner, without allocating for silent callers.
pub(crate) fn owned_target(target: impl Display) -> String {
    if REPORTING.get() {
        target.to_string()
    } else {
        String::new()
    }
}

pub(crate) struct Stage<T: Display> {
    name: &'static str,
    target: T,
    started: Option<Instant>,
}

pub(crate) fn start<T: Display>(name: &'static str, target: T) -> Stage<T> {
    let started = REPORTING.get().then(|| {
        eprintln!("  Compiling [{target}]: {name}...");
        Instant::now()
    });
    Stage {
        name,
        target,
        started,
    }
}

impl<T: Display> Stage<T> {
    /// Complete explicitly: an early error must not print a successful phase timing.
    pub(crate) fn finish(self) {
        if let Some(started) = self.started {
            eprintln!(
                "  Compiled [{}]: {} ({:.3}s)",
                self.target,
                self.name,
                started.elapsed().as_secs_f64()
            );
        }
    }
}

pub(crate) fn timing_enabled() -> bool {
    static ENABLED: LazyLock<bool> = LazyLock::new(|| {
        std::env::var_os("TERRANE_COMPILER_TIMINGS").is_some_and(|value| value == "1")
    });
    *ENABLED
}

pub(crate) fn write_timing_record(record: &impl serde::Serialize) {
    // Timing is diagnostic-only: a closed stderr must not change the result.
    let mut stderr = std::io::stderr().lock();
    if stderr.write_all(b"terrane-timing ").is_ok()
        && serde_json::to_writer(&mut stderr, record).is_ok()
    {
        let _ = stderr.write_all(b"\n");
    }
}

#[derive(serde::Serialize)]
struct TimingRecord<'a> {
    phase: &'static str,
    package: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    consumer: Option<&'a str>,
    outcome: &'static str,
    elapsed_ns: u128,
}

pub(crate) struct Timing<'a> {
    phase: &'static str,
    package: &'a str,
    consumer: Option<&'a str>,
    started: Option<Instant>,
    elapsed: Option<Duration>,
    outcome: &'static str,
}

impl<'a> Timing<'a> {
    pub(crate) fn start(phase: &'static str, package: &'a str, consumer: Option<&'a str>) -> Self {
        Self {
            phase,
            package,
            consumer,
            started: timing_enabled().then(Instant::now),
            elapsed: None,
            outcome: "error",
        }
    }

    /// Stop measuring now, but allow the caller to classify the result afterward.
    pub(crate) fn stop(&mut self) {
        self.elapsed = self.started.take().map(|started| started.elapsed());
    }

    pub(crate) fn finish(mut self, outcome: &'static str) {
        self.outcome = outcome;
    }
}

impl Drop for Timing<'_> {
    fn drop(&mut self) {
        let Some(elapsed) = self
            .elapsed
            .or_else(|| self.started.map(|started| started.elapsed()))
        else {
            return;
        };
        let record = TimingRecord {
            phase: self.phase,
            package: self.package,
            consumer: self.consumer,
            outcome: self.outcome,
            elapsed_ns: elapsed.as_nanos(),
        };
        write_timing_record(&record);
    }
}
