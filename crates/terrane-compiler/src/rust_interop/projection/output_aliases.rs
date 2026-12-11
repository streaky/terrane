//! Imports output alias definitions with document-local identities before admission.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use rustdoc_types::{
    AssocItemConstraintKind, ExternalCrate, GenericArg, GenericArgs, GenericBound, GenericParamDef,
    GenericParamDefKind, Generics, Id, Item, ItemEnum, ItemKind, ItemSummary, Path as RustdocPath,
    Term, Type, WherePredicate,
};
use terrane_ir_interop::errors::is_return_container_alias;
use terrane_ir_interop::standard::StandardOwner;

use super::{Containment, ProjectionError, ReexportRustdoc, RustDependency, RustdocCrate};

pub(super) fn document_name(document: &RustdocCrate) -> Option<&str> {
    document
        .paths
        .get(&document.root)?
        .path
        .first()
        .map(String::as_str)
}

fn alias_references(document: &RustdocCrate, wanted: &BTreeSet<Vec<String>>) -> BTreeSet<Id> {
    let mut references = document
        .paths
        .iter()
        .filter_map(|(id, summary)| {
            (summary.kind == ItemKind::TypeAlias && wanted.contains(&summary.path)).then_some(*id)
        })
        .collect::<BTreeSet<_>>();
    let mut enum_references = BTreeSet::new();
    for item in document.index.values() {
        if let ItemEnum::Function(function) = &item.inner
            && let Some(output) = &function.sig.output
        {
            visit_type(output, &mut |path| {
                references.insert(path.id);
            });
            if let Some(id) = borrowed_sum_reference(document, output) {
                enum_references.insert(id);
            }
        }
    }
    let mut pending = references.iter().copied().collect::<Vec<_>>();
    while let Some(id) = pending.pop() {
        if let Some(Item {
            inner: ItemEnum::TypeAlias(alias),
            ..
        }) = document.index.get(&id)
        {
            let mut add = |path: &RustdocPath| {
                if references.insert(path.id) {
                    pending.push(path.id);
                }
            };
            visit_type(&alias.type_, &mut add);
            visit_generics(&alias.generics, &mut add);
        }
    }
    references.extend(enum_references.iter().copied());
    references.retain(|id| {
        !document.index.contains_key(id)
            && document.paths.get(id).is_some_and(|summary| {
                summary.kind == ItemKind::TypeAlias || enum_references.contains(id)
            })
    });
    references
}

fn borrowed_sum_reference(document: &RustdocCrate, output: &Type) -> Option<Id> {
    let Type::ResolvedPath(option) = output else {
        return None;
    };
    let summary = document.paths.get(&option.id)?;
    if StandardOwner::from_path(summary.path.iter().map(String::as_str))
        != Some(StandardOwner::Option)
    {
        return None;
    }
    let [sum] = super::types::type_arguments(output).try_into().ok()?;
    let Type::ResolvedPath(path) = sum else {
        return None;
    };
    (document.paths.get(&path.id)?.kind == ItemKind::Enum
        && !document.index.contains_key(&path.id)
        && super::types::type_arguments(sum).iter().any(|argument| {
            matches!(argument, Type::BorrowedRef { type_, is_mutable: false, .. }
                if matches!(type_.as_ref(), Type::Slice(_)))
        }))
    .then_some(path.id)
}

pub(super) fn extend_public_aliases(
    reexports: &[ReexportRustdoc],
    canonical: &mut [BTreeMap<String, String>],
) -> bool {
    let mut changed = false;
    for provider in reexports.iter().flat_map(|owner| &owner.providers) {
        for (native, public) in &provider.canonical_public_paths {
            // Signature-only source names are not actual Rust facade exports.
            let public = provider.rust_path_aliases.get(public).unwrap_or(public);
            if !is_return_container_alias(native)
                && let std::collections::btree_map::Entry::Vacant(entry) =
                    canonical[provider.dependency_index].entry(native.clone())
            {
                entry.insert(public.clone());
                changed = true;
            }
        }
    }
    changed
}

/// Definitions are imported, never inferred from a name. All patches are planned
/// against immutable documents so a Rustdoc id can only resolve in its own index.
pub(super) fn hydrate(
    rustdocs: &mut [(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
    reexports: &mut [ReexportRustdoc],
    owners: &mut BTreeMap<String, RustdocCrate>,
    inputs: &super::reexports::RustdocInputs<'_>,
    target: &str,
    containment: Containment,
) -> Result<bool, ProjectionError> {
    let workspace = inputs.workspace;
    let metadata = inputs.metadata;
    let packages = super::package_identities::Packages::new(
        metadata,
        super::package_identities::read_artifacts(workspace)?,
    );
    let mut attempted = BTreeSet::new();
    let mut wanted = BTreeSet::new();
    loop {
        let documents = rustdocs
            .iter()
            .map(|(_, doc, _)| doc)
            .chain(reexports.iter().map(|owner| &owner.document))
            .chain(owners.values())
            .filter_map(|doc| packages.document(doc).map(|package| (package, doc)))
            .collect::<Vec<_>>();
        let mut needed = BTreeSet::new();
        let mut expanded = false;
        for (package, document) in &documents {
            // Include imported alias targets even when the defining crate has no
            // function using that alias itself.
            for id in alias_references(document, &wanted) {
                let summary = &document.paths[&id];
                expanded |= wanted.insert(summary.path.clone());
                if let Some(owner) = packages.reference(document, package, summary.crate_id)
                    && !matches!(owner, "core" | "std" | "alloc")
                    && !documents.iter().any(|(package, _)| *package == owner)
                    && !attempted.contains(owner)
                {
                    needed.insert(owner);
                }
            }
        }
        if needed.is_empty() && !expanded {
            break;
        }
        for identity in needed {
            attempted.insert(identity);
            let Some(package) = packages.package(identity) else {
                continue;
            };
            let Some(name) = package["name"].as_str() else {
                continue;
            };
            let Some(crate_name) = packages.library_name(identity) else {
                continue;
            };
            let document = super::reexports::cached_rustdoc(
                inputs,
                identity,
                crate_name,
                name,
                target,
                containment,
                true,
            )?;
            owners.insert(identity.to_owned(), document);
        }
    }
    let documents = rustdocs
        .iter()
        .map(|(_, doc, _)| doc)
        .chain(reexports.iter().map(|owner| &owner.document))
        .chain(owners.values())
        .filter_map(|doc| packages.document(doc).map(|package| (package, doc)))
        .collect::<Vec<_>>();
    let patches = documents
        .iter()
        .map(|(package, document)| plan(package, document, &documents, &wanted, &packages))
        .collect::<Vec<_>>();
    let changed = patches.iter().any(|patch| !patch.items.is_empty());
    for (document, patch) in rustdocs
        .iter_mut()
        .map(|(_, doc, _)| doc)
        .chain(reexports.iter_mut().map(|owner| &mut owner.document))
        .chain(owners.values_mut())
        .filter_map(|document| packages.document(document).map(|_| document))
        .zip(patches)
    {
        document.index.extend(patch.items);
        document.paths.extend(patch.paths);
        document.external_crates.extend(patch.crates);
    }
    Ok(changed)
}

#[derive(Default)]
struct Patch {
    items: HashMap<Id, Item>,
    paths: HashMap<Id, ItemSummary>,
    crates: HashMap<u32, ExternalCrate>,
}

struct Import<'doc, 'metadata> {
    target: &'doc RustdocCrate,
    target_package: &'doc str,
    packages: &'doc super::package_identities::Packages<'metadata>,
    crate_packages: BTreeMap<u32, &'metadata str>,
    patch: Patch,
    next_id: u32,
    next_crate: u32,
}

fn plan(
    target_package: &str,
    target: &RustdocCrate,
    documents: &[(&str, &RustdocCrate)],
    wanted: &BTreeSet<Vec<String>>,
    packages: &super::package_identities::Packages<'_>,
) -> Patch {
    let mut import = Import {
        target,
        target_package,
        packages,
        crate_packages: BTreeMap::new(),
        patch: Patch::default(),
        next_id: target
            .index
            .keys()
            .chain(target.paths.keys())
            .map(|id| id.0)
            .max()
            .unwrap_or(0)
            + 1,
        next_crate: target.external_crates.keys().copied().max().unwrap_or(0) + 1,
    };
    let mut pending = alias_references(target, wanted)
        .into_iter()
        .collect::<Vec<_>>();
    let mut visited = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let Some(summary) = target
            .paths
            .get(&id)
            .or_else(|| import.patch.paths.get(&id))
        else {
            continue;
        };
        if !matches!(summary.kind, ItemKind::TypeAlias | ItemKind::Enum) {
            continue;
        }
        let Some(package) = import.crate_package(summary.crate_id) else {
            continue;
        };
        // Only a document for the exact resolved package can supply a definition.
        let Some((source_package, source, definition)) =
            documents.iter().find_map(|(source_package, document)| {
                if *source_package != package {
                    return None;
                }
                document
                    .paths
                    .iter()
                    .find_map(|(source_id, source_summary)| {
                        (source_summary.path == summary.path && source_summary.kind == summary.kind)
                            .then(|| document.index.get(source_id))
                            .flatten()
                            .map(|item| (*source_package, *document, item))
                    })
            })
        else {
            continue;
        };
        if summary.kind == ItemKind::Enum {
            import.borrowed_sum_layout(id, summary.crate_id, source, definition);
            continue;
        }
        let mut item = definition.clone();
        item.id = id;
        item.crate_id = summary.crate_id;
        item.links.clear();
        let ItemEnum::TypeAlias(alias) = &mut item.inner else {
            unreachable!()
        };
        let mut error = false;
        let mut remap = |path: &mut RustdocPath| {
            if let Some(mapped) = import.path(source_package, source, path.id) {
                path.id = mapped;
                pending.push(mapped);
            } else {
                error = true;
            }
        };
        map_type(&mut alias.type_, &mut remap);
        map_generics(&mut alias.generics, &mut remap);
        if !error {
            import.patch.items.insert(id, item);
        }
    }
    import.patch
}

impl<'metadata> Import<'_, 'metadata> {
    fn borrowed_sum_layout(
        &mut self,
        id: Id,
        crate_id: u32,
        source: &RustdocCrate,
        definition: &Item,
    ) {
        let ItemEnum::Enum(enumeration) = &definition.inner else {
            return;
        };
        let mut definition = definition.clone();
        let mut layout = enumeration.clone();
        layout.impls.clear();
        layout.variants.clear();
        for variant in enumeration
            .variants
            .iter()
            .filter_map(|id| source.index.get(id))
        {
            let ItemEnum::Variant(variant_data) = &variant.inner else {
                continue;
            };
            let rustdoc_types::VariantKind::Tuple(fields) = &variant_data.kind else {
                continue;
            };
            let [Some(field)] = fields.as_slice() else {
                continue;
            };
            let Some(field) = source.index.get(field) else {
                continue;
            };
            if !matches!(field.inner, ItemEnum::StructField(Type::Generic(_))) {
                continue;
            }
            let mut field = field.clone();
            field.id = Id(self.next_id);
            field.crate_id = crate_id;
            self.next_id += 1;
            let mut variant = variant.clone();
            variant.id = Id(self.next_id);
            variant.crate_id = crate_id;
            self.next_id += 1;
            let ItemEnum::Variant(variant_data) = &mut variant.inner else {
                unreachable!()
            };
            variant_data.kind = rustdoc_types::VariantKind::Tuple(vec![Some(field.id)]);
            layout.variants.push(variant.id);
            self.patch.items.insert(field.id, field);
            self.patch.items.insert(variant.id, variant);
        }
        if !layout.variants.is_empty() {
            definition.id = id;
            definition.crate_id = crate_id;
            definition.links.clear();
            definition.inner = ItemEnum::Enum(layout);
            self.patch.items.insert(id, definition);
        }
    }

    fn crate_package(&self, crate_id: u32) -> Option<&'metadata str> {
        self.crate_packages.get(&crate_id).copied().or_else(|| {
            self.packages
                .reference(self.target, self.target_package, crate_id)
        })
    }

    fn path(&mut self, source_package: &'_ str, source: &RustdocCrate, id: Id) -> Option<Id> {
        let summary = source.paths.get(&id)?;
        let package = self
            .packages
            .reference(source, source_package, summary.crate_id)?;
        if let Some((id, _)) =
            self.target
                .paths
                .iter()
                .chain(&self.patch.paths)
                .find(|(_, candidate)| {
                    candidate.path == summary.path
                        && candidate.kind == summary.kind
                        && self.crate_package(candidate.crate_id) == Some(package)
                })
        {
            return Some(*id);
        }
        let mut summary = summary.clone();
        summary.crate_id = if self.target_package == package {
            0
        } else if let Some(id) = self
            .target
            .external_crates
            .keys()
            .chain(self.patch.crates.keys())
            .find(|id| self.crate_package(**id) == Some(package))
        {
            *id
        } else {
            let external = if summary.crate_id == 0 {
                self.packages.root_external(source, package)
            } else {
                source.external_crates.get(&summary.crate_id)?.clone()
            };
            let id = self.next_crate;
            self.next_crate += 1;
            self.patch.crates.insert(id, external);
            self.crate_packages.insert(id, package);
            id
        };
        let id = Id(self.next_id);
        self.next_id += 1;
        self.patch.paths.insert(id, summary);
        Some(id)
    }
}

pub(super) fn visit_type(ty: &Type, visit: &mut impl FnMut(&RustdocPath)) {
    match ty {
        Type::ResolvedPath(path) => visit_path(path, visit),
        Type::DynTrait(value) => {
            for bound in &value.traits {
                visit_path(&bound.trait_, visit);
                visit_parameters(&bound.generic_params, visit);
            }
        }
        Type::FunctionPointer(function) => {
            visit_parameters(&function.generic_params, visit);
            for (_, input) in &function.sig.inputs {
                visit_type(input, visit);
            }
            if let Some(output) = &function.sig.output {
                visit_type(output, visit);
            }
        }
        Type::Tuple(items) => {
            for item in items {
                visit_type(item, visit);
            }
        }
        Type::Slice(inner)
        | Type::Array { type_: inner, .. }
        | Type::Pat { type_: inner, .. }
        | Type::RawPointer { type_: inner, .. }
        | Type::BorrowedRef { type_: inner, .. } => visit_type(inner, visit),
        Type::ImplTrait(bounds) => visit_bounds(bounds, visit),
        Type::QualifiedPath {
            args,
            self_type,
            trait_,
            ..
        } => {
            if let Some(args) = args {
                visit_args(args, visit);
            }
            visit_type(self_type, visit);
            if let Some(path) = trait_ {
                visit_path(path, visit);
            }
        }
        Type::Generic(_) | Type::Primitive(_) | Type::Infer => {}
    }
}
fn visit_path(path: &RustdocPath, visit: &mut impl FnMut(&RustdocPath)) {
    visit(path);
    if let Some(args) = &path.args {
        visit_args(args, visit);
    }
}
fn visit_args(args: &GenericArgs, visit: &mut impl FnMut(&RustdocPath)) {
    match args {
        GenericArgs::AngleBracketed { args, constraints } => {
            for arg in args {
                if let GenericArg::Type(ty) = arg {
                    visit_type(ty, visit);
                }
            }
            for constraint in constraints {
                if let Some(args) = &constraint.args {
                    visit_args(args, visit);
                }
                match &constraint.binding {
                    AssocItemConstraintKind::Equality(Term::Type(ty)) => visit_type(ty, visit),
                    AssocItemConstraintKind::Constraint(bounds) => visit_bounds(bounds, visit),
                    AssocItemConstraintKind::Equality(Term::Constant(_)) => {}
                }
            }
        }
        GenericArgs::Parenthesized { inputs, output } => {
            for input in inputs {
                visit_type(input, visit);
            }
            if let Some(output) = output {
                visit_type(output, visit);
            }
        }
        GenericArgs::ReturnTypeNotation => {}
    }
}
pub(super) fn visit_bounds(bounds: &[GenericBound], visit: &mut impl FnMut(&RustdocPath)) {
    for bound in bounds {
        if let GenericBound::TraitBound {
            trait_,
            generic_params,
            ..
        } = bound
        {
            visit_path(trait_, visit);
            visit_parameters(generic_params, visit);
        }
    }
}
fn visit_parameters(params: &[GenericParamDef], visit: &mut impl FnMut(&RustdocPath)) {
    for param in params {
        match &param.kind {
            GenericParamDefKind::Type {
                bounds, default, ..
            } => {
                visit_bounds(bounds, visit);
                if let Some(default) = default {
                    visit_type(default, visit);
                }
            }
            GenericParamDefKind::Const { type_, .. } => visit_type(type_, visit),
            GenericParamDefKind::Lifetime { .. } => {}
        }
    }
}
pub(super) fn visit_generics(generics: &Generics, visit: &mut impl FnMut(&RustdocPath)) {
    visit_parameters(&generics.params, visit);
    for predicate in &generics.where_predicates {
        match predicate {
            WherePredicate::BoundPredicate {
                type_,
                bounds,
                generic_params,
            } => {
                visit_type(type_, visit);
                visit_bounds(bounds, visit);
                visit_parameters(generic_params, visit);
            }
            WherePredicate::EqPredicate { lhs, rhs } => {
                visit_type(lhs, visit);
                if let Term::Type(ty) = rhs {
                    visit_type(ty, visit);
                }
            }
            WherePredicate::LifetimePredicate { .. } => {}
        }
    }
}

fn map_type(ty: &mut Type, visit: &mut impl FnMut(&mut RustdocPath)) {
    match ty {
        Type::ResolvedPath(path) => map_path(path, visit),
        Type::DynTrait(value) => {
            for bound in &mut value.traits {
                map_path(&mut bound.trait_, visit);
                map_parameters(&mut bound.generic_params, visit);
            }
        }
        Type::FunctionPointer(function) => {
            map_parameters(&mut function.generic_params, visit);
            for (_, input) in &mut function.sig.inputs {
                map_type(input, visit);
            }
            if let Some(output) = &mut function.sig.output {
                map_type(output, visit);
            }
        }
        Type::Tuple(items) => {
            for item in items {
                map_type(item, visit);
            }
        }
        Type::Slice(inner)
        | Type::Array { type_: inner, .. }
        | Type::Pat { type_: inner, .. }
        | Type::RawPointer { type_: inner, .. }
        | Type::BorrowedRef { type_: inner, .. } => map_type(inner, visit),
        Type::ImplTrait(bounds) => map_bounds(bounds, visit),
        Type::QualifiedPath {
            args,
            self_type,
            trait_,
            ..
        } => {
            if let Some(args) = args {
                map_args(args, visit);
            }
            map_type(self_type, visit);
            if let Some(path) = trait_ {
                map_path(path, visit);
            }
        }
        Type::Generic(_) | Type::Primitive(_) | Type::Infer => {}
    }
}
fn map_path(path: &mut RustdocPath, visit: &mut impl FnMut(&mut RustdocPath)) {
    visit(path);
    if let Some(args) = &mut path.args {
        map_args(args, visit);
    }
}
fn map_args(args: &mut GenericArgs, visit: &mut impl FnMut(&mut RustdocPath)) {
    match args {
        GenericArgs::AngleBracketed { args, constraints } => {
            for arg in args {
                if let GenericArg::Type(ty) = arg {
                    map_type(ty, visit);
                }
            }
            for constraint in constraints {
                if let Some(args) = &mut constraint.args {
                    map_args(args, visit);
                }
                match &mut constraint.binding {
                    AssocItemConstraintKind::Equality(Term::Type(ty)) => map_type(ty, visit),
                    AssocItemConstraintKind::Constraint(bounds) => map_bounds(bounds, visit),
                    AssocItemConstraintKind::Equality(Term::Constant(_)) => {}
                }
            }
        }
        GenericArgs::Parenthesized { inputs, output } => {
            for input in inputs {
                map_type(input, visit);
            }
            if let Some(output) = output {
                map_type(output, visit);
            }
        }
        GenericArgs::ReturnTypeNotation => {}
    }
}
fn map_bounds(bounds: &mut [GenericBound], visit: &mut impl FnMut(&mut RustdocPath)) {
    for bound in bounds {
        if let GenericBound::TraitBound {
            trait_,
            generic_params,
            ..
        } = bound
        {
            map_path(trait_, visit);
            map_parameters(generic_params, visit);
        }
    }
}
fn map_parameters(params: &mut [GenericParamDef], visit: &mut impl FnMut(&mut RustdocPath)) {
    for param in params {
        match &mut param.kind {
            GenericParamDefKind::Type {
                bounds, default, ..
            } => {
                map_bounds(bounds, visit);
                if let Some(default) = default {
                    map_type(default, visit);
                }
            }
            GenericParamDefKind::Const { type_, .. } => map_type(type_, visit),
            GenericParamDefKind::Lifetime { .. } => {}
        }
    }
}
fn map_generics(generics: &mut Generics, visit: &mut impl FnMut(&mut RustdocPath)) {
    map_parameters(&mut generics.params, visit);
    for predicate in &mut generics.where_predicates {
        match predicate {
            WherePredicate::BoundPredicate {
                type_,
                bounds,
                generic_params,
            } => {
                map_type(type_, visit);
                map_bounds(bounds, visit);
                map_parameters(generic_params, visit);
            }
            WherePredicate::EqPredicate { lhs, rhs } => {
                map_type(lhs, visit);
                if let Term::Type(ty) = rhs {
                    map_type(ty, visit);
                }
            }
            WherePredicate::LifetimePredicate { .. } => {}
        }
    }
}

#[cfg(test)]
mod tests;
