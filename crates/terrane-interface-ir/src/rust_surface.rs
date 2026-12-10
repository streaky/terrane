use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{
    Attribute, Crate, Enum, Id, Impl, Item, ItemEnum, Module, Struct, StructKind, Trait,
    Type as RustType, Use, Visibility,
};
use terrane_ir_interop::{
    associated::{self, SlotError, TraitEquations},
    binders,
    fields::{FieldInteger, optional_descriptor_payload, struct_field_slots},
    standard::StandardOwner,
    variants::{self, Layout, Scalar},
};

use crate::rust_types::{Converter, native_type_label};
use crate::{
    Declaration, Function, Gap, Generic, Kind, Method, Owner, Projection, Type, valid_ident,
};

/// Project the documented public paths of one crate into a Terrane interface.
/// Names are resolved by Rustdoc identity, not by the spelling in a signature.
pub fn project_rustdoc(doc: &Crate, namespace: &str) -> Result<Projection, String> {
    if doc.format_version != rustdoc_types::FORMAT_VERSION {
        return Err(format!(
            "unsupported Rustdoc format version {}; expected {}",
            doc.format_version,
            rustdoc_types::FORMAT_VERSION
        ));
    }
    if !namespace.split('/').all(valid_ident) {
        return Err(format!("invalid Terrane namespace {namespace:?}"));
    }
    let Some(root) = doc.index.get(&doc.root) else {
        return Err("Rustdoc root item is missing".into());
    };
    if !matches!(&root.inner, ItemEnum::Module(module) if module.is_crate) {
        return Err("Rustdoc root is not a crate module".into());
    }

    let mut projection = Projection::default();
    let mut exports = Surface {
        doc,
        crate_id: root.crate_id,
        modules: BTreeSet::new(),
        items: BTreeMap::new(),
        gaps: &mut projection.gaps,
    };
    exports.walk(root, namespace, true, &mut BTreeSet::new());

    // A second class/interface declaration would invent a second nominal identity.
    // Prefer the definition's public path to a re-export; break ties by path.
    let mut canonical = BTreeMap::new();
    for (path, export) in &exports.items {
        if matches!(&export.item.inner, ItemEnum::Struct(_) | ItemEnum::Trait(_)) {
            let rank = (!export.direct, path.as_str());
            canonical
                .entry(export.item.id)
                .and_modify(|current| {
                    if rank < *current {
                        *current = rank;
                    }
                })
                .or_insert(rank);
        }
    }
    let names = canonical
        .into_iter()
        .map(|(id, (_, path))| (id, path.to_owned()))
        .collect();
    let converter = Converter::new(doc, &names);
    for namespace in &exports.modules {
        projection
            .interface
            .namespaces
            .entry(namespace.clone())
            .or_default();
    }
    for (path, export) in &exports.items {
        let kind = match &export.item.inner {
            ItemEnum::Function(_) => {
                project_function(&converter, export.item, false).map(Kind::Function)
            }
            ItemEnum::Struct(_) | ItemEnum::Trait(_) if names[&export.item.id] != *path => {
                Err(format!(
                    "public type re-export alias of {} has no interface representation",
                    names[&export.item.id]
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
    remove_unavailable_dependencies(&mut projection);
    localize_type_paths(&mut projection);
    projection
        .gaps
        .sort_unstable_by(|a, b| (&a.path, &a.reason).cmp(&(&b.path, &b.reason)));
    projection.gaps.dedup();
    Ok(projection)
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
    gap(
        gaps,
        path,
        format!("interface model cannot represent a {openness} Rust enum{generics}"),
    );
    for id in &enumeration.variants {
        let Some(variant) = doc.index.get(id) else {
            continue;
        };
        let (Some(name), ItemEnum::Variant(data)) = (&variant.name, &variant.inner) else {
            continue;
        };
        let reason = match Layout::classify(&data.kind) {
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
    item: &'a Item,
    direct: bool,
    docs: Option<&'a str>,
}

type Exports<'a> = BTreeMap<String, BTreeMap<Id, Export<'a>>>;

struct Surface<'a, 'g> {
    doc: &'a Crate,
    crate_id: u32,
    modules: BTreeSet<String>,
    items: BTreeMap<String, Export<'a>>,
    gaps: &'g mut Vec<Gap>,
}

impl<'a> Surface<'a, '_> {
    fn walk(&mut self, item: &'a Item, namespace: &str, direct: bool, parents: &mut BTreeSet<Id>) {
        if !parents.insert(item.id) {
            gap(
                self.gaps,
                &format!("/{namespace}"),
                "recursive public module re-export",
            );
            return;
        }
        self.modules.insert(namespace.to_owned());
        for (name, exports) in self.children(item, namespace, &mut BTreeSet::new()) {
            let path = format!("/{namespace}/{name}");
            if !valid_ident(&name) {
                gap(
                    self.gaps,
                    &path,
                    "Rust export name has no Terrane identifier representation",
                );
            } else if exports.len() > 1 {
                gap(
                    self.gaps,
                    &path,
                    "multiple Rust exports collide at this Terrane name",
                );
            } else if let Some(mut export) = exports.into_values().next() {
                export.direct &= direct;
                if matches!(&export.item.inner, ItemEnum::Module(_)) {
                    self.walk(export.item, &path[1..], export.direct, parents);
                } else {
                    self.items.insert(path, export);
                }
            }
        }
        parents.remove(&item.id);
    }

    fn children(
        &mut self,
        item: &'a Item,
        namespace: &str,
        globs: &mut BTreeSet<Id>,
    ) -> Exports<'a> {
        let ItemEnum::Module(Module { items, .. }) = &item.inner else {
            return BTreeMap::new();
        };
        if !globs.insert(item.id) {
            // A cycle of glob imports contributes no new names on this branch.
            return BTreeMap::new();
        }
        let mut direct = Exports::new();
        let mut glob = Vec::new();
        let mut explicit = BTreeMap::<&str, u8>::new();
        for id in items {
            let Some(child) = self.doc.index.get(id) else {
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
                let resolved = self.resolve_import(import);
                *explicit.entry(&import.name).or_default() |= match resolved {
                    Ok(target) => rust_namespace(self.doc, target),
                    Err(_) => 0b111, // The unknown binding must not be replaced with a glob guess.
                };
                if !public(child) {
                    continue;
                }
                match resolved {
                    Ok(target) if public(target) => add_export(
                        &mut direct,
                        &import.name,
                        Export {
                            item: target,
                            direct: false,
                            docs: child.docs.as_deref(),
                        },
                    ),
                    result => {
                        let reason = result
                            .err()
                            .unwrap_or("re-export target is not documented as public");
                        gap(self.gaps, &format!("/{namespace}/{}", import.name), reason);
                    }
                }
            } else {
                if let Some(name) = child.name.as_deref() {
                    *explicit.entry(name).or_default() |= rust_namespace(self.doc, child);
                }
                if !public(child)
                    || matches!(&child.inner, ItemEnum::Module(module) if module.is_stripped)
                {
                    continue;
                }
                if let Some(name) = child.name.as_deref() {
                    if child.crate_id == self.crate_id {
                        add_export(
                            &mut direct,
                            name,
                            Export {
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
            let target = match self.resolve_import(import) {
                Ok(target) if matches!(&target.inner, ItemEnum::Module(_)) => target,
                result => {
                    let reason = result
                        .err()
                        .unwrap_or("glob re-export is not from a local module");
                    gap(
                        self.gaps,
                        &format!("/{namespace}/{}::*", import.source),
                        reason,
                    );
                    continue;
                }
            };
            for (name, imports) in self.children(target, namespace, globs) {
                for mut export in imports.into_values() {
                    // Only the type slot of a struct is projected; its possible value
                    // slot can still shadow a glob-imported function.
                    let slots = if matches!(&export.item.inner, ItemEnum::Struct(_)) {
                        0b001
                    } else {
                        rust_namespace(self.doc, export.item)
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
        globs.remove(&item.id);
        direct
    }

    fn resolve_import(&self, import: &Use) -> Result<&'a Item, &'static str> {
        let mut id = import.id.ok_or("re-export does not identify a Rust item")?;
        let mut visited = BTreeSet::new();
        loop {
            if !visited.insert(id) {
                return Err("recursive Rust re-export chain");
            }
            if self
                .doc
                .paths
                .get(&id)
                .is_some_and(|summary| summary.crate_id != self.crate_id)
            {
                return Err("external Rust re-export is not projected");
            }
            let target = self
                .doc
                .index
                .get(&id)
                .ok_or("re-export target is missing from the Rustdoc index")?;
            if target.crate_id != self.crate_id {
                return Err("external Rust re-export is not projected");
            }
            if let ItemEnum::Use(next) = &target.inner {
                if next.is_glob {
                    return Err("re-export target is a wildcard import, not a named item");
                }
                id = next.id.ok_or("re-export does not identify a Rust item")?;
            } else {
                return Ok(target);
            }
        }
    }
}

fn add_export<'a>(exports: &mut Exports<'a>, name: &str, export: Export<'a>) {
    if let Some(targets) = exports.get_mut(name) {
        targets
            .entry(export.item.id)
            .and_modify(|current| {
                if (export.direct, export.docs) > (current.direct, current.docs) {
                    *current = export;
                }
            })
            .or_insert(export);
    } else {
        exports.insert(name.to_owned(), BTreeMap::from([(export.item.id, export)]));
    }
}

fn rust_namespace(doc: &Crate, item: &Item) -> u8 {
    // An accessible tuple/unit struct constructor also occupies the value namespace.
    let constructible = |item: &Item| !item.attrs.contains(&Attribute::NonExhaustive);
    match &item.inner {
        ItemEnum::Struct(Struct {
            kind: StructKind::Unit,
            ..
        }) if constructible(item) => 0b011,
        ItemEnum::Struct(Struct {
            kind: kind @ StructKind::Tuple(_),
            ..
        }) if constructible(item)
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

fn is_hidden(item: &Item) -> bool {
    item.attrs
        .iter()
        .any(|attr| matches!(attr, Attribute::Other(text) if text == "#[doc(hidden)]"))
}

fn public(item: &Item) -> bool {
    matches!(item.visibility, Visibility::Public) && !is_hidden(item)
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

fn report_struct_field_gaps(
    doc: &Crate,
    converter: &Converter<'_>,
    structure: &Struct,
    path: &str,
    gaps: &mut Vec<Gap>,
) {
    use std::fmt::Write as _;

    let mut has_public_fields = false;
    for slot in struct_field_slots(&structure.kind) {
        let Some(id) = slot.id else { continue };
        let Some(field) = doc.index.get(&id) else {
            has_public_fields = true;
            gap(gaps, path, "struct field is missing from the Rustdoc index");
            continue;
        };
        if !public(field) {
            continue;
        }
        has_public_fields = true;
        let (Some(native), ItemEnum::StructField(ty)) = (&field.name, &field.inner) else {
            gap(
                gaps,
                path,
                "struct field has no native declaration identity",
            );
            continue;
        };
        let ordinal_name = slot.ordinal_name();
        let key = ordinal_name.as_deref().unwrap_or(native);
        let mut reason = match slot.ordinal {
            Some(ordinal) => format!("public field at native tuple index {ordinal}"),
            None => format!("public field with native name `{native}`"),
        };
        if let RustType::Primitive(name) = ty {
            match FieldInteger::classify(name) {
                Some(FieldInteger::FixedWidth(spelling)) => {
                    write!(reason, " of native type `{name}` ({spelling})").unwrap();
                }
                Some(FieldInteger::TargetSized) => {
                    write!(reason, " of target-sized native type `{name}`").unwrap();
                }
                None => {}
            }
        } else if let Some(name) = optional_target_sized_field(doc, field, ty) {
            write!(
                reason,
                " with optional target-sized native `{name}` payload"
            )
            .unwrap();
        } else if let Some(shape) = converter.collection_shape(ty) {
            write!(reason, " with native shape {shape}").unwrap();
        }
        reason.push_str(" is omitted from the opaque class");
        gaps.push(Gap {
            path: format!("{path}::{key}"),
            reason,
        });
    }
    if has_public_fields {
        gap(
            gaps,
            path,
            "public fields are omitted from the opaque class",
        );
    }
}

fn optional_target_sized_field<'a>(doc: &Crate, field: &Item, ty: &'a RustType) -> Option<&'a str> {
    let RustType::ResolvedPath(path) = ty else {
        return None;
    };
    let summary = doc.paths.get(&path.id)?;
    if summary.crate_id == field.crate_id
        || summary.kind != rustdoc_types::ItemKind::Enum
        || StandardOwner::from_path(summary.path.iter().map(String::as_str))
            != Some(StandardOwner::Option)
    {
        return None;
    }
    let RustType::Primitive(native) = optional_descriptor_payload(path.args.as_deref())? else {
        return None;
    };
    (FieldInteger::classify(native) == Some(FieldInteger::TargetSized)).then_some(native.as_str())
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
    report_struct_field_gaps(doc, &converter, structure, path, gaps);
    let mut owner = Owner {
        generics: converter.generics(&structure.generics)?,
        ..Owner::default()
    };
    let mut methods = BTreeMap::new();
    let mut origins = Vec::new();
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
            if doc.paths.contains_key(&trait_.id) && doc.index.get(&trait_.id).is_none_or(public) {
                gap(
                    gaps,
                    path,
                    format!("trait implementation {} is not represented", trait_.path),
                );
            }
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
                Ok(origin) => insert_method(&mut methods, name, member, Some(*origin)),
                Err(reason) => gap(gaps, &member_path(path, name), reason.clone()),
            }
        }
    }
    owner.methods = project_methods(&converter, methods, &origins, &owner, path, gaps);
    Ok(owner)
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

fn project_trait(
    doc: &Crate,
    converter: &Converter<'_>,
    id: Id,
    trait_: &Trait,
    path: &str,
    gaps: &mut Vec<Gap>,
) -> Result<Owner, String> {
    if trait_.is_auto || trait_.is_unsafe {
        return Err("auto and unsafe traits have no interface representation".into());
    }
    let converter = converter.with_owner(id);
    let mut owner = Owner {
        generics: converter.generics(&trait_.generics)?,
        ..Owner::default()
    };
    let mut methods = BTreeMap::new();
    for member_id in &trait_.items {
        let Some(member) = member_item(doc, member_id, path, gaps) else {
            continue;
        };
        if !matches!(member.visibility, Visibility::Default | Visibility::Public)
            || is_hidden(member)
        {
            continue;
        }
        let Some(name) = valid_member_name(member, path, gaps) else {
            continue;
        };
        if let Some(slot) = associated::slot(&member.inner) {
            match slot {
                Ok([]) => owner.associated.insert(name.to_owned()),
                Ok(_) => {
                    return Err(format!(
                        "associated type `{name}` has unrepresentable bounds"
                    ));
                }
                Err(SlotError::Generic) => {
                    return Err(format!(
                        "generic associated type `{name}` cannot be represented"
                    ));
                }
                Err(SlotError::Default) => {
                    return Err(format!(
                        "associated type `{name}` has an unrepresentable default"
                    ));
                }
            };
            continue;
        }
        match &member.inner {
            ItemEnum::Function(function) => {
                if function.has_body {
                    gap(
                        gaps,
                        &member_path(path, name),
                        "default implementation is not represented by the method signature",
                    );
                }
                insert_method(&mut methods, name, member, None);
            }
            _ => gap(
                gaps,
                &member_path(path, name),
                format!("unsupported trait-associated Rust {}", item_kind(member)),
            ),
        }
    }
    if !trait_.bounds.is_empty() {
        return Err("trait supertype bounds have no interface representation".into());
    }
    report_associated_equations(doc, trait_, path, gaps);
    owner.methods = project_methods(&converter, methods, &[], &owner, path, gaps);
    Ok(owner)
}

fn report_associated_equations(doc: &Crate, trait_: &Trait, path: &str, gaps: &mut Vec<Gap>) {
    for id in &trait_.implementations {
        let Some(ItemEnum::Impl(implementation)) = doc.index.get(id).map(|item| &item.inner) else {
            continue;
        };
        let Some(equations) = TraitEquations::of(implementation) else {
            continue;
        };
        let mut bindings = equations.bindings(&doc.index).peekable();
        if bindings.peek().is_none() {
            continue;
        }
        let owner = native_type_label(doc, equations.written_owner());
        let condition = if equations.requires_native_selection() {
            " (requires native selection)"
        } else {
            ""
        };
        for (name, ty) in bindings {
            let rhs = native_type_label(doc, ty);
            gap(
                gaps,
                &member_path(path, name),
                format!(
                    "associated type equation `{owner}::{name} = {rhs}`{condition} is not represented"
                ),
            );
        }
    }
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

type Methods<'a> = BTreeMap<&'a str, BTreeMap<Id, (&'a Item, Option<usize>)>>;

fn insert_method<'a>(
    methods: &mut Methods<'a>,
    name: &'a str,
    member: &'a Item,
    origin: Option<usize>,
) {
    methods
        .entry(name)
        .or_default()
        .insert(member.id, (member, origin));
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
        let (item, origin) = entries.into_values().next().expect("one method candidate");
        let origin = origin.map(|index| &origins[index]);
        let scoped;
        let converter = if let Some(origin) = origin {
            scoped = converter.with_impl_generics(origin.generics);
            &scoped
        } else {
            converter
        };
        let ItemEnum::Function(method) = &item.inner else {
            unreachable!("method candidates are functions");
        };
        let renames = method_parameter_renames(&method.generics, owner, origin);
        let converter = converter.with_generic_renames(&renames);
        match project_function(&converter, item, true).and_then(|ir| {
            for_each_function_type(&ir, |ty| check_type(ty, &|_| true, &owner.associated))?;
            Ok(ir)
        }) {
            Ok(function) => {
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

fn remove_unavailable_dependencies(projection: &mut Projection) {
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
        let exists = |name: &str| owners.contains(name);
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

fn localize_type_paths(projection: &mut Projection) {
    for (namespace, module) in &mut projection.interface.namespaces {
        let prefix = format!("/{namespace}/");
        for declaration in module.declarations.values_mut() {
            match &mut declaration.kind {
                Kind::Function(function) => localize_function(function, &prefix, &[]),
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
                    {
                        localize_type(bound, &prefix, |name| {
                            names.iter().any(|generic| generic == name)
                        });
                    }
                    for method in owner.methods.values_mut() {
                        localize_function(&mut method.function, &prefix, &names);
                    }
                }
            }
        }
    }
}

fn localize_function(function: &mut Function, prefix: &str, owner: &[String]) {
    let names: Vec<_> = function
        .generics
        .iter()
        .map(|generic| generic.name.clone())
        .collect();
    for_each_function_type_mut(function, |ty| {
        localize_type(ty, prefix, |name| {
            owner.iter().chain(&names).any(|generic| generic == name)
        })
    });
}

fn localize_type(ty: &mut Type, prefix: &str, shadowed: impl Fn(&str) -> bool) {
    visit_type_mut(ty, &mut |name| {
        if let Some(local) = name.strip_prefix(prefix) {
            if !local.contains('/') && !shadowed(local) && !reserved_type_name(local) {
                name.drain(..prefix.len());
            }
        }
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
}
