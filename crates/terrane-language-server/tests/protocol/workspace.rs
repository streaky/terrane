use super::{fresh_fixture, receive_notification, receive_response, send};
use serde_json::{Value, json};
use std::fs;
use std::io::BufReader;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use tower_lsp_server::ls_types::Uri;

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
        let response = session.request("initialize", params);
        assert_eq!(
            response["result"]["capabilities"]["workspace"]["workspaceFolders"],
            json!({"supported":true,"changeNotifications":true})
        );
        session.notify("initialized", json!({}));
        session
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        send(
            &mut self.stdin,
            &json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}),
        );
        receive_response(&mut self.stdout, 1)
    }

    fn notify(&mut self, method: &str, params: Value) {
        send(
            &mut self.stdin,
            &json!({"jsonrpc":"2.0","method":method,"params":params}),
        );
    }

    fn open(&mut self, uri: &str, text: &str) -> Value {
        self.notify(
            "textDocument/didOpen",
            json!({"textDocument":{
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
            json!({
                "textDocument":{"uri":uri}, "position":{"line":line,"character":8},
                "context":{"includeDeclaration":true}
            }),
        )
    }

    fn shutdown(mut self) {
        let _ = self.request("shutdown", json!({}));
        self.notify("exit", json!({}));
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
    let alias = fixture.0.join("workspace alias #");
    symlink(&root, &alias).unwrap();
    let mut session = Session::start(json!({
        "workspaceFolders":[{"name":"dev","uri":uri(&alias)}],
        "initializationOptions":{"allowConsumerExecution":"workspace"}
    }));
    let folder = json!({"name":"nested","uri":uri(&nested)});
    session.notify(
        "workspace/didChangeWorkspaceFolders",
        json!({"event":{"added":[folder],"removed":[]}}),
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
        json!({"event":{"added":[],"removed":[folder]}}),
    );
    assert_eq!(session.references(&test, 4)["result"], refs["result"]);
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
        "rootUri":uri(&root), "initializationOptions":{"allowConsumerExecution":"workspace"}
    }));
    let local = uri(&root.join("src/main.trn"));
    assert_eq!(session.open(&local, MAIN), json!([]));
    assert!(root.join("request.json").is_file());
    session.notify(
        "workspace/didChangeWorkspaceFolders",
        json!({"event":{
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
        json!({"textDocument":{"uri":main}}),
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
        json!({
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
