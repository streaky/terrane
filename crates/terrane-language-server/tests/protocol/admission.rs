use super::{MAIN, Session, TEST, fresh_fixture, fs, json, package, receive, send, uri};
use serde_json::Value;
use std::process::Command;

fn hot_batch(session: &mut Session, main: &str) -> Value {
    let batch = json!({"textDocument":{"uri":main}, "waitMs":0});
    let response = session.request("terrane/batchQuery", &batch);
    if response["result"].get("status").is_none() {
        return response;
    }
    // If the external-input interval elapsed, join the refresh with a request
    // that doesn't need a query worker, then probe the refreshed document.
    let definition = session.request(
        "textDocument/definition",
        &json!({"textDocument":{"uri":main}, "position":{"line":5,"character":8}}),
    );
    assert_eq!(definition["result"]["uri"], main, "{definition}");
    session.request("terrane/batchQuery", &batch)
}

#[test]
fn hot_batch_refuses_to_queue_behind_impact_workers() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    package(root);
    // One populated test tier gives each impact exactly one consumer to pause.
    fs::remove_file(root.join("tests/unit/other.trn")).unwrap();
    fs::write(root.join("checks/command.trn"), TEST).unwrap();
    let manifest = root.join("package.toml");
    // Open the release FIFO before signaling. Each consumer reads one byte,
    // so the test can release all four with a single write, in any order.
    let command = fs::read_to_string(&manifest).unwrap().replace(
        "cat > request.json; cat response.json",
        "cat >/dev/null; if test -f pause; then timeout 8 sh -c 'exec 3<>release; printf x > started; dd bs=1 count=1 status=none <&3 >/dev/null' || exit 1; fi; cat response.json",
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
    let unformatted = MAIN.replace("function main;", "function main;   ");
    assert_eq!(session.open(&main, &unformatted), json!([]));
    fs::write(root.join("pause"), "").unwrap();
    for id in 2..=5 {
        send(
            &mut session.stdin,
            &json!({"jsonrpc":"2.0", "id":id, "method":"terrane/changeImpact", "params":{
                "textDocument":{"uri":main}, "position":{"line":2,"character":9}, "includeDependants":false
            }}),
        );
    }
    let ready = Command::new("timeout")
        .current_dir(root)
        .args([
            "8",
            "sh",
            "-c",
            "dd bs=4 count=1 iflag=fullblock status=none 0<>started",
        ])
        .output()
        .unwrap();
    assert_eq!(ready.stdout, b"xxxx", "{ready:?}");
    fs::remove_file(root.join("pause")).unwrap();
    let busy = hot_batch(&mut session, &main);
    assert_eq!(busy["error"]["code"], -32000, "{busy}");
    assert_eq!(
        busy["error"]["message"],
        "Server busy; retry after outstanding requests finish"
    );

    // All four impact searches are still paused. Syntax requests must answer
    // before we release them, using the open buffer rather than the disk file.
    let document = json!({"textDocument":{"uri":main}});
    let tokens = session.request("textDocument/semanticTokens/full", &document);
    assert_eq!(tokens["result"]["resultId"], "1", "{tokens}");
    assert_eq!(tokens["result"]["data"][2], "namespace".len(), "{tokens}");
    let symbols = session.request("textDocument/documentSymbol", &document);
    assert!(
        symbols["result"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["name"] == "run")
    );
    let formatted = session.request(
        "textDocument/formatting",
        &json!({"textDocument":{"uri":main},"options":{"tabSize":4,"insertSpaces":true}}),
    );
    let text = formatted["result"][0]["newText"].as_str().unwrap();
    assert!(text.contains("function main;\n"), "{formatted}");

    assert!(
        Command::new("timeout")
            .current_dir(root)
            .args(["8", "sh", "-c", "printf xxxx > release"])
            .status()
            .unwrap()
            .success()
    );
    for _ in 2..=5 {
        let impact = receive(&mut session.stdout);
        assert_eq!(
            impact["result"]["testTiers"][2]["state"], "ready",
            "{impact}"
        );
    }
    let success = hot_batch(&mut session, &main);
    assert_eq!(success["result"]["complete"], true, "{success}");
    assert_eq!(success["result"]["items"], json!([]));
    session.shutdown();
}
