//! Probes discard only the generated package. A private leased build can
//! also retire the packages affected by a changed local dependency.
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{
    Observation, ProjectionError, ProjectionOracle, Target, cargo_command, classify_probe_answers,
    io_error,
};

pub(super) fn sources(
    workspace: &Path,
) -> Result<impl std::ops::Deref<Target = PathBuf>, ProjectionError> {
    let src = workspace.join("src");
    let bins = src.join("bin");
    ensure_directory(&src)
        .and_then(|()| ensure_directory(&bins))
        .and_then(|()| clear_sources(&bins))
        .map_err(io_error("prepare projection probe directory"))?;
    Ok(std::mem::DropGuard::new(bins, |bins| {
        // An interrupted batch is cleared before the next writer creates its inputs.
        let _ = clear_sources(&bins).and_then(|()| fs::remove_dir(bins));
    }))
}

fn clear_sources(bins: &Path) -> io::Result<()> {
    // A standalone survey can point at an authored Rust package. Never
    // replace its unrelated binaries while recovering interrupted inputs.
    for entry in fs::read_dir(bins)? {
        let entry = entry?;
        let name = entry.file_name();
        let generated = name
            .to_str()
            .and_then(|s| s.strip_suffix(".rs"))
            .is_some_and(|stem| {
                [
                    super::BOUND_PROBE_PREFIX,
                    super::CALL_PROBE_PREFIX,
                    super::TYPE_PROBE_PREFIX,
                ]
                .iter()
                .any(|prefix| {
                    stem.strip_prefix(prefix)
                        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                })
            });
        if !generated || !entry.file_type()?.is_file() {
            return Err(io::Error::other(format!(
                "unrelated file in projection probe directory: {}",
                entry.path().display()
            )));
        }
        fs::remove_file(entry.path())?;
    }
    Ok(())
}

pub(super) fn write_source(
    directory: &Path,
    name: &str,
    source: &str,
) -> Result<(), ProjectionError> {
    use std::io::Write as _;
    fs::File::create_new(directory.join(format!("{name}.rs")))
        .and_then(|mut file| file.write_all(source.as_bytes()))
        .map_err(io_error("write projection probe"))
}

fn ensure_directory(path: &Path) -> io::Result<()> {
    match fs::create_dir(path) {
        Err(error)
            if error.kind() == io::ErrorKind::AlreadyExists
                && path.symlink_metadata()?.is_dir() =>
        {
            Ok(())
        }
        result => result,
    }
}

// One admission and one set of mounts cover the entire verification, even
// when stale candidates require a second Cargo invocation.
pub(super) struct ProbeBuild {
    lease: Option<super::CargoBuild>,
    permit: crate::TestBuild,
}

impl ProjectionOracle<'_> {
    pub(super) fn acquire_build(&self) -> Result<ProbeBuild, ProjectionError> {
        let permit = crate::TestBuild::acquire().map_err(io_error("schedule projection probes"))?;
        let lease = self
            .lease
            .as_ref()
            .map(|(graph, lease)| lease.acquire(graph, self.containment))
            .transpose()
            .map_err(io_error("lease projection probe build directory"))?
            .flatten();
        Ok(ProbeBuild { lease, permit })
    }

    pub(super) fn check_probes(
        &self,
        build: &ProbeBuild,
        package_id: Option<&str>,
        names: &BTreeMap<String, Target>,
        capture: bool,
    ) -> Result<(Vec<Observation>, Option<[u8; 32]>), ProjectionError> {
        let ProbeBuild { lease, permit } = build;
        let workspace = self
            .workspace
            .canonicalize()
            .map_err(io_error("resolve probe workspace"))?;
        let target = workspace.join("target");
        ensure_directory(&target).map_err(io_error("prepare projection target directory"))?;
        let local;
        let directory = if let Some(build) = lease {
            &build.directory
        } else {
            // Standalone surveys and uncached compiler sessions still keep dependency
            // work, but must never clean a caller's configured build directory.
            local = target.join("terrane-probes");
            ensure_directory(&local).map_err(io_error("create local probe build directory"))?;
            &local
        };
        let packages = [workspace_package(&workspace)?];
        clear_packages(directory, "debug", &packages)
            .map_err(io_error("clear interrupted projection probes"))?;
        let mut command = cargo_command(&workspace, self.containment, lease.as_ref())?;
        permit.configure(&mut command);
        command
            .env("CARGO_INCREMENTAL", "0")
            .env("CARGO_TARGET_DIR", target)
            .env("CARGO_BUILD_BUILD_DIR", directory)
            .args([
                "check",
                if names.is_empty() { "--lib" } else { "--bins" },
                "--keep-going",
                "--offline",
                "--frozen",
                "--message-format=json",
            ]);
        #[cfg(feature = "work-observation")]
        super::COMPILED_PROBES.set(super::COMPILED_PROBES.get() + names.len());
        let mut inputs = lease
            .as_ref()
            .filter(|_| capture)
            .map(super::artifacts::Inputs::new);
        let result = command
            .output()
            .map_err(io_error("cannot run projection probe"))
            .and_then(|output| {
                classify_probe_answers(&output, &workspace, package_id, names, inputs.as_mut())
            });
        // Also retire rejected targets and incomplete batches. Never let a recycled
        // name's diagnostics, fingerprint or metadata become input to another check.
        let cleanup = clear_packages(directory, "debug", &packages)
            .map_err(io_error("retire projection probes"));
        let answers = result?;
        cleanup?;
        Ok((answers, inputs.and_then(|inputs| inputs.finish(&workspace))))
    }
}

fn workspace_package(workspace: &Path) -> Result<String, ProjectionError> {
    let manifest = fs::read_to_string(workspace.join("Cargo.toml"))
        .map_err(io_error("read probe manifest"))?;
    let manifest = toml::from_str::<toml::Value>(&manifest).map_err(|error| ProjectionError {
        message: format!("invalid probe manifest: {error}"),
    })?;
    manifest
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(toml::Value::as_str)
        .filter(|name| {
            Path::new(name)
                .file_name()
                .is_some_and(|file| file == *name)
        })
        .map(str::to_owned)
        .ok_or_else(|| ProjectionError {
            message: "missing or invalid projection probe package name".to_owned(),
        })
}

impl super::CargoBuild {
    /// Discard packages affected by a local source change while this lane is
    /// exclusively leased. Call before attaching shared library directories.
    ///
    /// # Errors
    /// Returns invalid component names or a failure to retire a package.
    pub fn clear_packages(&self, profile: &str, packages: &[String]) -> io::Result<()> {
        if std::iter::once(profile)
            .chain(packages.iter().map(String::as_str))
            .any(|part| Path::new(part).file_name().is_none_or(|name| name != part))
        {
            return Err(io::Error::other("invalid Cargo profile or package name"));
        }
        clear_packages(&self.directory, profile, packages)
    }
}

// The pinned toolchains group even failed checks under
// [<target>/]<profile>/build/<package>/<unit>/{fingerprint,out}. Look at both
// layouts without inferring the target or following directory symlinks.
fn clear_packages(directory: &Path, profile: &str, packages: &[String]) -> io::Result<()> {
    clear_profile(directory, profile, packages)?;
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_name() != profile && entry.file_type()?.is_dir() {
            clear_profile(&entry.path(), profile, packages)?;
        }
    }
    Ok(())
}

fn clear_profile(base: &Path, profile: &str, packages: &[String]) -> io::Result<()> {
    let mut path = base.to_owned();
    for part in [profile, "build"] {
        path.push(part);
        match path.symlink_metadata() {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(io::Error::other("invalid Cargo build directory")),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        }
    }
    for package in packages {
        remove_tree(&path.join(package))?;
    }
    Ok(())
}

fn remove_tree(path: &Path) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}
