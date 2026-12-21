use super::{fresh_fixture, receive, receive_notification, send};
use serde_json::{Value, json};
use std::fs;
use std::io::BufReader;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use tower_lsp_server::ls_types::Uri;

#[path = "admission.rs"]
mod admission;
#[path = "dispatch.rs"]
mod dispatch;
#[path = "freshness.rs"]
mod freshness;
#[path = "navigation.rs"]
mod navigation;
#[path = "recovery.rs"]
mod recovery;

const MAIN: &str = "namespace nested\nfrom /generated/result import answer\nfunction run int;\n    return answer;\nfunction main;\n    _ = run;\n";
const TEST: &str = "namespace nested\nfrom /core/testing import test-package-root\nfunction test-command;\n    _ = test-package-root;\n    _ = run;\n";

fn uri(path: &Path) -> String {
    Uri::from_file_path(path).unwrap().to_string()
}

fn package(root: &Path) {
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("checks")).unwrap();
    fs::create_dir_all(root.join("tests/unit")).unwrap();
    fs::write(
        root.join("package.toml"),
        r#"package = "nested"
[namespaces]
nested = "src"
[testing]
end-to-end = "checks"
[consumers.result]
command = "/bin/sh"
args = ["-c", "cat > request.json; cat response.json"]
declarations = ["/nested::main"]
"#,
    )
    .unwrap();
    fs::write(root.join("src/main.trn"), MAIN).unwrap();
    fs::write(
        root.join("checks/command.trn"),
        TEST.replace("run;", "missing;"),
    )
    .unwrap();
    fs::write(
        root.join("tests/unit/other.trn"),
        "namespace nested\nfunction test-other;\n    missing;\n",
    )
    .unwrap();
    let response = json!({"format":1, "diagnostics":[], "generated_sources":[{
        "identity":"result", "source":"namespace generated/result\npublic function answer int;\n    return 42\n"
    }]});
    fs::write(root.join("response.json"), response.to_string()).unwrap();
}

struct Session {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Session {
    fn start(mut params: Value) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_terrane-language-server"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut session = Self {
            stdin: child.stdin.take().unwrap(),
            stdout: BufReader::new(child.stdout.take().unwrap()),
            child,
        };
        params["capabilities"] = json!({"workspace":{"workspaceFolders":true}});
        let response = session.request("initialize", &params);
        assert_eq!(
            response["result"]["capabilities"]["workspace"]["workspaceFolders"],
            json!({"supported":true,"changeNotifications":true})
        );
        session.notify("initialized", &json!({}));
        session
    }

    fn request(&mut self, method: &str, params: &Value) -> Value {
        send(
            &mut self.stdin,
            &json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}),
        );
        loop {
            let message = receive(&mut self.stdout);
            assert_ne!(
                message["method"], "textDocument/publishDiagnostics",
                "unexpected diagnostics while requesting {method}: {message}"
            );
            if message["id"] == 1 {
                return message;
            }
        }
    }

    fn notify(&mut self, method: &str, params: &Value) {
        send(
            &mut self.stdin,
            &json!({"jsonrpc":"2.0","method":method,"params":params}),
        );
    }

    fn open(&mut self, uri: &str, text: &str) -> Value {
        self.notify(
            "textDocument/didOpen",
            &json!({"textDocument":{
                "uri":uri, "languageId":"terrane", "version":1, "text":text
            }}),
        );
        let mut result = receive_notification(&mut self.stdout, "textDocument/publishDiagnostics");
        assert_eq!(result["params"]["uri"], uri, "{result}");
        result["params"]["diagnostics"].take()
    }

    fn references(&mut self, uri: &str, line: u32) -> Value {
        self.request(
            "textDocument/references",
            &json!({
                "textDocument":{"uri":uri}, "position":{"line":line,"character":8},
                "context":{"includeDeclaration":true}
            }),
        )
    }

    fn shutdown(mut self) {
        let _ = self.request("shutdown", &json!({}));
        self.notify("exit", &json!({}));
        drop(self.stdin);
        assert!(self.child.wait().unwrap().success());
    }
}

#[test]
fn nested_folders_resolve_generated_sources_and_isolate_test_overlays() {
    let fixture = fresh_fixture();
    let root = fixture.0.join("workspace");
    let nested = root.join("projects/example");
    package(&nested);
    // Opening an end-to-end test must not decode the unrelated unit tier.
    fs::write(nested.join("tests/unit/other.trn"), [0xff]).unwrap();
    let alias = fixture.0.join("workspace alias #");
    symlink(&root, &alias).unwrap();
    let mut session = Session::start(json!({
        "workspaceFolders":[{"name":"dev","uri":uri(&alias)}],
        "initializationOptions":{"allowConsumerExecution":"workspace"}
    }));
    let folder = json!({"name":"nested","uri":uri(&nested)});
    session.notify(
        "workspace/didChangeWorkspaceFolders",
        &json!({"event":{"added":[folder],"removed":[]}}),
    );
    let main = uri(&nested.join("src/main.trn"));
    let test = uri(&nested.join("checks/command.trn"));
    assert_eq!(session.open(&main, MAIN), json!([]));
    assert_eq!(session.open(&test, TEST), json!([]));
    let refs = session.references(&test, 4);
    let sites: Vec<_> = refs["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|site| {
            (
                site["uri"].as_str().unwrap(),
                site["range"]["start"]["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert!(sites.contains(&(test.as_str(), 4)), "{refs}");
    assert!(sites.contains(&(main.as_str(), 2)), "{refs}");
    assert!(sites.contains(&(main.as_str(), 5)), "{refs}");
    let production = session.references(&main, 5);
    let sites = production["result"].as_array().unwrap();
    assert_eq!(sites.len(), 2, "{production}");
    assert!(sites.iter().all(|site| site["uri"] == main));
    session.notify(
        "workspace/didChangeWorkspaceFolders",
        &json!({"event":{"added":[],"removed":[folder]}}),
    );
    assert_eq!(session.references(&test, 4)["result"], refs["result"]);
    // An open peer must see TEST, not the broken disk version of command.trn.
    let peer = nested.join("checks/peer.trn");
    let peer_text = "namespace nested\nfunction test-peer;\n    _ = run;\n";
    fs::write(&peer, peer_text).unwrap();
    assert_eq!(session.open(&uri(&peer), peer_text), json!([]));
    let updated = session.references(&test, 4);
    assert!(
        updated["result"]
            .as_array()
            .unwrap()
            .iter()
            .any(|site| site["uri"] == uri(&peer)),
        "{updated}"
    );
    session.shutdown();
}

#[test]
fn adding_an_external_folder_does_not_authorize_its_consumers() {
    let fixture = fresh_fixture();
    let root = fixture.0.join("workspace");
    let external = fixture.0.join("workspace-neighbor");
    package(&root);
    package(&external);
    let link = root.join("linked");
    symlink(&external, &link).unwrap();
    let mut session = Session::start(json!({
        "rootUri":uri(&root), "initializationOptions":{
            "allowConsumerExecution":"workspace", "reportNavigationErrors":true
        }
    }));
    let local = uri(&root.join("src/main.trn"));
    assert_eq!(session.open(&local, MAIN), json!([]));
    assert!(root.join("request.json").is_file());
    session.notify(
        "workspace/didChangeWorkspaceFolders",
        &json!({"event":{
            "added":[{"name":"neighbor","uri":uri(&external)}],"removed":[]
        }}),
    );
    let main = uri(&link.join("src/main.trn"));
    let diagnostics = session.open(&main, MAIN);
    assert_eq!(diagnostics[0]["code"], "S2060", "{diagnostics}");
    let refs = session.references(&main, 5);
    assert_eq!(refs["error"]["code"], -32803, "{refs}");
    assert!(refs["error"]["message"].as_str().unwrap().contains("S2060"));
    let symbols = session.request(
        "textDocument/documentSymbol",
        &json!({"textDocument":{"uri":main}}),
    );
    assert!(
        symbols["result"]
            .as_array()
            .unwrap()
            .iter()
            .any(|symbol| symbol["name"] == "run")
    );
    let generated = session.request(
        "terrane/generatedRust",
        &json!({
            "textDocument":{"uri":main},"position":{"line":5,"character":8}
        }),
    );
    assert_eq!(
        generated["result"]["availability"], "not-yet-analyzed",
        "{generated}"
    );
    session.shutdown();
    assert!(!external.join("request.json").exists());
}

#[test]
fn initial_folder_alone_does_not_grant_execution() {
    let fixture = fresh_fixture();
    package(&fixture.0);
    let mut session = Session::start(json!({
        "workspaceFolders":[{"name":"untrusted","uri":uri(&fixture.0)}]
    }));
    let test = uri(&fixture.0.join("checks/command.trn"));
    let diagnostics = session.open(&test, TEST);
    assert_eq!(diagnostics[0]["code"], "S2060", "{diagnostics}");
    session.shutdown();
    assert!(!fixture.0.join("request.json").exists());
}

#[test]
fn opening_only_the_source_directory_does_not_authorize_its_parent() {
    let fixture = fresh_fixture();
    package(&fixture.0);
    let src = fixture.0.join("src");
    let mut session = Session::start(json!({
        "rootUri":uri(&src), "initializationOptions":{"allowConsumerExecution":"workspace"}
    }));
    let diagnostics = session.open(&uri(&src.join("main.trn")), MAIN);
    assert_eq!(diagnostics[0]["code"], "S2060", "{diagnostics}");
    session.shutdown();
    assert!(!fixture.0.join("request.json").exists());
}

#[test]
fn navigation_reports_only_blockers_that_prevent_an_answer() {
    let fixture = fresh_fixture();
    let src = fixture.0.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(
        fixture.0.join("package.toml"),
        "package = 'app'\n[namespaces]\napp = 'src'\n",
    )
    .unwrap();
    let text = "namespace app\nfunction main;\n    _ = run;\n";
    fs::write(src.join("main.trn"), text).unwrap();
    let main = uri(&src.join("main.trn"));
    let position = json!({"textDocument":{"uri":main},"position":{"line":2,"character":8}});
    for broken in ["return missing-name", "return 'unfinished"] {
        fs::write(
            src.join("helper.trn"),
            format!("namespace app\nfunction run int;\n    {broken}\n"),
        )
        .unwrap();
        for report in [false, true] {
            let mut options = json!({"allowConsumerExecution":true});
            if report {
                options["reportNavigationErrors"] = json!(true);
            }
            let mut session = Session::start(json!({"initializationOptions":options}));
            let diagnostics = session.open(&main, text);
            let blocker = diagnostics[0]["message"]
                .as_str()
                .unwrap()
                .lines()
                .next()
                .unwrap();
            assert!(blocker.contains("helper.trn"), "{diagnostics}");
            if broken == "return missing-name" {
                let definition = session.request("textDocument/definition", &position);
                assert_eq!(
                    definition["result"]["uri"],
                    uri(&src.join("helper.trn")),
                    "{definition}"
                );
                let uses = session.references(&main, 2);
                assert_eq!(uses["result"].as_array().unwrap().len(), 2, "{uses}");
                assert!(
                    uses["result"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|site| site["uri"] == main)
                );
                session.shutdown();
                continue;
            }
            for response in [
                session.request("textDocument/definition", &position),
                session.request("textDocument/implementation", &position),
                session.references(&main, 2),
            ] {
                if report {
                    assert_eq!(response["error"]["code"], -32803, "{response}");
                    assert!(
                        response["error"]["message"]
                            .as_str()
                            .unwrap()
                            .contains(blocker),
                        "{response}"
                    );
                } else {
                    assert_eq!(response.get("result"), Some(&Value::Null), "{response}");
                }
            }
            session.shutdown();
        }
    }
}

#[test]
fn unrelated_errors_keep_current_dependency_and_local_references() {
    let fixture = fresh_fixture();
    let library = fixture.0.join("lib");
    let app = fixture.0.join("app");
    fs::create_dir_all(library.join("src")).unwrap();
    fs::create_dir_all(app.join("src")).unwrap();
    fs::write(
        library.join("package.toml"),
        "package = 'example/lib'\nartifact = 'library'\n[namespaces]\n'example/lib' = 'src'\n",
    )
    .unwrap();
    fs::write(app.join("package.toml"),
        "package = 'app'\n[namespaces]\napp = 'src'\n[terrane-dependencies.example.lib]\npath = '../lib'\n").unwrap();
    let lib = library.join("src/export.trn");
    let file = app.join("src/main.trn");
    let text = "namespace app\nfrom /example/lib import answer as get-answer\nfunction main;\n    _ = get-answer;\n    _ = local;\nfunction local int;\n    return 1\n";
    fs::write(&file, text).unwrap();
    let main = uri(&file);
    for (index, broken) in [
        "function broken int;\n    return missing-name\n",
        "function broken int;\n    return 'unfinished\n",
        "from /unavailable import missing\n",
    ]
    .iter()
    .enumerate()
    {
        let exported = format!(
            "namespace example/lib\n{}public function answer int;\n    return 42\n",
            "\n".repeat(index)
        );
        fs::write(&lib, &exported).unwrap();
        fs::write(
            library.join("src/broken.trn"),
            format!("namespace example/lib\n{broken}"),
        )
        .unwrap();
        let mut session =
            Session::start(json!({"initializationOptions":{"reportNavigationErrors":true}}));
        let diagnostics = session.open(&main, text);
        assert!(
            diagnostics[0]["message"]
                .as_str()
                .unwrap()
                .contains("broken.trn"),
            "{diagnostics}"
        );
        let selected = json!({"textDocument":{"uri":main},"position":{"line":3,"character":9}});
        let definition = session.request("textDocument/definition", &selected);
        assert_eq!(
            definition["result"]["uri"],
            uri(&lib),
            "{broken}: {definition}"
        );
        assert_eq!(
            definition["result"]["range"]["start"],
            json!({"line":index+1,"character":16})
        );
        let sites = session.references(&main, 3);
        assert!(
            sites["result"].as_array().is_some_and(|sites| sites
                .iter()
                .any(|site| site["uri"] == main && site["range"]["start"]["line"] == 3)),
            "{sites}"
        );
        let local = session.references(&main, 4);
        assert_eq!(local["result"].as_array().unwrap().len(), 2, "{local}");
        let batch = session.request(
            "terrane/batchQuery",
            &json!({"textDocument":{"uri":main},
            "items":[{"id":"alias","position":{"line":3,"character":9}}]}),
        );
        assert_eq!(batch["result"]["analysis"]["state"], "blocked", "{batch}");
        assert_eq!(batch["result"]["complete"], false, "{batch}");
        let answer = &batch["result"]["items"][0];
        assert_eq!(answer["complete"], false);
        assert_eq!(answer["definition"]["known"], definition["result"]);
        assert!(
            answer["references"]["known"]
                .as_array()
                .is_some_and(|sites| !sites.is_empty())
        );
        let rename = session.request(
            "textDocument/rename",
            &json!({"textDocument":{"uri":main},
            "position":{"line":4,"character":9},"newName":"renamed"}),
        );
        assert_eq!(rename["error"]["code"], -32602, "{rename}");
        session.shutdown();
    }
}

#[test]
fn dependency_overlay_keeps_its_own_navigation_and_diagnostics() {
    let fixture = fresh_fixture();
    let app = fixture.0.join("app");
    let library = fixture.0.join("library");
    fs::create_dir_all(app.join("src")).unwrap();
    fs::create_dir_all(app.join("tests/unit")).unwrap();
    fs::create_dir_all(library.join("src")).unwrap();
    fs::write(
        app.join("package.toml"),
        concat!(
            "package = 'app'\n[namespaces]\napp = 'src'\n",
            "[terrane-dependencies.example.library]\npath = '../library'\n",
        ),
    )
    .unwrap();
    fs::write(
        library.join("package.toml"),
        concat!(
            "package = 'example/library'\nartifact = 'library'\n",
            "[namespaces]\n'example/library' = 'src'\n",
        ),
    )
    .unwrap();
    let library_path = library.join("src/library.trn");
    let overlay = "namespace example/library\npublic function answer int;\n    return 42\nfunction local;\n    _ = answer;\n";
    fs::write(&library_path, overlay.replace("answer", "disk-answer")).unwrap();
    let text =
        "namespace app\nfrom /example/library import answer\nfunction main;\n    _ = answer;\n";
    let main_path = app.join("src/main.trn");
    fs::write(&main_path, text).unwrap();
    let broken = "namespace app\nfunction test-broken;\n    _ = missing-name;\n";
    let test_path = app.join("tests/unit/case.trn");
    fs::write(&test_path, broken).unwrap();
    let lib = uri(&library_path);
    let main = uri(&main_path);
    let mut session = Session::start(json!({}));
    assert_eq!(session.open(&lib, overlay), json!([]));
    let original = session.references(&lib, 4);
    let sites = original["result"].as_array().unwrap();
    assert_eq!(sites.len(), 2, "{original}");
    assert!(sites.iter().all(|site| site["uri"] == lib));
    assert_eq!(session.open(&main, text), json!([]));
    let definition = session.request(
        "textDocument/definition",
        &json!({
            "textDocument":{"uri":main},"position":{"line":3,"character":8}
        }),
    );
    assert_eq!(definition["result"]["uri"], lib, "{definition}");
    assert_eq!(session.references(&lib, 4)["result"], original["result"]);
    let diagnostics = session.open(&uri(&test_path), broken);
    assert!(
        diagnostics[0]["message"]
            .as_str()
            .unwrap()
            .contains("missing-name"),
        "{diagnostics}"
    );
    assert_eq!(session.references(&lib, 4)["result"], original["result"]);
    session.shutdown();
}
