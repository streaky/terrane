use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{
    Attribute, Crate, Enum, Id, Impl, Item, ItemEnum, Module, Struct, StructKind, Type as RustType,
    Use, Visibility,
};
use terrane_ir_interop::{
    binders,
    constants::AssociatedConstant,
    fields::{can_construct_record, struct_field_slots},
    public_bindings::{
        ExpressionMacro, NativeFrom, alias_parameters, expands_descendants, external_target,
        is_doc_hidden as is_hidden, is_documented_public as public, is_module, prefers_public_path,
    },
    standard::{StandardOwner, network_owner},
    traits::{InterfaceMethod, Member},
    variants::{self, Layout, Scalar},
    views::{
        BorrowedIteratorItem, borrowed_iterator_items, implements_unconditionally_copy,
        lifetime_parameters,
    },
};

use crate::rust_types::{Converter, DEPENDENCY_ERROR, ExternalImports, native_type_label};
use crate::{
    Declaration, Function, Gap, Generic, Kind, Method, Owner, Projection, RustdocDependency, Type,
    valid_ident,
};

mod descriptor_fields;
pub(crate) mod documents;
use documents::{Documents, ItemKey};
mod rust_traits;
use rust_traits::project_trait;
pub(crate) mod protocols;

/// Project the documented public paths of one crate into a Terrane interface.
/// Names are resolved by Rustdoc identity, not by the spelling in a signature.
pub fn project_rustdoc(doc: &Crate, namespace: &str) -> Result<Projection, String> {
    project_rustdoc_with_dependencies(doc, namespace, &[])
}

/// Project a facade using the supplied defining documents for its dependency edges.
/// A loaded document need not be directly visible to Terrane callers.
pub fn project_rustdoc_with_dependencies(
    doc: &Crate,
    namespace: &str,
    dependencies: &[RustdocDependency],
) -> Result<Projection, String> {
    let mut documents = Documents::new(doc, dependencies)?;
    if !namespace.split('/').all(valid_ident) {
        return Err(format!("invalid Terrane namespace {namespace:?}"));
    }
    let mut references = BTreeMap::new();
    for (slot, namespace) in documents.visible() {
        let mut ignored = Vec::new();
        let mut surface = Surface::new(&documents, &mut ignored);
        surface.walk(
            slot,
            documents.root(slot),
            &namespace[1..],
            true,
            &mut BTreeSet::new(),
        );
        references.extend(canonical_names(&surface.items, Some(slot)));
    }
    documents.set_references(references);

    let mut projection = Projection::default();
    let mut exports = Surface::new(&documents, &mut projection.gaps);
    exports.walk(0, documents.root(0), namespace, true, &mut BTreeSet::new());
    let canonical = canonical_names(&exports.items, None);
    let names = names_in_document(&documents, 0, &canonical);
    let mut foreign_names = BTreeMap::new();
    for export in exports.items.values() {
        if export.slot != 0 {
            foreign_names
                .entry(export.slot)
                .or_insert_with(|| names_in_document(&documents, export.slot, &canonical));
        }
    }
    let imports = ExternalImports::default();
    for namespace in &exports.modules {
        projection
            .interface
            .namespaces
            .entry(namespace.clone())
            .or_default();
    }
    for (path, export) in &exports.items {
        let doc = documents.document(export.slot);
        let doc_names = if export.slot == 0 {
            &names
        } else {
            &foreign_names[&export.slot]
        };
        let converter = Converter::new(doc, doc_names).with_documents(&documents, &imports);
        let kind = match &export.item.inner {
            ItemEnum::Function(_) => {
                project_function(&converter, export.item, false).map(Kind::Function)
            }
            ItemEnum::Struct(_) | ItemEnum::Trait(_) if canonical[&export.key()] != *path => {
                Err(format!(
                    "public type re-export alias of {} has no interface representation",
                    canonical[&export.key()]
                ))
            }
            ItemEnum::Struct(structure) => project_struct(
                doc,
                &converter,
                export.item.id,
                structure,
                path,
                exports.gaps,
            )
            .map(Kind::Class),
            ItemEnum::Trait(trait_) => {
                project_trait(doc, &converter, export.item.id, trait_, path, exports.gaps)
                    .map(Kind::Interface)
            }
            ItemEnum::Enum(enumeration) => {
                report_enum_gaps(doc, export.item, enumeration, path, exports.gaps);
                continue;
            }
            ItemEnum::TypeAlias(alias) => Err(alias_parameters(alias)
                .flatten()
                .find(|parameter| parameter.default.is_some())
                .map_or_else(
                    || "unsupported public Rust type alias".to_owned(),
                    |parameter| format!(
                        "public Rust type alias default for `{}` has no interface representation",
                        parameter.name
                    ),
                )),
            _ => Err(format!(
                "unsupported public Rust {}",
                item_kind(export.item)
            )),
        };
        match kind {
            Ok(kind) => {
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
            Err(reason) => gap(exports.gaps, path, reason),
        }
    }
    protocols::project_deref_receivers(doc, &names, &mut projection.interface);
    remove_unavailable_dependencies(&mut projection, &documents);
    rust_traits::finish_impl_edges(&documents, &canonical, &mut projection);
    localize_type_paths(&mut projection, &imports);
    projection
        .gaps
        .sort_unstable_by(|a, b| (&a.path, &a.reason).cmp(&(&b.path, &b.reason)));
    projection.gaps.dedup();
    Ok(projection)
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
            || !matches!(&export.item.inner, ItemEnum::Struct(_) | ItemEnum::Trait(_))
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

// The interface schema has no enum declaration or enum operations. Keep the
// native evidence in the report rather than turning variants into class methods.
fn report_enum_gaps(doc: &Crate, item: &Item, enumeration: &Enum, path: &str, gaps: &mut Vec<Gap>) {
    let openness = if variants::exhaustive(enumeration, &item.attrs) {
        "closed"
    } else {
        "open"
    };
    let generics = if enumeration.generics.params.is_empty() {
        ""
    } else {
        " with owner generics"
    };
    let mut reason = format!("interface model cannot represent a {openness} Rust enum{generics}");
    if variants::is_comparable(enumeration, &doc.index, &doc.paths) {
        reason.push_str("; native value equality via PartialEq is not represented");
    }
    if variants::is_copyable(enumeration, &doc.index, &doc.paths) {
        reason.push_str("; native Copy capability is not represented");
    } else if terrane_ir_interop::traits::declared_impls_of(
        &enumeration.impls,
        &doc.index,
        &doc.paths,
        "core::clone::Clone",
    )
    .next()
    .is_some()
    {
        reason.push_str("; documented native Clone capability is not represented");
    }
    gap(gaps, path, reason);
    for (_, name, layout) in variants::documented_variants(enumeration, &doc.index) {
        let reason = match layout {
            Layout::Unit => "interface model cannot represent a unit variant".to_owned(),
            Layout::Single(field) => match variants::single_field(field, &doc.index) {
                Ok(ty) => single_payload_gap(doc, ty),
                Err(error) => error.reason().to_owned(),
            },
            layout @ Layout::Positional(fields) => layout
                .fields()
                .find_map(|slot| slot.resolve(&doc.index).err())
                .map_or_else(
                    || format!("interface model cannot represent a positional payload with {} ordered fields", fields.len()),
                    |error| error.reason().to_owned(),
                ),
            Layout::Named { stripped: true, .. } => "payload enum variant has stripped named fields".to_owned(),
            layout @ Layout::Named { .. } => named_payload_gap(doc, layout),
        };
        gap(gaps, &format!("{path}::{name}"), reason);
    }
}

fn single_payload_gap(doc: &Crate, ty: &RustType) -> String {
    use std::fmt::Write as _;

    if let Some(scalar) = variants::owned_scalar(ty, &doc.paths) {
        let scalar = match scalar {
            Scalar::String => "string",
            Scalar::Bytes => "bytes",
        };
        return format!(
            "interface model cannot represent a single positional {scalar} payload and its consuming extraction"
        );
    }
    if let RustType::Generic(name) = ty {
        return format!(
            "interface model cannot bind a single positional variant field to the owner generic `{name}`"
        );
    }
    if is_native_option(doc, ty) {
        return "interface model cannot represent an optional single positional payload".to_owned();
    }
    if matches!(ty, RustType::Tuple(fields) if fields.is_empty()) {
        return "interface model cannot represent a single positional payload of native unit type"
            .to_owned();
    }
    let mut reason =
        "interface model cannot represent a single positional payload and its consuming extraction"
            .to_owned();
    // Trait declarations are evidence of a possible native conversion, not
    // proof that the complete compiler projection of this enum succeeds.
    let conversions = variants::boundary_conversions(ty, &doc.index, &doc.paths);
    if let Some(scalar) = conversions.constructor() {
        write!(reason, "; native constructor conversion from {scalar:?}")
            .expect("writing cannot fail");
    }
    if let Some((scalar, edge)) = conversions.extraction() {
        write!(
            reason,
            "; native extraction conversion to {scalar:?} via {edge:?}"
        )
        .expect("writing cannot fail");
    }
    reason
}

fn named_payload_gap(doc: &Crate, layout: Layout<'_>) -> String {
    use std::fmt::Write as _;
    let mut reason = "interface model cannot represent a named payload".to_owned();
    for slot in layout.fields() {
        let field = match slot.resolve(&doc.index) {
            Ok(item) => item,
            Err(error) => return error.reason().to_owned(),
        };
        let name = field.name.expect("named field has a name");
        write!(reason, " with field `{name}`").expect("writing cannot fail");
        match field.ty {
            RustType::Generic(name) => {
                write!(reason, " bound to owner generic `{name}`").expect("writing cannot fail")
            }
            ty if is_native_option(doc, ty) => reason.push_str(" of native Option type"),
            _ => {}
        }
    }
    reason
}

fn is_native_option(doc: &Crate, ty: &RustType) -> bool {
    matches!(ty, RustType::ResolvedPath(path) if doc.paths.get(&path.id).is_some_and(|summary| {
        StandardOwner::from_path(summary.path.iter().map(String::as_str)) == Some(StandardOwner::Option)
    }))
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
    gaps: &'g mut Vec<Gap>,
}

impl<'a> Surface<'a, '_> {
    fn new<'g>(documents: &'g Documents<'a>, gaps: &'g mut Vec<Gap>) -> Surface<'a, 'g> {
        Surface {
            documents,
            modules: BTreeSet::new(),
            items: BTreeMap::new(),
            gaps,
        }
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
            if !valid_ident(&name) {
                gap(
                    self.gaps,
                    &path,
                    "Rust export name has no Terrane identifier representation",
                );
                continue;
            }
            let mut module = None;
            let mut declaration = None;
            let mut module_collision = false;
            let mut declaration_collision = false;
            let mut type_declaration = false;
            for mut export in exports.into_values() {
                export.direct &= direct;
                if let Some(macro_) = ExpressionMacro::declaration(export.item) {
                    gap(
                        self.gaps,
                        &format!("/{}/{name}", macro_.namespace(namespace)),
                        macro_.interface_gap(),
                    );
                } else if is_module(export.item) {
                    module_collision |= module.replace(export).is_some();
                } else {
                    type_declaration |=
                        rust_namespace(self.documents.document(export.slot), export.item) & 0b001
                            != 0;
                    declaration_collision |= declaration.replace(export).is_some();
                }
            }
            // A module and a value use different Terrane maps. Native type-slot
            // ambiguity still suppresses the competing module and declaration.
            let native_collision = module.is_some() && type_declaration;
            if module_collision || declaration_collision || native_collision {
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
                self.items.insert(path, export);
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
                    if public(child) {
                        glob.push(import);
                    }
                    continue;
                }
                let resolved = self.resolve_import(slot, import);
                *explicit.entry(&import.name).or_default() |= match resolved {
                    Ok((source, target)) => rust_namespace(self.documents.document(source), target),
                    Err(_) => 0b111, // The unknown binding must not be replaced with a glob guess.
                };
                if !public(child) {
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
                    result => {
                        if result.is_err()
                            && let Some(macro_) = ExpressionMacro::reexport(doc, import)
                        {
                            gap(
                                self.gaps,
                                &format!("/{}/{}", macro_.namespace(namespace), import.name),
                                macro_.interface_gap(),
                            );
                        } else {
                            let reason = result.err().unwrap_or_else(|| {
                                "re-export target is not documented as public".into()
                            });
                            gap(self.gaps, &format!("/{namespace}/{}", import.name), reason);
                        }
                    }
                }
            } else {
                if let Some(name) = child.name.as_deref() {
                    *explicit.entry(name).or_default() |= rust_namespace(doc, child);
                }
                if !public_binding(child) {
                    continue;
                }
                if let Some(name) = child.name.as_deref() {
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
                } else {
                    gap(
                        self.gaps,
                        &format!("/{namespace}"),
                        "nameless public Rust module item",
                    );
                }
            }
        }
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
                add_export(&mut direct, &name, export);
            }
        }
        globs.remove(&(slot, item.id));
        direct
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
    public(item) && !matches!(&item.inner, ItemEnum::Module(module) if module.is_stripped)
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
                    .is_some_and(public)
            }) =>
        {
            0b011
        }
        ItemEnum::Function(_) | ItemEnum::Constant { .. } | ItemEnum::Static(_) => 0b010,
        ItemEnum::Macro(_) | ItemEnum::ProcMacro(_) => 0b100,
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

fn project_struct<'a>(
    doc: &'a Crate,
    converter: &Converter<'a>,
    id: Id,
    structure: &Struct,
    path: &str,
    gaps: &mut Vec<Gap>,
) -> Result<Owner, String> {
    let converter = converter.with_owner(id);
    descriptor_fields::report(doc, &converter, structure, path, gaps);
    let generics = match converter.generics(&structure.generics) {
        Ok(generics) => generics,
        Err(reason) => {
            // An omitted class can still have a public constant on one applied owner.
            for implementation in
                structure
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
                    if public(member)
                        && let Some(constant) = AssociatedConstant::of(implementation, member)
                    {
                        report_associated_constant(doc, constant, path, gaps);
                    }
                }
            }
            return Err(
                unrepresentable_native_view(doc, id, structure).map_or(reason, str::to_owned)
            );
        }
    };
    let mut owner = Owner {
        generics,
        ..Owner::default()
    };
    let mut methods = BTreeMap::new();
    let mut origins = Vec::new();
    let mut conversions = Vec::new();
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
                id,
                &mut owner,
                implementation,
                path,
                gaps,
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
            let Some(member) = member_item(doc, member_id, path, gaps) else {
                continue;
            };
            if !public(member) {
                continue;
            }
            if let Some(constant) = AssociatedConstant::of(implementation, member) {
                report_associated_constant(doc, constant, path, gaps);
                continue;
            }
            let Some(name) = valid_member_name(member, path, gaps) else {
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
    let shadowed =
        !NativeFrom::offers_checked_fallback(true, owner.methods.keys().map(String::as_str));
    if !conversions.is_empty() && (shadowed || conversions.len() > 1) {
        let mut sources = conversions
            .into_iter()
            .map(|source| {
                let ownership = if matches!(source, RustType::BorrowedRef { .. }) {
                    "borrowed"
                } else {
                    "owned"
                };
                let source = crate::rust_types::native_type_label(doc, source);
                format!("{ownership} `{source}`")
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
    protocols::project_endpoint_adaptations(&mut owner, path, gaps);
    Ok(owner)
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

fn member_item<'a>(doc: &'a Crate, id: &Id, path: &str, gaps: &mut Vec<Gap>) -> Option<&'a Item> {
    let member = doc.index.get(id);
    if member.is_none() {
        gap(
            gaps,
            path,
            "associated item is missing from the Rustdoc index",
        );
    }
    member
}

fn valid_member_name<'a>(item: &'a Item, path: &str, gaps: &mut Vec<Gap>) -> Option<&'a str> {
    match item.name.as_deref() {
        Some(name) if valid_ident(name) => Some(name),
        Some(name) => {
            gap(
                gaps,
                &member_path(path, name),
                "Rust member name has no Terrane identifier representation",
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
    }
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
                    .filter_map(move |(name, declaration)| {
                        (!matches!(&declaration.kind, Kind::Function(_)))
                            .then(|| format!("/{namespace}/{name}"))
                    })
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
                    Kind::Class(owner) | Kind::Interface(owner) => owner,
                };
                if let Err(reason) = owner
                    .generics
                    .iter()
                    .flat_map(|generic| &generic.bounds)
                    .try_for_each(|ty| check_type(ty, &exists, &owner.associated))
                {
                    gap(
                        &mut projection.gaps,
                        &format!("/{namespace}/{name}"),
                        reason,
                    );
                    owner_removed = true;
                    return false;
                }
                owner.methods.retain(|method_name, method| {
                    if let Err(reason) = check_function(&method.function, &owner.associated) {
                        gap(
                            &mut projection.gaps,
                            &member_path(&format!("/{namespace}/{name}"), method_name),
                            reason,
                        );
                        return false;
                    }
                    true
                });
                true
            });
        }
        if !owner_removed {
            break;
        }
    }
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
                    for method in owner.methods.values_mut() {
                        localize_function(&mut method.function, &names, &mut localize);
                    }
                }
            }
        }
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
    matches!(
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
    ) || ["int", "uint", "float"].into_iter().any(|prefix| {
        name.strip_prefix(prefix)
            .is_some_and(|size| matches!(size, "8" | "16" | "32" | "64" | "128"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustdoc_types::{
        Abi, Function as RustFunction, FunctionHeader, FunctionSignature, GenericArg, GenericArgs,
        GenericParamDef, GenericParamDefKind, Generics, Path, Target,
    };

    fn item(id: u32, name: &str, visibility: Visibility, inner: ItemEnum) -> Item {
        Item {
            id: Id(id),
            crate_id: 0,
            name: Some(name.into()),
            span: None,
            visibility,
            docs: None,
            links: Default::default(),
            attrs: Vec::new(),
            deprecation: None,
            const_stability: None,
            stability: None,
            inner,
        }
    }

    fn public_item(id: u32, name: &str, inner: ItemEnum) -> Item {
        item(id, name, Visibility::Public, inner)
    }

    fn module(id: u32, name: &str, visibility: Visibility, items: &[u32]) -> Item {
        let is_stripped = visibility == Visibility::Default;
        item(
            id,
            name,
            visibility,
            ItemEnum::Module(Module {
                is_crate: id == 0,
                items: items.iter().copied().map(Id).collect(),
                is_stripped,
            }),
        )
    }

    fn document(items: impl IntoIterator<Item = Item>) -> Crate {
        Crate {
            root: Id(0),
            crate_version: None,
            includes_private: true,
            index: items.into_iter().map(|item| (item.id, item)).collect(),
            paths: Default::default(),
            external_crates: Default::default(),
            target: Target {
                triple: "x86_64-unknown-linux-gnu".into(),
                target_features: Vec::new(),
            },
            format_version: rustdoc_types::FORMAT_VERSION,
        }
    }

    fn generics(name: Option<&str>) -> Generics {
        Generics {
            params: name
                .into_iter()
                .map(|name| GenericParamDef {
                    name: name.into(),
                    kind: GenericParamDefKind::Type {
                        bounds: Vec::new(),
                        default: None,
                        is_synthetic: false,
                    },
                })
                .collect(),
            where_predicates: Vec::new(),
        }
    }

    fn named_type(id: u32, name: &str, arg: Option<RustType>) -> RustType {
        RustType::ResolvedPath(Path {
            path: name.into(),
            id: Id(id),
            args: arg.map(|ty| {
                Box::new(GenericArgs::AngleBracketed {
                    args: vec![GenericArg::Type(ty)],
                    constraints: Vec::new(),
                })
            }),
        })
    }

    fn function(output: Option<RustType>) -> ItemEnum {
        ItemEnum::Function(RustFunction {
            sig: FunctionSignature {
                inputs: Vec::new(),
                output,
                is_c_variadic: false,
            },
            generics: generics(None),
            header: FunctionHeader {
                is_const: false,
                is_unsafe: false,
                is_async: false,
                abi: Abi::Rust,
            },
            has_body: true,
            default_unstable: None,
        })
    }

    fn structure(parameter: Option<&str>, impls: &[u32]) -> ItemEnum {
        ItemEnum::Struct(Struct {
            kind: StructKind::Plain {
                fields: Vec::new(),
                has_stripped_fields: true,
            },
            generics: generics(parameter),
            impls: impls.iter().copied().map(Id).collect(),
        })
    }

    fn import(id: u32, name: &str, source: &str, target: u32, is_glob: bool) -> Item {
        public_item(
            id,
            name,
            ItemEnum::Use(Use {
                source: source.into(),
                name: name.into(),
                id: Some(Id(target)),
                is_glob,
            }),
        )
    }

    #[test]
    fn foreign_globs_respect_visibility_shadowing_and_document_local_ids() {
        use rustdoc_types::{ExternalCrate, ItemKind, ItemSummary};

        let mut facade = document([
            module(0, "facade", Visibility::Public, &[1, 2, 3, 4]),
            import(1, "left", "left", 21, true),
            import(2, "right", "right", 22, true),
            item(3, "Blocked", Visibility::Default, structure(None, &[])),
            import(4, "Renamed", "left::Original", 23, false),
        ]);
        let graph = [(1, "left"), (2, "right")].map(|(crate_id, name)| {
            facade.external_crates.insert(
                crate_id,
                ExternalCrate {
                    name: name.into(),
                    html_root_url: None,
                    path: format!("{name}.rlib").into(),
                },
            );
            facade.paths.insert(
                Id(20 + crate_id),
                ItemSummary {
                    crate_id,
                    path: vec![name.into()],
                    kind: ItemKind::Module,
                },
            );
            let mut dependency = document([
                module(0, name, Visibility::Public, &[1, 2, 3, 4]),
                public_item(1, "Clash", structure(None, &[])),
                public_item(2, "Blocked", structure(None, &[])),
                item(3, "Private", Visibility::Default, structure(None, &[])),
                public_item(
                    4,
                    if name == "left" {
                        "Original"
                    } else {
                        "Visible"
                    },
                    structure(None, &[]),
                ),
            ]);
            dependency.paths.insert(
                Id(0),
                ItemSummary {
                    crate_id: 0,
                    path: vec![name.into()],
                    kind: ItemKind::Module,
                },
            );
            if name == "left" {
                let definition = ItemSummary {
                    crate_id: 0,
                    path: vec![name.into(), "Original".into()],
                    kind: ItemKind::Struct,
                };
                dependency.paths.insert(Id(4), definition.clone());
                facade.paths.insert(
                    Id(23),
                    ItemSummary {
                        crate_id,
                        ..definition
                    },
                );
            }
            RustdocDependency {
                crate_id,
                document: dependency,
                namespace: None,
            }
        });

        let without_documents = project_rustdoc(&facade, "api").unwrap();
        assert!(
            without_documents.interface.namespaces["api"]
                .declarations
                .is_empty()
        );
        assert!(without_documents.gaps.iter().any(|gap| {
            gap.path == "/api/*" && gap.reason.contains("defining document required")
        }));

        let projected = project_rustdoc_with_dependencies(&facade, "api", &graph).unwrap();
        let root = &projected.interface.namespaces["api"];
        assert_eq!(
            root.declarations
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["Original", "Visible"],
        );
        assert_eq!(
            projected
                .gaps
                .iter()
                .map(|gap| (gap.path.as_str(), gap.reason.as_str()))
                .collect::<Vec<_>>(),
            [
                (
                    "/api/Clash",
                    "multiple Rust exports collide at this Terrane name"
                ),
                (
                    "/api/Renamed",
                    "public type re-export alias of /api/Original has no interface representation"
                ),
            ],
        );
    }

    #[test]
    fn public_paths_preserve_identity_and_glob_shadowing() {
        let doc = document([
            module(0, "native", Visibility::Public, &[1, 2, 3, 4, 5, 6, 7]),
            module(1, "schema", Visibility::Public, &[8]),
            module(2, "hidden", Visibility::Default, &[9, 10, 11]),
            import(3, "Renamed", "schema::Record", 8, false),
            import(4, "hidden", "hidden", 2, true),
            item(5, "blocked", Visibility::Default, function(None)),
            public_item(6, "read", function(Some(named_type(8, "Renamed", None)))),
            public_item(7, "Collision", function(None)),
            public_item(8, "Record", structure(None, &[])),
            public_item(9, "Revealed", structure(None, &[])),
            public_item(10, "blocked", function(None)),
            public_item(11, "Collision", structure(None, &[])),
        ]);
        let projected = project_rustdoc(&doc, "api").unwrap();
        assert_eq!(
            projected
                .interface
                .namespaces
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["api", "api/schema"]
        );
        let root = &projected.interface.namespaces["api"];
        assert_eq!(
            root.declarations
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["Revealed", "read"]
        );
        let Kind::Function(read) = &root.declarations["read"].kind else {
            panic!("expected function")
        };
        assert_eq!(read.result, Some(Type::Named("/api/schema/Record".into())));
        assert_eq!(
            projected
                .gaps
                .iter()
                .map(|gap| gap.path.as_str())
                .collect::<Vec<_>>(),
            ["/api/Collision", "/api/Renamed"]
        );
    }

    fn inherent(id: u32, parameter: Option<&str>, target: RustType, members: &[u32]) -> Item {
        item(
            id,
            "",
            Visibility::Default,
            ItemEnum::Impl(Impl {
                is_unsafe: false,
                generics: generics(parameter),
                provided_trait_methods: Vec::new(),
                trait_: None,
                for_: target,
                items: members.iter().copied().map(Id).collect(),
                is_negative: false,
                is_synthetic: false,
                blanket_impl: None,
            }),
        )
    }

    #[test]
    fn uniform_impl_renaming_skips_private_and_specialized() {
        let doc = document([
            module(0, "native", Visibility::Public, &[1]),
            public_item(1, "Handle", structure(Some("T"), &[2, 3])),
            inherent(
                2,
                Some("U"),
                named_type(1, "Handle", Some(RustType::Generic("U".into()))),
                &[4, 5],
            ),
            inherent(
                3,
                None,
                named_type(1, "Handle", Some(RustType::Primitive("u32".into()))),
                &[6],
            ),
            public_item(4, "value", function(Some(RustType::Generic("U".into())))),
            item(5, "secret", Visibility::Default, function(None)),
            public_item(6, "only_u32", function(None)),
        ]);
        let projected = project_rustdoc(&doc, "api").unwrap();
        let Kind::Class(owner) = &projected.interface.namespaces["api"].declarations["Handle"].kind
        else {
            panic!("expected opaque class");
        };
        assert_eq!(
            owner.methods.keys().map(String::as_str).collect::<Vec<_>>(),
            ["value"]
        );
        assert_eq!(
            owner.methods["value"].function.result,
            Some(Type::Named("T".into()))
        );
        assert_eq!(projected.gaps.len(), 1);
        assert_eq!(projected.gaps[0].path, "/api/Handle::only_u32");
    }

    #[test]
    fn inherited_result_uses_declaring_trait_slot() {
        let base = Path {
            path: "Base".into(),
            id: Id(1),
            args: None,
        };
        let trait_ = |items, bounds| {
            ItemEnum::Trait(rustdoc_types::Trait {
                is_auto: false,
                is_unsafe: false,
                is_dyn_compatible: false,
                items,
                generics: generics(None),
                bounds,
                implementations: Vec::new(),
            })
        };
        let mut get = function(Some(RustType::QualifiedPath {
            name: "Output".into(),
            args: None,
            self_type: Box::new(RustType::Generic("Self".into())),
            trait_: Some(base.clone()),
        }));
        let ItemEnum::Function(method) = &mut get else {
            unreachable!()
        };
        method
            .sig
            .inputs
            .push(("self".into(), RustType::Generic("Self".into())));
        let mut doc = document([
            module(0, "native", Visibility::Public, &[1, 2]),
            public_item(1, "Base", trait_(vec![Id(3), Id(4)], Vec::new())),
            public_item(
                2,
                "Derived",
                trait_(
                    Vec::new(),
                    vec![rustdoc_types::GenericBound::TraitBound {
                        trait_: base,
                        generic_params: Vec::new(),
                        modifier: rustdoc_types::TraitBoundModifier::None,
                    }],
                ),
            ),
            item(3, "get", Visibility::Default, get),
            item(
                4,
                "Output",
                Visibility::Default,
                ItemEnum::AssocType {
                    generics: generics(None),
                    bounds: Vec::new(),
                    type_: None,
                    default_unstable: None,
                },
            ),
        ]);
        doc.paths.insert(
            Id(1),
            rustdoc_types::ItemSummary {
                crate_id: 0,
                path: vec!["native".into(), "Base".into()],
                kind: rustdoc_types::ItemKind::Trait,
            },
        );
        let projected = project_rustdoc(&doc, "api").unwrap();
        let Kind::Interface(derived) =
            &projected.interface.namespaces["api"].declarations["Derived"].kind
        else {
            panic!("expected Derived interface")
        };
        assert_eq!(derived.associated, BTreeSet::from(["Output".into()]));
        assert_eq!(
            derived.methods["get"].function.result,
            Some(Type::Associated(
                Box::new(Type::Named("Self".into())),
                "Output".into()
            ))
        );
    }
}
