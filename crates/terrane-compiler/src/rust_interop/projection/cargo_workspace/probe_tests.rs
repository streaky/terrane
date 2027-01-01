use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Barrier;

use super::{containment, probe_build, proof_key, proof_slot, resolved_dependency_metadata};
use crate::rust_interop::projection::cache_identity::{
    native_input_identity, proof_graph_identity, selected_target, stable_rustc_verbose,
};
use crate::rust_interop::{BoundQuestion, CallQuestion, ProbeAnswer, ProjectionOracle};
use crate::shared_cache::{Maintenance, maintain};
use terrane_rust_analysis::Containment;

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
    let target = selected_target(workspace, &rustc).unwrap();
    native_input_identity(workspace, &local.identity, &target, &rustc).unwrap()
}

fn oracle(workspace: &Path, policy: Containment) -> ProjectionOracle<'_> {
    let inputs = native_inputs(workspace);
    ProjectionOracle::new(
        workspace,
        proof_graph_identity(&inputs, policy, &[]),
        policy,
    )
    .with_build_lease(inputs, probe_build)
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
    probe_build(&native_inputs(workspace), policy)
        .unwrap()
        .unwrap()
        .1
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
    let policy = containment();
    let contending = |workspace| {
        let inputs = native_inputs(workspace);
        ProjectionOracle::new(
            workspace,
            proof_graph_identity(&inputs, policy, &[]),
            policy,
        )
        .with_build_lease(inputs, collect_during_check)
        .with_proof_lease(proof_slot)
    };
    let first = contending(&a);
    let second = contending(&b);
    std::thread::scope(|scope| {
        let left =
            scope.spawn(|| crate::with_compilation_cache(|| first.prove_bounds(&[copy("bool")])));
        let right = scope.spawn(|| {
            crate::with_compilation_cache(|| second.prove_bounds(&[copy("witness::Value")]))
        });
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

fn collect_during_check(
    graph: &str,
    policy: Containment,
) -> std::io::Result<Option<(fs::File, PathBuf)>> {
    static BOTH: Barrier = Barrier::new(2);
    let lease = probe_build(graph, policy);
    let collected = BOTH
        .wait()
        .is_leader()
        .then(|| maintain(Maintenance::Clean));
    BOTH.wait();
    if let Some(report) = collected {
        let report = report.unwrap();
        assert_eq!(report.busy, 4);
        assert_eq!(report.usage["proofs"].0, 2);
        assert_eq!(report.usage["native"].0, 2);
        assert_eq!(report.removed, 0);
    }
    lease
}
