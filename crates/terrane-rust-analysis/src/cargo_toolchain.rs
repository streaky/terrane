use std::cell::RefCell;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

thread_local! {
    static TARGET_OVERRIDE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Run native queries and Cargo subprocesses for an explicit target without
/// mutating the process environment shared with other compiler/editor requests.
pub fn with_cargo_target<T>(target: &str, operation: impl FnOnce() -> T) -> T {
    struct Restore(Option<String>);
    impl Drop for Restore {
        fn drop(&mut self) {
            TARGET_OVERRIDE.with(|current| *current.borrow_mut() = self.0.take());
        }
    }
    let _restore =
        Restore(TARGET_OVERRIDE.with(|current| current.replace(Some(target.to_owned()))));
    operation()
}

/// The explicit target selected by the current native-query operation.
#[must_use]
pub fn cargo_target_override() -> Option<String> {
    TARGET_OVERRIDE.with(|target| target.borrow().clone())
}

// These identify the invoking shell or test run, not a generated workspace.
// Keep the exclusions and the environment actually inherited by Cargo in sync:
// even a build script must not be able to observe a value we ignore.
const BOOKKEEPING: &[&str] = &[
    "PWD",
    "OLDPWD",
    "SHLVL",
    "_",
    crate::TestBuild::POOL,
    "TERRANE_TEST_TIMING_FILE",
];

/// Inherited inputs for compiler snapshots, Rustdoc and bound verification.
pub fn cargo_environment() -> impl Iterator<Item = (OsString, OsString)> {
    std::env::vars_os().filter(|(name, _)| !BOOKKEEPING.iter().any(|&key| name == key))
}

/// Makes Cargo use `sccache` only when `TERRANE_SCCACHE=1` explicitly opts in.
///
/// An absolute wrapper path keeps the declared decision valid for contained Cargo processes.
pub fn configure_cargo_command(command: &mut Command) {
    for variable in BOOKKEEPING {
        command.env_remove(variable);
    }
    let path = (std::env::var_os("TERRANE_SCCACHE").as_deref() == Some(OsStr::new("1")))
        .then(|| std::env::var_os("PATH"))
        .flatten();
    configure_cargo_command_from_path(command, path.as_deref());
    if let Some(target) = cargo_target_override() {
        command.env("CARGO_BUILD_TARGET", target);
    }
}

pub fn configure_projection_cargo_command(command: &mut Command) {
    configure_cargo_command(command);
    command.env("RUSTUP_AUTO_INSTALL", "0");
    for variable in [
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_ENCODED_RUSTDOCFLAGS",
        "RUSTFLAGS",
        "RUSTDOCFLAGS",
    ] {
        command.env_remove(variable);
    }
}

fn configure_cargo_command_from_path(command: &mut Command, path: Option<&OsStr>) {
    if let Some(sccache) = sccache_on_path(path) {
        command.env("RUSTC_WRAPPER", sccache);
    }
}

fn sccache_on_path(path: Option<&OsStr>) -> Option<PathBuf> {
    let executable = format!("sccache{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(path?).find_map(|directory| {
        let candidate = directory.join(&executable);
        is_executable(&candidate)
            .then(|| candidate.canonicalize().ok())
            .flatten()
    })
}

fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn finds_executable_sccache() {
        let root =
            std::env::temp_dir().join(format!("terrane-sccache-path-{}", std::process::id()));
        let unavailable = root.join("unavailable");
        let available = root.join("available");
        fs::create_dir_all(&unavailable).unwrap();
        fs::create_dir_all(&available).unwrap();
        let executable_name = format!("sccache{}", std::env::consts::EXE_SUFFIX);
        fs::write(unavailable.join(&executable_name), []).unwrap();
        let expected = available.join(&executable_name);
        fs::write(&expected, []).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            fs::set_permissions(&expected, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let path = std::env::join_paths([&unavailable, &available]).unwrap();
        assert_eq!(sccache_on_path(Some(&path)), Some(expected));
        assert_eq!(sccache_on_path(None), None);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn configures_an_absolute_rustc_wrapper_only_when_available() {
        let root =
            std::env::temp_dir().join(format!("terrane-sccache-command-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let expected = root.join(format!("sccache{}", std::env::consts::EXE_SUFFIX));
        fs::write(&expected, []).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            fs::set_permissions(&expected, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let mut command = Command::new("cargo");
        let path = std::env::join_paths([&root]).unwrap();
        configure_cargo_command_from_path(&mut command, Some(&path));
        assert!(command.get_envs().any(|(key, value)| {
            key == "RUSTC_WRAPPER" && value.is_some_and(|value| value == expected.as_os_str())
        }));

        let mut command = Command::new("cargo");
        configure_cargo_command_from_path(&mut command, None);
        assert!(!command.get_envs().any(|(key, _)| key == "RUSTC_WRAPPER"));

        fs::remove_dir_all(root).unwrap();
    }
}
