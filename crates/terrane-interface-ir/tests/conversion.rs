mod support;
use std::{fs, path::Path, process::Command};
use support::Fixture;
use terrane_interface_ir::{
    project_rustdoc, read_artifact, read_terrane, render_terrane, write_artifact,
};

impl Fixture {
    fn build(name: &str) -> Self {
        Self::with_dependencies(
            name,
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(format!("{name}.rs")),
            &[],
        )
    }
}

#[test]
fn deeply_nested_native_items_do_not_hide_projectable_siblings() {
    let fixture = Fixture::build("deep");
    let input = fixture.0.join("deep.json");
    let ordinary = serde_json::from_slice::<rustdoc_types::Crate>(&fs::read(&input).unwrap());
    assert!(
        ordinary.is_err_and(|err| err.to_string().contains("recursion limit exceeded")),
        "the control must actually exceed the default Rustdoc decoder depth"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_terrane-interface-ir"))
        .arg("from-rustdoc")
        .arg(input)
        .args(["witness", "--allow-gaps"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let ir = read_artifact(std::str::from_utf8(&output.stdout).unwrap()).unwrap();
    let terrane_interface_ir::Kind::Class(owner) =
        &ir.namespaces["witness"].declarations["CopyProbe"].kind
    else {
        panic!("expected opaque CopyProbe owner")
    };
    assert_eq!(
        owner.methods["value"].function.result,
        Some(terrane_interface_ir::Type::Named("int64".into()))
    );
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
fn external_glob_requires_its_defining_document() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/surfaces/bindings/external_glob");
    let fixture = Fixture::with_dependencies(
        "facade",
        &path.join("lib.rs"),
        &[path.join("deps/api_owner.rs")],
    );
    let root = fixture.0.join("facade.json");
    let doc: rustdoc_types::Crate = serde_json::from_slice(&fs::read(&root).unwrap()).unwrap();
    let id = doc
        .external_crates
        .iter()
        .find(|(_, dep)| dep.name == "api_owner")
        .unwrap()
        .0;
    let mut command = Command::new(env!("CARGO_BIN_EXE_terrane-interface-ir"));
    command.arg("from-rustdoc").arg(root).arg("surface");
    let missing = command.output().unwrap();
    assert!(!missing.status.success());
    assert!(missing.stdout.is_empty());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("api_owner::classes"));
    command
        .arg("--dependency")
        .arg(id.to_string())
        .arg(fixture.0.join("api_owner.json"))
        .arg("-");
    let complete = command.output().unwrap();
    assert!(
        complete.status.success(),
        "{}",
        String::from_utf8_lossy(&complete.stderr)
    );
    assert_eq!(
        read_artifact(std::str::from_utf8(&complete.stdout).unwrap()).unwrap(),
        read_terrane(&fs::read_to_string(path.join("expected.trn")).unwrap()).unwrap()
    );
    let duplicate = command
        .arg("--dependency")
        .arg(id.to_string())
        .arg(fixture.0.join("api_owner.json"))
        .arg("-")
        .output()
        .unwrap();
    assert!(!duplicate.status.success());
    assert!(duplicate.stdout.is_empty());
}

#[test]
fn supplying_a_document_does_not_make_a_dependency_public() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/surfaces/generics/foreign_named_bound");
    let fixture = Fixture::with_dependencies(
        "facade",
        &path.join("lib.rs"),
        &[path.join("deps/terrane_render_witness.rs")],
    );
    let root = fixture.0.join("facade.json");
    let doc: rustdoc_types::Crate = serde_json::from_slice(&fs::read(&root).unwrap()).unwrap();
    let id = doc
        .external_crates
        .iter()
        .find(|(_, dep)| dep.name == "terrane_render_witness")
        .unwrap()
        .0;
    let project = |visibility: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_terrane-interface-ir"))
            .arg("from-rustdoc")
            .arg(&root)
            .args(["surface", "--allow-gaps", "--dependency"])
            .arg(id.to_string())
            .arg(fixture.0.join("terrane_render_witness.json"))
            .arg(visibility)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        read_artifact(std::str::from_utf8(&output.stdout).unwrap()).unwrap()
    };
    let hidden = project("-");
    assert!(
        !hidden.namespaces["surface"]
            .declarations
            .contains_key("render_many")
    );
    assert!(hidden.namespaces["surface"].imports.is_empty());
    assert_eq!(
        project("/deps/terrane-render-witness"),
        read_terrane(&fs::read_to_string(path.join("expected.trn")).unwrap()).unwrap()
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
    let authored = read_terrane(
        "namespace partial\npublic function rows list of (list of int64); values list of (list of int64)\n",
    )
    .unwrap();
    let declarations = &accepted.namespaces["partial"].declarations;
    assert_eq!(
        declarations.get("rows"),
        authored.namespaces["partial"].declarations.get("rows"),
    );
    assert!(!declarations.contains_key("Rows"));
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
