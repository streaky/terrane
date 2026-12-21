use super::{
    MAIN, Session, TEST, fresh_fixture, fs, json, package, receive, receive_notification, send, uri,
};
use serde_json::Value;
use std::process::Command;

fn point(uri: &str, line: u32, character: u32) -> Value {
    json!({"textDocument":{"uri":uri}, "position":{"line":line,"character":character}})
}

#[test]
fn batch_keeps_zero_missing_and_stale_distinct() {
    let source = "namespace app\n# 𐐀\nfunction take; text string\n    print; text\nfunction main;\n    item string = 'abc'\n    take; item\n    print; item\n";
    let uri = "untitled:batch.trn";
    let mut session = Session::start(json!({}));
    assert_eq!(session.open(uri, source), json!([]));
    let doc = json!({"textDocument":{"uri":uri}});
    let status = session.request("terrane/analysisStatus", &doc);
    assert_eq!(status["result"]["state"], "ready", "{status}");
    let mut params = json!({"textDocument":{"uri":uri}, "version":1, "diagnostics":[uri,uri], "items":[
        {"id":"take", "position":{"line":2,"character":9}},
        {"id":"main", "position":{"line":4,"character":9}},
        {"id":"no-symbol", "position":{"line":5,"character":20}},
        {"id":"middle", "position":{"line":1,"character":3}},
        {"id":"old", "version":0, "position":{"line":4,"character":9}},
        {"id":"other", "uri":"file:///unrelated.trn", "position":{"line":0,"character":0}},
        {"id":"use", "position":{"line":6,"character":5}, "definition":true}
    ]});
    let result = session.request("terrane/batchQuery", &params);
    let answers = &result["result"]["items"];
    assert_eq!(
        result["result"]["snapshotId"], status["result"]["snapshotId"],
        "{result}"
    );
    assert_eq!(result["result"]["complete"], false);
    assert_eq!(
        answers[0]["references"]["known"][0]["range"]["start"],
        json!({"line":6,"character":4})
    );
    assert_eq!(answers[1]["references"], json!({"known":[]}));
    assert_eq!(answers[2]["references"], "unresolved", "{answers}");
    assert_eq!(answers[3]["error"]["code"], "invalid-position");
    assert_eq!(answers[4]["error"]["code"], "stale-version");
    assert_eq!(answers[5]["error"]["code"], "unknown-source");
    assert_eq!(answers[6]["definition"], answers[0]["definition"]);
    assert!(answers[6].get("references").is_none());
    assert_eq!(result["result"]["diagnostics"].as_array().unwrap().len(), 1);
    params["version"] = json!(0);
    assert_eq!(
        session.request("terrane/batchQuery", &params)["error"]["code"],
        -32801
    );
    let why = session.request("terrane/explainOwnership", &point(uri, 6, 11));
    let fact = &why["result"]["explanation"]["known"];
    assert_eq!(fact["action"], "clone", "{why}");
    assert_eq!(fact["implicit"], true);
    assert!(fact["evidence"].as_array().unwrap().iter().any(|site| {
        site["role"] == "later-read" && site["location"]["range"]["start"]["line"] == 7
    }));
    session.shutdown();
}

#[test]
fn hierarchy_retains_callers_and_rejects_stale_items() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    let library = root.join("library");
    fs::create_dir_all(library.join("src")).unwrap();
    fs::write(
        library.join("package.toml"),
        "package = 'example/lib'\nartifact = 'library'\n[namespaces]\n'example/lib' = 'src'\n",
    )
    .unwrap();
    let lib = "namespace example/lib\npublic function answer int;\n    return 42\n";
    let lib_file = library.join("src/lib.trn");
    fs::write(&lib_file, lib).unwrap();
    let mut session = Session::start(json!({}));
    let mut callers = Vec::new();
    for name in ["first", "second", "unopened"] {
        let app = root.join(name);
        fs::create_dir_all(app.join("src")).unwrap();
        fs::write(app.join("package.toml"), format!("package = '{name}'\n[namespaces]\n{name} = 'src'\n[terrane-dependencies.example.lib]\npath = '../library'\n")).unwrap();
        let file = app.join("src/main.trn");
        let text = format!(
            "namespace {name}\nfrom /example/lib import answer as local-answer\nfunction main;\n    _ = local-answer;\n    _ = local-answer;\n"
        );
        fs::write(&file, &text).unwrap();
        if name != "unopened" {
            let app_uri = uri(&file);
            assert_eq!(session.open(&app_uri, &text), json!([]));
            callers.push(app_uri);
        }
    }
    let selected = session.request(
        "textDocument/prepareCallHierarchy",
        &point(&callers[0], 3, 9),
    );
    let item = &selected["result"][0];
    assert_eq!(item["uri"], uri(&lib_file), "{selected}");
    assert_eq!(
        item["selectionRange"]["start"],
        json!({"line":1,"character":16})
    );
    let incoming = session.request("callHierarchy/incomingCalls", &json!({"item":item}));
    let groups = incoming["result"]
        .as_array()
        .unwrap_or_else(|| panic!("{incoming}"));
    assert_eq!(groups.len(), 2, "{incoming}");
    for (group, caller) in groups.iter().zip(&callers) {
        assert_eq!(group["from"]["uri"], *caller);
        assert_eq!(group["fromRanges"].as_array().unwrap().len(), 2);
        let outgoing = session.request(
            "callHierarchy/outgoingCalls",
            &json!({"item":group["from"]}),
        );
        assert_eq!(outgoing["result"][0]["to"]["uri"], uri(&lib_file));
        assert_eq!(outgoing["result"][0]["fromRanges"], group["fromRanges"]);
    }
    let lib_uri = uri(&lib_file);
    assert_eq!(session.open(&lib_uri, lib), json!([]));
    let impact = session.request("terrane/changeImpact", &point(&lib_uri, 1, 17));
    let dependants = impact["result"]["dependants"]
        .as_array()
        .unwrap_or_else(|| panic!("{impact}"));
    assert_eq!(dependants.len(), 2, "{impact}");
    assert_eq!(
        dependants[1]["impact"]["known"]["callers"][0]["item"]["uri"],
        callers[1]
    );
    session.notify("textDocument/didChange", &json!({"textDocument":{"uri":callers[0],"version":2},"contentChanges":[{"text":"namespace first\nfunction main;\n"}]}));
    let _ = receive_notification(&mut session.stdout, "textDocument/publishDiagnostics");
    let stale = session.request("callHierarchy/incomingCalls", &json!({"item":item}));
    assert_eq!(stale["error"]["code"], -32801, "{stale}");
    session.shutdown();
}

#[test]
fn failed_manifest_and_stale_overlay_are_not_empty_results() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    fs::create_dir_all(root.join("src")).unwrap();
    let manifest = root.join("package.toml");
    fs::write(&manifest, "[namespaces\n").unwrap();
    let source = "namespace app\nfunction main;\n    print; 'Hello'\n";
    let path = root.join("src/main.trn");
    fs::write(&path, source).unwrap();
    let main = uri(&path);
    let doc = json!({"textDocument":{"uri":main}});
    let mut session = Session::start(json!({}));
    assert_eq!(session.open(&main, source)[0]["code"], "S2060");
    let failure = session.request("terrane/analysisStatus", &doc);
    assert_eq!(failure["result"]["state"], "failed");
    assert_eq!(failure["result"]["error"]["code"], "invalid-package");
    assert!(session.references(&main, 1)["result"].is_null());
    let batch = session.request("terrane/batchQuery", &doc);
    assert_eq!(batch["result"]["status"]["state"], "failed");
    assert!(batch["result"].get("items").is_none());
    fs::write(manifest, "package = 'app'\n[namespaces]\napp = 'src'\n").unwrap();
    session.notify(
        "textDocument/didChange",
        &json!({"textDocument":{"uri":main,"version":2},"contentChanges":[{"text":source}]}),
    );
    let diagnostics = receive_notification(&mut session.stdout, "textDocument/publishDiagnostics");
    assert_eq!(diagnostics["params"]["diagnostics"], json!([]));
    let ready = session.request("terrane/analysisStatus", &doc);
    assert_eq!(ready["result"]["state"], "ready");
    assert_eq!(ready["result"]["analyzedVersion"], 2);
    assert_eq!(session.open("untitled:separate.trn", source), json!([]));
    let unrelated = session.request("terrane/analysisStatus", &doc);
    assert_eq!(unrelated["result"]["state"], "ready");
    let alias = root.join("alias.trn");
    std::os::unix::fs::symlink(&path, &alias).unwrap();
    assert_eq!(session.open(&uri(&alias), source), json!([]));
    let stale = session.request("terrane/analysisStatus", &doc);
    assert_eq!(stale["result"]["state"], "stale");
    assert_eq!(
        stale["result"]["lastSuccessfulSnapshotId"],
        ready["result"]["snapshotId"]
    );
    let refreshed = session.request("terrane/batchQuery", &json!({"textDocument":{"uri":main},"items":[{"id":"main","position":{"line":1,"character":9}}]}));
    assert_eq!(
        refreshed["result"]["items"][0]["references"],
        json!({"known":[]})
    );
    session.shutdown();
}

#[test]
fn test_impact_respects_overlays_blockers_and_authority() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    package(root);
    let main = uri(&root.join("src/main.trn"));
    let command = uri(&root.join("checks/command.trn"));
    let mut session = Session::start(json!({}));
    assert_eq!(session.open(&main, MAIN)[0]["code"], "S2060");
    let blocked = session.request("terrane/changeImpact", &point(&main, 2, 9));
    assert_eq!(blocked["result"]["impact"], "invalid", "{blocked}");
    let batch = session.request("terrane/batchQuery", &json!({"textDocument":{"uri":main}, "diagnostics":[main], "items":[{"id":"run","position":{"line":2,"character":9}}]}));
    assert_eq!(batch["result"]["items"][0]["references"], "invalid");
    assert_eq!(
        batch["result"]["diagnostics"][0]["diagnostics"][0]["code"],
        "S2060"
    );
    assert!(!root.join("request.json").exists());
    session.shutdown();
    let mut session = Session::start(
        json!({"rootUri": uri(root), "initializationOptions":{"allowConsumerExecution":"workspace"}}),
    );
    assert_eq!(session.open(&main, MAIN), json!([]));
    assert_eq!(session.open(&command, TEST), json!([]));
    let impact = session.request("terrane/changeImpact", &point(&main, 2, 9));
    let result = &impact["result"];
    let tiers = &result["testTiers"];
    assert_eq!(tiers[0]["state"], "blocked", "{impact}");
    assert!(
        tiers[0]["error"]["message"]
            .as_str()
            .unwrap()
            .contains("missing")
    );
    assert_eq!(tiers[1]["state"], "empty");
    assert_eq!(tiers[2]["state"], "ready", "{impact}");
    assert_eq!(tiers[2]["tests"][0]["path"][0]["uri"], command);
    assert_eq!(tiers[2]["tests"][0]["path"][1]["name"], "run");
    assert_eq!(
        result["impact"]["known"]["callers"][0]["item"]["name"],
        "main"
    );
    assert_eq!(result["complete"], false);
    assert_eq!(
        session.references(&main, 5)["result"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    session.shutdown();
}

fn cancel_progress_request(session: &mut Session, id: i32) {
    session.notify("$/cancelRequest", &json!({"id":id}));
    let mut ended = false;
    let mut canceled = false;
    while !ended || !canceled {
        let message = receive(&mut session.stdout);
        if message["id"] == id {
            assert_eq!(message["error"]["code"], -32800, "{message}");
            canceled = true;
        } else if message["params"]["value"]["kind"] == "end" {
            ended = true;
        } else {
            assert_eq!(message["method"], "$/progress", "{message}");
        }
    }
}

#[test]
fn live_status_and_cancel_do_not_own_shared_preparation() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    package(root);
    let manifest = root.join("package.toml");
    let original = fs::read_to_string(&manifest).unwrap();
    fs::write(
        &manifest,
        original.replace(
            "cat response.json",
            "printf ready > started; timeout 8 cat release >/dev/null || exit 1; cat response.json",
        ),
    )
    .unwrap();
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
    session.notify(
        "textDocument/didOpen",
        &json!({"textDocument":{"uri":main, "languageId":"terrane", "version":1,"text":MAIN}}),
    );
    let ready = Command::new("timeout")
        .current_dir(root)
        .args(["8", "cat", "started"])
        .output()
        .unwrap();
    assert_eq!(ready.stdout, b"ready");
    search_independent_package(&mut session, root);
    let doc = json!({"textDocument":{"uri":main}});
    send(
        &mut session.stdin,
        &json!({"jsonrpc":"2.0","id":7,"method":"textDocument/references","params":{
            "textDocument":{"uri":main}, "position":{"line":5,"character":8}, "context":{"includeDeclaration":false}, "workDoneToken":"query"
        }}),
    );
    let begin = receive_notification(&mut session.stdout, "$/progress");
    assert_eq!(begin["params"]["value"]["kind"], "begin");
    // Fill ordinary request admission behind one consumer. The next request
    // must fail promptly, without starving control traffic or zero-wait probes.
    let waiters = 10..41;
    for id in waiters.clone() {
        send(
            &mut session.stdin,
            &json!({"jsonrpc":"2.0","id":id,"method":"textDocument/references","params":{
                "textDocument":{"uri":main}, "position":{"line":5,"character":8},
                "context":{"includeDeclaration":false}
            }}),
        );
    }
    let overflow = session.references(&main, 5);
    assert_eq!(overflow["error"]["code"], -32000, "{overflow}");
    let status = session.request("terrane/analysisStatus", &doc);
    assert_eq!(status["result"]["phase"], "preparing-consumers", "{status}");
    assert_eq!(
        status["result"]["queries"].as_array().unwrap().len(),
        waiters.len() + 1
    );
    let pending = session.request(
        "terrane/batchQuery",
        &json!({"textDocument":{"uri":main}, "waitMs":0}),
    );
    assert_eq!(pending["result"]["status"]["retry"], "wait", "{pending}");
    assert!(pending["result"].get("items").is_none());
    cancel_progress_request(&mut session, 7);
    let status = session.request("terrane/analysisStatus", &doc);
    assert_eq!(status["result"]["lastQuery"]["outcome"], "canceled");
    for id in waiters {
        session.notify("$/cancelRequest", &json!({"id":id}));
        let response = receive(&mut session.stdout);
        assert_eq!(response["id"], id, "{response}");
        assert_eq!(response["error"]["code"], -32800, "{response}");
    }
    fs::write(&manifest, original).unwrap();
    assert!(
        Command::new("timeout")
            .current_dir(root)
            .args(["8", "sh", "-c", "echo resume > release"])
            .status()
            .unwrap()
            .success()
    );
    let diagnostics = receive_notification(&mut session.stdout, "textDocument/publishDiagnostics");
    assert_eq!(diagnostics["params"]["diagnostics"], json!([]));
    assert_eq!(
        session.references(&main, 5)["result"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    session.shutdown();
}

fn search_independent_package(session: &mut Session, root: &std::path::Path) {
    // A cold document in another package must complete while this consumer
    // is still waiting on its FIFO. No latency threshold or sleep needed.
    let peer = root.join("peer");
    fs::create_dir_all(peer.join("src")).unwrap();
    fs::write(
        peer.join("package.toml"),
        "package = 'peer'\n[namespaces]\npeer = 'src'\n",
    )
    .unwrap();
    let text = "namespace peer\nfunction run int;\n    return 42\nfunction main;\n    _ = run;\n";
    fs::write(peer.join("src/main.trn"), text).unwrap();
    let other = uri(&peer.join("src/main.trn"));
    assert_eq!(session.open(&other, text), json!([]));
    let found = session.references(&other, 4);
    assert_eq!(found["result"].as_array().unwrap().len(), 2, "{found}");
}
