use super::{Availability, ToolingEngine};
use crate::tooling::{SnapshotOptions, SourceInput, path_uri, tests::TemporaryDirectory};
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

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
fn test_views_keep_the_captured_dependency_graph() {
    let directory = TemporaryDirectory::new("impact-captured");
    let root = directory.path();
    let app = root.join("app");
    let library = root.join("library");
    for dir in [app.join("src"), app.join("checks"), library.join("src")] {
        fs::create_dir_all(dir).unwrap();
    }
    fs::write(
        library.join("package.toml"),
        "package = 'example/lib'\nartifact = 'library'\n[namespaces]\n'example/lib' = 'src'\n",
    )
    .unwrap();
    let dependency = library.join("src/api.trn");
    let dependency_uri = path_uri(&dependency);
    fs::write(
        &dependency,
        "namespace example/lib\npublic function answer int;\n    return 42\n",
    )
    .unwrap();
    let manifest = source(
        &path_uri(&app.join("package.toml")),
        concat!(
            "package = 'app'\n[namespaces]\napp = 'src'\n[testing]\nunit = 'checks'\n",
            "[terrane-dependencies.example]\nlib.path = '../library'\n",
        ),
    );
    fs::write(app.join("package.toml"), &manifest.text).unwrap();
    let uri = path_uri(&app.join("src/main.trn"));
    let text = "namespace app\nfrom /example/lib import answer\nfunction run;\n    _ = answer;\nfunction main;\n";
    let mut engine = ToolingEngine::default();
    let id = engine
        .open_snapshot(
            vec![source(&uri, text)],
            Some(manifest),
            None,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        )
        .unwrap()
        .snapshot_id;
    let inspect = || {
        engine
            .impact_report(
                &id,
                &uri,
                text.find("answer;").unwrap(),
                true,
                &crate::tooling::ImpactOverlays::default(),
                || false,
            )
            .unwrap()
    };
    // Test sources are live. New or deleted production input is not.
    let test_file = app.join("checks/test.trn");
    fs::write(
        &test_file,
        "namespace app\nfunction test-before;\n    run;\n",
    )
    .unwrap();
    let before = inspect();
    let check = |report: &crate::tooling::ImpactReport, name: &str| {
        let tier = &report.test_tiers[0];
        assert!(report.complete, "{report:?}");
        assert_eq!(tier.state, "ready");
        let path = &tier.tests[0].path;
        assert_eq!(
            path.iter()
                .map(|item| item.name.as_str())
                .collect::<Vec<_>>(),
            [name, "run", "answer"]
        );
        assert_eq!(path[2].selection.uri, dependency_uri);
    };
    check(&before, "test-before");
    fs::remove_file(dependency).unwrap();
    check(&inspect(), "test-before");
    fs::write(
        library.join("src/new.trn"),
        "namespace example/lib\npublic function answer string;\n    return 'changed'\n",
    )
    .unwrap();
    fs::write(
        &test_file,
        "namespace app\nfunction test-after;\n    run;\n",
    )
    .unwrap();
    let after = inspect();
    check(&after, "test-after");
    assert_ne!(
        before.test_tiers[0].snapshot_id,
        after.test_tiers[0].snapshot_id
    );
}

#[test]
fn namespace_initializer_is_evidence_not_a_caller() {
    let mut engine = ToolingEngine::default();
    let uri = "file:///namespace.trn";
    let text = include_str!(
        "../../../../../tests/conformance/run/namespace-initialization-function-read/case.trn"
    );
    let snapshot = open(&mut engine, vec![source(uri, text)], None);
    let declaration = text.rfind("add-one").unwrap();
    let site = text.find("add-one").unwrap();
    let impact = known(engine.change_impact(&snapshot, uri, declaration).unwrap());
    assert!(impact.complete);
    assert_eq!(impact.callers, []);
    assert_eq!(impact.non_call_references, []);
    assert_eq!(impact.possible_calls, []);
    assert_eq!(impact.unscoped_calls.len(), 1);
    let location = &impact.unscoped_calls[0];
    assert_eq!(location.uri, uri);
    assert_eq!(
        location.span.start..location.span.end,
        site..site + "add-one".len()
    );
    assert_eq!(
        known(engine.call_item(&snapshot, uri, site).unwrap()),
        impact.target
    );
    assert_eq!(
        known(engine.incoming_calls(&snapshot, uri, site).unwrap()),
        []
    );
}

#[test]
fn hierarchy_and_impact_at_and_over_limit() {
    let mut engine = ToolingEngine::default();
    let uri = "file:///limits.trn";
    let text = concat!(
        "namespace limits\nconstant seed int = answer;\n",
        "function answer int;\n    return 42\nfunction main;\n    _ = answer;\n",
    );
    let snapshot_id = open(&mut engine, vec![source(uri, text)], None);
    let snapshot = engine.snapshot(&snapshot_id).unwrap();
    let semantic = snapshot.semantic.as_ref().unwrap();
    let mut graph = super::CallGraph::build(snapshot, semantic, &|| false).unwrap();
    let target = graph
        .nodes
        .iter()
        .position(|node| !node.incoming.is_empty())
        .unwrap();
    // Expand checked sites rather than running semantic analysis on 20,000 calls.
    let (caller, site) = graph.nodes[target].incoming[0];
    let shifted = |mut span: crate::Span, index: usize| {
        span.start += index * 32;
        span.end += index * 32;
        span
    };
    let edges = (0..=10_000)
        .map(|i| (caller, shifted(site, i)))
        .collect::<Vec<_>>();
    let view = super::View {
        snapshot,
        semantic,
        graph: &graph,
        cancelled: &|| false,
    };
    let groups = view.groups(&edges[..10_000]).unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].item.name, "main");
    assert_eq!(groups[0].sites.len(), 10_000);
    assert_eq!(groups[0].sites[9_999].span.start, edges[9_999].1.start);
    assert_eq!(view.groups(&edges).unwrap_err().code, "result-limit");

    // One caller and 9,999 unscoped sites exactly fill the shared budget.
    let initializer = graph.unscoped[&target][0];
    graph
        .unscoped
        .get_mut(&target)
        .unwrap()
        .extend((1..9_999).map(|i| shifted(initializer, i)));
    let impact = |graph: &super::CallGraph| {
        super::View {
            snapshot,
            semantic,
            graph,
            cancelled: &|| false,
        }
        .impact(target)
        .unwrap()
    };
    let exact = impact(&graph);
    assert!(exact.complete);
    assert_eq!(exact.callers.len(), 1);
    assert_eq!(exact.unscoped_calls.len(), 9_999);
    graph
        .unscoped
        .get_mut(&target)
        .unwrap()
        .push(shifted(initializer, 9_999));
    let over = impact(&graph);
    assert!(!over.complete);
    assert_eq!(over.unscoped_calls, exact.unscoped_calls);
    assert_eq!(over.callers, exact.callers);
    assert!(
        over.limitations
            .iter()
            .any(|message| message.contains("truncated"))
    );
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
    let checks = AtomicUsize::new(0);
    let error = engine
        .incoming_calls_cancellable(&snapshot, uri, selected, || {
            checks.fetch_add(1, Ordering::Relaxed) == 4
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
