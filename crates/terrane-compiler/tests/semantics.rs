use std::path::PathBuf;

use terrane_compiler::semantics::{InvocationMode, SymbolKind};
use terrane_compiler::syntax::SyntaxKind;
use terrane_compiler::{
    BuildToolchain, CapabilityProfile, EvaluationKind, ExecutorProfile, Package, ReflectionProfile,
    ScalarType, SourceFile, SourceUnit, ValueType, analyze,
};

fn package(prelude: bool, sources: &[(&str, &str)]) -> Package {
    Package {
        identity: "semantic-test".to_owned(),
        root: PathBuf::from("."),
        prelude,
        reflection: ReflectionProfile::Ordinary,
        executor: ExecutorProfile::Threaded,
        artifact: terrane_compiler::ArtifactKind::Executable,
        profile: CapabilityProfile::unrestricted(),
        purpose: terrane_compiler::PackagePurpose::Production,
        testing: terrane_compiler::testing::TestConfiguration::conventional(
            CapabilityProfile::unrestricted(),
        ),
        build_toolchain: BuildToolchain::Pinned,
        target: terrane_compiler::BuildTarget::Host,
        consumer_configs: Vec::new(),
        consumer_tools: std::collections::BTreeMap::new(),
        dependency_roots: std::collections::BTreeMap::new(),
        units: sources
            .iter()
            .enumerate()
            .map(|(id, (path, text))| SourceUnit {
                relative_path: PathBuf::from(path),
                source: SourceFile::new(
                    u32::try_from(id).unwrap(),
                    PathBuf::from(path),
                    (*text).to_owned(),
                ),
                role: terrane_compiler::SourceRole::Production,
                expected_namespace: None,
                prelude,
            })
            .collect(),
        rust_dependencies: Vec::new(),
        authored_rust_modules: Vec::new(),
        terrane_dependencies: Vec::new(),
        dependency_manifests: Vec::new(),
        library_source_ids: std::collections::BTreeSet::new(),
    }
}

#[test]
fn assembles_namespaces_symmetrically_before_import_resolution() {
    let analyzed = analyze(&package(
        false,
        &[
            ("consumer.trn", "namespace app\nfrom /shared import item\n"),
            ("second.trn", "namespace shared\nconstant thing = 2\n"),
            ("first.trn", "namespace shared\nconstant item = 1\n"),
        ],
    ))
    .unwrap();

    assert_eq!(
        analyzed.symbol("/app", "item").unwrap().identity,
        "/shared::item"
    );
    assert!(analyzed.symbol("/shared", "thing").is_some());
}

#[test]
fn implicit_script_namespace_has_an_unspellable_identity() {
    let implicit = analyze(&package(
        false,
        &[(
            "script",
            "#!/usr/bin/env terrane\nconstant message = >hello\n",
        )],
    ))
    .unwrap();
    let authored = analyze(&package(
        false,
        &[(
            "authored.trn",
            "namespace implicit-script\nconstant message = >hello\n",
        )],
    ))
    .unwrap();

    assert_eq!(implicit.units[0].namespace, "/<implicit-script>");
    assert_eq!(authored.units[0].namespace, "/implicit-script");
    assert_ne!(implicit.units[0].namespace, authored.units[0].namespace);
}

#[test]
fn retains_written_callable_invocation_modes_in_semantic_types() {
    let analyzed = analyze(&package(
        false,
        &[(
            "modes.trn",
            "namespace app\nmutable function update int; value int\n  return value\nconsuming function finish int; value int\n  return value\nfunction bind;\n  shared-slot function from int to int = update\n  mutable-slot mutable function from int to int = update\n  consuming-slot consuming function from int to int = finish\n",
        )],
    ))
    .unwrap_err();

    assert_eq!(
        analyzed.diagnostics[0].message,
        "`shared-slot` requires `function from int to int`, found `mutable function from int to int`"
    );

    let analyzed = analyze(&package(
        false,
        &[(
            "modes.trn",
            "namespace app\nmutable function update int; value int\n  return value\nconsuming function finish int; value int\n  return value\nfunction bind;\n  mutable-slot mutable function from int to int = update\n  consuming-slot consuming function from int to int = finish\n",
        )],
    ))
    .unwrap();
    let modes = analyzed.units[0]
        .typed_bindings
        .iter()
        .filter_map(|binding| match &binding.value_type {
            ValueType::Function(_, _, effects) => Some(effects.modes.written),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(modes, [InvocationMode::Mutable, InvocationMode::Consuming]);
}

#[test]
fn rejects_callable_bodies_needing_stronger_invocation_modes() {
    for (source, expected) in [
        (
            "namespace app\nfunction bind;\n  counter = 0\n  step = function int;\n    counter = counter + 1\n    return counter\n",
            "requires mutable invocation",
        ),
        (
            "namespace app\nfunction bind;\n  message = >ready\n  take = mutable function string;\n    return move message\n",
            "requires consuming invocation",
        ),
    ] {
        let failure = analyze(&package(false, &[("mode.trn", source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0120");
        assert!(
            failure.diagnostics[0].message.contains(expected),
            "{:#?}",
            failure.diagnostics
        );
    }
}

#[test]
fn accepts_explicit_mutable_and_consuming_closure_modes() {
    analyze(&package(
        false,
        &[(
            "mode.trn",
            "namespace app\nfunction bind;\n  counter = 0\n  step = mutable function int;\n    counter = counter + 1\n    return counter\n  message = >ready\n  take = consuming function string;\n    return move message\n",
        )],
    ))
    .unwrap();
}

#[test]
fn sibling_closures_at_equal_offsets_keep_their_own_captures() {
    let analyzed = analyze(&package(
        false,
        &[
            ("a.trn", "namespace app\nfunction one;\n  left = 1\n  read = function int;\n    return left\n  _ = read;\n"),
            ("b.trn", "namespace app\nfunction two;\n  next = 2\n  read = function int;\n    return next\n  _ = read;\n"),
        ],
    )).unwrap();
    for unit in &analyzed.units {
        let mut captures = unit
            .functions
            .iter()
            .filter(|contract| !contract.captures.is_empty())
            .map(|contract| (contract.span.file, contract.captures.as_slice()))
            .collect::<Vec<_>>();
        captures.sort_unstable();
        assert_eq!(captures.len(), 2);
        assert_eq!(captures[0].0, 0);
        assert_eq!(captures[0].1, ["left"]);
        assert_eq!(captures[1].0, 1);
        assert_eq!(captures[1].1, ["next"]);
    }
}

#[test]
fn closure_shadowing_preserves_only_initializer_captures() {
    let source = concat!(
        "namespace app\nfunction main;\n",
        "  hidden = 9\n  seed = 10\n  argument = 3\n",
        "  read = function int; argument int\n",
        "    hidden int = 7\n    seed int = seed + 1\n",
        "    return hidden + seed + argument\n",
        "  _ = read; argument\n",
    );
    let analyzed = analyze(&package(false, &[("main.trn", source)])).unwrap();
    let unit = &analyzed.units[0];
    let start = source.find("function int;").unwrap();
    let closure = unit
        .functions
        .iter()
        .find(|f| f.span.start == start)
        .unwrap();
    assert_eq!(closure.captures, ["seed"]);
    for (name, declaration) in [("hidden", "hidden int"), ("seed", "seed int")] {
        let symbol = analyzed
            .resolve_name_at(unit, source.rfind(name).unwrap(), name)
            .unwrap();
        assert_eq!(
            symbol.declaration_span.unwrap().start,
            source.find(declaration).unwrap()
        );
    }
}

#[test]
fn namespace_diagnostics_use_source_spelling() {
    let failure = analyze(&package(
        false,
        &[(
            "main.trn",
            "namespace app\nfrom /missing/nested import item\n",
        )],
    ))
    .unwrap_err();

    assert_eq!(
        failure.diagnostics[0].message,
        "unresolved name `item` in `/missing/nested`"
    );
}

#[test]
fn compiler_owned_namespaces_cannot_be_extended() {
    for namespace in ["core/output", "core/application-tool"] {
        let source = format!("namespace {namespace}\npublic constant injected = 1\n");
        let failure = analyze(&package(false, &[("main.trn", &source)])).unwrap_err();

        assert_eq!(failure.diagnostics[0].code, "S2017");
        assert_eq!(
            failure.diagnostics[0].message,
            format!("cannot declare into compiler-owned namespace `/{namespace}`")
        );
    }
}

#[test]
fn bundled_core_namespaces_cannot_be_extended() {
    let failure = analyze(&package(
        false,
        &[(
            "main.trn",
            "namespace core/streams\npublic constant injected = 1\n",
        )],
    ))
    .unwrap_err();

    assert_eq!(failure.diagnostics[0].code, "S2017");
    assert_eq!(
        failure.diagnostics[0].message,
        "cannot declare into compiler-owned namespace `/core/streams`"
    );
}
#[test]
fn resolves_exact_root_and_parent_namespace_anchors() {
    let analyzed = analyze(&package(
        false,
        &[
            (
                "exports.trn",
                "namespace parent/shared\nconstant item = 1\n",
            ),
            (
                "root.trn",
                "namespace root\nfrom /parent/shared import item as root-item\n",
            ),
            (
                "child.trn",
                "namespace parent/child\nfrom ../shared import item as parent-item\n",
            ),
        ],
    ))
    .unwrap();

    assert!(analyzed.symbol("/root", "root-item").is_some());
    assert!(analyzed.symbol("/parent/child", "parent-item").is_some());
}

#[test]
fn imports_establish_ordinary_bindings_and_support_aliases() {
    let analyzed = analyze(&package(
        false,
        &[(
            "main.trn",
            "namespace app\nfrom /core/output import print as printer\n",
        )],
    ))
    .unwrap();

    assert!(analyzed.symbol("/app", "print").is_none());
    assert!(analyzed.symbol("/app", "printer").is_some());
}

#[test]
fn identical_reimport_is_idempotent_and_selective_collisions_need_aliases() {
    let accepted = analyze(&package(
        false,
        &[(
            "main.trn",
            "namespace app\nfrom /core/output import print\nfrom /core/output import print\n",
        )],
    ));
    assert!(accepted.is_ok());

    let rejected = analyze(&package(
        false,
        &[
            ("one.trn", "namespace one\nconstant item = 1\n"),
            ("two.trn", "namespace two\nconstant item = 2\n"),
            (
                "main.trn",
                "namespace app\nfrom /one import item\nfrom /two import item\n",
            ),
        ],
    ))
    .unwrap_err();
    assert_eq!(rejected.diagnostics[0].code, "S2011");
}

#[test]
fn disabling_prelude_preserves_scalar_descriptor_resolution() {
    let enabled = analyze(&package(true, &[("main.trn", "namespace app\n")])).unwrap();

    let disabled = analyze(&package(false, &[("main.trn", "namespace app\n")])).unwrap();
    assert_eq!(disabled.prelude_bindings, std::collections::BTreeMap::new());
    assert_eq!(
        enabled.descriptor_constructs.len(),
        ScalarType::SOURCE_NAMES.len()
    );
    assert_eq!(
        disabled.descriptor_constructs.len(),
        ScalarType::SOURCE_NAMES.len()
    );
    for ty in ScalarType::ALL {
        let construct = disabled
            .descriptor_constructs
            .get(ty.source_name())
            .unwrap();
        let identity = format!("/core/types::{}", ty.source_name());
        assert_eq!(construct.descriptor_identity(), Some(identity.as_str()));
        assert_eq!(
            disabled
                .resolve_name(&disabled.units[0].namespace, ty.source_name())
                .and_then(terrane_compiler::Symbol::descriptor_identity),
            Some(identity.as_str())
        );
    }
    assert_eq!(
        disabled.descriptor_constructs["float"].identity,
        disabled.descriptor_constructs["float64"].identity
    );
}

#[test]
fn descriptor_constructs_materialize_as_reflection_values() {
    for declaration in ["byte = int8", "constant byte = int8"] {
        let source = format!("namespace app\n{declaration}\n");
        let analyzed = analyze(&package(false, &[("main.trn", &source)])).unwrap();
        assert_eq!(
            analyzed.units[0].typed_bindings[0].value_type,
            ValueType::Descriptor("int8".to_owned()),
            "{declaration}"
        );
    }
}
#[test]
fn descriptor_constructs_are_rejected_in_non_reflection_value_contexts() {
    for (runtime_use, code) in [
        ("result = int8 + 1", "T0011"),
        ("result = consume; int8", "T0012"),
    ] {
        let source = format!(
            "namespace app\nfrom /core/output import print\nfunction consume int; value int\n  return value\nfunction main;\n  {runtime_use}\n"
        );
        let failure = analyze(&package(false, &[("main.trn", &source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, code, "{runtime_use}");
        assert_eq!(
            failure.diagnostics[0].primary.unwrap().start,
            source.rfind("int8").unwrap()
        );
    }
}

#[test]
fn bootstrap_registry_contains_versioned_modules_and_fixed_width_types() {
    let analyzed = analyze(&package(false, &[("main.trn", "namespace app\n")])).unwrap();

    assert_eq!(analyzed.bootstrap_version, "2");
    for namespace in [
        "/core/output",
        "/core/types",
        "/core/errors",
        "/core/collections",
        "/core/codecs",
        "/core/filesystem",
    ] {
        assert!(analyzed.namespaces.contains_key(namespace));
    }
    assert!(!analyzed.namespaces.contains_key("/collections"));
    for name in [
        "int8", "int16", "int32", "int64", "int128", "uint8", "uint16", "uint32", "uint64",
        "uint128", "float32", "float64",
    ] {
        assert!(analyzed.symbol("/core/types", name).is_some(), "{name}");
    }
}

#[test]
fn core_error_registry_distinguishes_the_interface_and_mandated_objects() {
    let analyzed = analyze(&package(false, &[("main.trn", "namespace app\n")])).unwrap();
    let errors = &analyzed.namespaces["/core/errors"].symbols;

    assert_eq!(errors["throwable"].kind, SymbolKind::Interface);
    for (name, symbol) in errors {
        if name != "throwable" {
            assert_eq!(symbol.kind, SymbolKind::ErrorObject, "{name}");
        }
    }
}

#[test]
fn ordinary_import_binding_cannot_change_structural_imports() {
    let analyzed = analyze(&package(
        false,
        &[(
            "main.trn",
            "namespace app\nimport = 1\nfrom /core/output import print\n",
        )],
    ))
    .unwrap();

    assert!(analyzed.symbol("/app", "import").is_some());
    assert!(analyzed.symbol("/app", "print").is_some());
}

#[test]
fn duplicate_declarations_and_private_imports_are_rejected() {
    let duplicate = analyze(&package(
        false,
        &[
            ("one.trn", "namespace app\nconstant value = 1\n"),
            ("two.trn", "namespace app\nconstant value = 2\n"),
        ],
    ))
    .unwrap_err();
    assert_eq!(duplicate.diagnostics[0].code, "S2005");

    let private = analyze(&package(
        false,
        &[
            (
                "exports.trn",
                "namespace hidden\nprivate constant secret = 1\n",
            ),
            (
                "consumer.trn",
                "namespace app\nfrom /hidden import secret\n",
            ),
        ],
    ))
    .unwrap_err();
    assert_eq!(private.diagnostics[0].code, "S2010");
}

#[test]
fn namespace_constants_keep_their_declaring_identity() {
    let analyzed = analyze(&package(
        true,
        &[
            (
                "root.trn",
                "namespace application\nconstant maximum-connections = 100\n",
            ),
            (
                "server.trn",
                "namespace application/server\nfunction start;\n    print; maximum-connections\n",
            ),
            (
                "peer.trn",
                "namespace peer\nconstant maximum-connections = 10\n",
            ),
            (
                "other.trn",
                "namespace other\nfrom /application import maximum-connections as limit\n",
            ),
        ],
    ))
    .unwrap();

    let root = analyzed
        .symbol("/application", "maximum-connections")
        .unwrap();
    assert_eq!(
        analyzed.resolve_name("/application/server", "maximum-connections"),
        Some(root)
    );
    assert_eq!(
        analyzed.resolve_name("/other", "limit").unwrap().identity,
        root.identity
    );
    assert!(
        analyzed
            .resolve_name("/other", "maximum-connections")
            .is_none()
    );
    assert_ne!(
        analyzed
            .resolve_name("/peer", "maximum-connections")
            .unwrap()
            .identity,
        root.identity
    );
}

#[test]
fn plain_function_assignment_cannot_replace_namespace_bindings() {
    for source in [
        "namespace app\nconstant counter int = 0\nfunction main;\n  counter = 1\n",
        "namespace app\nconstant value int8 = 7\nfunction main;\n  value = 16\n",
        "namespace app\ncounter int = 0\nfunction main;\n  counter = 1\n",
        "namespace app\nvalue int8\nfunction main;\n  value = 16\n",
    ] {
        let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        if source.contains("\nconstant") {
            assert_eq!(diagnostic.code, "S2022", "{source}");
        } else {
            assert_eq!(diagnostic.code, "S2021", "{source}");
            let name = if source.contains("value") {
                "value"
            } else {
                "counter"
            };
            assert_eq!(
                diagnostic.help.as_deref(),
                Some(
                    format!(
                        "pass `{name}` as a parameter and return changes, or declare it `constant` if it never varies"
                    )
                    .as_str()
                ),
                "{source}"
            );
        }
    }
}

#[test]
fn local_binding_may_shadow_a_namespace_binding() {
    analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nconstant value int8 = 7\nfunction main;\n  value int8 = 12\n  value = 16\n",
        )],
    ))
    .unwrap();
}

#[test]
fn namespace_variables_stay_at_their_own_namespace_tier() {
    for sources in [
        vec![(
            "main.trn",
            "namespace app\nvalue int = 1\nfunction main;\n  print; value\n",
        )],
        vec![
            ("parent.trn", "namespace app\nvalue int = 1\n"),
            (
                "child.trn",
                "namespace app/child\nfunction main;\n  print; value\n",
            ),
        ],
    ] {
        let failure = analyze(&package(true, &sources)).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "S2026");
        assert_eq!(
            diagnostic.message,
            "namespace variable `value` cannot cross a function boundary"
        );
        assert!(diagnostic.help.as_deref().is_some_and(|help| {
            help.contains("pass `value` as a parameter")
                && help.contains("return it from a function")
        }));
    }

    analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nvalue int = 1\nconstant copied int = value\nfunction main;\n  print; copied\n",
        )],
    ))
    .unwrap();
}

#[test]
fn namespace_variables_reject_only_public_visibility() {
    let failure = analyze(&package(
        true,
        &[("main.trn", "namespace app\npublic value int = 1\n")],
    ))
    .unwrap_err();
    let diagnostic = &failure.diagnostics[0];
    assert_eq!(diagnostic.code, "S2025");
    assert_eq!(
        diagnostic.message,
        "namespace variable `value` cannot be public"
    );

    for visibility in ["private", "protected"] {
        analyze(&package(
            true,
            &[(
                "main.trn",
                &format!("namespace app\n{visibility} value int = 1\n"),
            )],
        ))
        .unwrap();
    }
}

#[test]
fn namespace_variables_cannot_be_imported_across_the_boundary() {
    let failure = analyze(&package(
        true,
        &[
            ("state.trn", "namespace state\nvalue int = 1\n"),
            (
                "main.trn",
                "namespace app\nfrom /state import value\nfunction main;\n  print; value\n",
            ),
        ],
    ))
    .unwrap_err();
    let diagnostic = &failure.diagnostics[0];
    assert_eq!(diagnostic.code, "S2026");
    assert_eq!(
        diagnostic.message,
        "namespace variable `value` cannot be imported outside its namespace"
    );
    assert_eq!(
        diagnostic.help.as_deref(),
        Some("import a function that reads `value` and returns its value instead")
    );
}

#[test]
fn constants_cannot_be_reassigned() {
    for source in [
        "namespace app\nfunction main;\n  constant limit int = 10\n  limit = 11\n",
        "namespace app\nfunction main;\n  constant limit int = 10\n  limit++\n",
        "namespace app\nconstant limit int = 10\nfunction main;\n  limit = 11\n",
        "namespace app\nconstant limit int = 10\nfunction main;\n  limit++\n",
    ] {
        let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "S2022", "{source}");
        assert_eq!(
            diagnostic.message, "constant binding `limit` cannot be reassigned",
            "{source}"
        );
    }
}

#[test]
fn namespace_statements_cannot_supply_an_initializer_or_run_at_startup() {
    for statement in [
        "if true\n    base = 3",
        "while true\n    base = 3",
        "print; 'bare'",
        "2 + 3",
        "base++",
        "_ = 3",
        "_ int = 3",
        "rust\n    println!(\"top\");",
    ] {
        let source = format!(
            "namespace app\nbase int\n{statement}\nconstant d int = base\nfunction main;\n    print; d\n"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "S2034", "{source}");
        assert_eq!(
            diagnostic.primary.unwrap().start,
            source.find(statement).unwrap()
        );
    }
}

#[test]
fn bare_main_at_namespace_level_suggests_removing_the_line() {
    let source = "namespace app\nfunction main;\n    print; 'ran'\nmain\n";
    let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
    let diagnostic = &failure.diagnostics[0];
    assert_eq!(diagnostic.code, "S2034");
    assert_eq!(
        diagnostic.primary.unwrap().start,
        source.rfind("main").unwrap()
    );
    assert_eq!(
        diagnostic.help.as_deref(),
        Some("remove the bare `main` line; an executable runs its `main` function automatically")
    );
}

#[test]
fn binding_initializers_cannot_reference_the_binding_being_declared() {
    for source in [
        "namespace app\nconstant value int8 = value\nfunction main;\n  print; value\n",
        "namespace app\nfunction main;\n  value int8 = value\n  print; value\n",
        "namespace app\nseed int64 = rust\n    seed + 1\nfunction main;\n  return\n",
    ] {
        let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "S2023", "{source}");
        assert!(
            diagnostic
                .message
                .contains("cannot reference itself in its initializer"),
            "{source}"
        );
    }
}

#[test]
fn namespace_binding_initialization_cycles_are_rejected() {
    for source in [
        "namespace app\nconstant a int = b\nconstant b int = a\nfunction main;\n  print; b\n",
        "namespace app\nconstant a int = read-b;\nconstant b int = a\nfunction read-b int;\n  return b\nfunction main;\n  print; a\n",
        "namespace app\nconstant a int64 = read-b;\nconstant b int64 = a\nfunction read-b int64;\n  return rust\n    b\nfunction main;\n  print; a\n",
        "namespace app\nseed int64 = d\nconstant d int64 = rust\n    seed + 1\n",
        "namespace app\nseed int64\nconstant d int64 = rust\n    seed + 1\nseed = d\n",
    ] {
        let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "S2024", "{source}");
        assert_eq!(
            diagnostic.message, "namespace binding initialization has a dependency cycle",
            "{source}"
        );
    }
}

#[test]
fn inherited_field_types_are_invariant_across_units() {
    for (field, method, replacement) in [
        (
            "static n int",
            "static function set; value int\n        self::n = value",
            "static n float64",
        ),
        (
            "static n int",
            "static function set;\n        self::n = 5",
            "static n int|none",
        ),
        (
            "static n int",
            "static function set;\n        self::n = 5",
            "static n string",
        ),
        (
            "static n int",
            "static function get int;\n        return self::n",
            "static n float64",
        ),
        (
            "n int",
            "function get int;\n        return this.n",
            "n string",
        ),
    ] {
        let parent = format!(
            "namespace base\nclass root\n    {field}\n    {method}\nclass middle extends root\n"
        );
        let child = format!(
            "namespace app\nfrom /base import middle as parent\nclass child extends parent\n    {replacement}\n"
        );
        let failure = analyze(&package(
            true,
            &[("base.trn", &parent), ("child.trn", &child)],
        ))
        .unwrap_err();
        let error = &failure.diagnostics[0];
        assert_eq!(error.code, "T0063", "{replacement}: {failure:?}");
        assert!(
            error.message.contains("must keep the inherited type `int`"),
            "{failure:?}"
        );
        let span = error.primary.unwrap();
        assert_eq!(span.file, 1);
        assert_eq!(&child[span.start..span.end], replacement);
    }
}

#[test]
fn base_trait_conflicts_precede_subclass_field_checks() {
    let base = "namespace storage
trait a
    n int = 1
trait b
    n string = 'b'
class mid uses a, b
";
    let child = "namespace app
from /storage import mid
class child extends mid
    n string = 'c'
function main;
    c = instance child;
    print; c.n
";
    // Declaration order must not make either trait a provisional winner.
    let sources = [("base.trn", base), ("child.trn", child)];
    for (file, units) in [(0, sources), (1, [sources[1], sources[0]])] {
        let failure = analyze(&package(true, &units)).unwrap_err();
        let error = &failure.diagnostics[0];
        assert_eq!(error.code, "T0063", "{failure:?}");
        assert_eq!(
            error.message,
            "class `mid` inherits conflicting member `n` from traits a, b"
        );
        let span = error.primary.unwrap();
        assert_eq!(span.file, file);
        assert_eq!(span.start, base.find("class mid").unwrap());
    }

    let resolved = format!("{base}    n string = 'resolved'\n");
    analyze(&package(
        true,
        &[("child.trn", child), ("base.trn", &resolved)],
    ))
    .unwrap();
}

#[test]
fn transitive_trait_conflicts_precede_subclass_checks() {
    let traits = "namespace storage
trait a
    n int = 1
trait b
    n string = 'b'
trait c uses a, b
class mid uses c
";
    for (declaration, receiver) in [
        ("", "mid"),
        ("class child extends mid\n    n int = 2\n", "child"),
        ("class child extends mid\n    n string = 'c'\n", "child"),
    ] {
        let app = format!(
            "namespace app\nfrom /storage import mid\n{declaration}function main;\n    c = instance {receiver};\n    print; c.n\n"
        );
        let files = [("traits.trn", traits), ("app.trn", app.as_str())];
        for (file, sources) in [(0, files), (1, [files[1], files[0]])] {
            let failure = analyze(&package(true, &sources)).unwrap_err();
            let error = &failure.diagnostics[0];
            assert_eq!(error.code, "T0063", "{failure:?}");
            assert_eq!(
                error.message,
                "class `mid` inherits conflicting member `n` from traits a, b"
            );
            let span = error.primary.unwrap();
            assert_eq!(span.file, file);
            assert_eq!(span.start, traits.find("class mid").unwrap());
        }
    }

    let split = "namespace app
trait a
    n int = 1
trait b
    n string = 'b'
trait c uses a
trait d uses b
class mid uses c, d
function main;
    c = instance mid;
    n int = c.n
    print; n
";
    let failure = analyze(&package(true, &[("app.trn", split)])).unwrap_err();
    let error = &failure.diagnostics[0];
    assert_eq!(error.code, "T0063", "{failure:?}");
    assert_eq!(
        error.message,
        "class `mid` inherits conflicting member `n` from traits a, b"
    );
    assert_eq!(
        error.primary.unwrap().start,
        split.find("class mid").unwrap()
    );
}

#[test]
fn transitive_trait_members_resolve_and_deduplicate() {
    let traits = "namespace storage
trait a
    function value int;
        return 1
trait b
    function value int;
        return 2
trait c uses a
trait d uses a
";
    let conflict = "namespace app
from /storage import b, c
class mid uses c, b
";
    let failure = analyze(&package(
        true,
        &[("app.trn", conflict), ("traits.trn", traits)],
    ))
    .unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0063");
    assert_eq!(
        failure.diagnostics[0].message,
        "class `mid` inherits conflicting member `value` from traits a, b"
    );

    let resolved = "namespace app
from /storage import a, b, c, d
trait choice uses a, b
    function value int;
        return 3
class chosen uses choice
class diamond uses c, d
class final-choice uses c, b
    function value int;
        return 4
trait instance-state
    n string = 'instance'
trait constant-state
    constant n int = 1
class distinct uses instance-state, constant-state
function main;
    shared-origin = instance diamond;
    observed = shared-origin.value;
    state = instance distinct;
    instance-value = state.n
    class-value = distinct::n
    print; observed, instance-value, class-value
";
    let checked = analyze(&package(
        true,
        &[("app.trn", resolved), ("traits.trn", traits)],
    ))
    .unwrap();
    for (name, ty) in [
        ("observed", ScalarType::Int),
        ("instance-value", ScalarType::String),
        ("class-value", ScalarType::Int),
    ] {
        let binding = checked.units[0]
            .typed_bindings
            .iter()
            .find(|binding| binding.name == name)
            .unwrap();
        assert_eq!(binding.value_type, ValueType::Scalar(ty), "{name}");
    }
}

#[test]
fn cyclic_trait_composition_is_rejected_before_member_lookup() {
    let source = "namespace app
trait first uses second
trait second uses first
class combined uses first
";
    let failure = analyze(&package(true, &[("cycle.trn", source)])).unwrap_err();
    let error = &failure.diagnostics[0];
    assert_eq!(error.code, "T0054");
    assert!(error.message.contains("trait composition"));
    let span = error.primary.unwrap();
    assert!(source[span.start..span.end].starts_with("trait "));
}

#[test]
fn trait_fields_cannot_change_a_base_class_contract() {
    let storage = (
        "storage.trn",
        "namespace storage\ntrait state\n    n int\nclass base uses state\ntrait label\n    n string\n",
    );
    let source =
        "namespace app\nfrom /storage import base, label\nclass child extends base uses label\n";
    let failure = analyze(&package(true, &[storage, ("child.trn", source)])).unwrap_err();
    let error = &failure.diagnostics[0];
    assert_eq!(error.code, "T0063", "{failure:?}");
    assert_eq!(error.primary.unwrap().file, 1);
    assert_eq!(
        error.primary.unwrap().start,
        source.find("class child").unwrap()
    );

    // Only the final effective field matters. A separate static member
    // of the same name does not override the inherited instance field.
    let resolved = format!(
        "{source}    n int = 2
class separate extends child
    static n string = 'text'
function main;
    value = instance separate;
    count = value.n
    print; count, separate::n
"
    );
    let checked = analyze(&package(true, &[storage, ("child.trn", &resolved)])).unwrap();
    let count = checked.units[1]
        .typed_bindings
        .iter()
        .find(|binding| binding.name == "count")
        .unwrap();
    assert_eq!(count.value_type, ValueType::Scalar(ScalarType::Int));
}

#[test]
fn inherited_and_imported_constants_cannot_be_written() {
    let owner = ("root.trn", "namespace app\nconstant limit int = 10\n");
    for (scope, name) in [
        ("namespace app/server\nfunction main;", "limit"),
        (
            "namespace peer\nfrom /app import limit as bound\nfunction main;",
            "bound",
        ),
        (
            "namespace peer\nfunction main;\n    from /app import limit as bound",
            "bound",
        ),
        ("namespace peer\nfunction main;\n    import /app", "limit"),
    ] {
        for write in [
            format!("{name} = 11"),
            format!("(({name})) = 11"),
            format!("{name}++"),
        ] {
            let source = format!("{scope}\n    {write}\n");
            let failure = analyze(&package(true, &[owner, ("main.trn", &source)])).unwrap_err();
            let error = &failure.diagnostics[0];
            assert_eq!(error.code, "S2022", "{source}");
            let span = error.primary.unwrap();
            assert_eq!(span.file, 1);
            assert_eq!(span.start, source.rfind(name).unwrap(), "{source}");
            assert_eq!(&source[span.start..span.end], name);
        }
    }
}

#[test]
fn inner_binding_may_shadow_a_constant() {
    analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nconstant limit int = 10\nfunction main;\n  limit int = 11\n  limit = 12\n",
        )],
    ))
    .unwrap();
}

#[test]
fn ordinary_lookup_uses_namespace_and_prelude_tiers() {
    let analyzed = analyze(&package(
        true,
        &[
            (
                "parent.trn",
                "namespace app\nconstant parent-value = 1\nprotected constant inherited = 1\nprivate constant hidden = 1\n",
            ),
            (
                "child.trn",
                "namespace app/child\nconstant parent-value = 2\n",
            ),
            ("peer.trn", "namespace peer\n"),
        ],
    ))
    .unwrap();

    assert_eq!(
        analyzed
            .resolve_name("/app/child", "parent-value")
            .unwrap()
            .namespace,
        "/app/child"
    );
    assert!(analyzed.resolve_name("/app/child", "inherited").is_some());
    assert!(analyzed.resolve_name("/app", "hidden").is_some());
    assert!(analyzed.resolve_name("/app/child", "hidden").is_none());
    assert!(analyzed.resolve_name("/peer", "hidden").is_none());
    assert!(analyzed.resolve_name("/peer", "parent-value").is_none());
    assert!(analyzed.resolve_name("/peer", "print").is_some());
}

#[test]
fn lexical_scopes_resolve_parameters_bindings_and_object_imports() {
    let source = concat!(
        "namespace app\n",
        "function render; argument int\n",
        "  from /core/output import print as local-print\n",
        "  value = argument\n",
        "  if true\n",
        "    inner = value\n",
        "    local-print; inner\n",
    );
    let analyzed = analyze(&package(true, &[("main.trn", source)])).unwrap();
    let unit = &analyzed.units[0];
    let inner_offset = source.find("inner =").unwrap();
    let value_offset = source.find("value =").unwrap();

    assert!(
        analyzed
            .resolve_name_at(unit, value_offset, "argument")
            .is_some()
    );
    assert!(
        analyzed
            .resolve_name_at(unit, inner_offset, "value")
            .is_some()
    );
    assert!(
        analyzed
            .resolve_name_at(unit, value_offset, "inner")
            .is_none()
    );
    assert!(
        analyzed
            .resolve_name_at(unit, inner_offset, "local-print")
            .is_some()
    );
    let inner_read = source.find("local-print; inner").unwrap() + "local-print; ".len();
    assert!(
        analyzed
            .resolve_name_at(unit, inner_read, "inner")
            .is_some()
    );
}

#[test]
fn names_resolve_to_function_variables_after_control_flow_bodies() {
    let source = "namespace app\nfunction main;\n  if true\n    nested int = 1\n  print; nested\n";
    let analyzed = analyze(&package(true, &[("main.trn", source)])).unwrap();
    let unit = &analyzed.units[0];
    let declaration = source.find("nested int").unwrap();
    let use_position = source.rfind("nested").unwrap();
    let resolved = analyzed
        .resolve_name_at(unit, use_position, "nested")
        .unwrap();
    assert_eq!(
        resolved.declaration_span.map(|span| span.start),
        Some(declaration)
    );
}

#[test]
fn duplicate_parameters_and_same_scope_bindings_are_rejected() {
    for source in [
        "namespace app\nfunction run; value int, value int\n",
        "namespace app\nconstant value int = 1\nfunction run; value int, value int\n",
        "namespace app\nfunction run;\n  private value = 1\n  private value = 2\n",
    ] {
        let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "S2012");
    }
}

#[test]
fn a_type_alias_can_annotate_a_binding_named_global() {
    let source = concat!(
        "namespace app\nfrom /core/types import int as count\n",
        "function main;\n    global count = 1\n    print; global\n",
    );
    let analyzed = analyze(&package(true, &[("main.trn", source)])).unwrap();
    let symbol = analyzed
        .resolve_name_at(
            &analyzed.units[0],
            source.rfind("global").unwrap(),
            "global",
        )
        .unwrap();
    assert_eq!(symbol.kind, SymbolKind::Binding);
    assert_eq!(
        symbol.declaration_span.unwrap().start,
        source.find("global").unwrap()
    );
    assert!(analyzed.resolve_name("/app", "global").is_none());
    assert_eq!(
        analyzed.resolve_name("/app", "count").unwrap().kind,
        SymbolKind::TypeDescriptor
    );
}

#[test]
fn nested_dot_prefixed_declarations_are_rejected_syntactically() {
    let failure = analyze(&package(
        false,
        &[("main.trn", "namespace app\nfunction run;\n  .thing = 1\n")],
    ))
    .unwrap_err();

    assert_eq!(failure.diagnostics[0].code, "S1017");
}

#[test]
fn imports_report_inaccessible_exports_consistently_at_every_scope() {
    for consumer in [
        "namespace unrelated\nfrom /hidden import item\n",
        "namespace unrelated\nfunction run;\n  from /hidden import item\n",
    ] {
        let failure = analyze(&package(
            false,
            &[
                (
                    "hidden.trn",
                    "namespace hidden\nprotected constant item = 1\n",
                ),
                ("consumer.trn", consumer),
            ],
        ))
        .unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "S2010");
    }
}

#[test]
fn imported_fixed_width_objects_remain_canonical_type_descriptors() {
    let analyzed = analyze(&package(
        false,
        &[(
            "main.trn",
            "namespace app\nfrom /core/types import int8, uint128, float32\n",
        )],
    ))
    .unwrap();

    for name in ["int8", "uint128", "float32"] {
        let descriptor = analyzed.symbol("/app", name).unwrap();
        assert_eq!(descriptor.kind, SymbolKind::TypeDescriptor);
        assert_eq!(descriptor.identity, format!("/core/types::{name}"));
        assert_eq!(
            descriptor.descriptor_identity(),
            Some(descriptor.identity.as_str())
        );
    }
}

#[test]
fn infers_core_literal_types_and_checks_fixed_width_destinations() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "count = 42\n",
                "enabled = true\n",
                "message = 'ready'\n",
                "minimum int8 = -128\n",
            ),
        )],
    ))
    .unwrap();

    let bindings = &analyzed.units[0].typed_bindings;
    for (name, ty) in [
        ("count", ScalarType::Int),
        ("enabled", ScalarType::Bool),
        ("message", ScalarType::String),
        ("minimum", ScalarType::Int8),
    ] {
        assert_eq!(
            bindings
                .iter()
                .find(|binding| binding.name == name)
                .unwrap()
                .value_type,
            ValueType::Scalar(ty)
        );
    }
}

#[test]
fn imported_descriptor_aliases_drive_explicit_binding_types() {
    let analyzed = analyze(&package(
        false,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "from /core/types import uint8 as byte\n",
                "maximum byte = 255\n",
            ),
        )],
    ))
    .unwrap();

    let bindings = &analyzed.units[0].typed_bindings;
    assert_eq!(
        bindings
            .iter()
            .find(|binding| binding.name == "maximum")
            .unwrap()
            .value_type,
        ValueType::Scalar(ScalarType::Uint8)
    );
}

#[test]
fn rejects_out_of_range_integer_constants_at_the_initializer() {
    let failure = analyze(&package(
        true,
        &[("main.trn", "namespace app\nconstant value int8 = 128\n")],
    ))
    .unwrap_err();

    assert_eq!(failure.diagnostics[0].code, "T0003");
    assert_eq!(
        failure.diagnostics[0].message,
        "constant `128` is outside the range of `int8`"
    );
}

#[test]
fn records_typed_parameters_defaults_and_return_contracts() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "function connect bool; host string, retries int = 2\n",
                "  return true\n",
            ),
        )],
    ))
    .unwrap();

    let contract = &analyzed.units[0].functions[0];
    assert_eq!(contract.name, "connect");
    assert_eq!(
        contract.return_type,
        Some(ValueType::Scalar(ScalarType::Bool))
    );
    assert_eq!(
        contract.parameters[0].value_type,
        Some(ValueType::Scalar(ScalarType::String))
    );
    assert!(!contract.parameters[0].optional);
    assert_eq!(
        contract.parameters[1].value_type,
        Some(ValueType::Scalar(ScalarType::Int))
    );
    assert!(contract.parameters[1].optional);
}

#[test]
fn imported_descriptor_aliases_resolve_function_contracts() {
    let analyzed = analyze(&package(
        false,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "from /core/types import uint8 as byte\n",
                "function identity byte; value byte\n",
                "  return value\n",
            ),
        )],
    ))
    .unwrap();

    let contract = &analyzed.units[0].functions[0];
    assert_eq!(
        contract.return_type,
        Some(ValueType::Scalar(ScalarType::Uint8))
    );
    assert_eq!(
        contract.parameters[0].value_type,
        Some(ValueType::Scalar(ScalarType::Uint8))
    );

    let failure = analyze(&package(
        false,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "from /core/types import uint8\n",
                "function identity byte; value byte\n",
                "  return value\n",
                "byte = uint8\n",
            ),
        )],
    ))
    .unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0001");
}

#[test]
fn rejects_required_parameters_after_optional_parameters() {
    let failure = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction connect; timeout int = 2, host string\n",
        )],
    ))
    .unwrap_err();

    assert_eq!(failure.diagnostics[0].code, "T0005");
}

#[test]
fn rejects_defaults_incompatible_with_parameter_types() {
    let failure = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction connect; timeout bool = 2\n",
        )],
    ))
    .unwrap_err();

    assert_eq!(failure.diagnostics[0].code, "T0006");
}

#[test]
fn accepts_reads_after_unconditional_assignment() {
    analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  value int\n  value = 1\n  result = value\n",
        )],
    ))
    .unwrap();
}

#[test]
fn rejects_reads_before_assignment() {
    let failure = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  value int\n  result = value\n",
        )],
    ))
    .unwrap_err();

    assert_eq!(failure.diagnostics[0].code, "T0007");
}

#[test]
fn loop_carried_body_names_use_canonical_uncertain_read_facts() {
    for source in [
        "namespace app\nfunction main;\n  for current in 'ab'\n    print; item\n    item = current\n",
        "namespace app\nfunction main;\n  choose = true\n  while choose\n    print; item\n    item = 'a'\n    choose = false\n    continue\n",
    ] {
        let analyzed = analyze(&package(true, &[("main.trn", source)])).unwrap();
        let unit = &analyzed.units[0];
        let offset = source.find("print; item").unwrap() + "print; ".len();
        let key = (unit.source.id(), offset, offset + "item".len());
        assert_eq!(
            unit.flow_availability.get(&key),
            Some(&terrane_compiler::semantics::FlowAvailability::MayBeUnassigned)
        );
        let binding = unit
            .typed_bindings
            .iter()
            .find(|binding| binding.name == "item")
            .unwrap();
        assert_eq!(unit.flow_binding_ids.get(&key), Some(&binding.span));
        assert_eq!(
            analyzed
                .resolve_name_at(unit, offset, "item")
                .unwrap()
                .declaration_span,
            Some(binding.span)
        );
    }
}

#[test]
fn loop_carried_reads_infer_earlier_rhs_binding_types() {
    let source = "namespace app\nfunction main;\n  first = true\n  for current in 'abc'\n    if not first\n      observed = item\n      print; observed\n    item = current\n    first = false\n";
    let analyzed = analyze(&package(true, &[("main.trn", source)])).unwrap();
    let unit = &analyzed.units[0];
    let observed = unit
        .typed_bindings
        .iter()
        .find(|binding| binding.name == "observed")
        .unwrap();
    assert_eq!(observed.value_type, ValueType::Scalar(ScalarType::String));
    let offset = source.find("print; observed").unwrap() + "print; ".len();
    let key = (unit.source.id(), offset, offset + "observed".len());
    assert_eq!(unit.flow_binding_ids.get(&key), Some(&observed.span));
    assert_eq!(
        unit.flow_availability.get(&key),
        Some(&terrane_compiler::semantics::FlowAvailability::DefinitelyAssigned)
    );
}

#[test]
fn collection_for_targets_use_element_types_and_validate_the_input() {
    let wrong_argument = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction consume; item int\nfunction main;\n  text string = 'ab'\n  for value in text\n    consume; value\n",
        )],
    ))
    .unwrap_err();
    assert_eq!(wrong_argument.diagnostics[0].code, "T0012");

    let wrong_collection = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  value int = 1\n  for value in value\n    item = value\n",
        )],
    ))
    .unwrap_err();
    assert_eq!(wrong_collection.diagnostics[0].code, "T0016");
}

#[test]
fn untyped_assignment_preserves_the_existing_lexical_binding_type() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  value int8 = 1\n  value = 2\n  after = value\n",
        )],
    ))
    .unwrap();
    let bindings = &analyzed.units[0].typed_bindings;
    assert_eq!(
        bindings
            .iter()
            .filter(|binding| binding.name == "value")
            .map(|binding| binding.value_type.clone())
            .collect::<Vec<_>>(),
        [ValueType::Scalar(ScalarType::Int8)]
    );
    assert_eq!(
        bindings
            .iter()
            .find(|binding| binding.name == "after")
            .unwrap()
            .value_type,
        ValueType::Scalar(ScalarType::Int8)
    );
}

#[test]
fn plain_assignment_preserves_a_conditional_object_type() {
    let source = "namespace app
class first
    caption string = 'first'
class second
    caption string = 'second'
function test; initialize bool
    if initialize
        item = instance first;
    item = instance second;
    print; item.caption
";
    for source in [source, &source.replace("item =", "((item)) =")] {
        let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0002");
        assert!(failure.diagnostics[0].message.contains("`item` requires"));
    }
}

#[test]
fn optional_reassignment_checks_constructor_and_method_results() {
    for (setup, target, value) in [
        ("", "p", "instance other;"),
        ("", "((p))", "other::make;"),
        // The callback's parameter stops shadowing the optional at the dedent.
        (
            "    read = function int; p other\n        return p.n\n",
            "p",
            "other::make;",
        ),
    ] {
        let source = format!(
            "namespace probe
class item
    n int = 1
class other
    n int = 2
    static function make other;
        return instance other;
function main;
    p item|none = none
{setup}    {target} = {value}
    print; p == none
"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "T0002", "{source}");
        assert_eq!(
            diagnostic.message,
            "`p` requires `item|none`, found `other`"
        );
        let span = diagnostic.primary.unwrap();
        assert_eq!(&source[span.start..span.end], value);
    }
}

#[test]
fn integer_literals_may_assign_only_when_representable() {
    analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  value int8\n  value = 127\n",
        )],
    ))
    .unwrap();

    let failure = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  value int8\n  value = 128\n",
        )],
    ))
    .unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0003");
}

#[test]
fn types_canonical_integer_coercion_family() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "from /core/types import int8, int16, uint8\n",
                "function main;\n",
                "  value int = 300\n",
                "  exact = value.coerce; int16\n",
                "  checked = value.coerce.checked; int8\n",
                "  wrapped = value.coerce.wrap; uint8\n",
                "  saturated = value.coerce.saturate; uint8\n",
            ),
        )],
    ))
    .unwrap();
    let bindings = &analyzed.units[0].typed_bindings;
    let type_of = |name| {
        bindings
            .iter()
            .find(|binding| binding.name == name)
            .unwrap()
            .value_type
            .clone()
    };

    assert_eq!(type_of("exact"), ValueType::Scalar(ScalarType::Int16));
    assert_eq!(
        type_of("checked"),
        ValueType::Optional(Box::new(ValueType::Scalar(ScalarType::Int8)))
    );
    assert_eq!(type_of("wrapped"), ValueType::Scalar(ScalarType::Uint8));
    assert_eq!(type_of("saturated"), ValueType::Scalar(ScalarType::Uint8));
}

#[test]
fn types_default_float_coercion_destination_as_float64() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  value int = 1\n  converted = value.coerce; float\n",
        )],
    ))
    .unwrap();
    let converted = analyzed.units[0]
        .typed_bindings
        .iter()
        .find(|binding| binding.name == "converted")
        .unwrap();
    assert_eq!(converted.value_type, ValueType::Scalar(ScalarType::Float64));
}

#[test]
fn rejects_unsupported_adaptive_integer_coercion_forms() {
    for expression in ["value.coerce.wrap; int", "value.coerce.checked; int"] {
        let failure = analyze(&package(
            true,
            &[(
                "main.trn",
                &format!(
                    "namespace app\nfunction main;\n  value int = 1\n  converted = {expression}\n"
                ),
            )],
        ))
        .unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0010");
    }
}

#[test]
fn rejects_obsolete_flat_integer_coercion_members() {
    for member in ["checked-coerce", "wrapping-coerce", "saturating-coerce"] {
        let failure = analyze(&package(
            true,
            &[(
                "main.trn",
                &format!(
                    "namespace app\nfunction main;\n  value int = 1\n  converted = value.{member}; int\n"
                ),
            )],
        ))
        .unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0017");
    }
}

#[test]
fn rejects_unbound_integer_coercion_family() {
    let failure = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  value int = 1\n  family = value.coerce\n",
        )],
    ))
    .unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0018");
}

#[test]
fn rejects_nested_and_escaped_coercion_family_shapes() {
    for expression in [
        "value.coerce.clamp; int8",
        "value.coerce.wrap.checked; int8",
        "value.coerce.checked.wrap; int8",
        "value.coerce.clamp.wrap; int8",
    ] {
        let failure = analyze(&package(
            true,
            &[(
                "main.trn",
                &format!(
                    "namespace app\nfrom /core/types import int8\nfunction main;\n  value int = 1\n  converted = {expression}\n"
                ),
            )],
        ))
        .unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0010");
        assert_eq!(
            failure.diagnostics[0].message,
            format!(
                "`{}` is not an available coercion policy",
                expression
                    .split_once("; ")
                    .map_or(expression, |(callee, _)| callee)
                    .trim_start_matches("value")
            )
        );
    }

    for expression in ["value.coerce.checked", "value.coerce.wrap + 1"] {
        let failure = analyze(&package(
            true,
            &[(
                "main.trn",
                &format!(
                    "namespace app\nfunction main;\n  value int = 1\n  converted = {expression}\n"
                ),
            )],
        ))
        .unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0018");
    }
}

#[test]
fn validates_calls_inside_coercion_receivers() {
    for arguments in ["'text'", "1, 2"] {
        let failure = analyze(&package(
            true,
            &[(
                "main.trn",
                &format!(
                    "namespace app\nfrom /core/types import int8\nfunction observed int; item int\n  return item\nfunction main;\n  converted = (observed; {arguments}).coerce; int8\n"
                ),
            )],
        ))
        .unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0012");
    }
}

#[test]
fn infers_cross_unit_call_results_before_binding_types() {
    let analyzed = analyze(&package(
        true,
        &[
            (
                "helper.trn",
                "namespace app\nfunction helper int;\n  return 300\n",
            ),
            (
                "main.trn",
                "namespace app\nfrom /core/types import uint8\nfunction main;\n  value = (helper;).coerce.wrap; uint8\n",
            ),
        ],
    ))
    .unwrap();
    assert_eq!(
        analyzed.units[1]
            .typed_bindings
            .iter()
            .find(|binding| binding.name == "value")
            .unwrap()
            .value_type,
        ValueType::Scalar(ScalarType::Uint8)
    );
}

#[test]
fn function_parameters_are_in_scope_during_binding_analysis() {
    analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "from /core/types import int8 as tiny\n",
                "function convert int8; item int\n",
                "  result int8\n",
                "  result = item.coerce; tiny\n",
                "  return result\n",
            ),
        )],
    ))
    .unwrap();
}

#[test]
fn types_valid_unary_binary_and_comparison_operators() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "function main;\n",
                "  count = 5\n",
                "  negative = -count\n",
                "  mask = ~count\n",
                "  sum = count + 2\n",
                "  shifted = count << 1\n",
                "  ordered = count >= 2\n",
                "  selected = true and false\n",
            ),
        )],
    ))
    .unwrap();
    let bindings = &analyzed.units[0].typed_bindings;
    for name in ["negative", "mask", "sum", "shifted"] {
        assert_eq!(
            bindings
                .iter()
                .find(|binding| binding.name == name)
                .unwrap()
                .value_type,
            ValueType::Scalar(ScalarType::Int)
        );
    }
    for name in ["ordered", "selected"] {
        assert_eq!(
            bindings
                .iter()
                .find(|binding| binding.name == name)
                .unwrap()
                .value_type,
            ValueType::Scalar(ScalarType::Bool)
        );
    }
}

#[test]
fn string_length_has_integer_type_and_rejects_other_receivers() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  text = 'Terrane'\n  size = text.length\n",
        )],
    ))
    .unwrap();
    assert_eq!(
        analyzed.units[0]
            .typed_bindings
            .iter()
            .find(|binding| binding.name == "size")
            .unwrap()
            .value_type,
        ValueType::Scalar(ScalarType::Int)
    );

    let failure = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  count = 1\n  size = count.length\n",
        )],
    ))
    .unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0013");
    assert_eq!(
        failure.diagnostics[0].message,
        "`.length` requires `string`, `bytes`, or a collection, found `int`"
    );
}

#[test]
fn type_membership_is_boolean_in_bindings_and_conditions() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "function main;\n",
                "  value = 1\n",
                "  selected = value is a int\n",
                "  if value is a int\n",
                "    return\n",
            ),
        )],
    ))
    .unwrap();
    assert_eq!(
        analyzed.units[0]
            .typed_bindings
            .iter()
            .find(|binding| binding.name == "selected")
            .unwrap()
            .value_type,
        ValueType::Scalar(ScalarType::Bool)
    );
}

#[test]
fn identity_accepts_typed_scalars_and_canonical_descriptors() {
    let analyzed = analyze(&package(
        false,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "from /core/types import int8 as byte\n",
                "function produce;\n",
                "same-type = byte is byte\n",
                "value = 1\n",
                "same-value = value is value\n",
                "same-result = (produce;) is (produce;)\n",
            ),
        )],
    ))
    .unwrap();
    for name in ["same-type", "same-value", "same-result"] {
        assert_eq!(
            analyzed.units[0]
                .typed_bindings
                .iter()
                .find(|binding| binding.name == name)
                .unwrap()
                .value_type,
            ValueType::Scalar(ScalarType::Bool)
        );
    }
}

#[test]
fn rejects_operators_with_incompatible_scalar_operands() {
    for source in [
        "namespace app\nfunction main;\n  value = true + false\n",
        "namespace app\nfunction main;\n  value = ~'text'\n",
        "namespace app\nfunction main;\n  value = 1 and 2\n",
        "namespace app\nfunction main;\n  value = 1 == true\n",
    ] {
        let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0011");
    }
}

#[test]
fn binds_positional_named_and_default_arguments() {
    analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "function render; title string, count int, enabled bool = true\n",
                "function main;\n",
                "  render; 'items', enabled=false, count=3\n",
                "  render; 'empty', 0\n",
            ),
        )],
    ))
    .unwrap();
}

#[test]
fn reordered_arguments_borrow_and_transfer_the_selected_resource() {
    for (call, later_use, error) in [
        ("send; output = second, view = first", "first", None),
        (
            "send; view = first, output = second",
            "second",
            Some("T0058"),
        ),
        (
            "send; output = second, view = first",
            "second",
            Some("T0058"),
        ),
        (
            "send; output = second, view = second",
            "first",
            Some("T0058"),
        ),
    ] {
        let source = format!(
            "namespace app
from /core/streams import byte-writer, stdout
function send; view ref byte-writer, output byte-writer
    return
function inspect; value ref byte-writer
    return
function main;
    first = stdout;
    second = stdout;
    {call}
    inspect; {later_use}
"
        );
        let result = analyze(&package(true, &[("main.trn", &source)]));
        assert_eq!(
            result
                .as_ref()
                .err()
                .map(|failure| failure.diagnostics[0].code.as_ref()),
            error,
            "{call}; {later_use}: {result:?}"
        );
    }
}

#[test]
fn rejects_invalid_function_argument_binding() {
    let cases = [
        "render; enabled=true, 'items', count=3",
        "render; 'items', count=3, count=4",
        "render; 'items', missing=3",
        "render; 'items'",
        "render; 'items', 3, true, false",
    ];
    for call in cases {
        let source = format!(
            "namespace app\nfunction render; title string, count int, enabled bool = true\nfunction main;\n  {call}\n"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0012", "{call}");
    }
}

#[test]
fn rejects_statically_incompatible_typed_arguments() {
    for call in ["consume; true", "consume; value"] {
        let source = format!(
            "namespace app\nfunction consume; item int\nfunction main;\n  value = 'text'\n  {call}\n"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0012", "{call}");
        assert!(
            failure.diagnostics[0].message.contains("expected `int`"),
            "{call}"
        );
    }
}

#[test]
fn rejects_function_results_assigned_to_incompatible_scalar_types() {
    let failure = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction enabled bool;\n  return true\nfunction main;\n  count int = enabled;\n",
        )],
    ))
    .unwrap_err();

    assert_eq!(failure.diagnostics[0].code, "T0002");
    assert_eq!(
        failure.diagnostics[0].message,
        "cannot assign `bool` to `count` of type `int`"
    );
}

#[test]
fn typed_call_checks_follow_callee_and_argument_scope() {
    let parameter_failure = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction consume; item int\nfunction probe; value bool\n  consume = false\n  consume; value\n",
        )],
    ))
    .unwrap_err();
    assert_eq!(parameter_failure.diagnostics[0].code, "T0012");

    analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "constant value = 1\n",
                "function consume; item int\n",
                "function main;\n",
                "  consume = false\n",
                "  consume; value\n",
            ),
        )],
    ))
    .unwrap();
}

#[test]
fn typed_call_checks_cross_source_unit_contracts() {
    let failure = analyze(&package(
        true,
        &[
            ("api.trn", "namespace app\nfunction consume; item int\n"),
            (
                "main.trn",
                "namespace app\nfunction main;\n  consume; 'text'\n",
            ),
        ],
    ))
    .unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0012");
}

#[test]
fn preserves_calls_member_access_and_dot_objects_as_distinct_forms() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "from /core/output import print as renderer\n",
                "function consume; item\n",
                "function main;\n",
                "  text = 'hello'\n",
                "  text.trim;\n",
                "  consume; renderer\n",
                "  renderer;\n",
            ),
        )],
    ))
    .unwrap();
    let root = &analyzed.units[0].tree.root;
    assert!(contains_kind(root, SyntaxKind::MemberExpression));
    assert_eq!(
        count_kind(root, SyntaxKind::CallExpression),
        3,
        "member and ordinary calls remain explicit call nodes"
    );
}

#[test]
fn checks_control_flow_and_records_unreachable_statements() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "function choose bool; ready bool\n",
                "  if ready\n",
                "    return true\n",
                "  else\n",
                "    return false\n",
                "  unreachable = 1\n",
                "function count;\n",
                "  value int = 1\n",
                "  while true\n",
                "    value++\n",
                "    break\n",
            ),
        )],
    ))
    .unwrap();
    assert_eq!(analyzed.units[0].unreachable_spans.len(), 1);
}

#[test]
fn rejects_invalid_control_flow_contracts() {
    for (source, code) in [
        (
            "namespace app\nfunction choose bool; ready bool\n  if ready\n    return true\n",
            "T0015",
        ),
        (
            "namespace app\nfunction main;\n  if 1\n    return\n",
            "T0014",
        ),
        ("namespace app\nfunction main;\n  break\n", "T0014"),
        (
            "namespace app\nfunction main;\n  value string = 'x'\n  value++\n",
            "T0014",
        ),
        (
            "namespace app\nfunction choose bool;\n  return 1\n",
            "T0015",
        ),
    ] {
        let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, code, "{source}");
    }
}

#[test]
fn limits_collection_iteration_to_single_target_strings() {
    analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction main;\n  text string = 'abc'\n  for character in text\n    continue\n",
        )],
    ))
    .unwrap();
    for source in [
        "namespace app\nfunction main;\n  count int = 3\n  for value in count\n    continue\n",
        "namespace app\nfunction main;\n  text string = 'abc'\n  for index, character in text\n    continue\n",
    ] {
        let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0016");
    }
}

#[test]
fn indexed_reads_reject_unavailable_snapshots() {
    for (result, collection, read) in [
        ("Box of T", "list of Box of T", "items[0]"),
        ("Box of T", "list of Box of Box of T", "(items[0]).value"),
        (
            "int",
            "shared ref list of Box of T",
            "items[(selector;)].number",
        ),
        (
            "int",
            "shared ref list of Box of T",
            "items[(selector;)].read-number;",
        ),
        (
            "int",
            "shared ref list of Box of Box of T",
            "items[(selector;)].value.read-number;",
        ),
    ] {
        let source = format!(
            "namespace app
from /core/collections import list
class Box of (T)
    value T
    number int = 1
    function construct; value T
        this.value = move value
    function read-number int;
        return this.number
function selector int;
    return 0
function read of (T) {result}; items {collection}
    return {read}
function main;
    print; 1
"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0135", "{read}: {failure:?}");
    }
}

#[test]
fn resource_iteration_rejects_returned_and_stored_item_loans() {
    for (use_site, code) in [
        ("view = borrow; output", "T0135"),
        ("keep; value = output, destination = saved", "T0135"),
        ("reader = borrow\n        view = reader; output", "T0135"),
        ("writer = keep\n        writer; saved, output", "T0135"),
        ("pending = inspect; output", "T0135"),
        ("take; output", "T0012"),
        ("consumer = take\n        consumer; output", "T0012"),
    ] {
        let source = format!(
            "namespace app
from /core/collections import list
from /core/streams import byte-writer, stdout
function take; value byte-writer
    return
function borrow ref byte-writer; value ref byte-writer
    return value
function keep; destination mutable ref list of ref byte-writer, value ref byte-writer
    destination.append; value
async function inspect; value ref byte-writer
    print; 'inspect'
function main;
    outputs list of byte-writer = list; (stdout;)
    saved list of ref byte-writer = list
    for output in outputs
        {use_site}
"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, code, "{use_site}: {failure:?}");
        if code == "T0012" {
            assert!(
                diagnostic.message.contains("found `ref byte-writer`"),
                "{use_site}: {failure:?}"
            );
        }
    }
    for (use_site, code) in [
        ("for item in items\n        view = item.view;", "T0135"),
        ("for item in items\n        item.stash; saved", "T0135"),
        ("for item in items\n        item.rename;", "T0147"),
        ("for item in items\n        item.finish;", "T0135"),
        ("view = items[0].view;", "T0135"),
        ("items[0].stash; saved", "T0135"),
        ("items[0].rename;", "T0135"),
        ("items[0].finish;", "T0135"),
        ("items[0].report; owner = items", "T0149"),
    ] {
        let source = format!(
            "namespace app
from /core/collections import list
from /core/streams import byte-writer, stdout
class marker
    output byte-writer = stdout;
    name string = 'original'
    function view list of ref string;
        loan = ref this.name
        return list; loan
    function stash; saved mutable ref list of ref string
        loan = ref this.name
        saved.append; loan
    function report; owner mutable ref list of marker
        print; this.name
    mutable function rename;
        this.name = 'changed'
    consuming function finish;
        print; this.name
function main;
    items list of marker = list; (instance marker;)
    saved list of ref string = list
    {use_site}
"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, code, "{use_site}: {failure:?}");
    }
}

#[test]
fn records_left_to_right_calls_and_short_circuit_boundaries() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "function first bool;\n",
                "  return true\n",
                "function second bool;\n",
                "  return false\n",
                "function main;\n",
                "  first;\n",
                "  second;\n",
                "  ready bool = true and false\n",
            ),
        )],
    ))
    .unwrap();
    let unit = &analyzed.units[0];
    let calls = unit
        .evaluation_steps
        .iter()
        .filter(|step| step.kind == EvaluationKind::Call)
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 2);
    assert!(unit.source.text()[calls[0].span.start..calls[0].span.end].contains("first"));
    assert!(!calls[0].conditional);
    assert!(unit.source.text()[calls[1].span.start..calls[1].span.end].contains("second"));
    assert!(!calls[1].conditional);
    let boundary = unit
        .evaluation_steps
        .iter()
        .find(|step| step.kind == EvaluationKind::ShortCircuitRhs)
        .unwrap();
    assert_eq!(
        &unit.source.text()[boundary.span.start..boundary.span.end],
        "false"
    );
    assert!(boundary.conditional);
}

#[test]
fn records_mutability_against_resolved_binding_identity() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            concat!(
                "namespace app\n",
                "value = 1\n",
                "function main;\n",
                "  value int = 2\n",
                "  if true\n",
                "    value = 3\n",
            ),
        )],
    ))
    .unwrap();
    let values = analyzed.units[0]
        .typed_bindings
        .iter()
        .filter(|binding| binding.name == "value")
        .map(|binding| binding.mutable)
        .collect::<Vec<_>>();

    assert_eq!(values, [false, true]);
}

#[test]
fn validates_namespace_segments() {
    for (source, code, message, help) in [
        (
            "namespace My-App\n",
            "S2018",
            "invalid namespace segment `My-App`",
            "use `my-app`",
        ),
        (
            "namespace con\n",
            "S2019",
            "namespace segment `con` is reserved",
            "choose a different name, such as `con-app`",
        ),
    ] {
        let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, code);
        assert!(diagnostic.message.contains(message), "{source}");
        assert_eq!(diagnostic.help.as_deref(), Some(help), "{source}");
    }
}

#[test]
fn resolves_slash_separated_root_and_nested_parent_paths() {
    let analyzed = analyze(&package(
        false,
        &[
            (
                "exports.trn",
                "namespace parent/shared\npublic constant item = 1\n",
            ),
            (
                "consumer.trn",
                "namespace parent/child/grandchild\nfrom ../../shared import item\n",
            ),
        ],
    ))
    .unwrap();

    assert_eq!(
        analyzed
            .symbol("/parent/child/grandchild", "item")
            .unwrap()
            .identity,
        "/parent/shared::item"
    );
}

#[test]
fn temporary_reads_require_nonretaining_destinations() {
    for use_site in [
        "view = borrow; (make;)",
        "reader = borrow\n    view = reader; 'temp'",
        "views = retain; 'temp'",
        "keep; item = 'temp', writer = saved",
        "store = keep\n    store; saved, 'temp'",
        "change; (make;)",
        "pending = inspect; 'temp'\n    await pending",
        "reader = inspect\n    pending = reader; (make;)\n    await pending",
        "select\n        case await (inspect; 'temp')\n            print; 'first'\n        case await (inspect; 'other')\n            print; 'second'",
    ] {
        let source = format!(
            "namespace app
from /core/collections import list
function make string;
    return 'temp'
function borrow ref string; value ref string
    return value
function retain list of ref string; value ref string
    return list; value
function keep; writer mutable ref list of ref string, item ref string
    writer.append; item
function change; value mutable ref string
    value = 'changed'
async function inspect; value ref string
    print; value
async function main;
    saved list of ref string = list
    {use_site}
"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        assert_eq!(
            failure.diagnostics[0].code, "T0064",
            "{use_site}: {failure:?}"
        );
    }

    let failure = analyze(&package(
        true,
        &[
            (
                "contracts.trn",
                "namespace contracts
from /core/collections import list
class parent
    items list of ref string = list
    mutable function keep; value ref string
        return
",
            ),
            (
                "child.trn",
                "namespace implementations
from /contracts import parent
class child extends parent
    mutable function keep; value ref string
        this.items.append; value
function make-parent parent;
    return instance child;
",
            ),
            (
                "main.trn",
                "namespace app
from /implementations import make-parent
function main;
    receiver = make-parent;
    receiver.keep; 'temporary'
    print; receiver.items[0]
",
            ),
        ],
    ))
    .unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0064", "{failure:?}");
}

#[test]
fn temporary_reads_follow_the_selected_shadowed_helper() {
    let source = "namespace app
from /core/collections import list
function make string;
    return 'temp'
function keep; writer mutable ref list of ref string, value ref string
    writer.append; value
function observe; writer mutable ref list of ref string, value ref string
    print; writer.length, value
function through-callable; writer mutable ref list of ref string, value ref string
    keep = observe
    keep; writer, value
function through-name; writer mutable ref list of ref string, value ref string
    keep = 0
    print; keep
    keep; value = value, writer = writer
function main;
    storage list of ref string = list
    through-callable; storage, 'observed'
    through-name; storage, (make;)
    print; storage[0]
";
    let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
    let diagnostic = &failure.diagnostics[0];
    assert_eq!(diagnostic.code, "T0064", "{failure:?}");
    let span = diagnostic.primary.unwrap();
    assert!(
        source[span.start..span.end].contains("make;"),
        "{failure:?}"
    );
}

#[test]
fn shadowed_helper_results_retain_only_the_selected_lender() {
    // A borrowed closure needs loan summaries before call validation.
    let source = "namespace app
from /core/collections import list
function choose list of ref string; kept ref string, seen ref string
    show = function;
        print; seen
    show;
    return list; kept
function relay; writer mutable ref list of ref string, first ref string, second ref string
    choose = 0
    print; choose
    writer = choose; seen = second, kept = first
function main;
    stable = 'bound'
    storage list of ref string = list
    relay; storage, stable, 'observed'
    relay; storage, 'retained', stable
    print; storage[0]
";
    let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
    let diagnostic = &failure.diagnostics[0];
    assert_eq!(diagnostic.code, "T0064", "{failure:?}");
    assert_eq!(
        diagnostic.primary.unwrap().start,
        source.find("'retained'").unwrap(),
        "{failure:?}"
    );
}

#[test]
fn mutable_reference_cannot_upgrade_a_readonly_reference() {
    let source = "namespace app\nfunction main;\n  value = 1\n  value = 2\n  borrowed = ref value\n  exclusive = mutable ref borrowed\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0148");
}

#[test]
fn mutable_reference_rejects_owner_access_while_a_loan_is_live() {
    let source = "namespace app\nfunction main;\n  value = 1\n  value = 2\n  borrowed = mutable ref value\n  value = 3\n  borrowed = 4\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0149");
}

#[test]
fn mutable_reference_rejects_a_second_live_exclusive_loan() {
    let source = "namespace app\nfunction main;\n  value = 1\n  value = 2\n  first = mutable ref value\n  second = mutable ref value\n  first = 3\n  second = 4\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0149");
}

#[test]
fn mutable_reference_rejects_a_live_read_only_owner_alias() {
    let source = "namespace app\nfunction observe int; value ref int\n  return value\nfunction main;\n  value = 1\n  value = 2\n  observer = ref value\n  exclusive = mutable ref value\n  result = observe; observer\n  exclusive = 3\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0149");
}

#[test]
fn reports_first_live_exclusive_observer_of_same_owner() {
    let source = "namespace app
function observe int; value ref int
  return value
function main;
  value = 1
  value = 2
  other = 10
  other = 11
  observer = ref value
  unrelated = mutable ref other
  dead = mutable ref value
  live = mutable ref value
  result = observe; observer
  live = 3
  unrelated = 12
";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    let diagnostic = &failure.diagnostics[0];
    assert_eq!(diagnostic.code, "T0149");
    assert_eq!(
        diagnostic.primary.unwrap().start,
        source.find("live = mutable ref value").unwrap()
    );
}

#[test]
fn rejects_extracted_string_methods_as_values() {
    for member in ["concat", "join"] {
        let source = format!("namespace app\nfunction main;\n  formatter = ','.{member}\n");
        let failure = analyze(&package(false, &[("main.trn", &source)])).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, "T0018");
        assert!(
            failure.diagnostics[0]
                .message
                .contains("string methods are not storable values")
        );
    }
}

#[test]
fn mutable_reference_rejects_access_to_the_same_field() {
    let source = "namespace app\nclass point\n  left int = 0\n  right int = 0\nfunction main;\n  owner = instance point;\n  left = mutable ref owner.left\n  owner.left = 3\n  left = 4\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0149");
}

#[test]
fn mutable_call_arguments_reject_mutable_aliases() {
    let source = "namespace app\nfunction update; first mutable ref int, second mutable ref int\n  first = 3\n  second = 4\nfunction main;\n  value = 1\n  value = 2\n  update; value, value\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0149");
}

#[test]
fn mutable_call_argument_rejects_a_readonly_alias() {
    let source = "namespace app\nfunction observe int; target mutable ref int, value ref int\n  target = 3\n  return value\nfunction main;\n  value = 1\n  value = 2\n  result = observe; value, value\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0149");
}

#[test]
fn mutable_callable_parameters_preserve_exclusive_input_contracts() {
    let source = "namespace app\nfunction main;\n  callback = function; first mutable ref int, second mutable ref int\n    first = 3\n    second = 4\n  value = 1\n  value = 2\n  callback; value, value\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0149");
}
#[test]
fn moved_reference_recovery_requires_a_new_handle() {
    for use_after_move in [
        "print; first",
        "first = 3",
        "third = move first",
        "first = mutable ref other",
    ] {
        let source = format!(
            "namespace app\nfunction main;\n  value = 0\n  other = 0\n  first = mutable ref value\n  second = first\n  {use_after_move}\n"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "T0058", "{use_after_move}");
        assert!(
            !diagnostic.message.contains("until rebound"),
            "{use_after_move}"
        );
        assert!(
            diagnostic.help.as_deref().is_some_and(|help| {
                help.contains("new name") && help.contains("`mutable ref`")
            }),
            "{use_after_move}"
        );
    }
}

#[test]
fn moved_owned_value_recovery_still_allows_rebinding() {
    for use_after_move in ["print; first", "third = move first"] {
        let source = format!(
            "namespace app\nfunction main;\n  first = 1\n  second = move first\n  {use_after_move}\n"
        );
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "T0058", "{use_after_move}");
        assert!(
            diagnostic.message.contains("until rebound"),
            "{use_after_move}"
        );
        assert!(diagnostic.help.is_none(), "{use_after_move}");
    }
}

#[test]
fn mutable_reference_captures_move_with_their_closure_environment() {
    let source = "namespace app\nfunction main;\n  value = 1\n  borrowed = mutable ref value\n  callback = mutable function;\n    borrowed = 3\n  alias = callback\n  callback;\n  alias;\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0058");
}
#[test]
fn mutable_reference_capture_requires_mutable_invocation() {
    for (mode, accepted) in [("function", false), ("mutable function", true)] {
        let source = format!(
            "namespace app\nfunction main;\n  value = 1\n  borrowed = mutable ref value\n  callback = {mode};\n    borrowed = 3\n  callback;\n"
        );
        assert_eq!(
            analyze(&package(false, &[("main.trn", &source)])).is_ok(),
            accepted,
            "{mode}"
        );
    }
}

#[test]
fn collection_constructor_mismatches_name_the_destination_position() {
    for (source, position) in [
        (
            "namespace app\nfrom /core/collections import list\nfunction main;\n  values list of int8 = list; 1, 'wrong'\n",
            "values item 2",
        ),
        (
            "namespace app\nfrom /core/collections import map\nfunction main;\n  values map of string, int = map; first='wrong'\n",
            "values entry 1 value",
        ),
    ] {
        let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "T0002");
        assert!(diagnostic.message.contains(position), "{source}");
        assert!(!diagnostic.message.contains("collection item"), "{source}");
    }
}

#[test]
fn records_parameter_mutability() {
    let analyzed = analyze(&package(
        true,
        &[(
            "main.trn",
            "namespace app\nfunction show; value string\n  value = 'changed'\nfunction main;\n  for item in 'ab'\n    item = 'z'\n",
        )],
    ))
    .unwrap();

    let parameter = &analyzed.units[0]
        .functions
        .iter()
        .find(|function| function.name == "show")
        .unwrap()
        .parameters[0];
    assert!(parameter.mutable);
}

#[test]
fn optional_object_member_diagnostic_explains_stable_narrowing() {
    let source = "namespace app\nfrom /core/errors import arithmetic-overflow, coercion-error\nfunction main;\n  try\n    try\n      throw coercion-error\n    catch coercion-error\n      throw arithmetic-overflow\n  catch arithmetic-overflow as outer\n    print; (outer.cause).message\n";
    let failure = analyze(&package(true, &[("main.trn", source)])).unwrap_err();
    let diagnostic = &failure.diagnostics[0];
    assert_eq!(diagnostic.code, "T0031");
    assert_eq!(
        diagnostic.help.as_deref(),
        Some(
            "`.message` requires narrowing; bind the optional-producing expression to a name, \
             guard that name with `!= none`, then select `.message` from the narrowed name"
        )
    );
}

fn reference_closure_package(body: &str, foreign_after: Option<&str>) -> Package {
    let source = format!(
        "namespace ref-closure\nfunction main;\n    value = 'captured'\n    borrowed = ref value\n    callback = function ref string; flag bool\n{body}\n"
    );
    let returned = source.find("return ").unwrap();
    let namespace = "namespace ref-closure\n";
    // Cover the return with a narrower foreign function. The owner can be
    // inside that range (captured lender) or strictly before it (own local).
    let foreign_start = foreign_after.map_or_else(
        || source.find("value =").unwrap() - 4,
        |anchor| source.find(anchor).unwrap() + anchor.len() + 2,
    );
    let foreign_prefix = format!(
        "{namespace}#{}\nfunction f int;\n",
        ".".repeat(foreign_start - namespace.len() - 2)
    );
    let sibling = format!(
        "{foreign_prefix}#{}\n    return 0\n",
        ".".repeat(returned + 20 - foreign_prefix.len())
    );
    package(true, &[("main.trn", &source), ("sibling.trn", &sibling)])
}

#[test]
fn cross_file_ref_closure_rejects_environment_lender() {
    let body = format!(
        "        if flag\n            alias = borrowed\n            return alias\n        else\n            #{}\n            return borrowed",
        ".".repeat(200)
    );
    let package = reference_closure_package(&body, None);
    let failure = analyze(&package).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0145");
    assert_eq!(failure.diagnostics[0].primary.unwrap().file, 0);
}

#[test]
fn cross_file_ref_closure_rejects_own_local() {
    let body = format!(
        "        local = 'temporary'\n        #{}\n        if flag\n            return local\n        else\n            #{}\n            return borrowed",
        ".".repeat(80),
        ".".repeat(200)
    );
    let package = reference_closure_package(&body, Some("local = 'temporary'"));
    let failure = analyze(&package).unwrap_err();
    assert_eq!(failure.diagnostics[0].code, "T0068");
    assert_eq!(failure.diagnostics[0].primary.unwrap().file, 0);
}

#[test]
fn namespace_initialization_requires_a_value_before_self_updates() {
    for (declarations, target) in [
        ("constant v int", "v"),
        ("base int\nbase = base + 1", "base"),
        ("base int\nconstant derived int = base + 1", "base"),
        ("seed int64\nconstant d int64 = rust\n  seed + 1", "rust"),
    ] {
        let source = format!("namespace app\n{declarations}\nfunction main;\n  return\n");
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "T0007", "{source}");
        assert_eq!(
            diagnostic.primary.unwrap().start,
            source.rfind(target).unwrap(),
            "{source}"
        );
    }
}

#[test]
fn namespace_storage_rejects_inferred_callable_values() {
    for declaration in [
        "constant callback = one",
        "callback = function int;\n  return 1",
        "constant callback = async function int;\n  return 1",
    ] {
        let source = format!("namespace app\nfunction one int;\n  return 1\n{declaration}\n");
        let failure = analyze(&package(true, &[("main.trn", &source)])).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code, "T0012", "{source}");
        assert!(diagnostic.message.contains("callable values"), "{source}");
    }
}

#[test]
fn namespace_storage_rejects_materialized_objects_but_keeps_scalars_and_locals() {
    for declaration in [
        "constant base item = instance item;",
        "base = instance item;",
        "base item",
        "constant base item = instance item; { value = 2 }",
    ] {
        let source = format!(
            "namespace app\nclass item\n  value int = 0\n{declaration}\nfunction main;\n  return\n"
        );
        let failure = analyze(&Package::implicit("main.trn", source))
            .expect_err("namespace object storage is not supported");
        assert_eq!(failure.diagnostics[0].code.as_ref(), "T0226");
        assert!(failure.diagnostics[0].message.contains("item"));
        assert!(
            failure.diagnostics[0]
                .message
                .contains("local binding or parameter")
        );
    }

    let package = Package::implicit(
        "main.trn",
        "namespace app\nclass item\n  value int = 0\nconstant count int = 1\nconstant item-type = item\nfunction main;\n  value = instance item;\n  print; value.value\n".to_owned(),
    );
    analyze(&package).expect("scalar namespace values and local objects remain supported");
}

#[test]
fn namespace_reads_are_independent_of_source_order() {
    let constants = (
        "versions.trn",
        "namespace versions\npublic constant version = 'v1'\npublic constant spare = 'v2'\n",
    );
    let consumer = (
        "app.trn",
        concat!(
            "namespace app\n",
            "from /versions import version as current, spare\n",
            "function main;\n",
            "    current\n",
            "    later\n",
            "constant later int = 7\n",
        ),
    );
    for sources in [[consumer, constants], [constants, consumer]] {
        let compilation = terrane_compiler::compile_package(&package(false, &sources)).unwrap();
        let warnings = compilation
            .warnings
            .iter()
            .map(|warning| (warning.code.as_ref(), warning.message.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(warnings, [("W4001", "binding `spare` is never read")]);
    }
}

#[test]
fn namespace_reads_do_not_hide_unread_locals() {
    let compilation = terrane_compiler::compile(
        "main.trn",
        concat!(
            "namespace app\nconstant calls int = 5\n",
            "function main;\n    print; calls\n    unread-local = 9\n",
        )
        .to_owned(),
    )
    .unwrap();
    let unread = compilation
        .warnings
        .iter()
        .filter(|warning| warning.code.as_ref() == "W4001")
        .map(|warning| warning.message.as_str())
        .collect::<Vec<_>>();
    assert_eq!(unread, ["binding `unread-local` is never read"]);
}

#[test]
fn redeclared_binding_reads_match_their_stores() {
    for body in [
        "    value int64 = 7\n    print; value\n    value int64 = 8\n    print; value",
        "    value int64 = 7\n    print; value\n    value string = 'next'\n    print; value",
        "    value int64 = 7\n    print; value\n    value int64 = 8\n    copy int64 = rust\n        value\n    print; copy",
        "    value int64 = 7\n    print; value\n    value int64 = 8\n    copy int64 = unsafe rust\n        value\n    print; copy",
        "    switch flag\n        case true\n            value int64 = 7\n            print; value\n        case false\n            value int64 = 0\n            if not flag\n                value = 1\n            print; value",
        "    switch flag\n        case true\n            closed bool = false\n            while not closed\n                closed = true\n            print; closed\n        case false\n            if not flag\n                closed bool = false\n                while not closed\n                    closed = true\n                if not closed\n                    print; 0",
        "    if flag\n        value int64 = 7\n    else\n        value int64 = 8\n    print; value",
        "    for value in 'ab'\n        print; value\n    for value in 'cd'\n        print; value",
    ] {
        let source = format!(
            "namespace app\nfunction probe; flag bool\n{body}\nfunction main;\n    probe; true\n"
        );
        let compilation = terrane_compiler::compile("main.trn", source.clone()).unwrap();
        let unread = compilation
            .warnings
            .iter()
            .filter(|warning| matches!(warning.code.as_ref(), "W4001" | "W4002"))
            .collect::<Vec<_>>();
        assert!(unread.is_empty(), "{source}\n{unread:?}");
    }
}

#[test]
fn unused_loop_targets_ignore_sibling_initialization() {
    for body in [
        "    for value in 'ab'\n        print; 1",
        "    for value in 'ab'\n        print; 1\n    for value in 'cd'\n        print; 2",
        "    for value in 'ab'\n        print; value\n    for value in 'cd'\n        print; 2",
        "    for value in 'ab'\n        print; 1\n    for value in 'cd'\n        print; value",
        "    for value in 'ab'\n        for value in 'cd'\n            print; value",
    ] {
        let source = format!("namespace app\nfunction main;\n{body}\n");
        let compilation = terrane_compiler::compile("main.trn", source.clone()).unwrap();
        let unread = compilation
            .warnings
            .iter()
            .filter(|warning| matches!(warning.code.as_ref(), "W4001" | "W4002"))
            .collect::<Vec<_>>();
        assert!(unread.is_empty(), "{source}\n{unread:?}");
    }
}

#[test]
fn redeclared_binding_dead_stores_still_warn_once() {
    for (body, code, store) in [
        (
            "    value int64 = 7\n    value int64 = 8\n    print; value",
            "W4002",
            "value int64 = 7",
        ),
        (
            "    value int64 = 7\n    print; value\n    value int64 = 8",
            "W4002",
            "value int64 = 8",
        ),
        (
            "    switch flag\n        case true\n            value int64 = 7\n        case false\n            value int64 = 8\n            print; value",
            "W4002",
            "value int64 = 7",
        ),
        (
            "    value int64 = 7\n    print; value\n    value int64 = 8\n    value = 9\n    print; value",
            "W4002",
            "value int64 = 8",
        ),
        (
            "    value int64 = 7\n    value int64 = 8\n    copy int64 = rust\n        value\n    print; copy",
            "W4002",
            "value int64 = 7",
        ),
        (
            "    value int64 = 7\n    value int64 = 8\n    copy int64 = unsafe rust\n        value\n    print; copy",
            "W4002",
            "value int64 = 7",
        ),
        (
            "    for value in 'ab'\n        value = 'x'\n        print; value\n    for value in 'cd'\n        print; 1",
            "W4002",
            "value",
        ),
        ("    unused int64 = 7", "W4001", "unused int64 = 7"),
    ] {
        let source = format!(
            "namespace app\nfunction probe; flag bool\n{body}\nfunction main;\n    probe; true\n"
        );
        let compilation = terrane_compiler::compile("main.trn", source.clone()).unwrap();
        let unread = compilation
            .warnings
            .iter()
            .filter(|warning| matches!(warning.code.as_ref(), "W4001" | "W4002"))
            .map(|warning| {
                let span = warning.primary.unwrap();
                (warning.code.as_ref(), &source[span.start..span.end])
            })
            .collect::<Vec<_>>();
        assert_eq!(unread, [(code, store)], "{source}");
    }
}

fn contains_kind(node: &terrane_compiler::syntax::SyntaxNode, kind: SyntaxKind) -> bool {
    node.kind == kind || node.children.iter().any(|child| contains_kind(child, kind))
}

fn count_kind(node: &terrane_compiler::syntax::SyntaxNode, kind: SyntaxKind) -> usize {
    usize::from(node.kind == kind)
        + node
            .children
            .iter()
            .map(|child| count_kind(child, kind))
            .sum::<usize>()
}

#[test]
fn text_comparison_argument_error_identifies_parameter_and_comma() {
    let source = "namespace app\nfunction wrap string; value string\n    return value\nfunction main;\n    text string = 'b'\n    wrong = wrap;\n        'a'\n        >text\n";
    let failure = analyze(&package(false, &[("main.trn", source)])).unwrap_err();
    let diagnostic = failure
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "T0012")
        .unwrap();
    let help = diagnostic.help.as_deref().unwrap();
    assert!(
        help.contains("wrap.value") && help.contains("comparison") && help.contains("comma"),
        "{help}"
    );
}
