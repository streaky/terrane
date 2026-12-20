use super::{Availability, ToolingEngine};
use crate::tooling::{SnapshotOptions, SourceInput, path_uri, tests::TemporaryDirectory};
use std::cell::Cell;
use std::fs;

fn source(uri: &str, text: &str) -> SourceInput {
    SourceInput {
        uri: uri.into(),
        text: text.into(),
    }
}

fn open(
    engine: &mut ToolingEngine,
    sources: Vec<SourceInput>,
    manifest: Option<SourceInput>,
) -> String {
    let options = SnapshotOptions {
        semantic: true,
        testing: manifest.is_some(),
        ..SnapshotOptions::default()
    };
    engine
        .open_snapshot(sources, manifest, None, options)
        .unwrap()
        .snapshot_id
}

fn known<T>(value: Availability<T>) -> T {
    let Availability::Known(value) = value else {
        panic!("expected a checked source callable")
    };
    value
}

#[test]
fn aliases_repeated_sites_and_cycles() {
    let mut engine = ToolingEngine::default();
    let directory = TemporaryDirectory::new("call-dependency");
    let root = directory.path();
    fs::create_dir_all(root.join("app/src")).unwrap();
    fs::create_dir_all(root.join("library/src")).unwrap();
    fs::write(
        root.join("library/package.toml"),
        "package = 'example/lib'\nartifact = 'library'\n[namespaces]\n'example/lib' = 'src'\n",
    )
    .unwrap();
    let library = "namespace example/lib\npublic function answer int;\n    return 42\n";
    fs::write(root.join("library/src/library.trn"), library).unwrap();
    let manifest = source(
        &path_uri(&root.join("app/package.toml")),
        "package = 'example.app'\n[namespaces]\napp = 'src'\n[terrane-dependencies.example]\nlib.path = '../library'\n",
    );
    fs::write(root.join("app/package.toml"), &manifest.text).unwrap();
    let app = concat!(
        "namespace app\nfrom /example/lib import answer as read-value\n",
        "function run;\n    _ = read-value;\n    _ = read-value;\n    run;\n",
        "function main;\n    run;\n",
    );
    let uri = &path_uri(&root.join("app/src/main.trn"));
    let lib = &path_uri(&root.join("library/src/library.trn"));
    let snapshot = engine
        .open_snapshot(
            vec![source(uri, app)],
            Some(manifest),
            None,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        )
        .unwrap()
        .snapshot_id;
    let selected = app.find("read-value;").unwrap();
    let checks = Cell::new(0);
    let error = engine
        .incoming_calls_cancellable(&snapshot, uri, selected, || {
            checks.set(checks.get() + 1);
            checks.get() == 5
        })
        .unwrap_err();
    assert_eq!(error.code, "canceled");
    let calls = known(engine.incoming_calls(&snapshot, uri, selected).unwrap());
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].item.name, "run");
    assert_eq!(
        calls[0]
            .sites
            .iter()
            .map(|site| site.span.start)
            .collect::<Vec<_>>(),
        [selected, app.rfind("read-value;").unwrap()]
    );
    let outgoing = known(
        engine
            .outgoing_calls(&snapshot, uri, app.find("_ =").unwrap())
            .unwrap(),
    );
    assert_eq!(outgoing.len(), 2);
    assert!(outgoing.iter().any(|group| group.item == calls[0].item));
    let impact = known(
        engine
            .change_impact(&snapshot, lib, library.find("answer").unwrap())
            .unwrap(),
    );
    assert_eq!(
        impact
            .callers
            .iter()
            .map(|caller| (caller.item.name.as_str(), caller.distance))
            .collect::<Vec<_>>(),
        [("run", 1), ("main", 2)]
    );
    assert!(
        impact
            .non_call_references
            .iter()
            .any(|location| location.span.start == app.find("answer").unwrap())
    );
    assert!(
        impact
            .non_call_references
            .iter()
            .all(|location| location.span.start < selected)
    );
}

#[test]
fn callback_values_are_not_direct_edges() {
    let mut engine = ToolingEngine::default();
    let uri = "file:///callbacks.trn";
    let text = concat!(
        "namespace callbacks\n",
        "function transform int; value int\n    return value\n",
        "function apply int; callback function from int to int, value int\n    return callback; value\n",
        "function main;\n    _ = apply; transform, 1\n",
    );
    let snapshot = open(&mut engine, vec![source(uri, text)], None);
    let target = text.find("transform").unwrap();
    let indirect = text.find("callback;").unwrap();
    assert_eq!(
        known(engine.incoming_calls(&snapshot, uri, target).unwrap()),
        []
    );
    assert_eq!(
        engine.call_item(&snapshot, uri, indirect).unwrap(),
        Availability::Unsupported
    );
    let impact = known(engine.change_impact(&snapshot, uri, target).unwrap());
    assert_eq!(impact.callers, []);
    assert_eq!(impact.non_call_references.len(), 1);
    assert_eq!(
        impact.non_call_references[0].span.start,
        text.rfind("transform").unwrap()
    );
    assert_eq!(impact.possible_calls.len(), 1);
    assert_eq!(impact.possible_calls[0].span.start, indirect);
}

#[test]
fn interface_and_implementation_are_distinct() {
    let mut engine = ToolingEngine::default();
    let uri = "file:///methods.trn";
    let text = concat!(
        "namespace methods\ninterface worker\n    function run int;\n",
        "class first implements worker\n    function run int;\n        return 1\n",
        "function main;\n    item = instance first;\n    _ = item.run;\n",
        "function inspect int; item worker\n    return item.run;\n",
    );
    let snapshot = open(&mut engine, vec![source(uri, text)], None);
    let concrete = known(
        engine
            .change_impact(&snapshot, uri, text.find("run;").unwrap())
            .unwrap(),
    );
    assert!(concrete.target.method);
    assert_eq!(concrete.callers.len(), 1);
    assert_eq!(concrete.callers[0].item.name, "main");
    assert_eq!(concrete.possible_calls.len(), 1);
    assert_eq!(
        concrete.possible_calls[0].span.start,
        text.rfind("run;").unwrap()
    );
    let interface = known(
        engine
            .change_impact(&snapshot, uri, text.rfind("run;").unwrap())
            .unwrap(),
    );
    assert_eq!(interface.callers.len(), 1);
    assert_eq!(interface.callers[0].item.name, "inspect");
    assert_eq!(interface.possible_implementations, [concrete.target]);
}

#[test]
fn discovered_tests_have_shortest_witnesses() {
    let directory = TemporaryDirectory::new("call-impact");
    let root = directory.path();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("checks")).unwrap();
    let manifest = source(
        &path_uri(&root.join("package.toml")),
        "package = 'example'\n[namespaces]\napp = 'src'\n[testing]\nunit = 'checks'\n",
    );
    let uri = path_uri(&root.join("src/main.trn"));
    let app = "namespace app\nfunction answer int;\n    return 42\nfunction test-production;\n    _ = answer;\nfunction main;\n";
    let tests = concat!(
        "namespace app\nfunction helper;\n    _ = answer;\n",
        "function test-first;\n    helper;\n",
        "function test-second;\n    helper;\n    _ = answer;\n",
    );
    fs::write(root.join("checks/case.trn"), "namespace app\n").unwrap();
    let mut engine = ToolingEngine::default();
    let snapshot = open(
        &mut engine,
        vec![
            source(&uri, app),
            source(&path_uri(&root.join("checks/case.trn")), tests),
        ],
        Some(manifest),
    );
    let impact = known(
        engine
            .change_impact(&snapshot, &uri, app.find("answer").unwrap())
            .unwrap(),
    );
    assert_eq!(impact.tests.len(), 2);
    let names = |index: usize| {
        impact.tests[index]
            .path
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(0), ["test-second", "answer"]);
    assert_eq!(names(1), ["test-first", "helper", "answer"]);
    assert!(impact.tests[1].identity.ends_with("::test-first"));
}
