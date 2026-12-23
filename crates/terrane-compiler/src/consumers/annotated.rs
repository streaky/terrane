use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::graph::{self, DeclarationIndex, Traversal, insert_record, unique_class, visit_classes};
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
    let root = application_root(
        package,
        &groups,
        &index,
        requested_root,
        policy.root_annotation,
    )?;
    let mut selected = BTreeMap::new();
    let models = select_routers(&groups, &index, policy, root, &mut selected)?;
    select_models(&groups, &index, policy, models, &mut selected)?;
    Ok((selected.into_values().collect(), root.to_owned()))
}

type Selected<'a> = BTreeMap<(&'a str, u8), Selection>;

fn application_root<'a>(
    package: &Package,
    groups: &[&'a [DeclarationMetadata]],
    index: &DeclarationIndex<'_>,
    requested: Option<&str>,
    annotation: &str,
) -> Result<&'a str, String> {
    let mut candidates = Vec::new();
    // The canonical class index is ordered and excludes non-authored sources.
    for locations in index.classes.values() {
        for &(group, offset) in locations {
            if group != 0 {
                continue;
            }
            let record = &groups[group][offset];
            if !package.library_source_ids.contains(&record.span.file)
                && record.annotations.iter().any(|a| a.identity == annotation)
            {
                candidates.push(record.identity.as_str());
            }
        }
    }
    if let Some(root) = requested {
        return candidates
            .into_iter()
            .find(|&candidate| candidate == root)
            .ok_or_else(|| {
                format!(
                    "root `{root}` is not an application-owned class marked with `{annotation}`"
                )
            });
    }
    match candidates.as_slice() {
        [root] => Ok(*root),
        [] => Err(format!(
            "finds no application-owned class marked with `{annotation}`"
        )),
        _ => Err(format!(
            "finds multiple application roots marked with `{annotation}`: {}; select one with `root`",
            candidates.join(", ")
        )),
    }
}

fn check_inherited(
    groups: &[&[DeclarationMetadata]],
    index: &DeclarationIndex<'_>,
    group: usize,
    receiver: &DeclarationMetadata,
    policy: &Policy<'_>,
) -> Result<(), String> {
    let inherited = receiver.contracts["inherited_methods"]
        .as_array()
        .ok_or_else(|| {
            format!(
                "needs effective method metadata for `{}`; regenerate its declaration interface",
                receiver.identity
            )
        })?;
    for link in inherited {
        if let Some(markers) = link["annotation_identities"].as_array()
            && policy
                .branch_annotations
                .iter()
                .chain(policy.member_annotations)
                .any(|name| markers.iter().any(|marker| marker.as_str() == Some(name)))
        {
            return Err(format!(
                "cannot select inherited annotated method on `{}` from a private owner; declare and annotate the method directly on the receiving class",
                receiver.identity
            ));
        }
        if let Some((file, start, end)) = DeclarationMetadata::member_origin(link)
            && let Some(&(_, offset)) = index.origins.get(&(group, file, start, end))
        {
            let method = &groups[group][offset];
            if marked(method, policy.branch_annotations)
                || marked(method, policy.member_annotations)
            {
                return Err(format!(
                    "cannot select inherited annotated method `{}` on `{}`; declare and annotate the method directly on the receiving class",
                    method.identity, receiver.identity
                ));
            }
        }
    }
    Ok(())
}

fn select_routers<'a>(
    groups: &[&'a [DeclarationMetadata]],
    index: &DeclarationIndex<'a>,
    policy: &Policy<'_>,
    root: &'a str,
    selected: &mut Selected<'a>,
) -> Result<VecDeque<&'a str>, String> {
    let mut routers = VecDeque::from([root]);
    let mut models = VecDeque::new();
    let mut seen_routers = BTreeSet::new();
    while let Some(identity) = routers.pop_front() {
        if !seen_routers.insert(identity) {
            continue;
        }
        let location = unique_class(&index.classes, identity)?
            .ok_or_else(|| format!("cannot resolve mounted router `{identity}`"))?;
        let record = &groups[location.0][location.1];
        check_inherited(groups, index, location.0, record, policy)?;
        insert_record(selected, record, location)?;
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
            let model_result = marked(callable, policy.member_annotations);
            if !branch && !model_result {
                continue;
            }
            insert_record(selected, callable, member)?;
            for &parameter in index
                .members
                .get(&(member.0, callable.identity.as_str()))
                .into_iter()
                .flatten()
            {
                let parameter_record = &groups[parameter.0][parameter.1];
                if parameter_record.kind == DeclarationKind::Parameter {
                    insert_record(selected, parameter_record, parameter)?;
                }
            }
            follow_signature(callable, branch, model_result, &mut routers, &mut models)?;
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
    Ok(models)
}

fn follow_signature<'a>(
    callable: &'a DeclarationMetadata,
    branch: bool,
    model_result: bool,
    routers: &mut VecDeque<&'a str>,
    models: &mut VecDeque<&'a str>,
) -> Result<(), String> {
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
    let mut found_class = false;
    visit_classes(result, &mut |identity| {
        found_class = true;
        if branch {
            routers.push_back(identity);
        }
        if model_result {
            models.push_back(identity);
        }
        Ok(())
    })?;
    if branch && !found_class {
        return Err(format!(
            "branch method `{}` has no class in its result",
            callable.identity
        ));
    }
    for parameter in signature["parameters"].as_array().into_iter().flatten() {
        let shape = parameter
            .get("type_shape")
            .ok_or_else(|| missing("parameter type"))?;
        enqueue_classes(shape, models)?;
    }
    Ok(())
}

fn select_models<'a>(
    groups: &[&'a [DeclarationMetadata]],
    index: &DeclarationIndex<'a>,
    policy: &Policy<'_>,
    mut models: VecDeque<&'a str>,
    selected: &mut Selected<'a>,
) -> Result<(), String> {
    let mut seen_models = BTreeSet::new();
    while let Some(identity) = models.pop_front() {
        if policy.opaque_types.iter().any(|opaque| opaque == identity)
            || !seen_models.insert(identity)
        {
            continue;
        }
        let location = unique_class(&index.classes, identity)?.ok_or_else(|| format!(
            "cannot resolve reachable model `{identity}`; ensure it is visible or declare it opaque"
        ))?;
        let record = &groups[location.0][location.1];
        insert_record(selected, record, location)?;
        for field in &record.fields {
            if !DeclarationMetadata::is_public_field(field)
                || field["static"].as_bool() == Some(true)
            {
                continue;
            }
            if let Some((file, start, end)) = DeclarationMetadata::member_origin(field)
                && let Some(&field_location) = index.origins.get(&(location.0, file, start, end))
            {
                let declaration = &groups[field_location.0][field_location.1];
                insert_record(selected, declaration, field_location)?;
            }
            let shape = field.get("type_shape").ok_or_else(|| {
                let name = field["name"].as_str().unwrap_or("<unknown>");
                format!("needs resolved field type metadata for `{identity}::{name}`; regenerate its declaration interface")
            })?;
            enqueue_classes(shape, &mut models)?;
        }
    }
    Ok(())
}
