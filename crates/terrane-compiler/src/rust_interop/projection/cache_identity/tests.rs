use super::*;

#[test]
fn missing_rustc_host_is_an_error() {
    let error = host_target("rustc 1.99.0\nrelease: 1.99.0\n").unwrap_err();
    assert!(error.message.contains("did not report a `host:` line"));
}

#[test]
fn target_reads_cargo_config() {
    let directory = std::env::temp_dir().join(format!(
        "terrane-projection-target-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(directory.join(".cargo")).unwrap();
    fs::write(
        directory.join(".cargo/config.toml"),
        "[build]\ntarget = \"wasm32-unknown-unknown\"\n",
    )
    .unwrap();
    assert_eq!(
        selected_target(
            &crate::cache_identity::cargo_configuration(&directory).unwrap(),
            "host: x86_64-unknown-linux-gnu",
        )
        .unwrap(),
        "wasm32-unknown-unknown"
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn rejects_json_target_config() {
    let directory = std::env::temp_dir().join(format!(
        "terrane-projection-relative-target-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let workspace = directory.join("projection-workspace");
    fs::create_dir_all(directory.join(".cargo")).unwrap();
    fs::create_dir_all(&workspace).unwrap();
    let config = directory.join(".cargo/config.toml");
    for target in ["\"targets/custom.json\"", "[\"targets/custom.json\"]"] {
        fs::write(&config, format!("[build]\ntarget = {target}\n")).unwrap();
        let configuration = crate::cache_identity::cargo_configuration(&workspace).unwrap();
        let error = selected_target(&configuration, "host: x86_64-unknown-linux-gnu").unwrap_err();
        assert!(
            error
                .message
                .contains("JSON target specifications are not supported for dependency projection"),
            "{error:?}"
        );
        assert!(error.message.contains("`targets/custom.json`"));
    }
    fs::remove_dir_all(directory).unwrap();
}
