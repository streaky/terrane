use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::{DeclarationMetadata, Package, Selection};
use crate::semantics::DeclarationKind;

pub(super) struct DeclarationIndex<'a> {
    pub classes: BTreeMap<&'a str, Vec<Selection>>,
    pub members: BTreeMap<(usize, &'a str), Vec<Selection>>,
    pub field_origins: BTreeMap<(usize, u32, usize, usize), Selection>,
    nonclasses: BTreeSet<&'a str>,
}

pub(super) enum Traversal<'a> {
    Fields(&'a BTreeSet<&'a str>),
    Annotations,
}

pub(super) fn select<'a>(
    package: &Package,
    groups: impl Iterator<Item = &'a [DeclarationMetadata]>,
    ordered_roots: &[String],
    roots: &BTreeSet<&str>,
) -> Result<Vec<Selection>, String> {
    if ordered_roots.is_empty() {
        return Ok(Vec::new());
    }
    let groups: Vec<_> = groups.collect();
    let DeclarationIndex {
        classes,
        members,
        field_origins,
        nonclasses,
    } = index_declarations(package, &groups, Traversal::Fields(roots));

    let mut pending = VecDeque::new();
    let mut scanned = BTreeSet::new();
    let mut selected = Vec::new();
    for root in ordered_roots {
        let root = root.as_str();
        let class = unique_class(&classes, root)?.ok_or_else(|| {
            if nonclasses.contains(root) {
                format!("class-graph selector `{root}` must select a class")
            } else {
                format!("selects unknown canonical declaration identity `{root}`")
            }
        })?;
        scanned.insert(root);
        pending.push_back((root, class));
        selected.push(class);
    }

    let mut expanded = BTreeMap::new();
    while let Some((identity, (group, index))) = pending.pop_front() {
        let record = &groups[group][index];
        if !roots.contains(identity) {
            insert_record(&mut expanded, record, (group, index))?;
        }
        for &location in members.get(&(group, identity)).into_iter().flatten() {
            insert_record(&mut expanded, &groups[location.0][location.1], location)?;
        }
        for field in &record.fields {
            let origin = field_origin(field);
            if (is_external(package, group, record.span.file)
                || origin.is_some_and(|(file, _, _)| is_external(package, group, file)))
                && !DeclarationMetadata::is_public_field(field)
            {
                continue;
            }
            let Some(shape) = field.get("type_shape") else {
                let name = field["name"].as_str().unwrap_or("<unknown>");
                return Err(format!(
                    "class graph needs resolved field type metadata for `{identity}::{name}`; regenerate its declaration interface"
                ));
            };
            if let Some((file, start, end)) = origin
                && let Some(&location) = field_origins.get(&(group, file, start, end))
            {
                // Effective fields can be declared by a reusable type rather than the class.
                insert_record(&mut expanded, &groups[location.0][location.1], location)?;
            }
            let mut enqueue = |target| {
                if scanned.insert(target)
                    && let Some(class) = unique_class(&classes, target)?
                {
                    pending.push_back((target, class));
                }
                Ok(())
            };
            visit_classes(shape, &mut enqueue)?;
        }
    }
    selected.extend(expanded.into_values());
    Ok(selected)
}

pub(super) fn index_declarations<'a>(
    package: &Package,
    groups: &[&'a [DeclarationMetadata]],
    traversal: Traversal<'_>,
) -> DeclarationIndex<'a> {
    let authored_files: BTreeSet<_> = package.units.iter().map(|unit| unit.source.id()).collect();
    let mut private = BTreeSet::new();
    for (group, records) in groups.iter().enumerate() {
        for record in *records {
            if is_external(package, group, record.span.file) && record.visibility != "public" {
                private.insert((group, record.identity.as_str()));
            }
        }
    }
    let mut index = DeclarationIndex {
        classes: BTreeMap::new(),
        members: BTreeMap::new(),
        field_origins: BTreeMap::new(),
        nonclasses: BTreeSet::new(),
    };
    for (group, records) in groups.iter().enumerate() {
        for (offset, record) in records.iter().enumerate() {
            if (group == 0 && !authored_files.contains(&record.span.file))
                || (is_external(package, group, record.span.file)
                    && (record.visibility != "public"
                        || !has_public_ancestors(&private, group, record)))
            {
                continue;
            }
            let identity = record.identity.as_str();
            let location = (group, offset);
            if record.kind == DeclarationKind::Class {
                index.classes.entry(identity).or_default().push(location);
                continue;
            }
            if let Traversal::Fields(roots) = &traversal
                && roots.contains(identity)
            {
                index.nonclasses.insert(identity);
            }
            let member = match traversal {
                Traversal::Fields(_) => DeclarationKind::Field,
                Traversal::Annotations => DeclarationKind::Parameter,
            };
            if (record.kind == DeclarationKind::Callable || record.kind == member)
                && let Some((owner, _)) = identity.rsplit_once("::")
            {
                index
                    .members
                    .entry((group, owner))
                    .or_default()
                    .push(location);
            }
            if record.kind == DeclarationKind::Field {
                let span = &record.span;
                index
                    .field_origins
                    .insert((group, span.file, span.start, span.end), location);
            }
        }
    }
    index
}

fn is_external(package: &Package, group: usize, file: u32) -> bool {
    group != 0 || package.library_source_ids.contains(&file)
}

fn has_public_ancestors(
    private: &BTreeSet<(usize, &str)>,
    group: usize,
    record: &DeclarationMetadata,
) -> bool {
    let mut identity = record.identity.as_str();
    while let Some((owner, _)) = identity.rsplit_once("::") {
        if private.contains(&(group, owner)) {
            return false;
        }
        identity = owner;
    }
    true
}

pub(super) fn field_origin(field: &serde_json::Value) -> Option<(u32, usize, usize)> {
    let origin = &field["origin"];
    Some((
        u32::try_from(origin["file"].as_u64()?).ok()?,
        usize::try_from(origin["start"].as_u64()?).ok()?,
        usize::try_from(origin["end"].as_u64()?).ok()?,
    ))
}

pub(super) fn unique_class(
    classes: &BTreeMap<&str, Vec<Selection>>,
    identity: &str,
) -> Result<Option<Selection>, String> {
    match classes.get(identity).map(Vec::as_slice) {
        Some([location]) => Ok(Some(*location)),
        Some(_) => Err(format!(
            "sees duplicate canonical class identity `{identity}`"
        )),
        None => Ok(None),
    }
}

pub(super) fn insert_record<'a>(
    selected: &mut BTreeMap<(&'a str, u8), Selection>,
    record: &'a DeclarationMetadata,
    location: Selection,
) -> Result<(), String> {
    // A field and a static method may legitimately share a canonical name.
    let key = (record.identity.as_str(), record.kind as u8);
    if selected
        .insert(key, location)
        .is_some_and(|other| other != location)
    {
        return Err(format!(
            "sees duplicate canonical declaration identity `{}` in class graph",
            record.identity
        ));
    }
    Ok(())
}

pub(super) fn visit_classes<'a>(
    shape: &'a serde_json::Value,
    visit: &mut impl FnMut(&'a str) -> Result<(), String>,
) -> Result<(), String> {
    match shape["kind"].as_str() {
        Some("class") => {
            if let Some(identity) = shape["identity"].as_str() {
                visit(identity)?;
            }
        }
        Some("optional" | "list") => visit_classes(&shape["element"], visit)?,
        Some("map") => {
            visit_classes(&shape["key"], visit)?;
            visit_classes(&shape["value"], visit)?;
        }
        _ => {}
    }
    Ok(())
}
