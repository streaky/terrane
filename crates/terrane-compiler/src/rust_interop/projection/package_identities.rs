//! Cargo package identities for document-local Rustdoc crate references.
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rustdoc_types::ExternalCrate;
use terrane_rust_analysis::cargo_graph::{Graph, MetadataPackage};

use super::{ProjectionError, RustdocCrate};

const ARTIFACTS: &str = "target/rustdoc-57/package-artifacts.json";

pub(super) fn read_artifacts(
    workspace: &Path,
) -> Result<BTreeMap<PathBuf, String>, ProjectionError> {
    match std::fs::read(workspace.join(ARTIFACTS)) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(ProjectionError {
            message: format!("cannot read Rustdoc package provenance: {error}"),
        }),
    }
}

pub(super) fn record_artifacts(workspace: &Path, stdout: &[u8]) -> Result<(), ProjectionError> {
    #[derive(serde::Deserialize)]
    struct Artifact {
        reason: String,
        package_id: String,
        filenames: Vec<PathBuf>,
    }

    let mut artifacts = read_artifacts(workspace)?;
    for line in stdout.split(|byte| *byte == b'\n') {
        let Ok(message) = serde_json::from_slice::<Artifact>(line) else {
            continue;
        };
        if message.reason != "compiler-artifact" {
            continue;
        }
        for file in message.filenames {
            artifacts.insert(file, message.package_id.clone());
        }
    }
    let bytes = serde_json::to_vec(&artifacts).map_err(|error| ProjectionError {
        message: format!("cannot encode Rustdoc package provenance: {error}"),
    })?;
    super::write_cache_atomically(&workspace.join(ARTIFACTS), &[&bytes])
}

pub(super) struct Packages<'a> {
    pub(super) graph: &'a Graph<'a>,
    artifacts: BTreeMap<PathBuf, String>,
    reachable: RefCell<BTreeMap<&'a str, BTreeSet<&'a str>>>,
}

impl<'a> Packages<'a> {
    pub(super) fn new(graph: &'a Graph<'a>, artifacts: BTreeMap<PathBuf, String>) -> Self {
        Self {
            graph,
            artifacts,
            reachable: RefCell::new(BTreeMap::new()),
        }
    }

    pub(super) fn package(&self, identity: &str) -> Option<&'a MetadataPackage> {
        self.graph.packages.get(identity).copied()
    }

    pub(super) fn direct(&self, name: &str) -> Option<&'a str> {
        let direct = &self.graph.nodes.get(self.graph.root?)?.deps;
        let mut named = direct.iter().filter(|edge| {
            edge.name.bytes().eq(name
                .bytes()
                .map(|byte| if byte == b'-' { b'_' } else { byte }))
        });
        if let Some(edge) = named.next() {
            return named.next().is_none().then_some(&edge.pkg);
        }
        // An unrenamed dependency with an explicit [lib] name has that target
        // name on its Cargo edge. Only a unique direct package may fill the gap.
        let mut by_package = direct
            .iter()
            .filter(|edge| self.package(&edge.pkg).is_some_and(|p| p.name == name));
        let edge = by_package.next()?;
        by_package.next().is_none().then_some(&edge.pkg)
    }

    pub(super) fn library_name(&self, identity: &str) -> Option<&'a str> {
        self.package(identity)?.library_name()
    }

    pub(super) fn colliding_library_roots<'name>(
        &self,
        direct_names: impl IntoIterator<Item = &'name str>,
    ) -> BTreeSet<String> {
        let mut libraries = BTreeMap::new();
        let mut collisions = BTreeSet::new();
        for (&id, package) in &self.graph.packages {
            if let Some(library) = package.library_name()
                && libraries
                    .insert(library, id)
                    .is_some_and(|other| other != id)
            {
                collisions.insert(library.to_owned());
            }
        }
        for name in direct_names {
            let alias = name.replace('-', "_");
            if let Some(&owner) = libraries.get(alias.as_str())
                && self.direct(name) != Some(owner)
            {
                collisions.insert(alias);
            }
        }
        collisions
    }

    pub(super) fn document(&self, document: &RustdocCrate) -> Option<&'a str> {
        let name = super::output_aliases::document_name(document)?;
        if matches!(name, "std" | "core" | "alloc") {
            return Some(match name {
                "std" => "std",
                "core" => "core",
                _ => "alloc",
            });
        }
        let version = document.crate_version.as_deref()?;
        let mut matches =
            self.graph.packages.values().filter(|package| {
                package.version == version && package.library_name() == Some(name)
            });
        let package = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        Some(&package.id)
    }

    pub(super) fn artifact(&self, external: &ExternalCrate) -> Option<&'a str> {
        let identity = self.artifacts.get(&external.path)?;
        Some(&self.package(identity)?.id)
    }

    pub(super) fn external(&self, referring: &str, external: &ExternalCrate) -> Option<&'a str> {
        match external.name.as_str() {
            "std" => return Some("std"),
            "core" => return Some("core"),
            "alloc" => return Some("alloc"),
            _ => {}
        }
        let referring = self.package(referring)?.id.as_str();
        let mut closures = self.reachable.borrow_mut();
        let reachable = closures
            .entry(referring)
            .or_insert_with(|| self.graph.closure(referring));
        // A renamed extern can have the same library name as another version.
        // Cargo's emitted artifact path disambiguates that exact dependency edge.
        if let Some(identity) = self.artifact(external) {
            return reachable.contains(identity).then_some(identity);
        }
        let mut candidates = reachable
            .iter()
            .copied()
            .filter(|identity| self.library_name(identity) == Some(external.name.as_str()));
        let identity = candidates.next()?;
        if candidates.next().is_some() {
            return None;
        }
        Some(identity)
    }

    pub(super) fn reference(
        &self,
        document: &RustdocCrate,
        package: &str,
        crate_id: u32,
    ) -> Option<&'a str> {
        if crate_id == 0 {
            match package {
                "std" => Some("std"),
                "core" => Some("core"),
                "alloc" => Some("alloc"),
                _ => Some(&self.package(package)?.id),
            }
        } else {
            self.external(package, document.external_crates.get(&crate_id)?)
        }
    }

    pub(super) fn root_external(&self, document: &RustdocCrate, package: &str) -> ExternalCrate {
        ExternalCrate {
            name: super::output_aliases::document_name(document)
                .unwrap_or_default()
                .to_owned(),
            html_root_url: None,
            path: self
                .artifacts
                .iter()
                .find(|(_, identity)| identity.as_str() == package)
                .map_or_default(|(path, _)| path.clone()),
        }
    }
}
