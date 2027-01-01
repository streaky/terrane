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
    let check = || {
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
    check();
    let workspace = root.join(".trn/dependencies");
    let answers = workspace.join("program-oracle.json");
    let known = fs::read(&answers).unwrap();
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
    cache("clean");
    drop(reader);
    assert!(!cache("info").contains("native:"));
    check();
    assert_eq!(fs::read(answers).unwrap(), known);
    assert!(
        !cache("info").contains("native:"),
        "known answers should not recreate the collected builds"
    );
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
