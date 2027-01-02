mod artifacts;
mod bounds;
mod build;

pub use bounds::{BoundSnapshot, BoundStore};

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{AnalysisError as ProjectionError, Containment};

static TEMPORARY_CACHE_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct BoundQuestion {
    pub rust_type: String,
    pub rust_bound: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inferred_parameters: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ProbeAnswer {
    Yes,
    No,
    /// Rustc could not name the rendered future type, not a refuted bound.
    Unnameable,
    Unknown {
        reason: String,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProbeEvidence {
    pub question: BoundQuestion,
    pub answer: ProbeAnswer,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProbeReport {
    pub evidence: Vec<ProbeEvidence>,
    pub compiled_probe_count: usize,
    pub wall_time_ms: u128,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct CallQuestion {
    pub label: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    future: Option<FutureAssertion>,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct FutureAssertion {
    obligation: FutureObligation,
    control_source: String,
    argument: (u64, u64),
}

const FUTURE_OWNER_PREFIX: &str = "#![deny(elided_lifetimes_in_paths)]\ntype Value = ";
const FUTURE_OUTPUT_PREFIX: &str = ";\ntype Expected = ";

#[derive(Clone, Copy)]
struct AliasSpans {
    owner: (u64, u64),
    output: Option<(u64, u64)>,
}

impl AliasSpans {
    fn new(obligation: &FutureObligation) -> Self {
        let start = FUTURE_OWNER_PREFIX.len() as u64;
        let end = start + obligation.owner.len() as u64;
        Self {
            owner: (start, end),
            output: obligation.output.as_ref().map(|output| {
                let start = end + FUTURE_OUTPUT_PREFIX.len() as u64;
                (start, start + output.len() as u64)
            }),
        }
    }

    fn contains(self, (start, end): (u64, u64)) -> bool {
        start < end
            && [Some(self.owner), self.output]
                .into_iter()
                .flatten()
                .any(|(left, right)| left <= start && end <= right)
    }
}

impl CallQuestion {
    #[must_use]
    pub fn new(label: String, source: String) -> Self {
        Self {
            label,
            source,
            future: None,
        }
    }

    /// Type-check a native factory on the selected operands without running it.
    /// Its result can be checked independently with [`Self::future`].
    #[must_use]
    pub fn native_factory(path: &str, arguments: &[String], output: Option<&str>) -> Self {
        let mut source = String::from("#![deny(elided_lifetimes_in_paths)]\nextern crate alloc;\n");
        source.push_str("fn check(");
        for (i, ty) in arguments.iter().enumerate() {
            write!(source, "arg{i}: {ty},").unwrap();
        }
        write!(source, ") {{ let value = {path}(").unwrap();
        for i in 0..arguments.len() {
            write!(source, "arg{i},").unwrap();
        }
        source.push_str(");");
        if let Some(expected) = output {
            write!(source, " let _: &mut {expected} = &mut {{value}};").unwrap();
        }
        source.push_str(" }\nfn main() {}\n");
        Self::new(format!("native factory {path}"), source)
    }

    /// Check the actual inherent call with an arbitrary receiver loan. Do not
    /// replace its lifetime with `'static`, even when testing transferability.
    #[must_use]
    pub fn borrowed_method(
        receiver: &str,
        member: &str,
        arguments: &[String],
        output: &str,
        require_send: bool,
    ) -> Self {
        let send = if require_send { " + Send" } else { "" };
        let mut source = format!(
            "#![deny(elided_lifetimes_in_paths)]\nextern crate alloc;\n\
             fn completion<F: ::core::future::Future<Output = {output}>{send}>(_: F) {{}}\n\
             fn check(receiver: &{receiver},"
        );
        for (i, ty) in arguments.iter().enumerate() {
            write!(source, "arg{i}: {ty},").unwrap();
        }
        write!(source, ") {{ completion(<{receiver}>::{member}(receiver,").unwrap();
        for i in 0..arguments.len() {
            write!(source, "arg{i},").unwrap();
        }
        source.push_str(")); }\nfn main() {}\n");
        Self::new(
            format!("borrowed native method {receiver}::{member}"),
            source,
        )
    }

    /// Prove `Display` for the error lowering formats, not for a projected
    /// error identity, which may be opaque or hide a concrete generic argument.
    #[must_use]
    pub fn completion_error_display(output: &str, optional: bool) -> Self {
        let shape = if optional {
            "::core::option::Option<::core::result::Result<T, E>>"
        } else {
            "::core::result::Result<T, E>"
        };
        Self::new(
            "native completion error Display".to_owned(),
            format!(
                "#![deny(elided_lifetimes_in_paths)]\nextern crate alloc;\n\
                 fn display_error<T, E: ::core::fmt::Display>(_: {shape}) {{}}\n\
                 fn check(output: {output}) {{ display_error(output); }}\n\
                 fn main() {{}}\n"
            ),
        )
    }

    /// Asks whether a closed, rendered Rust type satisfies the future obligation.
    ///
    /// A failed assertion is inconclusive unless a separate target also proves
    /// that the same rendered types are well-formed.
    #[must_use]
    pub fn future(owner: &str, output: Option<&str>) -> Self {
        Self::future_assertion(owner, output, false)
    }

    /// Also requires the actual converted future to outlive its caller and be
    /// transferable to a `Send` async block.
    #[must_use]
    pub fn owned_send_future(owner: &str, output: &str) -> Self {
        Self::future_assertion(owner, Some(output), true)
    }

    fn future_assertion(owner: &str, output: Option<&str>, owned_send: bool) -> Self {
        // Reject elided lifetimes rather than letting Rust infer an existential
        // (for example, 'static) in the proof.
        let mut aliases = format!("{FUTURE_OWNER_PREFIX}{owner}");
        if let Some(output) = output {
            write!(aliases, "{FUTURE_OUTPUT_PREFIX}{output}").unwrap();
        }
        aliases.push_str(";\n");
        if owner.contains("::alloc::") || output.is_some_and(|output| output.contains("::alloc::"))
        {
            aliases.push_str("extern crate alloc;\n");
        }
        let mut source = aliases.clone();
        let bound = if output.is_some() {
            "::core::future::IntoFuture<Output = Expected>"
        } else {
            "::core::future::IntoFuture"
        };
        let converted_bound = if owned_send {
            " where T::IntoFuture: ::core::marker::Send + 'static"
        } else {
            ""
        };
        write!(
            source,
            "fn assert_future<T: ?Sized + {bound}>(){converted_bound} {{}}\nfn main() {{ assert_future::<"
        )
        .unwrap();
        let argument_start = source.len() as u64;
        source.push_str("Value");
        let argument_end = source.len() as u64;
        source.push_str(">(); }\n");
        // An unused type alias alone need not enforce the aliased type's bounds.
        aliases.push_str("fn main() { let _: ::core::marker::PhantomData<Value>;");
        if output.is_some() {
            aliases.push_str(" let _: ::core::marker::PhantomData<Expected>;");
        }
        aliases.push_str(" }\n");
        Self {
            label: "concrete-future".to_owned(),
            source,
            future: Some(FutureAssertion {
                obligation: FutureObligation {
                    owner: owner.to_owned(),
                    output: output.map(str::to_owned),
                    owned_send,
                },
                control_source: aliases,
                argument: (argument_start, argument_end),
            }),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CallProbeEvidence {
    pub question: CallQuestion,
    pub answer: ProbeAnswer,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub future: Option<FutureProbeEvidence>,
}

/// `owner: IntoFuture`, optionally with an exact `Output` equality and
/// `IntoFuture::IntoFuture: Send + 'static`.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct FutureObligation {
    pub owner: String,
    pub output: Option<String>,
    #[serde(default)]
    pub owned_send: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FutureProbeTarget {
    pub package_id: String,
    pub name: String,
    /// Slash-separated path relative to the package manifest.
    pub file: String,
}

impl FutureProbeTarget {
    fn matches(&self, package_id: &str, prefix: &str) -> bool {
        self.package_id == package_id
            && self.name.strip_prefix(prefix).is_some_and(|index| {
                !index.is_empty() && index.bytes().all(|byte| byte.is_ascii_digit())
            })
            && self
                .file
                .strip_prefix("src/bin/")
                .and_then(|file| file.strip_suffix(".rs"))
                == Some(self.name.as_str())
    }
}

const BOUND_PROBE_PREFIX: &str = "terrane_probe_";
const CALL_PROBE_PREFIX: &str = "terrane_call_probe_";
const TYPE_PROBE_PREFIX: &str = "terrane_type_probe_";

fn generated_probe_file(relative: &Path, target: &str) -> bool {
    relative.parent() == Some(Path::new("src/bin"))
        && relative.file_stem().is_some_and(|stem| stem == target)
        && relative
            .extension()
            .is_some_and(|extension| extension == "rs")
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum FutureProof {
    Compiled,
    Rejected {
        /// Half-open byte range of the primary diagnostic span.
        primary_argument: (u64, u64),
        well_formed: FutureProbeTarget,
    },
    Unnameable {
        /// Half-open byte range rejected in both generated type spellings.
        primary_name: (u64, u64),
        control: FutureProbeTarget,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FutureProbeEvidence {
    pub obligation: FutureObligation,
    pub assertion: FutureProbeTarget,
    pub proof: FutureProof,
}

impl CallProbeEvidence {
    /// Checks a decisive future receipt against its question and the expected
    /// Cargo package. Rejections also need a separate type-only witness.
    #[must_use]
    pub fn matches_future(&self, package_id: &str) -> bool {
        let (Some(question), Some(evidence)) = (&self.question.future, &self.future) else {
            return false;
        };
        evidence.obligation == question.obligation
            && evidence.assertion.matches(package_id, CALL_PROBE_PREFIX)
            && match (&self.answer, &evidence.proof) {
                (ProbeAnswer::Yes, FutureProof::Compiled) => true,
                (
                    ProbeAnswer::No,
                    FutureProof::Rejected {
                        primary_argument,
                        well_formed,
                    },
                ) => {
                    *primary_argument == question.argument
                        && well_formed.matches(package_id, TYPE_PROBE_PREFIX)
                }
                (
                    ProbeAnswer::Unnameable,
                    FutureProof::Unnameable {
                        primary_name,
                        control,
                    },
                ) => {
                    AliasSpans::new(&question.obligation).contains(*primary_name)
                        && control.matches(package_id, TYPE_PROBE_PREFIX)
                }
                _ => false,
            }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct CallProbeReport {
    pub evidence: Vec<CallProbeEvidence>,
    pub compiled_probe_count: usize,
    pub wall_time_ms: u128,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct ImplQuestion {
    pub label: String,
    pub source: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ImplProbeEvidence {
    pub question: ImplQuestion,
    pub answer: ProbeAnswer,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ImplProbeReport {
    pub evidence: Vec<ImplProbeEvidence>,
    pub compiled_probe_count: usize,
    pub wall_time_ms: u128,
}

#[derive(Debug, Deserialize, Serialize)]
struct OracleCache {
    identity: String,
    bounds: BTreeMap<String, ProbeEvidence>,
    calls: BTreeMap<String, CallProbeEvidence>,
}

impl OracleCache {
    fn new(identity: &str) -> Self {
        Self {
            identity: identity.to_owned(),
            bounds: BTreeMap::new(),
            calls: BTreeMap::new(),
        }
    }
}

/// A graph-specific Cargo directory and any independent package directories
/// it may use. Keep both leases until Cargo and its output readers finish.
#[derive(Debug)]
pub struct CargoBuild {
    pub directory: PathBuf,
    _guard: fs::File,
    libraries: Option<LibraryMounts>,
}

#[derive(Debug)]
struct LibraryMounts {
    _guard: fs::File,
    paths: Vec<(PathBuf, PathBuf)>,
}

impl CargoBuild {
    #[must_use]
    pub fn new(guard: fs::File, directory: PathBuf) -> Self {
        Self {
            directory,
            _guard: guard,
            libraries: None,
        }
    }

    pub fn mount_libraries(&mut self, guard: fs::File, paths: Vec<(PathBuf, PathBuf)>) {
        self.libraries = Some(LibraryMounts {
            _guard: guard,
            paths,
        });
    }

    /// Add only the leased writable paths to the read-only host mount.
    pub fn bind(&self, sandbox: &mut Command) {
        sandbox
            .arg("--bind")
            .arg(&self.directory)
            .arg(&self.directory);
        if let Some(libraries) = &self.libraries {
            for (source, destination) in &libraries.paths {
                sandbox.arg("--bind").arg(source).arg(destination);
            }
        }
    }
}

/// Acquires a private, exclusive Cargo build directory for a batch of misses.
/// The returned guards keep the directories leased until evidence has been consumed
/// and the generated package has been removed. `None` selects workspace-local storage.
pub trait ProbeBuildLease: std::fmt::Debug + Sync {
    /// Opt in only for managed graphs with verified compiler configuration.
    fn shared_bounds(&self, _identity: &str, _role: &str) -> Option<Box<dyn BoundStore>> {
        None
    }

    /// # Errors
    /// Reports failures opening or exclusively locking the selected directory.
    fn acquire(&self, graph: &str, containment: Containment)
    -> std::io::Result<Option<CargoBuild>>;
}
/// Acquires the answer slot for a workspace and proof role, if managed.
pub type ProofLease = fn(&Path, &str) -> std::io::Result<Option<(fs::File, PathBuf)>>;

#[derive(Debug)]
pub struct ProjectionOracle<'a> {
    workspace: &'a Path,
    cache_identity: Cow<'a, str>,
    cache_file: &'static str,
    containment: Containment,
    package_id: Option<&'a str>,
    lease: Option<(Cow<'a, str>, &'a dyn ProbeBuildLease)>,
    proof_lease: Option<ProofLease>,
}

#[cfg(feature = "work-observation")]
thread_local! {
    static COMPILED_PROBES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns the number of probe targets submitted for compilation on this thread.
#[cfg(feature = "work-observation")]
#[must_use]
pub fn compiled_probes() -> usize {
    COMPILED_PROBES.get()
}

impl<'a> ProjectionOracle<'a> {
    #[must_use]
    pub fn new(
        workspace: &'a Path,
        cache_identity: impl Into<Cow<'a, str>>,
        containment: Containment,
    ) -> Self {
        Self {
            workspace,
            cache_identity: cache_identity.into(),
            cache_file: "oracle.json",
            containment,
            package_id: None,
            lease: None,
            proof_lease: None,
        }
    }

    /// Caller obligations live separately from declaration-production probes.
    #[must_use]
    pub fn for_program(
        workspace: &'a Path,
        cache_identity: impl Into<Cow<'a, str>>,
        containment: Containment,
    ) -> Self {
        Self {
            cache_file: "program-oracle.json",
            ..Self::new(workspace, cache_identity, containment)
        }
    }

    /// Supplies the compiler's build-directory policy without opening the cache on a hit.
    /// `graph` identifies reusable dependencies, not the answers or generated binaries.
    #[must_use]
    pub fn with_build_lease(
        mut self,
        graph: impl Into<Cow<'a, str>>,
        lease: &'a dyn ProbeBuildLease,
    ) -> Self {
        self.lease = Some((graph.into(), lease));
        self
    }

    /// Supplies managed answer storage without changing workspace-local users.
    #[must_use]
    pub fn with_proof_lease(mut self, lease: ProofLease) -> Self {
        self.proof_lease = Some(lease);
        self
    }

    fn answer_slot(&self) -> Result<(Option<fs::File>, PathBuf), ProjectionError> {
        let slot = self
            .proof_lease
            .map(|lease| lease(self.workspace, self.cache_file))
            .transpose()
            .map_err(io_error("lock projection oracle cache"))?
            .flatten();
        Ok(match slot {
            Some((guard, directory)) => (Some(guard), directory.join(self.cache_file)),
            None => (None, self.workspace.join(self.cache_file)),
        })
    }

    /// Sets the Cargo package ID of the workspace package hosting the probes.
    #[must_use]
    pub fn with_package_id(mut self, package_id: &'a str) -> Self {
        self.package_id = Some(package_id);
        self
    }

    // Cargo's build lock does not protect generated inputs: another process can
    // otherwise replace src/bin while Cargo waits, then cache the wrong evidence.
    fn lock_workspace(&self) -> Result<fs::File, ProjectionError> {
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.workspace.join("oracle.lock"))
            .map_err(io_error("open projection oracle lock"))?;
        file.lock()
            .map_err(io_error("lock projection oracle workspace"))?;
        Ok(file)
    }

    /// Proves Rust trait bounds in the declared generic scope.
    ///
    /// # Errors
    ///
    /// Returns an error when the deterministic probe workspace or its cache cannot be prepared.
    pub fn prove_bounds(
        &self,
        questions: &[BoundQuestion],
    ) -> Result<ProbeReport, ProjectionError> {
        let mut questions = questions.iter().collect::<Vec<_>>();
        questions.sort();
        questions.dedup();
        if questions.is_empty() {
            return Ok(ProbeReport::default());
        }
        let _workspace_lock = self.lock_workspace()?;
        let (_proof_lock, cache_path) = self.answer_slot()?;
        let mut cache = load_cache(&cache_path, &self.cache_identity)?;
        let (mut evidence, missing) = split_questions(
            questions,
            &cache.bounds,
            "bound-scoped-target-v6",
            self.package_id,
        )?;
        if missing.is_empty() {
            return Ok(ProbeReport {
                evidence,
                ..ProbeReport::default()
            });
        }

        let started = Instant::now();
        let (answers, compiled_probe_count) = self.observe_bounds(&missing)?;
        let mut changed = false;
        evidence.extend(
            missing
                .into_iter()
                .zip(answers)
                .map(|((key, question), answer)| {
                    let item = ProbeEvidence {
                        question: question.clone(),
                        answer,
                    };
                    if item.answer.is_known() {
                        cache.bounds.insert(key, item.clone());
                        changed = true;
                    }
                    item
                }),
        );
        if changed {
            save_cache(&cache_path, &cache)?;
        }
        evidence.sort_by(|a, b| a.question.cmp(&b.question));
        let report = ProbeReport {
            evidence,
            compiled_probe_count,
            wall_time_ms: started.elapsed().as_millis(),
        };
        Ok(report)
    }

    /// Compiles exact Rust call shapes against the resolved dependency workspace.
    ///
    /// A successful answer requires Cargo to emit a compiler artifact for that probe target.
    /// Conclusions require diagnostics or artifacts for the matching generated target.
    /// Type spelling rejections require a matching diagnostic in both targets.
    /// Future failures additionally require the assertion span and a well-formed type witness.
    ///
    /// # Errors
    ///
    /// Returns an error when the probe cannot be prepared, run, or cached.
    pub fn prove_calls(
        &self,
        questions: &[CallQuestion],
    ) -> Result<CallProbeReport, ProjectionError> {
        let mut questions = questions.iter().collect::<Vec<_>>();
        questions.sort();
        questions.dedup();
        if questions.is_empty() {
            return Ok(CallProbeReport::default());
        }
        let _workspace_lock = self.lock_workspace()?;
        let (_proof_lock, cache_path) = self.answer_slot()?;
        let mut cache = load_cache(&cache_path, &self.cache_identity)?;
        let (mut evidence, missing) = split_questions(
            questions,
            &cache.calls,
            "calls-observed-future-evidence-v9",
            self.package_id,
        )?;
        if missing.is_empty() {
            return Ok(CallProbeReport {
                evidence,
                ..CallProbeReport::default()
            });
        }

        let started = Instant::now();
        let bin_directory = build::sources(self.workspace)?;
        let mut names = BTreeMap::new();
        let mut controls = BTreeMap::new();
        for (index, (_, question)) in missing.iter().enumerate() {
            let name = format!("{CALL_PROBE_PREFIX}{index}");
            let mut target = Target::call(index);
            if let Some(future) = &question.future {
                let next_control = missing.len() + controls.len();
                let spans = AliasSpans::new(&future.obligation);
                let (control, _) = *controls
                    .entry(&future.control_source)
                    .or_insert((next_control, spans));
                target.alias_spans = Some(spans);
                target.future = Some(FutureTarget {
                    argument: future.argument,
                    control,
                });
            }
            names.insert(name.clone(), target);
            build::write_source(&bin_directory, &name, &question.source)?;
        }
        for (source, (index, spans)) in &controls {
            let name = format!("{TYPE_PROBE_PREFIX}{index}");
            build::write_source(&bin_directory, &name, source)?;
            let mut target = Target::type_check(*index);
            target.alias_spans = Some(*spans);
            names.insert(name, target);
        }
        let package_id = if self.package_id.is_none() && !controls.is_empty() {
            let output = cargo_output(
                self.workspace,
                &["pkgid", "--offline", "--frozen"],
                self.containment,
            )?;
            if !output.status.success() {
                return Err(probe_execution_error(&output));
            }
            Some(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        } else {
            None
        };
        let package_id = self.package_id.or(package_id.as_deref());
        let (answers, _) = self.check_probes(&self.acquire_build()?, package_id, &names, false)?;

        if record_call_evidence(&mut cache.calls, &mut evidence, missing, answers) {
            save_cache(&cache_path, &cache)?;
        }
        evidence.sort_by(|a, b| a.question.cmp(&b.question));
        let report = CallProbeReport {
            evidence,
            compiled_probe_count: names.len(),
            wall_time_ms: started.elapsed().as_millis(),
        };
        Ok(report)
    }

    /// Validates future evidence against the configured resolved Cargo package.
    #[must_use]
    pub fn verify_future_evidence(&self, evidence: &CallProbeEvidence) -> bool {
        self.package_id
            .is_some_and(|package_id| evidence.matches_future(package_id))
    }

    /// Proves complete impl-shaped witnesses against the resolved dependency graph.
    ///
    /// # Errors
    /// Returns a projection error when the complete witness probe cannot be compiled or cached.
    pub fn prove_impls(
        &self,
        questions: &[ImplQuestion],
    ) -> Result<ImplProbeReport, ProjectionError> {
        let calls = questions
            .iter()
            .map(|question| {
                CallQuestion::new(format!("impl:{}", question.label), question.source.clone())
            })
            .collect::<Vec<_>>();
        let report = self.prove_calls(&calls)?;
        let answers = report
            .evidence
            .into_iter()
            .map(|evidence| (evidence.question, evidence.answer))
            .collect::<BTreeMap<_, _>>();
        Ok(ImplProbeReport {
            evidence: questions
                .iter()
                .cloned()
                .zip(calls.iter().map(|question| answers[question].clone()))
                .map(|(question, answer)| ImplProbeEvidence { question, answer })
                .collect(),
            compiled_probe_count: report.compiled_probe_count,
            wall_time_ms: report.wall_time_ms,
        })
    }

    /// Expands one macro-bearing library through rustdoc and returns its typed JSON input.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid probe name or when generation, rustdoc, or reading fails.
    pub fn expand_macro(&self, name: &str, source: &str) -> Result<Vec<u8>, ProjectionError> {
        if !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            return Err(ProjectionError {
                message: "projection macro probe name must be a Rust identifier".to_owned(),
            });
        }
        let _workspace_lock = self.lock_workspace()?;
        let probe = self.workspace.join("src").join(format!("{name}.rs"));
        write_if_changed(&probe, source.as_bytes())?;
        let output = cargo_output(
            self.workspace,
            &[
                "rustdoc",
                "--lib",
                "--offline",
                "--frozen",
                "--",
                "-Z",
                "unstable-options",
                "--output-format",
                "json",
            ],
            self.containment,
        )?;
        if !output.status.success() {
            return Err(ProjectionError {
                message: format!(
                    "projection macro probe failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            });
        }
        fs::read(
            self.workspace
                .join("target/doc/terrane_dependency_projection.json"),
        )
        .map_err(io_error("read macro expansion rustdoc JSON"))
    }
}

fn bound_probe_source(question: &BoundQuestion) -> (String, (u64, u64)) {
    // Check the assertion *inside* the declared scope. A where-clause on an
    // uncalled generic function would assume the very trait we want to prove.
    // Type arguments appearing only in the bound (e.g. an associated database)
    // must still be inferred at the call, rather than universally quantified.
    let mut lifetime_marker = String::new();
    let mut arguments = String::new();
    for declaration in &question.inferred_parameters {
        let name = declaration
            .split(':')
            .next()
            .expect("parameter name")
            .trim();
        if name.starts_with('\'') {
            // Tie late-bound helper lifetimes to the outer proof via an input.
            write!(lifetime_marker, "&{name} (),").unwrap();
        } else if question
            .rust_type
            .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
            .any(|token| token == name)
        {
            write!(arguments, "{name}, ").unwrap();
        } else {
            arguments.push_str("_, ");
        }
    }
    let parameters = question.inferred_parameters.join(", ");
    let mut source = if parameters.is_empty() {
        format!(
            "fn assert_bound<Value: {}>() {{}}\nfn main() {{ ",
            question.rust_bound
        )
    } else {
        format!(
            "fn assert_bound<{parameters}, __TerraneValue: {}>(_: core::marker::PhantomData<({lifetime_marker})>) {{}}\nfn main() {{}}\nfn assert_scope<{parameters}>() {{ ",
            question.rust_bound,
        )
    };
    // An ill-formed type can itself emit E0277. Check it separately, in the
    // same scope and compilation, before attributing errors to the assertion.
    let ty = &question.rust_type;
    write!(source, "let _: core::marker::PhantomData<{ty}>; ").unwrap();
    let start = source.len() as u64;
    write!(source, "assert_bound::<{arguments}{ty}>(").unwrap();
    if !parameters.is_empty() {
        write!(source, "core::marker::PhantomData::<({lifetime_marker})>").unwrap();
    }
    source.push(')');
    let end = source.len() as u64;
    source.push_str("; }\n");
    (source, (start, end))
}

struct Target {
    index: usize,
    bound_assertion: Option<(u64, u64)>,
    future: Option<FutureTarget>,
    type_check: bool,
    alias_spans: Option<AliasSpans>,
}

struct FutureTarget {
    argument: (u64, u64),
    control: usize,
}

impl Target {
    fn call(index: usize) -> Self {
        Self {
            index,
            bound_assertion: None,
            future: None,
            type_check: false,
            alias_spans: None,
        }
    }

    fn type_check(index: usize) -> Self {
        Self {
            type_check: true,
            ..Self::call(index)
        }
    }
}

impl ProbeAnswer {
    fn is_known(&self) -> bool {
        !matches!(self, Self::Unknown { .. })
    }
}

enum Observation {
    Ordinary(ProbeAnswer),
    Compiled(FutureProbeTarget),
    FailedFuture {
        assertion: FutureProbeTarget,
        primary_argument: (u64, u64),
    },
    RejectedName {
        target: FutureProbeTarget,
        span: (u64, u64),
        code: &'static str,
    },
    Refuted {
        assertion: FutureProbeTarget,
        primary_argument: (u64, u64),
        well_formed: FutureProbeTarget,
    },
    Unnameable {
        assertion: FutureProbeTarget,
        control: FutureProbeTarget,
        primary_name: (u64, u64),
    },
}

impl Observation {
    fn answer(self) -> ProbeAnswer {
        match self {
            Self::Ordinary(answer) => answer,
            Self::Compiled(_) => ProbeAnswer::Yes,
            Self::Refuted { .. } => ProbeAnswer::No,
            Self::Unnameable { .. } => ProbeAnswer::Unnameable,
            Self::FailedFuture { .. } => ProbeAnswer::Unknown {
                reason: "rendered future type did not pass the independent type check".to_owned(),
            },
            Self::RejectedName { .. } => ProbeAnswer::Unknown {
                reason: "rendered future rejection was not corroborated by the type check"
                    .to_owned(),
            },
        }
    }

    fn call_evidence(self, question: CallQuestion) -> CallProbeEvidence {
        let (answer, proof) = match self {
            Self::Compiled(assertion) => {
                (ProbeAnswer::Yes, Some((assertion, FutureProof::Compiled)))
            }
            Self::Refuted {
                assertion,
                primary_argument,
                well_formed,
            } => (
                ProbeAnswer::No,
                Some((
                    assertion,
                    FutureProof::Rejected {
                        primary_argument,
                        well_formed,
                    },
                )),
            ),
            Self::Unnameable {
                assertion,
                control,
                primary_name,
            } => (
                ProbeAnswer::Unnameable,
                Some((
                    assertion,
                    FutureProof::Unnameable {
                        primary_name,
                        control,
                    },
                )),
            ),
            other => (other.answer(), None),
        };
        let future = question
            .future
            .as_ref()
            .zip(proof)
            .map(|(question, (assertion, proof))| FutureProbeEvidence {
                obligation: question.obligation.clone(),
                assertion,
                proof,
            });
        CallProbeEvidence {
            question,
            answer,
            future,
        }
    }

    fn with_control(self, control: &Self) -> Self {
        match (self, control) {
            (
                Self::FailedFuture {
                    assertion,
                    primary_argument,
                },
                Self::Compiled(well_formed),
            ) => Self::Refuted {
                assertion,
                primary_argument,
                well_formed: well_formed.clone(),
            },
            (
                Self::RejectedName {
                    target: assertion,
                    span,
                    code,
                },
                Self::RejectedName {
                    target: control,
                    span: control_span,
                    code: control_code,
                },
            ) if span == *control_span && code == *control_code => Self::Unnameable {
                assertion,
                control: control.clone(),
                primary_name: span,
            },
            (other, _) => other,
        }
    }
}

fn classify_probe_answers(
    output: &std::process::Output,
    workspace: &Path,
    package_id: Option<&str>,
    targets: &BTreeMap<String, Target>,
    mut inputs: Option<&mut artifacts::Inputs<'_>>,
) -> Result<Vec<Observation>, ProjectionError> {
    let workspace = workspace
        .canonicalize()
        .map_err(io_error("canonicalize projection probe workspace"))?;
    let manifest = workspace.join("Cargo.toml");
    let mut finished = None;
    let mut answers = Vec::new();
    answers.resize_with(targets.len(), || None);
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if message["reason"] == "build-finished" {
            finished = message["success"].as_bool();
            continue;
        }
        if message["reason"] == "compiler-artifact"
            && let Some(inputs) = inputs.as_deref_mut()
        {
            inputs.observe(&message, &manifest);
        }
        let Some(observed_package_id) = message["package_id"]
            .as_str()
            .filter(|id| package_id.is_none_or(|expected| *id == expected))
        else {
            continue;
        };
        if message["manifest_path"]
            .as_str()
            .is_none_or(|path| Path::new(path) != manifest)
        {
            continue;
        }
        let target = &message["target"];
        let Some(name) = target["name"].as_str() else {
            continue;
        };
        let Some(probe) = targets.get(name) else {
            continue;
        };
        let Some((source, relative)) = target["src_path"]
            .as_str()
            .map(Path::new)
            .and_then(|source| Some((source, source.strip_prefix(&workspace).ok()?)))
            .filter(|(_, relative)| generated_probe_file(relative, name))
        else {
            continue;
        };
        if !target["kind"]
            .as_array()
            .is_some_and(|kinds| kinds.len() == 1 && kinds[0] == "bin")
        {
            continue;
        }
        let provenance = || FutureProbeTarget {
            package_id: observed_package_id.to_owned(),
            name: name.to_owned(),
            // The observed native path was checked above; serialize it with
            // stable separators so receipts do not depend on the host OS.
            file: format!("src/bin/{name}.rs"),
        };
        let answer = &mut answers[probe.index];
        // A probe is always newly generated. Never accept a fingerprint hit
        // for a recycled bin name as evidence about its current contents.
        if message["reason"] == "compiler-artifact" && message["fresh"] != true {
            *answer = Some(if probe.type_check || probe.future.is_some() {
                Observation::Compiled(provenance())
            } else {
                Observation::Ordinary(ProbeAnswer::Yes)
            });
        } else if message["reason"] == "compiler-message" && message["message"]["level"] == "error"
        {
            record_probe_error(
                answer,
                &message["message"],
                probe,
                source,
                relative,
                provenance,
            );
        }
    }
    if finished != Some(output.status.success())
        || (targets.is_empty() && !output.status.success())
        || answers.iter().any(Option::is_none)
    {
        return Err(probe_execution_error(output));
    }
    for probe in targets.values() {
        if let Some(future) = &probe.future {
            let assertion = answers[probe.index].take().unwrap();
            answers[probe.index] =
                Some(assertion.with_control(answers[future.control].as_ref().unwrap()));
        }
    }
    Ok(answers.into_iter().flatten().collect())
}

fn record_probe_error(
    answer: &mut Option<Observation>,
    diagnostic: &serde_json::Value,
    probe: &Target,
    source: &Path,
    relative: &Path,
    provenance: impl FnOnce() -> FutureProbeTarget,
) {
    let code = diagnostic["code"]["code"].as_str();
    let spans = diagnostic["spans"].as_array().into_iter().flatten();
    let mut local_spans = spans.filter(|span| {
        span["file_name"].as_str().is_some_and(|path| {
            let path = Path::new(path);
            path == relative || path == source
        })
    });
    let primary_ranges = |span: &serde_json::Value| {
        let range = (span["byte_start"].as_u64()?, span["byte_end"].as_u64()?);
        (span["is_primary"] == true).then_some(range)
    };
    // Do not treat missing crates, arbitrary failures in an alias, or errors
    // on the generated assertion itself as evidence of an unnameable type.
    let name_error = match code {
        Some("E0603") => Some("E0603"), // private item
        Some("E0412") => Some("E0412"), // missing type
        // The pinned rustc uses a quoted scope only after resolving the
        // path prefix. A missing extern has no such scope (even if the
        // unresolved root appears inside a nested generic argument).
        Some("E0433")
            if diagnostic["message"].as_str().is_some_and(|message| {
                message.starts_with("cannot find `")
                    && message.contains("` in `")
                    && message.ends_with('`')
            }) =>
        {
            Some("E0433")
        }
        // E0658 also covers language features; this prefix is pinned rustc wording.
        // On toolchain updates, unstable_future_name_requires_alias_and_control checks both forms.
        Some("E0658")
            if diagnostic["message"].as_str().is_some_and(|message| {
                message.starts_with("use of unstable library feature `")
            }) =>
        {
            Some("E0658")
        }
        _ => None,
    };
    if let Some(code) = name_error
        && let Some(spans) = probe.alias_spans
        && let Some(span) = local_spans
            .by_ref()
            .filter_map(primary_ranges)
            .find(|span| spans.contains(*span))
    {
        if !matches!(
            answer,
            Some(Observation::Ordinary(ProbeAnswer::Unknown { .. }))
        ) {
            *answer = Some(Observation::RejectedName {
                target: provenance(),
                span,
                code,
            });
        }
        return;
    }
    let rejection = if !matches!(code, Some("E0277" | "E0271")) {
        None
    } else if let Some(future) = &probe.future {
        local_spans
            .filter_map(primary_ranges)
            .find(|range| *range == future.argument)
            .map(|range| Observation::FailedFuture {
                assertion: provenance(),
                primary_argument: range,
            })
    } else if let Some((start, end)) = probe.bound_assertion {
        local_spans
            .filter_map(primary_ranges)
            .find(|(lo, hi)| *lo >= start && *hi <= end)
            .map(|_| Observation::Ordinary(ProbeAnswer::No))
    } else {
        local_spans
            .next()
            .map(|_| Observation::Ordinary(ProbeAnswer::No))
    };
    if let Some(rejection) = rejection {
        answer.get_or_insert(rejection);
    } else {
        // One unrelated error makes a failing target inconclusive.
        *answer = Some(Observation::Ordinary(ProbeAnswer::Unknown {
            reason: diagnostic["rendered"]
                .as_str()
                .unwrap_or("probe compilation failed")
                .trim()
                .to_owned(),
        }));
    }
}

fn probe_execution_error(output: &std::process::Output) -> ProjectionError {
    let stderr = String::from_utf8_lossy(&output.stderr);
    ProjectionError {
        message: format!(
            "Cargo did not complete all projection probe targets ({}): {}",
            output.status,
            stderr.trim()
        ),
    }
}

fn record_call_evidence(
    cache: &mut BTreeMap<String, CallProbeEvidence>,
    evidence: &mut Vec<CallProbeEvidence>,
    missing: Vec<(String, &CallQuestion)>,
    observations: Vec<Observation>,
) -> bool {
    let before = cache.len();
    evidence.extend(
        missing
            .into_iter()
            .zip(observations)
            .map(|((key, question), observed)| {
                let item = observed.call_evidence(question.clone());
                if item.answer.is_known() {
                    cache.insert(key, item.clone());
                }
                item
            }),
    );
    cache.len() != before
}

type UncachedQuestions<'a, Q, E> = (Vec<E>, Vec<(String, &'a Q)>);

fn split_questions<'a, Q: Serialize, E: Clone>(
    questions: Vec<&'a Q>,
    cache: &BTreeMap<String, E>,
    protocol: &str,
    package_id: Option<&str>,
) -> Result<UncachedQuestions<'a, Q, E>, ProjectionError> {
    let mut base = Sha256::new();
    base.update(protocol.as_bytes());
    base.update([0]);
    base.update(package_id.unwrap_or_default().as_bytes());
    base.update([0]);
    let mut evidence = Vec::new();
    let mut missing = Vec::new();
    for question in questions {
        let mut hash = base.clone();
        serde_json::to_writer(&mut hash, question).map_err(|error| ProjectionError {
            message: format!("cannot encode projection probe identity: {error}"),
        })?;
        let key = format!("{:x}", hash.finalize());
        if let Some(cached) = cache.get(&key) {
            evidence.push(cached.clone());
        } else {
            missing.push((key, question));
        }
    }
    Ok((evidence, missing))
}

pub(crate) fn cargo_output(
    directory: &Path,
    arguments: &[&str],
    containment: Containment,
) -> Result<std::process::Output, ProjectionError> {
    let mut command = cargo_command(directory, containment, None)?;
    command.args(arguments);
    if arguments.first() == Some(&"rustdoc") {
        crate::TestBuild::output(&mut command)
    } else {
        command.output()
    }
    .map_err(io_error("cannot run projection probe"))
}

fn cargo_command(
    directory: &Path,
    containment: Containment,
    build: Option<&CargoBuild>,
) -> Result<Command, ProjectionError> {
    let sandboxed = containment == Containment::Enforced;
    let canonical = sandboxed
        .then(|| directory.canonicalize())
        .transpose()
        .map_err(io_error("canonicalize projection probe workspace"))?;
    let working_directory = canonical.as_deref().unwrap_or(directory);
    let mut command = if sandboxed {
        let mut command = Command::new("bwrap");
        command.args([
            "--die-with-parent",
            "--unshare-all",
            "--ro-bind",
            "/",
            "/",
            "--dev",
            "/dev",
            "--proc",
            "/proc",
            "--tmpfs",
            "/tmp",
            "--bind",
        ]);
        command.arg(working_directory).arg(working_directory);
        if let Some(build) = build {
            build.bind(&mut command);
        }
        command.args(["--", "cargo"]);
        command
    } else {
        Command::new("cargo")
    };
    crate::configure_projection_cargo_command(&mut command);
    command
        .arg(format!("+{}", crate::RUSTDOC_TOOLCHAIN))
        .current_dir(working_directory);
    Ok(command)
}

fn load_cache(path: &Path, identity: &str) -> Result<OracleCache, ProjectionError> {
    #[derive(Deserialize)]
    struct CacheHeader<'a> {
        #[serde(borrow)]
        identity: &'a str,
    }
    match fs::read(path) {
        Ok(bytes) => {
            let Ok(header) = serde_json::from_slice::<CacheHeader<'_>>(&bytes) else {
                return Ok(OracleCache::new(identity));
            };
            if header.identity != identity {
                let cache = OracleCache::new(identity);
                save_cache(path, &cache)?;
                return Ok(cache);
            }
            serde_json::from_slice(&bytes).or_else(|_| Ok(OracleCache::new(identity)))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(OracleCache::new(identity))
        }
        Err(error) => Err(io_error("read projection oracle cache")(error)),
    }
}

fn save_cache(path: &Path, cache: &OracleCache) -> Result<(), ProjectionError> {
    let mut bytes = serde_json::to_vec_pretty(cache).map_err(|error| ProjectionError {
        message: format!("cannot serialize projection oracle cache: {error}"),
    })?;
    bytes.push(b'\n');
    let temporary = path.with_extension(format!(
        "json.{}.{}.tmp",
        std::process::id(),
        TEMPORARY_CACHE_ID.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
    {
        Ok(file) => file,
        Err(error) => {
            return Err(io_error("create projection oracle cache temporary file")(
                error,
            ));
        }
    };
    let result = (|| {
        file.write_all(&bytes)
            .map_err(io_error("write projection oracle cache"))?;
        drop(file);
        fs::rename(&temporary, path).map_err(io_error("replace projection oracle cache"))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<(), ProjectionError> {
    if fs::read(path).ok().as_deref() == Some(bytes) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io_error("create projection probe path"))?;
    }
    fs::write(path, bytes).map_err(io_error("write projection probe"))
}

fn io_error(context: &'static str) -> impl Fn(std::io::Error) -> ProjectionError {
    move |error| ProjectionError {
        message: format!("{context}: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    use rustdoc_types::{Crate as RustdocCrate, ItemEnum};

    use super::{
        BoundQuestion, CallQuestion, ImplQuestion, OracleCache, ProbeAnswer, ProjectionOracle,
        save_cache,
    };
    use crate::oracle::load_cache;
    use crate::{Containment, ProbeEvidence, RUSTDOC_TOOLCHAIN};

    fn workspace(name: &str) -> std::path::PathBuf {
        workspace_with_dependencies(name, "")
    }

    fn workspace_with_dependencies(name: &str, dependencies: &str) -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("terrane-oracle-{name}-{nonce}"));
        fs::create_dir_all(path.join("src")).unwrap();
        fs::write(
            path.join("Cargo.toml"),
            format!(
                "[package]\nname = \"terrane_dependency_projection\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\n{dependencies}\n[workspace]\n"
            ),
        )
        .unwrap();
        fs::write(path.join("src/lib.rs"), "").unwrap();
        Command::new("cargo")
            .arg(format!("+{RUSTDOC_TOOLCHAIN}"))
            .args(["generate-lockfile", "--offline"])
            .current_dir(&path)
            .status()
            .unwrap();
        path
    }

    #[test]
    fn bound_probe_does_not_cache_unknown() {
        let workspace = workspace("bounds");
        let oracle = ProjectionOracle::new(&workspace, "identity", Containment::Unavailable);
        let questions = vec![
            BoundQuestion {
                rust_type: "Vec<u8>".to_owned(),
                rust_bound: "IntoIterator<Item = u8>".to_owned(),
                inferred_parameters: Vec::new(),
            },
            BoundQuestion {
                rust_type: "String".to_owned(),
                rust_bound: "Copy".to_owned(),
                inferred_parameters: Vec::new(),
            },
            BoundQuestion {
                rust_type: "terrane_dependency_projection::Missing".to_owned(),
                rust_bound: "Send".to_owned(),
                inferred_parameters: Vec::new(),
            },
        ];

        let first = oracle.prove_bounds(&questions).unwrap();
        assert_eq!(first.compiled_probe_count, 3);
        assert!(
            first
                .evidence
                .iter()
                .any(|item| item.answer == ProbeAnswer::Yes)
        );
        assert!(
            first
                .evidence
                .iter()
                .any(|item| item.answer == ProbeAnswer::No)
        );
        assert!(
            first
                .evidence
                .iter()
                .any(|item| matches!(item.answer, ProbeAnswer::Unknown { .. }))
        );

        fs::write(workspace.join("src/lib.rs"), "pub struct Missing;\n").unwrap();
        let second = oracle.prove_bounds(&questions).unwrap();
        assert_eq!(second.compiled_probe_count, 1);
        assert_eq!(
            second
                .evidence
                .iter()
                .find(|item| item.question.rust_type.ends_with("::Missing"))
                .unwrap()
                .answer,
            ProbeAnswer::Yes
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn construction_does_not_require_or_authorize_await() {
        let dir = workspace("factory");
        let oracle = ProjectionOracle::new(&dir, "factory", Containment::Unavailable);
        fs::write(
            dir.join("src/lib.rs"),
            r"
            pub struct Pending<T>(T);
            pub fn start<T: Clone>(value: T) -> Pending<T> { Pending(value) }
            impl<T: Copy> IntoFuture for Pending<T> {
                type Output = Result<T, ()>;
                type IntoFuture = std::future::Ready<Self::Output>;
                fn into_future(self) -> Self::IntoFuture { std::future::ready(Ok(self.0)) }
            }
        ",
        )
        .unwrap();
        let start = "terrane_dependency_projection::start";
        let make = |ty: &str, output| CallQuestion::native_factory(start, &[ty.to_owned()], output);
        let pending = |ty: &str| format!("terrane_dependency_projection::Pending<{ty}>");
        let cases = [
            (
                make(
                    "String",
                    Some("terrane_dependency_projection::Pending<String>"),
                ),
                true,
            ),
            (
                CallQuestion::future(&pending("String"), Some("Result<String, ()>")),
                false,
            ),
            (
                CallQuestion::future(&pending("bool"), Some("Result<bool, ()>")),
                true,
            ),
            (CallQuestion::future(&pending("bool"), Some("bool")), false),
            (make("std::sync::Mutex<bool>", None), false),
        ];
        let questions = cases.iter().map(|(q, _)| q.clone()).collect::<Vec<_>>();
        for _ in 0..2 {
            let report = oracle.prove_calls(&questions).unwrap();
            for (question, allowed) in &cases {
                let evidence = report
                    .evidence
                    .iter()
                    .find(|e| e.question == *question)
                    .unwrap();
                assert_eq!(
                    evidence.answer == ProbeAnswer::Yes,
                    *allowed,
                    "{evidence:?}"
                );
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn completion_error_display_checks_exact_result() {
        let dir = workspace("completion-display");
        fs::write(
            dir.join("src/lib.rs"),
            "pub type Nested<E> = Option<Result<u32, E>>;\n",
        )
        .unwrap();
        let cases = [
            ("Result<u32, ()>", false, ProbeAnswer::No),
            ("Result<(), String>", false, ProbeAnswer::Yes),
            (
                "terrane_dependency_projection::Nested<()>",
                true,
                ProbeAnswer::No,
            ),
            (
                "terrane_dependency_projection::Nested<String>",
                true,
                ProbeAnswer::Yes,
            ),
        ];
        let questions = cases
            .each_ref()
            .map(|&(output, optional, _)| CallQuestion::completion_error_display(output, optional));
        let oracle = ProjectionOracle::new(&dir, "completion-display", Containment::Unavailable);
        let report = oracle.prove_calls(&questions).unwrap();
        for (question, (_, _, expected)) in questions.iter().zip(cases) {
            let evidence = report
                .evidence
                .iter()
                .find(|e| &e.question == question)
                .unwrap();
            assert_eq!(evidence.answer, expected, "{question:?}");
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn borrowed_completion_does_not_require_a_static_receiver() {
        let dir = workspace("borrowed-method");
        fs::write(
            dir.join("src/lib.rs"),
            r"
            pub struct Builder(pub u32);
            impl Builder {
                pub async fn serve(&self, arg: u32) -> u32 { self.0 + arg }
                pub async fn static_only(&'static self, arg: u32) -> u32 { self.0 + arg }
                pub async fn local(&self, arg: u32) -> u32 {
                    let local = std::rc::Rc::new(self.0);
                    std::future::ready(()).await;
                    *local + arg
                }
            }
        ",
        )
        .unwrap();
        let question = |member, output, send| {
            CallQuestion::borrowed_method(
                "terrane_dependency_projection::Builder",
                member,
                &["u32".into()],
                output,
                send,
            )
        };
        let cases = [
            (question("serve", "u32", true), true),
            (question("serve", "u16", false), false),
            (question("static_only", "u32", false), false),
            (question("local", "u32", false), true),
            (question("local", "u32", true), false),
        ];
        let oracle = ProjectionOracle::new(&dir, "borrowed-method", Containment::Unavailable);
        let questions = cases.iter().map(|(q, _)| q.clone()).collect::<Vec<_>>();
        let report = oracle.prove_calls(&questions).unwrap();
        for (question, allowed) in cases {
            let answer = &report
                .evidence
                .iter()
                .find(|e| e.question == question)
                .unwrap()
                .answer;
            assert_eq!(
                answer == &ProbeAnswer::Yes,
                allowed,
                "{question:?}: {answer:?}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn future_probe_requires_type_check_and_exact_assertion() {
        let workspace = workspace("exact-future");
        let metadata = super::cargo_output(
            &workspace,
            &["metadata", "--offline", "--frozen", "--format-version=1"],
            Containment::Unavailable,
        )
        .unwrap();
        assert!(metadata.status.success());
        let metadata: serde_json::Value = serde_json::from_slice(&metadata.stdout).unwrap();
        let package_id = metadata["resolve"]["root"].as_str().unwrap();
        let oracle = ProjectionOracle::new(&workspace, "stable", Containment::Unavailable)
            .with_package_id(package_id);
        let witness = workspace.join("src/lib.rs");
        fs::write(&witness, "pub struct Gate<T: Copy>(T);\n").unwrap();
        let ill_formed = CallQuestion::future("terrane_dependency_projection::Gate<String>", None);
        let not_future = CallQuestion::future("String", None);
        let wrong_output = CallQuestion::future("::core::future::Ready<u8>", Some("bool"));
        let matching = CallQuestion::future("::core::future::Ready<u8>", Some("u8"));
        let mut unrelated = CallQuestion::future("::core::future::Ready<u8>", None);
        unrelated
            .source
            .push_str("fn other<T: Copy>() {} fn unrelated() { other::<String>(); }\n");
        let questions = [
            ill_formed.clone(),
            not_future.clone(),
            wrong_output.clone(),
            matching.clone(),
            unrelated.clone(),
        ];
        let report = oracle.prove_calls(&questions).unwrap();
        let answers = report
            .evidence
            .iter()
            .map(|evidence| (&evidence.question, &evidence.answer))
            .collect::<std::collections::BTreeMap<_, _>>();
        assert_eq!(*answers[&not_future], ProbeAnswer::No);
        assert_eq!(*answers[&wrong_output], ProbeAnswer::No);
        assert_eq!(*answers[&matching], ProbeAnswer::Yes);
        assert!(matches!(answers[&ill_formed], ProbeAnswer::Unknown { .. }));
        assert!(matches!(answers[&unrelated], ProbeAnswer::Unknown { .. }));
        for evidence in &report.evidence {
            assert_eq!(
                oracle.verify_future_evidence(evidence),
                evidence.answer.is_known()
            );
        }
        let evidence = report
            .evidence
            .iter()
            .find(|evidence| evidence.question == wrong_output)
            .unwrap();
        let proof = evidence.future.as_ref().unwrap();
        assert_eq!(proof.obligation.owner, "::core::future::Ready<u8>");
        assert_eq!(proof.obligation.output.as_deref(), Some("bool"));
        assert_eq!(proof.assertion.package_id, package_id);
        let super::FutureProof::Rejected {
            primary_argument: (start, end),
            well_formed,
        } = &proof.proof
        else {
            panic!("expected an assertion rejection");
        };
        assert_eq!(
            &evidence.question.source
                [usize::try_from(*start).unwrap()..usize::try_from(*end).unwrap()],
            "Value"
        );
        assert_eq!(well_formed.package_id, package_id);
        assert_ne!(well_formed.file, proof.assertion.file);
        let mut wrong_obligation = evidence.clone();
        wrong_obligation.future.as_mut().unwrap().obligation.output = Some("u8".to_owned());
        assert!(!oracle.verify_future_evidence(&wrong_obligation));
        assert!(!evidence.matches_future("unrelated-package-id"));
        let encoded = serde_json::to_vec(evidence).unwrap();
        let decoded = serde_json::from_slice(&encoded).unwrap();
        assert!(oracle.verify_future_evidence(&decoded));
        assert_eq!(
            proof.assertion.file,
            format!("src/bin/{}.rs", proof.assertion.name)
        );
        assert_eq!(well_formed.file, format!("src/bin/{}.rs", well_formed.name));

        fs::write(&witness, "pub type Gate<T> = ::core::future::Ready<T>;\n").unwrap();
        assert_eq!(
            oracle
                .prove_calls(&questions)
                .unwrap()
                .evidence
                .into_iter()
                .find(|evidence| evidence.question == ill_formed)
                .unwrap()
                .answer,
            ProbeAnswer::Yes
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn private_future_spelling_keeps_sibling_and_survives_retry() {
        let workspace = std::mem::DropGuard::new(workspace("private-future"), |path| {
            fs::remove_dir_all(path).unwrap();
        });
        fs::write(
            workspace.join("src/lib.rs"),
            "mod private { pub type Hidden = ::core::future::Ready<i64>; }\n",
        )
        .unwrap();
        let oracle = ProjectionOracle::new(&workspace, "stable", Containment::Unavailable);
        let hidden = CallQuestion::future("::terrane_dependency_projection::private::Hidden", None);
        let public = CallQuestion::future("::core::future::Ready<i64>", Some("i64"));
        let questions = [hidden.clone(), public.clone()];

        // A blocked target must not publish an answer. Repair only the
        // directory, leaving the graph and both questions unchanged.
        let target = workspace.join("target");
        fs::write(&target, "").unwrap();
        assert!(oracle.prove_calls(&questions).is_err());
        assert!(!workspace.join("src/bin").exists());
        assert!(!workspace.join("oracle.json").exists());
        fs::remove_file(target).unwrap();

        let report = oracle.prove_calls(&questions).unwrap();
        for (question, answer) in [
            (hidden, ProbeAnswer::Unnameable),
            (public, ProbeAnswer::Yes),
        ] {
            let evidence = report
                .evidence
                .iter()
                .find(|item| item.question == question)
                .unwrap();
            assert_eq!(evidence.answer, answer);
            let package_id = &evidence.future.as_ref().unwrap().assertion.package_id;
            assert!(evidence.matches_future(package_id));
        }
        let cached = oracle.prove_calls(&questions).unwrap();
        assert_eq!(cached.evidence, report.evidence);
        assert_eq!(cached.compiled_probe_count, 0);
    }

    #[test]
    fn unresolved_future_scope_distinguishes_missing_extern() {
        let workspace = std::mem::DropGuard::new(workspace("future-scope"), |path| {
            fs::remove_dir_all(path).unwrap();
        });
        fs::write(
            workspace.join("src/lib.rs"),
            "#[cfg(doc)] pub mod doc_only { pub struct Marker; }\n",
        )
        .unwrap();
        let oracle = ProjectionOracle::new(&workspace, "stable", Containment::Unavailable);
        let scoped = CallQuestion::future(
            "::core::future::Ready<::terrane_dependency_projection::doc_only::Marker>",
            None,
        );
        let missing = CallQuestion::future(
            "::core::future::Ready<::missing_dependency::doc_only::Marker>",
            None,
        );
        let sibling = CallQuestion::future("::core::future::Ready<::core::time::Duration>", None);
        let report = oracle
            .prove_calls(&[scoped.clone(), missing.clone(), sibling.clone()])
            .unwrap();
        let evidence = |question| {
            report
                .evidence
                .iter()
                .find(|item| item.question == question)
                .unwrap()
        };
        let scoped = evidence(scoped);
        assert_eq!(scoped.answer, ProbeAnswer::Unnameable);
        let receipt = scoped.future.as_ref().unwrap();
        assert!(scoped.matches_future(&receipt.assertion.package_id));
        let super::FutureProof::Unnameable { primary_name, .. } = receipt.proof else {
            panic!("expected a corroborated naming failure");
        };
        let (start, end) = primary_name;
        let span = usize::try_from(start).unwrap()..usize::try_from(end).unwrap();
        assert_eq!(&scoped.question.source[span], "doc_only");
        let missing = evidence(missing);
        assert!(matches!(
            &missing.answer,
            ProbeAnswer::Unknown { reason } if reason.contains("list of imported crates")
        ));
        assert!(missing.future.is_none());
        assert_eq!(evidence(sibling).answer, ProbeAnswer::Yes);
        let cache: OracleCache =
            serde_json::from_slice(&fs::read(workspace.join("oracle.json")).unwrap()).unwrap();
        assert_eq!(cache.calls.len(), 2);
        assert!(
            cache
                .calls
                .values()
                .all(|item| item.question != missing.question)
        );
    }

    #[test]
    fn unstable_future_name_requires_alias_and_control() {
        let workspace = std::mem::DropGuard::new(workspace("unstable-future"), |path| {
            fs::remove_dir_all(path).unwrap();
        });
        let oracle = ProjectionOracle::new(&workspace, "unstable-future", Containment::Unavailable);
        let gated = CallQuestion::future(
            "::core::future::Ready<::std::collections::VecDeque<i64, ::std::alloc::Global>>",
            None,
        );
        let sibling = CallQuestion::future(
            "::core::future::Ready<::std::collections::VecDeque<i64>>",
            None,
        );
        let experimental_type = CallQuestion::future("::core::future::Ready<f16>", None);
        let mut outside_alias = sibling.clone();
        outside_alias.source.push_str(
            "fn unrelated(_: ::std::collections::VecDeque<i64, ::std::alloc::Global>) {}\n",
        );
        let mut unmatched = gated.clone();
        let control = &mut unmatched.future.as_mut().unwrap().control_source;
        *control = control.replace(", ::std::alloc::Global", "");
        let report = oracle
            .prove_calls(&[
                gated.clone(),
                sibling.clone(),
                experimental_type.clone(),
                outside_alias.clone(),
                unmatched.clone(),
            ])
            .unwrap();
        let evidence = |question| {
            report
                .evidence
                .iter()
                .find(|item| item.question == question)
                .unwrap()
        };
        let gated = evidence(gated);
        assert_eq!(gated.answer, ProbeAnswer::Unnameable);
        let receipt = gated.future.as_ref().unwrap();
        assert!(gated.matches_future(&receipt.assertion.package_id));
        let super::FutureProof::Unnameable { primary_name, .. } = receipt.proof else {
            panic!("expected a corroborated feature gate");
        };
        let (start, end) = primary_name;
        let span = usize::try_from(start).unwrap()..usize::try_from(end).unwrap();
        assert_eq!(&gated.question.source[span], "::std::alloc::Global");
        for (question, reason) in [
            (experimental_type, "the type `f16` is unstable"),
            (outside_alias, "unstable library feature `allocator_ext`"),
            (unmatched, "not corroborated"),
        ] {
            let evidence = evidence(question);
            assert!(
                matches!(
                    &evidence.answer,
                    ProbeAnswer::Unknown { reason: observed } if observed.contains(reason)
                ),
                "{evidence:?}"
            );
            assert!(evidence.future.is_none());
        }
        assert_eq!(evidence(sibling).answer, ProbeAnswer::Yes);
    }

    #[test]
    fn future_probe_recovers_after_colliding_dependency_failure() {
        let workspace = workspace("colliding-dependency");
        let dependency = workspace.join("dep");
        let source = dependency.join("src/bin/terrane_call_probe_0.rs");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(
            dependency.join("Cargo.toml"),
            "[package]\nname = 'colliding'\nversion = '0.0.0'\nedition = '2024'\n\
             [lib]\nname = 'terrane_call_probe_0'\npath = 'src/bin/terrane_call_probe_0.rs'\n",
        )
        .unwrap();
        let manifest = workspace.join("Cargo.toml");
        let contents = fs::read_to_string(&manifest).unwrap();
        fs::write(
            manifest,
            contents.replace(
                "[dependencies]",
                "[dependencies]\ncolliding = { path = 'dep' }",
            ),
        )
        .unwrap();
        fs::write(&source, CallQuestion::future("u8", None).source).unwrap();
        assert!(
            Command::new("cargo")
                .arg(format!("+{RUSTDOC_TOOLCHAIN}"))
                .args(["generate-lockfile", "--offline"])
                .current_dir(&workspace)
                .status()
                .unwrap()
                .success()
        );

        let oracle = ProjectionOracle::new(&workspace, "unchanged", Containment::Unavailable);
        let questions = [CallQuestion::future("::core::future::Ready<u8>", None)];
        assert!(oracle.prove_calls(&questions).is_err());
        fs::write(source, "pub struct Recovered;\n").unwrap();
        assert_eq!(
            oracle.prove_calls(&questions).unwrap().evidence[0].answer,
            ProbeAnswer::Yes
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn negative_probe_requires_matching_provenance() {
        use std::os::unix::process::ExitStatusExt;

        use serde_json::json;

        let workspace = workspace("probe-provenance").canonicalize().unwrap();
        let message = |reason, name| {
            json!({
                "reason": reason, "package_id": "probe-package-id",
                "manifest_path": workspace.join("Cargo.toml"),
                "target": {
                    "name": name, "kind": ["bin"],
                    "src_path": workspace.join(format!("src/bin/{name}.rs"))
                }
            })
        };
        let mut diagnostic = message("compiler-message", "assertion");
        diagnostic["message"] = json!({
            "level": "error", "code": { "code": "E0277" },
            "spans": [{
                "file_name": "src/bin/assertion.rs", "is_primary": true,
                "byte_start": 10, "byte_end": 15
            }]
        });
        let mut control = message("compiler-artifact", "control");
        let mut assertion = super::Target::call(0);
        assertion.future = Some(super::FutureTarget {
            argument: (10, 15),
            control: 1,
        });
        let targets = std::collections::BTreeMap::from([
            ("assertion".to_owned(), assertion),
            ("control".to_owned(), super::Target::type_check(1)),
        ]);
        let classify = |diagnostic: &serde_json::Value, control: &serde_json::Value| {
            super::classify_probe_answers(
                &std::process::Output {
                    status: std::process::ExitStatus::from_raw(101 << 8),
                    stdout: format!(
                        "{diagnostic}\n{control}\n{}",
                        json!({"reason": "build-finished", "success": false})
                    )
                    .into_bytes(),
                    stderr: Vec::new(),
                },
                &workspace,
                Some("probe-package-id"),
                &targets,
                None,
            )
            .ok()
            .and_then(|answers| answers.into_iter().next())
            .map(|observed| observed.call_evidence(CallQuestion::future("String", None)))
        };
        let evidence = classify(&diagnostic, &control).unwrap();
        assert_eq!(evidence.answer, ProbeAnswer::No);
        let receipt = evidence.future.unwrap();
        assert_eq!(receipt.assertion.name, "assertion");
        assert_eq!(receipt.assertion.file, "src/bin/assertion.rs");
        assert!(matches!(
            receipt.proof,
            super::FutureProof::Rejected {
                primary_argument: (10, 15),
                well_formed,
            } if well_formed.name == "control"
        ));
        for (pointer, wrong) in [
            ("/package_id", json!("dependency-package-id")),
            ("/manifest_path", json!("/dependency/Cargo.toml")),
            ("/target/name", json!("other")),
            ("/target/kind", json!(["lib"])),
            ("/target/src_path", json!("/dependency/assertion.rs")),
            ("/message/spans/0/file_name", json!("src/assertion.rs")),
            ("/message/spans/0/is_primary", json!(false)),
            ("/message/spans/0/byte_start", json!(9)),
            ("/message/spans/0/byte_end", json!(16)),
        ] {
            let field = diagnostic.pointer_mut(pointer).unwrap();
            let original = std::mem::replace(field, wrong);
            assert!(
                classify(&diagnostic, &control).is_none_or(|evidence| {
                    evidence.answer != ProbeAnswer::No && evidence.future.is_none()
                }),
                "{pointer}"
            );
            *diagnostic.pointer_mut(pointer).unwrap() = original;
        }
        control["fresh"] = json!(true);
        assert!(classify(&diagnostic, &control).is_none());
        control["reason"] = json!("compiler-message");
        control["message"] = json!({"level": "error"});
        assert!(matches!(
            classify(&diagnostic, &control),
            Some(super::CallProbeEvidence {
                answer: ProbeAnswer::Unknown { .. },
                future: None,
                ..
            })
        ));
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn identity_change_retires_answers() {
        let workspace = workspace("retired-identity");
        let path = workspace.join("oracle.json");
        let mut first = OracleCache::new("first");
        first.bounds.insert(
            "known".to_owned(),
            ProbeEvidence {
                question: BoundQuestion {
                    rust_type: "u8".to_owned(),
                    rust_bound: "Copy".to_owned(),
                    inferred_parameters: Vec::new(),
                },
                answer: ProbeAnswer::Yes,
            },
        );
        save_cache(&path, &first).unwrap();
        assert!(load_cache(&path, "second").unwrap().bounds.is_empty());
        assert!(load_cache(&path, "first").unwrap().bounds.is_empty());
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn oracle_cache_recovers_corruption_and_resets_on_identity_change() {
        let workspace = workspace("stable-cache");
        let witness = workspace.join("src/lib.rs");
        fs::write(&witness, "pub struct Local;\npub trait Marker {}\n").unwrap();
        let question = BoundQuestion {
            rust_type: "terrane_dependency_projection::Local".to_owned(),
            rust_bound: "terrane_dependency_projection::Marker".to_owned(),
            inferred_parameters: Vec::new(),
        };
        let oracle = ProjectionOracle::new(&workspace, "first", Containment::Unavailable);
        let first = oracle
            .prove_bounds(std::slice::from_ref(&question))
            .unwrap();
        assert_eq!(first.evidence[0].answer, ProbeAnswer::No);
        let call = CallQuestion::new(
            "Local implements Marker".to_owned(),
            "fn require<T: terrane_dependency_projection::Marker>() {}\nfn main() { require::<terrane_dependency_projection::Local>(); }\n".to_owned(),
        );
        let first_call = oracle.prove_calls(std::slice::from_ref(&call)).unwrap();
        assert_eq!(first_call.evidence[0].answer, ProbeAnswer::No);
        let extra_call = CallQuestion::new(
            "byte implements Copy".to_owned(),
            "fn require<T: Copy>() {} fn main() { require::<u8>(); }".to_owned(),
        );
        let extended = oracle.prove_calls(&[extra_call, call.clone()]).unwrap();
        assert_eq!(extended.compiled_probe_count, 1);
        assert_eq!(extended.evidence[0], first_call.evidence[0]);
        assert_eq!(extended.evidence[1].answer, ProbeAnswer::Yes);
        let batch_two = BoundQuestion {
            rust_type: "String".to_owned(),
            rust_bound: "Copy".to_owned(),
            inferred_parameters: Vec::new(),
        };
        let second = oracle.prove_bounds(&[batch_two]).unwrap();
        assert_eq!(second.evidence[0].answer, ProbeAnswer::No);
        fs::write(
            &witness,
            "pub struct Local;\npub trait Marker {}\nimpl Marker for Local {}\n",
        )
        .unwrap();
        let replayed = oracle
            .prove_bounds(std::slice::from_ref(&question))
            .unwrap();
        assert_eq!(replayed.evidence, first.evidence);
        assert_eq!(replayed.compiled_probe_count, 0);
        let replayed = oracle.prove_calls(std::slice::from_ref(&call)).unwrap();
        assert_eq!(replayed.evidence, first_call.evidence);
        assert_eq!(replayed.compiled_probe_count, 0);
        fs::write(workspace.join("oracle.json"), b"not json").unwrap();
        let regenerated = oracle
            .prove_bounds(std::slice::from_ref(&question))
            .unwrap();
        assert_eq!(regenerated.evidence[0].answer, ProbeAnswer::Yes);
        assert_eq!(
            oracle
                .prove_calls(std::slice::from_ref(&call))
                .unwrap()
                .evidence[0]
                .answer,
            ProbeAnswer::Yes
        );
        fs::write(&witness, "pub struct Local;\npub trait Marker {}\n").unwrap();
        fs::write(
            workspace.join("oracle.json"),
            r#"{"identity":"first","bound_reports":"obsolete schema","call_reports":null}"#,
        )
        .unwrap();
        assert_eq!(
            oracle
                .prove_bounds(std::slice::from_ref(&question))
                .unwrap()
                .evidence[0]
                .answer,
            ProbeAnswer::No
        );
        assert_eq!(
            oracle
                .prove_calls(std::slice::from_ref(&call))
                .unwrap()
                .evidence[0]
                .answer,
            ProbeAnswer::No
        );
        fs::write(
            &witness,
            "pub struct Local;\npub trait Marker {}\nimpl Marker for Local {}\n",
        )
        .unwrap();
        let changed = ProjectionOracle::new(&workspace, "second", Containment::Unavailable);
        assert_eq!(
            changed.prove_bounds(&[question]).unwrap().evidence[0].answer,
            ProbeAnswer::Yes
        );
        assert_eq!(
            changed.prove_calls(&[call]).unwrap().evidence[0].answer,
            ProbeAnswer::Yes
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn save_cache_removes_temp_after_rename_failure_and_preserves_target() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let workspace = std::env::temp_dir().join(format!("terrane-oracle-rename-failure-{nonce}"));
        fs::create_dir(&workspace).unwrap();
        let destination = workspace.join("oracle.json");
        fs::create_dir(&destination).unwrap();
        let prior = destination.join("preserved.txt");
        fs::write(&prior, "prior target").unwrap();
        let cache = OracleCache::new("identity");
        let result = save_cache(&destination, &cache);
        assert!(result.is_err());
        assert_eq!(fs::read(&prior).unwrap(), b"prior target");
        let entries = fs::read_dir(&workspace)
            .unwrap()
            .map(Result::unwrap)
            .collect::<Vec<_>>();
        assert_eq!(
            entries
                .into_iter()
                .map(|entry| entry.path())
                .collect::<Vec<_>>(),
            [destination]
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn concurrent_batches_preserve_independent_evidence() {
        let workspace = workspace("concurrent-batches");
        let barrier = std::sync::Barrier::new(2);
        let bound = BoundQuestion {
            rust_type: "String".into(),
            rust_bound: "Copy".into(),
            inferred_parameters: Vec::new(),
        };
        let call = CallQuestion::new(
            "copyable-byte".into(),
            "fn copyable<T: Copy>() {} fn main() { copyable::<u8>(); }".into(),
        );
        std::thread::scope(|scope| {
            let bounds = scope.spawn(|| {
                barrier.wait();
                ProjectionOracle::new(&workspace, "concurrent", Containment::Unavailable)
                    .prove_bounds(std::slice::from_ref(&bound))
                    .unwrap()
            });
            let calls = scope.spawn(|| {
                barrier.wait();
                ProjectionOracle::new(&workspace, "concurrent", Containment::Unavailable)
                    .prove_calls(std::slice::from_ref(&call))
                    .unwrap()
            });
            assert_eq!(bounds.join().unwrap().evidence[0].answer, ProbeAnswer::No);
            assert_eq!(calls.join().unwrap().evidence[0].answer, ProbeAnswer::Yes);
        });
        let cache: OracleCache =
            serde_json::from_slice(&fs::read(workspace.join("oracle.json")).unwrap()).unwrap();
        assert_eq!(cache.bounds.len(), 1);
        assert_eq!(cache.calls.len(), 1);
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn later_batch_uses_positive_artifacts_and_clears_stale_bins() {
        let workspace = workspace("success-artifacts");
        let oracle = ProjectionOracle::new(&workspace, "identity", Containment::Unavailable);
        let first = oracle
            .prove_bounds(&[
                BoundQuestion {
                    rust_type: "Vec<u8>".to_owned(),
                    rust_bound: "IntoIterator<Item = u8>".to_owned(),
                    inferred_parameters: Vec::new(),
                },
                BoundQuestion {
                    rust_type: "String".to_owned(),
                    rust_bound: "Copy".to_owned(),
                    inferred_parameters: Vec::new(),
                },
            ])
            .unwrap();
        assert!(
            first
                .evidence
                .iter()
                .any(|evidence| evidence.answer == ProbeAnswer::No)
        );

        let second = oracle
            .prove_bounds(&[BoundQuestion {
                rust_type: "Vec<u16>".to_owned(),
                rust_bound: "IntoIterator<Item = u16>".to_owned(),
                inferred_parameters: Vec::new(),
            }])
            .unwrap();
        assert_eq!(second.evidence[0].answer, ProbeAnswer::Yes);
        assert!(!workspace.join("src/bin").exists());
        fs::remove_dir_all(workspace).unwrap();
    }
    #[test]
    fn bound_probe_handles_higher_ranked_associated_type_equality() {
        let workspace = workspace("higher-ranked-associated-equality");
        fs::write(
            workspace.join("src/lib.rs"),
            r"
pub struct Database;
pub struct OtherDatabase;
pub struct Connection;
pub trait Executor<'connection> {
    type Database;
}
impl<'connection, 'borrow> Executor<'connection> for &'borrow mut Connection {
    type Database = Database;
}
",
        )
        .unwrap();
        let oracle = ProjectionOracle::new(&workspace, "identity", Containment::Unavailable);
        let rust_type = "&mut terrane_dependency_projection::Connection".to_owned();
        let bound = "for<'connection> terrane_dependency_projection::Executor<'connection, Database = terrane_dependency_projection::Database>";
        let report = oracle
            .prove_bounds(&[
                BoundQuestion {
                    rust_type: rust_type.clone(),
                    rust_bound: bound.to_owned(),
                    inferred_parameters: Vec::new(),
                },
                BoundQuestion {
                    rust_type: "&'probe mut terrane_dependency_projection::Connection"
                        .to_owned(),
                    rust_bound: bound.to_owned(),
                    inferred_parameters: vec!["'probe".to_owned()],
                },
                BoundQuestion {
                    rust_type,
                    rust_bound: "for<'connection> terrane_dependency_projection::Executor<'connection, Database = terrane_dependency_projection::OtherDatabase>".to_owned(),
                    inferred_parameters: Vec::new(),
                },
                BoundQuestion {
                    rust_type: "terrane_dependency_projection::Connection".to_owned(),
                    rust_bound: "for<'connection> terrane_dependency_projection::Executor<'connection, Database = DB>".to_owned(),
                    inferred_parameters: vec!["DB".to_owned()],
                },
                BoundQuestion {
                    rust_type: "&mut terrane_dependency_projection::Connection".to_owned(),
                    rust_bound: "for<'connection> terrane_dependency_projection::Executor<'connection, Database = DB>".to_owned(),
                    inferred_parameters: vec!["DB".to_owned()],
                },
            ])
            .unwrap();
        for evidence in report
            .evidence
            .iter()
            .filter(|evidence| evidence.question.inferred_parameters == ["DB"])
        {
            assert_eq!(
                evidence.answer,
                if evidence.question.rust_type.starts_with('&') {
                    ProbeAnswer::Yes
                } else {
                    ProbeAnswer::No
                },
                "{:?}",
                evidence.question,
            );
        }

        assert_eq!(
            report
                .evidence
                .iter()
                .find(|item| item.question.inferred_parameters.is_empty()
                    && item.question.rust_bound == bound)
                .map(|item| &item.answer),
            Some(&ProbeAnswer::Yes)
        );
        assert_eq!(
            report
                .evidence
                .iter()
                .find(|item| item.question.inferred_parameters == ["'probe"])
                .map(|item| &item.answer),
            Some(&ProbeAnswer::Yes)
        );
        assert_eq!(
            report
                .evidence
                .iter()
                .find(|item| item.question.rust_bound.contains("OtherDatabase"))
                .map(|item| &item.answer),
            Some(&ProbeAnswer::No)
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn inferred_database_preserves_named_lifetime_relationships() {
        let workspace = workspace("mixed-lifetime-and-type-bounds");
        fs::write(
            workspace.join("src/lib.rs"),
            r"
pub struct Conn;
pub trait Ex<'c> { type D; }
impl<'c> Ex<'c> for &'c Conn { type D = u8; }
",
        )
        .unwrap();
        let oracle = ProjectionOracle::new(&workspace, "scope", Containment::Unavailable);
        let question = |parameters: &[&str], lifetime: &str| BoundQuestion {
            rust_type: "&'a terrane_dependency_projection::Conn".into(),
            rust_bound: format!("terrane_dependency_projection::Ex<{lifetime}, D = DB>"),
            inferred_parameters: parameters.iter().map(|p| (*p).to_owned()).collect(),
        };
        let same = question(&["'a", "DB"], "'a");
        let related = question(&["'a: 'c", "'c: 'a", "DB"], "'c");
        let independent = question(&["'a", "'c", "DB"], "'c");
        let questions = [same, related, independent];
        let report = oracle.prove_bounds(&questions).unwrap();
        let answer = |index: usize| {
            &report
                .evidence
                .iter()
                .find(|e| e.question == questions[index])
                .unwrap()
                .answer
        };
        assert_eq!(answer(0), &ProbeAnswer::Yes);
        assert_eq!(answer(1), &ProbeAnswer::Yes);
        // Inferring DB must not silently unify two unrelated caller lifetimes.
        assert!(matches!(answer(2), ProbeAnswer::Unknown { .. }));
        assert_eq!(
            oracle
                .prove_bounds(&questions)
                .unwrap()
                .compiled_probe_count,
            1
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn declared_bounds_do_not_assume_the_query() {
        let workspace = workspace("scoped-bounds");
        fs::write(
            workspace.join("src/lib.rs"),
            "pub struct NeedsCopy<T: Copy>(pub T);",
        )
        .unwrap();
        let oracle = ProjectionOracle::new(&workspace, "scope", Containment::Unavailable);
        let question = |parameter: &str| BoundQuestion {
            rust_type: "Option<&'a T>".to_owned(),
            rust_bound: "Send".to_owned(),
            inferred_parameters: vec!["'a".to_owned(), parameter.to_owned()],
        };
        let questions = [
            question("T: 'a"),
            question("T: Sync + 'a"),
            question("T: Missing + 'a"),
            BoundQuestion {
                rust_type: "terrane_dependency_projection::NeedsCopy<String>".to_owned(),
                rust_bound: "Send".to_owned(),
                inferred_parameters: Vec::new(),
            },
        ];
        let report = oracle.prove_bounds(&questions).unwrap();
        let answer = |question: &BoundQuestion| {
            &report
                .evidence
                .iter()
                .find(|e| &e.question == question)
                .unwrap()
                .answer
        };
        assert_eq!(answer(&questions[0]), &ProbeAnswer::No);
        assert_eq!(answer(&questions[1]), &ProbeAnswer::Yes);
        assert!(matches!(answer(&questions[2]), ProbeAnswer::Unknown { .. }));
        assert!(matches!(answer(&questions[3]), ProbeAnswer::Unknown { .. }));
        assert_eq!(
            oracle
                .prove_bounds(&questions)
                .unwrap()
                .compiled_probe_count,
            2
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn ambiguous_free_generic_bound_is_unknown_not_no() {
        let workspace = workspace("ambiguous-free-generic-bound");
        fs::write(
            workspace.join("src/lib.rs"),
            r"
pub struct Postgres;
pub struct Sqlite;
pub trait Encode<Database> {}
impl Encode<Postgres> for i64 {}
impl Encode<Sqlite> for i64 {}
pub trait Associated<Database> { type Value; }
impl Associated<Postgres> for i64 { type Value = i64; }
impl Associated<Sqlite> for i64 { type Value = i64; }
",
        )
        .unwrap();
        let oracle = ProjectionOracle::new(&workspace, "identity", Containment::Unavailable);
        let report = oracle
            .prove_bounds(&[
                BoundQuestion {
                    rust_type: "i64".to_owned(),
                    rust_bound: "terrane_dependency_projection::Encode<DB>".to_owned(),
                    inferred_parameters: vec!["DB".to_owned()],
                },
                BoundQuestion {
                    rust_type: "i64".to_owned(),
                    rust_bound: "terrane_dependency_projection::Associated<DB, Value = i64>"
                        .to_owned(),
                    inferred_parameters: vec!["DB".to_owned()],
                },
            ])
            .unwrap();
        assert!(
            report
                .evidence
                .iter()
                .all(|evidence| matches!(evidence.answer, ProbeAnswer::Unknown { .. }))
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn impl_probe_compiles_complete_trait_implementation_shape() {
        let workspace = workspace("impl-shape");
        let oracle = ProjectionOracle::new(&workspace, "identity", Containment::Unavailable);
        let report = oracle
            .prove_impls(&[ImplQuestion {
                label: "Display for Local".to_owned(),
                source: "struct Local;\nimpl std::fmt::Display for Local {\n    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n        formatter.write_str(\"local\")\n    }\n}\nfn main() { let _ = Local.to_string(); }\n".to_owned(),
            }])
            .unwrap();

        assert_eq!(report.compiled_probe_count, 1);
        assert_eq!(report.evidence[0].answer, ProbeAnswer::Yes);
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn call_probe_selects_representations_without_trait_heuristics() {
        let workspace = workspace("argument-representations");
        let oracle = ProjectionOracle::new(&workspace, "identity", Containment::Unavailable);
        let prelude = "trait AccessTarget {}\nstruct Shared;\nstruct Mutable;\nimpl AccessTarget for &Shared {}\nimpl AccessTarget for &mut Mutable {}\nfn invoke<T: AccessTarget>(_: T) {}\n";
        let report = oracle
            .prove_calls(&[
                CallQuestion::new(
                    "shared candidate".to_owned(),
                    format!("{prelude}fn main() {{ let value = Shared; invoke(&value); }}\n"),
                ),
                CallQuestion::new(
                    "mutable candidate".to_owned(),
                    format!(
                        "{prelude}fn main() {{ let mut value = Mutable; invoke(&mut value); }}\n"
                    ),
                ),
            ])
            .unwrap();

        assert_eq!(report.compiled_probe_count, 2);
        assert!(
            report
                .evidence
                .iter()
                .all(|evidence| evidence.answer == ProbeAnswer::Yes)
        );
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn exact_sqlx_row_accessor_call_compiles_against_resolved_dependency() {
        let workspace = workspace_with_dependencies(
            "sqlx-row-accessor",
            "sqlx = { version = \"=0.8.6\", default-features = false, features = [\"postgres\", \"runtime-tokio-rustls\"] }\n",
        );
        let oracle = ProjectionOracle::new(&workspace, "sqlx-0.8.6", Containment::Unavailable);
        let report = oracle
            .prove_calls(&[CallQuestion::new(
                "sqlx::Row::try_get::<String, _>".to_owned(),
                "use sqlx::Row as _;\nfn read_name(row: &sqlx::postgres::PgRow) -> Result<String, sqlx::Error> {\n    row.try_get::<String, _>(\"name\")\n}\nfn main() { let _ = read_name; }\n".to_owned(),
            )])
            .unwrap();

        assert_eq!(report.compiled_probe_count, 1);
        assert_eq!(report.evidence[0].answer, ProbeAnswer::Yes);
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn macro_probe_recovers_expanded_public_api() {
        let workspace = workspace("macro");
        let oracle = ProjectionOracle::new(&workspace, "identity", Containment::Unavailable);
        let bytes = oracle
            .expand_macro(
                "lib",
                "macro_rules! make_public { () => { pub struct Generated; } }\nmake_public!();\n",
            )
            .unwrap();
        let document: RustdocCrate = serde_json::from_slice(&bytes).unwrap();
        assert!(document.index.values().any(|item| {
            item.name.as_deref() == Some("Generated") && matches!(item.inner, ItemEnum::Struct(_))
        }));
        fs::remove_dir_all(workspace).unwrap();
    }
}
