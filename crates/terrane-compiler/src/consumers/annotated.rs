use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::graph::{self, Traversal, insert_record, unique_class, visit_classes};
use super::{DeclarationMetadata, Package, Selection};
use crate::semantics::{CompileTimeValue, DeclarationKind};

pub(super) struct Policy<'a> {
    pub root_annotation: &'a str,
    pub branch_annotations: &'a [String],
    pub member_annotations: &'a [String],
    pub descriptor_annotations: &'a [String],
    pub opaque_types: &'a [String],
}

fn marked(record: &DeclarationMetadata, names: &[String]) -> bool {
    record
        .annotations
        .iter()
        .any(|annotation| names.contains(&annotation.identity))
}

fn descriptors<'a>(value: &'a CompileTimeValue, visit: &mut impl FnMut(&'a str)) {
    match value {
        CompileTimeValue::Descriptor(identity) => visit(identity),
        CompileTimeValue::Tuple(values)
        | CompileTimeValue::List(values)
        | CompileTimeValue::Set(values) => {
            for value in values {
                descriptors(value, visit);
            }
        }
        CompileTimeValue::Map(values) => {
            for (key, value) in values {
                descriptors(key, visit);
                descriptors(value, visit);
            }
        }
        _ => {}
    }
}

fn enqueue_classes<'a>(
    shape: &'a serde_json::Value,
    pending: &mut VecDeque<&'a str>,
) -> Result<(), String> {
    visit_classes(shape, &mut |identity| {
        pending.push_back(identity);
        Ok(())
    })
}

pub(super) fn select<'a>(
    package: &Package,
    groups: impl Iterator<Item = &'a [DeclarationMetadata]>,
    requested_root: Option<&str>,
    policy: &Policy<'_>,
) -> Result<(Vec<Selection>, String), String> {
    let groups: Vec<_> = groups.collect();
    let index = graph::index_declarations(package, &groups, Traversal::Annotations);
    let mut candidates = Vec::new();
    // The canonical class index is ordered and excludes non-authored sources.
    for locations in index.classes.values() {
        for &(group, offset) in locations {
            if group != 0 {
                continue;
            }
            let record = &groups[group][offset];
            if !package.library_source_ids.contains(&record.span.file)
                && record
                    .annotations
                    .iter()
                    .any(|a| a.identity == policy.root_annotation)
            {
                candidates.push(record.identity.as_str());
            }
        }
    }
    let root = match requested_root {
        Some(root) if candidates.contains(&root) => root,
        Some(root) => {
            return Err(format!(
                "root `{root}` is not an application-owned class marked with `{}`",
                policy.root_annotation
            ));
        }
        None => match candidates.as_slice() {
            [root] => *root,
            [] => {
                return Err(format!(
                    "finds no application-owned class marked with `{}`",
                    policy.root_annotation
                ));
            }
            _ => {
                return Err(format!(
                    "finds multiple application roots marked with `{}`: {}; select one with `root`",
                    policy.root_annotation,
                    candidates.join(", ")
                ));
            }
        },
    };
    let mut selected = BTreeMap::new();
    let mut routers = VecDeque::from([root]);
    let mut models = VecDeque::new();
    let mut seen_routers = BTreeSet::new();
    let mut seen_models = BTreeSet::new();
    while let Some(identity) = routers.pop_front() {
        if !seen_routers.insert(identity) {
            continue;
        }
        let location = unique_class(&index.classes, identity)?
            .ok_or_else(|| format!("cannot resolve mounted router `{identity}`"))?;
        let record = &groups[location.0][location.1];
        insert_record(&mut selected, record, location)?;
        for &member in index
            .members
            .get(&(location.0, identity))
            .into_iter()
            .flatten()
        {
            let callable = &groups[member.0][member.1];
            if callable.kind != DeclarationKind::Callable {
                continue;
            }
            let branch = marked(callable, policy.branch_annotations);
            if !branch && !marked(callable, policy.member_annotations) {
                continue;
            }
            insert_record(&mut selected, callable, member)?;
            for &parameter in index
                .members
                .get(&(member.0, callable.identity.as_str()))
                .into_iter()
                .flatten()
            {
                let parameter_record = &groups[parameter.0][parameter.1];
                if parameter_record.kind == DeclarationKind::Parameter {
                    insert_record(&mut selected, parameter_record, parameter)?;
                }
            }
            let missing = |what: &str| {
                format!(
                    "needs resolved {what} metadata for `{}`; regenerate its declaration interface",
                    callable.identity
                )
            };
            let signature = callable
                .signature
                .as_ref()
                .ok_or_else(|| missing("signature"))?;
            let result = signature
                .get("result_shape")
                .ok_or_else(|| missing("result type"))?;
            if branch {
                enqueue_classes(result, &mut routers)?;
            } else {
                enqueue_classes(result, &mut models)?;
                for parameter in signature["parameters"].as_array().into_iter().flatten() {
                    let shape = parameter
                        .get("type_shape")
                        .ok_or_else(|| missing("parameter type"))?;
                    enqueue_classes(shape, &mut models)?;
                }
            }
            for annotation in &callable.annotations {
                if policy.descriptor_annotations.contains(&annotation.identity) {
                    // A descriptor may also name a scalar, function, interface or enum.
                    descriptors(&annotation.payload, &mut |identity| {
                        if index.classes.contains_key(identity) {
                            models.push_back(identity);
                        }
                    });
                }
            }
        }
    }
    while let Some(identity) = models.pop_front() {
        if policy.opaque_types.iter().any(|opaque| opaque == identity)
            || !seen_models.insert(identity)
            || seen_routers.contains(identity)
        {
            continue;
        }
        let location = unique_class(&index.classes, identity)?.ok_or_else(|| format!(
            "cannot resolve reachable model `{identity}`; ensure it is visible or declare it opaque"
        ))?;
        let record = &groups[location.0][location.1];
        insert_record(&mut selected, record, location)?;
        for field in &record.fields {
            if !DeclarationMetadata::is_public_field(field)
                || field["static"].as_bool() == Some(true)
            {
                continue;
            }
            if let Some((file, start, end)) = graph::field_origin(field)
                && let Some(&field_location) =
                    index.field_origins.get(&(location.0, file, start, end))
            {
                let declaration = &groups[field_location.0][field_location.1];
                insert_record(&mut selected, declaration, field_location)?;
            }
            let shape = field.get("type_shape").ok_or_else(|| {
                let name = field["name"].as_str().unwrap_or("<unknown>");
                format!("needs resolved field type metadata for `{identity}::{name}`; regenerate its declaration interface")
            })?;
            enqueue_classes(shape, &mut models)?;
        }
    }
    Ok((selected.into_values().collect(), root.to_owned()))
}
