use super::{
    ConsumerConfig, ConsumerExecutable, ConsumerSelection, ConsumerToolExport, PackageLoadError,
    dependency_identity_parts, manifest_error,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
fn declarations_ok(declarations: &[String]) -> bool {
    !declarations.is_empty()
        && declarations
            .iter()
            .all(|identity| !identity.trim().is_empty())
}

fn canonical_declaration_identity(identity: &str) -> bool {
    let Some((namespace, declarations)) = identity
        .strip_prefix('/')
        .and_then(|value| value.split_once("::"))
    else {
        return false;
    };
    namespace.split('/').all(super::valid_namespace_segment)
        && declarations.split("::").all(|name| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
        })
}
pub(super) fn parse_consumer_tools(
    manifest_path: &Path,
    text: &str,
    table: &toml::Table,
    errors: &mut Vec<PackageLoadError>,
) -> BTreeMap<String, ConsumerToolExport> {
    let Some(value) = table.get("consumer-tools") else {
        return BTreeMap::new();
    };
    let Some(exports) = value.as_table() else {
        errors.push(manifest_error(
            manifest_path,
            text,
            "`consumer-tools` must be a table mapping tool names to manifest paths or export tables",
            Some("consumer-tools"),
        ));
        return BTreeMap::new();
    };
    let mut tools = BTreeMap::new();
    for (name, value) in exports {
        let (path, selection) = match parse_consumer_tool_export(value) {
            Ok(export) => export,
            Err(message) => {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("consumer tool `{name}` {message}"),
                    Some(name),
                ));
                continue;
            }
        };
        let path = PathBuf::from(path);
        if path.is_absolute()
            || path.components().any(|component| {
                matches!(
                    component,
                    std::path::Component::ParentDir
                        | std::path::Component::RootDir
                        | std::path::Component::Prefix(_)
                )
            })
        {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("consumer tool `{name}` manifest path must stay within its package"),
                Some(name),
            ));
            continue;
        }
        tools.insert(name.clone(), ConsumerToolExport { path, selection });
    }
    tools
}

fn parse_consumer_tool_export(value: &toml::Value) -> Result<(&str, ConsumerSelection), String> {
    let (path, selection) = if let Some(fields) = value.as_table() {
        if let Some(field) = fields.keys().find(|field| {
            !matches!(
                field.as_str(),
                "path"
                    | "selection"
                    | "root-annotation"
                    | "branch-annotations"
                    | "member-annotations"
                    | "descriptor-annotations"
                    | "opaque-types"
            )
        }) {
            return Err(format!("has unknown field `{field}`"));
        }
        let selection_name = fields
            .get("selection")
            .map_or(Some("exact"), toml::Value::as_str);
        let selection = match selection_name {
            Some("exact") => ConsumerSelection::Exact,
            Some("class-graph") => ConsumerSelection::ClassGraph,
            Some("files") => ConsumerSelection::Files,
            Some("annotated") => {
                let root_annotation = fields
                    .get("root-annotation")
                    .and_then(toml::Value::as_str)
                    .filter(|name| canonical_declaration_identity(name))
                    .ok_or(
                        "requires a canonical absolute declaration identity in `root-annotation`",
                    )?
                    .to_owned();
                ConsumerSelection::Annotated {
                    root_annotation,
                    branch_annotations: export_string_array(fields, "branch-annotations")?,
                    member_annotations: export_string_array(fields, "member-annotations")?,
                    descriptor_annotations: export_string_array(fields, "descriptor-annotations")?,
                    opaque_types: export_string_array(fields, "opaque-types")?,
                }
            }
            _ => {
                return Err(
                    "selection must be `exact`, `class-graph`, `annotated`, or `files`".to_owned(),
                );
            }
        };
        if selection_name != Some("annotated")
            && fields.keys().any(|field| {
                matches!(
                    field.as_str(),
                    "root-annotation"
                        | "branch-annotations"
                        | "member-annotations"
                        | "descriptor-annotations"
                        | "opaque-types"
                )
            })
        {
            return Err("annotation selection fields require `annotated` selection".to_owned());
        }
        (fields.get("path").and_then(toml::Value::as_str), selection)
    } else {
        (value.as_str(), ConsumerSelection::Exact)
    };
    let path = path
        .filter(|path| !path.trim().is_empty())
        .ok_or("must name a non-empty manifest path")?;
    Ok((path, selection))
}

fn export_string_array(fields: &toml::Table, field: &str) -> Result<Vec<String>, String> {
    let Some(value) = fields.get(field) else {
        return Ok(Vec::new());
    };
    let invalid = || {
        format!(
            "field `{field}` must be an array of distinct canonical absolute declaration identities"
        )
    };
    let values = value.as_array().ok_or_else(invalid)?;
    let mut seen = BTreeSet::new();
    values
        .iter()
        .map(|value| {
            let identity = value
                .as_str()
                .filter(|value| canonical_declaration_identity(value))
                .ok_or_else(invalid)?;
            if !seen.insert(identity) {
                return Err(invalid());
            }
            Ok(identity.to_owned())
        })
        .collect()
}

pub(super) fn parse_consumers(
    manifest_path: &Path,
    text: &str,
    table: &toml::Table,
    errors: &mut Vec<PackageLoadError>,
) -> Vec<ConsumerConfig> {
    let Some(toml::Value::Table(consumers)) = table.get("consumers") else {
        if table.contains_key("consumers") {
            errors.push(manifest_error(
                manifest_path,
                text,
                "`consumers` must be a table of explicitly configured consumers",
                Some("consumers"),
            ));
        }
        return Vec::new();
    };
    let mut configs = Vec::new();
    for (name, value) in consumers {
        let Some(fields) = value.as_table() else {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("consumer `{name}` must be a table"),
                Some(name),
            ));
            continue;
        };
        let arguments = consumer_string_array(
            manifest_path,
            text,
            name,
            "args",
            fields.get("args"),
            errors,
        );
        let declarations = consumer_string_array(
            manifest_path,
            text,
            name,
            "declarations",
            fields.get("declarations"),
            errors,
        );
        let interfaces = consumer_string_array(
            manifest_path,
            text,
            name,
            "interfaces",
            fields.get("interfaces"),
            errors,
        )
        .into_iter()
        .map(PathBuf::from)
        .collect::<Vec<_>>();
        let root = match fields.get("root") {
            None => None,
            Some(toml::Value::String(root)) if canonical_declaration_identity(root) => {
                Some(root.clone())
            }
            Some(_) => {
                errors.push(manifest_error(manifest_path, text,
                    format!("consumer `{name}` field `root` must be a canonical absolute declaration identity"), Some(name)));
                continue;
            }
        };
        if root.is_some() && fields.contains_key("declarations") {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("consumer `{name}` cannot specify both `root` and `declarations`"),
                Some(name),
            ));
            continue;
        }
        let executable = parse_executable(fields, arguments).and_then(|executable| {
            if fields.contains_key("declarations") && !declarations_ok(&declarations) {
                Err("requires non-empty declaration identities")
            } else if !fields.contains_key("declarations")
                && matches!(executable, ConsumerExecutable::Command { .. })
            {
                Err("requires non-empty declaration identities")
            } else {
                Ok(executable)
            }
        });
        let executable = match executable {
            Ok(executable) => executable,
            Err(message) => {
                errors.push(manifest_error(
                    manifest_path,
                    text,
                    format!("consumer `{name}` {message}"),
                    Some(name),
                ));
                continue;
            }
        };
        if fields.keys().any(|key| {
            !matches!(
                key.as_str(),
                "command" | "tool" | "args" | "declarations" | "interfaces" | "root"
            )
        }) {
            errors.push(manifest_error(
                manifest_path,
                text,
                format!("consumer `{name}` has unknown or incompatible configuration fields"),
                Some(name),
            ));
            continue;
        }
        configs.push(ConsumerConfig {
            name: name.clone(),
            executable,
            declarations,
            declarations_specified: fields.contains_key("declarations"),
            root,
            interfaces,
        });
    }
    configs.sort_by(|left, right| left.name.cmp(&right.name));
    configs
}

fn parse_executable(
    fields: &toml::Table,
    arguments: Vec<String>,
) -> Result<ConsumerExecutable, &'static str> {
    match (fields.get("command"), fields.get("tool")) {
        (Some(toml::Value::String(command)), None) if !command.trim().is_empty() => {
            Ok(ConsumerExecutable::Command {
                executable: command.into(),
                arguments,
            })
        }
        (None, Some(toml::Value::String(tool))) => {
            let (dependency, export) = tool
                .split_once("::")
                .ok_or("tool must be `owner/package::tool-name`")?;
            if dependency_identity_parts(dependency).is_none()
                || export.trim().is_empty()
                || export.contains("::")
            {
                return Err("has an invalid canonical tool identity");
            }
            Ok(ConsumerExecutable::Buildable {
                dependency: dependency.to_owned(),
                tool: export.to_owned(),
                arguments,
            })
        }
        _ => Err("requires exactly one non-empty command or tool"),
    }
}

fn consumer_string_array(
    manifest_path: &Path,
    text: &str,
    consumer: &str,
    field: &str,
    value: Option<&toml::Value>,
    errors: &mut Vec<PackageLoadError>,
) -> Vec<String> {
    let Some(value) = value else {
        return Vec::new();
    };
    let Some(values) = value.as_array() else {
        errors.push(manifest_error(
            manifest_path,
            text,
            format!("consumer `{consumer}` field `{field}` must be an array of strings"),
            Some(consumer),
        ));
        return Vec::new();
    };
    if values.iter().any(|value| value.as_str().is_none()) {
        errors.push(manifest_error(
            manifest_path,
            text,
            format!("consumer `{consumer}` field `{field}` must contain only strings"),
            Some(consumer),
        ));
        return Vec::new();
    }
    values
        .iter()
        .filter_map(toml::Value::as_str)
        .map(str::to_owned)
        .collect()
}
