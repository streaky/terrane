use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Barrier, Mutex};

use super::{containment, proof_key, proof_slot, resolved_dependency_metadata};
use crate::rust_interop::projection::cache_identity::{
    native_input_identity, proof_graph_identity, selected_target, stable_rustc_verbose,
};
use crate::rust_interop::{BoundQuestion, CallQuestion, ProbeAnswer, ProjectionOracle};
use crate::shared_cache::overlap::Placement;
use crate::shared_cache::{Maintenance, maintain};
use terrane_rust_analysis::Containment;
use terrane_rust_analysis::ProbeBuildLease;

// Two generated roots with identical Cargo inputs and one shared, editable dependency.
fn pair() -> [PathBuf; 2] {
    let home = std::env::home_dir().unwrap();
    let witness = home.join("witness");
    fs::create_dir_all(witness.join("src")).unwrap();
    fs::write(
        witness.join("Cargo.toml"),
        "[package]\nname='witness'\nversion='1.0.0'\nedition='2024'\n[features]\ncopy=[]\n",
    )
    .unwrap();
    fs::write(
        witness.join("src/lib.rs"),
        "#[cfg_attr(feature=\"copy\", derive(Clone, Copy))] pub struct Value;",
    )
    .unwrap();
    ["a", "b"].map(|name| {
        let workspace = home.join(name);
        fs::create_dir_all(workspace.join("src")).unwrap();
        fs::write(workspace.join("src/lib.rs"), "").unwrap();
        manifest(&workspace, "");
        assert!(
            std::process::Command::new("cargo")
                .current_dir(&workspace)
                .args(["generate-lockfile", "--offline"])
                .status()
                .unwrap()
                .success()
        );
        workspace
    })
}

fn manifest(workspace: &Path, features: &str) {
    fs::write(workspace.join("Cargo.toml"), format!(
        "[package]\nname='terrane_dependency_projection'\nversion='0.0.0'\nedition='2024'\n[dependencies.witness]\npath='../witness'\nfeatures=[{features}]\n[workspace]\n"
    )).unwrap();
}

fn native_inputs(workspace: &Path) -> String {
    let graph = resolved_dependency_metadata(workspace).unwrap();
    let local = crate::cache_identity::local_rust_inputs_from_metadata(workspace, &graph).unwrap();
    let rustc = stable_rustc_verbose().unwrap();
    let target = selected_target(&local.configuration, &rustc).unwrap();
    native_input_identity(workspace, &local.identity, &target, &rustc).unwrap()
}

fn oracle(workspace: &Path, policy: Containment) -> ProjectionOracle<'_> {
    let inputs = native_inputs(workspace);
    ProjectionOracle::new(
        workspace,
        proof_graph_identity(&inputs, policy, &[]),
        policy,
    )
    .with_build_lease(inputs, &Placement::Exact)
    .with_proof_lease(proof_slot)
}

fn copy(ty: &str) -> BoundQuestion {
    BoundQuestion {
        rust_type: ty.to_owned(),
        rust_bound: "Copy".to_owned(),
        inferred_parameters: Vec::new(),
    }
}

fn build_path(workspace: &Path, policy: Containment) -> PathBuf {
    Placement::Exact
        .acquire(&native_inputs(workspace), policy)
        .unwrap()
        .unwrap()
        .directory
}

fn check_clean(directory: &Path) {
    for entry in fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        assert_ne!(name, "terrane_dependency_projection", "{:?}", entry.path());
        if name == "incremental" {
            assert!(fs::read_dir(entry.path()).unwrap().next().is_none());
        } else if entry.file_type().unwrap().is_dir() {
            check_clean(&entry.path());
        }
    }
}

fn metadata(directory: &Path) -> Option<fs::Metadata> {
    for entry in fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with("libwitness")
            && entry.path().extension().is_some_and(|ext| ext == "rmeta")
        {
            return Some(entry.metadata().unwrap());
        }
        if entry.file_type().unwrap().is_dir()
            && let Some(found) = metadata(&entry.path())
        {
            return Some(found);
        }
    }
    None
}

fn clean_except_proofs(workspace: &Path) {
    let _proof = crate::shared_cache::read(
        crate::shared_cache::Kind::Proof,
        &proof_key(workspace, "oracle.json").unwrap(),
    )
    .unwrap();
    maintain(Maintenance::Clean).unwrap();
}

#[test]
fn probe_reuse() {
    use std::os::unix::fs::MetadataExt as _;
    if crate::private_cache::run() {
        return;
    }
    let [a, b] = pair();
    let policy = containment();
    crate::with_compilation_cache(|| {
        let first = oracle(&a, policy);
        let second = oracle(&b, policy);
        let batch = (0..32)
            .map(|i| {
                copy(&format!(
                    "({}, [u8; {i}])",
                    if i % 2 == 0 { "bool" } else { "witness::Value" }
                ))
            })
            .collect::<Vec<_>>();
        let report = first.prove_bounds(&batch).unwrap();
        assert_eq!(report.compiled_probe_count, batch.len());
        for evidence in report.evidence {
            assert_eq!(
                evidence.answer,
                if evidence.question.rust_type.contains("bool") {
                    ProbeAnswer::Yes
                } else {
                    ProbeAnswer::No
                }
            );
        }
        let directory = build_path(&a, policy);
        assert_eq!(build_path(&b, policy), directory);
        check_clean(&directory);
        let before = metadata(&directory).unwrap();
        let question = [copy("witness::Value")];
        assert_eq!(
            second.prove_bounds(&question).unwrap().evidence[0].answer,
            ProbeAnswer::No
        );
        let after = metadata(&directory).unwrap();
        assert_eq!(
            (before.ino(), before.modified().unwrap()),
            (after.ino(), after.modified().unwrap())
        );
        assert_eq!(
            second.prove_bounds(&question).unwrap().compiled_probe_count,
            0
        );
        assert!(!b.join("src/bin").exists());
        check_clean(&directory);
        check_interrupted_batch(&b, &second, &directory);

        manifest(&b, "'copy'");
        let changed = oracle(&b, policy);
        assert_ne!(build_path(&b, policy), directory);
        assert_eq!(
            changed.prove_bounds(&question).unwrap().evidence[0].answer,
            ProbeAnswer::Yes
        );
        manifest(&b, "");
        assert_eq!(
            oracle(&b, policy).prove_bounds(&question).unwrap().evidence[0].answer,
            ProbeAnswer::No
        );

        let library = a.parent().unwrap().join("witness/src/lib.rs");
        fs::write(&library, "compile_error!(\"bad producer\");").unwrap();
        assert!(oracle(&b, policy).prove_bounds(&question).is_err());
        assert!(!b.join("src/bin").exists());
        check_clean(&build_path(&b, policy));
        fs::write(&library, "#[derive(Clone, Copy)] pub struct Value;").unwrap();
        let repaired = oracle(&b, policy);
        assert_ne!(build_path(&b, policy), directory);
        assert_eq!(
            repaired.prove_bounds(&question).unwrap().evidence[0].answer,
            ProbeAnswer::Yes
        );
        // Keep just this workspace's answers. Neither its compiled native
        // inputs nor the other workspace's independent slot is pinned.
        clean_except_proofs(&b);
        assert_eq!(
            repaired
                .prove_bounds(&question)
                .unwrap()
                .compiled_probe_count,
            0
        );
        assert_eq!(
            maintain(Maintenance::Info).unwrap().usage.get("native"),
            None
        );
        assert_eq!(
            repaired
                .prove_bounds(&[copy("[witness::Value; 2]")])
                .unwrap()
                .evidence[0]
                .answer,
            ProbeAnswer::Yes
        );
    });
}

fn check_interrupted_batch(workspace: &Path, oracle: &ProjectionOracle<'_>, directory: &Path) {
    // An aborted batch can leave stale files even outside the next batch's range.
    let interrupted = directory.join("debug/build/terrane_dependency_projection/old/fingerprint");
    fs::create_dir_all(&interrupted).unwrap();
    fs::write(interrupted.join("output-bin-terrane_probe_999"), "stale").unwrap();
    fs::create_dir_all(workspace.join("src/bin")).unwrap();
    fs::write(
        workspace.join("src/bin/terrane_probe_999.rs"),
        "compile_error!(\"stale\");",
    )
    .unwrap();
    let call = [CallQuestion::new(
        "use".to_owned(),
        "fn main() { let _ = witness::Value; }".to_owned(),
    )];
    assert_eq!(
        oracle.prove_calls(&call).unwrap().evidence[0].answer,
        ProbeAnswer::Yes
    );
    check_clean(directory);
    assert!(!workspace.join("src/bin").exists());
}

#[test]
fn probe_inputs() {
    if crate::private_cache::run() {
        return;
    }
    let [a, b] = pair();
    let policy = Containment::Unavailable;
    crate::with_compilation_cache(|| {
        let first = oracle(&a, policy);
        let question = [copy("bool")];
        assert_eq!(
            first.prove_bounds(&question).unwrap().evidence[0].answer,
            ProbeAnswer::Yes
        );
        let host = build_path(&a, policy);
        assert_ne!(host, build_path(&a, Containment::Enforced));

        let rustc = stable_rustc_verbose().unwrap();
        let triple = rustc
            .lines()
            .find_map(|line| line.strip_prefix("host: "))
            .unwrap();
        terrane_rust_analysis::with_cargo_target(triple, || {
            let cross = oracle(&b, policy);
            let proof = cross.prove_bounds(&[copy("witness::Value")]).unwrap();
            assert_eq!(proof.evidence[0].answer, ProbeAnswer::No);
            let target = build_path(&b, policy);
            if std::env::var("CARGO_BUILD_TARGET").as_deref() != Ok(triple) {
                assert_ne!(host, target);
            }
            assert!(target.join(triple).is_dir());
            check_clean(&target);
        });

        fs::create_dir_all(b.join(".cargo")).unwrap();
        fs::write(
            b.join(".cargo/config.toml"),
            "[build]\nrustflags=['--cfg', 'feature=\"copy\"']\n",
        )
        .unwrap();
        let configured = oracle(&b, policy);
        assert_ne!(host, build_path(&b, policy));
        assert_eq!(
            configured
                .prove_bounds(&[copy("witness::Value")])
                .unwrap()
                .evidence[0]
                .answer,
            ProbeAnswer::Yes
        );
    });
}

#[test]
fn probe_contention() {
    if crate::private_cache::run() {
        return;
    }
    let [a, b] = pair();
    race(
        (&a, &Placement::Exact, "bool"),
        (&b, &Placement::Exact, "witness::Value"),
    );
}

#[test]
fn overlap_inputs() {
    if crate::private_cache::run() {
        return;
    }
    let home = std::env::home_dir().unwrap();
    let compiler = stable_rustc_verbose().unwrap();
    let workspace = |name: &str, deps: &str| {
        let root = home.join(name);
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), "").unwrap();
        fs::write(root.join("Cargo.toml"), format!(
            "[package]\nname='terrane_dependency_projection'\nversion='0.0.0'\nedition='2024'\n[dependencies]\n{deps}\n[workspace]\n"
        )).unwrap();
        super::fetch_offline(&root, &root).unwrap();
        root
    };
    let a = workspace("a", "bytes='=1.12.1'");
    let b = workspace(
        "b",
        "other={package='bytes',version='=1.12.1'}\nitoa='=1.0.18'",
    );
    let c = workspace("c", "bytes={version='=1.12.1', default-features=false}");
    let config = crate::cache_identity::cargo_configuration(&a).unwrap();
    let host = selected_target(&config, &compiler).unwrap();
    let placement = |root: &Path, target: &str, rustc: &str, config: &[u8]| {
        let metadata = resolved_dependency_metadata(root).unwrap();
        let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
        Placement::registry(&metadata, &lock, config, target, rustc).unwrap()
    };
    let first = placement(&a, &host, &compiler, &config);
    let other = placement(&b, &host, &compiler, &config);
    crate::with_compilation_cache(|| {
        let path =
            |policy: &Placement, tier| policy.acquire("exact", tier).unwrap().unwrap().directory;
        let lane = |policy: &Placement| path(policy, Containment::Unavailable);
        let shared = lane(&first);
        assert_eq!(shared, lane(&other));
        assert_ne!(shared, path(&other, Containment::Enforced));
        assert_ne!(shared, lane(&placement(&c, &host, &compiler, &config)));
        assert_ne!(
            shared,
            lane(&placement(&b, "wasm32-unknown-unknown", &compiler, &config))
        );
        assert_ne!(
            shared,
            lane(&placement(&b, &host, "different rustc", &config))
        );
        assert_ne!(
            shared,
            lane(&placement(&b, &host, &compiler, br#"{"build":{"jobs":1}}"#))
        );
        maintain(Maintenance::Clean).unwrap();
    });
    race((&a, &first, "bool"), (&b, &other, "other::Bytes"));
}

fn mixed_plan(root: &Path, features: &str) -> Placement {
    manifest(root, features);
    let path = root.join("Cargo.toml");
    let contents = fs::read_to_string(&path).unwrap();
    fs::write(
        path,
        format!("{contents}\n[dependencies.bytes]\nversion='=1.12.1'\n"),
    )
    .unwrap();
    super::fetch_offline(root, root).unwrap();
    let graph = resolved_dependency_metadata(root).unwrap();
    let rustc = stable_rustc_verbose().unwrap();
    let config = crate::cache_identity::cargo_configuration(root).unwrap();
    Placement::Mixed(
        crate::shared_cache::overlap::Mixed::new(
            &graph,
            &fs::read_to_string(root.join("Cargo.lock")).unwrap(),
            &config,
            &selected_target(&config, &rustc).unwrap(),
            &rustc,
            &native_inputs(root),
            false,
        )
        .unwrap(),
    )
}

#[test]
fn closed_bounds() {
    if crate::private_cache::run() || containment() != Containment::Enforced {
        return;
    }
    let [a, b] = pair();
    // An input outside the package changes what the build script produces
    // without changing the graph, compiler environment or assertion.
    let home = a.parent().unwrap();
    let switch = home.join("switch");
    fs::write(&switch, "no").unwrap();
    fs::write(
        home.join("witness/build.rs"),
        r#"fn main() {
        println!("cargo:rerun-if-changed=../switch");
        println!("cargo:rustc-check-cfg=cfg(script_copy)");
        if std::fs::read_to_string("../switch").unwrap() == "yes" {
            println!("cargo:rustc-cfg=script_copy");
        }
    }"#,
    )
    .unwrap();
    fs::write(
        home.join("witness/src/lib.rs"),
        "#[cfg_attr(script_copy, derive(Clone, Copy))] pub struct Value;",
    )
    .unwrap();
    let left = mixed_plan(&a, "");
    let right = mixed_plan(&b, "");
    let inputs = native_inputs(&a);
    assert_eq!(inputs, native_inputs(&b));
    let policy = Containment::Enforced;
    let first = oracle(&a, policy).with_build_lease(&inputs, &left);
    let second = oracle(&b, policy).with_build_lease(&inputs, &right);
    let questions = [
        copy("bool"),
        copy("witness::Value"),
        copy("witness :: Value"),
        copy("witness::Missing"),
    ];
    let forget = |workspace| {
        let (_lock, path) = proof_slot(workspace, "oracle.json").unwrap().unwrap();
        fs::remove_file(path.join("oracle.json")).unwrap();
    };
    crate::with_compilation_cache(|| {
        let fresh = first.prove_bounds(&questions).unwrap();
        assert_eq!(fresh.compiled_probe_count, 3);
        let warm = second.prove_bounds(&questions).unwrap();
        assert_eq!(warm.compiled_probe_count, 1);
        for item in warm.evidence {
            match item.question.rust_type.as_str() {
                "bool" => assert_eq!(item.answer, ProbeAnswer::Yes),
                "witness::Missing" => assert!(matches!(item.answer, ProbeAnswer::Unknown { .. })),
                _ => assert_eq!(item.answer, ProbeAnswer::No),
            }
        }
        assert_eq!(
            second
                .prove_bounds(&questions)
                .unwrap()
                .compiled_probe_count,
            1
        );
        forget(&b);
        let validated = second.prove_bounds(&questions[..3]).unwrap();
        assert_eq!(validated.compiled_probe_count, 0);
        assert_eq!(
            validated.evidence,
            first.prove_bounds(&questions[..3]).unwrap().evidence
        );
        forget(&a);
        forget(&b);
        let slot = fs::read_dir(home.join("cache/terrane-v1/proofs"))
            .unwrap()
            .map(|entry| entry.unwrap().path().join("bounds.json"))
            .find(|path| path.is_file())
            .unwrap();
        fs::write(slot, "{partial").unwrap();
        let prove = |oracle: &ProjectionOracle<'_>| {
            crate::with_compilation_cache(|| oracle.prove_bounds(&questions[..3]).unwrap())
        };
        std::thread::scope(|scope| {
            let other = scope.spawn(|| prove(&first));
            let right = prove(&second);
            let left = other.join().unwrap();
            assert_eq!(left.compiled_probe_count + right.compiled_probe_count, 2);
            assert_eq!(left.evidence, validated.evidence);
            assert_eq!(right.evidence, validated.evidence);
        });
        forget(&b);
        fs::write(&switch, "yes").unwrap();
        assert_eq!(inputs, native_inputs(&b));
        let changed = second.prove_bounds(&questions[1..2]).unwrap();
        assert_eq!(changed.compiled_probe_count, 1);
        assert_eq!(changed.evidence[0].answer, ProbeAnswer::Yes);
        forget(&b);
        fs::remove_file(switch).unwrap();
        assert!(second.prove_bounds(&questions[1..2]).is_err());
        assert!(!b.join("src/bin").exists());
    });
}

#[test]
fn bound_lane_handoff() {
    // Release the primary as soon as we have the overflow lane. A second
    // acquisition would pick the primary again. No sleep or second job needed.
    #[derive(Debug)]
    struct Handoff(Mutex<Option<terrane_rust_analysis::CargoBuild>>);
    impl ProbeBuildLease for Handoff {
        fn shared_bounds(
            &self,
            graph: &str,
            role: &str,
        ) -> Option<Box<dyn terrane_rust_analysis::BoundStore>> {
            super::bounds::lease(graph, role)
        }

        fn acquire(
            &self,
            graph: &str,
            policy: Containment,
        ) -> std::io::Result<Option<terrane_rust_analysis::CargoBuild>> {
            let lane = Placement::Exact.acquire(graph, policy)?;
            if let Some(primary) = self.0.lock().unwrap().take() {
                assert_ne!(lane.as_ref().unwrap().directory, primary.directory);
            }
            Ok(lane)
        }
    }
    if crate::private_cache::run() || containment() != Containment::Enforced {
        return;
    }
    let [a, b] = pair();
    let witness = a.parent().unwrap().join("witness");
    fs::write(witness.join("build.rs"), "fn main() {}").unwrap();
    fs::write(
        witness.join("src/lib.rs"),
        r#"pub struct Value; pub const LANE: &str = env!("OUT_DIR");"#,
    )
    .unwrap();
    let inputs = native_inputs(&a);
    assert_eq!(inputs, native_inputs(&b));
    let policy = Containment::Enforced;
    let handoff = Handoff(Mutex::new(None));
    let questions = [copy("bool"), copy("witness::Value")];
    crate::with_compilation_cache(|| {
        let first = oracle(&a, policy).with_build_lease(&inputs, &handoff);
        let saved = first.prove_bounds(&questions[1..]).unwrap();
        assert_eq!(saved.evidence[0].answer, ProbeAnswer::No);
        *handoff.0.lock().unwrap() = Placement::Exact.acquire(&inputs, policy).unwrap();
        let second = oracle(&b, policy).with_build_lease(&inputs, &handoff);
        let report = second.prove_bounds(&questions).unwrap();
        assert!(handoff.0.lock().unwrap().is_none());
        assert_eq!(report.compiled_probe_count, 2);
        assert_eq!(report.evidence[0].answer, ProbeAnswer::Yes);
        assert_eq!(report.evidence[1], saved.evidence[0]);
    });
}

#[test]
fn mixed_leases() {
    if crate::private_cache::run() || containment() != Containment::Enforced {
        return;
    }
    let [a, b] = pair();
    let witness = a.parent().unwrap().join("witness");
    fs::write(
        witness.join("build.rs"),
        r#"fn main() {
        println!("cargo:rustc-check-cfg=cfg(script_copy)");
        if std::env::var_os("CARGO_FEATURE_COPY").is_some() {
            println!("cargo:rustc-cfg=script_copy");
        }
    }"#,
    )
    .unwrap();
    fs::write(
        witness.join("src/lib.rs"),
        "#[cfg_attr(script_copy, derive(Clone, Copy))] pub struct Value;",
    )
    .unwrap();
    let first = mixed_plan(&a, "'copy'");
    let second = mixed_plan(&b, "");
    let policy = Containment::Enforced;
    race(
        (&a, &first, "witness::Value"),
        (&b, &second, "witness::Value"),
    );
    crate::with_compilation_cache(|| {
        let inputs = native_inputs(&b);
        let oracle = oracle(&b, policy).with_build_lease(&inputs, &second);
        let directory = second.acquire(&inputs, policy).unwrap().unwrap().directory;
        check_interrupted_batch(&b, &oracle, &directory);
        let cache = crate::shared_cache::location()
            .unwrap()
            .join("terrane-v1/native");
        let shared = fs::read_dir(&cache)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.join("inputs.json").is_file())
            .unwrap();
        fs::write(shared.join("inputs.json"), "{truncated").unwrap();
        let answer = oracle.prove_bounds(&[copy("witness::Value")]).unwrap();
        assert_eq!(answer.evidence[0].answer, ProbeAnswer::No);
        assert_eq!(
            fs::read_to_string(shared.join("inputs.json")).unwrap(),
            "{truncated"
        );
        maintain(Maintenance::Clean).unwrap();
        assert!(!shared.exists());
        assert_eq!(
            oracle
                .prove_bounds(&[copy("witness::Value")])
                .unwrap()
                .evidence[0]
                .answer,
            ProbeAnswer::No
        );
    });
}

fn race(a: (&Path, &Placement, &str), b: (&Path, &Placement, &str)) {
    let policy = containment();
    let prove = |(workspace, placement, ty): (&Path, &Placement, &str)| {
        let inputs = native_inputs(workspace);
        // Race the real leases, not the number of available Cargo jobs. Both
        // lanes must be held during collection even on a one-job test run.
        let lane = ReservedLane(Mutex::new(placement.acquire(&inputs, policy).unwrap()));
        ProjectionOracle::new(
            workspace,
            proof_graph_identity(&inputs, policy, &[]),
            policy,
        )
        .with_build_lease(inputs, &lane)
        .with_proof_lease(if matches!(placement, Placement::Mixed(_)) {
            collect_during_check::<4>
        } else {
            collect_during_check::<2>
        })
        .prove_bounds(&[copy(ty)])
    };
    std::thread::scope(|scope| {
        let left = scope.spawn(|| crate::with_compilation_cache(|| prove(a)));
        let right = scope.spawn(|| crate::with_compilation_cache(|| prove(b)));
        assert_eq!(
            left.join().unwrap().unwrap().evidence[0].answer,
            ProbeAnswer::Yes
        );
        assert_eq!(
            right.join().unwrap().unwrap().evidence[0].answer,
            ProbeAnswer::No
        );
    });
    let collected = maintain(Maintenance::Clean).unwrap();
    assert_eq!(collected.busy, 0);
    assert_eq!(collected.usage["proofs"].0, 0);
    assert_eq!(collected.usage["native"].0, 0);
}

#[derive(Debug)]
struct ReservedLane(Mutex<Option<terrane_rust_analysis::CargoBuild>>);

impl ProbeBuildLease for ReservedLane {
    fn acquire(
        &self,
        _graph: &str,
        _policy: Containment,
    ) -> std::io::Result<Option<terrane_rust_analysis::CargoBuild>> {
        Ok(self.0.lock().unwrap().take())
    }
}

fn collect_during_check<const NATIVE: u64>(
    workspace: &Path,
    filename: &str,
) -> std::io::Result<Option<(fs::File, PathBuf)>> {
    static BOTH: Barrier = Barrier::new(2);
    let lease = proof_slot(workspace, filename);
    let collected = BOTH
        .wait()
        .is_leader()
        .then(|| maintain(Maintenance::Clean));
    BOTH.wait();
    if let Some(report) = collected {
        let report = report.unwrap();
        assert_eq!(report.busy, 2 + NATIVE);
        assert_eq!(report.usage["proofs"].0, 2);
        assert_eq!(report.usage["native"].0, NATIVE);
        assert_eq!(report.removed, 0);
    }
    lease
}
