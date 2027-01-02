//! Owns generated Cargo workspaces, execution, metadata, and resolved dependency locks.
mod bounds;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use super::{
    Containment, ProjectedBoundDependency, ProjectionError, RUSTDOC_TOOLCHAIN, RustDependency,
    io_error, write_cache_atomically, write_if_changed,
};
pub(super) use crate::native_hydration::DEPENDENCY_LOCK_FILE;
use crate::shared_cache::overlap::Placement;

pub(super) const TIMING_FILE: &str = "TERRANE_TEST_TIMING_FILE";

/// Cargo can turn an index read error into "no matching package" in frozen
/// mode. Keep the error visible without changing the effective build
/// environment (and hence the Rustdoc cache key) when timing is enabled.
pub(super) fn default_registry_log() -> Option<&'static str> {
    std::env::var_os("CARGO_LOG")
        .is_none()
        .then_some("cargo::sources::registry::index::cache=debug")
}

pub(super) fn seed_dependency_lock(root: &Path, workspace: &Path) -> Result<(), ProjectionError> {
    let path = root.join(DEPENDENCY_LOCK_FILE);
    let Ok(bytes) = fs::read(&path) else {
        return Ok(());
    };
    fs::create_dir_all(workspace).map_err(io_error("create dependency projection workspace"))?;
    write_if_changed(&workspace.join("Cargo.lock"), &bytes)
}

pub(super) fn persist_dependency_lock(
    root: &Path,
    workspace: &Path,
) -> Result<String, ProjectionError> {
    let text = fs::read_to_string(workspace.join("Cargo.lock"))
        .map_err(io_error("read complete resolved dependency lock"))?;
    let path = root.join(DEPENDENCY_LOCK_FILE);
    if !fs::read(&path).is_ok_and(|existing| existing == text.as_bytes()) {
        write_cache_atomically(&path, &[text.as_bytes()])?;
    }
    Ok(text)
}

pub(super) fn write_workspace_with_bound_dependencies(
    root: &Path,
    workspace: &Path,
    dependencies: &[RustDependency],
    bound_dependencies: &[ProjectedBoundDependency],
) -> Result<(), ProjectionError> {
    // The base manifest was already written and resolved under this lock.
    if bound_dependencies.is_empty() {
        return Ok(());
    }
    let mut dependencies = dependencies.to_vec();
    for dependency in bound_dependencies {
        if let Some(existing) = dependencies
            .iter_mut()
            .find(|existing| existing.name == dependency.name)
        {
            existing
                .features
                .extend(dependency.features.iter().cloned());
            existing.features.sort();
            existing.features.dedup();
        } else {
            dependencies.push(RustDependency {
                name: dependency.name.clone(),
                package: dependency.package.clone(),
                version: dependency.version.clone(),
                features: dependency.features.clone(),
                default_features: false,
                target: None,
                effects: Vec::new(),
            });
        }
    }
    write_workspace(workspace, &dependencies)?;
    fetch_offline(root, workspace)
}

pub(super) fn fetch_offline(root: &Path, workspace: &Path) -> Result<(), ProjectionError> {
    run_cargo_in(
        workspace,
        &["fetch", "--offline"],
        CargoToolchain::Default,
        CargoExecution::Host,
        Some(root),
        None,
    )
    .map(drop)
}

fn offline_fetch_hint(root: &Path, stderr: &str) -> &'static str {
    // A cold index reports only a name; a missing archive identifies the version too.
    // Fetch hydrates the published lock, not new dependencies added to the manifest.
    if stderr.lines().any(|line| {
        let identity = if let Some(name) = line
            .strip_prefix("error: no matching package named `")
            .and_then(|rest| rest.strip_suffix("` found"))
        {
            Some((name, None))
        } else {
            line.strip_prefix("error: failed to download `")
                .and_then(|rest| rest.strip_suffix('`'))
                .and_then(|id| id.rsplit_once(" v"))
                .filter(|_| stderr.contains("but --offline was specified"))
                .map(|(name, version)| (name, Some(version)))
        };
        identity.is_some_and(|(name, version)| {
            crate::native_hydration::lock_contains_registry_package(root, name, version)
        })
    }) {
        "\nWarm the locked Cargo cache with `terrane fetch <package>` and retry."
    } else {
        ""
    }
}

#[derive(Clone, Copy)]
pub(super) enum CargoToolchain {
    Default,
    RustdocNightly,
}

#[derive(Clone, Copy)]
pub(super) enum CargoExecution {
    Host,
    Contained,
}
pub(super) fn write_workspace(
    directory: &Path,
    dependencies: &[RustDependency],
) -> Result<(), ProjectionError> {
    fs::create_dir_all(directory.join("src")).map_err(io_error("create dependency workspace"))?;
    let mut manifest = String::from(
        "[package]\nname = \"terrane_dependency_projection\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\n",
    );
    for dependency in dependencies
        .iter()
        .filter(|dependency| dependency.cargo_manifest_table() == "dependencies")
    {
        manifest.push_str(&dependency.cargo_dependency_spec());
    }
    let target_tables = dependencies
        .iter()
        .map(RustDependency::cargo_manifest_table)
        .filter(|table| table != "dependencies")
        .collect::<BTreeSet<_>>();
    for table in target_tables {
        writeln!(manifest, "\n[{table}]").expect("writing to a string cannot fail");
        for dependency in dependencies
            .iter()
            .filter(|dependency| dependency.cargo_manifest_table() == table)
        {
            manifest.push_str(&dependency.cargo_dependency_spec());
        }
    }
    manifest.push_str("\n[workspace]\n");
    write_if_changed(&directory.join("Cargo.toml"), manifest.as_bytes())?;
    write_if_changed(&directory.join("src/lib.rs"), b"")?;
    Ok(())
}

pub(super) fn proof_key(workspace: &Path, filename: &str) -> std::io::Result<Vec<u8>> {
    Ok(workspace_proof_key(&workspace.canonicalize()?, filename))
}

pub(crate) fn workspace_proof_key(workspace: &Path, filename: &str) -> Vec<u8> {
    let mut key = workspace.as_os_str().as_encoded_bytes().to_vec();
    key.push(0);
    key.extend_from_slice(filename.as_bytes());
    key
}

pub(super) fn proof_slot(
    workspace: &Path,
    filename: &str,
) -> std::io::Result<Option<(fs::File, std::path::PathBuf)>> {
    if !crate::shared_cache::active() {
        return Ok(None);
    }
    let entry = crate::shared_cache::lock(
        crate::shared_cache::Kind::Proof,
        &proof_key(workspace, filename)?,
    )?;
    let path = entry.path().to_owned();
    Ok(Some((entry.into_guard(), path)))
}

/// The compiler supplies the resolved build inputs, including the selected target,
/// effective configuration and mutable source fingerprints. An explicit host
/// target still needs a different Cargo layout from an implicit host build.
impl terrane_rust_analysis::ProbeBuildLease for Placement {
    fn shared_bounds(
        &self,
        graph: &str,
        role: &str,
    ) -> Option<Box<dyn terrane_rust_analysis::BoundStore>> {
        if matches!(self, Self::Exact) || !crate::shared_cache::active() {
            return None;
        }
        bounds::lease(graph, role)
    }

    fn acquire(
        &self,
        graph: &str,
        containment: Containment,
    ) -> std::io::Result<Option<terrane_rust_analysis::CargoBuild>> {
        if !crate::shared_cache::active() {
            return Ok(None);
        }
        let mut hash = crate::cache_io::HashWriter::new();
        hash.part(b"projection-probes-v1");
        hash.part(RUSTDOC_TOOLCHAIN.as_bytes());
        hash.part(&[u8::from(containment == Containment::Enforced)]);
        let target = terrane_rust_analysis::cargo_target_override()
            .or_else(|| std::env::var("CARGO_BUILD_TARGET").ok());
        hash.part(target.as_deref().unwrap_or_default().as_bytes());
        if let Some(build) = self.try_build(&hash)? {
            return Ok(Some(build));
        }
        let mut exact = hash.clone();
        exact.part(graph.as_bytes());
        let mut build = crate::shared_cache::native_build(exact.finish_hex())?;
        if containment == Containment::Enforced
            && let Self::Mixed(plan) = self
        {
            plan.attach(&mut build, &hash, "debug", None)?;
        }
        Ok(Some(build))
    }
}

pub(super) fn run_cargo(
    directory: &Path,
    arguments: &[&str],
    toolchain: CargoToolchain,
    execution: CargoExecution,
) -> Result<Vec<u8>, ProjectionError> {
    run_cargo_in(directory, arguments, toolchain, execution, None, None)
}

// Stage raw JSON in the workspace, but share dependency compilation.
// Separate contained build scripts by graph and sandbox policy.
fn rustdoc_build(
    directory: &Path,
    placement: &Placement,
    sandboxed: bool,
) -> Result<terrane_rust_analysis::CargoBuild, ProjectionError> {
    let mut hash = crate::cache_io::HashWriter::new();
    hash.part(RUSTDOC_TOOLCHAIN.as_bytes());
    hash.part(&[u8::from(sandboxed)]);
    if let Some(lease) = placement
        .try_build(&hash)
        .map_err(io_error("lease shared Rustdoc dependencies"))?
    {
        return Ok(lease);
    }
    let mut exact = hash.clone();
    if let Placement::Mixed(plan) = placement {
        // Include mutable source fingerprints, not just relative patch paths.
        exact.part(plan.native_inputs.as_bytes());
    } else {
        for file in ["Cargo.toml", "Cargo.lock"] {
            exact.part(
                &fs::read(directory.join(file))
                    .map_err(io_error("fingerprint Rustdoc dependency graph"))?,
            );
        }
    }
    let mut build = crate::shared_cache::native_build(exact.finish_hex())
        .map_err(io_error("prepare Rustdoc build directory"))?;
    if sandboxed && let Placement::Mixed(plan) = placement {
        plan.attach(&mut build, &hash, "debug", None)
            .map_err(io_error("lease Rustdoc library directories"))?;
    }
    Ok(build)
}

pub(super) fn run_cargo_in(
    directory: &Path,
    arguments: &[&str],
    toolchain: CargoToolchain,
    execution: CargoExecution,
    fetch_root: Option<&Path>,
    rustdoc: Option<&Placement>,
) -> Result<Vec<u8>, ProjectionError> {
    let sandboxed = matches!(execution, CargoExecution::Contained);
    let canonical_directory = if sandboxed {
        Some(
            directory
                .canonicalize()
                .map_err(io_error("canonicalize dependency projection workspace"))?,
        )
    } else {
        None
    };
    let working_directory = canonical_directory.as_deref().unwrap_or(directory);
    // Metadata and unit-plan queries don't compile any targets.
    let permit = rustdoc
        .map(|_| terrane_rust_analysis::TestBuild::acquire())
        .transpose()
        .map_err(io_error("schedule Rustdoc build"))?;
    let build = rustdoc
        .filter(|_| crate::shared_cache::active())
        .map(|placement| rustdoc_build(working_directory, placement, sandboxed))
        .transpose()?;
    let mut command = if sandboxed {
        let mut command = Command::new("bwrap");
        command.args([
            "--die-with-parent",
            "--unshare-all",
            "--ro-bind",
            "/",
            "/",
            "--dev",
            "/dev",
            "--proc",
            "/proc",
            "--tmpfs",
            "/tmp",
            "--bind",
        ]);
        command.arg(working_directory).arg(working_directory);
        if let Some(build) = &build {
            build.bind(&mut command);
        }
        command.args(["--", "cargo"]);
        command
    } else {
        Command::new("cargo")
    };
    if let Some(build) = &build {
        command.env("CARGO_BUILD_BUILD_DIR", &build.directory);
    }
    crate::rust_interop::configure_projection_cargo_command(&mut command);
    let toolchain_hint = if matches!(toolchain, CargoToolchain::RustdocNightly) {
        if let Some(permit) = &permit {
            permit.configure(&mut command);
        } else {
            command.env_remove(terrane_rust_analysis::TestBuild::POOL);
        }
        command.env_remove(TIMING_FILE);
        if let Some(log) = default_registry_log() {
            command.env("CARGO_LOG", log);
        }
        command.arg(format!("+{RUSTDOC_TOOLCHAIN}"));
        "\nIf the pinned projection toolchain or its components are missing, run `terrane toolchain install`."
    } else {
        ""
    };
    let output = command
        .args(arguments)
        .current_dir(working_directory)
        .output()
        .map_err(|error| ProjectionError {
            message: format!("cannot run Cargo dependency projection: {error}{toolchain_hint}"),
        })?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let hint = fetch_root.map_or("", |root| offline_fetch_hint(root, &stderr));
    Err(ProjectionError {
        message: format!(
            "Cargo dependency projection failed: {}{toolchain_hint}{hint}",
            stderr.trim()
        ),
    })
}

pub(super) fn resolved_dependency_metadata(
    workspace: &Path,
) -> Result<terrane_rust_analysis::cargo_graph::Metadata, ProjectionError> {
    let mut command = Command::new("cargo");
    crate::rust_interop::configure_projection_cargo_command(&mut command);
    let output = command
        .args(["metadata", "--format-version", "1", "--offline", "--frozen"])
        .current_dir(workspace)
        .output()
        .map_err(|error| ProjectionError {
            message: format!("cannot read Cargo dependency metadata: {error}"),
        })?;
    if !output.status.success() {
        return Err(ProjectionError {
            message: format!(
                "Cargo dependency metadata failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        });
    }
    serde_json::from_slice(&output.stdout).map_err(|error| ProjectionError {
        message: format!("cannot decode Cargo dependency metadata: {error}"),
    })
}
pub(super) fn resolved_package_versions(
    workspace: &Path,
) -> Result<BTreeMap<String, BTreeSet<String>>, ProjectionError> {
    let text = fs::read_to_string(workspace.join("Cargo.lock"))
        .map_err(io_error("read dependency projection lockfile"))?;
    let lock: terrane_rust_analysis::cargo_graph::CargoLock =
        toml::from_str(&text).map_err(|error| ProjectionError {
            message: format!("invalid dependency projection lockfile: {error}"),
        })?;
    let mut versions = BTreeMap::<String, BTreeSet<String>>::new();
    for package in lock.package {
        versions
            .entry(package.name.replace('-', "_"))
            .or_default()
            .insert(package.version);
    }
    Ok(versions)
}
pub(super) fn is_crates_io_lock_source(source: &str) -> bool {
    source == "registry+https://github.com/rust-lang/crates.io-index"
}
pub(super) fn containment() -> Containment {
    static CONTAINMENT: LazyLock<Containment> = LazyLock::new(|| {
        let available = Command::new("bwrap")
            .args([
                "--die-with-parent",
                "--unshare-all",
                "--ro-bind",
                "/",
                "/",
                "--dev",
                "/dev",
                "--proc",
                "/proc",
                "--",
                "/bin/true",
            ])
            .output()
            .is_ok_and(|output| output.status.success());
        if available {
            Containment::Enforced
        } else {
            Containment::Unavailable
        }
    });
    *CONTAINMENT
}
#[cfg(test)]
mod probe_tests;
#[cfg(test)]
mod tests;
