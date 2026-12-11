use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use rustdoc_types::{Crate, Id, Item, ItemEnum, ItemSummary};
use terrane_ir_interop::public_bindings::external_target;

use crate::{RustdocDependency, valid_ident};

pub(super) type ItemKey = (usize, Id);

struct Document<'a> {
    crate_: &'a Crate,
    root: &'a Item,
    namespace: Option<&'a str>,
    definitions: HashMap<&'a [String], Vec<(&'a ItemSummary, &'a Item)>>,
}

pub(crate) struct Documents<'a> {
    entries: Vec<Document<'a>>,
    direct_edges: BTreeMap<u32, usize>,
    artifacts: BTreeMap<(&'a str, &'a Path), Option<usize>>,
    references: BTreeMap<ItemKey, String>,
    public_paths: BTreeSet<String>,
}

impl<'a> Documents<'a> {
    pub(super) fn new(
        primary: &'a Crate,
        dependencies: &'a [RustdocDependency],
    ) -> Result<Self, String> {
        let root = validate(primary)?;
        let mut result = Self {
            entries: vec![Document {
                crate_: primary,
                root,
                namespace: None,
                definitions: HashMap::new(),
            }],
            direct_edges: BTreeMap::new(),
            artifacts: BTreeMap::new(),
            references: BTreeMap::new(),
            public_paths: BTreeSet::new(),
        };
        let mut namespaces = BTreeSet::new();
        for dependency in dependencies {
            let crate_ = &dependency.document;
            let root = validate(crate_)?;
            let crate_id = dependency.crate_id;
            let external = primary
                .external_crates
                .get(&crate_id)
                .filter(|_| crate_id != result.entries[0].root.crate_id)
                .ok_or_else(|| format!("unknown Rustdoc dependency crate ID {crate_id}"))?;
            if root.name.as_deref() != Some(&external.name) {
                return Err(format!(
                    "Rustdoc dependency crate ID {crate_id} must define `{}`",
                    external.name
                ));
            }
            let namespace = dependency.namespace.as_deref();
            if let Some(namespace) = namespace {
                if !namespace
                    .strip_prefix('/')
                    .is_some_and(|path| path.split('/').all(valid_ident))
                {
                    return Err(format!(
                        "invalid Rustdoc dependency namespace {namespace:?}"
                    ));
                }
                if !namespaces.insert(namespace) {
                    return Err(format!(
                        "duplicate Rustdoc dependency namespace {namespace:?}"
                    ));
                }
            }
            let slot = result.entries.len();
            if result.direct_edges.insert(crate_id, slot).is_some() {
                return Err(format!("duplicate Rustdoc dependency crate ID {crate_id}"));
            }
            if !external.path.as_os_str().is_empty() {
                result
                    .artifacts
                    .entry((&external.name, &external.path))
                    .and_modify(|entry| *entry = None)
                    .or_insert(Some(slot));
            }
            let mut definitions = HashMap::<_, Vec<_>>::new();
            for (id, summary) in &crate_.paths {
                if summary.crate_id == root.crate_id
                    && let Some(item) = crate_.index.get(id)
                    && item.crate_id == root.crate_id
                {
                    definitions
                        .entry(summary.path.as_slice())
                        .or_default()
                        .push((summary, item));
                }
            }
            result.entries.push(Document {
                crate_,
                root,
                namespace,
                definitions,
            });
        }
        Ok(result)
    }

    pub(super) fn document(&self, slot: usize) -> &'a Crate {
        self.entries[slot].crate_
    }

    pub(super) fn root(&self, slot: usize) -> &'a Item {
        self.entries[slot].root
    }

    pub(super) fn visible(&self) -> impl Iterator<Item = (usize, &'a str)> + '_ {
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(slot, document)| Some((slot, document.namespace?)))
    }

    pub(crate) fn resolve(&self, document: &Crate, id: Id) -> Option<(usize, &'a Crate, &'a Item)> {
        let slot = self
            .entries
            .iter()
            .position(|entry| std::ptr::eq(document, entry.crate_))?;
        let (slot, item) = self.resolve_from(slot, id)?;
        Some((slot, self.document(slot), item))
    }

    pub(super) fn resolve_from(&self, source: usize, id: Id) -> Option<(usize, &'a Item)> {
        let origin = &self.entries[source];
        let Some(summary) = external_target(origin.crate_, origin.root.crate_id, id) else {
            let item = origin.crate_.index.get(&id)?;
            return (item.crate_id == origin.root.crate_id).then_some((source, item));
        };
        let slot = if source == 0 {
            *self.direct_edges.get(&summary.crate_id)?
        } else {
            let external = origin.crate_.external_crates.get(&summary.crate_id)?;
            self.artifacts
                .get(&(external.name.as_str(), external.path.as_path()))
                .copied()
                .flatten()?
        };
        let target = &self.entries[slot];
        let mut definitions = target
            .definitions
            .get(summary.path.as_slice())?
            .iter()
            .filter(|(definition, _)| definition.kind == summary.kind);
        let (_, item) = definitions.next()?;
        definitions.next().is_none().then_some((slot, *item))
    }

    pub(super) fn set_references(&mut self, references: BTreeMap<ItemKey, String>) {
        self.public_paths = references.values().cloned().collect();
        self.references = references;
    }

    pub(crate) fn reference_path(&self, slot: usize, item: &Item) -> Option<String> {
        self.references.get(&(slot, item.id)).cloned()
    }

    pub(crate) fn includes_path(&self, path: &str) -> bool {
        self.public_paths.contains(path)
    }
}

fn validate(document: &Crate) -> Result<&Item, String> {
    if document.format_version != rustdoc_types::FORMAT_VERSION {
        return Err(format!(
            "unsupported Rustdoc format version {}; expected {}",
            document.format_version,
            rustdoc_types::FORMAT_VERSION
        ));
    }
    let root = document
        .index
        .get(&document.root)
        .ok_or("Rustdoc root item is missing")?;
    if !matches!(&root.inner, ItemEnum::Module(module) if module.is_crate) {
        return Err("Rustdoc root is not a crate module".into());
    }
    Ok(root)
}
