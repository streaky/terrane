//! Placement only. Cargo owns the directory and validates each actual host/target
//! unit. Neither the roster nor a matching unit is a successful compilation.
mod mixed;

pub(crate) use mixed::{Mixed, independent};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use terrane_rust_analysis::CargoBuild;
use terrane_rust_analysis::cargo_graph::{Graph, Metadata};

use super::{Access, Entry, Kind};
use crate::cache_io::HashWriter;

// Limit both the search and the amount of unrelated history a warm lane can
// retain. Saturation, contention or incomplete evidence uses ordinary exact lanes.
const LANES: u8 = 8;
const MAX_PACKAGES: usize = 256;
const MAX_GRAPHS: usize = 16;

type Packages = BTreeMap<String, String>;

#[derive(Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
pub(crate) enum Placement {
    #[default]
    Exact,
    Registry {
        configuration: [u8; 32],
        platform: String,
        packages: Packages,
    },
    Mixed(Mixed),
}

/// Index frozen checksums by Cargo's *opaque* metadata IDs. A package name
/// alone cannot identify the selected version or registry.
pub(crate) fn checksums<'a>(graph: &Graph<'a>, lock: &str) -> Option<BTreeMap<&'a str, String>> {
    let lock: terrane_rust_analysis::cargo_graph::CargoLock = toml::from_str(lock).ok()?;
    let ids: BTreeMap<_, _> = graph
        .packages
        .values()
        .filter_map(|p| {
            Some((
                (p.name.as_str(), p.version.as_str(), p.source.as_deref()?),
                p.id.as_str(),
            ))
        })
        .collect();
    let mut result = BTreeMap::new();
    for p in lock.package {
        let (Some(source), Some(checksum)) = (p.source, p.checksum) else {
            continue;
        };
        let Some(&id) = ids.get(&(p.name.as_str(), p.version.as_str(), source.as_str())) else {
            continue;
        };
        if checksum.len() != 64
            || !checksum.bytes().all(|b| b.is_ascii_hexdigit())
            || result.insert(id, checksum).is_some()
        {
            return None;
        }
    }
    Some(result)
}

impl Placement {
    /// Only called for a portable generated workspace. Unlike exact projection
    /// sharing this additionally excludes *all* mutable dependency sources.
    pub(crate) fn registry(
        metadata: &Metadata,
        lock: &str,
        configuration: &[u8],
        target: &str,
        rustc: &str,
    ) -> Option<Self> {
        let graph = metadata.graph();
        let root = graph.root?;
        if graph.nodes.len() <= 1 || graph.nodes.len() > MAX_PACKAGES + 1 {
            return None;
        }
        let checksums = checksums(&graph, lock)?;
        let mut packages = Packages::new();
        for (&id, node) in &graph.nodes {
            if id == root {
                continue;
            }
            let package = graph.packages.get(id)?;
            if !package.is_registry_archive() {
                return None;
            }
            // The complete set must agree on every common node, including
            // transitive resolution, not just on names or direct requirements.
            let mut hash = HashWriter::new();
            hash.part(checksums.get(id)?.as_bytes());
            hash.part(package.manifest_path.as_os_str().as_encoded_bytes());
            serde_json::to_writer(&mut hash, node).ok()?;
            packages.insert(id.to_owned(), hash.finish_hex());
        }
        let mut platform = HashWriter::new();
        platform.part(target.as_bytes());
        platform.part(rustc.as_bytes());
        Some(Self::Registry {
            configuration: Sha256::digest(configuration).into(),
            platform: platform.finish_hex(),
            packages,
        })
    }

    pub(crate) fn try_build(&self, prefix: &HashWriter) -> io::Result<Option<CargoBuild>> {
        if let Self::Registry {
            configuration,
            platform,
            packages,
        } = self
        {
            let mut scope = prefix.clone();
            scope.part(b"terrane-overlap-v1");
            scope.part(configuration);
            scope.part(platform.as_bytes());
            // As with exact builds, lease a Cargo directory, not a result.
            // Host programs and their edges are checked by the generated
            // workspace. Cargo tracks flags and declared environment inputs;
            // a new shell or timing file must not duplicate every dependency.
            if let Some(entry) = select(&scope.finish_hex(), packages)? {
                return entry.into_build().map(Some);
            }
        }
        Ok(None)
    }
}

#[derive(Serialize, Deserialize)]
struct Roster {
    packages: Packages,
    graphs: BTreeSet<String>,
}

impl Roster {
    fn accepts(&self, packages: &Packages, graph: &str) -> bool {
        let mut common = 0;
        for (id, digest) in packages {
            if let Some(previous) = self.packages.get(id) {
                if digest != previous {
                    return false;
                }
                common += 1;
            }
        }
        common != 0
            && self.packages.len() + packages.len() - common <= MAX_PACKAGES
            && (self.graphs.len() < MAX_GRAPHS || self.graphs.contains(graph))
    }
}

fn roster(path: &Path) -> io::Result<Option<Roster>> {
    match fs::read(path.join("inputs.json")) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).ok()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn select(scope: &str, packages: &Packages) -> io::Result<Option<Entry>> {
    let mut graph = HashWriter::new();
    serde_json::to_writer(&mut graph, packages)?;
    let graph = graph.finish_hex();
    let mut empty = [const { None }; LANES as usize];
    for lane in 0..LANES {
        let key = format!("{scope}:{lane}");
        if !super::directory(Kind::Native, key.as_bytes())?.try_exists()? {
            empty[usize::from(lane)] = Some(key);
            continue;
        }
        if let Some(entry) = claim(&key, packages, &graph)? {
            return Ok(Some(entry));
        }
    }
    // Two cold builds can observe the same first vacancy. If another
    // writer took it during the scan, try the remaining vacancies in order.
    for key in empty.into_iter().flatten() {
        if let Some(entry) = claim(&key, packages, &graph)? {
            return Ok(Some(entry));
        }
    }
    Ok(None)
}

fn claim(key: &str, packages: &Packages, graph: &str) -> io::Result<Option<Entry>> {
    let entry = match super::acquire(Kind::Native, key.as_bytes(), Access::Inspect) {
        Ok(entry) => entry,
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut roster = match roster(entry.path())? {
        Some(roster) if roster.accepts(packages, graph) => roster,
        // Never assign an unlabelled existing build to a new owner.
        None if !entry.path().join("build").try_exists()? => Roster {
            packages: Packages::new(),
            graphs: BTreeSet::new(),
        },
        _ => return Ok(None),
    };
    if !roster.graphs.contains(graph) {
        for (id, digest) in packages {
            if !roster.packages.contains_key(id) {
                roster.packages.insert(id.clone(), digest.clone());
            }
        }
        roster.graphs.insert(graph.to_owned());
        crate::cache_io::atomic_replace(
            &entry.path().join("inputs.json"),
            entry.path(),
            &serde_json::to_vec(&roster)?,
        )?;
    }
    entry.record_use(Kind::Native, &entry.guard.metadata()?)?;
    Ok(Some(entry))
}

#[cfg(test)]
mod tests;
