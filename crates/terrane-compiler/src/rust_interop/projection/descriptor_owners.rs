//! Publish opaque native backing owners as real importable nominal declarations.
//! A source-only placeholder cannot carry binding, native identity or capability
//! proofs. Descriptor fields and closed weak handles share this publication path.
use super::{
    BTreeMap, HashMap, Id, Item, ItemSummary, ProjectedBoundaryCapabilities, ProjectedDependency,
    ProjectedFieldConversion, ProjectedItem, ProjectedKind, ProjectedType,
};
use terrane_ir_interop::fields::native_field_capabilities;

pub(super) fn owned_field_conversion(
    canonical: &str,
    id: Id,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
) -> ProjectedFieldConversion {
    let capabilities = native_field_capabilities(canonical, id, index, paths);
    ProjectedFieldConversion::OwnedNative {
        cloneable: capabilities.cloneable,
        copyable: capabilities.copyable,
    }
}

// An opaque backing is a fallback. Publishing it while projecting a single
// document can shadow a full declaration from a different crate or fragment.
pub(super) fn add_backing_owners(dependencies: &mut [ProjectedDependency]) {
    let mut pending = Vec::new();
    for (index, dependency) in dependencies.iter().enumerate() {
        let referenced = backing_types(&dependency.items);
        if !referenced.is_empty() {
            pending.push((index, referenced));
        }
    }
    if pending.is_empty() {
        return;
    }
    let declared = dependencies
        .iter()
        .flat_map(|dependency| &dependency.items)
        .filter(|item| {
            matches!(
                item.kind,
                ProjectedKind::ForeignType { .. }
                    | ProjectedKind::Enum { .. }
                    | ProjectedKind::Interface(_)
            )
        })
        .map(|item| item.rust_path.as_str())
        .collect::<std::collections::HashSet<_>>();
    for (_, referenced) in &mut pending {
        referenced.retain(|path, _| !declared.contains(path.as_str()));
    }
    for (index, referenced) in pending {
        if !referenced.is_empty() {
            let dependency = &mut dependencies[index];
            let namespace = format!("/deps/{}", dependency.name.replace('_', "-"));
            publish(&mut dependency.items, &namespace, referenced);
        }
    }
}

fn backing_types(items: &[ProjectedItem]) -> BTreeMap<String, String> {
    let mut referenced = BTreeMap::new();
    let mut signature_types = BTreeMap::new();
    for item in items {
        collect_signature_types(&item.kind, &mut signature_types);
        if let ProjectedKind::ForeignType {
            fields,
            borrowed_view: true,
            ..
        } = &item.kind
        {
            for field in fields {
                super::source_rendering::collect_foreign_type(&field.ty, &mut referenced);
            }
        }
    }
    signature_types.retain(|rust_path, _| is_weak_path(rust_path));
    let signature_aliases = super::source_rendering::foreign_aliases(&signature_types);
    for (rust_path, name) in signature_types {
        if weak_capabilities(&rust_path).is_some() {
            referenced.insert(
                rust_path.clone(),
                signature_aliases.get(&rust_path).cloned().unwrap_or(name),
            );
        }
    }
    referenced
}

fn publish(
    items: &mut Vec<ProjectedItem>,
    namespace: &str,
    mut referenced: BTreeMap<String, String>,
) {
    // Different descriptor fields may refer to distinct versions of the
    // same nominal. Neither backing owner gets the bare name by sort order.
    let mut names = std::collections::BTreeSet::new();
    if referenced.values().any(|name| !names.insert(name)) {
        referenced = super::source_rendering::foreign_aliases(&referenced);
    }
    for (rust_path, name) in referenced {
        if items
            .iter()
            .any(|item| item.namespace == namespace && item.name == name)
        {
            continue;
        }
        let weak = weak_capabilities(&rust_path);
        items.push(ProjectedItem {
            namespace: namespace.to_owned(),
            name,
            rust_path,
            docs: None,
            kind: ProjectedKind::ForeignType {
                methods: Vec::new(),
                static_methods: Vec::new(),
                constants: Vec::new(),
                constructor: None,
                fields: Vec::new(),
                borrowed_view: false,
                native_view_type: None,
                enum_payload: None,
                generic_parameters: Vec::new(),
                boundary: ProjectedBoundaryCapabilities::default(),
                displayable: false,
                cloneable: weak.is_some(),
                copyable: false,
                send: weak.is_some_and(|thread_safe| thread_safe),
                sync: weak.is_some_and(|thread_safe| thread_safe),
            },
        });
    }
}

fn collect_signature_types(kind: &ProjectedKind, foreign: &mut BTreeMap<String, String>) {
    use super::source_rendering::{collect_foreign_function, collect_foreign_type};
    match kind {
        ProjectedKind::Macro(_) => {}
        ProjectedKind::Function(function) => {
            collect_foreign_function(function, foreign);
        }
        ProjectedKind::ForeignType {
            methods,
            static_methods,
            constructor,
            fields,
            ..
        } => {
            for function in methods.iter().chain(static_methods).chain(constructor) {
                collect_foreign_function(function, foreign);
            }
            for field in fields {
                collect_foreign_type(&field.ty, foreign);
            }
        }
        ProjectedKind::Enum {
            methods,
            static_methods,
            variants,
            ..
        } => {
            for function in methods.iter().chain(static_methods) {
                collect_foreign_function(function, foreign);
            }
            for field in variants.iter().flat_map(|variant| &variant.fields) {
                collect_foreign_type(&field.ty, foreign);
            }
        }
        ProjectedKind::Interface(interface) => {
            for method in &interface.methods {
                collect_foreign_function(&method.function, foreign);
            }
        }
    }
}

// Weak<T> is always Clone; moving/sharing it across threads requires both
// Send and Sync on its pointee. The admission recipe preserves those exact
// dyn bounds rather than inferring them from a callback's invocation mode.
fn is_weak_path(rust_path: &str) -> bool {
    rust_path
        .split_once('<')
        .is_some_and(|(owner, _)| terrane_ir_interop::protocols::is_sync_weak(owner))
}

fn weak_capabilities(rust_path: &str) -> Option<bool> {
    if !is_weak_path(rust_path) {
        return None;
    }
    let syn::Type::Path(path) = syn::parse_str::<syn::Type>(rust_path).ok()? else {
        return None;
    };
    let syn::PathArguments::AngleBracketed(arguments) = &path.path.segments.last()?.arguments
    else {
        return None;
    };
    let syn::GenericArgument::Type(syn::Type::TraitObject(dynamic)) = arguments.args.first()?
    else {
        return None;
    };
    Some(terrane_ir_interop::protocols::weak_is_thread_safe(|path| {
        dynamic.bounds.iter().any(|bound| {
            let syn::TypeParamBound::Trait(bound) = bound else {
                return false;
            };
            let segments = &bound.path.segments;
            segments.len() == path.len()
                && segments
                    .iter()
                    .zip(path)
                    .all(|(segment, name)| segment.ident == name)
        })
    }))
}

pub(super) fn result_retains_view(ty: &ProjectedType) -> bool {
    match ty {
        ProjectedType::Reference { .. } | ProjectedType::InvocationScoped { .. } => true,
        ProjectedType::Optional(inner) | ProjectedType::Sequence { item: inner, .. } => {
            result_retains_view(inner)
        }
        ProjectedType::Tuple(items)
        | ProjectedType::Foreign {
            arguments: items, ..
        } => items.iter().any(result_retains_view),
        ProjectedType::Mapping { key, value, .. } => {
            result_retains_view(key) || result_retains_view(value)
        }
        _ => false,
    }
}
