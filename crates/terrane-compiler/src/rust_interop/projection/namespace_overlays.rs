//! Owns namespace overlay metadata parsing and projected namespace relocation.
use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use terrane_rust_analysis::cargo_graph::MetadataPackage;

use super::package_identities::Packages;
use super::{ProjectedDependency, ProjectionError, RustDependency};
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct NamespaceOverlayMetadata {
    module: String,
    target_package: String,
    feature: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct NamespaceOverlay {
    pub(super) provider_name: String,
    pub(super) provider_package: String,
    pub(super) source_namespace: String,
    pub(super) target_namespace: String,
}
pub(super) fn namespace_overlays_from_metadata(
    packages: &Packages<'_>,
    dependencies: &[RustDependency],
) -> Result<Vec<NamespaceOverlay>, ProjectionError> {
    let graph = packages.graph;
    let root = graph.root.ok_or_else(|| ProjectionError {
        message: "Cargo dependency metadata has no resolved root package".to_owned(),
    })?;
    if !graph.nodes.contains_key(root) {
        return Err(ProjectionError {
            message: "Cargo dependency metadata has no direct dependency graph".to_owned(),
        });
    }
    let mut overlays = Vec::new();
    for provider in dependencies {
        let package_id = packages.direct(&provider.name).ok_or_else(|| ProjectionError {
            message: format!(
                "Cargo dependency metadata has no unambiguous resolved package for direct dependency `{}`",
                provider.name
            ),
        })?;
        let package = packages.package(package_id).ok_or_else(|| ProjectionError {
            message: format!(
                "Cargo dependency metadata is missing package `{package_id}` for direct dependency `{}`",
                provider.name
            ),
        })?;
        if package.name != provider.package {
            return Err(ProjectionError {
                message: format!(
                    "Cargo dependency metadata resolved `{}` to unexpected package `{}`",
                    provider.name, package.name
                ),
            });
        }
        let node = graph.nodes.get(package_id).ok_or_else(|| ProjectionError {
            message: format!(
                "Cargo dependency metadata has no resolved feature set for direct dependency `{}`",
                provider.name
            ),
        })?;
        overlays.extend(package_namespace_overlays(
            package,
            provider,
            dependencies,
            &node.features,
        )?);
    }
    overlays.sort_by(|left, right| {
        (&left.provider_name, &left.source_namespace)
            .cmp(&(&right.provider_name, &right.source_namespace))
    });
    for pair in overlays.windows(2) {
        if pair[0].provider_name == pair[1].provider_name
            && (pair[0].source_namespace == pair[1].source_namespace
                || pair[1]
                    .source_namespace
                    .starts_with(&format!("{}/", pair[0].source_namespace)))
        {
            return Err(ProjectionError {
                message: format!(
                    "Rust dependency `{}` has overlapping namespace overlays `{}` and `{}`",
                    pair[0].provider_name, pair[0].source_namespace, pair[1].source_namespace
                ),
            });
        }
    }
    Ok(overlays)
}

fn package_namespace_overlays(
    package: &MetadataPackage,
    provider: &RustDependency,
    dependencies: &[RustDependency],
    enabled_features: &[String],
) -> Result<Vec<NamespaceOverlay>, ProjectionError> {
    let Some(declarations) = package
        .metadata
        .pointer("/terrane/namespace-overlays")
        .filter(|value| !value.is_null())
    else {
        return Ok(Vec::new());
    };
    let declarations =
        Vec::<NamespaceOverlayMetadata>::deserialize(declarations).map_err(
            |error| ProjectionError {
                message: format!(
                    "Rust dependency `{}` has invalid `package.metadata.terrane.namespace-overlays`: {error}",
                    provider.name
                ),
            },
        )?;
    let mut overlays = Vec::new();
    for declaration in declarations {
        if !enabled_features.contains(&declaration.feature) {
            continue;
        }
        let source_module =
            overlay_module_namespace(&declaration.module).ok_or_else(|| ProjectionError {
                message: format!(
                    "Rust dependency `{}` namespace overlay module `{}` is not a Rust module path",
                    provider.name, declaration.module
                ),
            })?;
        let mut targets = dependencies
            .iter()
            .filter(|dependency| dependency.package == declaration.target_package);
        let target = targets.next().ok_or_else(|| ProjectionError {
            message: format!(
                "Rust dependency `{}` namespace overlay targets undeclared package `{}`",
                provider.name, declaration.target_package
            ),
        })?;
        if targets.next().is_some() {
            return Err(ProjectionError {
                message: format!(
                    "Rust dependency `{}` namespace overlay target package `{}` has multiple direct aliases",
                    provider.name, declaration.target_package
                ),
            });
        }
        if provider.name == target.name {
            return Err(ProjectionError {
                message: format!(
                    "Rust dependency `{}` namespace overlay cannot target itself",
                    provider.name
                ),
            });
        }
        overlays.push(NamespaceOverlay {
            provider_name: provider.name.clone(),
            provider_package: provider.package.clone(),
            source_namespace: format!(
                "/deps/{}/{}",
                provider.name.replace('_', "-"),
                source_module
            ),
            target_namespace: format!("/deps/{}", target.name.replace('_', "-")),
        });
    }
    Ok(overlays)
}

fn overlay_module_namespace(module: &str) -> Option<String> {
    let segments = module.split("::").collect::<Vec<_>>();
    if segments.is_empty()
        || segments.iter().any(|segment| {
            segment.is_empty()
                || !segment.bytes().enumerate().all(|(index, byte)| {
                    byte == b'_'
                        || byte.is_ascii_alphanumeric() && (index > 0 || !byte.is_ascii_digit())
                })
        })
    {
        return None;
    }
    Some(
        segments
            .into_iter()
            .map(|segment| segment.replace('_', "-"))
            .collect::<Vec<_>>()
            .join("/"),
    )
}

pub(super) fn apply_namespace_overlays(
    projected: &mut [ProjectedDependency],
    overlays: &[NamespaceOverlay],
) -> Result<(), ProjectionError> {
    let mut matched = vec![0_usize; overlays.len()];
    let mut moved = BTreeSet::new();
    for (dependency_index, dependency) in projected.iter_mut().enumerate() {
        for (item_index, item) in dependency.items.iter_mut().enumerate() {
            for (index, overlay) in overlays.iter().enumerate().filter(|(_, overlay)| {
                dependency.name == overlay.provider_name
                    && dependency.package == overlay.provider_package
            }) {
                let suffix = item
                    .namespace
                    .strip_prefix(&overlay.source_namespace)
                    .filter(|suffix| suffix.is_empty() || suffix.starts_with('/'));
                if let Some(suffix) = suffix {
                    item.namespace = format!("{}{suffix}", overlay.target_namespace);
                    matched[index] += 1;
                    moved.insert((dependency_index, item_index));
                    break;
                }
            }
        }
    }
    if let Some((_, overlay)) = matched.iter().zip(overlays).find(|(count, _)| **count == 0) {
        return Err(ProjectionError {
            message: format!(
                "Rust dependency `{}` namespace overlay source `{}` contains no projectable items",
                overlay.provider_name, overlay.source_namespace
            ),
        });
    }
    let mut names = BTreeMap::<(&str, &str), (&str, bool)>::new();
    for (dependency_index, dependency) in projected.iter().enumerate() {
        for (item_index, item) in dependency.items.iter().enumerate() {
            let current_moved = moved.contains(&(dependency_index, item_index));
            if let Some((previous, previous_moved)) = names.insert(
                (item.namespace.as_str(), item.name.as_str()),
                (item.rust_path.as_str(), current_moved),
            ) && (previous_moved || current_moved)
            {
                return Err(ProjectionError {
                    message: format!(
                        "dependency namespace overlay collides on `{}::{}` between `{previous}` and `{}`",
                        item.namespace, item.name, item.rust_path
                    ),
                });
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests;
