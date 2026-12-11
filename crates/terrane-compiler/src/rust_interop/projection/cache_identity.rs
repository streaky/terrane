use super::{
    BTreeSet, Command, Containment, PROJECTION_SCHEMA, Path, ProjectedBoundDependency,
    ProjectionError, RUSTDOC_TOOLCHAIN, RustDependency, fs,
};
use terrane_interface_ir::native::ResolvedBuildId;

fn projection_lock_identity(lock: &[u8]) -> Result<Vec<u8>, ProjectionError> {
    let Ok(text) = std::str::from_utf8(lock) else {
        return Ok(lock.to_vec());
    };
    let mut parsed = text
        .parse::<toml::Value>()
        .map_err(|error| ProjectionError {
            message: format!("invalid dependency projection lockfile: {error}"),
        })?;
    if let Some(packages) = parsed
        .get_mut("package")
        .and_then(toml::Value::as_array_mut)
    {
        packages.retain(|package| {
            package.get("name").and_then(toml::Value::as_str)
                != Some("terrane_dependency_projection")
        });
    }
    Ok(parsed.to_string().into_bytes())
}

pub(super) fn native_input_identity(
    workspace: &Path,
    local_sources: &str,
) -> Result<(String, String), ProjectionError> {
    // The base Cargo workspace already reflects the effective native inputs.
    // A different declaration selection or route does not change that graph.
    let manifest = fs::read(workspace.join("Cargo.toml"))
        .map_err(super::io_error("read generated dependency manifest"))?;
    let lock = fs::read(workspace.join("Cargo.lock"))
        .map_err(super::io_error("read resolved native lockfile"))?;
    let lock = projection_lock_identity(&lock)?;
    let rustc_verbose = stable_rustc_verbose()?;
    let target = selected_target(workspace, &rustc_verbose)?;
    let target_spec = if Path::new(&target)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
    {
        fs::read(&target).map_err(super::io_error("read native target specification"))?
    } else {
        Vec::new()
    };
    let mut hash = crate::cache_io::HashWriter::new();
    for (label, bytes) in [
        ("native-manifest", manifest.as_slice()),
        ("lock", lock.as_slice()),
        ("local-inputs", local_sources.as_bytes()),
        ("target", target.as_bytes()),
        ("target-specification", target_spec.as_slice()),
        ("build-toolchain", crate::BUILD_TOOLCHAIN.as_bytes()),
        ("rustc-version", rustc_verbose.as_bytes()),
    ] {
        hash.part(label.as_bytes());
        hash.part(bytes);
    }
    Ok((hash.finish_hex(), target))
}

pub(super) fn projection_cache_identity(
    native_inputs: &str,
    dependencies: &[RustDependency],
    demands: Option<&BTreeSet<(String, String)>>,
    containment: Containment,
) -> String {
    let mut hash = crate::cache_io::HashWriter::new();
    // These are interface-production inputs, not independently resolved native builds.
    for input in [
        native_inputs.as_bytes(),
        format!("{dependencies:?}").as_bytes(),
        format!("{demands:?}").as_bytes(),
        RUSTDOC_TOOLCHAIN.as_bytes(),
        rustdoc_types::FORMAT_VERSION.to_string().as_bytes(),
        PROJECTION_SCHEMA.as_bytes(),
        format!("{containment:?}").as_bytes(),
    ] {
        hash.part(input);
    }
    hash.finish_hex()
}

pub(super) fn binding_build_identity(
    native_inputs: &str,
    bound_dependencies: &[ProjectedBoundDependency],
) -> ResolvedBuildId {
    let mut hash = crate::cache_io::HashWriter::new();
    hash.part(native_inputs.as_bytes());
    // The base lock already covers these owners. The binding also depends on
    // the exact direct aliases and feature additions used to make them nameable.
    hash.part(format!("{bound_dependencies:?}").as_bytes());
    ResolvedBuildId::new(hash.finish_hex())
}

pub(super) fn proof_graph_identity(
    native_inputs: &str,
    containment: Containment,
    additional_dependencies: &[ProjectedBoundDependency],
) -> String {
    let mut hash = crate::cache_io::HashWriter::new();
    hash.part(native_inputs.as_bytes());
    hash.part(RUSTDOC_TOOLCHAIN.as_bytes());
    hash.part(format!("{containment:?}").as_bytes());
    hash.part(format!("{additional_dependencies:?}").as_bytes());
    hash.finish_hex()
}

pub(super) fn selected_target(
    workspace: &Path,
    rustc_verbose_version: &str,
) -> Result<String, ProjectionError> {
    if let Some(target) = terrane_rust_analysis::cargo_target_override() {
        return Ok(target);
    }
    if let Some(target) = std::env::var("CARGO_BUILD_TARGET")
        .ok()
        .filter(|target| !target.is_empty())
    {
        return Ok(target);
    }
    let output = crate::cache_identity::cargo_config_command(workspace)
        .args(["build.target", "--format", "json"])
        .output()
        .map_err(|error| ProjectionError {
            message: format!("cannot inspect Cargo build target configuration: {error}"),
        })?;
    if output.status.success() {
        let config =
            serde_json::from_slice::<serde_json::Value>(&output.stdout).map_err(|error| {
                ProjectionError {
                    message: format!("cannot decode Cargo build target configuration: {error}"),
                }
            })?;
        let target = config
            .get("build.target")
            .or_else(|| config.get("build").and_then(|build| build.get("target")));
        return match target {
            Some(serde_json::Value::String(target)) => resolve_configured_target(workspace, target),
            Some(serde_json::Value::Array(targets)) if targets.len() == 1 => {
                let target = targets[0].as_str().ok_or_else(|| ProjectionError {
                    message: "Cargo build target configuration is not a string".to_owned(),
                })?;
                resolve_configured_target(workspace, target)
            }
            Some(serde_json::Value::Array(_)) => Err(ProjectionError {
                message: "dependency projection requires exactly one Cargo build target".to_owned(),
            }),
            _ => Err(ProjectionError {
                message: "Cargo returned no usable build target configuration".to_owned(),
            }),
        };
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.contains("config value `build.target` is not set") {
        return Err(ProjectionError {
            message: format!(
                "cannot inspect Cargo build target configuration: {}; if the pinned projection toolchain or its Cargo component is missing, run `terrane toolchain install`",
                stderr.trim()
            ),
        });
    }
    host_target(rustc_verbose_version)
}

fn host_target(rustc_verbose_version: &str) -> Result<String, ProjectionError> {
    rustc_verbose_version
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
        .ok_or_else(|| ProjectionError {
            message: "cannot determine host target: `rustc -vV` did not report a `host:` line"
                .to_owned(),
        })
}

fn resolve_configured_target(workspace: &Path, target: &str) -> Result<String, ProjectionError> {
    let path = Path::new(target);
    if path.is_absolute() || path.extension().is_none_or(|extension| extension != "json") {
        return Ok(target.to_owned());
    }
    let output = crate::cache_identity::cargo_config_command(workspace)
        .args(["build.target", "--show-origin"])
        .output()
        .map_err(|error| ProjectionError {
            message: format!("cannot inspect Cargo build target origin: {error}"),
        })?;
    if !output.status.success() {
        return Err(ProjectionError {
            message: format!(
                "cannot inspect Cargo build target origin: {}; if the pinned projection toolchain or its Cargo component is missing, run `terrane toolchain install`",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        });
    }
    let output = String::from_utf8_lossy(&output.stdout);
    let origin = output
        .lines()
        .find_map(|line| line.rsplit_once(" # ").map(|(_, origin)| origin.trim()))
        .ok_or_else(|| ProjectionError {
            message: "Cargo did not report the origin of its relative JSON build target".to_owned(),
        })?;
    let config = Path::new(origin);
    let config = if config.is_absolute() {
        config.to_path_buf()
    } else {
        workspace.join(config)
    };
    let cargo_config_dir = config
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new("."));
    let target_path = cargo_config_dir.join(path);
    target_path
        .canonicalize()
        .map(|path| path.to_string_lossy().into_owned())
        .map_err(|error| ProjectionError {
            message: format!(
                "cannot resolve Cargo's relative JSON build target `{target}` from `{}`: {error}",
                config.display()
            ),
        })
}

fn stable_rustc_verbose() -> Result<String, ProjectionError> {
    let output = Command::new("rustup")
        .args(["run", crate::BUILD_TOOLCHAIN, "rustc", "-vV"])
        .env("RUSTUP_AUTO_INSTALL", "0")
        .output()
        .map_err(|error| ProjectionError {
            message: if error.kind() == std::io::ErrorKind::NotFound {
                "rustup was not found on PATH; install it from https://rustup.rs/ and retry"
                    .to_owned()
            } else {
                format!("cannot inspect dependency projection toolchain: {error}")
            },
        })?;
    if !output.status.success() {
        return Err(ProjectionError {
            message: format!(
                "cannot inspect dependency projection toolchain: {}; if the pinned toolchain is missing, run `terrane toolchain install`",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
#[cfg(test)]
mod tests;
