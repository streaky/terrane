//! Frozen Rust declarations, not calls through the Terrane compiler.
mod support;
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    env,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};
use terrane_interface_ir::{
    Gap, Interface, Kind, Owner, Projection, RustdocDependency, project_rustdoc_with_dependencies,
    read_artifact, read_terrane, render_terrane, write_artifact, write_gap_report,
};
use terrane_interface_ir::{
    MacroEvaluation, MacroOperand, MacroResult, MacroSignature, PublicMacro,
    native::{BindingError, ResolvedBuildId},
    project_rustdoc_macro_bindings,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    evidence: Vec<String>,
    contract: String,
    model: Model,
    gap: Option<String>,
    #[serde(default)]
    other_impls: Vec<String>,
    render_error: Option<String>,
    native_macro: Option<String>,
    // Only diagnostics material to the specimen's contract, not a snapshot of every gap.
    #[serde(default)]
    omissions: BTreeMap<String, String>,
    #[serde(default)]
    partial_declarations: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    opaque_fields: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    allow_exact_projection: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Model {
    Represented,
    Native,
    Unrepresented,
}

fn round_trip(ir: &Interface) -> (String, Result<String, String>) {
    let yaml = write_artifact(ir).unwrap();
    let reloaded = read_artifact(&yaml).unwrap();
    assert_eq!(&reloaded, ir, "artifact changed the interface");
    let trn = render_terrane(&reloaded).inspect(|trn| {
        assert_eq!(
            read_terrane(trn).unwrap(),
            reloaded,
            "Terrane text changed the interface"
        );
    });
    (yaml, trn)
}

fn directories(path: &Path) -> Vec<String> {
    let mut names = fs::read_dir(path)
        .unwrap()
        .map(Result::unwrap)
        .filter(|e| e.file_type().unwrap().is_dir())
        .map(|e| e.file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    names.sort();
    names
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/surfaces")
}

fn target_gaps<'a>(actual: &'a Projection, target: &'a str) -> impl Iterator<Item = &'a Gap> {
    actual
        .gaps
        .iter()
        .filter(move |g| g.path.strip_prefix("/surface/") == Some(target))
}

fn assert_gap(actual: &Projection, target: &str, reason: &str, context: &str) {
    assert!(
        target_gaps(actual, target).any(|g| g.reason.contains(reason)),
        "{context}: expected diagnostic for {target} containing {reason:?}, got {:?}",
        target_gaps(actual, target).collect::<Vec<_>>()
    );
}

fn assert_no_member(owner: &Owner, member: &str, context: &str) {
    assert!(
        !owner.methods.contains_key(member) && !owner.associated.contains(member),
        "{context}: unsupported member {member} was projected"
    );
}

fn assert_baseline(
    actual: &Projection,
    spec: &Spec,
    projected_file: &Path,
    promoted: bool,
    context: &str,
) {
    let scope = &actual.interface.namespaces["surface"];
    for (target, reason) in &spec.omissions {
        if promoted {
            assert!(
                target_gaps(actual, target).next().is_none(),
                "{context}: {target} was projected but still reports a gap"
            );
            continue;
        }
        assert_gap(actual, target, reason, context);
        let (namespace, name) = target.rsplit_once('/').unwrap_or(("", target));
        let namespace = if namespace.is_empty() {
            None
        } else {
            Some(format!("surface/{namespace}"))
        };
        let target_scope = actual
            .interface
            .namespaces
            .get(namespace.as_deref().unwrap_or("surface"));
        if let Some((owner, member)) = name.split_once("::") {
            let owner_path = target.split_once("::").expect("qualified member").0;
            if spec.omissions.contains_key(owner_path) {
                // The separate owner omission checks that the declaration and
                // import are both absent; no synthetic owner should survive.
                continue;
            }
            match target_scope
                .and_then(|scope| scope.declarations.get(owner))
                .map(|decl| &decl.kind)
            {
                Some(Kind::Class(owner) | Kind::Interface(owner)) => {
                    assert_no_member(owner, member, context);
                }
                Some(Kind::Enum(enumeration)) => assert!(
                    !enumeration.methods.contains_key(member)
                        && !enumeration
                            .variants
                            .iter()
                            .any(|variant| variant.name == member),
                    "{context}: unsupported enum member {target} was projected"
                ),
                _ => panic!("{context}: the enclosing owner of {target} must survive"),
            }
        } else {
            assert!(
                target_scope.is_none_or(|scope| {
                    !scope.declarations.contains_key(name) && !scope.imports.contains_key(name)
                }),
                "{context}: unsupported declaration {target} was projected"
            );
        }
    }
    for (target, reasons) in &spec.partial_declarations {
        for reason in reasons {
            assert_gap(actual, target, reason, context);
        }
        if let Some((owner, member)) = target.split_once("::") {
            let Some(Kind::Class(owner) | Kind::Interface(owner)) =
                scope.declarations.get(owner).map(|decl| &decl.kind)
            else {
                panic!("{context}: the enclosing owner of {target} must survive");
            };
            assert!(
                owner.methods.contains_key(member) || owner.associated.contains(member),
                "{context}: projected member {target} must survive"
            );
        } else {
            assert!(
                scope.declarations.contains_key(target),
                "{context}: projected declaration {target} must survive"
            );
        }
    }
    for (target, fields) in &spec.opaque_fields {
        assert_gap(actual, target, "public fields are omitted", context);
        let Some(Kind::Class(owner)) = scope.declarations.get(target).map(|decl| &decl.kind) else {
            panic!("{context}: {target} must survive as an opaque class");
        };
        for field in fields {
            assert_gap(
                actual,
                &format!("{target}::{field}"),
                "is omitted from the opaque class",
                context,
            );
            assert_no_member(owner, field, context);
        }
    }
    // An optional authored projection shape pins positive controls and partial signatures.
    if !promoted && projected_file.is_file() {
        let source = fs::read_to_string(projected_file).unwrap();
        let projected = read_terrane(&source).unwrap();
        if spec.native_macro.is_some() {
            let mut authored = actual.interface.clone();
            authored.namespaces.remove("surface/macros");
            assert_eq!(authored, projected, "{context}: projected non-macro shape");
        } else {
            assert_eq!(actual.interface, projected, "{context}: projected shape");
        }
    }
}

fn project_specimen(path: &Path, name: &str, spec: &Spec) -> Projection {
    let deps = path.join("deps");
    let dependencies = if deps.is_dir() {
        fs::read_dir(deps)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect()
    } else {
        vec![]
    };
    let native = support::Fixture::with_dependencies(name, &path.join("lib.rs"), &dependencies);
    let doc = terrane_rust_analysis::parse_rustdoc(
        name,
        &fs::read(native.0.join(format!("{name}.json"))).unwrap(),
        terrane_rust_analysis::RUSTDOC_TOOLCHAIN,
    )
    .unwrap();
    let manifest = path.join("dependencies.json");
    let mut visible: BTreeMap<String, String> = if manifest.exists() {
        serde_json::from_slice(&fs::read(manifest).unwrap()).unwrap()
    } else {
        BTreeMap::new()
    };
    let graph: Vec<_> = dependencies
        .iter()
        .map(|path| {
            let dep = path.file_stem().unwrap().to_str().unwrap();
            let (id, _) = doc
                .external_crates
                .iter()
                .find(|(_, krate)| krate.name == dep)
                .unwrap();
            RustdocDependency {
                crate_id: *id,
                document: terrane_rust_analysis::parse_rustdoc(
                    dep,
                    &fs::read(native.0.join(format!("{dep}.json"))).unwrap(),
                    terrane_rust_analysis::RUSTDOC_TOOLCHAIN,
                )
                .unwrap(),
                namespace: visible.remove(dep),
            }
        })
        .collect();
    assert!(
        visible.is_empty(),
        "unknown visible dependencies: {visible:?}"
    );
    let projection = project_rustdoc_with_dependencies(&doc, "surface", &graph).unwrap();
    if let Some(macro_name) = &spec.native_macro {
        assert_native_macro(&doc, &graph, &projection, name, macro_name);
    }
    projection
}

fn assert_native_macro(
    doc: &rustdoc_types::Crate,
    dependencies: &[RustdocDependency],
    projection: &Projection,
    native_root: &str,
    name: &str,
) {
    const NAMESPACE: &str = "surface/macros";
    let path = format!("/{NAMESPACE}/{name}");
    let expected = MacroSignature {
        evaluation: MacroEvaluation::NativeExpansion,
        operands: [
            MacroOperand::Expression,
            MacroOperand::Literal,
            MacroOperand::SharedPlace,
            MacroOperand::MutablePlace,
            MacroOperand::NestedExpansion,
            MacroOperand::ScopedProducer,
        ],
        result: MacroResult::DestinationOrScoped,
    };
    assert_eq!(
        projection.interface.namespaces[NAMESPACE].declarations[name].kind,
        Kind::Macro(expected)
    );
    assert!(projection.gaps.iter().all(|gap| gap.path != path));
    let build = ResolvedBuildId::new("selected-build");
    let bindings =
        project_rustdoc_macro_bindings(doc, "surface", dependencies, native_root, &build).unwrap();
    let public = PublicMacro::new(NAMESPACE, name, expected);
    let binding = bindings.get(&path);
    let paired = public.bind(&build, binding).unwrap();
    assert_eq!(paired.path(), format!("{native_root}::{name}"));
    let other_build = ResolvedBuildId::new("other-build");
    assert_eq!(
        public.bind(&other_build, binding).unwrap_err(),
        BindingError::BuildMismatch
    );
    assert_eq!(
        public.bind(&build, None).unwrap_err(),
        BindingError::Missing
    );
    let same_spelling_in_other_namespace = PublicMacro::new("surface", name, expected);
    assert_eq!(
        same_spelling_in_other_namespace
            .bind(&build, binding)
            .unwrap_err(),
        BindingError::DeclarationMismatch,
    );
}

fn expected_contract(path: &Path, spec: &Spec) -> Option<(String, Interface)> {
    let expected_file = path.join("expected.trn");
    match spec.model {
        Model::Represented => {
            let expected = read_terrane(
                &fs::read_to_string(expected_file)
                    .expect("represented contracts need an independent declaration"),
            )
            .unwrap();
            assert!(
                expected
                    .namespaces
                    .values()
                    .any(|ns| !ns.declarations.is_empty()),
                "empty oracle"
            );
            let (expected_yaml, expected_trn) = round_trip(&expected);
            expected_trn.expect("authored contracts must render to Terrane");
            Some((expected_yaml, expected))
        }
        Model::Native => {
            assert!(
                spec.native_macro.is_some(),
                "native-only contract needs a macro oracle"
            );
            None
        }
        Model::Unrepresented => {
            assert!(
                !expected_file.exists(),
                "reclassify this specimen when its contract is expressible"
            );
            assert!(
                spec.gap.as_ref().is_some_and(|g| !g.is_empty()),
                "describe missing semantics"
            );
            None
        }
    }
}

fn selected_gate() -> String {
    let gate = env::var("TERRANE_SURFACE_GATE").unwrap_or_else(|_| "baseline".into());
    assert!(
        matches!(gate.as_str(), "baseline" | "model" | "projection"),
        "unknown surface gate {gate:?}"
    );
    gate
}

fn assert_frozen_evidence(spec: &Spec) {
    assert!(!spec.contract.is_empty() && !spec.evidence.is_empty());
    for case in &spec.evidence {
        assert!(
            include_str!("surfaces/accepted-cases.txt")
                .lines()
                .any(|id| id == case),
            "not an accepted native case in the frozen compiler baseline: {case}"
        );
    }
}

fn exercise(category: &str, name: &str) {
    let output = env::var_os("TERRANE_SURFACE_OUTPUT").map(PathBuf::from);
    exercise_with_gate(category, name, &selected_gate(), output.as_deref());
}

fn exercise_with_gate(category: &str, name: &str, gate: &str, output: Option<&Path>) {
    let path = root().join(category).join(name);
    let spec: Spec = serde_json::from_slice(&fs::read(path.join("case.json")).unwrap()).unwrap();
    assert_frozen_evidence(&spec);
    let expected = expected_contract(&path, &spec);
    let actual = project_specimen(&path, name, &spec);
    let (yaml, trn) = round_trip(&actual.interface);
    assert_eq!(
        trn.as_ref().err(),
        spec.render_error.as_ref(),
        "unexpected Terrane rendering outcome"
    );
    if let Some(output) = output {
        let out = output.join(category).join(name);
        fs::create_dir_all(&out).unwrap();
        fs::write(out.join("actual.ir.yaml"), yaml).unwrap();
        match &trn {
            Ok(text) => fs::write(out.join("actual.trn"), text).unwrap(),
            Err(error) => fs::write(out.join("render-error.txt"), error).unwrap(),
        }
        fs::write(
            out.join("gaps.yaml"),
            write_gap_report(&actual.gaps).unwrap(),
        )
        .unwrap();
        if let Some((expected_yaml, _)) = &expected {
            fs::write(out.join("expected.ir.yaml"), expected_yaml).unwrap();
        }
    }
    let context = format!("{} [{}]", spec.contract, spec.evidence.join(", "));
    let promoted = spec.allow_exact_projection
        && expected
            .as_ref()
            .is_some_and(|(_, wanted)| actual.interface == *wanted);
    assert_baseline(
        &actual,
        &spec,
        &path.join("projected.trn"),
        promoted,
        &context,
    );
    if gate == "projection" {
        if let Err(error) = &trn {
            panic!("{context}: projection gate requires Terrane rendering: {error}");
        }
        assert!(
            actual.gaps.is_empty(),
            "{context}: projection gate requires no native gaps: {:?}",
            actual.gaps
        );
        assert!(
            expected.is_some(),
            "missing model contract: {context}: {}",
            spec.gap
                .as_deref()
                .unwrap_or("no authored Terrane interface")
        );
    }
    if let Some((_, wanted)) = expected {
        if spec.gap.is_none() || gate == "projection" {
            assert_eq!(actual.interface, wanted, "{context}");
            let mut expected_gaps: Vec<_> = spec
                .other_impls
                .iter()
                .map(|s| {
                    let (owner, implementation) = s.split_once(": ").unwrap();
                    (
                        format!("/surface/{owner}"),
                        format!("trait implementation {implementation} is not represented"),
                    )
                })
                .chain(
                    spec.omissions
                        .iter()
                        .map(|(name, reason)| (format!("/surface/{name}"), reason.clone())),
                )
                .collect();
            expected_gaps.sort();
            let observed: Vec<_> = actual
                .gaps
                .into_iter()
                .map(|g| (g.path, g.reason))
                .collect();
            assert_eq!(observed, expected_gaps, "{context}");
        } else if !promoted && actual.interface == wanted && actual.gaps.is_empty() {
            panic!("projection now matches: remove the recorded producer gap for {context}");
        }
    } else if matches!(spec.model, Model::Unrepresented) {
        assert_eq!(
            gate,
            "baseline",
            "missing model contract: {context}: {}",
            spec.gap.unwrap()
        );
    }
}

#[test]
#[should_panic(expected = "projection gate requires Terrane rendering")]
fn projection_gate_rejects_native_only_macro() {
    exercise_with_gate("bindings", "expression_macro", "projection", None);
}

#[test]
#[should_panic(expected = "native-only contract needs a macro oracle")]
fn native_only_specimen_requires_macro_oracle() {
    let path = root().join("bindings/expression_macro");
    let mut spec: Spec =
        serde_json::from_str(include_str!("surfaces/bindings/expression_macro/case.json")).unwrap();
    spec.native_macro = None;
    drop(expected_contract(&path, &spec));
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Review {
    cases: Vec<String>,
    surface: Vec<String>,
    scope: String,
    open: Option<String>,
}

/// Keep the unreviewed remainder visible. Sharing a fixture is not evidence
/// that the compiler programs use the same part of its public interface.
#[test]
fn frozen_evidence_accounting() {
    use std::collections::BTreeSet;
    let mut remaining: BTreeSet<String> = include_str!("surfaces/accepted-cases.txt")
        .lines()
        .map(str::to_owned)
        .collect();
    let mut report = String::from(
        "# Rust surface obligations\n\n| Specimen | Status | Compiler evidence |\n|---|---|---|\n",
    );
    let mut categories = directories(&root());
    categories.retain(|p| p != "review");
    let mut specimens = BTreeSet::new();
    assert_eq!(categories, CATEGORIES);
    for category in categories {
        for name in directories(&root().join(&category)) {
            let spec: Spec = serde_json::from_slice(
                &fs::read(root().join(&category).join(&name).join("case.json")).unwrap(),
            )
            .unwrap();
            let status = match (&spec.model, &spec.gap) {
                (Model::Unrepresented, _) => "model gap",
                (Model::Native, _) => "native-only contract tested",
                (Model::Represented, Some(_)) => "producer gap",
                (Model::Represented, None) if !spec.omissions.is_empty() => {
                    "contract tested; other native declarations omitted"
                }
                (Model::Represented, None) if !spec.other_impls.is_empty() => {
                    "contract tested; other impls omitted"
                }
                (Model::Represented, None) => "contract tested",
            };
            specimens.insert(format!("{category}/{name}"));
            writeln!(
                report,
                "| [{category}/{name}]({category}/{name}/actual.ir.yaml) | {status} | {} |",
                spec.evidence.join(", ")
            )
            .unwrap();
        }
    }
    report.push_str("\n## Accepted-case review\n\n");
    let mut open = Vec::new();
    for source in fs::read_dir(root().join("review"))
        .unwrap()
        .map(Result::unwrap)
        .map(|e| e.path())
        .collect::<BTreeSet<_>>()
    {
        let groups: Vec<Review> = serde_json::from_slice(&fs::read(&source).unwrap())
            .unwrap_or_else(|e| panic!("{}: {e}", source.display()));
        for group in groups {
            assert!(!group.scope.trim().is_empty() && !group.cases.is_empty());
            for id in &group.cases {
                assert!(
                    remaining.remove(id),
                    "duplicate review or unknown frozen case: {id}"
                );
            }
            for id in &group.surface {
                assert!(
                    specimens.contains(id),
                    "no specimen for reviewed surface {id}"
                );
            }
            let cases = group.cases.join(", ");
            writeln!(
                report,
                "* **{cases}**: {} ({}).",
                group.scope,
                group.surface.join(", ")
            )
            .unwrap();
            if let Some(obligation) = group.open {
                open.push(format!("{cases}: {obligation}"));
            }
        }
    }
    assert!(
        remaining.is_empty(),
        "missing accepted-case reviews: {remaining:?}"
    );
    report.push_str("\n## Obligations not yet isolated as specimens\n\n");
    for obligation in &open {
        writeln!(report, "- {obligation}").unwrap();
    }
    if let Some(out) = env::var_os("TERRANE_SURFACE_OUTPUT") {
        fs::create_dir_all(&out).unwrap();
        fs::write(Path::new(&out).join("coverage.md"), report).unwrap();
    }
    if matches!(
        env::var("TERRANE_SURFACE_GATE").as_deref(),
        Ok("model" | "projection")
    ) {
        assert!(
            open.is_empty(),
            "missing individual surface specimens:\n{}",
            open.join("\n")
        );
    }
}

macro_rules! surface_tests {
    ($category:ident; $($name:ident),+ $(,)?) => {
        mod $category {
            $(#[test] fn $name() { super::exercise(stringify!($category), stringify!($name)); })+
            #[test] fn all_specimens_registered() {
                let mut registered = vec![$(stringify!($name)),+]; registered.sort_unstable();
                assert_eq!(registered, super::directories(&super::root().join(stringify!($category))));
            }
        }
    };
}
macro_rules! categories {
    ($($category:ident),+) => {
        const CATEGORIES: &[&str] = &[$(stringify!($category)),+];
        $(include!(concat!("surfaces/", stringify!($category), "/cases.rs"));)+
    };
}
categories!(
    bindings,
    calls,
    compound,
    data,
    generics,
    interop,
    native_relationships
);
