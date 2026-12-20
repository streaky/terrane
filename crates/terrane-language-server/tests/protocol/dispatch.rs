use super::{MAIN, Session, fresh_fixture, fs, json, package, receive, send, uri};
use serde_json::Value;
use std::path::Path;
use std::process::Command;

const PEER: &str = "namespace nested\nfunction peer int;\n    return run;\n";

fn rename_session(root: &Path) -> (Session, String, Value) {
    package(root);
    fs::write(root.join("src/peer.trn"), PEER).unwrap();
    let manifest = root.join("package.toml");
    let command = fs::read_to_string(&manifest).unwrap().replace(
        "cat response.json",
        "if test -f pause; then printf ready > started; timeout 8 cat release >/dev/null || exit 1; fi; cat response.json",
    );
    fs::write(manifest, command).unwrap();
    assert!(
        Command::new("mkfifo")
            .current_dir(root)
            .args(["started", "release"])
            .status()
            .unwrap()
            .success()
    );
    let main = uri(&root.join("src/main.trn"));
    let mut session =
        Session::start(json!({"initializationOptions":{"allowConsumerExecution":true}}));
    assert_eq!(session.open(&main, MAIN), json!([]));
    let rename = json!({"textDocument":{"uri":main},"position":{"line":5,"character":8},"newName":"renamed-run"});
    (session, main, rename)
}

fn pause_preview(root: &Path, session: &mut Session, rename: &Value) {
    // Hold preview reanalysis on the consumer, not on a timing assumption.
    fs::write(root.join("pause"), "").unwrap();
    send(
        &mut session.stdin,
        &json!({"jsonrpc":"2.0","id":7,"method":"textDocument/rename","params":rename}),
    );
    let ready = Command::new("timeout")
        .current_dir(root)
        .args(["8", "cat", "started"])
        .output()
        .unwrap();
    assert_eq!(ready.stdout, b"ready");
}

fn release_preview(root: &Path) {
    fs::remove_file(root.join("pause")).unwrap();
    assert!(
        Command::new("timeout")
            .current_dir(root)
            .args(["8", "sh", "-c", "echo resume > release"])
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn rename_rechecks_unopened_targets_after_preview() {
    for change in [
        Some(PEER.replace("run;", "old;")),
        Some(format!("{PEER}\n")),
        None,
    ] {
        let fixture = fresh_fixture();
        let root = &fixture.0;
        let (mut session, _, rename) = rename_session(root);
        pause_preview(root, &mut session, &rename);
        let peer = root.join("src/peer.trn");
        match change {
            Some(text) => fs::write(peer, text).unwrap(),
            None => fs::remove_file(peer).unwrap(),
        }
        release_preview(root);
        let message = receive(&mut session.stdout);
        assert_eq!(message["id"], 7, "{message}");
        assert_eq!(message["error"]["code"], -32801, "{message}");
        session.shutdown();
    }
}

#[test]
fn rename_discards_edits_when_the_document_changes() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    let (mut session, main, rename) = rename_session(root);
    let peer = root.join("src/peer.trn");
    let success = session.request("textDocument/rename", &rename);
    let edits = success["result"]["documentChanges"]
        .as_array()
        .expect("cross-file rename");
    assert_eq!(edits.len(), 2, "{success}");
    let open = edits
        .iter()
        .find(|edit| edit["textDocument"]["uri"] == main)
        .unwrap();
    assert_eq!(open["textDocument"]["version"], 1);
    assert_eq!(open["edits"].as_array().unwrap().len(), 2);
    let unopened = edits
        .iter()
        .find(|edit| edit["textDocument"]["uri"] == uri(&peer))
        .unwrap();
    assert!(unopened["textDocument"]["version"].is_null());
    assert_eq!(
        unopened["edits"],
        json!([{"range":{"start":{"line":2,"character":11},"end":{"line":2,"character":14}},"newText":"renamed-run"}])
    );

    pause_preview(root, &mut session, &rename);
    // More edits than dispatch slots: notifications must register each
    // version without waiting for the blocked compiler or publishing stale work.
    for version in 2..=40 {
        session.notify(
            "textDocument/didChange",
            &json!({
                "textDocument":{"uri":main,"version":version},
                "contentChanges":[{"text":format!("# revision {version}\n{MAIN}")}]
            }),
        );
    }
    let status = session.request(
        "terrane/analysisStatus",
        &json!({"textDocument":{"uri":main}}),
    );
    assert_eq!(status["result"]["requestedVersion"], 40, "{status}");
    assert_eq!(status["result"]["state"], "queued", "{status}");
    release_preview(root);
    let mut rejected = false;
    let mut published = false;
    while !rejected || !published {
        let message = receive(&mut session.stdout);
        if message["id"] == 7 {
            assert_eq!(message["error"]["code"], -32801, "{message}");
            rejected = true;
        } else {
            assert_eq!(
                message["method"], "textDocument/publishDiagnostics",
                "{message}"
            );
            assert_eq!(message["params"]["version"], 40, "{message}");
            assert_eq!(message["params"]["diagnostics"], json!([]));
            published = true;
        }
    }
    session.shutdown();
}
