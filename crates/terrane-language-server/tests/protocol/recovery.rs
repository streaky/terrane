use super::{Path, Session, fresh_fixture, fs, json, package, receive_notification, symlink, uri};
use std::process::Command;

#[test]
fn skipped_consumers_cannot_expose_an_ancestor() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    package(root);
    fs::create_dir_all(root.join("src/sub")).unwrap();
    let parent = root.join("src/main.trn");
    let file = root.join("src/sub/use.trn");
    let text = "namespace nested/sub\nfunction use-answer;\n    _ = answer;\n";
    fs::write(&file, text).unwrap();
    fs::write(
        &parent,
        "namespace nested\nfunction answer int;\n    return 1\nfunction main;\n    _ = answer;\n",
    )
    .unwrap();
    let response = root.join("response.json");
    let generated = fs::read_to_string(&response)
        .unwrap()
        .replace("generated/result", "nested/sub");
    fs::write(&response, generated).unwrap();
    let main = uri(&file);
    let selection = json!({"textDocument":{"uri":main},"position":{"line":2,"character":9}});
    let trusted = json!({"initializationOptions":{"allowConsumerExecution":true}});
    let mut ready = Session::start(trusted.clone());
    assert_eq!(ready.open(&main, text), json!([]));
    let target = ready.request("textDocument/definition", &selection);
    assert!(
        target["result"]["uri"]
            .as_str()
            .is_some_and(|path| path.contains("/editor-generated/")),
        "{target}"
    );
    ready.shutdown();
    fs::remove_file(root.join("request.json")).unwrap();

    fs::write(
        root.join("src/broken.trn"),
        "namespace nested\nfunction broken;\n    print; 'unfinished\n",
    )
    .unwrap();
    for params in [trusted, json!({})] {
        let mut session = Session::start(params);
        let diagnostics = session.open(&main, text);
        assert!(
            diagnostics[0]["message"]
                .as_str()
                .is_some_and(|message| message.contains("broken.trn")),
            "{diagnostics}"
        );
        for reply in [
            session.request("textDocument/definition", &selection),
            session.references(&main, 2),
        ] {
            assert_eq!(
                reply.get("result"),
                Some(&serde_json::Value::Null),
                "{reply}"
            );
        }
        assert!(!root.join("request.json").exists());
        session.shutdown();
    }
}

const CALLER: &str = "namespace nested\nfrom /generated/result import answer\nfrom /example/shared import shared-value\nfunction main;\n    _ = answer;\n    _ = shared-value;\n";

fn stage_caller(root: &Path, dependency: &str, rendezvous: &str) {
    package(root);
    let manifest = root.join("package.toml");
    let source = fs::read_to_string(&manifest).unwrap().replace(
        "cat response.json",
        &format!("if mkdir first 2>/dev/null; then timeout 45 sh -c '{rendezvous}' || exit 1; fi; cat response.json"),
    );
    fs::write(
        manifest,
        format!("{source}\n[terrane-dependencies.example.shared]\npath = '{dependency}'\n"),
    )
    .unwrap();
    fs::write(root.join("src/main.trn"), CALLER).unwrap();
}

#[test]
fn nested_consumers_share_a_native_library_not_outputs() {
    let fixture = super::super::stage_native_fixture(
        "reject/native-guarded-iterator-escape",
        &[
            "fixture-registry/terrane-query-witness-0.1.0/Cargo.toml",
            "fixture-registry/terrane-query-witness-0.1.0/src/lib.rs",
        ],
    );
    let root = &fixture.0;
    let peer = root.join("peer");
    let shared = root.join("shared");
    fs::create_dir_all(shared.join("src")).unwrap();
    fs::write(shared.join("package.toml"), concat!(
        "package = 'example/shared'\nartifact = 'library'\n[namespaces]\n'example/shared' = 'src'\n",
        "[rust-dependencies.terrane-query-witness]\nversion = '=0.1.0'\neffects = ['build']\n",
    )).unwrap();
    let lib = shared.join("src/lib.trn");
    fs::write(&lib, "namespace example/shared\nfrom /deps/terrane-query-witness import Token\npublic function shared-value int;\n    _ = Token::new;\n    return 42\n").unwrap();
    // The first preparation of each root must enter the consumer before the
    // other can finish. Subsequent external-input checks need no rendezvous.
    assert!(
        Command::new("mkfifo")
            .arg(root.join("gate"))
            .status()
            .unwrap()
            .success()
    );
    stage_caller(root, "shared", "echo ready > gate");
    stage_caller(&peer, "../shared", "cat ../gate >/dev/null");
    fs::create_dir_all(peer.join(".cargo")).unwrap();
    fs::copy(
        root.join(".cargo/config.toml"),
        peer.join(".cargo/config.toml"),
    )
    .unwrap();
    symlink(root.join("fixture-registry"), peer.join("fixture-registry")).unwrap();
    let response = peer.join("response.json");
    let text = fs::read_to_string(&response)
        .unwrap()
        .replace("return 42", "return 73");
    fs::write(response, text).unwrap();
    let mut session =
        Session::start(json!({"initializationOptions":{"allowConsumerExecution":true}}));
    let mut pending = [root, &peer]
        .map(|path| uri(&path.join("src/main.trn")))
        .to_vec();
    for caller in &pending {
        session.notify(
            "textDocument/didOpen",
            &json!({"textDocument":{
                "uri":caller,"languageId":"terrane","version":1,"text":CALLER
            }}),
        );
    }
    while !pending.is_empty() {
        let notification =
            receive_notification(&mut session.stdout, "textDocument/publishDiagnostics");
        let params = &notification["params"];
        assert_eq!(params["diagnostics"], json!([]), "{notification}");
        let index = pending
            .iter()
            .position(|caller| params["uri"] == *caller)
            .unwrap();
        pending.swap_remove(index);
    }
    for (path, value) in [(root, "return 42"), (&peer, "return 73")] {
        let caller = uri(&path.join("src/main.trn"));
        let mut at = json!({"textDocument":{"uri":caller}, "position":{"line":5,"character":9}});
        let target = session.request("textDocument/definition", &at);
        assert_eq!(target["result"]["uri"], uri(&lib), "{target}");
        at["position"]["line"] = json!(4);
        let generated = session.request("textDocument/definition", &at);
        let output = generated["result"]["uri"]
            .as_str()
            .unwrap()
            .parse::<super::Uri>()
            .unwrap();
        let output = output.to_file_path().unwrap();
        assert!(
            output.starts_with(path.join(".trn/editor-generated")),
            "{generated}"
        );
        assert!(fs::read_to_string(output).unwrap().contains(value));
    }
    session.shutdown();
}
