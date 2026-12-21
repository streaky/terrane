use super::{MAIN, Session, fresh_fixture, fs, json, package, receive, send, uri};
use serde_json::Value;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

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

// A regression here can leave the server waiting indefinitely. Killing the
// test child on timeout also unblocks the reader before the scope joins it.
fn receive_bounded(session: &mut Session) -> Value {
    std::thread::scope(|scope| {
        let (sender, receiver) = std::sync::mpsc::channel();
        let stdout = &mut session.stdout;
        scope.spawn(move || sender.send(receive(stdout)).unwrap());
        receiver
            .recv_timeout(Duration::from_secs(8))
            .unwrap_or_else(|error| {
                let _ = session.child.kill();
                let status = session.child.wait();
                panic!("missing language-server response: {error}; child: {status:?}");
            })
    })
}

#[test]
fn rename_rejects_fifo_without_a_writer() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    let (mut session, _, rename) = rename_session(root);
    pause_preview(root, &mut session, &rename);
    let peer = root.join("src/peer.trn");
    fs::remove_file(&peer).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&peer)
            .status()
            .unwrap()
            .success()
    );
    release_preview(root);
    let response = receive_bounded(&mut session);
    assert_eq!(response["id"], 7, "{response}");
    assert_eq!(response["error"]["code"], -32801, "{response}");

    // The global preparation permit is available even with the FIFO in place.
    let other = "untitled:other.trn";
    session.notify(
        "textDocument/didOpen",
        &json!({"textDocument":{
            "uri":other, "languageId":"terrane", "version":1,
            "text":"namespace other\nfunction main;\n    print; 42\n"
        }}),
    );
    let diagnostics = receive_bounded(&mut session);
    assert_eq!(diagnostics["method"], "textDocument/publishDiagnostics");
    assert_eq!(diagnostics["params"]["uri"], other);
    assert_eq!(diagnostics["params"]["diagnostics"], json!([]));
    session.shutdown();
}

#[test]
fn queued_batches_wake_on_edit_and_close() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    let (mut session, main, rename) = rename_session(root);
    pause_preview(root, &mut session, &rename);
    let anchor = json!({"textDocument":{"uri":main}});
    let edit = |session: &mut Session, version: i32| {
        session.notify(
            "textDocument/didChange",
            &json!({
                "textDocument":{"uri":main,"version":version},
                "contentChanges":[{"text":MAIN}]
            }),
        );
    };
    let wait = |session: &mut Session, version: Option<i32>| {
        send(
            &mut session.stdin,
            &json!({
                "jsonrpc":"2.0","id":8,"method":"terrane/batchQuery",
                "params":{"textDocument":{"uri":main},"version":version}
            }),
        );
        let status = session.request("terrane/analysisStatus", &anchor);
        assert_eq!(status["result"]["state"], "queued", "{status}");
        assert_eq!(
            status["result"]["queries"][0]["operation"], "Batch query",
            "{status}"
        );
    };

    // Identical text still replaces the waiting request's document. No
    // preparation can finish until we release the preview below.
    edit(&mut session, 2);
    wait(&mut session, Some(2));
    edit(&mut session, 3);
    let stale = receive_bounded(&mut session);
    assert_eq!(stale["id"], 8, "{stale}");
    assert_eq!(stale["error"]["code"], -32801, "{stale}");
    wait(&mut session, None);
    edit(&mut session, 4);
    let pending = receive_bounded(&mut session);
    assert_eq!(pending["id"], 8, "{pending}");
    assert_eq!(pending["result"]["complete"], false, "{pending}");
    assert_eq!(
        pending["result"]["status"]["requestedVersion"], 4,
        "{pending}"
    );
    assert!(pending["result"].get("items").is_none());

    wait(&mut session, Some(4));
    session.notify("textDocument/didClose", &anchor);
    let first = receive_bounded(&mut session);
    let second = receive_bounded(&mut session);
    let (closed, cleared) = if first["id"] == 8 {
        (first, second)
    } else {
        (second, first)
    };
    assert_eq!(closed["id"], 8, "{closed}");
    assert_eq!(closed["error"]["code"], -32801, "{closed}");
    assert_eq!(
        cleared["method"], "textDocument/publishDiagnostics",
        "{cleared}"
    );
    assert_eq!(cleared["params"]["diagnostics"], json!([]));
    release_preview(root);
    let rejected = receive_bounded(&mut session);
    assert_eq!(rejected["id"], 7, "{rejected}");
    assert_eq!(rejected["error"]["code"], -32801, "{rejected}");
    session.shutdown();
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
