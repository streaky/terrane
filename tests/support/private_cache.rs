//! Only for tests that need a cold cache or deliberately damage or remove entries.
//! Cache settings are process-wide, so changing the parent environment would also
//! redirect unrelated tests running on other libtest threads.
use std::fs;
use std::os::unix::fs::DirBuilderExt as _;
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "cache_command.rs"]
pub mod cache_command;

/// Returns true in the parent once this test has passed in its own process.
#[must_use]
pub fn run() -> bool {
    const CHILD: &str = "TERRANE_PRIVATE_CACHE_TEST";
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    let exe = std::env::current_exe().unwrap();
    // Keep the cache visible to contained Cargo builds, which mask /tmp.
    let parent = exe.parent().unwrap();
    if std::env::var_os(CHILD).as_deref() == Some(std::ffi::OsStr::new(name)) {
        let home = std::env::home_dir().unwrap();
        assert_eq!(home.parent(), Some(parent));
        assert_eq!(
            std::env::var_os("TERRANE_CACHE_DIR").unwrap(),
            home.join("cache")
        );
        return false;
    }
    let home = loop {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!("terrane-test-{}-{id}", std::process::id()));
        match fs::DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => {
                break std::mem::DropGuard::new(path, |path| fs::remove_dir_all(path).unwrap());
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => panic!("cannot create private test home: {error}"),
        }
    };
    let output = cache_command::isolated(exe, &home)
        .args(["--exact", name, "--nocapture"])
        .env(CHILD, name)
        .output()
        .unwrap();
    assert!(
        output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
        "{output:?}"
    );
    true
}
