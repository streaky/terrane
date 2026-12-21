use super::{MAIN, Session, fresh_fixture, fs, json, package, symlink, uri};

#[test]
fn obsolete_batch_anchor_beats_pending_and_failed_status() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    fs::write(root.join("package.toml"), "[namespaces\n").unwrap();
    let path = root.join("main.trn");
    let source = "namespace app\nfunction main;\n    print; 'Hello'\n";
    fs::write(&path, source).unwrap();
    let main = uri(&path);
    let mut session = Session::start(json!({}));
    assert_eq!(session.open(&main, source)[0]["code"], "S2060");
    let mut params = json!({"textDocument":{"uri": main}, "version":0});
    let failed = session.request("terrane/batchQuery", &params);
    assert_eq!(failed["error"]["code"], -32801, "{failed}");

    // Invalidate the prepared revision so a zero-wait query would queue work.
    assert_eq!(session.open("untitled:other.trn", source), json!([]));
    params["waitMs"] = json!(0);
    let pending = session.request("terrane/batchQuery", &params);
    assert_eq!(pending["error"]["code"], -32801, "{pending}");
    session.shutdown();
}

#[test]
fn batch_versions_belong_to_exact_open_uris() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("package.toml"),
        "package = 'app'\n[namespaces]\napp = 'src'\n",
    )
    .unwrap();
    let source = "namespace app\nfunction first;\n    print; 'real'\nfunction main;\n    first;\n";
    let path = root.join("src/main.trn");
    fs::write(&path, source).unwrap();
    symlink(root.join("src"), root.join("alias")).unwrap();
    let real = uri(&path);
    let alias = uri(&root.join("alias/main.trn"));
    let mut session = Session::start(json!({}));
    assert_eq!(session.open(&real, source), json!([]));
    assert_eq!(
        session.open(&alias, &source.replace("first", "other")),
        json!([])
    );
    for (anchor, conflict) in [(&real, &alias), (&alias, &real)] {
        let response = session.request("terrane/batchQuery", &json!({
            "textDocument":{"uri":anchor}, "version":1, "items":[
                {"id":"alias", "uri":conflict, "version":1, "position":{"line":4,"character":4}},
                {"id":"exact", "version":1, "position":{"line":4,"character":4}}
            ]
        }));
        let items = &response["result"]["items"];
        assert_eq!(items[0]["error"]["code"], "stale-version", "{response}");
        assert_eq!(
            items[1]["definition"]["known"]["uri"],
            anchor.as_str(),
            "{response}"
        );
    }
    session.shutdown();
}

#[test]
fn refreshed_test_tier_is_not_a_production_dependant() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    let lib = root.join("library");
    fs::create_dir_all(lib.join("src")).unwrap();
    fs::write(
        lib.join("package.toml"),
        "package = 'example/lib'\nartifact = 'library'\n[namespaces]\n'example/lib' = 'src'\n",
    )
    .unwrap();
    let answer = "namespace example/lib\npublic function answer int;\n    return 42\n";
    let library = lib.join("src/lib.trn");
    fs::write(&library, answer).unwrap();
    let app = root.join("app");
    fs::create_dir_all(app.join("src/prod")).unwrap();
    fs::create_dir_all(app.join("src/checks")).unwrap();
    let manifest = app.join("package.toml");
    let config = "package = 'app'\n[namespaces]\napp = 'src/checks'\n[terrane-dependencies.example.lib]\npath = '../library'\n";
    fs::write(&manifest, config).unwrap();
    fs::write(
        app.join("src/prod/main.trn"),
        "namespace app\nfunction main;\n    print; 'Hello'\n",
    )
    .unwrap();
    let path = app.join("src/checks/check.trn");
    let check =
        "namespace app\nfrom /example/lib import answer\nfunction test-answer;\n    _ = answer;\n";
    fs::write(&path, check).unwrap();
    let mut session = Session::start(json!({}));
    let caller = uri(&path);
    assert_eq!(session.open(&caller, check), json!([]));
    fs::write(
        &manifest,
        config.replace("'src/checks'", "'src/prod'") + "[testing]\nunit = 'src/checks'\n",
    )
    .unwrap();
    let lib_uri = uri(&library);
    assert_eq!(session.open(&lib_uri, answer), json!([]));
    let impact = session.request("terrane/changeImpact", &json!({
        "textDocument":{"uri":lib_uri}, "position":{"line":1,"character":16}, "includeTests":false
    }));
    assert_eq!(impact["result"]["dependants"], json!([]), "{impact}");
    let status = session.request(
        "terrane/analysisStatus",
        &json!({"textDocument":{"uri":caller}}),
    );
    assert_eq!(status["result"]["scope"]["tier"], "unit", "{status}");
    assert_eq!(status["result"]["state"], "ready", "{status}");
    session.shutdown();
}

#[test]
fn forged_hierarchy_does_not_refresh_a_consumer() {
    let fixture = fresh_fixture();
    let root = &fixture.0;
    package(root);
    let main = uri(&root.join("src/main.trn"));
    let mut session = Session::start(json!({
        "rootUri":uri(root), "initializationOptions":{"allowConsumerExecution":"workspace"}
    }));
    assert_eq!(session.open(&main, MAIN), json!([]));
    let prepared = session.request(
        "textDocument/prepareCallHierarchy",
        &json!({
            "textDocument":{"uri":main}, "position":{"line":2,"character":9}
        }),
    );
    let item = &prepared["result"][0];
    assert_eq!(item["name"], "run", "{prepared}");
    let request = root.join("request.json");
    fs::remove_file(&request).unwrap();
    // Use a real alias to invalidate the production graph. An unrelated
    // untitled buffer no longer requires another consumer pass.
    let alias = root.join("alias.trn");
    symlink(root.join("src/main.trn"), &alias).unwrap();
    let other = uri(&alias);
    assert_eq!(session.open(&other, MAIN), json!([]));
    fs::remove_file(&request).unwrap();
    let mut forged = item.clone();
    forged["data"]["identity"] = json!("other");
    let mut wrong_uri = item.clone();
    wrong_uri["uri"] = json!(other);
    let mut wrong_snapshot = item.clone();
    wrong_snapshot["data"]["snapshotId"] = json!("other");
    for method in ["callHierarchy/incomingCalls", "callHierarchy/outgoingCalls"] {
        for invalid in [&forged, &wrong_uri, &wrong_snapshot] {
            let response = session.request(method, &json!({"item":invalid}));
            assert_eq!(response["error"]["code"], -32801, "{response}");
            assert!(!request.exists(), "{method} refreshed an invalid context");
        }
    }
    let valid = session.request("callHierarchy/incomingCalls", &json!({"item":item}));
    assert_eq!(valid["result"][0]["from"]["name"], "main", "{valid}");
    assert!(request.exists());
    session.shutdown();
}
