use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{Id, ItemEnum, ItemKind, ItemSummary};
use terrane_ir_interop::traits::local_trait_for_foreign_owner;

use super::package_identities::Packages;
use super::{
    DeclinedItem, ProjectedDependency, ProjectedItem, ProjectedKind, ProjectedTraitOperation,
    ProjectedType, ReexportRustdoc, RustDependency, RustdocCrate, SourceConstantCache,
    canonicalize_rust_path, extern_rust_path, merge_projected_trait_operations,
    owner_trait_namespace, prefer_alias, project_methods, project_type, trait_fallback_namespace,
    trait_operation_docs,
};

// Different resolved versions or sources can share a library name and item path.
#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct NativeOwner<'a> {
    package: &'a str,
    item: String,
}

impl<'a> NativeOwner<'a> {
    fn new(package: &'a str, summary: &ItemSummary) -> Self {
        Self {
            package,
            item: canonicalize_rust_path(&summary.path.join("::")),
        }
    }
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum BindingRank {
    Inferred,
    Exported,
    DirectDefinition,
}

#[derive(Default)]
struct NativeBindings<'a>(BTreeMap<String, Option<(NativeOwner<'a>, BindingRank)>>);

impl<'a> NativeBindings<'a> {
    fn insert(&mut self, path: String, owner: NativeOwner<'a>, rank: BindingRank) {
        self.0
            .entry(path)
            .and_modify(|binding| {
                if let Some((previous, previous_rank)) = binding {
                    if *previous == owner {
                        *previous_rank = (*previous_rank).max(rank);
                    } else {
                        *binding = None;
                    }
                }
            })
            .or_insert_with(|| Some((owner, rank)));
    }

    fn owner(&self, path: &str) -> Option<&NativeOwner<'a>> {
        self.0.get(path)?.as_ref().map(|(owner, _)| owner)
    }

    fn aliases(&self) -> BTreeMap<String, String> {
        let mut preferred = BTreeMap::<_, (String, BindingRank)>::new();
        for (path, binding) in &self.0 {
            let Some((owner, rank)) = binding else {
                continue;
            };
            preferred
                .entry(owner)
                .and_modify(|(current, current_rank)| match rank.cmp(current_rank) {
                    std::cmp::Ordering::Greater => {
                        current.clone_from(path);
                        *current_rank = *rank;
                    }
                    std::cmp::Ordering::Equal => prefer_alias(current, path),
                    std::cmp::Ordering::Less => {}
                })
                .or_insert_with(|| (path.clone(), *rank));
        }
        self.0
            .iter()
            .filter_map(|(path, binding)| {
                let (owner, _) = binding.as_ref()?;
                Some((path.clone(), preferred[owner].0.clone()))
            })
            .collect()
    }
}

fn native_bindings<'a, 'package: 'a>(
    rustdocs: &[(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
    reexports: &'a [ReexportRustdoc],
    packages: &Packages<'package>,
) -> NativeBindings<'a> {
    let mut bindings = NativeBindings::default();
    for (dependency, document, public_paths) in rustdocs {
        let Some(package) = packages.direct(&dependency.name) else {
            continue;
        };
        for (id, public_path) in public_paths {
            let Some(summary) = document.paths.get(id).filter(|s| is_owner(s.kind)) else {
                continue;
            };
            let Some(package) = packages.reference(document, package, summary.crate_id) else {
                continue;
            };
            let owner = NativeOwner::new(package, summary);
            let path = binding_path(dependency, &owner, public_path);
            let rank = if summary.crate_id == 0 {
                BindingRank::DirectDefinition
            } else {
                BindingRank::Exported
            };
            bindings.insert(path, owner, rank);
        }
    }
    for reexport in reexports {
        for provider in &reexport.providers {
            let dependency = rustdocs[provider.dependency_index].0;
            for (id, public_path) in &provider.public_paths {
                let Some(summary) = reexport
                    .document
                    .paths
                    .get(id)
                    .filter(|s| s.crate_id == 0 && is_owner(s.kind))
                else {
                    continue;
                };
                let owner = NativeOwner::new(&reexport.package_id, summary);
                // The supplemental document proves identity even when direct
                // Rustdoc omitted the macro-generated declaration entirely.
                let path = binding_path(dependency, &owner, public_path);
                if let Some(physical) = provider.rust_path_aliases.get(&path) {
                    bindings.insert(physical.clone(), owner, BindingRank::Inferred);
                } else {
                    bindings.insert(path, owner, BindingRank::Exported);
                }
            }
        }
    }
    bindings
}

fn is_owner(kind: ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Struct | ItemKind::Enum | ItemKind::TypeAlias | ItemKind::Trait
    )
}

fn binding_path(dependency: &RustDependency, owner: &NativeOwner<'_>, public: &str) -> String {
    if matches!(owner.package, "alloc" | "core") {
        owner.item.clone()
    } else {
        extern_rust_path(dependency, public)
    }
}

// A trait's defining crate can implement it for a nominal owner from another crate.
// Those impls are absent from the owner's Rustdoc impl list.
#[expect(
    clippy::too_many_lines,
    reason = "cross-document impl discovery collects owner operations before resolving collisions"
)]
pub(super) fn project_foreign_owner_impls(
    projected: &mut [ProjectedDependency],
    rustdocs: &[(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
    canonical_public_paths: &[BTreeMap<String, String>],
    exact_public_paths: &[BTreeMap<Id, String>],
    reexports: &[ReexportRustdoc],
    future_probes: &super::future_probes::FutureProbes<'_>,
    packages: &Packages<'_>,
) -> BTreeMap<String, String> {
    let mut additions: Vec<Vec<ProjectedTraitOperation>> =
        (0..projected.len()).map(|_| Vec::new()).collect();
    let mut declined: Vec<Vec<DeclinedItem>> = (0..projected.len()).map(|_| Vec::new()).collect();
    let mut scoped_owner_keys: Vec<BTreeSet<String>> =
        (0..projected.len()).map(|_| BTreeSet::new()).collect();
    let mut scoped_owner_items: Vec<Vec<ProjectedItem>> =
        (0..projected.len()).map(|_| Vec::new()).collect();
    let mut seen = BTreeSet::new();
    let bindings = native_bindings(rustdocs, reexports, packages);
    let mut owners = BTreeMap::<_, Vec<(usize, usize)>>::new();
    for (dependency_index, dependency) in projected.iter().enumerate() {
        for (item_index, item) in dependency.items.iter().enumerate() {
            if matches!(
                item.kind,
                ProjectedKind::ForeignType { .. } | ProjectedKind::Enum { .. }
            ) {
                let Some(constructor) = crate::rust_ir::rust_type_constructor(&item.rust_path)
                else {
                    continue;
                };
                if let Some(owner) = bindings.owner(&constructor) {
                    owners
                        .entry(owner)
                        .or_default()
                        .push((dependency_index, item_index));
                }
            }
        }
    }
    for (document_index, (dependency, document, public_paths)) in rustdocs.iter().enumerate() {
        let Some(package) = packages.direct(&dependency.name) else {
            continue;
        };
        let aliases = &canonical_public_paths[document_index];
        let paths = std::cell::OnceCell::new();
        let future_proofs = future_probes.document(document, Some(dependency));
        let mut implementations = document
            .index
            .iter()
            .filter_map(|(id, item)| {
                let (implementation, owner) =
                    local_trait_for_foreign_owner(item, &document.paths, 0)?;
                Some((id, implementation, owner))
            })
            .collect::<Vec<_>>();
        implementations.sort_by_key(|(id, _, _)| id.0);
        let mut source_constants = SourceConstantCache::default();
        for (id, implementation, summary) in implementations {
            let Some(owner_package) = packages.reference(document, package, summary.crate_id)
            else {
                continue;
            };
            let identity = NativeOwner::new(owner_package, summary);
            let Some(matches) = owners.get(&identity) else {
                // An owner outside the projected nominal inventory is not a candidate.
                continue;
            };
            let paths = paths.get_or_init(|| {
                let mut paths =
                    super::rustdoc_support::facade_projection_paths(&document.paths, aliases);
                super::rustdoc_support::rewrite_exact_projection_paths(
                    &mut paths,
                    &exact_public_paths[document_index],
                );
                paths
            });
            let owner = project_type(
                &implementation.for_,
                &document.index,
                paths,
                &BTreeMap::new(),
            )
            .and_then(|owner| {
                if matches!(owner, ProjectedType::Foreign { .. }) {
                    Ok(owner)
                } else {
                    Err("owner has no nominal native representation".to_owned())
                }
            });
            let owner = match owner {
                Ok(owner) => owner,
                Err(reason) => {
                    decline_owner_implementation(
                        &mut declined,
                        projected,
                        matches,
                        implementation,
                        document,
                        &reason,
                    );
                    continue;
                }
            };
            for &(owner_index, item_index) in matches {
                let owner_item = &projected[owner_index].items[item_index];
                let _candidate =
                    future_probes.candidate(&owner_item.namespace, &owner_item.name, true);
                let mut owner = owner.clone();
                if let ProjectedType::Foreign {
                    name,
                    rust_path,
                    base_rust_path,
                    ..
                } = &mut owner
                {
                    name.clone_from(&owner_item.name);
                    rust_path.clone_from(&owner_item.rust_path);
                    *base_rust_path = crate::rust_ir::rust_type_constructor(&owner_item.rust_path)
                        .unwrap_or_else(|| owner_item.rust_path.clone());
                }
                let generics = BTreeMap::from([("Self".to_owned(), owner)]);
                let (_, methods, _, failures) = project_methods(
                    dependency,
                    &[*id],
                    &document.index,
                    paths,
                    public_paths,
                    &owner_item.rust_path,
                    &generics,
                    false,
                    &mut source_constants,
                    &mut scoped_owner_keys[document_index],
                    &mut scoped_owner_items[document_index],
                    future_proofs.as_ref(),
                );
                let namespace = owner_trait_namespace(&owner_item.namespace, &owner_item.name);
                for (trait_path, _, _, docs, mut method) in methods {
                    let trait_path = extern_rust_path(dependency, &trait_path);
                    let native_path = format!(
                        "<{} as {trait_path}>::{}",
                        owner_item.rust_path, method.name
                    );
                    if !seen.insert((owner_index, namespace.clone(), native_path.clone())) {
                        continue;
                    }
                    method.native_path = Some(native_path.clone());
                    additions[owner_index].push(ProjectedTraitOperation {
                        fallback_namespace: trait_fallback_namespace(&namespace, &trait_path),
                        item: ProjectedItem {
                            namespace: namespace.clone(),
                            name: method.name.clone(),
                            rust_path: native_path.clone(),
                            docs: Some(trait_operation_docs(&native_path, docs.as_deref())),
                            kind: ProjectedKind::Function(method),
                        },
                    });
                }
                // Keep failure inventory on the owner where a source demand resolves.
                for (name, reason) in failures {
                    declined[owner_index].push(DeclinedItem {
                        rust_path: format!("{}::{name}", owner_item.rust_path),
                        reason,
                    });
                }
            }
        }
    }
    for (dependency, owners) in projected.iter_mut().zip(scoped_owner_items) {
        dependency.items.extend(owners);
    }
    for ((dependency, operations), failures) in projected.iter_mut().zip(additions).zip(declined) {
        dependency.declined.extend(failures);
        merge_projected_trait_operations(
            &mut dependency.items,
            &mut dependency.declined,
            operations,
        );
    }
    bindings.aliases()
}

fn decline_owner_implementation(
    declined: &mut [Vec<DeclinedItem>],
    projected: &[ProjectedDependency],
    owners: &[(usize, usize)],
    implementation: &rustdoc_types::Impl,
    document: &RustdocCrate,
    reason: &str,
) {
    for &(dependency_index, item_index) in owners {
        let owner = &projected[dependency_index].items[item_index];
        for method in implementation
            .items
            .iter()
            .filter_map(|id| document.index.get(id))
        {
            if matches!(method.inner, ItemEnum::Function(_))
                && let Some(name) = &method.name
            {
                declined[dependency_index].push(DeclinedItem {
                    rust_path: format!("{}::{name}", owner.rust_path),
                    reason: format!("foreign trait implementation owner: {reason}"),
                });
            }
        }
    }
}
