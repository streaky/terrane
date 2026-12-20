use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

/// Only for commands testing cache policy or mutating the cache directly.
/// A directory override alone would still read the user's config.yaml.
pub fn isolated(exe: impl AsRef<OsStr>, home: &Path) -> Command {
    let mut command = Command::new(exe);
    for (key, directory) in [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")] {
        if std::env::var_os(key).is_none() {
            command.env(key, std::env::home_dir().unwrap().join(directory));
        }
    }
    command
        .env("HOME", home)
        .env("TERRANE_CACHE_DIR", home.join("cache"));
    command
}
