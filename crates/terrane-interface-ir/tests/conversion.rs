use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use terrane_interface_ir::{
    project_rustdoc, read_artifact, read_terrane, render_terrane, write_artifact,
};

struct Fixture(PathBuf);
impl Fixture {
    fn build(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "terrane-interface-ir-{name}-{}",
            std::process::id()
        ));
        fs::create_dir(&dir).unwrap();
        let fixture = Self(dir);
        let src = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(format!("{name}.rs"));
        let result = Command::new("rustdoc")
            .args([
                "+nightly-2026-10-02",
                "--edition=2024",
                "--crate-type=lib",
                "--crate-name",
                name,
                "-Z",
                "unstable-options",
                "--output-format=json",
                "-o",
            ])
            .arg(&fixture.0)
            .arg(src)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        fixture
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn real_rustdoc_and_an_independent_terrane_surface_agree() {
    let fixture = Fixture::build("ledger");
    let doc = serde_json::from_slice(&fs::read(fixture.0.join("ledger.json")).unwrap()).unwrap();
    let projected = project_rustdoc(&doc, "ledger").unwrap();
    assert!(projected.gaps.is_empty(), "{:#?}", projected.gaps);
    let authored = read_terrane(include_str!("fixtures/ledger.trn")).unwrap();
    assert_eq!(projected.interface, authored);
    let shipped = write_artifact(&projected.interface).unwrap();
    let restored = read_artifact(&shipped).unwrap();
    assert_eq!(restored, authored);
    assert_eq!(
        read_terrane(&render_terrane(&restored).unwrap()).unwrap(),
        authored
    );
}

#[test]
fn native_gaps_require_explicit_consent_for_partial_cli_output() {
    let fixture = Fixture::build("partial");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_terrane-interface-ir"));
    cmd.arg("from-rustdoc")
        .arg(fixture.0.join("partial.json"))
        .arg("partial");
    let rejected = cmd.output().unwrap();
    assert!(!rejected.status.success());
    assert!(rejected.stdout.is_empty());
    let strict_report = std::str::from_utf8(&rejected.stderr).unwrap();
    let partial = cmd.arg("--allow-gaps").output().unwrap();
    assert!(partial.status.success());
    let accepted = read_artifact(std::str::from_utf8(&partial.stdout).unwrap()).unwrap();
    assert!(
        accepted.namespaces["partial"]
            .declarations
            .contains_key("available")
    );
    assert!(
        !accepted.namespaces["partial"]
            .declarations
            .contains_key("pointer_address")
    );
    let report = std::str::from_utf8(&partial.stderr).unwrap();
    assert!(
        report.starts_with('-')
            && report.contains("/partial/pointer_address")
            && report.contains("reason:"),
        "{report}"
    );
    assert_eq!(
        strict_report.strip_prefix(report),
        Some("# surface is partial; no interface written\n")
    );
}

#[test]
fn unknown_wire_contracts_are_not_silently_accepted() {
    assert!(read_artifact("format: terrane-interface/3\nnamespaces: {}\n").is_err());
    assert!(read_artifact("format: terrane-interface/2\nnamespaces: {}\nrequired-capabilities: [region-checking]\n").is_err());
    assert!(
        read_artifact(r#"{"format":"terrane-interface/1","interface":{"namespaces":{}}}"#).is_err()
    );
}

#[test]
fn handwritten_source_bodies_survive_both_codecs() {
    let ir = read_artifact(include_str!("fixtures/source-bodies.ir.yaml")).unwrap();
    let text = render_terrane(&ir).unwrap();
    assert!(text.contains("        return 40 + 2\n"), "{text}");
    assert!(
        text.contains("    answer int = Answer::value;\n    print; answer\n"),
        "{text}"
    );
    let recovered = read_terrane(&text).unwrap();
    assert_eq!(ir, recovered);
    assert_eq!(
        read_artifact(&write_artifact(&recovered).unwrap()).unwrap(),
        ir
    );
}
