//! Resolution and host-native builds for explicitly exported declaration-consumer tools.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::package::{ConsumerConfig, ConsumerExecutable, ConsumerSelection};
use crate::shared_cache::{self, Kind, Lease};
use crate::{CompilationFailure, Diagnostic, Package, SourceFile, Span};

mod workspace;

thread_local! {
    static BUILD_ACTION_STACK: RefCell<BTreeSet<PathBuf>> = const { RefCell::new(BTreeSet::new()) };
}

struct BuildActionGuard(PathBuf);

impl BuildActionGuard {
    fn enter(path: &Path, owner: &Package) -> Result<Self, CompilationFailure> {
        let canonical = path.canonicalize().map_err(|error| {
            failure(
                owner,
                format!(
                    "cannot resolve consumer tool manifest `{}`: {error}",
                    path.display()
                ),
            )
        })?;
        let cycle = BUILD_ACTION_STACK.with(|stack| !stack.borrow_mut().insert(canonical.clone()));
        if cycle {
            return Err(failure(
                owner,
                format!(
                    "consumer tool build-action cycle detected at `{}`",
                    canonical.display()
                ),
            ));
        }
        Ok(Self(canonical))
    }
}

impl Drop for BuildActionGuard {
    fn drop(&mut self) {
        BUILD_ACTION_STACK.with(|stack| {
            stack.borrow_mut().remove(&self.0);
        });
    }
}

pub(crate) enum ResolvedTool<'config> {
    Command(&'config Path),
    Buildable {
        dependency: &'config str,
        tool: &'config str,
        manifest: PathBuf,
        selection: ConsumerSelection,
    },
}

/// The host tool must not be replaced or collected between hashing its
/// executable and actually running it.
pub(crate) struct Executable {
    pub(crate) path: PathBuf,
    pub(crate) identity: String,
    _snapshot: Option<fs::File>,
    // Native dependencies can embed paths into the staged provider tree.
    _workspace: Option<workspace::Workspace>,
}

fn executable_identity(path: &Path) -> std::io::Result<String> {
    binary_identity(&fs::File::open(path)?)
}

fn binary_identity(mut binary: &fs::File) -> std::io::Result<String> {
    let mut hash = crate::cache_io::HashWriter::new();
    std::io::copy(&mut binary, &mut hash)?;
    Ok(hash.finish_hex())
}

impl Executable {
    fn snapshot(built: &Path, workspace: Option<workspace::Workspace>) -> Result<Self, String> {
        use std::os::fd::AsRawFd as _;

        let identity = executable_identity(built).map_err(|error| error.to_string())?;
        // Never upgrade a live reader or wait for another invocation to exit.
        // Concurrent publishers can only install complete copies of the same bytes.
        let lease = shared_cache::read(Kind::ToolBinary, identity.as_bytes())
            .map_err(|error| error.to_string())?;
        let published = lease.path().join("terrane_consumer_tool");
        let verified = |path: &Path| -> std::io::Result<fs::File> {
            if !path.symlink_metadata()?.is_file() || !is_executable_file(path) {
                return Err(std::io::Error::other("not a regular executable"));
            }
            let file = fs::File::open(path)?;
            if binary_identity(&file)? != identity {
                return Err(std::io::Error::other(
                    "consumer tool binary digest mismatch",
                ));
            }
            Ok(file)
        };
        let snapshot = if let Ok(file) = verified(&published) {
            file
        } else {
            // Never hard-link to Cargo's mutable output.
            let scratch = crate::native_hydration::Scratch::create(lease.path())?;
            let staged = scratch.path().join("executable");
            fs::copy(built, &staged).map_err(|error| error.to_string())?;
            let file = verified(&staged).map_err(|error| error.to_string())?;
            fs::rename(staged, published).map_err(|error| error.to_string())?;
            file
        };
        // Linux resolves the descriptor at exec, before closing it on exec.
        // Pin exactly the verified inode without retaining a binary cache lock.
        let path = PathBuf::from(format!("/proc/self/fd/{}", snapshot.as_raw_fd()));
        Ok(Self {
            path,
            identity,
            _snapshot: Some(snapshot),
            _workspace: workspace,
        })
    }
}

impl ResolvedTool<'_> {
    pub(crate) fn selection(&self) -> &ConsumerSelection {
        match self {
            Self::Command(_) => &ConsumerSelection::Exact,
            Self::Buildable { selection, .. } => selection,
        }
    }

    pub(crate) fn executable_for(
        &self,
        owner: &Package,
        context: crate::consumers::PreparationContext,
    ) -> Result<Executable, CompilationFailure> {
        match self {
            Self::Command(executable) => {
                let path = resolve_command(owner, executable)?;
                let identity = executable_identity(&path).map_err(|error| {
                    failure(
                        owner,
                        format!(
                            "cannot identify consumer executable `{}`: {error}",
                            path.display()
                        ),
                    )
                })?;
                Ok(Executable {
                    path,
                    identity,
                    _snapshot: None,
                    _workspace: None,
                })
            }
            Self::Buildable {
                dependency,
                tool,
                manifest,
                ..
            } => {
                let mut package = load_buildable_package(owner, dependency, tool, manifest)?;
                let _guard = BuildActionGuard::enter(manifest, owner)?;
                let workspace = workspace::prepare(&mut package).map_err(|error| {
                    failure(owner, format!("cannot stage consumer tool: {error}"))
                })?;
                // Only the separately loaded, disk-backed tool may populate these caches.
                crate::cache_scope::with_tool_cache(!context.persist, || {
                    build_host_executable(
                        owner,
                        &package,
                        manifest
                            .parent()
                            .expect("canonical tool manifest has a parent"),
                        workspace,
                    )
                })
            }
        }
    }
}

/// Resolve a configured tool and its selection mode without building it.
pub(crate) fn resolve<'config>(
    owner: &Package,
    config: &'config ConsumerConfig,
) -> Result<ResolvedTool<'config>, CompilationFailure> {
    match &config.executable {
        ConsumerExecutable::Command { executable, .. } => Ok(ResolvedTool::Command(executable)),
        ConsumerExecutable::Buildable {
            dependency, tool, ..
        } => {
            let (manifest, mut selection) =
                buildable_manifest(owner, &config.name, dependency, tool)?;
            if config.declarations_specified
                && matches!(
                    selection,
                    ConsumerSelection::Annotated { .. } | ConsumerSelection::Files
                )
            {
                selection = ConsumerSelection::Exact;
            }
            Ok(ResolvedTool::Buildable {
                dependency,
                tool,
                manifest,
                selection,
            })
        }
    }
}

pub(crate) fn discover_native_roots(
    owner: &Package,
    manifest: &Path,
) -> Result<BTreeMap<PathBuf, Option<Lease>>, CompilationFailure> {
    let mut roots = BTreeMap::new();
    let _guard = BuildActionGuard::enter(manifest, owner)?;
    visit_native_roots(owner, &mut BTreeSet::new(), &mut roots)?;
    Ok(roots)
}

fn visit_native_roots(
    owner: &Package,
    visited: &mut BTreeSet<PathBuf>,
    roots: &mut BTreeMap<PathBuf, Option<Lease>>,
) -> Result<(), CompilationFailure> {
    // Loaded libraries contribute their Rust dependencies to this package's projection lock.
    if !owner.rust_dependencies.is_empty() {
        // Fetch runs after graph discovery; retain even nested tool sources until then.
        roots.insert(owner.root.clone(), package_lease(owner).cloned());
    }
    for config in &owner.consumer_configs {
        let ConsumerExecutable::Buildable {
            dependency, tool, ..
        } = &config.executable
        else {
            continue;
        };
        let (manifest, _) = buildable_manifest(owner, &config.name, dependency, tool)?;
        if !visited.contains(&manifest) {
            let _guard = BuildActionGuard::enter(&manifest, owner)?;
            let package = load_buildable_package(owner, dependency, tool, &manifest)?;
            visit_native_roots(&package, visited, roots)?;
            visited.insert(manifest);
        }
    }
    Ok(())
}

fn buildable_manifest(
    owner: &Package,
    consumer: &str,
    dependency: &str,
    tool: &str,
) -> Result<(PathBuf, ConsumerSelection), CompilationFailure> {
    let Some(root) = owner.dependency_roots.get(dependency) else {
        return Err(failure(
            owner,
            format!(
                "consumer `{consumer}` names undeclared or unresolved tool dependency `{dependency}`"
            ),
        ));
    };
    let package_manifest = root.join(crate::MANIFEST_FILE_NAME);
    let exports = crate::package::consumer_tool_exports(&package_manifest).map_err(|errors| {
        nested_failure(
            owner,
            format!("cannot load consumer tool dependency `{dependency}`:"),
            errors
                .iter()
                .map(|error| (&error.source, &error.diagnostic)),
        )
    })?;
    let Some(export) = exports.get(tool) else {
        return Err(failure(
            owner,
            format!("dependency `{dependency}` does not export consumer tool `{tool}`"),
        ));
    };
    let tool_manifest = root.join(&export.path);
    if !tool_manifest.is_file() {
        return Err(failure(
            owner,
            format!(
                "consumer tool `{dependency}::{tool}` manifest `{}` does not exist",
                tool_manifest.display()
            ),
        ));
    }
    let manifest = tool_manifest.canonicalize().map_err(|error| {
        failure(
            owner,
            format!("cannot resolve consumer tool manifest: {error}"),
        )
    })?;
    Ok((manifest, export.selection.clone()))
}

fn package_lease(package: &Package) -> Option<&Lease> {
    package
        .units
        .iter()
        .find_map(|unit| unit.source.package_lease.as_ref())
}

fn load_buildable_package(
    owner: &Package,
    dependency: &str,
    tool: &str,
    manifest: &Path,
) -> Result<Package, CompilationFailure> {
    let package =
        crate::package::load_consumer_tool(manifest, package_lease(owner)).map_err(|errors| {
            nested_failure(
                owner,
                format!("cannot load consumer tool `{dependency}::{tool}`:"),
                errors
                    .iter()
                    .map(|error| (&error.source, &error.diagnostic)),
            )
        })?;
    if package.artifact != crate::ArtifactKind::Executable {
        return Err(failure(
            owner,
            format!("consumer tool `{dependency}::{tool}` must be an executable package"),
        ));
    }
    if package.target != crate::BuildTarget::Host {
        return Err(failure(
            owner,
            format!("consumer tool `{dependency}::{tool}` must target the host"),
        ));
    }
    Ok(package)
}

fn resolve_command(owner: &Package, executable: &Path) -> Result<PathBuf, CompilationFailure> {
    if executable.is_absolute() || executable.components().count() > 1 {
        let path = if executable.is_absolute() {
            executable.to_path_buf()
        } else {
            owner.root.join(executable)
        };
        return path.is_file().then_some(path).ok_or_else(|| {
            failure(
                owner,
                format!("cannot locate consumer command `{}`", executable.display()),
            )
        });
    }
    let Some(paths) = std::env::var_os("PATH") else {
        return Err(failure(
            owner,
            format!(
                "cannot resolve consumer command `{}`: PATH is not set",
                executable.display()
            ),
        ));
    };
    #[cfg(windows)]
    let names = {
        let has_extension = executable.extension().is_some();
        let extensions = if has_extension {
            vec![std::ffi::OsString::new()]
        } else {
            std::env::var_os("PATHEXT")
                .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".into())
                .to_string_lossy()
                .split(';')
                .filter(|extension| !extension.is_empty())
                .map(std::ffi::OsString::from)
                .collect()
        };
        extensions
            .into_iter()
            .map(|extension| {
                let mut name = executable.as_os_str().to_os_string();
                name.push(extension);
                name
            })
            .collect::<Vec<_>>()
    };
    #[cfg(not(windows))]
    let names = vec![executable.as_os_str().to_os_string()];
    for directory in std::env::split_paths(&paths) {
        let directory = if directory.is_absolute() {
            directory
        } else {
            owner.root.join(directory)
        };
        for name in &names {
            let candidate = directory.join(name);
            if is_executable_file(&candidate) {
                return Ok(candidate);
            }
        }
    }
    Err(failure(
        owner,
        format!(
            "consumer command `{}` was not found on PATH",
            executable.display()
        ),
    ))
}

#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}

fn build_host_executable(
    owner: &Package,
    package: &Package,
    source_root: &Path,
    workspace: Option<workspace::Workspace>,
) -> Result<Executable, CompilationFailure> {
    let pinned = package.build_toolchain == crate::BuildToolchain::Pinned;
    let mut rustc = if pinned {
        let mut command = Command::new("rustup");
        command
            .args(["run", crate::BUILD_TOOLCHAIN, "rustc"])
            .env("RUSTUP_AUTO_INSTALL", "0");
        command
    } else {
        Command::new("rustc")
    };
    let output = rustc.arg("-vV").output().map_err(|error| {
        let message = if pinned && error.kind() == std::io::ErrorKind::NotFound {
            "rustup was not found on PATH; install it from https://rustup.rs/ and retry".to_owned()
        } else {
            format!("cannot query rustc host target: {error}")
        };
        failure(owner, message)
    })?;
    if !output.status.success() {
        let hint = if pinned {
            "; if the pinned toolchain or its components are missing, run `terrane toolchain install`"
        } else {
            ""
        };
        return Err(failure(
            owner,
            format!(
                "rustc host target query failed: {}{hint}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }
    let version = String::from_utf8_lossy(&output.stdout);
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .ok_or_else(|| failure(owner, "rustc did not report its host target".to_owned()))?;
    terrane_rust_analysis::with_cargo_target(host, || {
        build_host_executable_for_target(owner, package, source_root, workspace, host)
    })
}

fn build_host_executable_for_target(
    diagnostic_owner: &Package,
    package: &Package,
    source_root: &Path,
    workspace: Option<workspace::Workspace>,
    host: &str,
) -> Result<Executable, CompilationFailure> {
    use crate::native_build::prepare_tool_cargo_command;
    let compilation = compile_tool(diagnostic_owner, package)?;
    // Resolve nested consumers before taking a host lock to avoid lock cycles.
    let slot = shared_cache::lock(Kind::Tool, source_root.as_os_str().as_encoded_bytes()).map_err(
        |error| {
            failure(
                diagnostic_owner,
                format!("cannot lock consumer tool: {error}"),
            )
        },
    )?;
    let crate_root = write_host_workspace(
        diagnostic_owner,
        package,
        &compilation,
        &slot.path().join("host"),
    )?;
    let target = slot.path().join("target");
    // Use the same local Cargo patches as projection, including their absolute
    // manifest identities. A tool without projection needs only its original config.
    let cwd = if package.rust_dependencies.is_empty() {
        source_root
    } else {
        &package.root
    };
    let (mut cargo, _cache_lease) =
        prepare_tool_cargo_command(&crate_root, &target, &compilation, cwd)
            .map_err(|error| failure(diagnostic_owner, error.to_string()))?;
    cargo
        .args(["build", "--quiet", "--manifest-path"])
        .arg(crate_root.join("Cargo.toml"))
        .arg("--target")
        .arg(host);
    if !compilation.rust_dependencies.is_empty() {
        cargo.args(["--offline", "--frozen"]);
    }
    if let Some(identity) = compilation.native_dependency_identity() {
        use sha2::{Digest as _, Sha256};
        let metadata = format!(
            "-Cmetadata=terrane_consumer_{:x}",
            Sha256::digest(identity.as_bytes())
        );
        if let Some(mut flags) = std::env::var_os("CARGO_ENCODED_RUSTFLAGS") {
            if !flags.is_empty() {
                flags.push("\u{1f}");
            }
            flags.push(metadata);
            cargo.env("CARGO_ENCODED_RUSTFLAGS", flags);
        } else {
            let mut flags = std::env::var_os("RUSTFLAGS").unwrap_or_default();
            flags.push(" ");
            flags.push(metadata);
            cargo.env("RUSTFLAGS", flags);
        }
    }
    let output = cargo
        .env("CARGO_BUILD_TARGET", host)
        .output()
        .map_err(|error| {
            failure(
                diagnostic_owner,
                format!("cannot start native consumer tool build: {error}"),
            )
        })?;
    if !output.status.success() {
        return Err(failure(
            diagnostic_owner,
            format!(
                "native consumer tool build failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }
    let mut executable = target.join(host).join("debug/terrane_consumer_tool");
    executable.set_extension(std::env::consts::EXE_EXTENSION);
    if !executable.is_file() {
        return Err(failure(
            diagnostic_owner,
            format!(
                "Cargo did not produce host executable `{}`",
                executable.display()
            ),
        ));
    }
    Executable::snapshot(&executable, workspace).map_err(|error| {
        failure(
            diagnostic_owner,
            format!("cannot snapshot built consumer tool: {error}"),
        )
    })
}

fn compile_tool(
    owner: &Package,
    package: &Package,
) -> Result<crate::Compilation, CompilationFailure> {
    // Consumer graphs have independent file IDs. Report errors at the owning
    // build-action boundary, but render each nested diagnostic in its own graph.
    crate::compile_package(package).map_err(|problem| {
        nested_failure(
            owner,
            format!("cannot compile consumer tool `{}`:", package.identity),
            problem.located_diagnostics(),
        )
    })
}

fn nested_failure<'a>(
    owner: &Package,
    mut message: String,
    diagnostics: impl IntoIterator<Item = (&'a SourceFile, &'a Diagnostic)>,
) -> CompilationFailure {
    for (source, diagnostic) in diagnostics {
        message.push('\n');
        let rendered = diagnostic.render(source);
        message.push_str(rendered.strip_suffix('\n').unwrap_or(&rendered));
    }
    failure(owner, message)
}

fn failure(package: &Package, message: String) -> CompilationFailure {
    let span = package
        .units
        .first()
        .map_or(Span::new(0, 0, 0), |unit| Span::new(unit.source.id(), 0, 0));
    let source = package.units.first().map_or_else(
        || {
            SourceFile::new(
                0,
                package.root.join(crate::MANIFEST_FILE_NAME),
                String::new(),
            )
        },
        |unit| unit.source.clone(),
    );
    CompilationFailure::new(source, vec![Diagnostic::error("S2060", message, span)])
}

fn write_host_workspace(
    diagnostic_owner: &Package,
    package: &Package,
    compilation: &crate::Compilation,
    crate_root: &Path,
) -> Result<PathBuf, CompilationFailure> {
    use crate::native_build::{
        GeneratedCrateOptions, GeneratedCrateRole, UnsafeCodePolicy, write_generated_crate,
    };
    let files = compilation
        .rust_files_for(Path::new("src/main.rs"))
        .map_err(|error| match error {
            crate::RustArtifactError::Compilation(failure) => failure,
            crate::RustArtifactError::InvalidOutputPath(message) => {
                failure(diagnostic_owner, message)
            }
        })?;
    write_generated_crate(
        crate_root,
        &files,
        &package.units,
        &compilation.rust_dependencies,
        GeneratedCrateOptions {
            role: GeneratedCrateRole::ConsumerTool,
            panic: package.profile.panic,
            uses_platform_support: compilation.requires_platform_support,
            uses_regex_support: compilation.requires_regex_support,
            uses_child_process: compilation.requires_child_process,
            uses_process_signals: compilation.requires_process_signals,
            uses_async_runtime: compilation.requires_async_runtime,
            uses_tokio_blocking: compilation.requires_blocking_runtime,
            uses_tokio_sync: compilation.requires_runtime_sync,
            build_toolchain: package.build_toolchain,
            unsafe_code: if compilation.requires_unsafe_code
                || !package.authored_rust_modules.is_empty()
            {
                UnsafeCodePolicy::MaintainedModules
            } else {
                UnsafeCodePolicy::Forbid
            },
            artifact: crate::ArtifactKind::Executable,
        },
    )
    .map_err(|error| failure(diagnostic_owner, error.to_string()))?;
    let crate_root = crate_root.canonicalize().map_err(|error| {
        failure(
            diagnostic_owner,
            format!("cannot resolve consumer native workspace: {error}"),
        )
    })?;
    Ok(crate_root)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn command_preserves_symlink_launcher_identity() {
        let root =
            std::env::temp_dir().join(format!("terrane-command-launcher-{}", std::process::id()));
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::write(
            root.join("package.toml"),
            "package = 'launcher'\n[namespaces]\nlauncher = 'src'\n",
        )
        .unwrap();
        fs::write(
            root.join("src/main.trn"),
            "namespace launcher\nfunction main;\n",
        )
        .unwrap();
        let script = root.join("bin/real");
        fs::write(&script, "#!/bin/sh\nprintf '%s' \"$0\"\n").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        let launcher = root.join("bin/link");
        symlink(&script, &launcher).unwrap();
        let package = Package::load(root.join("package.toml")).unwrap();
        for configured in [Path::new("bin/link"), launcher.as_path()] {
            let resolved = resolve_command(&package, configured).unwrap();
            let output = Command::new(resolved)
                .current_dir(&package.root)
                .output()
                .unwrap();
            assert!(output.status.success());
            assert_eq!(
                String::from_utf8(output.stdout).unwrap(),
                launcher.to_str().unwrap()
            );
        }
        fs::set_permissions(&script, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!is_executable_file(&script));
        fs::remove_dir_all(root).unwrap();
    }
}
