mod support;
use std::{fs, path::Path, process::Command};
use support::Fixture;
use terrane_interface_ir::{
    Gap, Kind, Type, project_rustdoc, read_artifact, read_terrane, render_terrane, write_artifact,
    write_gap_report,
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
fn trait_impl_gaps_identify_omitted_owners_and_applications() {
    let fixture = Fixture::build("impl_gaps");
    let doc = serde_json::from_slice(&fs::read(fixture.0.join("impl_gaps.json")).unwrap()).unwrap();
    let projection = project_rustdoc(&doc, "impl_gaps").unwrap();
    let declarations = &projection.interface.namespaces["impl_gaps"].declarations;
    assert!(declarations.contains_key("Marker"));
    assert!(declarations.contains_key("Applied"));
    assert!(!declarations.contains_key("Defaulted"));
    let gaps: Vec<_> = projection
        .gaps
        .iter()
        .map(|gap| (gap.path.as_str(), gap.reason.as_str()))
        .collect();
    assert_eq!(
        gaps,
        [
            (
                "/impl_gaps/Applied",
                "trait implementation of `impl_gaps::Applied<bool>` on owner `bool` is not represented",
            ),
            (
                "/impl_gaps/Applied",
                "trait implementation of `impl_gaps::Applied<i64>` on owner `bool` is not represented",
            ),
            (
                "/impl_gaps/Defaulted",
                "default or synthetic Rust generic `T`"
            ),
            (
                "/impl_gaps/Marker",
                "trait implementation on owner `bool` is not represented",
            ),
            (
                "/impl_gaps/Marker",
                "trait implementation on owner `impl_gaps::Defaulted<bool>` is not represented",
            ),
        ]
    );
}

const DEPTH_ERROR: &str = "YAML depth limit of 128 exceeded";

#[test]
fn yaml_depth_overflow_is_a_cli_gap_at_the_declaration_boundary() {
    let fixture = Fixture::build("depth");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_terrane-interface-ir"));
    cmd.arg("from-rustdoc")
        .arg(fixture.0.join("depth.json"))
        .arg("depth");

    let strict = cmd.output().unwrap();
    let partial = cmd.arg("--allow-gaps").output().unwrap();
    assert!(
        partial.status.success(),
        "{}",
        String::from_utf8_lossy(&partial.stderr)
    );
    let report = write_gap_report(
        &[
            (
                "/depth/Dependent",
                "references type /depth/Rejected which could not be projected",
            ),
            (
                "/depth/Dependent",
                "trait implementation of `depth::Dependent<bool>` on owner `bool` is not represented",
            ),
            ("/depth/Marker", DEPTH_ERROR),
            (
                "/depth/Marker",
                "trait implementation on owner `bool` is not represented",
            ),
            (
                "/depth/Rejected",
                "auto and unsafe traits have no interface representation",
            ),
            (
                "/depth/Retained",
                "trait implementation /depth/Marker is not represented: interface was not fully projected",
            ),
            (
                "/depth/Retained::unavailable",
                "references type /depth/Unavailable which could not be projected",
            ),
            (
                "/depth/ShallowMarker",
                "trait implementation on owner `depth::TooDeep` is not represented",
            ),
            ("/depth/TooDeep", DEPTH_ERROR),
            ("/depth/TooDeep", "trait implementation Same is not represented"),
            ("/depth/TooDeep", "trait implementation Same is not represented"),
            (
                "/depth/TooDeep",
                "trait implementation depth::Dependent<bool> is not represented",
            ),
            (
                "/depth/TooDeep",
                "trait implementation depth::Dependent<i64> is not represented",
            ),
            (
                "/depth/Unavailable",
                "default or synthetic Rust generic `T`",
            ),
            ("/depth/beyond_limit", DEPTH_ERROR),
            (
                "/depth/first/Same",
                "auto and unsafe traits have no interface representation",
            ),
            (
                "/depth/second/Same",
                "auto and unsafe traits have no interface representation",
            ),
            (
                "/depth/uses_too_deep",
                "references type /depth/TooDeep which could not be projected",
            ),
        ]
        .map(|(path, reason)| Gap {
            path: path.into(),
            reason: reason.into(),
        }),
    )
    .unwrap();
    assert_eq!(std::str::from_utf8(&partial.stderr).unwrap(), report);
    assert!(!strict.status.success());
    assert!(
        strict.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&strict.stdout)
    );
    assert_eq!(
        std::str::from_utf8(&strict.stderr)
            .unwrap()
            .strip_prefix(&report),
        Some("# surface is partial; no interface written\n")
    );

    assert_depth_artifact(&partial.stdout);
}

fn assert_depth_artifact(stdout: &[u8]) {
    let mut artifact = read_artifact(std::str::from_utf8(stdout).unwrap()).unwrap();
    let declarations = &artifact.namespaces["depth"].declarations;
    assert_eq!(
        declarations.keys().map(String::as_str).collect::<Vec<_>>(),
        ["Retained", "ShallowMarker", "at_limit", "sibling"]
    );
    let result = |name: &str| {
        let Kind::Function(function) = &declarations[name].kind else {
            panic!("expected function {name}");
        };
        function.result.as_ref()
    };
    let boolean = Type::Named("bool".into());
    let Kind::Class(retained) = &declarations["Retained"].kind else {
        panic!("expected class Retained");
    };
    assert_eq!(retained.implements, [Type::Named("ShallowMarker".into())]);
    assert!(!retained.methods.contains_key("unavailable"));
    assert_eq!(
        retained.methods["shallow"].function.result.as_ref(),
        Some(&boolean)
    );
    let nested = (0..123).fold(boolean.clone(), |ty, _| Type::List(Box::new(ty)));
    assert_eq!(result("at_limit"), Some(&nested));
    assert_eq!(result("sibling"), Some(&boolean));

    let at_limit = artifact
        .namespaces
        .get_mut("depth")
        .unwrap()
        .declarations
        .get_mut("at_limit")
        .unwrap();
    let Kind::Function(function) = &mut at_limit.kind else {
        panic!("expected function at_limit");
    };
    function.result = Some(Type::List(Box::new(nested)));
    assert_eq!(write_artifact(&artifact).unwrap_err(), DEPTH_ERROR);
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
fn callable_projection_retains_native_identity_constraints() {
    let fixture = Fixture::build("callable_identity");
    let doc = serde_json::from_slice(&fs::read(fixture.0.join("callable_identity.json")).unwrap())
        .unwrap();
    let projected = project_rustdoc(&doc, "callable_identity").unwrap();
    let expected = read_terrane(concat!(
        "namespace callable_identity\n",
        "public function separate int64; left (function from int64 to int64), ",
        "right (function from int64 to int64)\n",
    ))
    .unwrap();
    assert_eq!(projected.interface, expected);
    for (name, reason) in [
        ("correlated", "Rust `Fn` callback bound"),
        ("correlated_future", "Rust `FnOnce` callback bound"),
        ("dependent_trait_object", "Rust `Fn` callback bound"),
        ("shared_once", "requires an exclusive owning carrier"),
    ] {
        assert!(
            projected.gaps.iter().any(|gap| {
                gap.path == format!("/callable_identity/{name}") && gap.reason.contains(reason)
            }),
            "{name}: {:#?}",
            projected.gaps
        );
    }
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
    assert!(
        missing.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&missing.stdout)
    );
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
    assert!(
        duplicate.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&duplicate.stdout)
    );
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
    let imports = &hidden.namespaces["surface"].imports;
    assert!(imports.is_empty(), "unexpected imports: {imports:?}");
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
    assert!(
        rejected.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&rejected.stdout)
    );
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

#[test]
fn nested_callable_authority_and_errors_round_trip() {
    let ir = read_terrane("namespace example\npublic function install; handler mutable async function from string, int to consuming function to none throws Inner throws Outer\n").unwrap();
    let yaml = write_artifact(&ir).unwrap();
    let restored = read_artifact(&yaml).unwrap();
    let text = render_terrane(&restored).unwrap();
    assert!(
        text.contains("to (consuming function to none throws Inner) throws Outer"),
        "{text}"
    );
    assert_eq!(ir, read_terrane(&text).unwrap());
}

#[test]
fn native_macro_binding_keeps_the_reexport_spelling() {
    use terrane_interface_ir::{
        NativeMacroBinding, PublicMacro, native::ResolvedBuildId, project_rustdoc_macro_bindings,
    };

    let fixture = Fixture::build("macro_alias");
    let doc = terrane_rust_analysis::parse_rustdoc(
        "macro_alias",
        &fs::read(fixture.0.join("macro_alias.json")).unwrap(),
        terrane_rust_analysis::RUSTDOC_TOOLCHAIN,
    )
    .unwrap();
    let projected = project_rustdoc(&doc, "api").unwrap();
    let namespace = "api/layout/macros";
    let Kind::Macro(signature) =
        projected.interface.namespaces[namespace].declarations["combine"].kind
    else {
        panic!("the alias must be an invocation-only macro");
    };
    let public = PublicMacro::new(namespace, "combine", signature);
    let build = ResolvedBuildId::new("resolved-build");
    let bindings =
        project_rustdoc_macro_bindings(&doc, "api", &[], "native_alias", &build).unwrap();
    let wire = serde_json::to_vec(&bindings["/api/layout/macros/combine"]).unwrap();
    let restored: NativeMacroBinding = serde_json::from_slice(&wire).unwrap();
    let paired = public.bind(&build, Some(&restored)).unwrap();
    assert_eq!(paired.path(), "native_alias::layout::combine");
    let operands = ["false".to_owned(), "next()".to_owned(), "17".to_owned()];
    assert_eq!(
        paired.invoke(&operands).to_string(),
        "native_alias::layout::combine!(false, next(), 17)"
    );
}
