use super::prelude::*;
use std::collections::BTreeMap;
use terrane_interface_ir::native::operations::NativeFailure;

use crate::rust_interop::projection::native_binding::NativeExecution;
#[path = "descriptor_lowering.rs"]
mod descriptor_fields;

pub(super) type DependencyImportOwners = BTreeMap<String, (String, String, Vec<String>, bool)>;

fn rust_type_contains_infer(rust_type: &str) -> bool {
    struct Infer(bool);
    impl<'ast> syn::visit::Visit<'ast> for Infer {
        fn visit_type_infer(&mut self, _: &'ast syn::TypeInfer) {
            self.0 = true;
        }
    }
    if !rust_type
        .split(|character: char| !character.is_alphanumeric() && character != '_')
        .any(|token| token == "_")
    {
        return false;
    }
    let Ok(ty) = syn::parse_str::<syn::Type>(rust_type) else {
        return true;
    };
    let mut infer = Infer(false);
    syn::visit::Visit::visit_type(&mut infer, &ty);
    infer.0
}

fn native_import_target(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
    path: String,
    projected: Option<&crate::rust_interop::projection::ProjectedType>,
) -> (String, Vec<String>) {
    let declared_generic = package
        .projection
        .item(&identity.namespace, &identity.name)
        .is_some_and(|item| match &item.kind {
            crate::rust_interop::projection::ProjectedKind::ForeignType {
                generic_parameters,
                ..
            }
            | crate::rust_interop::projection::ProjectedKind::Enum {
                generic_parameters, ..
            } => !generic_parameters.is_empty(),
            _ => false,
        });
    if declared_generic {
        // Preserve the declaration's binders and defaults, including opaque families.
        (
            crate::rust_ir::rust_type_constructor(&path).unwrap_or(path),
            Vec::new(),
        )
    } else {
        (path, projected.map_or_default(projected_generic_names))
    }
}

fn visit_value_type_objects(value_type: &ValueType, visit: &mut impl FnMut(&ObjectIdentity)) {
    match value_type {
        ValueType::Object(identity) => {
            visit(identity);
            for argument in identity
                .type_arguments
                .iter()
                .chain(identity.application.as_deref())
                .chain(identity.additional_native_arguments())
            {
                visit_value_type_objects(argument, visit);
            }
        }
        ValueType::Optional(inner) => visit_value_type_objects(inner, visit),
        ValueType::Union(arms) => {
            for arm in arms {
                visit_value_type_objects(arm, visit);
            }
        }
        ValueType::Iterator(item)
        | ValueType::IterationStep(item)
        | ValueType::AsyncIterationStep(item)
        | ValueType::ChannelPair(item)
        | ValueType::ChannelSender(item)
        | ValueType::ChannelReceiver(item)
        | ValueType::ChannelSendOutcome(item)
        | ValueType::ChannelReceiveOutcome(item)
        | ValueType::DocumentDecodeOutcome(item)
        | ValueType::List(item)
        | ValueType::Set(item)
        | ValueType::Tuple(item, _)
        | ValueType::UnorderedSet(item)
        | ValueType::Task(item, _)
        | ValueType::ScopedTask(item, _)
        | ValueType::TaskOutcome(item)
        | ValueType::Reference(item)
        | ValueType::MutableReference(item)
        | ValueType::SharedReference(item) => {
            visit_value_type_objects(item.value_type_ref(), visit);
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            visit_value_type_objects(key.value_type_ref(), visit);
            visit_value_type_objects(value.value_type_ref(), visit);
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            for parameter in parameters {
                visit_value_type_objects(parameter.value_type_ref(), visit);
            }
            visit_value_type_objects(result.value_type_ref(), visit);
        }
        _ => {}
    }
}

fn value_type_mentions_object(value_type: &ValueType, target: &ObjectIdentity) -> bool {
    let mut mentions = false;
    visit_value_type_objects(value_type, &mut |identity| {
        // Import demand names a declaration family, not one generic application.
        mentions |= identity.namespace == target.namespace && identity.name == target.name;
    });
    mentions
}

fn collect_value_type_objects(value_type: &ValueType, objects: &mut BTreeSet<ObjectIdentity>) {
    visit_value_type_objects(value_type, &mut |identity| {
        objects.insert(identity.clone());
    });
}

fn unit_references_object(
    unit: &SemanticUnit,
    identity: &ObjectIdentity,
    static_method_references: &StaticMethodReferences,
) -> bool {
    unit.functions.iter().any(|function| {
        if function.is_static {
            let Some(owner) = &function.owner_identity else {
                return false;
            };
            if !static_method_references.contains(&(
                owner.namespace.clone(),
                owner.name.clone(),
                function.name.clone(),
            )) {
                return false;
            }
            if owner == identity {
                return true;
            }
        } else if function.owner_identity.as_ref() == Some(identity) {
            return true;
        }
        function
            .return_type
            .as_ref()
            .is_some_and(|return_type| value_type_mentions_object(return_type, identity))
            || function.parameters.iter().any(|parameter| {
                parameter
                    .value_type
                    .as_ref()
                    .is_some_and(|value_type| value_type_mentions_object(value_type, identity))
            })
    })
}

#[expect(
    clippy::too_many_lines,
    reason = "cross-unit import ownership is one deterministic indexing pass"
)]
pub(super) fn index_dependency_import_owners(
    package: &SemanticPackage,
    static_method_references: &StaticMethodReferences,
) -> DependencyImportOwners {
    let mut source_objects = BTreeSet::new();
    for unit in &package.units {
        if unit.bundled && unit.namespace.starts_with("/deps/") {
            continue;
        }
        for binding in &unit.typed_bindings {
            collect_value_type_objects(&binding.value_type, &mut source_objects);
        }
        for function in &unit.functions {
            if let Some(return_type) = &function.return_type {
                collect_value_type_objects(return_type, &mut source_objects);
            }
            for parameter in &function.parameters {
                if let Some(value_type) = &parameter.value_type {
                    collect_value_type_objects(value_type, &mut source_objects);
                }
            }
        }
        for descriptor in &unit.descriptors {
            if descriptor.identity.namespace == unit.namespace {
                for field in &descriptor.fields {
                    collect_value_type_objects(&field.value_type, &mut source_objects);
                }
            }
        }
        for value_type in unit.selected_expression_types.values() {
            collect_value_type_objects(value_type, &mut source_objects);
        }
        for specialization in unit.projected_call_specializations.values() {
            collect_value_type_objects(&specialization.value_type, &mut source_objects);
            for value_type in specialization.value_parameters.iter().flatten() {
                collect_value_type_objects(value_type, &mut source_objects);
            }
        }
        for await_plan in unit.checked_native_awaits.values() {
            collect_value_type_objects(&await_plan.value_type, &mut source_objects);
        }
    }
    // Direct native calls do not retain support wrappers whose signatures used to
    // supply these root imports. Their selected type graph is declaration demand.
    // Declaration-only aliases can lack a closed native_projection but still name
    // valid Rust storage, including a generic family's native default arguments.
    let native_selected_nominals = source_objects
        .iter()
        .map(|identity| (identity.namespace.as_str(), identity.name.as_str()))
        .collect::<BTreeSet<_>>();
    let mut owners = BTreeMap::new();
    for unit in &package.units {
        if !unit.bundled || !unit.namespace.starts_with("/deps/") {
            continue;
        }
        // Inferred chain-only owners need no declaration. Explicit native ABI
        // demand still needs the nominal family, including opaque default arguments.
        for object in &unit.descriptors {
            if object.kind == ObjectKind::Interface {
                continue;
            }
            let native_selected = native_selected_nominals.contains(&(
                object.identity.namespace.as_str(),
                object.identity.name.as_str(),
            ));
            if !native_selected && package.projection.item(&object.identity.namespace, &object.identity.name)
                .is_some_and(|item| matches!(&item.kind,
                    crate::rust_interop::projection::ProjectedKind::ForeignType { methods, .. }
                        if !methods.is_empty() && methods.iter().all(|method| method.chain_role.is_some())))
            {
                continue;
            }
            if object.identity.namespace != unit.namespace
                || !(native_selected
                    || unit_references_object(unit, &object.identity, static_method_references))
                || package
                    .projection
                    .item(&object.identity.namespace, &object.identity.name)
                    .is_some_and(|item| {
                        matches!(
                            item.kind,
                            crate::rust_interop::projection::ProjectedKind::Interface(_)
                        )
                    })
            {
                continue;
            }
            let projected = package
                .projection
                .projected_type(&object.identity.namespace, &object.identity.name);
            if !native_selected
                && projected
                    .as_ref()
                    .is_some_and(crate::rust_interop::projection::ProjectedType::contains_opaque)
            {
                continue;
            }
            let path = package
                .projection
                .foreign_rust_path(&object.identity.namespace, &object.identity.name)
                .map(str::to_owned)
                .or_else(|| {
                    projected
                        .as_ref()
                        .map(crate::rust_interop::projection::ProjectedType::rust_type)
                });
            let Some(path) = path else {
                continue;
            };
            let (path, generic_parameters) =
                native_import_target(package, &object.identity, path, projected.as_ref());
            if rust_type_contains_infer(&path) {
                continue;
            }
            let rust_name =
                crate::lowering::helpers::rust_object_type_base_name(package, &object.identity);
            owners
                .entry(rust_name)
                .and_modify(
                    |(owner, selected_path, selected_parameters, canonical): &mut (
                        String,
                        String,
                        Vec<String>,
                        bool,
                    )| {
                        if unit.namespace < *owner {
                            owner.clone_from(&unit.namespace);
                        }
                        if !*canonical {
                            selected_path.clone_from(&path);
                            selected_parameters.clone_from(&generic_parameters);
                            *canonical = true;
                        }
                    },
                )
                .or_insert_with(|| (unit.namespace.clone(), path, generic_parameters, true));
        }
        for (name, path) in package.projection.foreign_imports(&unit.namespace) {
            let Some(object) = unit.descriptors.iter().find(|object| {
                object.identity.namespace == unit.namespace
                    && object.identity.name == name
                    && object.kind != ObjectKind::Interface
            }) else {
                continue;
            };
            let identity = &object.identity;
            if !(native_selected_nominals
                .contains(&(identity.namespace.as_str(), identity.name.as_str()))
                || unit_references_object(unit, identity, static_method_references))
            {
                continue;
            }
            let rust_name = crate::lowering::helpers::rust_object_type_base_name(package, identity);
            let projected = package.projection.projected_type(&unit.namespace, &name);
            if !native_selected_nominals.contains(&(unit.namespace.as_str(), name.as_str()))
                && projected
                    .as_ref()
                    .is_some_and(crate::rust_interop::projection::ProjectedType::contains_opaque)
            {
                continue;
            }
            let (path, generic_parameters) =
                native_import_target(package, identity, path, projected.as_ref());
            if rust_type_contains_infer(&path) {
                continue;
            }
            owners
                .entry(rust_name)
                .and_modify(
                    |(owner, _, _, _): &mut (String, String, Vec<String>, bool)| {
                        if unit.namespace < *owner {
                            owner.clone_from(&unit.namespace);
                        }
                    },
                )
                .or_insert_with(|| (unit.namespace.clone(), path, generic_parameters, false));
        }
    }
    let Some(emission_namespace) = package
        .units
        .iter()
        .filter(|unit| unit.bundled && unit.namespace.starts_with("/deps/"))
        .map(|unit| unit.namespace.as_str())
        .min()
    else {
        return owners;
    };
    let specialized_nominals = source_objects
        .iter()
        .filter_map(|identity| {
            let native = identity.native_projection.as_deref()?;
            let (base, _) = native.split_once('<')?;
            (base.rsplit("::").next() == Some(identity.name.as_str()))
                .then(|| (identity.namespace.clone(), identity.name.clone()))
        })
        .collect::<BTreeSet<_>>();
    for identity in source_objects
        .into_iter()
        .filter(|identity| identity.namespace.starts_with("/deps/"))
    {
        if identity.native_projection.is_some()
            && specialized_nominals.contains(&(identity.namespace.clone(), identity.name.clone()))
            && owners.contains_key(&crate::lowering::helpers::rust_object_type_base_name(
                package, &identity,
            ))
        {
            continue;
        }
        if package.units.iter().any(|unit| {
            unit.descriptors
                .iter()
                .any(|object| object.identity == identity && object.kind == ObjectKind::Interface)
        }) {
            continue;
        }
        let projected = package
            .projection
            .projected_type(&identity.namespace, &identity.name);
        let path = package
            .projection
            .foreign_rust_path(&identity.namespace, &identity.name)
            .map(str::to_owned)
            .or_else(|| {
                projected
                    .as_ref()
                    .map(crate::rust_interop::projection::ProjectedType::rust_type)
            })
            .map(|path| {
                if specialized_nominals
                    .contains(&(identity.namespace.clone(), identity.name.clone()))
                {
                    path.split_once('<')
                        .map_or(path.clone(), |(base, _)| base.to_owned())
                } else {
                    path
                }
            });
        let Some(path) = path else {
            continue;
        };
        let rust_name = crate::lowering::helpers::rust_object_type_base_name(package, &identity);
        let (path, generic_parameters) =
            native_import_target(package, &identity, path, projected.as_ref());
        if rust_type_contains_infer(&path) {
            // Anonymous native arguments are inferred at use sites, not item aliases.
            continue;
        }
        owners
            .entry(rust_name)
            .and_modify(|(_, existing_path, existing_parameters, from_source)| {
                if specialized_nominals
                    .contains(&(identity.namespace.clone(), identity.name.clone()))
                {
                    existing_path.clone_from(&path);
                    existing_parameters.clone_from(&generic_parameters);
                    *from_source = true;
                }
            })
            .or_insert_with(|| {
                (
                    emission_namespace.to_owned(),
                    path,
                    generic_parameters,
                    true,
                )
            });
    }
    owners
}

pub(super) fn emit_dependency_imports(
    package: &SemanticPackage,
    import_owners: &DependencyImportOwners,
    unit: &SemanticUnit,
    output: &mut String,
) {
    let first_namespace = import_owners.values().map(|(owner, _, _, _)| owner).min();
    if first_namespace.is_some_and(|namespace| namespace == &unit.namespace) {
        for (rust_name, (_, path, generic_parameters, _)) in import_owners {
            if let Some((native_path, fields)) = package.projection.borrowed_struct_view(path) {
                write_owned_borrowed_struct(output, rust_name, native_path, fields, package);
            } else if let Some((_, fields)) = package.projection.enum_payload(path) {
                write_enum_payload(output, rust_name, path, fields);
            } else if let Some(native_view) = package
                .projection
                .dependencies
                .iter()
                .flat_map(|dependency| &dependency.items)
                .find_map(|item| match &item.kind {
                    crate::rust_interop::projection::ProjectedKind::ForeignType {
                        borrowed_view: false,
                        native_view_type: Some(native),
                        ..
                    } if item.rust_path == *path => Some(native),
                    _ => None,
                })
            {
                write_scoped_foreign_import(output, native_view, rust_name, generic_parameters);
            } else {
                write_foreign_import(output, path, rust_name, generic_parameters);
            }
        }
    }
}

fn projected_owned_field_type(ty: &crate::rust_interop::projection::ProjectedType) -> String {
    ty.rust_type()
}

pub(super) fn projected_field_abi_type(
    ty: &crate::rust_interop::projection::ProjectedType,
) -> String {
    if let crate::rust_interop::projection::ProjectedType::Optional(inner) = ty {
        format!(
            "impl Into<Option<{}>>",
            descriptor_fields::source_type(inner)
        )
    } else {
        descriptor_fields::source_type(ty)
    }
}

pub(super) fn projected_descriptor_view(
    package: &SemanticPackage,
    path: &str,
    source: &str,
    consuming: bool,
) -> Option<(String, String)> {
    let (native_path, fields) = package.projection.borrowed_struct_view(path)?;
    let constructor = crate::rust_ir::rust_type_constructor(native_path)?;
    let mut setup = String::new();
    let fields = fields
        .iter()
        .enumerate()
        .map(|(index, field)| {
            let field_source = format!("({source}).{}", rust_name(&field.name));
            let staged = consuming
                .then(|| {
                    descriptor_fields::staged_field(
                        &field_source,
                        source,
                        index,
                        &field.ty,
                        &field.conversion,
                    )
                })
                .flatten();
            let value = if let Some((prefix, value)) = staged {
                setup.push_str(&prefix);
                value
            } else {
                descriptor_fields::native_field(
                    &field_source,
                    &field.ty,
                    &field.conversion,
                    consuming,
                )
            };
            format!(
                "{}: {value}",
                crate::rust_ir::native_member_name(&field.rust_name)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    Some((setup, format!("{constructor} {{ {fields} }}")))
}

fn write_owned_borrowed_struct(
    output: &mut String,
    rust_name_: &str,
    _native_path: &str,
    fields: &[crate::rust_interop::projection::ProjectedField],
    package: &SemanticPackage,
) {
    writeln!(output, "pub struct {rust_name_} {{").expect("writing cannot fail");
    for field in fields {
        writeln!(
            output,
            "    {}: {},",
            rust_name(&field.name),
            projected_owned_field_type(&field.ty)
        )
        .expect("writing cannot fail");
    }
    writeln!(output, "}}\nimpl {rust_name_} {{").expect("writing cannot fail");
    write!(output, "    pub fn terrane_construct(").expect("writing cannot fail");
    for (index, field) in fields.iter().enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        write!(
            output,
            "{}: {}",
            rust_name(&field.name),
            projected_field_abi_type(&field.ty)
        )
        .expect("writing cannot fail");
    }
    writeln!(
        output,
        ") -> Result<Self, crate::TerraneForeignError> {{ Ok(Self {{"
    )
    .expect("writing cannot fail");
    for field in fields {
        let name = rust_name(&field.name);
        let source = if matches!(
            field.ty,
            crate::rust_interop::projection::ProjectedType::Optional(_)
        ) {
            format!("({name}).into()")
        } else {
            name
        };
        let value = projected_argument_expression(&source, &field.ty, package);
        writeln!(output, "        {}: {value},", rust_name(&field.name))
            .expect("writing cannot fail");
    }
    writeln!(output, "    }}) }}\n}}\n").expect("writing cannot fail");
}

pub(super) fn enum_payload_constructor_name(path: &str) -> String {
    use std::fmt::Write as _;

    let mut encoded = String::with_capacity(path.len() * 2);
    for byte in path.as_bytes() {
        write!(encoded, "{byte:02x}").expect("writing to a string cannot fail");
    }
    format!("__terrane_enum_payload_{encoded}")
}

fn write_enum_payload(
    output: &mut String,
    rust_name_: &str,
    path: &str,
    fields: &[crate::rust_interop::projection::ProjectedField],
) {
    let parameters = fields
        .iter()
        .flat_map(|field| projected_generic_names(&field.ty))
        .collect::<BTreeSet<_>>();
    let generic_declaration = if parameters.is_empty() {
        String::new()
    } else {
        format!(
            "<{}>",
            parameters.into_iter().collect::<Vec<_>>().join(", ")
        )
    };
    writeln!(output, "pub struct {rust_name_}{generic_declaration} {{")
        .expect("writing cannot fail");
    for field in fields {
        writeln!(
            output,
            "    pub {}: {},",
            rust_name(&field.name),
            projected_owned_field_type(&field.ty)
        )
        .expect("writing cannot fail");
    }
    writeln!(
        output,
        "}}\nimpl{generic_declaration} {rust_name_}{generic_declaration} {{"
    )
    .expect("writing cannot fail");
    write!(output, "    pub fn terrane_construct(").expect("writing cannot fail");
    for (index, field) in fields.iter().enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        let ty = match &field.ty {
            crate::rust_interop::projection::ProjectedType::Optional(inner) => {
                format!("impl Into<Option<{}>>", projected_owned_field_type(inner))
            }
            ty => projected_owned_field_type(ty),
        };
        write!(output, "{}: {}", rust_name(&field.name), ty).expect("writing cannot fail");
    }
    write!(output, ") -> Self {{ Self {{ ").expect("writing cannot fail");
    for field in fields {
        let name = rust_name(&field.name);
        let value = match field.conversion {
            crate::rust_interop::projection::ProjectedFieldConversion::OptionalOwned => {
                format!("{name}.into()")
            }
            _ => name.clone(),
        };
        write!(output, "{name}: {value}, ").expect("writing cannot fail");
    }
    writeln!(output, "}} }}").expect("writing cannot fail");
    write!(output, "    pub fn terrane_into_fields(self) -> (").expect("writing cannot fail");
    for field in fields {
        write!(output, "{},", projected_owned_field_type(&field.ty)).expect("writing cannot fail");
    }
    write!(output, ") {{ (").expect("writing cannot fail");
    for field in fields {
        write!(output, "self.{},", rust_name(&field.name)).expect("writing cannot fail");
    }
    writeln!(output, ") }}\n}}\n").expect("writing cannot fail");
    let constructor = enum_payload_constructor_name(path);
    write!(output, "fn {constructor}{generic_declaration}(").expect("writing cannot fail");
    for (index, field) in fields.iter().enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        write!(
            output,
            "field_{index}: {}",
            projected_owned_field_type(&field.ty)
        )
        .expect("writing cannot fail");
    }
    write!(
        output,
        ") -> {rust_name_}{generic_declaration} {{ {rust_name_}::terrane_construct("
    )
    .expect("writing cannot fail");
    for index in 0..fields.len() {
        if index != 0 {
            output.push_str(", ");
        }
        write!(output, "field_{index}").expect("writing cannot fail");
    }
    writeln!(output, ") }}\n").expect("writing cannot fail");
}

fn projected_generic_names(ty: &crate::rust_interop::projection::ProjectedType) -> Vec<String> {
    fn collect(ty: &crate::rust_interop::projection::ProjectedType, names: &mut BTreeSet<String>) {
        use crate::rust_interop::projection::ProjectedType;
        match ty {
            ProjectedType::Generic(name) => {
                names.insert(name.clone());
            }
            ProjectedType::Sequence { item, .. }
            | ProjectedType::Set { item, .. }
            | ProjectedType::AsyncIterationStep(item)
            | ProjectedType::Optional(item)
            | ProjectedType::Reference { inner: item, .. } => collect(item, names),
            ProjectedType::Mapping { key, value, .. } => {
                collect(key, names);
                collect(value, names);
            }
            ProjectedType::Tuple(items) => {
                for item in items {
                    collect(item, names);
                }
            }
            ProjectedType::Foreign { arguments, .. } => {
                for argument in arguments {
                    collect(argument, names);
                }
            }
            ProjectedType::OwnedInterface {
                associated_type: Some(associated),
                ..
            } => collect(&associated.ty, names),
            ProjectedType::Callback {
                parameters, result, ..
            } => {
                for parameter in parameters {
                    collect(parameter, names);
                }
                collect(result, names);
            }
            _ => {}
        }
    }
    let mut names = BTreeSet::new();
    collect(ty, &mut names);
    names.into_iter().collect()
}

fn canonical_foreign_import_path(path: &str) -> std::borrow::Cow<'_, str> {
    if path == "std::io::error::Error" {
        "std::io::Error".into()
    } else if let Some(suffix) = path.strip_prefix("core::net::socket_addr::") {
        format!("std::net::{suffix}").into()
    } else {
        path.into()
    }
}
fn write_scoped_foreign_import(
    output: &mut String,
    path: &str,
    rust_name: &str,
    generic_parameters: &[String],
) {
    use syn::fold::Fold;
    struct AliasLifetimes<'a> {
        source: &'a str,
        names: BTreeSet<String>,
        next: usize,
    }
    impl Fold for AliasLifetimes<'_> {
        fn fold_lifetime(&mut self, lifetime: syn::Lifetime) -> syn::Lifetime {
            if lifetime.ident != "_" {
                return lifetime;
            }
            loop {
                let name = format!("'__terrane_view_{}", self.next);
                self.next += 1;
                if !self.source.contains(&name) {
                    self.names.insert(name.clone());
                    return syn::Lifetime::new(&name, lifetime.apostrophe);
                }
            }
        }
    }
    // A nominal support alias must bind its native lifetimes rather than erase
    // them. Anonymous occurrences are independent; named relationships survive.
    let names = crate::rust_interop::projection::lifetime_occurrences(path)
        .expect("projected native view has a valid Rust type")
        .into_iter()
        .filter(|name| name != "'_" && name != "'static")
        .collect();
    let mut lifetimes = AliasLifetimes {
        source: path,
        names,
        next: 0,
    };
    let ty = lifetimes.fold_type(syn::parse_str(path).expect("projected native view type"));
    let parameters = lifetimes
        .names
        .into_iter()
        .chain(generic_parameters.iter().cloned())
        .collect::<Vec<_>>();
    let parameters = if parameters.is_empty() {
        String::new()
    } else {
        format!("<{}>", parameters.join(", "))
    };
    writeln!(
        output,
        "pub type {rust_name}{parameters} = {};",
        quote::ToTokens::to_token_stream(&ty)
    )
    .expect("writing to a string cannot fail");
}

pub(super) fn write_foreign_import(
    output: &mut String,
    path: &str,
    rust_name: &str,
    generic_parameters: &[String],
) {
    let path = canonical_foreign_import_path(path);
    if path.contains("<'_>") {
        return;
    }
    if path.contains('<')
        && let Some(constructor) = crate::rust_ir::rust_type_constructor(&path)
        && constructor.rsplit("::").next() == Some(rust_name)
    {
        // A root nominal import retains its Rust binders and defaults. Concrete
        // applications belong at use sites, not in a binder-free root alias.
        writeln!(output, "pub use {constructor};").expect("writing to a string cannot fail");
        return;
    }
    if path.contains('<') || path.starts_with('(') || path.starts_with('[') {
        let parameters = if generic_parameters.is_empty() {
            String::new()
        } else {
            format!("<{}>", generic_parameters.join(", "))
        };
        writeln!(output, "pub type {rust_name}{parameters} = {path};")
            .expect("writing to a string cannot fail");
    } else if path.rsplit("::").next() == Some(rust_name) {
        writeln!(output, "pub use {path};").expect("writing to a string cannot fail");
    } else {
        writeln!(output, "pub use {path} as {rust_name};")
            .expect("writing to a string cannot fail");
    }
}

pub(super) fn projected_callback_input_expression(
    value: &str,
    ty: &crate::rust_interop::projection::ProjectedType,
    rust_type: &str,
) -> String {
    let borrowed = rust_type.trim_start().starts_with('&');
    match ty {
        crate::rust_interop::projection::ProjectedType::Int
        | crate::rust_interop::projection::ProjectedType::RustInt(_)
            if borrowed =>
        {
            projected_result_expression(&format!("*{value}"), ty)
        }
        crate::rust_interop::projection::ProjectedType::String
        | crate::rust_interop::projection::ProjectedType::Bytes
            if borrowed =>
        {
            format!("({value}).to_owned()")
        }
        _ => projected_result_expression(value, ty),
    }
}
fn callback_parameter_rust_type(rust_type: &str) -> String {
    let mut output = String::with_capacity(rust_type.len());
    let mut characters = rust_type.chars().peekable();
    while let Some(character) = characters.next() {
        if character != '\'' {
            output.push(character);
            continue;
        }
        let mut lifetime = String::new();
        while characters
            .peek()
            .is_some_and(|character| character.is_ascii_alphanumeric() || *character == '_')
        {
            lifetime.push(characters.next().expect("peeked lifetime character"));
        }
        if lifetime == "static" {
            output.push_str("'static");
        } else {
            output.push_str("'_");
        }
    }
    output
}

pub(super) fn projected_callback_output_expression(
    value: &str,
    ty: &crate::rust_interop::projection::ProjectedType,
    package: &SemanticPackage,
) -> String {
    match ty {
        crate::rust_interop::projection::ProjectedType::InvocationScoped { .. } => {
            format!("{value}.into()")
        }
        _ => projected_argument_expression(value, ty, package),
    }
}

pub(super) fn projected_callback_argument_input(
    value: &str,
    ty: &crate::rust_interop::projection::ProjectedType,
    rust_type: &str,
    borrowed: bool,
    package: &SemanticPackage,
) -> (String, bool) {
    if let crate::rust_interop::projection::ProjectedType::OwnedInterface { .. } = ty {
        return (projected_owned_callback_input(value, ty, package), false);
    }
    let reference = if borrowed {
        match syn::parse_str::<syn::Type>(rust_type) {
            Ok(syn::Type::Reference(reference)) => Some(reference),
            _ => None,
        }
    } else {
        None
    };
    if reference
        .as_ref()
        .is_some_and(|reference| ty.has_identity_callback_borrow(reference))
    {
        return (value.to_owned(), false);
    }
    let converted = projected_callback_input_expression(value, ty, rust_type);
    if borrowed {
        let mutable = reference.is_some_and(|reference| reference.mutability.is_some());
        (
            format!("&{}{converted}", if mutable { "mut " } else { "" }),
            true,
        )
    } else {
        (converted, false)
    }
}

fn projected_owned_callback_input(
    value: &str,
    ty: &crate::rust_interop::projection::ProjectedType,
    package: &SemanticPackage,
) -> String {
    use crate::rust_interop::projection::{ProjectedKind, ProjectedType};

    let ProjectedType::OwnedInterface { rust_path, .. } = ty else {
        unreachable!("owned callback interface conversion requires an owned object");
    };
    let (namespace, name) = package
        .projection
        .owner_for_projected_type(ty)
        .expect("admitted callback interface has a source owner");
    let item = package
        .projection
        .item(&namespace, &name)
        .expect("source interface");
    let ProjectedKind::Interface(interface) = &item.kind else {
        unreachable!("callback payload owner is an interface");
    };
    let identity = ObjectIdentity::new(&namespace, &name);
    let source = crate::lowering::helpers::rust_object_type_name(package, &identity);
    let protocol = format!("{source}Protocol");
    let mut bridge = format!(
        "{{ struct Adapter(std::sync::Arc<std::sync::Mutex<{rust_path}>>); \
         impl {protocol} for Adapter {{ \
         fn clone_box(&self) -> Box<dyn {protocol}> {{ Box::new(Self(self.0.clone())) }} \
         fn separate_box(&self) -> Box<dyn {protocol}> {{ self.clone_box() }}"
    );
    for method in &interface.methods {
        let function = &method.function;
        let contract = package
            .units
            .iter()
            .filter(|unit| unit.namespace == namespace)
            .flat_map(|unit| &unit.functions)
            .find(|contract| {
                contract.owner_identity.as_ref() == Some(&identity)
                    && contract.name == function.name
            })
            .expect("projected callback interface method has a source contract");
        let result = contract
            .return_type
            .clone()
            .map_or_else(|| "()".to_owned(), |ty| rust_value_type(package, ty));
        let name = crate::lowering::helpers::function_name(package, contract);
        let trait_path = method.owner_rust_path.as_deref().unwrap_or(&item.rust_path);
        let native_method = rust_name(&function.name);
        let receiver =
            "let receiver = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);";
        let call = format!("{trait_path}::{native_method}(&**receiver)");
        let converted = projected_result_expression("value", &function.result);
        if function.is_async {
            let send = crate::lowering::helpers::future_send_bound(contract.task_transferability);
            writeln!(
                bridge,
                "fn {name}(&self) -> std::pin::Pin<Box<dyn Future<Output = {result}>{send} + '_>> {{ \
                 let future = {{ {receiver} std::future::IntoFuture::into_future({call}) }}; \
                 Box::pin(async move {{ let value = future.await; {converted} }}) }}"
            )
            .expect("writing cannot fail");
        } else {
            writeln!(
                bridge,
                "fn {name}(&self) -> {result} {{ {receiver} let value = {call}; {converted} }}"
            )
            .expect("writing cannot fail");
        }
    }
    write!(
        bridge,
        "}} {source}(Box::new(Adapter(std::sync::Arc::new(std::sync::Mutex::new({value}))))) }}"
    )
    .expect("writing cannot fail");
    bridge
}

/// A Rust callback without an error return must leave through the native
/// panic boundary. Transport the failure to that boundary without firing the
/// process panic hook for a handled conversion error.
pub(super) fn native_callback_result(boundary: &str, package: &SemanticPackage) -> String {
    let failure = if package.profile.panic == crate::PanicProfile::Abort {
        "panic!(\"{}\", error.render())"
    } else {
        "std::panic::resume_unwind(std::boxed::Box::new(error.render()))"
    };
    format!("{boundary}.unwrap_or_else(|error| {failure})")
}

/// Only a throwing source or a fallible result conversion needs the
/// callback's error boundary. Widening a native input cannot fail.
pub(super) fn projected_callback_body(
    call: &str,
    result: &crate::rust_interop::projection::ProjectedType,
    package: &SemanticPackage,
    throws: bool,
) -> String {
    let throwing_call;
    let call = if throws {
        throwing_call = native_callback_result(
            &format!("{call}.map_err(crate::TerraneForeignError)"),
            package,
        );
        &throwing_call
    } else {
        call
    };
    if result.has_identity_representation() {
        return projected_callback_output_expression(call, result, package);
    }
    // Invoke once, outside the conversion closure. This also keeps awaits
    // and mutable receiver effects in the original invocation.
    let converted = projected_callback_output_expression("callback_value", result, package);
    let boundary = format!("(|| Ok::<_, crate::TerraneForeignError>({converted}))()");
    let converted = native_callback_result(&boundary, package);
    format!("{{ let callback_value = {call}; {converted} }}")
}

fn projected_callback_argument(
    name: &str,
    callback: &crate::rust_interop::projection::ProjectedType,
    package: &SemanticPackage,
) -> String {
    let crate::rust_interop::projection::ProjectedType::Callback {
        parameters,
        parameter_rust_types,
        parameter_borrows,
        result,
        invocation_mode,
        is_async,
        ..
    } = callback
    else {
        unreachable!("callback conversion requires its selected callback contract")
    };
    let invocation_mode = *invocation_mode;
    let is_async = *is_async;
    let result = result.as_ref();
    let rust_parameters = parameters
        .iter()
        .enumerate()
        .map(|(index, parameter)| {
            let rust_type = match parameter {
                // The structured interface carries the consumer's Cargo extern.
                crate::rust_interop::projection::ProjectedType::OwnedInterface {
                    rust_path,
                    ..
                } => rust_path.clone(),
                _ => callback_parameter_rust_type(
                    &parameter_rust_types
                        .get(index)
                        .map_or_else(|| parameter.rust_type(), Clone::clone),
                ),
            };
            format!("callback_argument_{index}: {rust_type}")
        })
        .collect::<Vec<_>>()
        .join(", ");
    let call_arguments = parameters
        .iter()
        .enumerate()
        .map(|(index, parameter)| {
            let native = parameter_rust_types.get(index);
            let rust_type = native.map_or_else(
                || std::borrow::Cow::Owned(parameter.rust_type()),
                |native| std::borrow::Cow::Borrowed(native.as_str()),
            );
            projected_callback_argument_input(
                &format!("callback_argument_{index}"),
                parameter,
                &rust_type,
                parameter_borrows.get(index) == Some(&true),
                package,
            )
            .0
        })
        .collect::<Vec<_>>();
    let direct_arguments = call_arguments.join(", ");
    let invoke = if invocation_mode == InvocationMode::Shared {
        format!("(callback)({direct_arguments})")
    } else {
        let comma = if call_arguments.len() == 1 { "," } else { "" };
        format!("callback.call(({direct_arguments}{comma}))")
    };
    let body = projected_callback_body(
        if is_async {
            "callback_future.await"
        } else {
            &invoke
        },
        result,
        package,
        false,
    );
    // Argument lowering supplies an owned callback snapshot. Move it into the
    // adapter; only repeated async invocations need another handle below.
    let capture = name;
    if is_async {
        if invocation_mode == InvocationMode::Shared {
            format!(
                "{{ let callback = {capture}; move |{rust_parameters}| {{ let callback = callback.clone(); let callback_future = callback({direct_arguments}); Box::pin(async move {{ {body} }}) }} }}"
            )
        } else {
            format!(
                "{{ let callback = {capture}; move |{rust_parameters}| {{ let callback_future = {invoke}; Box::pin(async move {{ {body} }}) }} }}"
            )
        }
    } else {
        format!("{{ let callback = {capture}; move |{rust_parameters}| {{ {body} }} }}")
    }
}

pub(super) fn projected_argument_expression(
    name: &str,
    ty: &crate::rust_interop::projection::ProjectedType,
    package: &SemanticPackage,
) -> String {
    use crate::rust_interop::projection::native_binding::InputConversion;
    match ty.native_input() {
        InputConversion::CheckedInteger(rust_type) => format!(
            "terrane_int_support::coerce::<{rust_type}>(&{name}).map_err(|error| crate::TerraneForeignError(crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE)))?"
        ),
        InputConversion::UnicodeScalar => format!(
            "{name}.parse::<char>().map_err(|_| crate::TerraneForeignError(crate::TerraneError::raised_with_message(crate::TerraneErrorKind::CoercionError, \"projected `char` requires exactly one Unicode scalar\", crate::TERRANE_NO_SITE)))?"
        ),
        InputConversion::OwnedInterface(carrier) => {
            format!("{}::new({name})", carrier.rust_constructor())
        }
        InputConversion::Callback { signature, carrier } => {
            let callback = projected_callback_argument(name, signature, package);
            match carrier {
                Some(carrier) => format!("{}::new({callback})", carrier.rust_constructor()),
                None => callback,
            }
        }
        InputConversion::Optional(inner) => {
            let converted = projected_argument_expression("value", inner, package);
            let native = inner.rust_type();
            format!(
                "{name}.map(|value| -> Result<{native}, crate::TerraneForeignError> {{ Ok({converted}) }}).transpose()?"
            )
        }
        InputConversion::Sequence {
            destination: rust_path,
            item,
            vector,
        } => {
            if vector {
                let consume = if crate::semantics::projected_type_is_cloneable(package, item)
                    == Some(false)
                {
                    "into_unique_vec"
                } else {
                    "into_vec"
                };
                if item.has_identity_representation() {
                    format!("{name}.{consume}()")
                } else {
                    let converted = projected_argument_expression("item", item, package);
                    format!(
                        "{name}.{consume}().into_iter().map(|item| -> Result<_, crate::TerraneForeignError> {{ Ok({converted}) }}).collect::<Result<{rust_path}, _>>()?"
                    )
                }
            } else {
                let converted = projected_argument_expression("item", item, package);
                format!(
                    "{name}.into_iter().map(|item| -> Result<_, crate::TerraneForeignError> {{ Ok({converted}) }}).collect::<Result<{rust_path}, _>>()?"
                )
            }
        }
        InputConversion::Set {
            destination: rust_path,
            item,
        } => {
            let converted = projected_argument_expression("item", item, package);
            format!(
                "{name}.into_iter().map(|item| -> Result<_, crate::TerraneForeignError> {{ Ok({converted}) }}).collect::<Result<{rust_path}, _>>()?"
            )
        }
        InputConversion::Map {
            destination: rust_path,
            key,
            value,
        } => {
            let key = projected_argument_expression("key", key, package);
            let value = projected_argument_expression("value", value, package);
            format!(
                "{name}.into_iter().map(|(key, value)| -> Result<_, crate::TerraneForeignError> {{ Ok(({key}, {value})) }}).collect::<Result<{rust_path}, _>>()?"
            )
        }
        InputConversion::Tuple(items) => {
            let converted = items
                .iter()
                .map(|item| {
                    projected_argument_expression(
                        "tuple_items.next().expect(\"validated projected tuple length\")",
                        item,
                        package,
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let consume =
                if crate::semantics::projected_type_is_cloneable(package, ty) == Some(false) {
                    "into_unique_vec"
                } else {
                    "into_vec"
                };
            // Use the same residual conversion as other checked operands,
            // including when the enclosing macro also carries source errors.
            format!(
                "{{ let tuple_value = {name}; if tuple_value.length() != {} {{ Err::<(), _>(crate::TerraneForeignError(crate::TerraneError::custom_raised(crate::TERRANE_DEPENDENCY_ERROR, \"projected tuple length did not match its checked type\", crate::TERRANE_NO_SITE)))?; }} let mut tuple_items = tuple_value.{consume}().into_iter(); ({converted},) }}",
                items.len(),
            )
        }
        InputConversion::Pass => name.to_owned(),
    }
}

pub(super) fn projected_result_expression(
    value: &str,
    ty: &crate::rust_interop::projection::ProjectedType,
) -> String {
    use crate::rust_interop::projection::native_binding::OutputConversion;
    match ty.native_output() {
        OutputConversion::WidenI64 => {
            format!("terrane_int_support::Int::from(i128::from({value}))")
        }
        OutputConversion::WidenUnsigned => {
            format!("terrane_int_support::Int::from_u128({value} as u128)")
        }
        OutputConversion::WidenSigned => {
            format!("terrane_int_support::Int::from({value} as i128)")
        }
        OutputConversion::CopyBorrowedLeaf => {
            format!("{value}.to_owned()")
        }
        OutputConversion::UnicodeText => format!("{value}.to_string()"),
        OutputConversion::Optional(inner) => {
            let converted = projected_result_expression("value", inner);
            format!("{value}.map(|value| {converted})")
        }
        OutputConversion::IterationStep(item) => {
            let converted = projected_result_expression("item", item);
            format!(
                "match {value} {{ Some(item) => terrane_collection_support::AsyncIterationStep::item({converted}), None => terrane_collection_support::AsyncIterationStep::end() }}"
            )
        }
        OutputConversion::SinkOutcome => {
            format!("terrane_collection_support::AsyncSinkOutcome::from_accepted({value})")
        }
        OutputConversion::Sequence(item) => {
            if item.has_identity_representation() {
                format!("terrane_collection_support::List::new({value})")
            } else {
                let converted = projected_result_expression("item", item);
                format!(
                    "terrane_collection_support::List::new({value}.into_iter().map(|item| {converted}).collect())"
                )
            }
        }
        OutputConversion::Map {
            key,
            value: item,
            ordered,
        } => {
            let key = projected_result_expression("key", key);
            let item = projected_result_expression("item", item);
            let collection = if ordered { "Map" } else { "UnorderedMap" };
            format!(
                "terrane_collection_support::{collection}::new({value}.into_iter().map(|(key, item)| terrane_collection_support::Entry::new({key}, {item})).collect())"
            )
        }
        OutputConversion::Set { item, ordered } => {
            let converted = projected_result_expression("item", item);
            let collection = if ordered { "Set" } else { "UnorderedSet" };
            format!(
                "terrane_collection_support::{collection}::new({value}.into_iter().map(|item| {converted}).collect())"
            )
        }
        OutputConversion::Tuple(items) => format!(
            "terrane_collection_support::Tuple::new(vec![{}])",
            items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    projected_result_expression(&format!("{value}.{index}"), item)
                })
                .collect::<Vec<_>>()
                .join(", ")
        ),
        OutputConversion::Pass => value.to_owned(),
    }
}

pub(super) type StaticMethodReferences = BTreeSet<(String, String, String)>;

pub(super) fn index_projected_static_method_references(
    package: &SemanticPackage,
) -> StaticMethodReferences {
    fn collect(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        references: &mut StaticMethodReferences,
    ) {
        // Direct specialized calls name the native function, not its static shim.
        // Keep walking arguments: they can independently require projected wrappers.
        if node.kind == SyntaxKind::CallExpression
            && unit
                .projected_call_specializations
                .get(&(node.span.file, node.span.start, node.span.end))
                .is_some_and(|specialization| specialization.direct_projected_call)
            && node
                .children
                .first()
                .and_then(SyntaxNode::type_designator_head)
                .is_some_and(|callee| callee.kind == SyntaxKind::StaticMemberExpression)
        {
            for argument in node.children.iter().skip(1) {
                collect(package, unit, argument, references);
            }
            return;
        }
        if node.kind == SyntaxKind::StaticMemberExpression
            && let [receiver, member] = node.children.as_slice()
            && let Some(receiver_head) = receiver.type_designator_head()
            && let Some(symbol) = package.resolve_name_at(
                unit,
                receiver_head.span.start,
                &unit.source.text()[receiver_head.span.start..receiver_head.span.end],
            )
        {
            references.insert((
                symbol.namespace.clone(),
                symbol.name.clone(),
                unit.source.text()[member.span.start..member.span.end].to_owned(),
            ));
        }
        for child in &node.children {
            collect(package, unit, child, references);
        }
    }

    let mut references = BTreeSet::new();
    for unit in &package.units {
        if unit.bundled && unit.namespace.starts_with("/deps/") {
            continue;
        }
        collect(package, unit, &unit.tree.root, &mut references);
    }
    references
}

fn invocation_scoped_rust_type(
    ty: &crate::rust_interop::projection::ProjectedType,
) -> Option<String> {
    match ty {
        crate::rust_interop::projection::ProjectedType::InvocationScoped {
            rust_type,
            lifetimes,
            ..
        } => Some(lifetimes.iter().fold(rust_type.clone(), |ty, lifetime| {
            ty.replace(lifetime, "'view")
        })),
        crate::rust_interop::projection::ProjectedType::Sequence { item, .. } => {
            invocation_scoped_rust_type(item)
                .map(|item| format!("terrane_collection_support::List<{item}>"))
        }
        _ => None,
    }
}
#[expect(
    clippy::too_many_lines,
    reason = "dependency shim emission keeps each generated branch beside the shared call contract"
)]
pub(super) fn emit_dependency_unit(
    package: &SemanticPackage,
    registry: &LoweringRegistry,
    unit: &SemanticUnit,
    static_method_references: &StaticMethodReferences,
    import_owners: &DependencyImportOwners,
) -> String {
    let mut output = String::new();
    emit_dependency_imports(package, import_owners, unit, &mut output);
    // Imported contracts retain their declaration span and only reference its native wrapper.
    for contract in unit.functions.iter().filter(|contract| {
        contract.span.file == unit.source.id() && (contract.owner.is_none() || contract.is_static)
    }) {
        let (item, binding, static_owner) =
            if let Some(owner) = contract.owner.as_deref().filter(|_| contract.is_static) {
                let Some(identity) = contract.owner_identity.as_ref() else {
                    continue;
                };
                if identity.namespace != unit.namespace || identity.name != owner {
                    // Public aliases call the canonical owner's single declaration.
                    continue;
                }
                if !static_method_references.contains(&(
                    identity.namespace.clone(),
                    identity.name.clone(),
                    contract.name.clone(),
                )) {
                    continue;
                }
                let type_name = unit
                    .descriptors
                    .iter()
                    .find(|object| object.identity.name == owner)
                    .map_or(owner, |object| object.name.as_str());
                let Some(item) = package.projection.item(&unit.namespace, type_name) else {
                    continue;
                };
                let Ok(Some(binding)) = package.projection.bind_native_method(
                    &identity.namespace,
                    type_name,
                    identity.native_projection.as_deref(),
                    &contract.name,
                    true,
                    contract.is_unsafe,
                ) else {
                    continue;
                };
                (item, binding, Some(type_name))
            } else {
                let Some(item) = package.projection.item(&unit.namespace, &contract.name) else {
                    continue;
                };
                let Ok(Some(binding)) = package
                    .projection
                    .bind_native_function(&unit.namespace, &contract.name)
                else {
                    continue;
                };
                (item, binding, None)
            };
        let projected = binding.projected().expect("static or free binding");
        if static_owner.is_some() && projected.enum_operation.is_some() {
            continue;
        }
        let execution = projected.native_execution();
        let failure = projected.native_failure();
        if projected
            .generic_parameters
            .iter()
            .any(|generic| generic.input_selected)
        {
            continue;
        }
        if projected.chain_role == Some(crate::rust_interop::projection::ChainRole::Root) {
            continue;
        }
        for (parameter, projected) in contract.parameters.iter().zip(&projected.parameters) {
            // Native generic callback parameters retain their Rust ABI; only
            // erased parameters require runtime callable carriers.
            if projected.generic_parameter.is_none()
                && !matches!(
                    projected.ty,
                    crate::rust_interop::projection::ProjectedType::Callback {
                        native_bound: Some(_),
                        ..
                    }
                )
                && let Some(value_type) = &parameter.value_type
            {
                registry.require_callable_type(value_type);
            }
        }
        if let Some(value_type) = &contract.return_type {
            registry.require_callable_type(value_type);
        }
        let invocation_scoped = matches!(
            projected.result,
            crate::rust_interop::projection::ProjectedType::InvocationScoped { .. }
        );
        let dependency_name = package
            .projection
            .dependency_for_namespace(&unit.namespace)
            .map_or_else(
                || {
                    crate::rust_ir::rust_callable_origin(&item.rust_path)
                        .map_or_else(|| "dependency".to_owned(), |(crate_name, _)| crate_name)
                },
                |dependency| dependency.package.clone(),
            );
        let parameters = contract
            .parameters
            .iter()
            .zip(&projected.parameters)
            .map(|(parameter, projected)| {
                let value_type = if matches!(
                    &projected.ty,
                    crate::rust_interop::projection::ProjectedType::Callback {
                        native_bound: Some(_),
                        ..
                    }
                ) {
                    "TerraneNativeCallback".to_owned()
                } else if let Some(value_type) = invocation_scoped_rust_type(&projected.ty) {
                    value_type
                } else {
                    projected.generic_parameter.clone().unwrap_or_else(|| {
                        parameter.value_type.clone().map_or_else(
                            || "()".to_owned(),
                            |value_type| rust_value_type(package, value_type),
                        )
                    })
                };
                let value_type = if invocation_scoped
                    && projected.borrowed
                    && let Some(rest) = value_type.strip_prefix('&')
                {
                    format!("&'view {}", rest.trim_start())
                } else {
                    value_type
                };
                let value_type = if projected.borrowed_str {
                    if projected.requires_static_text_literal() {
                        "&'static str".to_owned()
                    } else if invocation_scoped {
                        "&'view str".to_owned()
                    } else {
                        "&str".to_owned()
                    }
                } else if projected.preserves_borrowed_storage()
                    && matches!(
                        projected.ty,
                        crate::rust_interop::projection::ProjectedType::Sequence { .. }
                    )
                {
                    format!(
                        "&{}{}",
                        if invocation_scoped { "'view " } else { "" },
                        projected.ty.rust_type()
                    )
                } else {
                    value_type
                };
                format!(
                    "{}: {}{}",
                    crate::lowering::parameter_source_rust_name(
                        unit,
                        &parameter.name,
                        parameter.span
                    ),
                    if projected.preserves_borrowed_storage()
                        && !projected.borrowed_str
                        && !matches!(
                            projected.ty,
                            crate::rust_interop::projection::ProjectedType::Sequence { .. }
                        )
                        && !matches!(
                            parameter.value_type.as_ref(),
                            Some(ValueType::Reference(_) | ValueType::SharedReference(_))
                        )
                    {
                        if projected.mutable_borrow {
                            "&mut "
                        } else {
                            "&"
                        }
                    } else {
                        ""
                    },
                    value_type,
                )
            })
            .collect::<Vec<_>>();
        let mut argument_conversions = Vec::new();
        let mut arguments = Vec::new();
        for (parameter, projected) in contract.parameters.iter().zip(&projected.parameters) {
            let name =
                crate::lowering::parameter_source_rust_name(unit, &parameter.name, parameter.span);
            if matches!(
                &projected.ty,
                crate::rust_interop::projection::ProjectedType::Callback {
                    native_bound: Some(_),
                    ..
                }
            ) || projected.generic_parameter.is_some()
                && matches!(
                    &projected.ty,
                    crate::rust_interop::projection::ProjectedType::Callback { result, .. }
                        if matches!(
                            result.as_ref(),
                            crate::rust_interop::projection::ProjectedType::InvocationScoped {
                                ..
                            }
                        )
                )
            {
                arguments.push(name);
                continue;
            }
            if let crate::rust_interop::projection::ProjectedType::Foreign { rust_path, .. } =
                &projected.ty
                && let Some((setup, view)) =
                    projected_descriptor_view(package, rust_path, &name, !projected.borrowed)
            {
                let view_name = format!("__terrane_view_{}", name.trim_start_matches('_'));
                argument_conversions.push(format!("    {setup}let {view_name} = {view};"));
                arguments.push(if projected.borrowed {
                    format!("&{view_name}")
                } else {
                    view_name
                });
                continue;
            }
            if projected.borrowed
                && matches!(
                    projected.ty,
                    crate::rust_interop::projection::ProjectedType::Foreign { .. }
                )
            {
                arguments.push(name);
                continue;
            }
            if projected.borrowed
                && matches!(
                    projected.ty,
                    crate::rust_interop::projection::ProjectedType::String
                        | crate::rust_interop::projection::ProjectedType::Bytes
                )
            {
                arguments.push(name);
                continue;
            }
            if projected.preserves_borrowed_storage()
                && matches!(
                    projected.ty,
                    crate::rust_interop::projection::ProjectedType::Sequence { .. }
                )
            {
                arguments.push(name);
                continue;
            }
            if projected.borrowed
                && matches!(
                    projected.ty,
                    crate::rust_interop::projection::ProjectedType::Bool
                        | crate::rust_interop::projection::ProjectedType::FixedInt(_)
                )
            {
                arguments.push(if invocation_scoped {
                    name
                } else {
                    format!("&{name}")
                });
                continue;
            }
            let source = if projected.borrowed
                && matches!(
                    parameter.binding_value_type(),
                    Some(ValueType::Reference(_) | ValueType::SharedReference(_))
                ) {
                if matches!(
                    projected.ty,
                    crate::rust_interop::projection::ProjectedType::Callback { .. }
                ) {
                    format!("(*{name}).clone()")
                } else {
                    format!("*{name}")
                }
            } else {
                name.clone()
            };
            let value = projected_argument_expression(&source, &projected.ty, package);
            argument_conversions.push(format!(
                "    let {}{name} = {value};",
                if projected.mutable_borrow { "mut " } else { "" }
            ));
            arguments.push(if projected.mutable_borrow {
                format!("&mut {name}")
            } else if projected.borrowed {
                format!("&{name}")
            } else {
                name
            });
        }
        let arguments = arguments.join(", ");
        let value = match &projected.result {
            crate::rust_interop::projection::ProjectedType::InvocationScoped {
                rust_type,
                lifetimes,
                ..
            } => lifetimes.iter().fold(rust_type.clone(), |ty, lifetime| {
                ty.replace(lifetime, "'view")
            }),
            crate::rust_interop::projection::ProjectedType::Foreign { rust_path, .. }
                if rust_path.contains('<') =>
            {
                rust_path.clone()
            }
            _ => projected.destination_result.as_ref().map_or_else(
                || {
                    contract.return_type.clone().map_or_else(
                        || "()".to_owned(),
                        |value_type| rust_value_type(package, value_type),
                    )
                },
                |_| projected.result.rust_type(),
            ),
        };
        let result = format!("Result<{value}, crate::TerraneForeignError>");
        let (error_kind, error_message) = failure
            .error_type()
            .and_then(|rust_path| {
                package
                    .projection
                    .projected_error_identity(rust_path)
                    .map(|(namespace, name)| (format!("{namespace}::{name}"), name.to_owned()))
            })
            .map_or_else(
                || {
                    (
                        "TERRANE_DEPENDENCY_ERROR".to_owned(),
                        format!(
                            "format!(\"Rust dependency `{{}}` member `{{}}` failed: {{error}}\", {dependency_name:?}, {:?})",
                            crate::rust_ir::rust_type_constructor(&item.rust_path)
                                .as_deref()
                                .unwrap_or(&item.rust_path),
                        ),
                    )
                },
                |(identity, name)| {
                    let descriptor = registry.register_descriptor(&identity, &name);
                    (
                        format!("DescriptorId({descriptor})"),
                        "error.to_string()".to_owned(),
                    )
                },
            );
        let converted_value = match (failure, &projected.result) {
            (
                NativeFailure::OptionalResult(_),
                crate::rust_interop::projection::ProjectedType::Optional(inner),
            ) => projected_result_expression("value", inner),
            _ if projected.destination_result.is_some() => "value".to_owned(),
            _ => projected_result_expression("value", &projected.result),
        };
        let unit_variant = package.projection.is_unit_variant(item);
        if unit_variant {
            writeln!(
                output,
                "/// Projected enum variant constructor for `{}`.",
                item.rust_path
            )
            .expect("writing to a string cannot fail");
        }
        let mut generic_parameters = Vec::new();
        let mut generic_parameter_names = BTreeSet::new();
        if let Some(owner_item) =
            static_owner.and_then(|owner| package.projection.item(&unit.namespace, owner))
        {
            let owner_generics = if projected.native_owner.is_some() {
                projected.operation_owner_generics.as_slice()
            } else {
                match &owner_item.kind {
                    crate::rust_interop::projection::ProjectedKind::ForeignType {
                        generic_parameters,
                        ..
                    }
                    | crate::rust_interop::projection::ProjectedKind::Enum {
                        generic_parameters,
                        ..
                    } => generic_parameters.as_slice(),
                    _ => &[],
                }
            };
            for parameter in owner_generics {
                if generic_parameter_names.insert(parameter.name.clone()) {
                    generic_parameters.push(if parameter.rust_bounds.is_empty() {
                        parameter.name.clone()
                    } else {
                        format!("{}: {}", parameter.name, parameter.rust_bounds.join(" + "))
                    });
                }
            }
        }
        if invocation_scoped {
            generic_parameters.push("'view".to_owned());
        }
        for parameter in &projected.parameters {
            let Some(name) = &parameter.generic_parameter else {
                continue;
            };
            if !generic_parameter_names.insert(name.clone()) {
                continue;
            }
            generic_parameters.push(if parameter.generic_bounds.is_empty() {
                name.clone()
            } else {
                format!("{name}: {}", parameter.generic_bounds.join(" + "))
            });
        }
        if let Some(native_bound) = projected.parameters.iter().find_map(|parameter| {
            let crate::rust_interop::projection::ProjectedType::Callback {
                native_bound: Some(native_bound),
                ..
            } = &parameter.ty
            else {
                return None;
            };
            Some(native_bound)
        }) {
            generic_parameters.push(format!("TerraneNativeCallback: {native_bound}"));
        }
        if let Some(destination) = &projected.destination_result {
            for parameter in &destination.parameters {
                if !generic_parameter_names.insert(parameter.name.clone()) {
                    continue;
                }
                generic_parameters.push(if parameter.rust_bounds.is_empty() {
                    parameter.name.clone()
                } else {
                    format!("{}: {}", parameter.name, parameter.rust_bounds.join(" + "))
                });
            }
        }
        let generic_declaration = if generic_parameters.is_empty() {
            String::new()
        } else {
            format!("<{}>", generic_parameters.join(", "))
        };
        if projected.is_unsafe {
            writeln!(output, "#[allow(unsafe_code)]").expect("writing to a string cannot fail");
        }
        writeln!(
            output,
            "pub {}{}fn {}{generic_declaration}({}) -> {result} {{",
            if projected.is_async { "async " } else { "" },
            if projected.is_unsafe { "unsafe " } else { "" },
            static_owner.map_or_else(
                || function_name(package, contract),
                |_| projected_static_shim_name(package, contract),
            ),
            parameters.join(", ")
        )
        .expect("writing to a string cannot fail");
        for conversion in argument_conversions {
            writeln!(output, "{conversion}").expect("writing to a string cannot fail");
        }
        let value_path = rust_value_path(
            binding
                .target_path()
                .expect("verified static or free target"),
        );
        let call = if unit_variant {
            value_path
        } else {
            let generic_arguments =
                projected
                    .destination_result
                    .as_ref()
                    .map_or_else(String::new, |_| {
                        format!(
                            "::<{}>",
                            projected
                                .rust_generic_arguments
                                .iter()
                                .map(|argument| match argument {
                                    crate::rust_interop::projection::ProjectedType::Callback {
                                        ..
                                    } => "_".to_owned(),
                                    crate::rust_interop::projection::ProjectedType::Generic(name)
                                        if projected.parameters.iter().any(|parameter| {
                                            parameter.generic_parameter.as_deref()
                                                == Some(name.as_str())
                                                && matches!(
                                                    parameter.ty,
                                                    crate::rust_interop::projection::ProjectedType::Callback { .. }
                                                )
                                        }) =>
                                    {
                                        "_".to_owned()
                                    }
                                    _ => package
                                        .projection
                                        .canonical_native_type(&argument.rust_type())
                                        .into_owned(),
                                })
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    });
            let call = format!("{value_path}{generic_arguments}({arguments})");
            if projected.is_unsafe {
                format!("unsafe {{ {call} }}")
            } else {
                call
            }
        };
        let invocation = match execution {
            NativeExecution::IntoFuture { .. } => {
                format!("std::future::IntoFuture::into_future({call}).await")
            }
            NativeExecution::Future => format!("{call}.await"),
            NativeExecution::Immediate => call.clone(),
        };
        let caught = match execution {
            NativeExecution::IntoFuture { .. } => format!(
                "crate::__terrane_dependency_await_unwind(std::future::IntoFuture::into_future({call})).await"
            ),
            NativeExecution::Future => {
                format!("crate::__terrane_dependency_await_unwind({call}).await")
            }
            NativeExecution::Immediate => {
                format!("std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {call}))")
            }
        };
        if package.profile.panic == crate::package::PanicProfile::Abort {
            if matches!(failure, NativeFailure::OptionalResult(_)) {
                writeln!(
                    output,
                    "    match {invocation} {{\n        None => Ok(None),\n        Some(Ok(value)) => Ok(Some({converted_value})),\n        Some(Err(error)) => Err(crate::TerraneForeignError(crate::TerraneError::custom_raised(crate::{error_kind}, {error_message}, crate::TERRANE_NO_SITE))),\n    }}",
                )
                .expect("writing to a string cannot fail");
            } else if matches!(failure, NativeFailure::Result(_)) {
                writeln!(
                    output,
                    "    match {invocation} {{\n        Ok(value) => Ok({converted_value}),\n        Err(error) => Err(crate::TerraneForeignError(crate::TerraneError::custom_raised(crate::{error_kind}, {error_message}, crate::TERRANE_NO_SITE))),\n    }}",
                )
                .expect("writing to a string cannot fail");
            } else {
                writeln!(
                    output,
                    "    let value = {invocation};\n    Ok({converted_value})",
                )
                .expect("writing to a string cannot fail");
            }
        } else if matches!(failure, NativeFailure::OptionalResult(_)) {
            writeln!(
                output,
                "    match {caught} {{\n        Ok(None) => Ok(None),\n        Ok(Some(Ok(value))) => Ok(Some({converted_value})),\n        Ok(Some(Err(error))) => Err(crate::TerraneForeignError(crate::TerraneError::custom_raised(crate::{error_kind}, {error_message}, crate::TERRANE_NO_SITE))),\n        Err(payload) => Err(crate::__terrane_dependency_panic(payload, {:?}, {:?})),\n    }}",
                dependency_name,
                item.rust_path,
            )
            .expect("writing to a string cannot fail");
        } else if matches!(failure, NativeFailure::Result(_)) {
            writeln!(
                output,
                "    match {caught} {{\n        Ok(Ok(value)) => Ok({converted_value}),\n        Ok(Err(error)) => Err(crate::TerraneForeignError(crate::TerraneError::custom_raised(crate::{error_kind}, {error_message}, crate::TERRANE_NO_SITE))),\n        Err(payload) => Err(crate::__terrane_dependency_panic(payload, {:?}, {:?})),\n    }}",
                dependency_name,
                item.rust_path,
            )
            .expect("writing to a string cannot fail");
        } else {
            writeln!(
                output,
                "    match {caught} {{\n        Ok(value) => Ok({converted_value}),\n        Err(payload) => Err(crate::__terrane_dependency_panic(payload, {:?}, {:?})),\n    }}",
                dependency_name,
                item.rust_path,
            )
            .expect("writing to a string cannot fail");
        }

        output.push_str("}\n");
    }
    output
}
pub(super) fn projected_static_shim_name(
    package: &SemanticPackage,
    contract: &FunctionContract,
) -> String {
    let owner = contract
        .owner_identity
        .as_ref()
        .expect("projected static methods retain their descriptor owner");
    let owner = crate::lowering::helpers::rust_object_type_name(package, owner);
    // One generic root wrapper serves all applied arguments of its contract.
    let owner = owner
        .split_once('<')
        .map_or(owner.as_str(), |(root, _)| root);
    format!(
        "terrane_static_{}_{}",
        rust_name(owner).trim_start_matches('_'),
        function_name(package, contract)
    )
}
pub(super) fn rust_value_path(path: &str) -> String {
    let Some(arguments) = path.find('<') else {
        return path.to_owned();
    };
    let head = &path[..arguments];
    if head.is_empty() || head.ends_with("::") {
        // Native UFCS and already applied value paths need no extra turbofish.
        path.to_owned()
    } else {
        format!("{head}::{}", &path[arguments..])
    }
}

#[cfg(test)]
mod tests {
    use super::rust_type_contains_infer;

    #[test]
    fn import_guard_fails_closed() {
        for (path, expected) in [
            ("native::Owner<_>", true),
            ("native::Owner<Option<_>>", true),
            ("native::Owner<_,", true),
            ("native::Owner<'_>", false),
            ("native::Owner<has_underscore>", false),
            ("native::Owner<u8>", false),
        ] {
            assert_eq!(rust_type_contains_infer(path), expected, "{path}");
        }
    }
}
