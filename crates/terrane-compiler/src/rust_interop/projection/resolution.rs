//! Owns the end-to-end Rust dependency resolution transaction.
/// Resolves every declared Rust package and derives the shared Terrane projection.
///
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::rc::Rc;

use rustdoc_types::Id;
use terrane_rust_analysis::cargo_graph::Metadata;

use crate::cache_identity::LocalRustInputs;
use crate::native_snapshot::{DependencySnapshot, local_manifests};
use crate::shared_cache::{self, Kind};

use super::artifacts::{publish_shared_projection, read_shared_projection};
use super::cache_identity::{selected_target, stable_rustc_verbose};
use super::cargo_workspace::fetch_offline;
use super::future_probes::FutureProbes;
use super::resolution_batch::{PreparedProjection, can_share_generated, local_match};
use super::{
    CargoExecution, CargoToolchain, DeclinedItem, ProjectedDependency, ProjectedKind, Projection,
    ProjectionError, ProjectionResolution, ProjectionSource, PublishedProjection, ResolutionEvent,
    ResolutionOutcome, ResolutionSource, ResolutionStatus, RustDependency, aliases,
    apply_namespace_overlays, binding_build_identity, borrowed_graph,
    canonicalize_projected_type_names, containment, decline_unnameable_bound_owners,
    decline_unrepresentable_error_types, enforce_transitive_reachability,
    external_reexport_rustdocs, fetch_remote_projection, foreign_impls, history,
    namespace_overlays_from_metadata, native_input_identity, normalize_projected_items,
    persist_dependency_lock, prefer_alias, project_external_provided_trait_methods,
    project_rustdoc, projected_bound_dependencies, projected_interface_impl_question,
    projection_cache_identity, projection_content_hash, proof_graph_identity,
    provider_fragment_public_paths, recursive_owner_dependencies, remove_legacy_projection_cache,
    resolve_cross_dependency_boundary_conversions, resolved_dependency_metadata,
    rewrite_projected_owner_root, run_cargo, seed_dependency_lock, write_cache_atomically,
    write_if_changed, write_workspace, write_workspace_with_bound_dependencies,
};
/// # Errors
/// Returns a projection error when Cargo resolution, rustdoc generation, cache input reading, or
/// projection of the resolved metadata fails.
///
/// # Panics
/// Panics only when internally derived reexport-provider indices no longer address the declared
/// and projected dependency vectors built from the same resolved graph.
pub fn resolve(
    root: &Path,
    dependencies: &[RustDependency],
    demands: Option<&BTreeSet<(String, String)>>,
) -> Result<Projection, ProjectionError> {
    resolve_observing(root, dependencies, demands, false, None)
}

// The observer sees the finalized native inputs while the workspace remains locked.
pub(crate) fn resolve_observing(
    root: &Path,
    dependencies: &[RustDependency],
    demands: Option<&BTreeSet<(String, String)>>,
    native_runtime: bool,
    observe: Option<&mut dyn FnMut(&str)>,
) -> Result<Projection, ProjectionError> {
    let sandbox = containment();
    if dependencies.is_empty() {
        let mut projection = Projection {
            native_owner_aliases: BTreeMap::default(),
            cache_identity: String::from("no-rust-dependencies"),
            dependency_snapshot: None,
            native_build_identity: super::ResolvedBuildId::new("no-rust-dependencies"),
            checked_calls: super::checked_calls::Handoff::default(),
            interface_inventory: super::NativeInterfaceInventory::default(),
            content_hash: String::new(),
            source: ProjectionSource::Local,
            dependencies: Vec::new(),
            probes: Vec::new(),
            bound_dependencies: Vec::new(),
            probe_wall_time_ms: 0,
            resolution: ProjectionResolution {
                outcome: ResolutionOutcome::NoDependencies,
                events: Vec::new(),
            },
            removed: Vec::new(),
            containment: sandbox,
        };
        projection.content_hash = projection_content_hash(&projection)?;
        return Ok(projection);
    }
    let workspace = root.join(".trn/dependencies");
    fs::create_dir_all(&workspace).map_err(super::io_error("create dependency workspace"))?;
    let workspace_lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(workspace.join("resolution.lock"))
        .map_err(super::io_error("open dependency workspace lock"))?;
    workspace_lock
        .lock()
        .map_err(super::io_error("lock dependency workspace"))?;
    let ResolvedDependencies {
        mut projection,
        mut local_inputs,
        metadata: base_metadata,
        native_inputs,
        prepared,
        publication,
    } = resolve_dependencies(root, &workspace, dependencies, demands, sandbox)?;
    // Only a complete inventory can establish removed members and bound-owner edges.
    if demands.is_none() {
        let inventory = prepared.as_ref().map(|entry| Rc::clone(&entry.inventory));
        history::apply_projection_history(root, &mut projection, inventory)?;
        if native_runtime {
            super::core_native::prepare_runtime(root, &workspace, dependencies, &mut projection)?;
        }
        let final_metadata;
        let metadata = if projection.bound_dependencies.is_empty() {
            &base_metadata
        } else {
            final_metadata = resolved_dependency_metadata(&workspace)?;
            local_inputs
                .use_resolved_metadata(&final_metadata)
                .map_err(|message| ProjectionError { message })?;
            write_local_identity(&workspace, &local_inputs.identity)?;
            &final_metadata
        };
        let local_manifests =
            local_manifests(metadata).map_err(|message| ProjectionError { message })?;
        let manifest = fs::read(workspace.join("Cargo.toml"))
            .map_err(super::io_error("read final dependency manifest"))?;
        let lock = persist_dependency_lock(root, &workspace)?;
        let mut fingerprint = crate::cache_io::HashWriter::new();
        for input in [
            projection.native_build_identity().as_bytes(),
            &manifest,
            lock.as_bytes(),
            local_inputs.identity.as_bytes(),
        ] {
            fingerprint.part(input);
        }
        projection.dependency_snapshot = Some(std::sync::Arc::new(DependencySnapshot {
            lock,
            local_manifests,
            build_identity: fingerprint.finish_hex(),
            shared_probe_inputs: (projection.bound_dependencies.is_empty()
                || dependency_nodes(&base_metadata).eq(dependency_nodes(metadata)))
            .then_some(native_inputs),
        }));
        // Never promote a project file, or a generation rejected by history or finalization.
        if let Some((entry, bytes)) = publication {
            publish_shared_projection(&entry, &bytes);
        }
        if let Some(prepared) = prepared {
            crate::check_batch::with_projection_cache(|batch| batch.remember(prepared));
        }
    }
    if let Some(observe) = observe {
        observe(&local_inputs.identity);
    }
    Ok(projection)
}

// Promoting a transitive owner to a direct alias can change both generated
// Cargo files without changing a single dependency unit. Ignore only the
// disposable root. New packages, features or edges require the final key.
fn dependency_nodes(
    metadata: &Metadata,
) -> impl Iterator<Item = &terrane_rust_analysis::cargo_graph::MetadataNode> {
    metadata
        .resolve
        .nodes
        .iter()
        .filter(|node| Some(node.id.as_str()) != metadata.resolve.root.as_deref())
}

struct ResolvedDependencies {
    projection: Projection,
    local_inputs: LocalRustInputs,
    metadata: Metadata,
    native_inputs: String,
    prepared: Option<Rc<PreparedProjection>>,
    publication: Option<(shared_cache::Entry, Rc<Vec<u8>>)>,
}

fn write_local_identity(workspace: &Path, local_sources: &str) -> Result<(), ProjectionError> {
    let path = workspace.join("local-source-identity");
    write_if_changed(&path, local_sources.as_bytes()).map_err(|error| ProjectionError {
        message: format!("{}: {}", path.display(), error.message),
    })
}

fn exact_cache_resolution(identity: &str, installed: bool) -> ProjectionResolution {
    let reason = if installed {
        format!("reused projection identity `{identity}` from this check batch")
    } else {
        format!("matched projection identity `{identity}`")
    };
    ProjectionResolution {
        outcome: ResolutionOutcome::ExactCache,
        events: vec![ResolutionEvent {
            source: ResolutionSource::ExactCache,
            status: ResolutionStatus::Hit,
            reason,
        }],
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one transactional resolution path owns fetch, exact cache, artifact, and local fallback"
)]
fn resolve_dependencies(
    root: &Path,
    workspace: &Path,
    dependencies: &[RustDependency],
    demands: Option<&BTreeSet<(String, String)>>,
    sandbox: super::Containment,
) -> Result<ResolvedDependencies, ProjectionError> {
    // The declared manifest and resolved lock are hashed into the projection identity before any
    // review-visible bound-owner edges are injected. Once such edges exist, Cargo cannot accept
    // that deliberate manifest rewrite under `--locked`; offline resolution plus exact pins and
    // the projection content hash preserve the already-resolved graph without network drift.
    // Local path/patch source content participates in the identity as well as manifest/lock
    // inputs: a same-version dependency edit must not reuse old projected contracts.
    let dependency_workspace =
        crate::compilation_progress::start("preparing dependency workspace", root.display());
    seed_dependency_lock(root, workspace)?;
    write_workspace(workspace, dependencies)?;
    dependency_workspace.finish();
    let rustc_verbose = stable_rustc_verbose()?;
    let target = selected_target(workspace, &rustc_verbose)?;
    let dependency_fetch = crate::compilation_progress::start(
        "resolving and fetching Rust dependencies",
        root.display(),
    );
    if workspace.join("Cargo.lock").exists() {
        fetch_offline(root, workspace)?;
    } else {
        run_cargo(
            workspace,
            &["fetch"],
            CargoToolchain::Default,
            CargoExecution::Host,
        )?;
    }
    dependency_fetch.finish();
    // Keep this base lock private: projection can add bound-owner dependencies below.
    let cache_check =
        crate::compilation_progress::start("validating projection cache", root.display());
    let metadata = resolved_dependency_metadata(workspace)?;
    let local_inputs = crate::cache_identity::local_rust_inputs_from_metadata(workspace, &metadata)
        .map_err(|message| ProjectionError { message })?;
    let local_sources = &local_inputs.identity;
    let native_inputs = native_input_identity(workspace, local_sources, &target, &rustc_verbose)?;
    let identity = projection_cache_identity(&native_inputs, dependencies, demands, sandbox);
    write_local_identity(workspace, local_sources)?;
    let cache_path = workspace.join("projection.json");
    let on_disk = fs::read(&cache_path);
    let (in_batch, reuse) = if demands.is_none() {
        crate::check_batch::with_projection_cache(|batch| (true, batch.reuse(&identity, &on_disk)))
            .unwrap_or_default()
    } else {
        (false, None)
    };
    if let Some((prepared, install)) = reuse {
        write_workspace_with_bound_dependencies(
            root,
            workspace,
            dependencies,
            &prepared.projection.bound_dependencies,
        )?;
        if install {
            write_cache_atomically(&cache_path, &[&prepared.bytes])?;
        }
        remove_legacy_projection_cache(workspace)?;
        cache_check.finish();
        crate::compilation_progress::note("using in-memory projection cache", root.display());
        let mut projection = prepared.projection.clone();
        projection.containment = sandbox;
        projection.resolution = exact_cache_resolution(&identity, install);
        return Ok(ResolvedDependencies {
            projection,
            local_inputs,
            metadata,
            native_inputs,
            prepared: Some(prepared),
            publication: None,
        });
    }
    // The graph has been resolved and locked in this workspace. A contender
    // waits for the producer and checks the artifact only after acquiring its lock.
    let (candidate, shared) = match local_match(&identity, &on_disk) {
        Some(true) => (on_disk.ok(), None),
        Some(false)
            if demands.is_none()
                && shared_cache::active()
                && can_share_generated(&metadata, &local_inputs) =>
        {
            drop(on_disk);
            let key = format!("{}:{identity}", crate::cache_identity::COMPILER);
            let entry = shared_cache::lock(Kind::Projection, key.as_bytes()).ok();
            (entry.as_ref().and_then(read_shared_projection), entry)
        }
        _ => (None, None),
    };
    if let Some(bytes) = candidate {
        let installed = shared.is_some();
        if let Ok(mut cached) = serde_json::from_slice::<Projection>(&bytes)
            && cached.cache_identity == identity
            && (!installed
                || (cached.source == ProjectionSource::Local
                    && cached.resolution.outcome == ResolutionOutcome::LocalRustdoc
                    && cached.containment == sandbox
                    && cached.removed.is_empty()))
        {
            let actual_hash = projection_content_hash(&cached)?;
            if cached.content_hash != actual_hash {
                return Err(ProjectionError {
                    message: format!(
                        "cached dependency projection `{}` failed its content hash: expected `{}`, computed `{actual_hash}`",
                        cache_path.display(),
                        cached.content_hash
                    ),
                });
            }
            if cached.native_build_identity
                != binding_build_identity(&native_inputs, &cached.bound_dependencies)
            {
                return Err(ProjectionError {
                    message: format!(
                        "cached dependency projection `{}` has a mismatched native build",
                        cache_path.display()
                    ),
                });
            }
            cached.containment = sandbox;
            cached.resolution = exact_cache_resolution(&identity, false);
            write_workspace_with_bound_dependencies(
                root,
                workspace,
                dependencies,
                &cached.bound_dependencies,
            )?;
            if installed {
                write_cache_atomically(&cache_path, &[&bytes])?;
            }
            remove_legacy_projection_cache(workspace)?;
            cache_check.finish();
            let stage = if installed {
                "using shared projection cache"
            } else {
                "using exact projection cache"
            };
            crate::compilation_progress::note(stage, root.display());
            let prepared = in_batch
                .then(|| PreparedProjection::new(&cached, Rc::new(bytes), installed))
                .flatten();
            return Ok(ResolvedDependencies {
                projection: cached,
                local_inputs,
                metadata,
                native_inputs,
                prepared,
                publication: None,
            });
        }
    }
    cache_check.finish();
    crate::compilation_progress::note(
        "projection cache miss; generating dependency surfaces",
        root.display(),
    );
    let mut resolution_events = vec![ResolutionEvent {
        source: ResolutionSource::BundledArtifact,
        status: ResolutionStatus::Skipped,
        reason: "bundled projection distribution is deliberately deferred until Terrane has a release artifact channel".to_owned(),
    }];
    let artifact =
        crate::compilation_progress::start("looking up published projection", root.display());
    match fetch_remote_projection(&identity, &native_inputs, &target, dependencies, sandbox)? {
        PublishedProjection::Hit(mut projection) => {
            resolution_events.push(ResolutionEvent {
                source: ResolutionSource::PublishedArtifact,
                status: ResolutionStatus::Hit,
                reason: format!(
                    "verified identity and content hash `{}`",
                    projection.content_hash
                ),
            });
            projection.resolution = ProjectionResolution {
                outcome: ResolutionOutcome::PublishedArtifact,
                events: resolution_events,
            };
            write_workspace_with_bound_dependencies(
                root,
                workspace,
                dependencies,
                &projection.bound_dependencies,
            )?;
            let bytes =
                serde_json::to_vec_pretty(&projection).map_err(|error| ProjectionError {
                    message: format!("cannot serialize published dependency projection: {error}"),
                })?;
            write_cache_atomically(&cache_path, &[&bytes])?;
            remove_legacy_projection_cache(workspace)?;
            projection
                .probes
                .sort_by(|left, right| left.question.cmp(&right.question));
            artifact.finish();
            return Ok(ResolvedDependencies {
                projection: *projection,
                local_inputs,
                metadata,
                native_inputs,
                prepared: None,
                publication: None,
            });
        }
        PublishedProjection::Event(event) => resolution_events.push(event),
    }
    artifact.finish();
    #[cfg(test)]
    super::work::interface_production();
    // Producer proofs run in the base native workspace. Interface selection
    // and projection schema change the questions, not their Cargo graph.
    let proof_identity = proof_graph_identity(&native_inputs, sandbox, &[]);
    let rustdoc_inputs = super::reexports::RustdocInputs::new(workspace, &metadata, &local_inputs);
    let packages = super::package_identities::Packages::new(&rustdoc_inputs.graph, BTreeMap::new());
    let overlays = namespace_overlays_from_metadata(&packages, dependencies)?;
    let mut rustdocs = Vec::with_capacity(dependencies.len());
    let mut external_reexports = Vec::with_capacity(dependencies.len());
    for dependency in dependencies {
        let package_spec = packages
            .direct(&dependency.name)
            .ok_or_else(|| ProjectionError {
                message: format!(
                    "Rust dependency `{}` has no resolved Cargo package edge",
                    dependency.name
                ),
            })?;
        let crate_name = packages
            .library_name(package_spec)
            .ok_or_else(|| ProjectionError {
                message: format!(
                    "Rust dependency `{}` has no resolved Cargo library target",
                    dependency.name
                ),
            })?;
        let document = super::reexports::cached_rustdoc(
            &rustdoc_inputs,
            package_spec,
            crate_name,
            &dependency.package,
            &target,
            sandbox,
            false,
        )?;
        let surface = terrane_rust_analysis::public_surface(&document);
        rustdocs.push((dependency, document, surface.paths));
        external_reexports.push(surface.external_reexports);
    }
    // Only authored public bindings prove error visibility. Signature-discovered
    // provider paths remain useful for values, but cannot create an error export.
    let mut public_type_exports = BTreeSet::new();
    for (dependency, document, public_paths) in &rustdocs {
        let Some(root) = super::output_aliases::document_name(document) else {
            continue;
        };
        let rust_crate = dependency.name.replace('-', "_");
        for (id, path) in public_paths {
            if document.paths.get(id).is_some_and(|summary| {
                matches!(
                    summary.kind,
                    rustdoc_types::ItemKind::Struct
                        | rustdoc_types::ItemKind::Enum
                        | rustdoc_types::ItemKind::TypeAlias
                )
            }) && let Some(suffix) = path
                .strip_prefix(root)
                .filter(|suffix| suffix.starts_with("::"))
            {
                public_type_exports.insert(format!("{rust_crate}{suffix}"));
            }
        }
    }
    let mut declared_public_paths = BTreeMap::new();
    for (_, document, public_paths) in &rustdocs {
        for (id, public_path) in public_paths {
            let Some(summary) = document
                .paths
                .get(id)
                .filter(|summary| summary.crate_id == 0)
            else {
                continue;
            };
            declared_public_paths
                .entry(summary.path.join("::"))
                .and_modify(|current| prefer_alias(current, public_path))
                .or_insert_with(|| public_path.clone());
        }
    }
    let mut canonical_public_paths = vec![declared_public_paths.clone(); dependencies.len()];
    let packages = super::package_identities::Packages::new(
        &rustdoc_inputs.graph,
        super::package_identities::read_artifacts(workspace)?,
    );
    let package_id = rustdoc_inputs.graph.root.ok_or_else(|| ProjectionError {
        message: "Rust dependency workspace has no resolved root package".to_owned(),
    })?;
    let oracle = || {
        crate::rust_interop::ProjectionOracle::new(workspace, &proof_identity, sandbox)
            .with_build_lease(&native_inputs, super::cargo_workspace::probe_build)
    };
    let mut future_probes = FutureProbes::new(
        &packages,
        oracle().with_package_id(package_id),
        &rustdocs,
        demands,
        &overlays,
    );
    // Discover the Rust paths without running Cargo proofs. Retain independent
    // projections while locating exports for candidates needing native evidence.
    let mut rebuild = Vec::with_capacity(rustdocs.len());
    let mut direct_questions = Vec::with_capacity(rustdocs.len());
    let mut projected = rustdocs
        .iter()
        .enumerate()
        .map(|(dependency_index, document)| {
            let progress = crate::compilation_progress::start(
                "projecting Rust dependency surface",
                &document.0.name,
            );
            let projected = project_direct_doc(
                document,
                &canonical_public_paths[dependency_index],
                &BTreeMap::new(),
                &future_probes,
            );
            progress.finish();
            rebuild.push(future_probes.take_missing_name());
            direct_questions.push(future_probes.take_questions());
            projected
        })
        .collect::<Vec<_>>();
    let mut reexport_declines = (0..dependencies.len())
        .map(|_| Vec::new())
        .collect::<Vec<_>>();
    let reexports =
        crate::compilation_progress::start("resolving external reexport owners", root.display());
    let mut alias_documents = BTreeMap::new();
    let mut missing_exports = future_probes.take_missing_exports();
    let mut reexport_rustdocs = external_reexport_rustdocs(
        &rustdoc_inputs,
        &rustdocs,
        &external_reexports,
        &projected,
        &target,
        sandbox,
        demands,
        &missing_exports,
        &mut reexport_declines,
        &mut alias_documents,
    )?;
    let hydrated = super::output_aliases::hydrate(
        &mut rustdocs,
        &mut reexport_rustdocs,
        &mut alias_documents,
        &rustdoc_inputs,
        &target,
        sandbox,
    )?;
    if hydrated {
        for (index, document) in rustdocs.iter().enumerate() {
            projected[index] = project_direct_doc(
                document,
                &canonical_public_paths[index],
                &BTreeMap::new(),
                &future_probes,
            );
            rebuild[index] = future_probes.take_missing_name();
            direct_questions[index] = future_probes.take_questions();
        }
    }
    let mut discover_again = hydrated;
    while discover_again || !reexport_rustdocs.is_empty() {
        future_probes.add_supplemental_exports(dependencies, &reexport_rustdocs);
        for index in future_probes.extend_reachable(&rustdocs, &reexport_rustdocs) {
            rebuild[index] = true;
        }
        discover_again |= missing_exports.extend(future_probes.take_missing_exports());
        if !discover_again {
            break;
        }
        for owner in reexport_rustdocs {
            alias_documents.insert(owner.package_id, owner.document);
        }
        // Follow newly exposed references before replacing defining paths
        // with facade aliases. Reuse any already decoded owner documents.
        reexport_rustdocs = external_reexport_rustdocs(
            &rustdoc_inputs,
            &rustdocs,
            &external_reexports,
            &projected,
            &target,
            sandbox,
            demands,
            &missing_exports,
            &mut reexport_declines,
            &mut alias_documents,
        )?;
        discover_again = false;
    }
    drop(external_reexports);
    reexports.finish();
    if !reexport_rustdocs.is_empty() {
        let before = canonical_public_paths.clone();
        super::output_aliases::extend_public_aliases(
            &reexport_rustdocs,
            &mut canonical_public_paths,
        );
        for ((rebuild, old), new) in rebuild.iter_mut().zip(before).zip(&canonical_public_paths) {
            *rebuild |= old != *new;
        }
    }
    let exact_public_paths =
        super::reexports::versioned_render_aliases(&rustdocs, &reexport_rustdocs, &packages);
    future_probes.collect();
    for index in 0..rebuild.len() {
        if std::mem::take(&mut rebuild[index]) || !exact_public_paths.direct[index].is_empty() {
            projected[index] = project_direct_doc(
                &rustdocs[index],
                &canonical_public_paths[index],
                &exact_public_paths.direct[index],
                &future_probes,
            );
            direct_questions[index] = future_probes.take_questions();
        }
    }
    // The extra member passes transform the combined inventory. Keep a direct
    // seed for replay only when these documents can actually require a proof.
    let direct = rustdocs
        .iter()
        .map(|(_, document, _)| document)
        .chain(reexport_rustdocs.iter().map(|owner| &owner.document))
        .any(super::future_probes::contains_future_impls)
        .then(|| projected.clone());
    let owners = crate::compilation_progress::start(
        "reconciling projected owners and dependencies",
        root.display(),
    );
    let mut native_owner_aliases = project_native_members(
        &mut projected,
        &reexport_declines,
        &rustdocs,
        &canonical_public_paths,
        &declared_public_paths,
        &reexport_rustdocs,
        &exact_public_paths,
        &future_probes,
        &packages,
    );
    if future_probes.execute(direct_questions, &mut rebuild)? {
        projected = direct.expect("collected a concrete future from the projection documents");
        for (index, rebuild) in rebuild.into_iter().enumerate() {
            if rebuild {
                projected[index] = project_direct_doc(
                    &rustdocs[index],
                    &canonical_public_paths[index],
                    &exact_public_paths.direct[index],
                    &future_probes,
                );
            }
        }
        native_owner_aliases = project_native_members(
            &mut projected,
            &reexport_declines,
            &rustdocs,
            &canonical_public_paths,
            &declared_public_paths,
            &reexport_rustdocs,
            &exact_public_paths,
            &future_probes,
            &packages,
        );
    }
    for dependency in &mut projected {
        borrowed_graph::add_owners(&mut dependency.items);
    }
    let public_errors =
        super::dependency_owners::publicly_exported_error_paths(&projected, &public_type_exports);
    apply_namespace_overlays(&mut projected, &overlays)?;
    resolve_cross_dependency_boundary_conversions(&mut projected);
    let mut bound_dependencies = Vec::new();
    let versions = super::cargo_workspace::resolved_package_versions(workspace)?;
    normalize_projected_round(
        &mut projected,
        dependencies,
        &public_errors,
        &mut bound_dependencies,
        &versions,
        &packages,
        &exact_public_paths.roots,
        true,
    )?;
    // An impl signature can reference an external alias whose error shape was
    // unavailable until validation. Retry its exact trait contract using the
    // defining document's indexed aliases, never an alias-name heuristic.
    project_external_provided_trait_methods(
        &mut projected,
        &rustdocs,
        (&canonical_public_paths, &exact_public_paths.direct),
        false,
        Some(&future_probes),
        &packages,
    );
    super::deref::project_deref_receivers(&mut projected, &rustdocs, &oracle())?;
    normalize_projected_round(
        &mut projected,
        dependencies,
        &public_errors,
        &mut bound_dependencies,
        &versions,
        &packages,
        &exact_public_paths.roots,
        false,
    )?;
    owners.finish();
    let auto_trait_questions = projected
        .iter()
        .flat_map(|dependency| &dependency.items)
        .filter(|item| {
            let (ProjectedKind::ForeignType {
                generic_parameters, ..
            }
            | ProjectedKind::Enum {
                generic_parameters, ..
            }) = &item.kind
            else {
                return false;
            };
            // A generated Terrane owner name need not be valid Rust syntax.
            // A bare alias can use defaults, and closed specializations can
            // still carry the original declaration's parameter list.
            let Ok(ty) = syn::parse_str::<syn::Type>(&item.rust_path) else {
                return false;
            };
            if generic_parameters.is_empty() {
                return true;
            }
            if !item.rust_path.contains('<') {
                return generic_parameters.iter().all(|p| p.default.is_some());
            }
            let names = crate::rust_ir::parsed_type_parameter_names(ty);
            !generic_parameters.iter().any(|p| names.contains(&p.name))
        })
        .flat_map(|item| {
            ["core::marker::Send", "core::marker::Sync"]
                .into_iter()
                .map(|rust_bound| crate::rust_interop::BoundQuestion {
                    rust_type: item.rust_path.clone(),
                    rust_bound: rust_bound.to_owned(),
                    inferred_parameters: Vec::new(),
                })
        })
        .collect::<Vec<_>>();
    if !auto_trait_questions.is_empty() {
        let progress =
            crate::compilation_progress::start("proving Rust Send and Sync bounds", root.display());
        let report = oracle().prove_bounds(&auto_trait_questions)?;
        let answers: std::collections::HashMap<_, _> = report
            .evidence
            .iter()
            .map(|evidence| {
                (
                    (
                        evidence.question.rust_type.as_str(),
                        evidence.question.rust_bound.as_str(),
                    ),
                    evidence.answer == crate::rust_interop::ProbeAnswer::Yes,
                )
            })
            .collect();
        for item in projected
            .iter_mut()
            .flat_map(|dependency| &mut dependency.items)
        {
            if let ProjectedKind::ForeignType { send, sync, .. }
            | ProjectedKind::Enum { send, sync, .. } = &mut item.kind
            {
                let path = item.rust_path.as_str();
                if let Some(answer) = answers.get(&(path, "core::marker::Send")) {
                    *send = *answer;
                }
                if let Some(answer) = answers.get(&(path, "core::marker::Sync")) {
                    *sync = *answer;
                }
            }
        }
        progress.finish();
    }
    let impl_questions = projected
        .iter()
        .flat_map(|dependency| &dependency.items)
        .filter_map(|item| match &item.kind {
            ProjectedKind::Interface(interface) => {
                Some(projected_interface_impl_question(item, interface))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    if !impl_questions.is_empty() {
        let progress = crate::compilation_progress::start(
            "proving Rust interface implementations",
            root.display(),
        );
        let report = oracle().prove_impls(&impl_questions)?;
        decline_unproven_projected_interfaces(&mut projected, &report.evidence);
        progress.finish();
    }
    resolution_events.push(ResolutionEvent {
        source: ResolutionSource::LocalRustdoc,
        status: ResolutionStatus::Generated,
        reason: "no reusable exact artifact was available; generated with the pinned local rustdoc toolchain".to_owned(),
    });
    let finalization = crate::compilation_progress::start(
        "finalizing and caching Rust projection",
        root.display(),
    );
    decline_unnameable_bound_owners(
        &mut projected,
        dependencies,
        &bound_dependencies,
        packages.graph,
    );
    decline_functions_with_missing_generic_interfaces(&mut projected);
    borrowed_graph::resolve_optional_selectors(&mut projected, &rustdocs);
    for dependency in projected_bound_dependencies(
        &projected,
        dependencies,
        &bound_dependencies,
        packages.graph,
    ) {
        if !bound_dependencies
            .iter()
            .any(|existing| existing.name == dependency.name)
        {
            bound_dependencies.push(dependency);
        }
    }
    bound_dependencies.sort_by(|left, right| left.name.cmp(&right.name));
    let mut projection = Projection {
        native_owner_aliases,
        cache_identity: identity,
        dependency_snapshot: None,
        native_build_identity: binding_build_identity(&native_inputs, &bound_dependencies),
        checked_calls: super::checked_calls::Handoff::default(),
        interface_inventory: super::NativeInterfaceInventory::default(),
        content_hash: String::new(),
        source: ProjectionSource::Local,
        dependencies: projected,
        bound_dependencies,
        containment: sandbox,
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution {
            outcome: ResolutionOutcome::LocalRustdoc,
            events: resolution_events,
        },
        removed: Vec::new(),
    };
    super::owning_callbacks::canonicalize_parameters(&mut projection);
    // Recovery stages can append inventory after the round normalizers. Normalize
    // items, members, and declined diagnostics together before hashing/publication.
    for dependency in &mut projection.dependencies {
        super::data::normalize_projected_items(&mut dependency.items, &mut dependency.declined);
        for item in &mut dependency.items {
            super::conversions::add_from(item);
        }
        super::data::normalize_projected_inventory(&mut dependency.items);
    }
    debug_assert!(projection.inventories_are_sorted());
    write_workspace_with_bound_dependencies(
        root,
        workspace,
        dependencies,
        &projection.bound_dependencies,
    )?;
    #[cfg(test)]
    super::work::binding_production();
    projection.checked_calls = super::checked_calls::Handoff::produce(&projection);
    projection.interface_inventory = super::NativeInterfaceInventory::produce(&projection);
    projection.content_hash = projection_content_hash(&projection)?;
    let bytes = serde_json::to_vec_pretty(&projection).map_err(|error| ProjectionError {
        message: format!("cannot serialize dependency projection: {error}"),
    })?;
    // The workspace lock does not freeze external path packages. Do not
    // publish under the old key if their bytes changed while producing it.
    if shared.is_some() {
        let current = crate::cache_identity::local_rust_inputs_from_metadata(workspace, &metadata)
            .map_err(|message| ProjectionError { message })?;
        if current.identity != local_inputs.identity {
            return Err(ProjectionError {
                message: "Rust dependency inputs changed during projection; retry resolution"
                    .to_owned(),
            });
        }
    }
    write_cache_atomically(&cache_path, &[&bytes])?;
    remove_legacy_projection_cache(workspace)?;
    // Only local resolution has a complete Rustdoc live set. Exact and
    // published projections do not consume these documents.
    rustdoc_inputs.prune_cache()?;
    finalization.finish();
    let (prepared, publication) = if in_batch || shared.is_some() {
        let bytes = Rc::new(bytes);
        let prepared = in_batch
            .then(|| {
                let share_on_miss =
                    shared.is_some() || can_share_generated(&metadata, &local_inputs);
                PreparedProjection::new(&projection, Rc::clone(&bytes), share_on_miss)
            })
            .flatten();
        (prepared, shared.map(|entry| (entry, bytes)))
    } else {
        (None, None)
    };
    Ok(ResolvedDependencies {
        projection,
        local_inputs,
        metadata,
        native_inputs,
        prepared,
        publication,
    })
}
type ProjectionDocument<'a> = (
    &'a RustDependency,
    super::RustdocCrate,
    BTreeMap<Id, String>,
);

fn project_direct_doc(
    (dependency, document, public_paths): &ProjectionDocument<'_>,
    canonical_public_paths: &BTreeMap<String, String>,
    exact_public_paths: &BTreeMap<Id, String>,
    probes: &FutureProbes<'_>,
) -> ProjectedDependency {
    project_rustdoc(
        dependency,
        document,
        public_paths,
        canonical_public_paths,
        exact_public_paths,
        true,
        Some(probes),
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "reconciles documents with their public bindings"
)]
fn project_native_members(
    projected: &mut [ProjectedDependency],
    reexport_declines: &[Vec<DeclinedItem>],
    rustdocs: &[ProjectionDocument<'_>],
    canonical_public_paths: &[BTreeMap<String, String>],
    declared_public_paths: &BTreeMap<String, String>,
    reexport_rustdocs: &[super::ReexportRustdoc],
    exact_public_paths: &super::reexports::ExactRenderPaths,
    future_probes: &FutureProbes<'_>,
    packages: &super::package_identities::Packages<'_>,
) -> BTreeMap<String, String> {
    for (dependency, declines) in projected.iter_mut().zip(reexport_declines) {
        dependency.declined.extend_from_slice(declines);
        normalize_projected_items(&mut dependency.items, &mut dependency.declined);
    }
    for (reexport, exact_fragments) in reexport_rustdocs.iter().zip(&exact_public_paths.fragments) {
        for (provider, exact_fragment) in reexport.providers.iter().zip(exact_fragments) {
            let index = provider.dependency_index;
            for (facade_path, canonical_path) in &provider.rust_path_aliases {
                rewrite_projected_owner_root(
                    std::slice::from_mut(&mut projected[index]),
                    facade_path,
                    canonical_path,
                );
            }
            if provider.public_paths.is_empty() {
                continue;
            }
            let fragment_public_paths =
                provider_fragment_public_paths(&canonical_public_paths[index], provider);
            let mut fragment = project_rustdoc(
                rustdocs[index].0,
                &reexport.document,
                &provider.public_paths,
                &fragment_public_paths,
                exact_fragment,
                false,
                Some(future_probes),
            );
            for (facade_path, canonical_path) in &provider.rust_path_aliases {
                rewrite_projected_owner_root(
                    std::slice::from_mut(&mut fragment),
                    facade_path,
                    canonical_path,
                );
            }
            let dependency = &mut projected[index];
            dependency.items.append(&mut fragment.items);
            dependency.declined.append(&mut fragment.declined);
            normalize_projected_items(&mut dependency.items, &mut dependency.declined);
        }
    }
    let native_owner_aliases = foreign_impls::project_foreign_owner_impls(
        projected,
        rustdocs,
        canonical_public_paths,
        &exact_public_paths.direct,
        reexport_rustdocs,
        future_probes,
        packages,
    );
    project_external_provided_trait_methods(
        projected,
        rustdocs,
        (canonical_public_paths, &exact_public_paths.direct),
        true,
        Some(future_probes),
        packages,
    );
    aliases::project_closed_alias_members(
        projected,
        rustdocs,
        reexport_rustdocs,
        declared_public_paths,
        exact_public_paths,
        Some(future_probes),
    );
    native_owner_aliases
}

#[expect(
    clippy::too_many_arguments,
    reason = "normalization combines projection and resolved Cargo graph context"
)]
fn normalize_projected_round(
    projected: &mut [ProjectedDependency],
    dependencies: &[RustDependency],
    public_errors: &BTreeSet<String>,
    bound_dependencies: &mut Vec<super::ProjectedBoundDependency>,
    versions: &BTreeMap<String, BTreeSet<String>>,
    packages: &super::package_identities::Packages<'_>,
    exact_roots: &BTreeSet<String>,
    initial_round: bool,
) -> Result<(), ProjectionError> {
    let mut owner_roots = BTreeMap::new();
    for dependency in dependencies {
        let root = packages
            .direct(&dependency.name)
            .and_then(|identity| packages.library_name(identity))
            .ok_or_else(|| ProjectionError {
                message: format!(
                    "dependency `{}` has no resolved Cargo library target",
                    dependency.name
                ),
            })?;
        let alias = dependency.name.replace('-', "_");
        if !exact_roots.contains(root) {
            rewrite_projected_owner_root(projected, root, &alias);
            owner_roots.insert(alias, root.to_owned());
        }
    }
    // Preserve already-known private root identity before reconciling methods
    // attached in later rounds. A private name is not itself export evidence.
    for dependency in bound_dependencies.iter() {
        let root = super::dependency_owners::bound_library_root(packages.graph, dependency)?;
        if !exact_roots.contains(root) {
            rewrite_projected_owner_root(projected, root, &dependency.name);
            owner_roots.insert(dependency.name.clone(), root.to_owned());
        }
    }
    // Reconcile complete public error identities before reachability can reject
    // an opaque error owner or bind it as an unnecessary private dependency.
    canonicalize_projected_type_names(projected, public_errors, &owner_roots);
    if initial_round {
        *bound_dependencies = recursive_owner_dependencies(projected, dependencies, packages.graph);
    }
    for dependency in bound_dependencies.iter() {
        let root = super::dependency_owners::bound_library_root(packages.graph, dependency)?;
        if !exact_roots.contains(root) {
            rewrite_projected_owner_root(projected, root, &dependency.name);
        }
    }
    enforce_transitive_reachability(
        projected,
        dependencies,
        bound_dependencies,
        exact_roots,
        versions,
        false,
    )?;
    bound_dependencies.sort_by(|left, right| left.name.cmp(&right.name));
    if initial_round {
        enforce_transitive_reachability(
            projected,
            dependencies,
            bound_dependencies,
            exact_roots,
            versions,
            true,
        )?;
    }
    decline_unrepresentable_error_types(projected);
    Ok(())
}

fn decline_unproven_projected_interfaces(
    projected: &mut [ProjectedDependency],
    evidence: &[crate::rust_interop::ImplProbeEvidence],
) {
    for evidence in evidence
        .iter()
        .filter(|evidence| evidence.answer != crate::rust_interop::ProbeAnswer::Yes)
    {
        for dependency in &mut *projected {
            let Some(index) = dependency
                .items
                .iter()
                .position(|item| item.rust_path == evidence.question.label)
            else {
                continue;
            };
            let item = dependency.items.remove(index);
            dependency.declined.push(DeclinedItem {
                rust_path: item.rust_path,
                reason:
                    "trait implementation signature is not representable against the resolved dependency"
                        .to_owned(),
            });
            break;
        }
    }
}
fn decline_functions_with_missing_generic_interfaces(projected: &mut [ProjectedDependency]) {
    let projected_interfaces = projected
        .iter()
        .flat_map(|dependency| &dependency.items)
        .filter(|item| matches!(item.kind, ProjectedKind::Interface(_)))
        .map(|item| item.rust_path.clone())
        .collect::<BTreeSet<_>>();
    for dependency in projected {
        let mut retained = Vec::with_capacity(dependency.items.len());
        for item in std::mem::take(&mut dependency.items) {
            let declined_bound = match &item.kind {
                ProjectedKind::Function(function) => function
                    .parameters
                    .iter()
                    .filter_map(|parameter| parameter.generic_interface.as_ref())
                    .find(|bound| !projected_interfaces.contains(*bound))
                    .cloned(),
                _ => None,
            };
            if let Some(bound) = declined_bound {
                dependency.declined.push(DeclinedItem {
                    rust_path: item.rust_path,
                    reason: format!("generic input references declined interface `{bound}`"),
                });
            } else {
                retained.push(item);
            }
        }
        dependency.items = retained;
    }
}
#[cfg(test)]
mod tests;
