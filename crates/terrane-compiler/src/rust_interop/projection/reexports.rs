//! Owns supplemental rustdoc discovery and dependency reexport projection.
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use rustdoc_types::{Crate as RustdocCrate, Id, ItemKind};
use serde::Deserialize;
use serde_json::Value;
use terrane_ir_interop::public_bindings::{prefers_public_path, reexport_path};
use terrane_ir_interop::standard::{ReturnContainer, StandardOwner};

use super::{
    CargoExecution, CargoToolchain, Containment, DeclinedItem, ProjectedDependency, ProjectedItem,
    ProjectedKind, ProjectionError, RUSTDOC_TOOLCHAIN, RustDependency, canonicalize_rust_path,
    collect_foreign_function, dependency_namespace, run_cargo, rustdoc_public_paths,
    source_rendering, write_cache_atomically,
};
use crate::cache_io::HashWriter;
pub(super) struct ReexportRustdoc {
    pub(super) package_id: String,
    pub(super) document: RustdocCrate,
    pub(super) providers: Vec<ReexportProvider>,
}

pub(super) struct ReexportProvider {
    pub(super) dependency_index: usize,
    pub(super) public_paths: BTreeMap<Id, String>,
    pub(super) probe_exports: BTreeMap<Id, String>,
    pub(super) canonical_public_paths: BTreeMap<String, String>,
    pub(super) rust_path_aliases: BTreeMap<String, String>,
}

pub(super) fn provider_fragment_public_paths(
    declared_public_paths: &BTreeMap<String, String>,
    provider: &ReexportProvider,
) -> BTreeMap<String, String> {
    let mut public_paths = declared_public_paths.clone();
    // Provider aliases override declared-owner paths only inside this facade fragment. Unmapped
    // owner paths remain owner-rooted and are declined by ordinary transitive reachability.
    public_paths.extend(
        provider
            .canonical_public_paths
            .iter()
            .map(|(native, public)| {
                let physical = provider.rust_path_aliases.get(public).unwrap_or(public);
                (native.clone(), physical.clone())
            }),
    );
    // Outcome wrappers are semantic boundaries, not nominal facade owners. Keep
    // their defining identities available to all type and effect classifiers.
    public_paths.retain(|path, _| ReturnContainer::from_path(path.split("::")).is_none());
    public_paths
}

#[derive(Default)]
pub(super) struct ExactRenderPaths {
    pub(super) direct: Vec<BTreeMap<Id, String>>,
    pub(super) fragments: Vec<Vec<BTreeMap<Id, String>>>,
    pub(super) roots: BTreeSet<String>,
}

/// Resolve colliding Rustdoc library paths before rendering loses the crate ID.
/// Every spelling below is an actual export of that exact Cargo package's item.
#[expect(
    clippy::too_many_lines,
    reason = "index exact Cargo exports before selecting rendering paths for each document"
)]
pub(super) fn versioned_render_aliases(
    rustdocs: &[(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
    reexports: &[ReexportRustdoc],
    packages: &super::package_identities::Packages<'_>,
) -> ExactRenderPaths {
    let roots = packages.colliding_library_roots(
        rustdocs
            .iter()
            .map(|(dependency, _, _)| dependency.name.as_str()),
    );
    let mut exports = VersionedExports::new();
    let direct_owners = rustdocs
        .iter()
        .map(|(dependency, _, _)| packages.direct(&dependency.name))
        .collect::<Vec<_>>();
    let mut record = |index, package, document, paths, provider| {
        record_versioned_exports(
            &mut exports,
            packages,
            &roots,
            index,
            rustdocs[index].0,
            package,
            document,
            paths,
            provider,
        );
    };
    if !roots.is_empty() {
        for (index, ((_, document, public_paths), package)) in
            rustdocs.iter().zip(&direct_owners).enumerate()
        {
            if let Some(package) = *package {
                record(index, package, document, public_paths, None);
            }
        }
        for owner in reexports {
            for provider in &owner.providers {
                for paths in [&provider.probe_exports, &provider.public_paths] {
                    record(
                        provider.dependency_index,
                        &owner.package_id,
                        &owner.document,
                        paths,
                        Some(provider),
                    );
                }
            }
        }
    }
    let render = |index: usize, package: &str, document: &RustdocCrate| {
        if roots.is_empty() {
            return BTreeMap::new();
        }
        let mut crate_packages = BTreeMap::new();
        let mut unresolved_packages = BTreeMap::new();
        document
            .paths
            .iter()
            .filter_map(|(id, summary)| {
                if !colliding_nominal(summary, &roots) {
                    return None;
                }
                let owner = *crate_packages
                    .entry(summary.crate_id)
                    .or_insert_with(|| packages.reference(document, package, summary.crate_id));
                let spelling = owner
                    .and_then(|owner| {
                        let bindings = exports.get(owner)?.get(&summary.path)?;
                        bindings
                            .get(&index)
                            .or_else(|| {
                                bindings.iter().find_map(|(index, path)| {
                                    (direct_owners[*index] == Some(owner)).then_some(path)
                                })
                            })
                            // This map contains only exports of this exact owner.
                            .or_else(|| bindings.values().next())
                    })
                    .cloned()
                    .unwrap_or_else(|| {
                        // Keep an identity for alias expansion and opaque error
                        // transport, not a nameable Rust path.
                        let identity =
                            unresolved_packages
                                .entry(summary.crate_id)
                                .or_insert_with(|| {
                                    let mut hash = HashWriter::new();
                                    if let Some(owner) = owner {
                                        hash.part(owner.as_bytes());
                                    } else {
                                        hash.part(package.as_bytes());
                                        hash.part(&summary.crate_id.to_le_bytes());
                                    }
                                    hash.finish_hex()
                                });
                        format!(
                            "{}::package_{identity}::{}",
                            super::dependency_owners::UNRESOLVED_OWNER,
                            summary.path.join("::")
                        )
                    });
                Some((*id, spelling))
            })
            .collect()
    };
    let direct = rustdocs
        .iter()
        .zip(direct_owners.iter())
        .enumerate()
        .map(|(index, ((_, document, _), package))| {
            package.map_or_else(BTreeMap::new, |package| render(index, package, document))
        })
        .collect();
    let fragments = reexports
        .iter()
        .map(|owner| {
            owner
                .providers
                .iter()
                .map(|provider| {
                    render(
                        provider.dependency_index,
                        &owner.package_id,
                        &owner.document,
                    )
                })
                .collect()
        })
        .collect();
    ExactRenderPaths {
        direct,
        fragments,
        roots,
    }
}

type VersionedExports<'a> = BTreeMap<&'a str, BTreeMap<Vec<String>, BTreeMap<usize, String>>>;

fn colliding_nominal(summary: &rustdoc_types::ItemSummary, roots: &BTreeSet<String>) -> bool {
    super::future_probes::is_nominal(summary.kind)
        && summary
            .path
            .first()
            .is_some_and(|root| roots.contains(root))
}

#[expect(
    clippy::too_many_arguments,
    reason = "an export combines its defining Cargo package with its provider binding"
)]
fn record_versioned_exports<'a>(
    exports: &mut VersionedExports<'a>,
    packages: &super::package_identities::Packages<'a>,
    roots: &BTreeSet<String>,
    index: usize,
    dependency: &RustDependency,
    package: &str,
    document: &RustdocCrate,
    paths: &BTreeMap<Id, String>,
    provider: Option<&ReexportProvider>,
) {
    for (id, public) in paths {
        if provider.is_some_and(|provider| provider.rust_path_aliases.contains_key(public)) {
            // Projection-only aliases discovered through signatures are not exports.
            continue;
        }
        let Some(summary) = document
            .paths
            .get(id)
            .filter(|summary| colliding_nominal(summary, roots))
        else {
            continue;
        };
        let Some(owner) = packages.reference(document, package, summary.crate_id) else {
            continue;
        };
        let spelling = super::extern_rust_path(dependency, public);
        exports
            .entry(owner)
            .or_default()
            .entry(summary.path.clone())
            .or_default()
            .entry(index)
            .and_modify(|current| super::prefer_alias(current, &spelling))
            .or_insert(spelling);
    }
}

struct ReexportRequest {
    package_spec: String,
    package_name: String,
    aliases: BTreeMap<usize, BTreeMap<String, String>>,
    named_aliases: BTreeMap<usize, BTreeSet<(String, String)>>,
    prefixes: BTreeMap<usize, Vec<(String, String)>>,
    signature_paths: BTreeMap<usize, BTreeSet<String>>,
}

// Proc macros are always host-built, and Cargo puts their docs outside the target subdirectory.
fn rustdoc_target<'a>(package: &Value, crate_name: &str, target: &'a str) -> Option<&'a str> {
    let proc_macro = package["targets"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|item| {
            item["name"].as_str() == Some(crate_name)
                && item["kind"].as_array().is_some_and(|kinds| {
                    kinds.iter().any(|kind| kind.as_str() == Some("proc-macro"))
                })
        });
    (!proc_macro).then_some(target)
}

fn rustdoc_output_path(workspace: &Path, target: Option<&str>, crate_name: &str) -> PathBuf {
    let mut directory = workspace.join("target/rustdoc-57");
    if let Some(target) = target {
        let target_directory = if Path::new(target)
            .extension()
            .is_some_and(|ext| ext == "json")
        {
            Path::new(target).file_stem().unwrap_or_default()
        } else {
            std::ffi::OsStr::new(target)
        };
        directory.push(target_directory);
    }
    directory.join("doc").join(format!("{crate_name}.json"))
}

fn generate_rustdoc(
    workspace: &Path,
    package_spec: &str,
    crate_name: &str,
    package_name: &str,
    target: Option<&str>,
    containment: Containment,
    retain_hidden_definitions: bool,
) -> Result<(RustdocCrate, Vec<u8>), ProjectionError> {
    #[cfg(test)]
    super::work::rustdoc_generation();
    let generation =
        crate::compilation_progress::start("generating Rustdoc metadata", package_spec);
    let mut rustdoc_args = vec![
        "rustdoc",
        "-p",
        package_spec,
        "--lib",
        "--target-dir",
        "target/rustdoc-57",
        "--offline",
        "--frozen",
        "--message-format=json",
    ];
    if let Some(target) = target {
        rustdoc_args.extend(["--target", target]);
    }
    rustdoc_args.push("--");
    rustdoc_args.extend_from_slice(terrane_rust_analysis::RUSTDOC_JSON_ARGS);
    if retain_hidden_definitions {
        rustdoc_args.push("--document-hidden-items");
    }
    run_cargo(
        workspace,
        &rustdoc_args,
        CargoToolchain::RustdocNightly,
        if containment == Containment::Enforced {
            CargoExecution::Contained
        } else {
            CargoExecution::Host
        },
    )?;
    generation.finish();
    let loading = crate::compilation_progress::start("loading Rustdoc metadata", package_spec);
    let rustdoc_path = rustdoc_output_path(workspace, target, crate_name);
    let bytes = fs::read(&rustdoc_path).map_err(|error| ProjectionError {
        message: format!(
            "cannot read rustdoc projection `{}`: {error}",
            rustdoc_path.display()
        ),
    })?;
    let document = terrane_rust_analysis::parse_rustdoc(package_name, &bytes, RUSTDOC_TOOLCHAIN)
        .map_err(|error| ProjectionError {
            message: error.message,
        })?;
    loading.finish();
    Ok((document, bytes))
}

pub(super) struct RustdocInputs<'a> {
    pub(super) workspace: &'a Path,
    pub(super) metadata: &'a Value,
    packages: BTreeMap<&'a str, &'a Value>,
    nodes: BTreeMap<&'a str, &'a Value>,
    shared: OnceCell<String>,
    package_digests: RefCell<BTreeMap<&'a str, PackageDigest>>,
    local: &'a crate::cache_identity::LocalRustInputs,
    slots: RefCell<BTreeSet<PathBuf>>,
}

struct PackageDigest {
    identity: String,
    mutable: bool,
}

impl<'a> RustdocInputs<'a> {
    pub(super) fn new(
        workspace: &'a Path,
        metadata: &'a Value,
        local: &'a crate::cache_identity::LocalRustInputs,
    ) -> Self {
        fn index(values: &Value) -> BTreeMap<&str, &Value> {
            values
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|value| Some((value["id"].as_str()?, value)))
                .collect()
        }
        Self {
            workspace,
            metadata,
            packages: index(&metadata["packages"]),
            nodes: index(&metadata["resolve"]["nodes"]),
            shared: OnceCell::new(),
            package_digests: RefCell::new(BTreeMap::new()),
            local,
            slots: RefCell::new(BTreeSet::new()),
        }
    }

    pub(super) fn prune_cache(self) -> Result<(), ProjectionError> {
        prune_rustdoc_cache(self.workspace, &self.slots.into_inner())
    }

    fn record_slot(&self, mut cache_path: PathBuf) {
        cache_path.pop();
        self.slots.borrow_mut().insert(cache_path);
    }

    fn hash_package(
        &self,
        hash: &mut HashWriter,
        identity: &'a str,
        node: &Value,
    ) -> Result<bool, ProjectionError> {
        let mut digests = self.package_digests.borrow_mut();
        let digest = match digests.entry(identity) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let package = self
                    .packages
                    .get(identity)
                    .ok_or_else(|| missing_rustdoc_package(identity))?;
                let manifest = package["manifest_path"].as_str().map(Path::new);
                let root = manifest
                    .and_then(Path::parent)
                    .ok_or_else(|| ProjectionError {
                        message: format!("Cargo package `{identity}` has no source directory"),
                    })?;
                let mut digest = HashWriter::new();
                digest.part(identity.as_bytes());
                digest.part(node.to_string().as_bytes());
                // Cargo's unpacked registry archives are identified by the frozen
                // lockfile checksum. Path, git and vendored sources can change.
                let archive = package["source"].as_str().is_some_and(|value| {
                    value.starts_with("registry+") || value.starts_with("sparse+")
                }) && root.join(".cargo-ok").is_file();
                // Do not walk path packages already included in the aggregate hash.
                let covered_by_local_sources =
                    manifest.is_some_and(|path| self.local.covers_manifest(path));
                if !archive && !covered_by_local_sources {
                    // Build scripts and include! can read templates or other data.
                    crate::cache_identity::tree(&mut digest, root, &mut BTreeSet::new())
                        .map_err(|message| ProjectionError { message })?;
                }
                entry.insert(PackageDigest {
                    identity: digest.finish_hex(),
                    mutable: !archive,
                })
            }
        };
        hash.part(digest.identity.as_bytes());
        Ok(digest.mutable)
    }

    fn shared_identity(&self) -> Result<&str, ProjectionError> {
        if let Some(identity) = self.shared.get() {
            return Ok(identity);
        }
        let mut hash = HashWriter::new();
        // These include workspace profiles, resolver settings, requested features, and
        // the frozen checksums. Cargo metadata alone does not expose resolver-v2 units.
        for name in ["Cargo.toml", "Cargo.lock"] {
            hash.part(
                &fs::read(self.workspace.join(name))
                    .map_err(super::io_error("fingerprint Rustdoc input"))?,
            );
        }
        hash.part(&self.local.configuration);
        // The configured channel name doesn't identify the installed executable.
        // Keep the actual version in the fingerprint even for the pinned nightly.
        let version = std::process::Command::new("rustup")
            .args(["run", RUSTDOC_TOOLCHAIN, "rustdoc", "--version"])
            .env("RUSTUP_AUTO_INSTALL", "0")
            .current_dir(self.workspace)
            .output()
            .map_err(super::io_error("query Rustdoc toolchain version"))?;
        if !version.status.success() {
            return Err(ProjectionError {
                message: format!(
                    "cannot query Rustdoc toolchain version: {}",
                    String::from_utf8_lossy(&version.stderr).trim()
                ),
            });
        }
        hash.part(&version.stdout);
        // Fingerprint the environment seen by build scripts, not the random
        // per-run timing filename that the conformance harness alone consumes.
        let mut environment = std::env::vars_os()
            .filter(|(name, _)| name != super::cargo_workspace::TIMING_FILE)
            .collect::<Vec<_>>();
        if let Some(log) = super::cargo_workspace::measured_registry_log() {
            environment.push(("CARGO_LOG".into(), log.into()));
        }
        environment.sort_unstable();
        for (name, value) in environment {
            hash.part(name.as_encoded_bytes());
            hash.part(value.as_encoded_bytes());
        }
        Ok(self.shared.get_or_init(|| hash.finish_hex()))
    }
}

fn missing_rustdoc_package(identity: &str) -> ProjectionError {
    ProjectionError {
        message: format!("Rustdoc package `{identity}` is missing from the resolved Cargo graph"),
    }
}

pub(super) fn cached_rustdoc(
    inputs: &RustdocInputs<'_>,
    package_spec: &str,
    crate_name: &str,
    package_name: &str,
    target: &str,
    containment: Containment,
    retain_hidden_definitions: bool,
) -> Result<RustdocCrate, ProjectionError> {
    #[derive(Deserialize)]
    struct CacheHeader<'a> {
        #[serde(borrow)]
        terrane_cache_identity: &'a str,
    }
    #[cfg(test)]
    super::work::rustdoc_acquisition();
    let workspace = inputs.workspace;
    let package = inputs
        .packages
        .get(package_spec)
        .ok_or_else(|| missing_rustdoc_package(package_spec))?;
    let target = rustdoc_target(package, crate_name, target);
    let cache_root = workspace.join("target/terrane-rustdoc-cache");
    fs::create_dir_all(&cache_root).map_err(super::io_error("create Rustdoc cache directory"))?;
    // Lock the generated output as well as its validated copy.
    let _lock = lock_rustdoc_cache(&cache_root)?;
    let fingerprint = rustdoc_fingerprint(
        inputs,
        package_spec,
        crate_name,
        package_name,
        target,
        containment,
        retain_hidden_definitions,
    )?;
    let stage = if retain_hidden_definitions {
        "checking owner Rustdoc cache"
    } else {
        "checking dependency Rustdoc cache"
    };
    let cache_path = rustdoc_cache_path(
        &cache_root,
        package_spec,
        crate_name,
        target,
        retain_hidden_definitions,
    );
    let cache = crate::compilation_progress::start(stage, package_spec);
    if let Ok(bytes) = fs::read(&cache_path)
        && let Ok(header) = serde_json::from_slice::<CacheHeader<'_>>(&bytes)
        && header.terrane_cache_identity == fingerprint
        && let Ok(document) =
            terrane_rust_analysis::parse_rustdoc(package_name, &bytes, RUSTDOC_TOOLCHAIN)
    {
        cache.finish();
        crate::compilation_progress::note("using cached Rustdoc metadata", package_spec);
        inputs.record_slot(cache_path);
        return Ok(document);
    }
    cache.finish();
    let (document, bytes) = generate_rustdoc(
        workspace,
        package_spec,
        crate_name,
        package_name,
        target,
        containment,
        retain_hidden_definitions,
    )?;
    let mut prefix =
        Vec::with_capacity(fingerprint.len() + package_spec.len() + crate_name.len() + 96);
    prefix.push(b'{');
    for (key, value) in [
        ("terrane_cache_identity", fingerprint.as_str()),
        ("terrane_cache_package", package_spec),
        ("terrane_cache_crate", crate_name),
    ] {
        serde_json::to_writer(&mut prefix, key).map_err(|error| ProjectionError {
            message: format!("cannot serialize Rustdoc cache metadata: {error}"),
        })?;
        prefix.push(b':');
        serde_json::to_writer(&mut prefix, value).map_err(|error| ProjectionError {
            message: format!("cannot serialize Rustdoc cache metadata: {error}"),
        })?;
        prefix.push(b',');
    }
    let Some(body) = bytes.trim_ascii_start().strip_prefix(b"{") else {
        return Err(ProjectionError {
            message: "generated Rustdoc is not a JSON object".to_owned(),
        });
    };
    write_cache_atomically(&cache_path, &[&prefix, body])?;
    inputs.record_slot(cache_path);
    Ok(document)
}

fn lock_rustdoc_cache(cache_root: &Path) -> Result<fs::File, ProjectionError> {
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(cache_root.join("rustdoc.lock"))
        .map_err(super::io_error("open Rustdoc workspace lock"))?;
    lock.lock()
        .map_err(super::io_error("lock Rustdoc workspace"))?;
    Ok(lock)
}

fn prune_rustdoc_cache(workspace: &Path, live: &BTreeSet<PathBuf>) -> Result<(), ProjectionError> {
    let is_directory = |path: &Path| match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(metadata.is_dir()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(super::io_error("inspect Rustdoc cache directory")(error)),
    };
    let target = workspace.join("target");
    let cache_root = target.join("terrane-rustdoc-cache");
    // A symlinked target (or cache root) can be shared by several workspaces.
    // A single workspace's live set is not authoritative for it.
    if !is_directory(&target)? || !is_directory(&cache_root)? {
        return Ok(());
    }
    let _lock = lock_rustdoc_cache(&cache_root)?;
    for role in ["owner", "dependency"] {
        let directory = cache_root.join(role);
        if !is_directory(&directory)? {
            continue;
        }
        for entry in fs::read_dir(directory).map_err(super::io_error("read Rustdoc cache slots"))? {
            let entry = entry.map_err(super::io_error("read Rustdoc cache slot"))?;
            let name = entry.file_name();
            let Some(hash) = name.to_str() else { continue };
            if hash.len() != 64
                || !hash
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
                || !entry
                    .file_type()
                    .map_err(super::io_error("inspect Rustdoc cache slot"))?
                    .is_dir()
            {
                continue;
            }
            let path = entry.path();
            if !live.contains(&path) {
                fs::remove_dir_all(path)
                    .map_err(super::io_error("remove stale Rustdoc cache slot"))?;
            }
        }
    }
    Ok(())
}

fn rustdoc_cache_path(
    cache_root: &Path,
    package: &str,
    crate_name: &str,
    target: Option<&str>,
    retain_hidden_definitions: bool,
) -> PathBuf {
    let mut slot = HashWriter::new();
    for part in [package, crate_name, target.unwrap_or_default()] {
        slot.part(part.as_bytes());
    }
    cache_root
        .join(if retain_hidden_definitions {
            "owner"
        } else {
            "dependency"
        })
        .join(slot.finish_hex())
        .join(format!("{crate_name}.json"))
}

fn rustdoc_fingerprint(
    inputs: &RustdocInputs<'_>,
    identity: &str,
    crate_name: &str,
    package_name: &str,
    target: Option<&str>,
    containment: Containment,
    retain_hidden_definitions: bool,
) -> Result<String, ProjectionError> {
    let mut hash = HashWriter::new();
    hash.part(b"terrane-package-rustdoc-v1");
    hash.part(inputs.shared_identity()?.as_bytes());
    if let Some(target) = target.filter(|target| {
        Path::new(target)
            .extension()
            .is_some_and(|ext| ext == "json")
    }) {
        hash.part(
            &fs::read(inputs.workspace.join(target))
                .map_err(super::io_error("fingerprint custom Rustdoc target"))?,
        );
    }
    let mut visited = BTreeSet::new();
    let mut pending = vec![identity];
    let mut has_mutable_source = false;
    while let Some(package) = pending.pop() {
        if !visited.insert(package) {
            continue;
        }
        let (&package, node) = inputs
            .nodes
            .get_key_value(package)
            .ok_or_else(|| missing_rustdoc_package(package))?;
        // Include all platform/kind variants conservatively; cross-target builds
        // can still compile host build dependencies and proc macros.
        has_mutable_source |= inputs.hash_package(&mut hash, package, node)?;
        pending.extend(
            node["deps"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|edge| edge["pkg"].as_str()),
        );
    }
    if has_mutable_source {
        // A path/build input may refer to another local package without a
        // Cargo edge (for example, include! or a build script). Preserve the
        // existing aggregate local-source boundary for mutable closures.
        hash.part(inputs.local.identity.as_bytes());
    }
    for input in [
        identity,
        crate_name,
        package_name,
        target.unwrap_or_default(),
        RUSTDOC_TOOLCHAIN,
        &rustdoc_types::FORMAT_VERSION.to_string(),
        &format!("{containment:?}"),
        if retain_hidden_definitions {
            "hidden"
        } else {
            "public"
        },
    ] {
        hash.part(input.as_bytes());
    }
    for argument in terrane_rust_analysis::RUSTDOC_JSON_ARGS {
        hash.part(argument.as_bytes());
    }
    Ok(hash.finish_hex())
}
pub(super) fn prefer_alias(current: &mut String, candidate: &str) {
    if prefers_public_path(current, candidate, "::") {
        current.clear();
        current.push_str(candidate);
    }
}
fn record_canonical_alias(
    paths: &mut BTreeMap<String, String>,
    canonical_path: &str,
    owner_path: &str,
    public_path: &str,
) {
    for source in [canonical_path, owner_path] {
        paths
            .entry(source.to_owned())
            .and_modify(|current| prefer_alias(current, public_path))
            .or_insert_with(|| public_path.to_owned());
    }
}

fn reexport_is_demanded(
    dependency: &RustDependency,
    public_path: &str,
    expands_descendants: bool,
    demands: Option<&BTreeSet<(String, String)>>,
) -> bool {
    let Some(demands) = demands else {
        return true;
    };
    let path = public_path
        .split("::")
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let Some(name) = path.last() else {
        return false;
    };
    if expands_descendants {
        let namespace = dependency_namespace(dependency, &path);
        return demands.iter().any(|(target, _)| {
            target == &namespace || target.starts_with(&format!("{namespace}/"))
        });
    }
    let namespace = dependency_namespace(dependency, &path[..path.len().saturating_sub(1)]);
    demands.contains(&(namespace.clone(), name.clone()))
        || demands.contains(&(format!("{namespace}/macros"), name.clone()))
}

fn is_std_io_error_path(path: &str) -> bool {
    matches!(path, "std::io::Error" | "std::io::ErrorKind")
}

fn signature_foreign_aliases(
    dependency: &RustDependency,
    items: &[ProjectedItem],
) -> BTreeMap<String, String> {
    let source_prefix = format!("/deps/{}", dependency.name);
    let crate_name = dependency.package.replace('-', "_");
    let mut aliases = BTreeMap::new();
    for item in items {
        let mut foreign = BTreeMap::new();
        match &item.kind {
            ProjectedKind::Macro(_) => {}
            ProjectedKind::Function(function) => {
                collect_foreign_function(function, &mut foreign);
            }
            ProjectedKind::ForeignType {
                fields,
                methods,
                static_methods,
                constructor,
                generic_parameters,
                ..
            } => {
                for field in fields {
                    source_rendering::collect_foreign_type(&field.ty, &mut foreign);
                }
                for function in methods.iter().chain(static_methods).chain(constructor) {
                    collect_foreign_function(function, &mut foreign);
                }
                for parameter in generic_parameters {
                    if let Some(default) = &parameter.default {
                        source_rendering::collect_foreign_type(default, &mut foreign);
                    }
                }
            }
            ProjectedKind::Enum {
                variants,
                methods,
                static_methods,
                ..
            } => {
                for field in variants.iter().flat_map(|variant| &variant.fields) {
                    source_rendering::collect_foreign_type(&field.ty, &mut foreign);
                }
                for function in methods.iter().chain(static_methods) {
                    collect_foreign_function(function, &mut foreign);
                }
            }
            ProjectedKind::Interface(interface) => {
                for method in &interface.methods {
                    collect_foreign_function(&method.function, &mut foreign);
                }
            }
        }
        let Some(namespace) = item.namespace.strip_prefix(&source_prefix) else {
            continue;
        };
        for (rust_path, name) in foreign {
            let Some(constructor) = crate::rust_ir::rust_type_constructor(&rust_path) else {
                continue;
            };
            // The Rust option carrier is intrinsic, not a facade export.
            if StandardOwner::from_path(constructor.split("::")) == Some(StandardOwner::Option) {
                continue;
            }
            let public_path = format!("{crate_name}{}::{name}", namespace.replace('/', "::"));
            aliases
                .entry(constructor)
                .and_modify(|current| prefer_alias(current, &public_path))
                .or_insert(public_path);
        }
    }
    aliases
}

#[expect(
    clippy::too_many_lines,
    reason = "one pass groups demanded facade aliases and prefixes, then materializes each owner"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "owner discovery uses the exact resolved graph, target, containment, demand, and decline sink"
)]
pub(super) fn external_reexport_rustdocs(
    inputs: &RustdocInputs<'_>,
    rustdocs: &[(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
    projected: &[ProjectedDependency],
    target: &str,
    containment: Containment,
    demands: Option<&BTreeSet<(String, String)>>,
    probe_exports: &super::future_probes::MissingExports,
    declines: &mut [Vec<DeclinedItem>],
    documents: &mut BTreeMap<String, RustdocCrate>,
) -> Result<Vec<ReexportRustdoc>, ProjectionError> {
    let workspace = inputs.workspace;
    let metadata = inputs.metadata;
    // Aggregate every demanded facade binding by concrete owner so one projection run emits
    // and parses at most one supplemental rustdoc document per resolved owner package.
    let packages = super::package_identities::Packages::new(
        metadata,
        super::package_identities::read_artifacts(workspace)?,
    );
    let mut requests = BTreeMap::<(String, String), ReexportRequest>::new();
    for (dependency_index, (dependency, document, public_paths)) in rustdocs.iter().enumerate() {
        for (id, public_path) in public_paths {
            let Some(summary) = document.paths.get(id) else {
                continue;
            };
            let mut canonical_path = None;
            let owner_crate_name = if summary.crate_id == 0 {
                if document.index.contains_key(id) {
                    continue;
                }
                document
                    .paths
                    .get(&document.root)
                    .and_then(|root| root.path.first())
                    .cloned()
                    .unwrap_or_else(|| dependency.package.replace('-', "_"))
            } else {
                let Some(external) = document.external_crates.get(&summary.crate_id) else {
                    continue;
                };
                if external.name == "alloc" {
                    continue;
                }
                let path = canonicalize_rust_path(&summary.path.join("::"));
                let io_error = is_std_io_error_path(&path);
                if external.name == "std" && !io_error {
                    continue;
                }
                canonical_path = Some(path);
                if io_error {
                    "core".to_owned()
                } else {
                    external.name.clone()
                }
            };
            let demanded = reexport_is_demanded(
                dependency,
                public_path,
                summary.kind == ItemKind::Module,
                demands,
            );
            if !demanded {
                continue;
            }
            if owner_crate_name == "core"
                && !matches!(summary.kind, ItemKind::Struct | ItemKind::Enum)
            {
                declines[dependency_index].push(DeclinedItem {
                    rust_path: public_path.clone(),
                    reason: format!(
                        "demanded core item kind {:?} has no Rust-to-Terrane projection",
                        summary.kind
                    ),
                });
                continue;
            }
            if owner_crate_name == "core" {
                let request = requests
                    .entry((String::new(), owner_crate_name))
                    .or_insert_with(|| ReexportRequest {
                        package_spec: String::new(),
                        package_name: "core".to_owned(),
                        aliases: BTreeMap::new(),
                        named_aliases: BTreeMap::new(),
                        prefixes: BTreeMap::new(),
                        signature_paths: BTreeMap::new(),
                    });
                let aliases = request.aliases.entry(dependency_index).or_default();
                aliases
                    .entry(
                        canonical_path
                            .unwrap_or_else(|| canonicalize_rust_path(&summary.path.join("::"))),
                    )
                    .and_modify(|current| prefer_alias(current, public_path))
                    .or_insert_with(|| public_path.clone());
                continue;
            }
            let (package_spec, package_name) =
                match resolved_document_owner(&packages, dependency, document, summary.crate_id) {
                    Ok(package) => package,
                    Err(reason) => {
                        declines[dependency_index].push(DeclinedItem {
                            rust_path: public_path.clone(),
                            reason,
                        });
                        continue;
                    }
                };
            let request = requests
                .entry((package_spec.clone(), owner_crate_name))
                .or_insert_with(|| ReexportRequest {
                    package_spec,
                    package_name,
                    aliases: BTreeMap::new(),
                    named_aliases: BTreeMap::new(),
                    prefixes: BTreeMap::new(),
                    signature_paths: BTreeMap::new(),
                });
            let aliases = request.aliases.entry(dependency_index).or_default();
            aliases
                .entry(canonical_path.unwrap_or_else(|| summary.path.join("::")))
                .and_modify(|current| prefer_alias(current, public_path))
                .or_insert_with(|| public_path.clone());
        }
        for reexport in terrane_rust_analysis::external_reexports(document) {
            let canonical_path = canonicalize_rust_path(&reexport.canonical_path);
            let io_error = is_std_io_error_path(&canonical_path);
            let needed_for_probe = packages
                .direct(&dependency.name)
                .and_then(|package| packages.reference(document, package, reexport.crate_id))
                .is_some_and(|package| probe_exports.under(package, &reexport.canonical_path));
            if reexport.crate_name == "alloc"
                || reexport.crate_name == "std" && !io_error
                || reexport.crate_name == "core" && reexport.expands_descendants
                || !needed_for_probe
                    && !reexport_is_demanded(
                        dependency,
                        &reexport.public_path,
                        reexport.expands_descendants,
                        demands,
                    )
            {
                continue;
            }
            let owner_crate = if io_error {
                "core"
            } else {
                &reexport.crate_name
            };
            let (package_spec, package_name) = if owner_crate == "core" {
                (String::new(), "core".to_owned())
            } else {
                match resolved_document_owner(&packages, dependency, document, reexport.crate_id) {
                    Ok(package) => package,
                    Err(reason) => {
                        declines[dependency_index].push(DeclinedItem {
                            rust_path: reexport.public_path,
                            reason,
                        });
                        continue;
                    }
                }
            };
            let request = requests
                .entry((package_spec.clone(), owner_crate.to_owned()))
                .or_insert_with(|| ReexportRequest {
                    package_spec,
                    package_name,
                    aliases: BTreeMap::new(),
                    named_aliases: BTreeMap::new(),
                    prefixes: BTreeMap::new(),
                    signature_paths: BTreeMap::new(),
                });
            if reexport.expands_descendants {
                request
                    .prefixes
                    .entry(dependency_index)
                    .or_default()
                    .push((reexport.canonical_path, reexport.public_path));
            } else {
                request
                    .aliases
                    .entry(dependency_index)
                    .or_default()
                    .entry(canonical_path)
                    .and_modify(|current| prefer_alias(current, &reexport.public_path))
                    .or_insert_with(|| reexport.public_path.clone());
                request
                    .named_aliases
                    .entry(dependency_index)
                    .or_default()
                    .insert((reexport.canonical_path, reexport.public_path));
            }
        }
    }

    for (dependency_index, ((dependency, document, public_paths), projection)) in
        rustdocs.iter().zip(projected).enumerate()
    {
        let summaries = document
            .paths
            .values()
            .filter(|summary| {
                summary.crate_id != 0 && matches!(summary.kind, ItemKind::Struct | ItemKind::Enum)
            })
            .map(|summary| (canonicalize_rust_path(&summary.path.join("::")), summary))
            .collect::<BTreeMap<_, _>>();
        for (rust_path, public_path) in signature_foreign_aliases(dependency, &projection.items) {
            let Some(summary) = summaries.get(&rust_path) else {
                continue;
            };
            let Some(external) = document.external_crates.get(&summary.crate_id) else {
                continue;
            };
            // Canonical IO errors retain the std-owned boundary policy even when
            // rustdoc reports core as the defining crate. Do not suppress unrelated
            // types merely because they are nested under std::io.
            if matches!(external.name.as_str(), "std" | "alloc") || is_std_io_error_path(&rust_path)
            {
                continue;
            }
            let (package_spec, package_name) = if external.name == "core" {
                (String::new(), "core".to_owned())
            } else {
                match resolved_document_owner(&packages, dependency, document, summary.crate_id) {
                    Ok(package) => package,
                    Err(reason) => {
                        declines[dependency_index].push(DeclinedItem {
                            rust_path: public_path,
                            reason,
                        });
                        continue;
                    }
                }
            };
            let request = requests
                .entry((package_spec.clone(), external.name.clone()))
                .or_insert_with(|| ReexportRequest {
                    package_spec,
                    package_name,
                    aliases: BTreeMap::new(),
                    named_aliases: BTreeMap::new(),
                    prefixes: BTreeMap::new(),
                    signature_paths: BTreeMap::new(),
                });
            // Real demanded Rust reexports outrank names inferred from signatures.
            // The latter may not even be exported by the facade.
            let public_path = request
                .aliases
                .entry(dependency_index)
                .or_default()
                .entry(summary.path.join("::"))
                .or_insert(public_path);
            // A real export stays a physical facade path even when a signature
            // also mentions it. Only inferred value names need a private owner.
            if !public_paths.values().any(|export| export == public_path) {
                request
                    .signature_paths
                    .entry(dependency_index)
                    .or_default()
                    .insert(public_path.clone());
            }
        }
    }

    requests
        .into_iter()
        .map(|((package_id, crate_name), request)| {
            let cache_key = if package_id.is_empty() {
                &crate_name
            } else {
                &package_id
            };
            let document = if let Some(document) = documents.remove(cache_key) {
                document
            } else if crate_name == "core" {
                terrane_rust_analysis::core_rustdoc(&workspace.join("rust-survey/sysroot"), target)
                    .map_err(|error| ProjectionError {
                        message: error.message,
                    })?
            } else {
                cached_rustdoc(
                    inputs,
                    &request.package_spec,
                    &crate_name,
                    &request.package_name,
                    target,
                    containment,
                    true,
                )?
            };
            let owner_public_paths = rustdoc_public_paths(&document);
            let mut provider_indices = request
                .aliases
                .keys()
                .chain(request.prefixes.keys())
                .copied()
                .collect::<BTreeSet<_>>();
            for (dependency_index, (dependency, _, _)) in rustdocs.iter().enumerate() {
                if packages.direct(&dependency.name) == Some(cache_key.as_str()) {
                    provider_indices.insert(dependency_index);
                }
            }
            let mut providers: Vec<ReexportProvider> = provider_indices
                .into_iter()
                .filter_map(|dependency_index| {
                    let dependency = rustdocs[dependency_index].0;
                    let direct_owner =
                        packages.direct(&dependency.name) == Some(cache_key.as_str());
                    let aliases = request.aliases.get(&dependency_index);
                    let prefixes = request.prefixes.get(&dependency_index);
                    let mut public_paths = BTreeMap::new();
                    let mut probe_exports = BTreeMap::new();
                    let mut canonical_public_paths = BTreeMap::new();
                    let mut rust_path_aliases = BTreeMap::new();
                    for (id, summary) in document
                        .paths
                        .iter()
                        .filter(|(_, summary)| summary.crate_id == 0)
                    {
                        let canonical_path = summary.path.join("::");
                        let is_probe_type = super::future_probes::is_nominal(summary.kind);
                        let owner_path = owner_public_paths.get(id).unwrap_or(&canonical_path);
                        if direct_owner && let Some(public_path) = owner_public_paths.get(id) {
                            record_canonical_alias(
                                &mut canonical_public_paths,
                                &canonical_path,
                                owner_path,
                                public_path,
                            );
                            if is_probe_type {
                                probe_exports.insert(*id, public_path.clone());
                            }
                            if reexport_is_demanded(dependency, public_path, false, demands) {
                                terrane_rust_analysis::prefer_public_path(
                                    &mut public_paths,
                                    *id,
                                    public_path.clone(),
                                );
                            }
                        }
                        if let Some(public_path) = aliases.and_then(|aliases| {
                            aliases
                                .get(&canonical_path)
                                .or_else(|| aliases.get(owner_path))
                                .or_else(|| aliases.get(&canonicalize_rust_path(owner_path)))
                        }) {
                            record_canonical_alias(
                                &mut canonical_public_paths,
                                &canonical_path,
                                owner_path,
                                public_path,
                            );
                            let signature_only = request
                                .signature_paths
                                .get(&dependency_index)
                                .is_some_and(|paths| paths.contains(public_path));
                            if is_probe_type && crate_name != "core" && !signature_only {
                                terrane_rust_analysis::prefer_public_path(
                                    &mut probe_exports,
                                    *id,
                                    public_path.clone(),
                                );
                            }
                            if crate_name == "core" || signature_only {
                                let native_path = canonicalize_rust_path(owner_path);
                                rust_path_aliases.insert(public_path.clone(), native_path.clone());
                                // Projection already relocates item paths to the declared
                                // dependency alias; retain that spelling as well as Rustdoc's.
                                rust_path_aliases.insert(
                                    super::extern_rust_path(dependency, public_path),
                                    native_path.clone(),
                                );
                                rust_path_aliases.insert(canonical_path.clone(), native_path);
                            }
                            if reexport_is_demanded(dependency, public_path, false, demands)
                                || request
                                    .signature_paths
                                    .get(&dependency_index)
                                    .is_some_and(|paths| paths.contains(public_path))
                            {
                                terrane_rust_analysis::prefer_public_path(
                                    &mut public_paths,
                                    *id,
                                    public_path.clone(),
                                );
                            }
                        }
                        for (canonical_prefix, public_prefix) in prefixes.into_iter().flatten() {
                            if let Some(public_path) =
                                reexport_path(owner_path, canonical_prefix, public_prefix)
                            {
                                record_canonical_alias(
                                    &mut canonical_public_paths,
                                    &canonical_path,
                                    owner_path,
                                    &public_path,
                                );
                                if is_probe_type && owner_public_paths.contains_key(id) {
                                    terrane_rust_analysis::prefer_public_path(
                                        &mut probe_exports,
                                        *id,
                                        public_path.clone(),
                                    );
                                }
                                if reexport_is_demanded(dependency, &public_path, false, demands) {
                                    terrane_rust_analysis::prefer_public_path(
                                        &mut public_paths,
                                        *id,
                                        public_path,
                                    );
                                }
                            }
                        }
                    }
                    if public_paths.is_empty() && probe_exports.is_empty() {
                        return None;
                    }
                    Some(ReexportProvider {
                        dependency_index,
                        public_paths,
                        probe_exports,
                        canonical_public_paths,
                        rust_path_aliases,
                    })
                })
                .collect();
            // One preferred path per Rustdoc ID supplies the normal fragment.
            // Additional demanded public bindings need their own source views of
            // that same canonical declaration, with the same generic/member graph.
            let owner_ids = document
                .paths
                .iter()
                .filter(|(_, summary)| summary.crate_id == 0)
                .map(|(id, summary)| (summary.path.join("::"), *id))
                .chain(
                    owner_public_paths
                        .iter()
                        .map(|(id, path)| (path.clone(), *id)),
                )
                .collect::<BTreeMap<_, _>>();
            for (dependency_index, bindings) in &request.named_aliases {
                for (canonical_path, public_path) in bindings {
                    if !reexport_is_demanded(
                        rustdocs[*dependency_index].0,
                        public_path,
                        false,
                        demands,
                    ) {
                        continue;
                    }
                    let Some(id) = owner_ids.get(canonical_path) else {
                        continue;
                    };
                    if providers.iter().any(|provider| {
                        provider.dependency_index == *dependency_index
                            && provider.public_paths.get(id) == Some(public_path)
                    }) {
                        continue;
                    }
                    let Some(primary) = providers
                        .iter()
                        .find(|provider| provider.dependency_index == *dependency_index)
                    else {
                        continue;
                    };
                    let owner_path = owner_public_paths.get(id).unwrap_or(canonical_path);
                    let mut canonical_public_paths = primary.canonical_public_paths.clone();
                    canonical_public_paths.insert(canonical_path.clone(), public_path.clone());
                    canonical_public_paths.insert(owner_path.clone(), public_path.clone());
                    let rust_path_aliases = primary.rust_path_aliases.clone();
                    providers.push(ReexportProvider {
                        dependency_index: *dependency_index,
                        public_paths: BTreeMap::from([(*id, public_path.clone())]),
                        probe_exports: BTreeMap::new(),
                        canonical_public_paths,
                        rust_path_aliases,
                    });
                }
            }
            Ok(ReexportRustdoc {
                package_id: cache_key.clone(),
                document,
                providers,
            })
        })
        .collect()
}
fn resolved_document_owner(
    packages: &super::package_identities::Packages<'_>,
    dependency: &RustDependency,
    document: &RustdocCrate,
    crate_id: u32,
) -> Result<(String, String), String> {
    let identity = packages
        .direct(&dependency.name)
        .and_then(|package| packages.reference(document, package, crate_id))
        .ok_or_else(|| format!("external reexport crate {crate_id} has no unambiguous resolved Cargo dependency edge"))?;
    let package = packages
        .package(identity)
        .ok_or_else(|| format!("external reexport package `{identity}` is unavailable"))?;
    let name = package["name"]
        .as_str()
        .ok_or_else(|| format!("external reexport package `{identity}` has no name"))?;
    Ok((identity.to_owned(), name.to_owned()))
}
#[cfg(test)]
mod prune;
#[cfg(test)]
mod tests;
