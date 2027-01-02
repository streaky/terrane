//! Owns supplemental rustdoc discovery and dependency reexport projection.
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use rustdoc_types::{Crate as RustdocCrate, Id, ItemKind};
use serde::Deserialize;
use terrane_ir_interop::public_bindings::{prefers_public_path, reexport_path};
use terrane_ir_interop::standard::{ReturnContainer, StandardOwner};
use terrane_rust_analysis::ExternalReexport;
use terrane_rust_analysis::cargo_graph::{Graph, Metadata, MetadataNode, MetadataPackage};

use super::{
    CargoExecution, CargoToolchain, Containment, DeclinedItem, ProjectedDependency, ProjectedItem,
    ProjectedKind, ProjectionError, RUSTDOC_TOOLCHAIN, RustDependency, canonicalize_rust_path,
    collect_foreign_function, dependency_namespace, rustdoc_public_paths, source_rendering,
    write_cache_atomically,
};
use crate::cache_io::HashWriter;
use crate::shared_cache::overlap::Placement;

mod portable;

pub(super) struct ReexportRustdoc {
    pub(super) package_id: String,
    pub(super) document: RustdocCrate,
    pub(super) owner_public_paths: BTreeMap<Id, String>,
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

#[derive(Default)]
struct ReexportRequest<'a> {
    package_name: &'a str,
    aliases: BTreeMap<usize, BTreeMap<String, String>>,
    named_aliases: BTreeMap<usize, BTreeSet<(&'a str, &'a str)>>,
    prefixes: BTreeMap<usize, Vec<(&'a str, &'a str)>>,
    signature_paths: BTreeMap<usize, BTreeSet<String>>,
}

// Proc macros are always host-built, and Cargo puts their docs outside the target subdirectory.
fn rustdoc_target<'a>(
    package: &MetadataPackage,
    crate_name: &str,
    target: &'a str,
) -> Option<&'a str> {
    let proc_macro = package
        .targets
        .iter()
        .any(|item| item.name == crate_name && item.kind.iter().any(|kind| kind == "proc-macro"));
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

struct GeneratedRustdoc {
    document: RustdocCrate,
    bytes: Vec<u8>,
    artifacts: BTreeMap<PathBuf, String>,
}

fn rustdoc_cargo(
    inputs: &RustdocInputs<'_>,
    package_spec: &str,
    target: Option<&str>,
    containment: Containment,
    retain_hidden_definitions: bool,
    plan: bool,
) -> Result<Vec<u8>, ProjectionError> {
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
    if plan {
        rustdoc_args.extend(["-Z", "unstable-options", "--unit-graph"]);
    }
    if let Some(target) = target {
        rustdoc_args.extend(["--target", target]);
    }
    rustdoc_args.push("--");
    rustdoc_args.extend_from_slice(terrane_rust_analysis::RUSTDOC_JSON_ARGS);
    if retain_hidden_definitions {
        rustdoc_args.push("--document-hidden-items");
    }
    super::cargo_workspace::run_cargo_in(
        inputs.workspace,
        &rustdoc_args,
        CargoToolchain::RustdocNightly,
        if containment == Containment::Enforced {
            CargoExecution::Contained
        } else {
            CargoExecution::Host
        },
        None,
        (!plan).then_some(inputs.placement),
    )
}

fn generate_rustdoc(
    inputs: &RustdocInputs<'_>,
    package_spec: &str,
    crate_name: &str,
    package_name: &str,
    target: Option<&str>,
    containment: Containment,
    retain_hidden_definitions: bool,
) -> Result<GeneratedRustdoc, ProjectionError> {
    #[cfg(test)]
    super::work::rustdoc_generation();
    let generation =
        crate::compilation_progress::start("generating Rustdoc metadata", package_spec);
    let stdout = rustdoc_cargo(
        inputs,
        package_spec,
        target,
        containment,
        retain_hidden_definitions,
        false,
    )?;
    generation.finish();
    let loading = crate::compilation_progress::start("loading Rustdoc metadata", package_spec);
    let rustdoc_path = rustdoc_output_path(inputs.workspace, target, crate_name);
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
    let mut current = super::package_identities::cargo_artifacts(&stdout);
    let artifacts = document
        .external_crates
        .values()
        .filter_map(|external| current.remove_entry(&external.path))
        .collect();
    Ok(GeneratedRustdoc {
        document,
        bytes,
        artifacts,
    })
}

pub(super) struct RustdocInputs<'a> {
    pub(super) workspace: &'a Path,
    pub(super) graph: Graph<'a>,
    shared: OnceCell<String>,
    portable_base: OnceCell<String>,
    plan_base: OnceCell<Option<String>>,
    checksums: OnceCell<Option<BTreeMap<&'a str, String>>>,
    pub(super) placement: &'a Placement,
    portable_config: bool,
    package_digests: RefCell<BTreeMap<&'a str, PackageDigest>>,
    local: &'a crate::cache_identity::LocalRustInputs,
    slots: RefCell<BTreeSet<PathBuf>>,
    artifacts: RefCell<BTreeMap<PathBuf, String>>,
    portable: bool,
}

struct PackageDigest {
    identity: String,
    mutable: bool,
}

impl<'a> RustdocInputs<'a> {
    pub(super) fn new(
        workspace: &'a Path,
        metadata: &'a Metadata,
        local: &'a crate::cache_identity::LocalRustInputs,
    ) -> Self {
        Self {
            workspace,
            graph: metadata.graph(),
            shared: OnceCell::new(),
            portable_base: OnceCell::new(),
            plan_base: OnceCell::new(),
            checksums: OnceCell::new(),
            placement: &Placement::Exact,
            portable_config: crate::shared_cache::active()
                && super::resolution_batch::portable_configuration(local),
            package_digests: RefCell::new(BTreeMap::new()),
            local,
            slots: RefCell::new(BTreeSet::new()),
            artifacts: RefCell::default(),
            portable: crate::shared_cache::active()
                && super::resolution_batch::can_share_generated(metadata, local),
        }
    }

    pub(super) fn packages(&self) -> super::package_identities::Packages<'_> {
        super::package_identities::Packages::new(&self.graph, &self.artifacts)
    }

    // Consumers may discover more owner documents after constructing Packages.
    // Keep one live map for this resolution only, on both cold and warm reads.
    fn record_artifacts(&self, document: &RustdocCrate, mut saved: BTreeMap<PathBuf, String>) {
        let mut artifacts = self.artifacts.borrow_mut();
        for external in document.external_crates.values() {
            if let Some((path, identity)) = saved.remove_entry(&external.path)
                && self.graph.packages.contains_key(identity.as_str())
            {
                artifacts.insert(path, identity);
            }
        }
    }

    pub(super) fn prune_cache(self) -> Result<(), ProjectionError> {
        if crate::shared_cache::active() {
            // One workspace's demand cannot evict another's documents.
            return Ok(());
        }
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
        node: &MetadataNode,
    ) -> Result<bool, ProjectionError> {
        let mut digests = self.package_digests.borrow_mut();
        let digest = match digests.entry(identity) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let package = self
                    .graph
                    .packages
                    .get(identity)
                    .ok_or_else(|| missing_rustdoc_package(identity))?;
                let root = package
                    .manifest_path
                    .parent()
                    .ok_or_else(|| ProjectionError {
                        message: format!("Cargo package `{identity}` has no source directory"),
                    })?;
                let mut digest = HashWriter::new();
                digest.part(identity.as_bytes());
                let resolution = serde_json::to_vec(node).map_err(|error| ProjectionError {
                    message: format!(
                        "cannot fingerprint resolved Cargo package `{identity}`: {error}"
                    ),
                })?;
                digest.part(&resolution);
                let archive = package.is_registry_archive();
                // Do not walk path packages already included in the aggregate hash.
                if !archive && !self.local.covers_manifest(&package.manifest_path) {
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
        hash.part(self.portable_base()?.as_bytes());
        Ok(self.shared.get_or_init(|| hash.finish_hex()))
    }

    fn portable_base(&self) -> Result<&str, ProjectionError> {
        if let Some(identity) = self.portable_base.get() {
            return Ok(identity);
        }
        let mut hash = HashWriter::new();
        hash.part(&self.local.configuration);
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
        let mut environment = std::env::vars_os()
            .filter(|(name, _)| {
                name != super::cargo_workspace::TIMING_FILE
                    && name != terrane_rust_analysis::TestBuild::POOL
            })
            .collect::<Vec<_>>();
        if let Some(log) = super::cargo_workspace::default_registry_log() {
            environment.push(("CARGO_LOG".into(), log.into()));
        }
        environment.sort_unstable();
        for (name, value) in environment {
            hash.part(name.as_encoded_bytes());
            hash.part(value.as_encoded_bytes());
        }
        Ok(self.portable_base.get_or_init(|| hash.finish_hex()))
    }
}

fn missing_rustdoc_package(identity: &str) -> ProjectionError {
    ProjectionError {
        message: format!("Rustdoc package `{identity}` is missing from the resolved Cargo graph"),
    }
}

#[derive(Deserialize, serde::Serialize)]
struct CacheHeader {
    #[serde(rename = "terrane_cache_identity")]
    identity: String,
    #[serde(rename = "terrane_cache_package")]
    package: String,
    #[serde(rename = "terrane_cache_crate")]
    library: String,
    #[serde(rename = "terrane_cache_artifacts")]
    artifacts: BTreeMap<PathBuf, String>,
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
    #[cfg(test)]
    super::work::rustdoc_acquisition();
    let workspace = inputs.workspace;
    let package = inputs
        .graph
        .packages
        .get(package_spec)
        .ok_or_else(|| missing_rustdoc_package(package_spec))?;
    let target = rustdoc_target(package, crate_name, target);
    let (fingerprint, portable) = rustdoc_fingerprint(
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
    let shared = if crate::shared_cache::active() {
        let key = managed_rustdoc_key(workspace, &fingerprint, portable)?;
        Some(
            crate::shared_cache::lock(crate::shared_cache::Kind::Rustdoc, key.as_bytes())
                .map_err(super::io_error("lock Rustdoc cache"))?,
        )
    } else {
        None
    };
    let output_root = workspace.join("target/terrane-rustdoc-cache");
    let cache_root = shared
        .as_ref()
        .map_or(output_root.as_path(), crate::shared_cache::Entry::path);
    let cache_path = rustdoc_cache_path(
        cache_root,
        package_spec,
        crate_name,
        target,
        retain_hidden_definitions,
    );
    // The workspace lock protects Cargo's raw output across cache keys.
    // Always acquire it after the managed slot lock.
    fs::create_dir_all(&output_root).map_err(super::io_error("create Rustdoc cache directory"))?;
    let _lock = lock_rustdoc_cache(&output_root)?;
    let cache = crate::compilation_progress::start(stage, package_spec);
    let cached = match fs::read(&cache_path) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(super::io_error("read Rustdoc cache")(error)),
    };
    if let Some(bytes) = cached
        && let Ok(header) = serde_json::from_slice::<CacheHeader>(&bytes)
        && header.identity == fingerprint
        && header.package == package_spec
        && header.library == crate_name
        && let Ok(document) =
            terrane_rust_analysis::parse_rustdoc(package_name, &bytes, RUSTDOC_TOOLCHAIN)
    {
        inputs.record_artifacts(&document, header.artifacts);
        cache.finish();
        crate::compilation_progress::note("using cached Rustdoc metadata", package_spec);
        if shared.is_none() {
            inputs.record_slot(cache_path);
        }
        return Ok(document);
    }
    cache.finish();
    // Cargo writes the raw JSON to a workspace-local path, independent of
    // the document's fingerprint and hidden-item mode.
    let GeneratedRustdoc {
        document,
        bytes,
        artifacts,
    } = generate_rustdoc(
        inputs,
        package_spec,
        crate_name,
        package_name,
        target,
        containment,
        retain_hidden_definitions,
    )?;
    let header = CacheHeader {
        identity: fingerprint,
        package: package_spec.to_owned(),
        library: crate_name.to_owned(),
        artifacts,
    };
    publish_rustdoc(
        &cache_path,
        &header,
        &bytes,
        workspace,
        &rustdoc_output_path(workspace, target, crate_name),
    )?;
    inputs.record_artifacts(&document, header.artifacts);
    if shared.is_none() {
        inputs.record_slot(cache_path);
    }
    Ok(document)
}

fn publish_rustdoc(
    cache_path: &Path,
    header: &CacheHeader,
    bytes: &[u8],
    workspace: &Path,
    output: &Path,
) -> Result<(), ProjectionError> {
    let mut prefix = serde_json::to_vec(header).map_err(|error| ProjectionError {
        message: format!("cannot serialize Rustdoc cache metadata: {error}"),
    })?;
    // Splice the validated document without decoding and reserializing its inventory.
    prefix.pop();
    prefix.push(b',');
    let Some(body) = bytes.trim_ascii_start().strip_prefix(b"{") else {
        return Err(ProjectionError {
            message: "generated Rustdoc is not a JSON object".to_owned(),
        });
    };
    write_cache_atomically(cache_path, &[&prefix, body])?;
    retire_rustdoc_output(workspace, output)
}

fn managed_rustdoc_key(
    workspace: &Path,
    fingerprint: &str,
    portable: bool,
) -> Result<String, ProjectionError> {
    if portable {
        return Ok(fingerprint.to_owned());
    }
    let workspace = fs::canonicalize(workspace)
        .map_err(super::io_error("resolve private Rustdoc workspace"))?;
    let mut key = HashWriter::new();
    key.part(b"terrane-private-rustdoc-v1");
    key.part(workspace.as_os_str().as_encoded_bytes());
    key.part(fingerprint.as_bytes());
    Ok(key.finish_hex())
}

// A Cargo target may be shared or symlinked. Never follow a symlink while
// retiring output; only remove the ordinary file Cargo just published.
fn retire_rustdoc_output(workspace: &Path, output: &Path) -> Result<(), ProjectionError> {
    let Ok(relative) = output.strip_prefix(workspace) else {
        return Ok(());
    };
    let mut path = workspace.to_path_buf();
    let mut components = relative.components().peekable();
    while let Some(component) = components.next() {
        let std::path::Component::Normal(name) = component else {
            return Ok(());
        };
        path.push(name);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(super::io_error("inspect Rustdoc staging output")(error)),
        };
        if components.peek().is_some() {
            if !metadata.is_dir() {
                return Ok(());
            }
        } else if metadata.is_file() {
            fs::remove_file(&path).map_err(super::io_error("retire Rustdoc staging output"))?;
        }
    }
    Ok(())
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
) -> Result<(String, bool), ProjectionError> {
    let mut hash = HashWriter::new();
    let units = portable::fingerprint(
        inputs,
        identity,
        crate_name,
        target,
        containment,
        retain_hidden_definitions,
    );
    let portable = units.is_some() || inputs.portable;
    if let Some(units) = units {
        hash.part(b"terrane-portable-rustdoc-v1");
        hash.part(inputs.portable_base()?.as_bytes());
        hash.part(units.as_bytes());
    } else {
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
        let mut has_mutable_source = false;
        inputs.graph.try_closure(identity, |id, node| {
            let node = node.ok_or_else(|| missing_rustdoc_package(id))?;
            // Include all platform/kind variants conservatively; cross-target builds
            // can still compile host build dependencies and proc macros.
            has_mutable_source |= inputs.hash_package(&mut hash, &node.id, node)?;
            Ok::<(), ProjectionError>(())
        })?;
        if has_mutable_source {
            // A path/build input may refer to another local package without a
            // Cargo edge (for example, include! or a build script). Preserve the
            // existing aggregate local-source boundary for mutable closures.
            hash.part(inputs.local.identity.as_bytes());
        }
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
    Ok((hash.finish_hex(), portable))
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

fn is_value_nominal(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::Struct | ItemKind::Enum | ItemKind::Union)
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
    external_reexports: &[Vec<ExternalReexport>],
    projected: &[ProjectedDependency],
    target: &str,
    containment: Containment,
    demands: Option<&BTreeSet<(String, String)>>,
    probe_exports: &super::future_probes::MissingExports,
    declines: &mut [Vec<DeclinedItem>],
    documents: &mut BTreeMap<String, RustdocCrate>,
) -> Result<Vec<ReexportRustdoc>, ProjectionError> {
    let workspace = inputs.workspace;
    // Aggregate every demanded facade binding by concrete owner so one projection run emits
    // and parses at most one supplemental rustdoc document per resolved owner package.
    let packages = inputs.packages();
    let mut requests = BTreeMap::<(&str, String), ReexportRequest<'_>>::new();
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
            if owner_crate_name == "core" && !is_value_nominal(summary.kind) {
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
                let request = requests.entry(("", owner_crate_name)).or_default();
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
                .entry((package_spec, owner_crate_name))
                .or_insert_with(|| ReexportRequest {
                    package_name,
                    ..ReexportRequest::default()
                });
            let aliases = request.aliases.entry(dependency_index).or_default();
            aliases
                .entry(canonical_path.unwrap_or_else(|| summary.path.join("::")))
                .and_modify(|current| prefer_alias(current, public_path))
                .or_insert_with(|| public_path.clone());
        }
        for reexport in &external_reexports[dependency_index] {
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
                ("", "core")
            } else {
                match resolved_document_owner(&packages, dependency, document, reexport.crate_id) {
                    Ok(package) => package,
                    Err(reason) => {
                        declines[dependency_index].push(DeclinedItem {
                            rust_path: reexport.public_path.clone(),
                            reason,
                        });
                        continue;
                    }
                }
            };
            let request = requests
                .entry((package_spec, owner_crate.to_owned()))
                .or_insert_with(|| ReexportRequest {
                    package_name,
                    ..ReexportRequest::default()
                });
            if reexport.expands_descendants {
                request
                    .prefixes
                    .entry(dependency_index)
                    .or_default()
                    .push((&reexport.canonical_path, &reexport.public_path));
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
                    .insert((&reexport.canonical_path, &reexport.public_path));
            }
        }
    }

    for (dependency_index, ((dependency, document, public_paths), projection)) in
        rustdocs.iter().zip(projected).enumerate()
    {
        let aliases = signature_foreign_aliases(dependency, &projection.items);
        if aliases.is_empty() {
            continue;
        }
        // The first signature pass has paths, not Rustdoc IDs. Two versions
        // can spell a type identically. Never let HashMap iteration choose
        // which owner's fields and methods an inferred facade name acquires.
        // Explicit exports and exact per-ID rendering are handled separately.
        let mut summaries = BTreeMap::new();
        for summary in document
            .paths
            .values()
            .filter(|summary| summary.crate_id != 0 && is_value_nominal(summary.kind))
        {
            let path = canonicalize_rust_path(&summary.path.join("::"));
            if aliases.contains_key(&path) {
                summaries
                    .entry(path)
                    .and_modify(|owner| *owner = None)
                    .or_insert(Some(summary));
            }
        }
        for (rust_path, public_path) in aliases {
            let Some(Some(summary)) = summaries.get(&rust_path) else {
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
                ("", "core")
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
                .entry((package_spec, external.name.clone()))
                .or_insert_with(|| ReexportRequest {
                    package_name,
                    ..ReexportRequest::default()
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
                crate_name.as_str()
            } else {
                package_id
            };
            let document = if let Some(document) = documents.remove(cache_key) {
                document
            } else if crate_name == "core" {
                crate::rust_interop::with_sysroot_cache(workspace, target, |root| {
                    terrane_rust_analysis::core_rustdoc(root, target)
                })
                .map_err(|error| ProjectionError {
                    message: error.message,
                })?
            } else {
                cached_rustdoc(
                    inputs,
                    package_id,
                    &crate_name,
                    request.package_name,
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
                if packages.direct(&dependency.name) == Some(cache_key) {
                    provider_indices.insert(dependency_index);
                }
            }
            let mut providers: Vec<ReexportProvider> = provider_indices
                .into_iter()
                .filter_map(|dependency_index| {
                    let dependency = rustdocs[dependency_index].0;
                    let direct_owner = packages.direct(&dependency.name) == Some(cache_key);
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
            let mut owner_ids = BTreeMap::new();
            if !request.named_aliases.is_empty() {
                owner_ids.extend(
                    document
                        .paths
                        .iter()
                        .filter(|(_, summary)| summary.crate_id == 0)
                        .map(|(id, summary)| (summary.path.join("::"), *id)),
                );
                owner_ids.extend(
                    owner_public_paths
                        .iter()
                        .map(|(id, path)| (path.clone(), *id)),
                );
            }
            for (dependency_index, bindings) in &request.named_aliases {
                for &(canonical_path, public_path) in bindings {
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
                            && provider
                                .public_paths
                                .get(id)
                                .is_some_and(|path| path == public_path)
                    }) {
                        continue;
                    }
                    let Some(primary) = providers
                        .iter()
                        .find(|provider| provider.dependency_index == *dependency_index)
                    else {
                        continue;
                    };
                    let owner_path = owner_public_paths
                        .get(id)
                        .map_or(canonical_path, String::as_str);
                    let mut canonical_public_paths = primary.canonical_public_paths.clone();
                    canonical_public_paths
                        .insert(canonical_path.to_owned(), public_path.to_owned());
                    canonical_public_paths.insert(owner_path.to_owned(), public_path.to_owned());
                    let rust_path_aliases = primary.rust_path_aliases.clone();
                    providers.push(ReexportProvider {
                        dependency_index: *dependency_index,
                        public_paths: BTreeMap::from([(*id, public_path.to_owned())]),
                        probe_exports: BTreeMap::new(),
                        canonical_public_paths,
                        rust_path_aliases,
                    });
                }
            }
            Ok(ReexportRustdoc {
                package_id: cache_key.to_owned(),
                document,
                owner_public_paths,
                providers,
            })
        })
        .collect()
}

fn resolved_document_owner<'a>(
    packages: &super::package_identities::Packages<'a>,
    dependency: &RustDependency,
    document: &RustdocCrate,
    crate_id: u32,
) -> Result<(&'a str, &'a str), String> {
    let identity = packages
        .direct(&dependency.name)
        .and_then(|package| packages.reference(document, package, crate_id))
        .ok_or_else(|| format!("external reexport crate {crate_id} has no unambiguous resolved Cargo dependency edge"))?;
    let package = packages
        .package(identity)
        .ok_or_else(|| format!("external reexport package `{identity}` is unavailable"))?;
    Ok((identity, &package.name))
}
#[cfg(test)]
mod prune;
#[cfg(test)]
mod tests;
