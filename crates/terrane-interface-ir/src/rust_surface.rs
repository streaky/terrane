use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{
    Attribute, Crate, Id, Impl, Item, ItemEnum, Module, Struct, StructKind, Type as RustType, Use,
    Visibility,
};
use terrane_ir_interop::{
    binders,
    constants::AssociatedConstant,
    fields::{can_construct_record, struct_field_slots},
    public_bindings::{
        ExpressionMacro, NativeFrom, alias_parameters, expands_descendants, external_target,
        is_documented_public, is_module, prefers_public_path,
    },
    standard::network_owner,
    traits::{InterfaceMethod, Member},
    views::{
        BorrowedIteratorItem, borrowed_iterator_items, implements_unconditionally_copy,
        lifetime_parameters,
    },
};

use crate::native::requirements::NativeRequirements;
use crate::rust_types::{Converter, DEPENDENCY_ERROR, ExternalImports, native_type_label};
use crate::terrane::{declaration_name, function_name, identifier, namespace_path, type_name};
use crate::{
    Declaration, Function, Gap, Generic, Kind, MacroSignature, Method, NativeMacroBinding, Owner,
    Projection, RustdocDependency, Type, native::ResolvedBuildId,
};

mod descriptor_fields;
pub(crate) mod documents;
use documents::{Documents, ItemKey};
mod enumeration;
mod rust_traits;
use rust_traits::project_trait;
pub(crate) mod protocols;
mod requirements;

/// Project the documented public paths of one crate into a Terrane interface.
/// Names are resolved by Rustdoc identity, not by the spelling in a signature.
///
/// # Errors
/// Rejects invalid Rustdoc metadata or a namespace that cannot be spelled in Terrane.
pub fn project_rustdoc(doc: &Crate, namespace: &str) -> Result<Projection, String> {
    project_rustdoc_with_dependencies(doc, namespace, &[])
}

/// Project a facade using the supplied defining documents for its dependency edges.
/// A loaded document need not be directly visible to Terrane callers.
///
/// # Errors
/// Rejects invalid Rustdoc metadata, invalid namespaces, or conflicting native
/// identities assigned to the same Terrane declaration path.
pub fn project_rustdoc_with_dependencies(
    doc: &Crate,
    namespace: &str,
    dependencies: &[RustdocDependency],
) -> Result<Projection, String> {
    let mut documents = Documents::new(doc, dependencies)?;
    if !namespace_path(namespace) {
        return Err(format!("invalid Terrane namespace {namespace:?}"));
    }
    let mut projection = Projection::default();
    let mut surface = Surface::new(&documents, &mut projection.gaps);
    surface.requirements = Some(&mut projection.requirements);
    surface.walk(0, documents.root(0), namespace, true, &mut BTreeSet::new());
    let Surface { items, modules, .. } = surface;
    let canonical = canonical_names(&items, None);
    let (references, dependency_functions) = dependency_paths(&documents);
    check_path_identities(&references, &dependency_functions, &canonical, &items)?;
    documents.set_references(references);
    projection.interface.namespaces = modules
        .into_iter()
        .map(|namespace| (namespace, crate::Namespace::default()))
        .collect();

    let names = names_in_document(&documents, 0, &canonical);
    let imports = ExternalImports::default();
    let mut impl_gaps = BTreeMap::new();
    let projected_interfaces = project_exports(
        &documents,
        &items,
        &canonical,
        &names,
        &imports,
        &mut impl_gaps,
        &mut projection,
    );
    protocols::project_deref_receivers(doc, &names, &mut projection.interface);
    // Do not count signatures that will not be published against an owner's budget.
    remove_unavailable_dependencies(&mut projection, &documents);
    enumeration::publish_payload_records(&mut projection);
    let gaps_before_depth = projection.gaps.len();
    crate::yaml_model::remove_over_depth_declarations(&mut projection);
    if projection.gaps.len() != gaps_before_depth {
        remove_unavailable_dependencies(&mut projection, &documents);
    }
    rust_traits::finish_impl_edges(
        &documents,
        &canonical,
        &projected_interfaces,
        &mut impl_gaps,
        &mut projection,
    );
    localize_type_paths(&mut projection, &imports);
    let compare_gaps = |a: &Gap, b: &Gap| (&a.path, &a.reason).cmp(&(&b.path, &b.reason));
    projection.gaps.sort_unstable_by(compare_gaps);
    projection.gaps.dedup();
    if !impl_gaps.is_empty() {
        // These gaps are already unique by Rustdoc identity, not by wording.
        projection.gaps.extend(impl_gaps.into_values());
        projection.gaps.sort_unstable_by(compare_gaps);
    }
    Ok(projection)
}

/// Project macro bindings separately for the exact native build. The native
/// root is the resolved Rust path under which the caller can use this crate.
///
/// # Errors
/// Rejects invalid Rustdoc metadata, namespace, or an empty native root.
pub fn project_rustdoc_macro_bindings(
    doc: &Crate,
    namespace: &str,
    dependencies: &[RustdocDependency],
    native_root: &str,
    build: &ResolvedBuildId,
) -> Result<BTreeMap<String, NativeMacroBinding>, String> {
    if !namespace_path(namespace) || native_root.is_empty() {
        return Err(format!(
            "invalid macro binding roots: {namespace:?}, {native_root:?}"
        ));
    }
    let documents = Documents::new(doc, dependencies)?;
    let mut gaps = Vec::new();
    let mut surface = Surface::new(&documents, &mut gaps);
    surface.walk(0, documents.root(0), namespace, true, &mut BTreeSet::new());
    Ok(surface
        .items
        .into_iter()
        .filter_map(|(path, export)| {
            expression_macro_export(documents.document(export.slot), export.item)?;
            let (public_namespace, name) = path[1..].rsplit_once('/')?;
            // The walk followed the resolved public native module/use edges.
            // Keep that export spelling, not the item's canonical defining path.
            let parent = public_namespace
                .strip_suffix("/macros")?
                .strip_prefix(namespace)?;
            let mut target = native_root.to_owned();
            for segment in parent
                .split('/')
                .filter(|segment| !segment.is_empty())
                .chain([name])
            {
                target.push_str("::");
                target.push_str(segment);
            }
            let binding =
                NativeMacroBinding::expression(public_namespace, name, build.clone(), target);
            Some((path, binding))
        })
        .collect())
}

type PathIdentities = Vec<(String, ItemKey)>;

fn dependency_paths(documents: &Documents<'_>) -> (BTreeMap<ItemKey, String>, PathIdentities) {
    let mut references = BTreeMap::new();
    let mut functions = Vec::new();
    let mut ignored = Vec::new();
    for (slot, namespace) in documents.visible() {
        ignored.clear();
        let mut surface = Surface::new(documents, &mut ignored);
        surface.walk(
            slot,
            documents.root(slot),
            &namespace[1..],
            true,
            &mut BTreeSet::new(),
        );
        references.extend(canonical_names(&surface.items, Some(slot)));
        // Unlike nominal types, callable re-exports are declarations at every
        // exported spelling. Track their paths without making them type references.
        functions.extend(surface.items.into_iter().filter_map(|(path, export)| {
            matches!(export.item.inner, ItemEnum::Function(_)).then(|| (path, export.key()))
        }));
    }
    (references, functions)
}

fn check_path_identities(
    references: &BTreeMap<ItemKey, String>,
    dependency_functions: &[(String, ItemKey)],
    canonical: &BTreeMap<ItemKey, String>,
    items: &BTreeMap<String, Export<'_>>,
) -> Result<(), String> {
    if references.is_empty() && dependency_functions.is_empty() {
        return Ok(());
    }
    let mut by_path = BTreeMap::new();
    let nominal = references
        .iter()
        .chain(canonical)
        .map(|(&key, path)| (path, key));
    let functions = items
        .iter()
        .filter(|(_, export)| matches!(export.item.inner, ItemEnum::Function(_)))
        .map(|(path, export)| (path, export.key()));
    let dependency_functions = dependency_functions.iter().map(|(path, key)| (path, *key));
    for (path, key) in nominal.chain(functions).chain(dependency_functions) {
        if by_path
            .insert(path, key)
            .is_some_and(|previous| previous != key)
        {
            return Err(format!(
                "distinct Rustdoc identities share Terrane path `{path}`"
            ));
        }
    }
    Ok(())
}

fn project_exports(
    documents: &Documents<'_>,
    items: &BTreeMap<String, Export<'_>>,
    canonical: &BTreeMap<ItemKey, String>,
    names: &BTreeMap<Id, String>,
    imports: &ExternalImports,
    impl_gaps: &mut BTreeMap<ItemKey, Gap>,
    projection: &mut Projection,
) -> BTreeSet<ItemKey> {
    let mut foreign_names = BTreeMap::new();
    let mut projected_interfaces = BTreeSet::new();
    for (path, export) in items {
        let doc = documents.document(export.slot);
        let doc_names = if export.slot == 0 {
            names
        } else {
            foreign_names
                .entry(export.slot)
                .or_insert_with(|| names_in_document(documents, export.slot, canonical))
        };
        let converter = Converter::new(doc, doc_names).with_documents(documents, imports);
        if let Some(kind) = project_export(
            doc,
            &converter,
            export,
            path,
            canonical,
            impl_gaps,
            &mut projection.gaps,
        ) {
            if matches!(kind, Kind::Interface(_)) {
                projected_interfaces.insert(export.key());
            }
            let (namespace, name) = path[1..].rsplit_once('/').expect("qualified export path");
            let docs = export
                .docs
                .or(export.item.docs.as_deref())
                .map(str::to_owned);
            projection
                .interface
                .namespaces
                .get_mut(namespace)
                .expect("visited namespace")
                .declarations
                .insert(name.to_owned(), Declaration { docs, kind });
        }
    }
    projected_interfaces
}

fn project_export(
    doc: &Crate,
    converter: &Converter<'_>,
    export: &Export<'_>,
    path: &str,
    canonical: &BTreeMap<ItemKey, String>,
    impl_gaps: &mut BTreeMap<ItemKey, Gap>,
    gaps: &mut Vec<Gap>,
) -> Option<Kind> {
    let kind = match &export.item.inner {
        ItemEnum::Function(_) => {
            project_function(converter, export.item, false).map(Kind::Function)
        }
        _ if expression_macro_export(doc, export.item).is_some() => {
            Ok(Kind::Macro(MacroSignature::expression()))
        }
        ItemEnum::Struct(_) | ItemEnum::Trait(_) | ItemEnum::Enum(_)
            if canonical[&export.key()] != *path =>
        {
            Err(format!(
                "public type re-export alias of {} has no interface representation",
                canonical[&export.key()]
            ))
        }
        ItemEnum::Struct(structure) => project_struct(
            doc,
            converter,
            export.key(),
            structure,
            path,
            impl_gaps,
            gaps,
        )
        .map(Kind::Class),
        ItemEnum::Trait(trait_) => {
            project_trait(doc, converter, export.item.id, trait_, path, gaps).map(Kind::Interface)
        }
        ItemEnum::Enum(enumeration) => {
            enumeration::project(doc, converter, export.item, enumeration, path, gaps)
                .map(Kind::Enum)
        }
        ItemEnum::TypeAlias(alias) => Err(alias_parameters(alias)
            .flatten()
            .find(|parameter| parameter.default.is_some())
            .map_or_else(
                || "unsupported public Rust type alias".to_owned(),
                |parameter| {
                    format!(
                        "public Rust type alias default for `{}` has no interface representation",
                        parameter.name
                    )
                },
            )),
        _ => Err(format!(
            "unsupported public Rust {}",
            item_kind(export.item)
        )),
    };
    match kind {
        Ok(kind) => Some(kind),
        Err(reason) => {
            gap(gaps, path, reason);
            None
        }
    }
}

// A second class/interface declaration would invent a second nominal identity.
// Prefer a direct definition, then apply the usual public-path preference.
fn canonical_names(
    exports: &BTreeMap<String, Export<'_>>,
    in_slot: Option<usize>,
) -> BTreeMap<ItemKey, String> {
    let mut canonical = BTreeMap::<ItemKey, (bool, &str)>::new();
    for (path, export) in exports {
        if in_slot.is_some_and(|slot| slot != export.slot)
            || !matches!(
                &export.item.inner,
                ItemEnum::Struct(_) | ItemEnum::Trait(_) | ItemEnum::Enum(_)
            )
        {
            continue;
        }
        let rank = (export.direct, path.as_str());
        canonical
            .entry(export.key())
            .and_modify(|current| {
                let (current_direct, current_path) = *current;
                if (export.direct && !current_direct)
                    || (export.direct == current_direct
                        && prefers_public_path(current_path, path, "/"))
                {
                    *current = rank;
                }
            })
            .or_insert(rank);
    }
    canonical
        .into_iter()
        .map(|(key, (_, path))| (key, path.to_owned()))
        .collect()
}

fn names_in_document(
    documents: &Documents<'_>,
    slot: usize,
    canonical: &BTreeMap<ItemKey, String>,
) -> BTreeMap<Id, String> {
    let mut names = BTreeMap::new();
    for (&(_, id), path) in canonical.range((slot, Id(0))..=(slot, Id(u32::MAX))) {
        names.insert(id, path.clone());
    }
    if canonical.keys().any(|&(owner_slot, _)| owner_slot != slot) {
        let root_crate_id = documents.root(slot).crate_id;
        for (&id, summary) in &documents.document(slot).paths {
            if summary.crate_id != root_crate_id
                && let Some((owner_slot, item)) = documents.resolve_from(slot, id)
                && let Some(path) = canonical.get(&(owner_slot, item.id))
            {
                names.insert(id, path.clone());
            }
        }
    }
    names
}

#[derive(Clone, Copy)]
struct Export<'a> {
    slot: usize,
    item: &'a Item,
    direct: bool,
    docs: Option<&'a str>,
}

impl Export<'_> {
    fn key(&self) -> ItemKey {
        (self.slot, self.item.id)
    }
}

type Exports<'a> = BTreeMap<String, BTreeMap<ItemKey, Export<'a>>>;

struct Surface<'a, 'g> {
    documents: &'g Documents<'a>,
    modules: BTreeSet<String>,
    items: BTreeMap<String, Export<'a>>,
    collisions: BTreeSet<String>,
    gaps: &'g mut Vec<Gap>,
    requirements: Option<&'g mut NativeRequirements>,
}

impl<'a> Surface<'a, '_> {
    fn new<'g>(documents: &'g Documents<'a>, gaps: &'g mut Vec<Gap>) -> Surface<'a, 'g> {
        Surface {
            documents,
            modules: BTreeSet::new(),
            items: BTreeMap::new(),
            collisions: BTreeSet::new(),
            gaps,
            requirements: None,
        }
    }

    fn record_item(&mut self, path: String, export: Option<Export<'a>>) {
        // Once ambiguous, a path stays unpublished even if visited again.
        if self.collisions.contains(&path) {
            return;
        }
        let path = match (self.items.entry(path), export) {
            (Entry::Vacant(entry), Some(export)) => {
                entry.insert(export);
                return;
            }
            (Entry::Vacant(entry), None) => entry.into_key(),
            (Entry::Occupied(entry), _) => entry.remove_entry().0,
        };
        gap(
            self.gaps,
            &path,
            "multiple Rust exports collide at this Terrane name",
        );
        self.collisions.insert(path);
    }

    fn walk(
        &mut self,
        slot: usize,
        item: &'a Item,
        namespace: &str,
        direct: bool,
        parents: &mut BTreeSet<ItemKey>,
    ) {
        if !parents.insert((slot, item.id)) {
            gap(
                self.gaps,
                &format!("/{namespace}"),
                "recursive public module re-export",
            );
            return;
        }
        self.modules.insert(namespace.to_owned());
        for (name, exports) in self.children(slot, item, namespace, &mut BTreeSet::new()) {
            let path = format!("/{namespace}/{name}");
            if !identifier(&name) {
                gap(
                    self.gaps,
                    &path,
                    "Rust export name has no Terrane identifier representation",
                );
                continue;
            }
            let mut module = None;
            let mut declaration = None;
            let mut expression_macro = None;
            let mut macro_collision = false;
            let mut module_collision = false;
            let mut declaration_collision = false;
            let mut type_declaration = false;
            for mut export in exports.into_values() {
                export.direct &= direct;
                let document = self.documents.document(export.slot);
                if let Some(macro_) = expression_macro_export(document, export.item) {
                    macro_collision |= expression_macro.replace((macro_, export)).is_some();
                } else if is_module(export.item) {
                    module_collision |= module.replace(export).is_some();
                } else {
                    type_declaration |=
                        rust_namespace(self.documents.document(export.slot), export.item) & 0b001
                            != 0;
                    declaration_collision |= declaration.replace(export).is_some();
                }
            }
            if let Some((macro_, export)) = expression_macro {
                let macro_namespace = macro_.namespace(namespace);
                let macro_path = format!("/{macro_namespace}/{name}");
                if !macro_collision {
                    self.modules.insert(macro_namespace);
                }
                self.record_item(macro_path, (!macro_collision).then_some(export));
            }
            // A module and a value use different Terrane maps. Native type-slot
            // ambiguity still suppresses the competing module and declaration.
            let native_collision = module.is_some() && type_declaration;
            if declaration_collision || native_collision {
                self.record_item(path.clone(), None);
            } else if module_collision {
                gap(
                    self.gaps,
                    &path,
                    "multiple Rust exports collide at this Terrane name",
                );
            }
            if !module_collision
                && !native_collision
                && let Some(export) = module
            {
                self.walk(export.slot, export.item, &path[1..], export.direct, parents);
            }
            if !declaration_collision
                && !native_collision
                && let Some(export) = declaration
            {
                if let Some(requirements) = &mut self.requirements {
                    let document = self.documents.document(export.slot);
                    requirements::collect(document, export.item, &path, requirements, self.gaps);
                }
                let accepted = match export.item.inner {
                    ItemEnum::Function(_) => function_name(&name),
                    ItemEnum::Struct(_) | ItemEnum::Trait(_) | ItemEnum::Enum(_) => {
                        declaration_name(&name)
                    }
                    _ => true,
                };
                if accepted {
                    self.record_item(path, Some(export));
                } else {
                    gap(
                        self.gaps,
                        &path,
                        "Rust export name is reserved in Terrane declarations",
                    );
                }
            }
        }
        parents.remove(&(slot, item.id));
    }

    fn children(
        &mut self,
        slot: usize,
        item: &'a Item,
        namespace: &str,
        globs: &mut BTreeSet<ItemKey>,
    ) -> Exports<'a> {
        let ItemEnum::Module(Module { items, .. }) = &item.inner else {
            return BTreeMap::new();
        };
        if !globs.insert((slot, item.id)) {
            // A cycle of glob imports contributes no new names on this branch.
            return BTreeMap::new();
        }
        let doc = self.documents.document(slot);
        let crate_id = self.documents.root(slot).crate_id;
        let mut direct = Exports::new();
        let mut glob = Vec::new();
        let mut explicit = BTreeMap::<&str, u8>::new();
        for id in items {
            let Some(child) = doc.index.get(id) else {
                gap(
                    self.gaps,
                    &format!("/{namespace}"),
                    "module item is missing from the Rustdoc index",
                );
                continue;
            };
            if let ItemEnum::Use(import) = &child.inner {
                if import.is_glob {
                    if is_documented_public(child) {
                        glob.push(import);
                    }
                    continue;
                }
                let resolved = self.resolve_import(slot, import);
                *explicit.entry(&import.name).or_default() |= match resolved {
                    Ok((source, target)) => rust_namespace(self.documents.document(source), target),
                    Err(_) => 0b111, // The unknown binding must not be replaced with a glob guess.
                };
                if !is_documented_public(child) {
                    continue;
                }
                match resolved {
                    Ok((source, target)) if public_binding(target) => add_export(
                        &mut direct,
                        &import.name,
                        Export {
                            slot: source,
                            item: target,
                            direct: false,
                            docs: child.docs.as_deref(),
                        },
                    ),
                    Err(_) if ExpressionMacro::reexport(doc, import).is_some() => add_export(
                        &mut direct,
                        &import.name,
                        Export {
                            slot,
                            item: child,
                            direct: false,
                            docs: None,
                        },
                    ),
                    result => {
                        let reason = result.err().unwrap_or_else(|| {
                            "re-export target is not documented as public".into()
                        });
                        gap(self.gaps, &format!("/{namespace}/{}", import.name), reason);
                    }
                }
            } else if let Some(name) = child.name.as_deref() {
                *explicit.entry(name).or_default() |= rust_namespace(doc, child);
                if !public_binding(child) {
                    continue;
                }
                if child.crate_id == crate_id {
                    add_export(
                        &mut direct,
                        name,
                        Export {
                            slot,
                            item: child,
                            direct: true,
                            docs: None,
                        },
                    );
                } else {
                    gap(
                        self.gaps,
                        &format!("/{namespace}/{name}"),
                        "external Rust export is not projected",
                    );
                }
            } else if public_binding(child) {
                gap(
                    self.gaps,
                    &format!("/{namespace}"),
                    "nameless public Rust module item",
                );
            }
        }
        self.add_glob_exports(slot, namespace, globs, &explicit, glob, &mut direct);
        globs.remove(&(slot, item.id));
        direct
    }

    fn add_glob_exports(
        &mut self,
        slot: usize,
        namespace: &str,
        globs: &mut BTreeSet<ItemKey>,
        explicit: &BTreeMap<&str, u8>,
        glob: Vec<&'a Use>,
        direct: &mut Exports<'a>,
    ) {
        let doc = self.documents.document(slot);
        let crate_id = self.documents.root(slot).crate_id;
        let mut candidates = Exports::new();
        for import in glob {
            let (source, target) = match self.resolve_import(slot, import) {
                Ok((source, target)) if is_module(target) => {
                    if source != slot && !public_binding(target) {
                        gap(
                            self.gaps,
                            &format!("/{namespace}/*"),
                            "glob re-export target is not documented as public",
                        );
                        continue;
                    }
                    (source, target)
                }
                result => {
                    let external = import.id.and_then(|id| external_target(doc, crate_id, id));
                    let path = if external.is_some() {
                        format!("/{namespace}/*")
                    } else {
                        format!("/{namespace}/{}::*", import.source)
                    };
                    let reason = result
                        .err()
                        .unwrap_or_else(|| "glob re-export target is not a Rust module".into());
                    gap(self.gaps, &path, reason);
                    continue;
                }
            };
            for (name, imports) in self.children(source, target, namespace, globs) {
                for mut export in imports.into_values() {
                    // Only the type slot of a struct is projected; its possible value
                    // slot can still shadow a glob-imported function.
                    let slots = if matches!(&export.item.inner, ItemEnum::Struct(_)) {
                        0b001
                    } else {
                        rust_namespace(self.documents.document(export.slot), export.item)
                    };
                    if explicit
                        .get(name.as_str())
                        .is_some_and(|occupied| occupied & slots != 0)
                    {
                        continue;
                    }
                    export.direct = false;
                    add_export(&mut candidates, &name, export);
                }
            }
        }
        for (name, imports) in candidates {
            for export in imports.into_values() {
                add_export(direct, &name, export);
            }
        }
    }

    fn resolve_import(
        &self,
        slot: usize,
        mut import: &'a Use,
    ) -> Result<(usize, &'a Item), String> {
        let mut source = slot;
        let mut visited = BTreeSet::new();
        loop {
            let id = import.id.ok_or("re-export does not identify a Rust item")?;
            if !visited.insert((source, id)) {
                return Err("recursive Rust re-export chain".into());
            }
            let doc = self.documents.document(source);
            let crate_id = self.documents.root(source).crate_id;
            let Some((target_slot, target)) = self.documents.resolve_from(source, id) else {
                return Err(if let Some(summary) = external_target(doc, crate_id, id) {
                    external_gap(import, summary)
                } else if doc.index.contains_key(&id) {
                    "external Rust re-export is not projected".into()
                } else {
                    "re-export target is missing from the Rustdoc index".into()
                });
            };
            if let ItemEnum::Use(next) = &target.inner {
                if next.is_glob {
                    return Err("re-export target is a wildcard import, not a named item".into());
                }
                source = target_slot;
                import = next;
            } else {
                return Ok((target_slot, target));
            }
        }
    }
}

fn public_binding(item: &Item) -> bool {
    is_documented_public(item)
        && !matches!(&item.inner, ItemEnum::Module(module) if module.is_stripped)
}

fn add_export<'a>(exports: &mut Exports<'a>, name: &str, export: Export<'a>) {
    if let Some(targets) = exports.get_mut(name) {
        targets
            .entry(export.key())
            .and_modify(|current| {
                if (export.direct, export.docs) > (current.direct, current.docs) {
                    *current = export;
                }
            })
            .or_insert(export);
    } else {
        exports.insert(name.to_owned(), BTreeMap::from([(export.key(), export)]));
    }
}

fn expression_macro_export(doc: &Crate, item: &Item) -> Option<ExpressionMacro> {
    match &item.inner {
        ItemEnum::Use(import) => ExpressionMacro::reexport(doc, import),
        _ => ExpressionMacro::declaration(item),
    }
}

fn rust_namespace(doc: &Crate, item: &Item) -> u8 {
    // An accessible tuple/unit struct constructor also occupies the value namespace.
    match &item.inner {
        ItemEnum::Struct(Struct {
            kind: StructKind::Unit,
            ..
        }) if can_construct_record(&item.attrs) => 0b011,
        ItemEnum::Struct(Struct {
            kind: kind @ StructKind::Tuple(_),
            ..
        }) if can_construct_record(&item.attrs)
            && struct_field_slots(kind).all(|slot| {
                slot.id
                    .and_then(|id| doc.index.get(&id))
                    .is_some_and(is_documented_public)
            }) =>
        {
            0b011
        }
        ItemEnum::Function(_) | ItemEnum::Constant { .. } | ItemEnum::Static(_) => 0b010,
        ItemEnum::Macro(_) | ItemEnum::ProcMacro(_) => 0b100,
        ItemEnum::Use(import) if ExpressionMacro::reexport(doc, import).is_some() => 0b100,
        _ => 0b001,
    }
}

fn external_gap(import: &Use, target: &rustdoc_types::ItemSummary) -> String {
    let canonical = target.path.join("::");
    let canonical = network_owner(&canonical).unwrap_or(&canonical);
    let mode = if expands_descendants(import, target) {
        "descendants of"
    } else {
        "binding for"
    };
    format!(
        "external Rust re-export is not projected: {mode} `{canonical}` (defining document required)"
    )
}

fn item_kind(item: &Item) -> &'static str {
    match &item.inner {
        ItemEnum::Union(_) => "union",
        ItemEnum::Enum(_) => "enum",
        ItemEnum::Variant(_) => "enum variant",
        ItemEnum::TraitAlias(_) => "trait alias",
        ItemEnum::TypeAlias(_) => "type alias",
        ItemEnum::Constant { .. } | ItemEnum::AssocConst { .. } => "constant",
        ItemEnum::Static(_) => "static",
        ItemEnum::Macro(_) | ItemEnum::ProcMacro(_) => "macro",
        ItemEnum::ExternCrate { .. } => "extern crate re-export",
        _ => "item kind",
    }
}

fn gap(gaps: &mut Vec<Gap>, path: &str, reason: impl Into<String>) {
    gaps.push(Gap {
        path: path.to_owned(),
        reason: reason.into(),
    });
}

fn project_function(
    converter: &Converter<'_>,
    item: &Item,
    in_owner: bool,
) -> Result<Function, String> {
    let ItemEnum::Function(function) = &item.inner else {
        unreachable!()
    };
    if item
        .attrs
        .iter()
        .any(|attr| matches!(attr, Attribute::TargetFeature { .. }))
    {
        return Err("target-feature preconditions have no interface representation".into());
    }
    converter.function(function, in_owner)
}

fn unrepresentable_native_view(doc: &Crate, id: Id, structure: &Struct) -> Option<&'static str> {
    lifetime_parameters(&structure.generics.params).next()?;
    if let Some((_, item)) = borrowed_iterator_items(structure, &doc.index, &doc.paths).next() {
        return Some(match item {
            BorrowedIteratorItem::Single(_) => {
                "lifetime-bearing Rust iterator with a shared borrowed Item has no interface representation"
            }
            BorrowedIteratorItem::Pair(_) => {
                "lifetime-bearing Rust iterator with a pair of shared references as Item has no interface representation"
            }
        });
    }
    implements_unconditionally_copy(
        &structure.impls,
        &doc.index,
        &doc.paths,
        id,
        &structure.generics.params,
    )
    .then_some("lifetime-bearing Copy view has no interface representation")
}

fn project_struct_storage(
    doc: &Crate,
    converter: &Converter<'_>,
    id: Id,
    structure: &Struct,
    path: &str,
    gaps: &mut Vec<Gap>,
) -> Result<Owner, String> {
    let fields = descriptor_fields::project(doc, converter, id, structure);
    let materialized = matches!(&fields, Ok((fields, _)) if !fields.is_empty())
        && terrane_ir_interop::fields::record_has_lifetime(structure);
    let generics = if materialized {
        converter.descriptor_generics(&structure.generics)
    } else {
        converter.generics(&structure.generics)
    };
    let generics = match generics {
        Ok(generics) => generics,
        Err(reason) => {
            let field_reason = fields.as_ref().err().unwrap_or(&reason);
            descriptor_fields::report(doc, converter, structure, path, field_reason, gaps);
            report_omitted_owner_constants(doc, structure, path, gaps);
            return Err(
                unrepresentable_native_view(doc, id, structure).map_or(reason, str::to_owned)
            );
        }
    };
    let (fields, nested_loan) = match fields {
        Ok(projected) => projected,
        Err(reason) => {
            descriptor_fields::report(doc, converter, structure, path, &reason, gaps);
            (Vec::new(), false)
        }
    };
    let constructor = if nested_loan && !generics.is_empty() {
        gap(
            gaps,
            &member_path(path, "construct"),
            "nested borrowed parameter cannot cross a projected constructor boundary",
        );
        None
    } else {
        descriptor_fields::constructor(&fields, !generics.is_empty())
    };
    Ok(Owner {
        generics,
        fields,
        constructor,
        ..Owner::default()
    })
}

fn project_struct<'a>(
    doc: &'a Crate,
    converter: &Converter<'a>,
    (slot, id): ItemKey,
    structure: &Struct,
    path: &str,
    impl_gaps: &mut BTreeMap<ItemKey, Gap>,
    gaps: &mut Vec<Gap>,
) -> Result<Owner, String> {
    let converter = converter.with_owner(id);
    let mut owner = project_struct_storage(doc, &converter, id, structure, path, gaps)?;
    let mut methods = BTreeMap::new();
    let mut origins = Vec::new();
    let mut conversions = Vec::new();
    let mut shadowed = false;
    for impl_id in &structure.impls {
        let Some(Item {
            inner: ItemEnum::Impl(implementation),
            ..
        }) = doc.index.get(impl_id)
        else {
            gap(gaps, path, "struct impl is missing from the Rustdoc index");
            continue;
        };
        if implementation.is_synthetic || implementation.blanket_impl.is_some() {
            continue;
        }
        if let Some(trait_) = &implementation.trait_ {
            if !implementation.is_negative
                && let Some(summary) = doc.paths.get(&trait_.id)
                && let Some(source) = NativeFrom::argument(trait_, summary)
            {
                conversions.push(source);
            }
            rust_traits::project_class_impl(
                doc,
                &converter,
                (id, &mut owner),
                implementation,
                path,
                gaps,
                impl_gaps.entry((slot, *impl_id)),
            );
            continue;
        }
        let origin =
            impl_parameters(&converter, id, &owner.generics, implementation).map(|renames| {
                let index = origins.len();
                origins.push(ImplOrigin {
                    generics: &implementation.generics,
                    renames,
                });
                index
            });
        for member_id in &implementation.items {
            let Some(member) = member_item(doc, *member_id, path, gaps) else {
                continue;
            };
            if !is_documented_public(member) {
                continue;
            }
            if let Some(constant) = AssociatedConstant::of(implementation, member) {
                report_associated_constant(doc, constant, path, gaps);
                continue;
            }
            shadowed |= member.name.as_deref() == Some(NativeFrom::MEMBER)
                && matches!(&member.inner, ItemEnum::Function(_));
            let Some(name) = valid_descriptor_member_name(member, path, gaps) else {
                continue;
            };
            if !matches!(&member.inner, ItemEnum::Function(_)) {
                gap(
                    gaps,
                    &member_path(path, name),
                    format!("unsupported public associated Rust {}", item_kind(member)),
                );
                continue;
            }
            match &origin {
                Ok(origin) => {
                    insert_method(&mut methods, name, member, MethodScope::Inherent(*origin));
                }
                Err(reason) => gap(gaps, &member_path(path, name), reason.clone()),
            }
        }
    }
    owner.methods = project_methods(&converter, methods, &origins, &owner, path, gaps);
    report_conversion_overloads(doc, conversions, shadowed, path, gaps);
    protocols::project_endpoint_adaptations(&mut owner, path, gaps);
    Ok(owner)
}

fn report_omitted_owner_constants(
    doc: &Crate,
    structure: &Struct,
    path: &str,
    gaps: &mut Vec<Gap>,
) {
    // An omitted class can still have a public constant on one applied owner.
    for implementation in structure
        .impls
        .iter()
        .filter_map(|id| match &doc.index.get(id)?.inner {
            ItemEnum::Impl(implementation) => Some(implementation),
            _ => None,
        })
    {
        for member in implementation
            .items
            .iter()
            .filter_map(|id| doc.index.get(id))
        {
            if is_documented_public(member)
                && let Some(constant) = AssociatedConstant::of(implementation, member)
            {
                report_associated_constant(doc, constant, path, gaps);
            }
        }
    }
}

fn report_conversion_overloads(
    doc: &Crate,
    conversions: Vec<&RustType>,
    shadowed: bool,
    path: &str,
    gaps: &mut Vec<Gap>,
) {
    if conversions.is_empty() || (!shadowed && conversions.len() == 1) {
        return;
    }
    let mut sources = conversions
        .into_iter()
        .map(|source| {
            let ownership = if matches!(source, RustType::BorrowedRef { .. }) {
                "borrowed"
            } else {
                "owned"
            };
            format!("{ownership} `{}`", native_type_label(doc, source))
        })
        .collect::<Vec<_>>();
    sources.sort_unstable();
    let reason = if shadowed {
        "inherent `from` does not represent the qualified trait call"
    } else {
        "conversion overloads have no interface representation"
    };
    gap(
        gaps,
        &member_path(path, NativeFrom::MEMBER),
        format!("native From sources {}: {reason}", sources.join(", ")),
    );
}

fn report_associated_constant(
    doc: &Crate,
    constant: AssociatedConstant<'_>,
    path: &str,
    gaps: &mut Vec<Gap>,
) {
    let owner = native_type_label(doc, constant.owner);
    let access = constant.native_access(&owner);
    let value_type = match constant.value_type {
        RustType::Generic(name) if name == "Self" => owner,
        ty => native_type_label(doc, ty),
    };
    gap(
        gaps,
        &member_path(path, constant.name),
        format!(
            "unsupported public associated Rust constant `{access}` of native type `{value_type}`"
        ),
    );
}

fn impl_parameters(
    converter: &Converter<'_>,
    id: Id,
    generics: &[Generic],
    implementation: &Impl,
) -> Result<BTreeMap<String, String>, String> {
    binders::interface_impl_renames(
        id,
        generics
            .iter()
            .map(|owner| (owner.name.as_str(), owner.bounds.as_slice())),
        implementation,
        |generics| converter.interface_parameters(generics, false),
        rename_parameters,
    )
}

fn member_item<'a>(doc: &'a Crate, id: Id, path: &str, gaps: &mut Vec<Gap>) -> Option<&'a Item> {
    let member = doc.index.get(&id);
    if member.is_none() {
        gap(
            gaps,
            path,
            "associated item is missing from the Rustdoc index",
        );
    }
    member
}

fn valid_descriptor_member_name<'a>(
    item: &'a Item,
    path: &str,
    gaps: &mut Vec<Gap>,
) -> Option<&'a str> {
    let name = valid_member_name(item, path, gaps)?;
    if name == "construct" && matches!(item.inner, ItemEnum::Function(_)) {
        gap(
            gaps,
            &member_path(path, name),
            "`construct` is reserved for a Terrane constructor",
        );
        return None;
    }
    Some(name)
}

fn valid_member_name<'a>(item: &'a Item, path: &str, gaps: &mut Vec<Gap>) -> Option<&'a str> {
    let accepted = match item.inner {
        ItemEnum::Function(_) => function_name,
        ItemEnum::AssocType { .. } => declaration_name,
        _ => identifier,
    };
    match item.name.as_deref() {
        Some(name) if accepted(name) => Some(name),
        Some(name) => {
            gap(
                gaps,
                &member_path(path, name),
                "Rust member name has no Terrane representation in this context",
            );
            None
        }
        None => {
            gap(gaps, path, "public Rust member has no name");
            None
        }
    }
}

fn member_path(owner: &str, member: &str) -> String {
    format!("{owner}::{member}")
}

struct ImplOrigin<'a> {
    generics: &'a rustdoc_types::Generics,
    renames: BTreeMap<String, String>,
}

#[derive(Clone, Copy)]
enum MethodScope {
    Inherent(usize),
    Trait(Id),
}

type Methods<'a> = BTreeMap<&'a str, BTreeMap<Id, (&'a Item, MethodScope)>>;

fn insert_method<'a>(
    methods: &mut Methods<'a>,
    name: &'a str,
    member: &'a Item,
    scope: MethodScope,
) {
    methods
        .entry(name)
        .or_default()
        .insert(member.id, (member, scope));
}

fn project_methods<'a>(
    converter: &Converter<'a>,
    candidates: Methods<'_>,
    origins: &[ImplOrigin<'a>],
    owner: &Owner,
    path: &str,
    gaps: &mut Vec<Gap>,
) -> BTreeMap<String, Method> {
    let mut methods = BTreeMap::new();
    for (name, entries) in candidates {
        if entries.len() != 1 || owner.associated.contains(name) {
            gap(
                gaps,
                &member_path(path, name),
                "multiple Rust associated items collide at this Terrane name",
            );
            continue;
        }
        let (item, scope) = entries.into_values().next().expect("one method candidate");
        let Member::Method(method) = Member::of(item) else {
            unreachable!("method candidates are functions");
        };
        let (converter, origin, provided) = match scope {
            MethodScope::Inherent(index) => {
                let origin = &origins[index];
                (
                    converter.with_impl_generics(origin.generics),
                    Some(origin),
                    false,
                )
            }
            MethodScope::Trait(declaring) => (
                converter.with_owner(declaring),
                None,
                InterfaceMethod::of(method).is_provided(),
            ),
        };
        let renames = method_parameter_renames(&method.generics, owner, origin);
        let converter = converter.with_generic_renames(&renames);
        match project_function(&converter, item, true).and_then(|ir| {
            for_each_function_type(&ir, |ty| check_type(ty, &|_| true, &owner.associated))?;
            Ok(ir)
        }) {
            Ok(function) => {
                if provided {
                    gap(
                        gaps,
                        &member_path(path, name),
                        "default implementation is not represented by the method signature",
                    );
                }
                methods.insert(
                    name.to_owned(),
                    Method {
                        docs: item.docs.clone(),
                        function,
                    },
                );
            }
            Err(reason) => gap(gaps, &member_path(path, name), reason),
        }
    }
    methods
}

fn method_parameter_renames(
    generics: &rustdoc_types::Generics,
    owner: &Owner,
    origin: Option<&ImplOrigin<'_>>,
) -> BTreeMap<String, String> {
    let mut renames = origin.map_or_else(BTreeMap::new, |origin| origin.renames.clone());
    let owner_names = owner
        .generics
        .iter()
        .map(|parameter| parameter.name.as_str());
    let has_collision = binders::type_parameters(generics)
        .any(|local| owner_names.clone().any(|name| name == local.name));
    let mut scope = has_collision.then(|| {
        binders::BinderScope::new(
            owner_names,
            binders::type_parameters(generics).map(|local| local.name.to_owned()),
        )
    });
    // These keys are local Rustdoc binder references, not projected names.
    // A nominal path or primitive spelling never participates in this map.
    for local in binders::type_parameters(generics) {
        let replacement = scope.as_mut().and_then(|scope| {
            scope.rename_if_conflicting(local.name, |suffix| {
                if suffix == 0 {
                    "U".to_owned()
                } else {
                    format!("U{suffix}")
                }
            })
        });
        if let Some(replacement) = replacement {
            renames.insert(local.name.to_owned(), replacement);
        } else {
            renames.remove(local.name);
        }
    }
    renames
}

fn rename_parameters(ty: &mut Type, mapping: &BTreeMap<String, String>) {
    visit_type_mut(ty, &mut |name| {
        if let Some(replacement) = mapping.get(name) {
            name.clone_from(replacement);
        }
    });
}

fn visit_type_mut(ty: &mut Type, visit: &mut impl FnMut(&mut String)) {
    match ty {
        Type::Named(name) => visit(name),
        Type::Apply(name, args) => {
            visit(name);
            for arg in args {
                visit_type_mut(arg, visit);
            }
        }
        Type::Associated(base, _)
        | Type::Ref(base)
        | Type::MutRef(base)
        | Type::Optional(base)
        | Type::List(base) => {
            visit_type_mut(base, visit);
        }
        Type::Callable(callable) => callable
            .parameters
            .iter_mut()
            .chain(callable.result.as_mut())
            .chain(callable.throws.as_mut())
            .for_each(|ty| visit_type_mut(ty, visit)),
    }
}

fn callable_types(callable: &crate::CallableType) -> impl Iterator<Item = &Type> {
    callable
        .parameters
        .iter()
        .chain(callable.result.as_ref())
        .chain(callable.throws.as_ref())
}

fn function_types(function: &Function) -> impl Iterator<Item = &Type> {
    function
        .generics
        .iter()
        .flat_map(|generic| &generic.bounds)
        .chain(function.params.iter().map(|param| &param.ty))
        .chain(function.result.as_ref())
        .chain(function.throws.as_ref())
}

fn for_each_function_type(
    function: &Function,
    mut visit: impl FnMut(&Type) -> Result<(), String>,
) -> Result<(), String> {
    function_types(function).try_for_each(&mut visit)
}

fn for_each_function_type_mut(function: &mut Function, visit: impl FnMut(&mut Type)) {
    function
        .generics
        .iter_mut()
        .flat_map(|generic| &mut generic.bounds)
        .chain(function.params.iter_mut().map(|param| &mut param.ty))
        .chain(function.result.as_mut())
        .chain(function.throws.as_mut())
        .for_each(visit);
}

fn check_type(
    ty: &Type,
    declaration_exists: &impl Fn(&str) -> bool,
    associated: &BTreeSet<String>,
) -> Result<(), String> {
    match ty {
        Type::Named(name) | Type::Apply(name, _)
            if name.starts_with('/') && !declaration_exists(name) =>
        {
            Err(format!(
                "references type {name} which could not be projected"
            ))
        }
        Type::Apply(_, args) => args
            .iter()
            .try_for_each(|arg| check_type(arg, declaration_exists, associated)),
        Type::Associated(base, name) => {
            if matches!(&**base, Type::Named(base) if base == "Self") && !associated.contains(name)
            {
                return Err(format!(
                    "references unprojected associated type Self::{name}"
                ));
            }
            check_type(base, declaration_exists, associated)
        }
        Type::Ref(inner) | Type::MutRef(inner) | Type::Optional(inner) | Type::List(inner) => {
            check_type(inner, declaration_exists, associated)
        }
        Type::Callable(callable) => callable_types(callable)
            .try_for_each(|ty| check_type(ty, declaration_exists, associated)),
        Type::Named(_) => Ok(()),
    }
}

fn remove_unavailable_dependencies(projection: &mut Projection, documents: &Documents<'_>) {
    loop {
        let owners: BTreeSet<_> = projection
            .interface
            .namespaces
            .iter()
            .flat_map(|(namespace, module)| {
                module
                    .declarations
                    .iter()
                    .filter(|(_, declaration)| {
                        !matches!(&declaration.kind, Kind::Function(_) | Kind::Macro(_))
                    })
                    .map(move |(name, _)| format!("/{namespace}/{name}"))
            })
            .collect();
        let exists = |name: &str| {
            name == DEPENDENCY_ERROR || owners.contains(name) || documents.includes_path(name)
        };
        let mut owner_removed = false;
        for (namespace, module) in &mut projection.interface.namespaces {
            module.declarations.retain(|name, declaration| {
                let check_function = |function: &Function, associated: &BTreeSet<String>| {
                    for_each_function_type(function, |ty| check_type(ty, &exists, associated))
                };
                let owner = match &mut declaration.kind {
                    Kind::Macro(_) => return true,
                    Kind::Function(function) => {
                        if let Err(reason) = check_function(function, &BTreeSet::new()) {
                            gap(
                                &mut projection.gaps,
                                &format!("/{namespace}/{name}"),
                                reason,
                            );
                            return false;
                        }
                        return true;
                    }
                    Kind::Enum(enumeration) => {
                        let path = format!("/{namespace}/{name}");
                        let associated = BTreeSet::new();
                        let check = |ty| check_type(ty, &exists, &associated);
                        if let Err(reason) = enumeration
                            .generics
                            .iter()
                            .flat_map(|generic| &generic.bounds)
                            .try_for_each(check)
                        {
                            gap(&mut projection.gaps, &path, reason);
                            owner_removed = true;
                            return false;
                        }
                        let count = enumeration.variants.len();
                        enumeration.variants.retain(|variant| {
                            if let Err(reason) = variant
                                .shape
                                .types()
                                .chain(&variant.payload_record)
                                .try_for_each(|ty| check_type(ty, &exists, &associated))
                            {
                                gap(
                                    &mut projection.gaps,
                                    &member_path(&path, &variant.name),
                                    reason,
                                );
                                return false;
                            }
                            true
                        });
                        enumeration.open |= enumeration.variants.len() != count;
                        enumeration.methods.retain(|name, method| {
                            if let Err(reason) = check_function(&method.function, &associated) {
                                gap(&mut projection.gaps, &member_path(&path, name), reason);
                                return false;
                            }
                            true
                        });
                        return true;
                    }
                    Kind::Class(owner) | Kind::Interface(owner) => owner,
                };
                let retained = prune_owner_dependencies(
                    owner,
                    (namespace, name),
                    &exists,
                    &mut projection.gaps,
                );
                owner_removed |= !retained;
                retained
            });
        }
        if !owner_removed {
            break;
        }
    }
}

fn prune_owner_dependencies(
    owner: &mut Owner,
    (namespace, name): (&str, &str),
    exists: &impl Fn(&str) -> bool,
    gaps: &mut Vec<Gap>,
) -> bool {
    if let Err(reason) = owner
        .generics
        .iter()
        .flat_map(|generic| &generic.bounds)
        .try_for_each(|ty| check_type(ty, exists, &owner.associated))
    {
        gap(gaps, &format!("/{namespace}/{name}"), reason);
        return false;
    }
    let check = |ty: &Type| check_type(ty, exists, &owner.associated);
    if let Err(reason) = owner
        .fields
        .iter()
        .map(|field| &field.ty)
        .try_for_each(check)
    {
        gap(gaps, &format!("/{namespace}/{name}"), reason);
        owner.fields.clear();
        owner.constructor = None;
    } else if let Some(constructor) = &owner.constructor
        && let Err(reason) = constructor
            .params
            .iter()
            .map(|param| &param.ty)
            .chain(&constructor.throws)
            .try_for_each(check)
    {
        gap(gaps, &format!("/{namespace}/{name}::construct"), reason);
        owner.constructor = None;
    }
    owner.methods.retain(|method_name, method| {
        if let Err(reason) = for_each_function_type(&method.function, check) {
            gap(gaps, &format!("/{namespace}/{name}::{method_name}"), reason);
            return false;
        }
        true
    });
    true
}

fn localize_type_paths(projection: &mut Projection, imports: &ExternalImports) {
    let candidates = imports.0.borrow();
    let mut by_alias = BTreeMap::<&str, Option<&str>>::new();
    for (path, aliases) in candidates.iter() {
        if aliases.len() == 1
            && let Some(alias) = aliases.first()
            && !reserved_type_name(alias)
        {
            by_alias
                .entry(alias)
                .and_modify(|target| *target = None)
                .or_insert(Some(path));
        }
    }
    for (namespace, module) in &mut projection.interface.namespaces {
        let prefix = format!("/{namespace}/");
        let by_path: BTreeMap<_, _> = by_alias
            .iter()
            .filter_map(|(&alias, &path)| {
                let path = path?;
                (!module.declarations.contains_key(alias)
                    && module
                        .imports
                        .get(alias)
                        .is_none_or(|existing| existing == path))
                .then_some((path, alias))
            })
            .collect();
        let mut localize = |ty: &mut Type, shadowed: &dyn Fn(&str) -> bool| {
            visit_type_mut(ty, &mut |name| {
                if let Some(local) = name.strip_prefix(&prefix) {
                    if !local.contains('/') && !shadowed(local) && !reserved_type_name(local) {
                        name.drain(..prefix.len());
                    }
                } else if let Some(&alias) = by_path.get(name.as_str())
                    && !shadowed(alias)
                {
                    module
                        .imports
                        .entry(alias.to_owned())
                        .or_insert_with(|| name.clone());
                    name.clear();
                    name.push_str(alias);
                }
            });
        };
        for declaration in module.declarations.values_mut() {
            match &mut declaration.kind {
                Kind::Function(function) => localize_function(function, &[], &mut localize),
                Kind::Macro(_) => {}
                Kind::Enum(enumeration) => localize_enum(enumeration, &mut localize),
                Kind::Class(owner) | Kind::Interface(owner) => {
                    let names: Vec<_> = owner
                        .generics
                        .iter()
                        .map(|generic| generic.name.clone())
                        .collect();
                    for bound in owner
                        .generics
                        .iter_mut()
                        .flat_map(|generic| &mut generic.bounds)
                        .chain(&mut owner.implements)
                    {
                        localize(bound, &|name| names.iter().any(|generic| generic == name));
                    }
                    let shadowed = |name: &str| names.iter().any(|generic| generic == name);
                    for field in &mut owner.fields {
                        localize(&mut field.ty, &shadowed);
                    }
                    if let Some(constructor) = &mut owner.constructor {
                        for ty in constructor
                            .params
                            .iter_mut()
                            .map(|param| &mut param.ty)
                            .chain(&mut constructor.throws)
                        {
                            localize(ty, &shadowed);
                        }
                    }
                    for method in owner.methods.values_mut() {
                        localize_function(&mut method.function, &names, &mut localize);
                    }
                }
            }
        }
    }
}

fn localize_enum(
    enumeration: &mut crate::Enum,
    localize: &mut impl FnMut(&mut Type, &dyn Fn(&str) -> bool),
) {
    let names: Vec<_> = enumeration
        .generics
        .iter()
        .map(|generic| generic.name.clone())
        .collect();
    let shadowed = |name: &str| names.iter().any(|generic| generic == name);
    for bound in enumeration
        .generics
        .iter_mut()
        .flat_map(|generic| &mut generic.bounds)
    {
        localize(bound, &shadowed);
    }
    for variant in &mut enumeration.variants {
        variant
            .shape
            .for_each_type_mut(|ty| localize(ty, &shadowed));
        if let Some(payload) = &mut variant.payload_record {
            localize(payload, &shadowed);
        }
    }
    for method in enumeration.methods.values_mut() {
        localize_function(&mut method.function, &names, localize);
    }
}

fn localize_function(
    function: &mut Function,
    owner: &[String],
    localize: &mut impl FnMut(&mut Type, &dyn Fn(&str) -> bool),
) {
    let names: Vec<_> = function
        .generics
        .iter()
        .map(|generic| generic.name.clone())
        .collect();
    for_each_function_type_mut(function, |ty| {
        localize(ty, &|name| {
            owner.iter().chain(&names).any(|generic| generic == name)
        });
    });
}

fn reserved_type_name(name: &str) -> bool {
    !type_name(name)
        || matches!(
            name,
            "Self"
                | "none"
                | "bool"
                | "string"
                | "char"
                | "byte"
                | "bytes"
                | "list"
                | "ref"
                | "mutable"
                | "int"
                | "uint"
                | "float"
                | "throwable"
        )
        || ["int", "uint", "float"].into_iter().any(|prefix| {
            name.strip_prefix(prefix)
                .is_some_and(|size| matches!(size, "8" | "16" | "32" | "64" | "128"))
        })
}

#[cfg(test)]
mod tests;
