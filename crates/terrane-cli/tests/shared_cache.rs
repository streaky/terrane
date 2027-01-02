use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;

#[path = "../../../tests/support/cache_command.rs"]
mod cache_command;
#[path = "../../../tests/support/fixture.rs"]
mod fixture;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        Self::under(&std::env::temp_dir())
    }

    fn under(parent: &Path) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = parent.join(format!(
            "terrane-shared-cache-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn command(&self) -> Command {
        let mut command = cache_command::isolated(env!("CARGO_BIN_EXE_terrane"), &self.0);
        command
            .env("TERRANE_CACHE_DIR", self.0.join("store"))
            .current_dir(&self.0);
        command
    }

    fn app(&self, name: &str, number: u32) -> PathBuf {
        let root = self.0.join(name);
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("package.toml"),
            "package = 'app'\n[namespaces]\napp = 'src'\n",
        )
        .unwrap();
        fs::write(
            root.join("src/main.trn"),
            format!("namespace app\nfunction main;\n    print; {number}\n"),
        )
        .unwrap();
        root
    }

    fn invoke(&self, command: &str, path: &Path) -> String {
        success(self.command().arg(command).arg(path).output().unwrap())
    }

    fn project(&self, root: &Path, args: &[&str]) -> String {
        success(
            self.command()
                .arg("cache")
                .args(args)
                .arg(root)
                .output()
                .unwrap(),
        )
    }

    fn phases(&self) -> Vec<PathBuf> {
        fs::read_dir(self.0.join("store/terrane-v1/phases"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect()
    }

    fn projection(&self) -> PathBuf {
        let slots = fs::read_dir(self.0.join("store/terrane-v1/projections"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|slot| slot.join("projection.bin").is_file())
            .collect::<Vec<_>>();
        let [slot] = slots.as_slice() else {
            panic!("expected a single managed projection: {slots:?}");
        };
        slot.clone()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn success(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn configured_location_overrides_and_safe_collection() {
    let fixture = Fixture::new();
    let home = fixture.0.join("home");
    let config = home.join(".terrane/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    let info = || {
        fixture
            .command()
            .env("HOME", &home)
            .env_remove("TERRANE_CACHE_DIR")
            .args(["cache", "info"])
            .output()
            .unwrap()
    };
    assert!(success(info()).contains(home.join(".terrane/cache").to_str().unwrap()));
    let root = fixture.0.join("store");
    fs::write(
        &config,
        "cache:\n  max-size: 1G\nlsp:\n  memory-limit: 2G\n",
    )
    .unwrap();
    assert!(success(info()).contains(home.join(".terrane/cache").to_str().unwrap()));
    fs::write(
        &config,
        format!(
            "cache:\n  directory: '{}'\n  max-age: 1d\n  max-size: 1MiB\n  gc-interval: 1h\n",
            root.display()
        ),
    )
    .unwrap();
    assert!(success(info()).contains(root.to_str().unwrap()));
    let other = fixture.0.join("elsewhere");
    assert!(
        success(
            fixture
                .command()
                .env("HOME", &home)
                .env("TERRANE_CACHE_DIR", &other)
                .args(["cache", "info"])
                .output()
                .unwrap()
        )
        .contains(other.to_str().unwrap())
    );
    let first = fixture.app("a", 7);
    fixture.invoke("rust", &first);
    let slots = fixture.phases();
    let [phase] = slots.as_slice() else {
        panic!("expected a single phase slot: {slots:?}")
    };
    let marker = File::open(phase.join(".lock")).unwrap();
    marker.set_modified(SystemTime::UNIX_EPOCH).unwrap();
    marker.lock_shared().unwrap();
    let sentinel = root.join("untouched");
    fs::write(&sentinel, "safe").unwrap();
    let gc = |mode| {
        success(
            fixture
                .command()
                .env("HOME", &home)
                .args(["cache", mode])
                .output()
                .unwrap(),
        )
    };
    gc("gc");
    assert!(phase.join("compilation.json").exists());
    gc("clean");
    assert!(phase.join("compilation.json").exists());
    drop(marker);
    gc("gc");
    assert!(!phase.exists());
    assert_eq!(fs::read_to_string(sentinel).unwrap(), "safe");
    fs::write(config, "cache:\n  directory: relative\n").unwrap();
    let rejected = info();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("absolute"));
}

#[test]
fn due_collection_finishes_after_a_short_lived_invocation() {
    let fixture = Fixture::new();
    let first = fixture.app("old", 1);
    fixture.invoke("rust", &first);
    let old = fixture.phases().pop().unwrap();
    for marker in [
        old.join(".lock"),
        fixture.0.join("store/terrane-v1/maintenance.lock"),
    ] {
        File::open(marker)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH)
            .unwrap();
    }
    fixture.invoke("rust", &fixture.app("new", 2));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while old.exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "expired phase was never collected"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        fixture
            .phases()
            .iter()
            .any(|path| path.join("compilation.json").is_file())
    );
}

#[test]
fn failed_background_collection_stays_due_until_success() {
    let fixture = Fixture::new();
    let old = fixture.app("old", 1);
    fixture.invoke("rust", &old);
    let expired = fixture.phases().pop().unwrap();
    let root = fixture.0.join("store/terrane-v1");
    let marker = File::open(root.join("maintenance.lock")).unwrap();
    marker.set_modified(SystemTime::UNIX_EPOCH).unwrap();
    File::open(expired.join(".lock"))
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH)
        .unwrap();

    // A non-directory at the retirement path makes the collector fail before
    // deleting anything. Wait for the actual child via its inherited lock.
    let obstruction = root.join(".retired");
    fs::write(&obstruction, "keep").unwrap();
    let app = fixture.app("current", 2);
    fixture.invoke("rust", &app);
    let pending = File::open(root.join("maintenance.pending")).unwrap();
    pending.lock().unwrap();
    assert_eq!(
        marker.metadata().unwrap().modified().unwrap(),
        SystemTime::UNIX_EPOCH
    );
    assert!(expired.exists());
    fs::remove_file(&obstruction).unwrap();

    // A second short-lived command must not race a still-pending job.
    fixture.invoke("rust", &app);
    assert!(expired.exists());
    assert_eq!(
        marker.metadata().unwrap().modified().unwrap(),
        SystemTime::UNIX_EPOCH
    );
    pending.unlock().unwrap();

    fixture.invoke("rust", &app);
    pending.lock().unwrap();
    assert!(!expired.exists());
    assert!(marker.metadata().unwrap().modified().unwrap() > SystemTime::UNIX_EPOCH);

    // An automatic job arriving after a successful collection must not
    // rescan. An explicit request still runs regardless of the interval.
    let current = fixture.phases().pop().unwrap();
    File::open(current.join(".lock"))
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH)
        .unwrap();
    success(
        fixture
            .command()
            .args(["cache", "gc", "--if-due"])
            .output()
            .unwrap(),
    );
    assert!(current.exists());
    success(fixture.command().args(["cache", "gc"]).output().unwrap());
    assert!(!current.exists());
}

#[test]
fn competing_compilers_wait_then_reuse_one_result() {
    let fixture = Fixture::new();
    let root = fixture.app("same", 101);
    let builders = (0..4)
        .map(|_| {
            fixture
                .command()
                .arg("build")
                .arg(&root)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect::<Vec<_>>();
    let mut reused = 0;
    for builder in builders {
        let output = builder.wait_with_output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        reused += usize::from(stderr.contains("reusing unchanged compilation"));
        let program = success(output);
        assert_eq!(
            success(Command::new(program.trim()).output().unwrap()).trim(),
            "101"
        );
    }
    assert_eq!(reused, 3);
    assert_eq!(fixture.phases().len(), 1);
}

#[test]
fn applications_with_equal_role_names_cannot_swap_binaries() {
    let fixture = Fixture::new();
    let a = fixture.app("first", 123);
    let b = fixture.app("second", 321);
    for (root, n) in [(&a, "123"), (&b, "321"), (&a, "123")] {
        assert_eq!(fixture.invoke("run", root).trim(), n);
    }
    assert_eq!(fixture.phases().len(), 2);
    assert_eq!(
        fs::read_dir(fixture.0.join("store/terrane-v1/native"))
            .unwrap()
            .count(),
        1
    );
}

#[test]
fn rebuilding_preserves_running_images_and_other_profiles() {
    use std::os::unix::fs::MetadataExt as _;
    let fixture = Fixture::new();
    let app = fixture.app("running", 42);
    let source = app.join("src/main.trn");
    let next = fs::read(&source).unwrap();
    fs::write(&source, "namespace app\nfunction main;\n    rust\n        std::io::stdin().read_line(&mut String::new()).unwrap();\n    print; 17\n").unwrap();
    let build = || PathBuf::from(fixture.invoke("build", &app).trim());
    let path = build();
    let old = File::open(&path).unwrap();
    let mut process = Command::new(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    fs::write(&source, next).unwrap();
    assert_eq!(build(), path);
    let new = File::open(&path).unwrap();
    assert_ne!(old.metadata().unwrap().ino(), new.metadata().unwrap().ino());
    assert_eq!(new.metadata().unwrap().nlink(), 1);
    let release = success(
        fixture
            .command()
            .args(["build", "--release"])
            .arg(&app)
            .output()
            .unwrap(),
    );
    assert_ne!(Path::new(release.trim()), path);
    assert_eq!(
        success(Command::new(release.trim()).output().unwrap()),
        "42\n"
    );
    assert_eq!(build(), path);
    assert_eq!(
        fs::metadata(&path).unwrap().ino(),
        new.metadata().unwrap().ino()
    );
    success(fixture.command().args(["cache", "clean"]).output().unwrap());
    assert_eq!(success(Command::new(&path).output().unwrap()), "42\n");
    drop(process.stdin.take());
    assert_eq!(success(process.wait_with_output().unwrap()), "17\n");
}

#[test]
fn portable_projection_replays_and_recovers_offline() {
    use std::os::unix::fs::MetadataExt as _;
    let exe = std::env::current_exe().unwrap();
    let fixture = Fixture::under(exe.parent().unwrap());
    let case = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/run/projected-static-associated-owner");
    let [a, b] = ["first", "second"].map(|name| {
        let root = fixture.0.join(name);
        fixture::copy_project(&case, &root);
        root
    });
    let check = |root: &Path| {
        success(
            fixture
                .command()
                .env("CARGO_NET_OFFLINE", "true")
                .arg("check")
                .arg(root)
                .output()
                .unwrap(),
        );
        let workspace = root.join(".trn/dependencies");
        assert!(!workspace.join("projection.json").exists());
        fs::read(workspace.join("projection.ref")).unwrap()
    };
    let reference = check(&a);
    let slot = fixture.projection();
    let path = slot.join("projection.bin");
    let payload = File::open(&path).unwrap();
    let lock = fs::read(a.join("terrane-dependencies.lock")).unwrap();
    assert_eq!(check(&b), reference);
    assert_eq!(fixture.projection(), slot);
    assert_eq!(check(&a), reference);
    assert_eq!(
        fs::metadata(&path).unwrap().ino(),
        payload.metadata().unwrap().ino()
    );
    assert!(!b.join(".trn/dependencies/target/rustdoc-57").exists());
    let b_ref = b.join(".trn/dependencies/projection.ref");
    fs::remove_file(&b_ref).unwrap();
    assert_eq!(check(&b), reference);
    assert_eq!(
        fs::metadata(&path).unwrap().ino(),
        payload.metadata().unwrap().ino()
    );
    fs::write(&path, b"partial payload").unwrap();
    assert_eq!(check(&a), reference);
    assert_ne!(
        fs::metadata(&path).unwrap().ino(),
        payload.metadata().unwrap().ino()
    );
    success(fixture.command().args(["cache", "clean"]).output().unwrap());
    assert!(!path.exists());
    assert_eq!(check(&b), reference);
    assert_eq!(fixture.projection(), slot);
    assert_eq!(fs::read(b.join("terrane-dependencies.lock")).unwrap(), lock);
}

#[cfg(unix)]
fn cache_stamps(
    root: &Path,
    matches: &impl Fn(&Path) -> bool,
) -> Vec<(PathBuf, u64, u64, SystemTime)> {
    use std::os::unix::fs::MetadataExt as _;
    let mut files = Vec::new();
    let mut pending = vec![root.to_owned()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let entry = entry.unwrap();
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() && matches(&entry.path()) {
                let metadata = entry.metadata().unwrap();
                files.push((
                    entry.path(),
                    metadata.dev(),
                    metadata.ino(),
                    metadata.modified().unwrap(),
                ));
            }
        }
    }
    files.sort_unstable();
    files
}

#[cfg(unix)]
fn native_directories(store: &Path) -> std::collections::BTreeSet<std::ffi::OsString> {
    fs::read_dir(store.join("native"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect()
}

#[cfg(unix)]
fn overlapping_projects(fixture: &Fixture) -> (PathBuf, PathBuf, String) {
    let case = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/run/projected-static-associated-owner");
    let [a, b] = ["first", "second"].map(|name| {
        let root = fixture.0.join(name);
        fixture::copy_project(&case, &root);
        root
    });
    let manifest = b.join("package.toml");
    let mut text = fs::read_to_string(&manifest).unwrap().replace(
        "[rust-dependencies.bytes]",
        "[rust-dependencies.wire]\npackage = 'bytes'",
    );
    text.push_str("\n[rust-dependencies.itoa]\nversion = \"=1.0.18\"\n");
    fs::write(manifest, text).unwrap();
    fs::write(
        b.join("src/main.trn"),
        "namespace app
from /deps/wire import BytesMut
function main;
    buffer = BytesMut::with_capacity; 8
    remaining = buffer.remaining_mut;
    print; remaining > 0
",
    )
    .unwrap();
    let expected = fs::read_to_string(case.join("stdout.txt")).unwrap();
    (a, b, expected)
}

#[cfg(unix)]
#[test]
fn overlapping_graphs_reuse_common_native_and_rustdoc_work() {
    // Rustdoc's sandbox must be able to see both the isolated home and projects.
    let exe = std::env::current_exe().unwrap();
    let fixture = Fixture::under(exe.parent().unwrap());
    let (a, b, expected) = overlapping_projects(&fixture);
    let run = |root: &Path, expected: &str| {
        let output = success(
            fixture
                .command()
                .current_dir(root)
                .env("PWD", root)
                .env("OLDPWD", root.parent().unwrap())
                .env("CARGO_NET_OFFLINE", "true")
                .env_remove("TERRANE_COVERAGE_DIR")
                .env("TERRANE_TEST_TIMING_FILE", root.join("timings"))
                .arg("run")
                .arg(root)
                .output()
                .unwrap(),
        );
        assert_eq!(output, expected);
    };
    let store = fixture.0.join("store/terrane-v1");
    let native = || {
        cache_stamps(&store.join("native"), &|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name.starts_with("libbytes")
                && matches!(
                    path.extension().and_then(|ext| ext.to_str()),
                    Some("rlib" | "rmeta")
                )
        })
    };
    let rustdoc = || {
        cache_stamps(&store.join("rustdoc"), &|path| {
            path.file_name().is_some_and(|name| name == "bytes.json")
        })
    };

    let directories = || native_directories(&store);
    run(&a, &expected);
    let original_directories = directories();
    let native_stamps = native();
    for extension in ["rlib", "rmeta"] {
        assert!(
            native_stamps
                .iter()
                .any(|stamp| stamp.0.extension().unwrap() == extension)
        );
    }
    let doc_stamps = rustdoc();
    assert_eq!(doc_stamps.len(), 1, "{doc_stamps:?}");
    run(&b, "true\n");
    let first_lock = fs::read_to_string(a.join("terrane-dependencies.lock")).unwrap();
    let second_lock = fs::read_to_string(b.join("terrane-dependencies.lock")).unwrap();
    assert!(!first_lock.contains("itoa"));
    assert!(second_lock.contains("itoa"));
    let reference = |root: &Path| fs::read(root.join(".trn/dependencies/projection.ref")).unwrap();
    assert_ne!(reference(&a), reference(&b));
    assert_eq!(native(), native_stamps);
    assert_eq!(directories(), original_directories);
    assert_eq!(rustdoc(), doc_stamps);

    // Removing payloads rather than references forces reconstruction of each
    // project's distinct composition without collecting shared native work.
    let projections = store.join("projections");
    for slot in fs::read_dir(projections).unwrap() {
        let payload = slot.unwrap().path().join("projection.bin");
        if payload.is_file() {
            fs::remove_file(payload).unwrap();
        }
    }
    run(&b, "true\n");
    run(&a, &expected);
    assert_eq!(native(), native_stamps);
    assert_eq!(rustdoc(), doc_stamps);
    assert_eq!(
        fs::read_to_string(a.join("terrane-dependencies.lock")).unwrap(),
        first_lock
    );
    assert_eq!(
        fs::read_to_string(b.join("terrane-dependencies.lock")).unwrap(),
        second_lock
    );

    // Force Cargo back into the same generated application in a new shell.
    // Reusing the published executable would not exercise directory selection.
    fs::remove_dir_all(a.join(".trn/build/application/artifacts")).unwrap();
    let output = fixture
        .command()
        .env("CARGO_NET_OFFLINE", "true")
        .env_remove("TERRANE_COVERAGE_DIR")
        .env("REVIEW_SESSION", "another-shell")
        .arg("run")
        .arg(&a)
        .output()
        .unwrap();
    assert_eq!(success(output), expected);
    assert_eq!(directories(), original_directories);
    assert_eq!(native(), native_stamps);
}

#[cfg(unix)]
fn patch_project(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let root = fixture.0.join("project");
    let case = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/run/projected-static-associated-owner");
    fixture::copy_project(&case, &root);
    let manifest = root.join("package.toml");
    let mut package = fs::read_to_string(&manifest).unwrap();
    package.push_str("\n[rust-dependencies.patch-witness]\nversion = '=0.1.0'\n");
    fs::write(manifest, package).unwrap();
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        "[patch.crates-io]\npatch-witness = { path = 'patch-witness' }\n",
    )
    .unwrap();
    let patch = root.join("patch-witness");
    fs::create_dir_all(patch.join("src")).unwrap();
    fs::write(
        patch.join("Cargo.toml"),
        "[package]\nname = 'patch-witness'\nversion = '0.1.0'\nedition = '2021'\n",
    )
    .unwrap();
    let source = patch.join("src/lib.rs");
    fs::write(
        root.join("src/main.trn"),
        "namespace app\nfunction main;\n    rust\n        println!(\"{}\", patch_witness::value());\n",
    )
    .unwrap();
    (root, source)
}

#[cfg(unix)]
#[test]
fn portable_patch_edits_reuse_independent_native_units() {
    let exe = std::env::current_exe().unwrap();
    let fixture = Fixture::under(exe.parent().unwrap());
    let (root, source) = patch_project(&fixture);
    let edit = |value| {
        fs::write(&source, format!("pub fn value() -> u32 {{ {value} }}\n")).unwrap();
    };
    let run = || {
        success(
            fixture
                .command()
                .env("CARGO_NET_OFFLINE", "true")
                .env_remove("TERRANE_COVERAGE_DIR")
                .arg("run")
                .arg(&root)
                .output()
                .unwrap(),
        )
    };
    let store = fixture.0.join("store/terrane-v1");
    let native = || {
        cache_stamps(&store.join("native"), &|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            // Both mounted libraries and the private runtime graph must
            // survive edits. The patch and generated packages must not.
            name.starts_with("lib")
                && !name.starts_with("libpatch_witness-")
                && !name.starts_with("libterrane_")
                && matches!(
                    path.extension().and_then(|ext| ext.to_str()),
                    Some("rlib" | "rmeta")
                )
        })
    };
    edit(11);
    assert_eq!(run(), "11\n");
    let directories = native_directories(&store);
    let original_time = fs::metadata(&source).unwrap().modified().unwrap();
    let payload = fs::read(fixture.projection().join("projection.bin")).unwrap();
    let projection: serde_json::Value =
        serde_json::from_slice(&payload[..payload.len() - 32]).unwrap();
    let contained = projection["containment"] == "Enforced";
    let original = native();
    for extension in ["rlib", "rmeta"] {
        assert!(
            original.iter().any(|stamp| {
                stamp
                    .0
                    .file_name()
                    .unwrap()
                    .as_encoded_bytes()
                    .starts_with(b"libbytes-")
                    && stamp.0.extension().unwrap() == extension
            }),
            "{original:?}"
        );
    }
    for value in [12, 13] {
        edit(value);
        // Equal length and the previous mtime must not hide a content edit.
        File::open(&source)
            .unwrap()
            .set_modified(original_time)
            .unwrap();
        assert_eq!(run(), format!("{value}\n"));
        let after = native();
        if contained {
            assert_eq!(after, original);
            assert_eq!(native_directories(&store), directories);
        } else {
            assert!(
                after.len() > original.len() && original.iter().all(|stamp| after.contains(stamp))
            );
        }
    }
    fs::remove_dir_all(root.join(".trn/build/application/artifacts")).unwrap();
    assert_eq!(run(), "13\n");
    if contained {
        assert_eq!(native(), original);
        assert_eq!(native_directories(&store), directories);
    }
}

#[cfg(unix)]
#[test]
fn mixed_graph_reuses_bytes_and_refreshes_host_inputs() {
    // Rustdoc's sandbox must be able to see the projects and isolated home.
    let exe = std::env::current_exe().unwrap();
    let fixture = Fixture::under(exe.parent().unwrap());
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/mixed-native");
    let [a, b] = ["first", "second"].map(|name| {
        let root = fixture.0.join(name);
        fixture::copy_project(&source, &root);
        root
    });
    let build_input =
        |root: &Path| root.join("fixture-registry/terrane-mixed-witness-0.1.0/build-input.txt");
    let macro_source =
        |root: &Path| root.join("fixture-registry/terrane-mixed-macro-0.1.0/src/lib.rs");
    let set_macro = |root: &Path, from: &str, to: &str| {
        let path = macro_source(root);
        let source = fs::read_to_string(&path).unwrap();
        assert!(source.contains(from));
        fs::write(path, source.replace(from, to)).unwrap();
    };
    fs::write(build_input(&b), "12\n").unwrap();
    set_macro(&b, "{ 21 }", "{ 22 }");

    let invoke = |command: &str, root: &Path| {
        success(
            fixture
                .command()
                .env("CARGO_NET_OFFLINE", "true")
                .env_remove("TERRANE_COVERAGE_DIR")
                .arg(command)
                .arg(root)
                .output()
                .unwrap(),
        )
    };
    let native = || {
        cache_stamps(&fixture.0.join("store/terrane-v1/native"), &|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name.starts_with("libbytes")
                && matches!(
                    path.extension().and_then(|ext| ext.to_str()),
                    Some("rlib" | "rmeta")
                )
        })
    };

    invoke("check", &a);
    let payload = fs::read(fixture.projection().join("projection.bin")).unwrap();
    let projection: serde_json::Value =
        serde_json::from_slice(&payload[..payload.len() - 32]).unwrap();
    let contained = projection["containment"] == "Enforced";
    let checked_bytes = native();
    assert!(
        checked_bytes
            .iter()
            .any(|stamp| stamp.0.extension().is_some_and(|ext| ext == "rmeta")),
        "{checked_bytes:?}"
    );
    assert_eq!(invoke("run", &a), "true\n11\n21\n");
    let bytes = native();
    assert!(
        checked_bytes.iter().all(|stamp| bytes.contains(stamp)),
        "check artifacts changed during run: {checked_bytes:?} vs {bytes:?}"
    );
    for extension in ["rlib", "rmeta"] {
        assert!(
            bytes
                .iter()
                .any(|stamp| stamp.0.extension().unwrap() == extension),
            "{bytes:?}"
        );
    }
    let check_storage = || {
        let after = native();
        if contained {
            assert_eq!(after, bytes);
        } else {
            // Without bind isolation the two distinct graphs need private builds.
            assert!(after.len() > bytes.len() && bytes.iter().all(|stamp| after.contains(stamp)));
        }
    };
    invoke("check", &b);
    check_storage();
    assert_eq!(invoke("run", &b), "true\n12\n22\n");
    check_storage();

    // Same-version edits independently affect the generated program, while
    // the unrelated registry library remains reusable.
    fs::write(build_input(&b), "13\n").unwrap();
    assert_eq!(invoke("run", &b), "true\n13\n22\n");
    set_macro(&b, "{ 22 }", "{ 23 }");
    assert_eq!(invoke("run", &b), "true\n13\n23\n");
    assert_eq!(invoke("run", &a), "true\n11\n21\n");
    check_storage();

    // Discard the published application so the offline replay goes through
    // Cargo again rather than merely executing the previous binary.
    fs::remove_dir_all(b.join(".trn/build/application/artifacts")).unwrap();
    assert_eq!(invoke("run", &b), "true\n13\n23\n");
    check_storage();
}

#[test]
fn known_proofs_survive_native_cache_collection() {
    // Rustdoc masks host /tmp. Keep the isolated home and patch visible to it.
    let exe = std::env::current_exe().unwrap();
    let fixture = Fixture::under(exe.parent().unwrap());
    let root = fixture.0.join("project");
    let case = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/run/projected-concrete-trait-operations");
    fixture::copy_project(&case, &root);
    let cache = |mode| success(fixture.command().args(["cache", mode]).output().unwrap());
    let check = |root: &Path| {
        success(
            fixture
                .command()
                .env("CARGO_INCREMENTAL", "1")
                .arg("check")
                .arg(root.join("package.toml"))
                .output()
                .unwrap(),
        );
    };
    check(&root);
    let workspace = root.join(".trn/dependencies");
    let slots = fs::read_dir(fixture.0.join("store/terrane-v1/proofs"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    let answers = slots
        .iter()
        .map(|slot| slot.join("program-oracle.json"))
        .find(|path| path.is_file())
        .unwrap();
    let known = fs::read(&answers).unwrap();
    let local = workspace.join("program-oracle.json");
    fs::write(&local, b"local user data").unwrap();
    assert!(cache("info").contains("native:"));
    assert!(
        !workspace
            .join("target/debug/build/terrane_dependency_projection")
            .exists()
    );
    // Evict only the native work, not the projection whose declarations
    // would otherwise need a fresh Rustdoc build before caller proofs.
    let reader = File::open(fixture.projection().join(".lock")).unwrap();
    reader.lock_shared().unwrap();
    let proof_readers = slots
        .iter()
        .map(|slot| {
            let guard = File::open(slot.join(".lock")).unwrap();
            guard.lock_shared().unwrap();
            guard
        })
        .collect::<Vec<_>>();
    fs::create_dir_all(fixture.0.join(".terrane")).unwrap();
    fs::write(
        fixture.0.join(".terrane/config.yaml"),
        "cache:\n  max-size: 1B\n",
    )
    .unwrap();
    cache("gc");
    let info = fixture.project(&root, &["info", "--project"]);
    assert!(
        info.contains("proofs:") && info.contains("projections:"),
        "{info}"
    );
    assert!(!info.contains("  native:"), "{info}");
    drop(reader);
    drop(proof_readers);
    assert!(!cache("info").contains("native:"));
    check(&root);
    assert_eq!(fs::read(&answers).unwrap(), known);
    assert!(
        !cache("info").contains("native:"),
        "known answers should not recreate the collected builds"
    );
    assert_eq!(fs::read(&local).unwrap(), b"local user data");
    cache("gc");
    assert!(!answers.exists());
    let other = fixture.0.join("other-project");
    fixture::copy_project(&case, &other);
    check(&root);
    check(&other);
    let program_slots = fs::read_dir(fixture.0.join("store/terrane-v1/proofs"))
        .unwrap()
        .map(|entry| entry.unwrap().path().join("program-oracle.json"))
        .filter(|path| path.is_file())
        .collect::<Vec<_>>();
    assert_eq!(
        program_slots.len(),
        2,
        "each workspace has a private answer slot"
    );
    assert_eq!(fs::read(&local).unwrap(), b"local user data");
}

#[test]
fn native_builds_bypass_a_busy_directory_then_reuse_it() {
    let fixture = Fixture::new();
    let build = |name| {
        let app = fixture.app(name, 0);
        fs::write(
            app.join("src/main.trn"),
            "namespace app\nfunction main;\n    rust\n        println!(\"{}\", env!(\"CARGO_BUILD_BUILD_DIR\"));\n",
        ).unwrap();
        PathBuf::from(fixture.invoke("run", &app).trim())
    };
    let first = build("first");
    let marker = File::open(first.parent().unwrap().join(".lock")).unwrap();
    marker.lock_shared().unwrap();
    let other = build("other");
    assert_ne!(first, other, "Cargo would block behind the active build");
    drop(marker);
    assert_eq!(build("later"), first);
}

#[test]
fn project_cleanup_is_selective_and_repeatable_offline() {
    let fixture = Fixture::new();
    let root = fixture.app("mixed", 29);
    let trn = root.join(".trn");
    fs::create_dir_all(root.join("tests/unit")).unwrap();
    fs::write(
        root.join("tests/unit/smoke.trn"),
        "namespace app\nfunction test-smoke;\n    return\n",
    )
    .unwrap();
    let offline = |command| {
        success(
            fixture
                .command()
                .env("CARGO_NET_OFFLINE", "true")
                .arg(command)
                .arg(&root)
                .output()
                .unwrap(),
        )
    };
    let binary = PathBuf::from(offline("build").trim());
    let original = fs::read(&binary).unwrap();
    let phase = fixture.phases().pop().unwrap();
    let snapshot = trn.join("cache/compilation.json");
    let staged = trn.join("cache/target/debug/terrane_program_application");
    fs::create_dir_all(staged.parent().unwrap()).unwrap();
    fs::copy(phase.join("compilation.json"), &snapshot).unwrap();
    fs::copy(&binary, &staged).unwrap();
    let export = trn.join("cache/target/debug/user-export.rs");
    fs::write(&export, "published").unwrap();
    let marker = File::open(phase.join(".lock")).unwrap();
    marker.set_modified(SystemTime::UNIX_EPOCH).unwrap();
    let info = fixture.project(&root.join("package.toml"), &["info", "--project"]);
    for expected in [
        "\npublished artifacts: 1 file,",
        "rebuildable local work:",
        "recognized legacy data: 2 files",
        "unclassified files: 1 file,",
        "referenced shared storage:",
        "  native:",
        "  phases:",
    ] {
        assert!(info.contains(expected), "{info}");
    }
    assert_eq!(
        marker.metadata().unwrap().modified().unwrap(),
        SystemTime::UNIX_EPOCH
    );
    let clean = || fixture.project(&root, &["clean", "--project"]);
    let role = File::open(trn.join("locks/application.lock")).unwrap();
    role.lock().unwrap();
    assert!(clean().contains("skipped 2: busy file or workspace"));
    drop(role);
    let preview = success(
        fixture
            .command()
            .current_dir(&root)
            .args(["cache", "clean", "--project", "--dry-run"])
            .output()
            .unwrap(),
    );
    assert!(
        preview.contains("would remove 2 files")
            && preview.contains("obsolete compiler snapshot")
            && preview.contains("duplicate staged Cargo executable")
            && preview.contains("kept published outputs"),
        "{preview}"
    );
    assert!(staged.is_file() && snapshot.is_file());
    assert_eq!(preview.replacen("would remove", "removed", 1), clean());
    assert!(!snapshot.exists() && !staged.exists());
    assert!(clean().contains("removed 0 files"));
    assert_eq!(fs::read(&export).unwrap(), b"published");
    assert_eq!(fs::read(&binary).unwrap(), original);
    assert!(phase.join("compilation.json").exists());
    assert_eq!(success(Command::new(&binary).output().unwrap()), "29\n");
    offline("check");
    assert!(offline("test").contains("passed /app::test-smoke"));
}

#[test]
fn project_cleanup_rechecks_cargo_locks_and_skips_ambiguous_files() {
    use std::os::unix::fs::{MetadataExt as _, symlink};
    let fixture = Fixture::new();
    let root = fixture.app("legacy", 7);
    let trn = root.join(".trn");
    let workspace = trn.join("dependencies");
    let profile = workspace.join("target/debug");
    let unit = profile.join("incremental/terrane_probe_1-0blm5ppweheq4");
    let session = unit.join("s-hplx9068ad-0pn8byr-working");
    fs::create_dir_all(&session).unwrap();
    let graph = session.join("dep-graph.part.bin");
    fs::write(&graph, b"RSIC\0\0partial").unwrap();
    let cargo = profile.join(".cargo-build-lock");
    let lock = unit.join("s-hplx9068ad-0pn8byr.lock");
    let oracle = workspace.join("oracle.lock");
    for marker in [&lock, &cargo, &oracle] {
        fs::write(marker, []).unwrap();
    }
    let inode = lock.metadata().unwrap().ino();
    let clean = || fixture.project(&root, &["clean", "--project"]);
    assert!(
        clean().contains("removed 0 files"),
        "a target name is not ownership"
    );
    fs::write(workspace.join("Cargo.toml"), "[package]\nname = \"terrane_dependency_projection\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n").unwrap();
    for marker in [&lock, &cargo, &oracle] {
        let held = File::open(marker).unwrap();
        held.lock_shared().unwrap();
        assert!(clean().contains("busy file or workspace"));
        assert!(graph.is_file());
    }
    let outside = fixture.0.join("outside");
    fs::write(&outside, b"RSIC\0\0outside").unwrap();
    symlink(&outside, session.join("dep-graph.bin")).unwrap();
    fs::hard_link(&outside, session.join("query-cache.bin")).unwrap();
    fs::hard_link(&outside, session.join("work-products.bin")).unwrap();
    let nested = unit.join("s-hplx9068ad-0pn8byr-deadbeef");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("package.toml"), "package = 'nested'").unwrap();
    fs::write(nested.join("dep-graph.bin"), b"RSIC\0\0nested").unwrap();
    let offline = trn.join("packages/offline");
    fs::create_dir_all(&offline).unwrap();
    let keep = [
        workspace.join("projection.json"),
        trn.join("projection-cache.json"),
        workspace.join("Cargo.lock"),
        workspace.join("oracle.json"),
        offline.join("source.trn"),
        session.join("notes"),
        profile.join("export.tar"),
    ];
    for path in &keep {
        fs::write(path, b"keep").unwrap();
    }
    let info = fixture.project(&root, &["info", "--project"]);
    assert!(
        info.contains("foreign or multiply linked file: 1 file,"),
        "{info}"
    );
    let cleaned = clean();
    assert!(
        cleaned.contains("removed 1 file,")
            && cleaned.contains("nested project")
            && cleaned.contains("symbolic link")
            && cleaned.contains("multiply linked"),
        "{cleaned}"
    );
    assert!(!graph.exists());
    assert!(session.join("dep-graph.bin").is_symlink());
    assert!(nested.join("dep-graph.bin").is_file());
    assert_eq!(lock.metadata().unwrap().ino(), inode);
    assert_eq!(outside.metadata().unwrap().nlink(), 3);
    for path in &keep {
        assert_eq!(fs::read(path).unwrap(), b"keep");
    }
    assert!(clean().contains("removed 0 files"));
}

fn legacy_workspace(old: &Path) -> PathBuf {
    fs::create_dir_all(old.join("src")).unwrap();
    let source = old.join("src/main.rs");
    fs::write(&source, "// Generated deterministically by Terrane 0.1\n").unwrap();
    fs::write(
        old.join("Cargo.toml"),
        "[package]\nname = \"terrane_program\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        old.join("terrane-build.toml"),
        "version = 1\n\n[[sources]]\npath = \"src/main.trn\"\nrust-toolchain = \"system\"\n",
    )
    .unwrap();
    fs::write(old.join("Cargo.lock"), "version = 4\n").unwrap();
    source
}

#[test]
fn project_cleanup_requires_exact_fingerprints_in_generated_roles() {
    let fixture = Fixture::new();
    let root = fixture.app("identities", 7);
    let role = root.join(".trn/build/test-unit");
    let marker = role.join(".artifact-identity");
    let digest = "ab12".repeat(16);
    let clean = || fixture.project(&root, &["clean", "--project"]);

    // A generated manifest for a different role does not establish ownership.
    legacy_workspace(&role);
    fs::write(&marker, &digest).unwrap();
    assert!(clean().contains("removed 0 files"));
    assert_eq!(fs::read_to_string(&marker).unwrap(), digest);
    fs::write(
        role.join("Cargo.toml"),
        "[package]\nname = \"terrane_program_test_unit\"\nversion = \"0.0.0\"\n",
    )
    .unwrap();
    for invalid in [
        digest[..63].to_owned(),
        "z".repeat(64),
        digest.to_uppercase(),
        format!("{digest}\n"),
    ] {
        fs::write(&marker, &invalid).unwrap();
        assert!(clean().contains("removed 0 files"));
        assert_eq!(fs::read_to_string(&marker).unwrap(), invalid);
    }

    let keep = [
        role.join("artifacts/check-success"),
        role.join("artifacts/debug/terrane_program.terrane-identity"),
        root.join(".trn/dependencies/rust-survey/sysroot/core/host/.artifact-identity"),
    ];
    for path in &keep {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, &digest).unwrap();
    }
    fs::write(&marker, &digest).unwrap();
    let info = fixture.project(&root, &["info", "--project"]);
    assert!(
        info.contains("obsolete role fingerprint: 1 file,"),
        "{info}"
    );
    let held = File::open(&marker).unwrap();
    held.lock_shared().unwrap();
    assert!(clean().contains("skipped 1: busy file or workspace"));
    drop(held);
    let preview = fixture.project(&root, &["clean", "--project", "--dry-run"]);
    assert!(preview.contains("would remove 1 file,"), "{preview}");
    assert!(marker.is_file());
    assert_eq!(preview.replacen("would remove", "removed", 1), clean());
    assert!(!marker.exists());
    assert!(clean().contains("removed 0 files"));
    for path in keep {
        assert_eq!(fs::read_to_string(path).unwrap(), digest);
    }
}

#[test]
fn project_cleanup_verifies_hash_named_records_and_keeps_ownership_evidence() {
    let fixture = Fixture::new();
    let root = fixture.app("legacy", 7);
    let trn = root.join(".trn");
    let workspace = trn.join("dependencies");
    fs::create_dir_all(&workspace).unwrap();
    let key = "a".repeat(64);
    let projection = workspace.join(format!("projection-{key}.json"));
    let owner = workspace.join(format!("owner-rustdoc-{key}.json"));
    let bounds = workspace.join(format!("oracle-{key}.json"));
    let calls = workspace.join(format!("oracle-calls-{key}.json"));
    let body = serde_json::json!({
        "cache_identity": key, "content_hash": "b".repeat(64),
        "dependencies": [{"name":"dep","package":"dep","version":"1.0.0","items":[],"declined":[]}],
        "containment":"Enforced", "bound_dependencies":[], "source":"Local",
        "probes":[], "probe_wall_time_ms":0, "removed":[],
        "resolution":{"outcome":"LocalRustdoc","events":[]}
    });
    fs::write(&projection, body.to_string()).unwrap();
    fs::write(
        &owner,
        r#"{"root":0,"includes_private":false,"index":{"0":{"name":"dep"}},"paths":{},"format_version":57}"#,
    ).unwrap();
    let batch = |question| {
        serde_json::json!({
            "evidence":[{"question":question,"answer":"Yes"}],
            "compiled_probe_count":1, "wall_time_ms":17
        })
    };
    let bound = batch(serde_json::json!({"rust_type":"bool","rust_bound":"Copy"}));
    let call = batch(serde_json::json!({"label":"call","source":"fn main() {}"}));
    fs::write(&bounds, bound.to_string()).unwrap();
    fs::write(&calls, call.to_string()).unwrap();
    let clean = || fixture.project(&root, &["clean", "--project"]);
    assert!(clean().contains("removed 0 files"));
    fs::write(workspace.join("Cargo.toml"), "[package]\nname = \"terrane_dependency_projection\"\nversion = \"0.0.0\"\nedition = \"2024\"\n").unwrap();
    let other = "c".repeat(64);
    let mut incomplete = bound.clone();
    incomplete["compiled_probe_count"] = 2.into();
    let keep = [
        (
            workspace.join(format!("projection-{other}.json")),
            body.to_string(),
        ),
        (
            workspace.join(format!("owner-rustdoc-{other}.json")),
            "{}".into(),
        ),
        (
            workspace.join(format!("owner-rustdoc-{key}.identity")),
            key.clone(),
        ),
        (
            workspace.join(format!("oracle-{other}.json")),
            call.to_string(),
        ),
        (
            workspace.join(format!("oracle-calls-{other}.json")),
            bound.to_string(),
        ),
        (
            workspace.join(format!("oracle-{}.json", "d".repeat(64))),
            incomplete.to_string(),
        ),
        (workspace.join("oracle-not-a-hash.json"), bound.to_string()),
    ];
    for (file, contents) in &keep {
        fs::write(file, contents).unwrap();
    }
    let lock = File::create(workspace.join("resolution.lock")).unwrap();
    lock.lock().unwrap();
    assert!(clean().contains("skipped 4: busy file or workspace"));
    drop(lock);
    let old = trn.join("build").join(&key);
    let source = legacy_workspace(&old);
    let info = fixture.project(&root, &["info", "--project"]);
    assert!(
        info.contains("generated workspace ownership evidence: 2 files"),
        "{info}"
    );
    let preview = fixture.project(&root, &["clean", "--project", "--dry-run"]);
    assert!(preview.contains("would remove 5 files"), "{preview}");
    let eligible = [projection, owner, bounds, calls, source];
    assert!(eligible.iter().all(|path| path.is_file()));
    assert_eq!(preview.replacen("would remove", "removed", 1), clean());
    assert!(eligible.iter().all(|path| !path.exists()));
    assert!(clean().contains("removed 0 files"));
    for (file, contents) in keep {
        assert_eq!(fs::read_to_string(file).unwrap(), contents);
    }
    for name in ["Cargo.toml", "terrane-build.toml", "Cargo.lock"] {
        assert!(old.join(name).is_file());
    }
}

#[test]
fn project_cleanup_requires_build_script_receipts() {
    let fixture = Fixture::new();
    let root = fixture.app("scripts", 7);
    let workspace = root.join(".trn/dependencies");
    let profile = workspace.join("target/rustdoc-57/debug");
    let out = profile.join("build/multer/6a79454071f4fa59/out");
    fs::create_dir_all(&out).unwrap();
    fs::write(
        workspace.join("Cargo.toml"),
        "[package]\nname = \"terrane_dependency_projection\"\nversion = \"0.0.0\"\n",
    )
    .unwrap();
    let script = out.join("build_script_build");
    let receipt = script.with_extension("d");
    fs::write(&script, b"\x7fELF").unwrap();
    let clean = || fixture.project(&root, &["clean", "--project"]);
    assert!(clean().contains("removed 0 files"));
    let record =
        |output| format!("{output}.d: /registry/build.rs\n\n{output}: /registry/build.rs\n");
    fs::write(&receipt, record("/elsewhere/build_script_build")).unwrap();
    assert!(clean().contains("removed 0 files"));
    let previous = Path::new("/prior").join(script.strip_prefix(&root).unwrap());
    fs::write(&receipt, record(previous.to_str().unwrap())).unwrap();
    let lock = File::create(profile.join(".cargo-build-lock")).unwrap();
    lock.lock().unwrap();
    assert!(clean().contains("busy file or workspace") && script.is_file());
    drop(lock);
    assert!(clean().contains("removed 1 file,"));
    assert!(!script.exists() && receipt.is_file());
}

#[test]
fn project_commands_never_fall_back_to_global_clean() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    let root = fixture.app("no-cache", 1);
    let info = fixture.project(&root, &["info", "--project"]);
    assert!(
        info.contains("referenced shared storage: 0 files"),
        "{info}"
    );
    assert!(!root.join(".trn").exists() && !fixture.0.join("store").exists());
    let other = fixture.app("shared", 2);
    fixture.invoke("rust", &other);
    let phase = fixture.phases().pop().unwrap();
    let file = phase.join("compilation.json");
    fs::create_dir_all(other.join(".trn/cache")).unwrap();
    let local = other.join(".trn/cache/compilation.json");
    fs::copy(&file, &local).unwrap();
    symlink(other.join(".trn"), root.join(".trn")).unwrap();
    let clean = fixture.project(&root, &["clean", "--project"]);
    assert!(
        clean.contains("symbolic link") && local.is_file(),
        "{clean}"
    );
    symlink(&other, fixture.0.join("alias")).unwrap();
    symlink(&fixture.0, fixture.0.join("parent")).unwrap();
    let linked = fixture.0.join("linked-manifest");
    fs::create_dir(&linked).unwrap();
    symlink(other.join("package.toml"), linked.join("package.toml")).unwrap();
    for path in ["alias", "parent/shared", "linked-manifest/package.toml"] {
        for action in ["info", "clean"] {
            let output = fixture
                .command()
                .args(["cache", action, "--project", path])
                .output()
                .unwrap();
            let error = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(3), "{error}");
            assert!(
                error.contains("symbolic links") && error.contains("real path"),
                "{error}"
            );
            assert!(file.is_file() && local.is_file());
        }
    }
    for args in [
        &["clean", "--dry-run"][..],
        &["gc", "--project"],
        &["info", "--project", "--dry-run"],
        &["clean", "--project", "missing"],
        &["clean", "--project", "shared", "other"],
        &["clean", "--project", "--project"],
    ] {
        assert!(
            !fixture
                .command()
                .arg("cache")
                .args(args)
                .output()
                .unwrap()
                .status
                .success(),
            "{args:?}"
        );
        assert!(file.is_file() && local.is_file());
    }
}
