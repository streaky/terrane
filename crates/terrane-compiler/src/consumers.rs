use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read as _, Write as _};
use std::process::{Command, Stdio};

use crate::compilation_progress::Timing;
use crate::package::{ConsumerConfig, ConsumerSelection};
use crate::semantics::DeclarationMetadata;
use crate::{Package, SourceFile, SourceRole, source::Span};

mod annotated;
mod graph;
#[cfg(test)]
mod graph_tests;
mod reuse;

const MAX_OUTPUT: usize = 16 * 1024 * 1024;
const MAX_INPUT: usize = 16 * 1024 * 1024;
const PROTOCOL_FORMAT: u32 = 1;

type Manifests = BTreeMap<String, Vec<u8>>;
type SourceBodies = Vec<(String, String)>;

#[derive(Debug)]
struct PreparedDeclarations<'a> {
    records: Vec<Cow<'a, DeclarationMetadata>>,
    roots: Option<Cow<'a, [String]>>,
    external_sources: ExternalSources,
}

type ExternalSources = std::collections::BTreeMap<u32, (std::path::PathBuf, usize)>;

#[derive(Clone, Copy)]
pub(crate) struct PreparationContext {
    /// Build preparation publishes source files; editor preparation only attaches units.
    pub persist: bool,
}

#[derive(serde::Serialize)]
struct ConsumerInput<'a> {
    format: u32,
    package: &'a str,
    declarations: &'a [Cow<'a, DeclarationMetadata>],
    #[serde(skip_serializing_if = "Option::is_none")]
    roots: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    preparation: Option<&'a ConsumerPreparation>,
}

#[derive(serde::Serialize)]
struct ConsumerPreparation {
    state_directory: std::path::PathBuf,
    tool_identity: String,
    reusable_sources: BTreeMap<String, reuse::Metadata>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ConsumerOutput {
    format: u32,
    generated_sources: Vec<GeneratedSource>,
    diagnostics: Vec<ConsumerDiagnostic>,
}

enum GeneratedSource {
    Body {
        identity: String,
        source: String,
        cache_metadata: Option<reuse::Metadata>,
    },
    Reuse {
        identity: String,
    },
}

impl<'de> serde::Deserialize<'de> for GeneratedSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            identity: String,
            #[serde(default, deserialize_with = "present")]
            source: Option<String>,
            #[serde(default, deserialize_with = "present")]
            cache_metadata: Option<reuse::Metadata>,
            #[serde(default, deserialize_with = "present")]
            reuse: Option<bool>,
        }

        // `null` is not a valid payload and must not be treated as an omitted field.
        fn present<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de>>(
            deserializer: D,
        ) -> Result<Option<T>, D::Error> {
            T::deserialize(deserializer).map(Some)
        }

        let fields = <Fields as serde::Deserialize>::deserialize(deserializer)?;
        let identity = fields.identity;
        match (fields.source, fields.cache_metadata, fields.reuse) {
            (Some(source), cache_metadata, None) => Ok(Self::Body {
                identity,
                source,
                cache_metadata,
            }),
            (None, None, Some(true)) => Ok(Self::Reuse { identity }),
            _ => Err(serde::de::Error::custom(
                "generated source must supply source with optional cache_metadata, or reuse: true",
            )),
        }
    }
}

impl GeneratedSource {
    fn identity(&self) -> &str {
        match self {
            Self::Body { identity, .. } | Self::Reuse { identity, .. } => identity,
        }
    }

    fn resolve(
        self,
        preparation: &mut ConsumerPreparation,
        bodies: &mut BTreeMap<String, reuse::OfferedBody>,
        persist: bool,
    ) -> Result<(String, String, Option<reuse::Entry>), String> {
        match self {
            Self::Body {
                identity,
                source,
                cache_metadata,
            } => {
                let entry = if persist {
                    cache_metadata.map(|metadata| reuse::Entry::new(&source, metadata))
                } else {
                    None
                };
                Ok((identity, source, entry))
            }
            Self::Reuse { identity } => {
                let selected = preparation
                    .reusable_sources
                    .remove(&identity)
                    .zip(bodies.remove(&identity));
                let Some((metadata, body)) = selected else {
                    return Err(identity);
                };
                let (text, entry) = body.into_source(metadata);
                Ok((identity, text, Some(entry)))
            }
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ConsumerDiagnostic {
    declaration: Option<crate::semantics::MetadataSpan>,
    message: String,
}

/// Resolve policy once, before deciding whether a declaration pass is necessary.
/// In particular a file-only generator may provide types used in authored signatures.
pub(crate) struct ConsumerPlan<'a> {
    package: &'a Package,
    tools: Vec<crate::consumer_tools::ResolvedTool<'a>>,
}

impl<'a> ConsumerPlan<'a> {
    pub(crate) fn resolve(package: &'a Package) -> Result<Self, crate::CompilationFailure> {
        let fallback = fallback_span(package);
        let tools = package
            .consumer_configs
            .iter()
            .map(|config| resolve_consumer_tool(package, config, fallback))
            .collect::<Result<_, _>>()?;
        Ok(Self { package, tools })
    }

    pub(crate) fn needs_declarations(&self) -> bool {
        self.package
            .consumer_configs
            .iter()
            .zip(&self.tools)
            .any(|(config, tool)| {
                config.declarations_specified
                    || !matches!(tool.selection(), ConsumerSelection::Files)
            })
    }

    pub(crate) fn prepare(
        &self,
        declarations: &[DeclarationMetadata],
        context: PreparationContext,
    ) -> Result<Package, crate::CompilationFailure> {
        let (sources, manifests) = run(self, declarations, context, MAX_INPUT)?;
        let mut expanded = self.package.clone();
        add_generated_sources(&mut expanded, sources, manifests, context)?;
        Ok(expanded)
    }
}

fn run(
    plan: &ConsumerPlan<'_>,
    declarations: &[crate::semantics::DeclarationMetadata],
    context: PreparationContext,
    input_limit: usize,
) -> Result<(SourceBodies, Manifests), crate::CompilationFailure> {
    let package = plan.package;
    let fallback = fallback_span(package);
    let mut generated = Vec::new();
    let mut manifests = Manifests::new();
    let mut generated_identities = std::collections::BTreeSet::new();
    for (config, tool) in package.consumer_configs.iter().zip(&plan.tools) {
        let time = |phase| Timing::start(phase, &package.identity, Some(&config.name));
        let export_selection = tool.selection();
        if !config.declarations_specified
            && matches!(
                &config.executable,
                crate::package::ConsumerExecutable::Buildable { .. }
            )
            && matches!(
                export_selection,
                ConsumerSelection::Exact | ConsumerSelection::ClassGraph
            )
        {
            return Err(failure(
                package,
                fallback,
                format!(
                    "consumer `{}` requires non-empty declaration identities for this tool",
                    config.name
                ),
            ));
        }
        if config.root.is_some()
            && (config.declarations_specified
                || !matches!(export_selection, ConsumerSelection::Annotated { .. }))
        {
            return Err(failure(
                package,
                fallback,
                format!(
                    "consumer `{}` may specify `root` only for automatic annotated selection",
                    config.name
                ),
            ));
        }
        let selection = if config.declarations_specified
            && matches!(
                export_selection,
                ConsumerSelection::Annotated { .. } | ConsumerSelection::Files
            ) {
            &ConsumerSelection::Exact
        } else {
            export_selection
        };
        let selection_timing = time("consumer_selection");
        let selected = prepare_declarations(package, declarations, config, selection, fallback)?;
        selection_timing.finish("ok");
        let executable_timing = time("consumer_tool_executable");
        let executable = tool.executable_for(package, context)?;
        executable_timing.finish("ok");
        let request = time("consumer_request");
        let mut preparation = preparation_context(package, config, executable.identity, context)?;
        let tool_key = reuse::tool_key(
            &preparation.tool_identity,
            &package.identity,
            &config.name,
            consumer_arguments(config),
        );
        let reuse::Offers {
            metadata,
            mut bodies,
        } = reuse::load(&package.root, &config.name, &tool_key);
        preparation.reusable_sources = metadata;
        let input = consumer_input(
            package,
            config,
            &selected,
            Some(&mut preparation),
            input_limit,
        )?;
        request.finish("ok");
        let progress =
            crate::compilation_progress::start("preparing declaration consumer", &config.name);
        let response = execute_consumer(package, config, &executable.path, &input, fallback)?;
        if !response.diagnostics.is_empty() {
            return Err(consumer_diagnostics_failure(
                package,
                response.diagnostics,
                &selected.external_sources,
            ));
        }
        let mut entries = BTreeMap::new();
        for source in response.generated_sources {
            let identity = source.identity();
            if !valid_generated_identity(identity) {
                return Err(failure(
                    package,
                    fallback,
                    format!(
                        "consumer `{}` returned invalid generated-source identity `{}`",
                        config.name, identity
                    ),
                ));
            }
            if !generated_identities.insert((config.name.clone(), identity.to_owned())) {
                return Err(failure(
                    package,
                    fallback,
                    format!(
                        "consumer `{}` returned duplicate generated-source identity `{}`",
                        config.name, identity
                    ),
                ));
            }
            let (identity, text, entry) = source
                .resolve(&mut preparation, &mut bodies, context.persist)
                .map_err(|identity| {
                    failure(
                        package,
                        fallback,
                        format!(
                            "consumer `{}` requested reuse of unoffered generated source `{identity}`",
                            config.name
                        ),
                    )
                })?;
            generated.push((format!("{}::{identity}", config.name), text));
            if context.persist
                && let Some(entry) = entry
            {
                entries.insert(identity, entry);
            }
        }
        if context.persist
            && let Some(manifest) = reuse::encode(tool_key, entries)
        {
            manifests.insert(config.name.clone(), manifest);
        }
        progress.finish();
    }
    Ok((generated, manifests))
}

fn resolve_consumer_tool<'a>(
    package: &Package,
    config: &'a ConsumerConfig,
    fallback: Span,
) -> Result<crate::consumer_tools::ResolvedTool<'a>, crate::CompilationFailure> {
    let timing = Timing::start(
        "consumer_tool_resolve",
        &package.identity,
        Some(&config.name),
    );
    if !valid_consumer_name(&config.name) {
        return Err(failure(
            package,
            fallback,
            format!(
                "consumer name `{}` cannot be used as a generated-source path segment",
                config.name
            ),
        ));
    }
    let tool = crate::consumer_tools::resolve(package, config)?;
    timing.finish("ok");
    Ok(tool)
}

fn consumer_input(
    package: &Package,
    config: &crate::package::ConsumerConfig,
    selected: &PreparedDeclarations<'_>,
    preparation: Option<&mut ConsumerPreparation>,
    input_limit: usize,
) -> Result<Vec<u8>, crate::CompilationFailure> {
    let fallback = fallback_span(package);
    let serialize = |preparation: Option<&ConsumerPreparation>| {
        let mut output = reuse::LimitedBytes::new(input_limit);
        serde_json::to_writer(
            &mut output,
            &ConsumerInput {
                format: PROTOCOL_FORMAT,
                package: &package.identity,
                declarations: &selected.records,
                roots: selected.roots.as_deref(),
                preparation,
            },
        )?;
        Ok::<_, serde_json::Error>(output.into_inner())
    };
    let mut result = serialize(preparation.as_deref());
    if result.is_err()
        && let Some(preparation) = preparation
        && !preparation.reusable_sources.is_empty()
    {
        preparation.reusable_sources.clear();
        result = serialize(Some(preparation));
    }
    result.map_err(|_| {
        failure(
            package,
            fallback,
            format!("consumer `{}` input exceeds the 16 MiB limit", config.name),
        )
    })
}
/// State remains isolated between build and editor executions; verified reuse
/// offers are loaded separately from the compiler-owned generated inventory.
fn preparation_context(
    package: &Package,
    config: &crate::package::ConsumerConfig,
    tool_identity: String,
    context: PreparationContext,
) -> Result<ConsumerPreparation, crate::CompilationFailure> {
    let fallback = fallback_span(package);
    // Validate every component before permitting consumer-owned state writes.
    let mut directory = package.root.clone();
    for component in [
        ".trn",
        "consumer-state",
        if context.persist { "build" } else { "editor" },
        &config.name,
    ] {
        directory.push(component);
        match std::fs::symlink_metadata(&directory) {
            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
            Ok(_) => {
                return Err(failure(
                    package,
                    fallback,
                    format!(
                        "consumer state path `{}` is not an owned directory",
                        directory.display()
                    ),
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                std::fs::create_dir(&directory).map_err(|error| {
                    failure(
                        package,
                        fallback,
                        format!("cannot create consumer state directory: {error}"),
                    )
                })?;
            }
            Err(error) => {
                return Err(failure(
                    package,
                    fallback,
                    format!("cannot inspect consumer state directory: {error}"),
                ));
            }
        }
    }
    let state = std::fs::canonicalize(directory).map_err(|error| {
        failure(
            package,
            fallback,
            format!("cannot resolve consumer state directory: {error}"),
        )
    })?;
    Ok(ConsumerPreparation {
        state_directory: state,
        tool_identity,
        reusable_sources: BTreeMap::new(),
    })
}

fn consumer_arguments(config: &crate::package::ConsumerConfig) -> &[String] {
    match &config.executable {
        crate::package::ConsumerExecutable::Command { arguments, .. }
        | crate::package::ConsumerExecutable::Buildable { arguments, .. } => arguments,
    }
}

fn execute_consumer(
    package: &Package,
    config: &crate::package::ConsumerConfig,
    executable: &std::path::Path,
    input: &[u8],
    fallback: Span,
) -> Result<ConsumerOutput, crate::CompilationFailure> {
    let mut timing = Timing::start("consumer_generator", &package.identity, Some(&config.name));
    let output = Command::new(executable)
        .args(consumer_arguments(config))
        .current_dir(&package.root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            failure(
                package,
                fallback,
                format!(
                    "cannot start configured consumer `{}`: {error}",
                    config.name
                ),
            )
        })?
        .wait_with_input(input, config, package, fallback)?;
    timing.stop();
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.trim();
        let message = if detail.is_empty() {
            format!(
                "consumer `{}` exited unsuccessfully ({})",
                config.name, output.status
            )
        } else {
            format!("consumer `{}` exited unsuccessfully: {detail}", config.name)
        };
        return Err(failure(package, fallback, message));
    }
    let response: ConsumerOutput = serde_json::from_slice(&output.stdout).map_err(|error| {
        failure(
            package,
            fallback,
            format!(
                "consumer `{}` returned malformed protocol JSON: {error}",
                config.name
            ),
        )
    })?;
    if response.format != PROTOCOL_FORMAT {
        return Err(failure(
            package,
            fallback,
            format!(
                "consumer `{}` returned unsupported protocol format {}",
                config.name, response.format
            ),
        ));
    }
    timing.finish(if response.diagnostics.is_empty() {
        "ok"
    } else {
        "rejected"
    });
    Ok(response)
}
fn prepare_declarations<'a>(
    package: &Package,
    declarations: &'a [DeclarationMetadata],
    config: &'a ConsumerConfig,
    selection: &ConsumerSelection,
    fallback: Span,
) -> Result<PreparedDeclarations<'a>, crate::CompilationFailure> {
    let issue = |message| {
        failure(
            package,
            fallback,
            format!("consumer `{}` {message}", config.name),
        )
    };
    let mut roots = std::collections::BTreeSet::new();
    for identity in &config.declarations {
        if !roots.insert(identity.as_str()) {
            return Err(issue(format!("repeats declaration selector `{identity}`")));
        }
    }
    let mut external_sources = ExternalSources::new();
    let mut next_external_file = u32::MAX;
    let interfaces = config
        .interfaces
        .iter()
        .map(|path| {
            load_interface(
                package,
                config,
                fallback,
                path,
                &mut external_sources,
                &mut next_external_file,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let groups = std::iter::once(declarations).chain(
        interfaces
            .iter()
            .map(|interface| interface.declarations.as_slice()),
    );
    let mut request_roots = None;
    let selected = match selection {
        ConsumerSelection::ClassGraph => {
            request_roots = Some(Cow::Borrowed(config.declarations.as_slice()));
            graph::select(package, groups, &config.declarations, &roots)
        }
        ConsumerSelection::Exact => select_exact(groups, &config.declarations, &roots),
        ConsumerSelection::Files => Ok(Vec::new()),
        ConsumerSelection::Annotated {
            root_annotation,
            branch_annotations,
            member_annotations,
            descriptor_annotations,
            opaque_types,
        } => annotated::select(
            package,
            groups,
            config.root.as_deref(),
            &annotated::Policy {
                root_annotation,
                branch_annotations,
                member_annotations,
                descriptor_annotations,
                opaque_types,
            },
        )
        .map(|(selected, root)| {
            request_roots = Some(Cow::Owned(vec![root]));
            selected
        }),
    }
    .map_err(issue)?;
    let class_graph = matches!(
        selection,
        ConsumerSelection::ClassGraph | ConsumerSelection::Annotated { .. }
    );
    let annotated = matches!(selection, ConsumerSelection::Annotated { .. });
    let external_field = |field: &serde_json::Value| {
        graph::field_origin(field)
            .is_some_and(|(file, _, _)| package.library_source_ids.contains(&file))
    };
    let records = selected
        .into_iter()
        .map(|(group, index)| {
            let record = if group == 0 {
                &declarations[index]
            } else {
                &interfaces[group - 1].declarations[index]
            };
            if group != 0 {
                let interface = &interfaces[group - 1];
                let mut record = record.clone();
                if annotated {
                    record.fields.retain_mut(|field| {
                        field["static"].as_bool() != Some(true)
                            && DeclarationMetadata::narrow_exported_field(field)
                    });
                } else if class_graph {
                    record.narrow_exported_fields();
                }
                rebase_declaration(record, &interface.remap, &mut external_sources)
                    .map(Cow::Owned)
                    .map_err(|message| {
                        issue(format!(
                            "has invalid source references in declaration interface `{}`: {message}",
                            interface.path.display()
                        ))
                    })
            } else if annotated && !record.fields.is_empty() {
                let mut record = record.clone();
                record.fields.retain_mut(|field| {
                    field["static"].as_bool() != Some(true)
                        && DeclarationMetadata::narrow_exported_field(field)
                });
                Ok(Cow::Owned(record))
            } else if class_graph && package.library_source_ids.contains(&record.span.file) {
                let mut record = record.clone();
                record.narrow_exported_fields();
                Ok(Cow::Owned(record))
            } else if class_graph && record.fields.iter().any(external_field) {
                let mut record = record.clone();
                record.fields.retain_mut(|field| {
                    !external_field(field) || DeclarationMetadata::narrow_exported_field(field)
                });
                Ok(Cow::Owned(record))
            } else {
                Ok(Cow::Borrowed(&declarations[index]))
            }
        })
        .collect::<Result<_, _>>()?;
    Ok(PreparedDeclarations {
        records,
        roots: request_roots,
        external_sources,
    })
}

type Selection = (usize, usize);

fn select_exact<'a>(
    groups: impl Iterator<Item = &'a [DeclarationMetadata]>,
    ordered_roots: &[String],
    roots: &std::collections::BTreeSet<&str>,
) -> Result<Vec<Selection>, String> {
    let mut available = BTreeMap::new();
    for (group, records) in groups.enumerate() {
        for (index, record) in records.iter().enumerate() {
            let identity = record.identity.as_str();
            if roots.contains(identity) && available.insert(identity, (group, index)).is_some() {
                let scope = if group == 0 {
                    "in semantic metadata"
                } else {
                    "across package/interface metadata"
                };
                return Err(format!(
                    "sees duplicate canonical declaration identity `{identity}` {scope}"
                ));
            }
        }
    }
    ordered_roots
        .iter()
        .map(|identity| {
            available.get(identity.as_str()).copied().ok_or_else(|| {
                format!("selects unknown canonical declaration identity `{identity}`")
            })
        })
        .collect()
}

struct LoadedInterface {
    path: std::path::PathBuf,
    declarations: Vec<DeclarationMetadata>,
    remap: BTreeMap<u32, u32>,
}

fn load_interface(
    package: &Package,
    config: &ConsumerConfig,
    fallback: Span,
    interface_path: &std::path::Path,
    external_sources: &mut ExternalSources,
    next_external_file: &mut u32,
) -> Result<LoadedInterface, crate::CompilationFailure> {
    let path = package.root.join(interface_path);
    let bytes = read_interface_bytes(&path).map_err(|error| {
        failure(
            package,
            fallback,
            format!(
                "consumer `{}` cannot read declaration interface `{}`: {error}",
                config.name,
                path.display()
            ),
        )
    })?;
    if bytes.len() > MAX_OUTPUT {
        return Err(failure(
            package,
            fallback,
            format!(
                "consumer `{}` declaration interface `{}` exceeds the 16 MiB limit",
                config.name,
                path.display()
            ),
        ));
    }
    let interface = load_declaration_interface(&bytes).map_err(|message| {
        failure(
            package,
            fallback,
            format!(
                "consumer `{}` has invalid declaration interface `{}`: {message}",
                config.name,
                path.display()
            ),
        )
    })?;
    let mut remap = std::collections::BTreeMap::new();
    for (file, source_path) in &interface.sources {
        if source_path.trim().is_empty() {
            return Err(failure(
                package,
                fallback,
                format!(
                    "consumer `{}` interface has an empty source path for file {file}",
                    config.name
                ),
            ));
        }
        let id = *next_external_file;
        *next_external_file = (*next_external_file).checked_sub(1).ok_or_else(|| {
            failure(
                package,
                fallback,
                "too many declaration-interface source files".to_owned(),
            )
        })?;
        remap.insert(*file, id);
        external_sources.insert(id, (std::path::PathBuf::from(source_path), 0));
    }
    Ok(LoadedInterface {
        path,
        declarations: interface.declarations,
        remap,
    })
}
trait WaitWithInput {
    fn wait_with_input(
        self,
        input: &[u8],
        config: &crate::package::ConsumerConfig,
        package: &Package,
        fallback: Span,
    ) -> Result<std::process::Output, crate::CompilationFailure>;
}

impl WaitWithInput for std::process::Child {
    fn wait_with_input(
        mut self,
        input: &[u8],
        config: &crate::package::ConsumerConfig,
        package: &Package,
        fallback: Span,
    ) -> Result<std::process::Output, crate::CompilationFailure> {
        let stdin = self.stdin.take().expect("piped consumer stdin");
        let stdout = self.stdout.take().expect("piped consumer stdout");
        let stderr = self.stderr.take().expect("piped consumer stderr");
        let input = input.to_vec();
        let writer = std::thread::spawn(move || {
            let mut stdin = stdin;
            stdin.write_all(&input)
        });
        let stdout_reader = std::thread::spawn(move || read_bounded(stdout));
        let stderr_reader = std::thread::spawn(move || read_bounded(stderr));
        let status = self.wait().map_err(|error| {
            failure(
                package,
                fallback,
                format!(
                    "cannot collect output from consumer `{}`: {error}",
                    config.name
                ),
            )
        })?;
        let stdout = stdout_reader
            .join()
            .ok()
            .and_then(Result::ok)
            .ok_or_else(|| {
                failure(
                    package,
                    fallback,
                    format!("cannot read consumer `{}` stdout", config.name),
                )
            })?;
        let stderr = stderr_reader
            .join()
            .ok()
            .and_then(Result::ok)
            .ok_or_else(|| {
                failure(
                    package,
                    fallback,
                    format!("cannot read consumer `{}` stderr", config.name),
                )
            })?;
        let write_result = writer.join();
        // A successful tool may use external inputs and never read the request.
        // Closing its input early must not invalidate an otherwise valid response.
        let write_failed = match write_result {
            Ok(Ok(())) => false,
            Ok(Err(error)) => error.kind() != std::io::ErrorKind::BrokenPipe,
            Err(_) => true,
        };
        if status.success() && write_failed {
            return Err(failure(
                package,
                fallback,
                format!("cannot send protocol input to consumer `{}`", config.name),
            ));
        }
        if stdout.len() > MAX_OUTPUT || stderr.len() > MAX_OUTPUT {
            return Err(failure(
                package,
                fallback,
                format!(
                    "consumer `{}` exceeded the 16 MiB output limit",
                    config.name
                ),
            ));
        }
        Ok(std::process::Output {
            status,
            stdout,
            stderr,
        })
    }
}

fn read_bounded(mut reader: impl std::io::Read) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        let retained = (MAX_OUTPUT + 1 - bytes.len()).min(count);
        bytes.extend_from_slice(&buffer[..retained]);
    }
    Ok(bytes)
}

fn load_declaration_interface(bytes: &[u8]) -> Result<crate::DeclarationInterface, String> {
    let json = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    crate::DeclarationInterface::from_json(json)
}

fn read_interface_bytes(path: &std::path::Path) -> std::io::Result<Vec<u8>> {
    let file = std::fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take((MAX_OUTPUT + 1) as u64).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn rebase_declaration(
    declaration: crate::semantics::DeclarationMetadata,
    file_ids: &std::collections::BTreeMap<u32, u32>,
    external_sources: &mut std::collections::BTreeMap<u32, (std::path::PathBuf, usize)>,
) -> Result<crate::semantics::DeclarationMetadata, String> {
    let mut value = serde_json::to_value(declaration).map_err(|error| error.to_string())?;
    rebase_span_values(&mut value, file_ids, external_sources)?;
    serde_json::from_value(value).map_err(|error| error.to_string())
}

fn rebase_span_values(
    value: &mut serde_json::Value,
    file_ids: &std::collections::BTreeMap<u32, u32>,
    external_sources: &mut std::collections::BTreeMap<u32, (std::path::PathBuf, usize)>,
) -> Result<(), String> {
    if let Some(object) = value.as_object_mut() {
        if object.contains_key("start")
            && object.contains_key("end")
            && let Some(file) = object.get("file").and_then(serde_json::Value::as_u64)
        {
            let old_file =
                u32::try_from(file).map_err(|_| "source file id exceeds u32".to_owned())?;
            let new_file = *file_ids.get(&old_file).ok_or_else(|| {
                format!("source file {old_file} is absent from interface source map")
            })?;
            if let Some((path, _)) = external_sources.get(&new_file) {
                object.insert(
                    "path".to_owned(),
                    serde_json::Value::String(path.to_string_lossy().into_owned()),
                );
            }
            let start = object
                .get("start")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| "source span start is invalid".to_owned())?;
            let end = object
                .get("end")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| "source span end is invalid".to_owned())?;
            let start = usize::try_from(start)
                .map_err(|_| "source span start exceeds address space".to_owned())?;
            let end = usize::try_from(end)
                .map_err(|_| "source span end exceeds address space".to_owned())?;
            if start > end || end > MAX_OUTPUT {
                return Err("source span is invalid or exceeds 16 MiB".to_owned());
            }
            object.insert("file".to_owned(), serde_json::Value::from(new_file));
            if let Some((_, length)) = external_sources.get_mut(&new_file) {
                *length = (*length).max(end);
            }
        }
        for child in object.values_mut() {
            rebase_span_values(child, file_ids, external_sources)?;
        }
    } else if let Some(array) = value.as_array_mut() {
        for child in array {
            rebase_span_values(child, file_ids, external_sources)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum DiagnosticOrigin {
    Authored(usize),
    External(u32),
    PackageRoot,
}

fn consumer_diagnostics_failure(
    package: &Package,
    diagnostics: Vec<ConsumerDiagnostic>,
    external_sources: &ExternalSources,
) -> crate::CompilationFailure {
    let fallback = fallback_span(package);
    let fallback_origin = if package.units.is_empty() {
        DiagnosticOrigin::PackageRoot
    } else {
        DiagnosticOrigin::Authored(0)
    };
    let located = diagnostics.into_iter().map(|diagnostic| {
        let ConsumerDiagnostic {
            message,
            declaration,
        } = diagnostic;
        if let Some(span) = declaration {
            if let Some((unit, primary)) = checked_source_span(package, &span) {
                return (
                    DiagnosticOrigin::Authored(unit),
                    crate::Diagnostic::error("S2061", message, primary),
                );
            }
            if let Some((path, length)) = external_sources.get(&span.file)
                && (span.path.is_empty() || span.path == path.to_string_lossy())
                && span.start <= span.end
                && span.end <= *length
            {
                let diagnostic = crate::Diagnostic::unlocated_error("S2061", message).with_help(
                    format!(
                        "origin: {} bytes {}..{} (source unavailable; exported declaration metadata)",
                        path.display(),
                        span.start,
                        span.end
                    ),
                );
                return (DiagnosticOrigin::External(span.file), diagnostic);
            }
        }
        (
            fallback_origin,
            crate::Diagnostic::error("S2061", message, fallback),
        )
    });
    crate::CompilationFailure::from_diagnostic_sources(located, |origin| match origin {
        DiagnosticOrigin::Authored(unit) => package.units[unit].source.clone(),
        DiagnosticOrigin::External(file) => {
            SourceFile::new(file, external_sources[&file].0.clone(), String::new())
        }
        DiagnosticOrigin::PackageRoot => SourceFile::new(0, package.root.clone(), String::new()),
    })
}

fn checked_source_span(
    package: &Package,
    span: &crate::semantics::MetadataSpan,
) -> Option<(usize, Span)> {
    let (index, unit) = package
        .units
        .iter()
        .enumerate()
        .find(|(_, unit)| unit.source.id() == span.file)?;
    let source = unit.source.text();
    let path = unit.source.path().to_string_lossy();
    if !span.path.is_empty() && span.path != unit.relative_path_text() && span.path != path {
        return None;
    }
    (span.start <= span.end
        && span.end <= source.len()
        && source.is_char_boundary(span.start)
        && source.is_char_boundary(span.end))
    .then_some((index, Span::new(span.file, span.start, span.end)))
}

fn fallback_span(package: &Package) -> Span {
    package
        .units
        .first()
        .map_or(Span::new(0, 0, 0), |unit| Span::new(unit.source.id(), 0, 0))
}

fn generated_root(
    package: &Package,
    create: bool,
) -> Result<Option<std::path::PathBuf>, crate::CompilationFailure> {
    let mut root = package.root.clone();
    for component in [".trn", "generated"] {
        root.push(component);
        if !generated_directory(package, &root, create)? {
            return Ok(None);
        }
    }
    fs::canonicalize(&root).map(Some).map_err(|error| {
        failure(
            package,
            fallback_span(package),
            format!(
                "cannot resolve generated source directory `{}`: {error}",
                root.display()
            ),
        )
    })
}

fn generated_directory(
    package: &Package,
    path: &std::path::Path,
    create: bool,
) -> Result<bool, crate::CompilationFailure> {
    prepare_generated_directory(path, create).map_err(|error| {
        failure(
            package,
            fallback_span(package),
            format!(
                "cannot prepare generated source directory `{}`: {error}",
                path.display()
            ),
        )
    })
}

fn prepare_generated_directory(path: &std::path::Path, create: bool) -> std::io::Result<bool> {
    if reuse::owned_directory(path)? {
        return Ok(true);
    }
    if !create {
        return Ok(false);
    }
    match fs::create_dir(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            reuse::owned_directory(path)
        }
        Err(error) => Err(error),
    }
}

pub(crate) fn reconcile_generated_sources(
    package: &Package,
) -> Result<(), crate::CompilationFailure> {
    let Some(root) = generated_root(package, false)? else {
        return Ok(());
    };
    remove_stale_generated_sources(package, &root, &std::collections::BTreeSet::new())
}

fn add_generated_sources(
    package: &mut Package,
    sources: SourceBodies,
    manifests: Manifests,
    context: PreparationContext,
) -> Result<(), crate::CompilationFailure> {
    let publication = if context.persist {
        generated_root(package, true)?.map(|root| {
            // Keep incomplete writes outside the inventory. Reconciliation
            // cannot distinguish active temporary files from abandoned ones.
            let staging = root.with_file_name("generated-staging");
            (root, staging)
        })
    } else {
        None
    };
    let mut expected = std::collections::BTreeSet::new();
    let mut next_id = None;
    package.units.reserve(sources.len());
    for (identity, text) in sources {
        let Some((consumer, source_identity)) = identity.split_once("::") else {
            return Err(failure(
                package,
                fallback_span(package),
                format!("generated source identity `{identity}` is not namespaced by a consumer"),
            ));
        };
        if !valid_generated_identity(consumer) || !valid_generated_identity(source_identity) {
            return Err(failure(
                package,
                fallback_span(package),
                format!("invalid generated source identity `{identity}`"),
            ));
        }
        let relative_path = reuse::source_path(
            &std::path::Path::new(".trn/generated").join(consumer),
            source_identity,
        );
        let absolute_path = package.root.join(&relative_path);
        if let Some((canonical_root, staging)) = &publication {
            let directory = canonical_root.join(consumer);
            generated_directory(package, &directory, true)?;
            let target = reuse::source_path(&directory, source_identity);
            if fs::symlink_metadata(&target).is_ok_and(|metadata| !metadata.is_file()) {
                return Err(failure(
                    package,
                    fallback_span(package),
                    format!(
                        "generated source path `{}` is not a regular file",
                        target.display()
                    ),
                ));
            }
            persist_generated_file(&target, staging, text.as_bytes()).map_err(|error| {
                failure(
                    package,
                    fallback_span(package),
                    format!(
                        "cannot persist generated file `{}`: {error}",
                        target.display()
                    ),
                )
            })?;
            expected.insert(relative_path.clone());
        }
        let id = next_id.unwrap_or_else(|| package.next_source_id());
        next_id = Some(id.saturating_add(1));
        package.units.push(crate::SourceUnit {
            relative_path,
            source: SourceFile::new(id, absolute_path, text),
            expected_namespace: None,
            prelude: false,
            role: SourceRole::Production,
        });
    }
    if let Some((canonical_root, staging)) = publication {
        for consumer in manifests.keys() {
            expected.insert(
                std::path::Path::new(".trn/generated")
                    .join(consumer)
                    .join(reuse::MANIFEST_NAME),
            );
        }
        remove_stale_generated_sources(package, &canonical_root, &expected)?;
        // A reader must never see a new manifest referring to unpublished files.
        for (consumer, bytes) in manifests {
            let directory = canonical_root.join(consumer);
            if reuse::owned_directory(&directory).unwrap_or(false) {
                // The manifest is optional. Rename replaces a symlink, not
                // its referent, and fails harmlessly for a directory.
                let target = directory.join(reuse::MANIFEST_NAME);
                let _ = persist_generated_file(&target, &staging, &bytes);
            }
        }
    }
    Ok(())
}

fn persist_generated_file(
    path: &std::path::Path,
    staging: &std::path::Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    if !reuse::regular_matches(path, bytes) {
        prepare_generated_directory(staging, true)?;
        crate::cache_io::atomic_replace(path, staging, bytes)?;
    }
    Ok(())
}

fn remove_stale_generated_sources(
    package: &Package,
    root: &std::path::Path,
    expected: &std::collections::BTreeSet<std::path::PathBuf>,
) -> Result<(), crate::CompilationFailure> {
    if root.exists() {
        visit_generated_directory(
            package,
            root,
            root,
            std::path::Path::new(".trn/generated"),
            expected,
        )?;
    }
    Ok(())
}
fn visit_generated_directory(
    package: &Package,
    root: &std::path::Path,
    directory: &std::path::Path,
    relative: &std::path::Path,
    expected: &std::collections::BTreeSet<std::path::PathBuf>,
) -> Result<bool, crate::CompilationFailure> {
    let entries = std::fs::read_dir(directory).map_err(|error| {
        failure(
            package,
            fallback_span(package),
            format!(
                "cannot read generated source directory `{}`: {error}",
                directory.display()
            ),
        )
    })?;
    let mut empty = true;
    for entry in entries {
        let entry = entry.map_err(|error| {
            failure(
                package,
                fallback_span(package),
                format!("cannot read generated source entry: {error}"),
            )
        })?;
        let path = entry.path();
        let child_relative = relative.join(entry.file_name());
        if relative.components().count() == 3 && entry.file_name() == reuse::MANIFEST_NAME {
            // Treat the optional manifest as an opaque leaf. A foreign
            // directory here may contain user files and is never traversed.
            empty &= !expected.contains(&child_relative) && remove_stale_manifest(&path);
            continue;
        }
        let metadata = std::fs::symlink_metadata(&path).map_err(|error| {
            failure(
                package,
                fallback_span(package),
                format!(
                    "cannot inspect generated source `{}`: {error}",
                    path.display()
                ),
            )
        })?;
        let kind = metadata.file_type();
        if kind.is_symlink() {
            empty = false;
        } else if kind.is_dir() {
            let canonical = std::fs::canonicalize(&path).map_err(|error| {
                failure(
                    package,
                    fallback_span(package),
                    format!(
                        "cannot resolve generated directory `{}`: {error}",
                        path.display()
                    ),
                )
            })?;
            if !canonical.starts_with(root) {
                return Err(failure(
                    package,
                    fallback_span(package),
                    format!(
                        "generated source directory `{}` escapes `.trn/generated`",
                        path.display()
                    ),
                ));
            }
            if visit_generated_directory(package, root, &path, &child_relative, expected)? {
                std::fs::remove_dir(&path).map_err(|error| {
                    failure(
                        package,
                        fallback_span(package),
                        format!(
                            "cannot remove stale generated directory `{}`: {error}",
                            path.display()
                        ),
                    )
                })?;
            } else {
                empty = false;
            }
        } else if kind.is_file() && path.extension().is_some_and(|extension| extension == "trn") {
            if expected.contains(&child_relative) {
                empty = false;
            } else {
                std::fs::remove_file(&path).map_err(|error| {
                    failure(
                        package,
                        fallback_span(package),
                        format!(
                            "cannot remove stale generated source `{}`: {error}",
                            path.display()
                        ),
                    )
                })?;
            }
        } else {
            empty = false;
        }
    }
    Ok(empty)
}

fn remove_stale_manifest(path: &std::path::Path) -> bool {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() || metadata.file_type().is_symlink() => {
            !fs::remove_file(path).is_err_and(|error| error.kind() != std::io::ErrorKind::NotFound)
        }
        Ok(_) => false,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}

fn failure(package: &Package, span: Span, message: String) -> crate::CompilationFailure {
    let source = package
        .units
        .iter()
        .find(|unit| unit.source.id() == span.file)
        .or_else(|| package.units.first())
        .map_or_else(
            || SourceFile::new(0, package.root.clone(), String::new()),
            |unit| unit.source.clone(),
        );
    let span = if span.file == source.id() {
        span
    } else {
        Span::new(source.id(), 0, 0)
    };
    crate::CompilationFailure::new(
        source,
        vec![crate::Diagnostic::error("S2060", message, span)],
    )
}

fn valid_generated_identity(identity: &str) -> bool {
    !identity.is_empty()
        && identity != "."
        && identity != ".."
        && identity
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
}

fn valid_consumer_name(name: &str) -> bool {
    valid_generated_identity(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::Digest as _;

    pub(super) fn temporary_package() -> (Package, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "terrane-consumer-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        (
            Package::implicit(root.join("main.trn"), String::new()),
            root,
        )
    }

    #[test]
    fn consumer_selection_ignores_unselected_collisions() {
        let package = Package::implicit(
            "consumer-selection.trn",
            concat!(
                "namespace consumer-selection\n",
                "public class clock\n",
                "    seconds int = 0\n",
                "    static function seconds int;\n",
                "        return 1\n",
                "public function main;\n",
            )
            .to_owned(),
        );
        let semantic = crate::analyze(&package).expect("field and static callable coexist");
        let declarations: Vec<_> = semantic.declarations().cloned().collect();
        let mut config = crate::package::ConsumerConfig {
            name: "selection".to_owned(),
            executable: crate::package::ConsumerExecutable::Command {
                executable: "unused".into(),
                arguments: Vec::new(),
            },
            declarations: vec!["/consumer-selection::main".to_owned()],
            declarations_specified: true,
            root: None,
            interfaces: Vec::new(),
        };
        let available = prepare_declarations(
            &package,
            &declarations,
            &config,
            &ConsumerSelection::Exact,
            fallback_span(&package),
        )
        .expect("unselected identity collisions do not enter the request");
        let request: serde_json::Value = serde_json::from_slice(
            &consumer_input(&package, &config, &available, None, MAX_INPUT).unwrap(),
        )
        .unwrap();
        assert_eq!(
            request["declarations"]
                .as_array()
                .unwrap()
                .iter()
                .map(|record| record["identity"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["/consumer-selection::main"]
        );

        config.declarations = vec!["/consumer-selection::clock::seconds".to_owned()];
        let error = prepare_declarations(
            &package,
            &declarations,
            &config,
            &ConsumerSelection::Exact,
            fallback_span(&package),
        )
        .expect_err("selected ambiguous identities remain errors");
        assert_eq!(error[0].code.as_ref(), "S2060");
        assert!(
            error[0]
                .message
                .contains("duplicate canonical declaration identity")
        );
    }

    #[test]
    fn consumer_diagnostics_keep_all_messages_without_declarations() {
        let package = Package::implicit("main.trn", "source".to_owned());
        let diagnostics = vec![
            ConsumerDiagnostic {
                declaration: None,
                message: "first consumer error".to_owned(),
            },
            ConsumerDiagnostic {
                declaration: None,
                message: "second consumer error".to_owned(),
            },
            ConsumerDiagnostic {
                declaration: Some(crate::semantics::MetadataSpan {
                    file: 99,
                    path: "missing.trn".to_owned(),
                    start: 10,
                    end: 11,
                }),
                message: "unmapped origin message".to_owned(),
            },
        ];
        let failure =
            consumer_diagnostics_failure(&package, diagnostics, &std::collections::BTreeMap::new());
        assert_eq!(
            failure
                .iter()
                .map(|diagnostic| diagnostic.message.as_str())
                .collect::<Vec<_>>(),
            [
                "first consumer error",
                "second consumer error",
                "unmapped origin message"
            ]
        );
        assert!(
            failure
                .iter()
                .all(|diagnostic| diagnostic.code.as_ref() == "S2061")
        );
    }
    #[cfg(unix)]
    #[test]
    fn failed_consumer_without_stderr_reports_exit_status() {
        let (package, root) = temporary_package();
        let config = crate::package::ConsumerConfig {
            name: "failing".to_owned(),
            executable: crate::package::ConsumerExecutable::Command {
                executable: "sh".into(),
                arguments: vec!["-c".to_owned(), "exit 47".to_owned()],
            },
            declarations: Vec::new(),
            declarations_specified: true,
            root: None,
            interfaces: Vec::new(),
        };
        let error = execute_consumer(
            &package,
            &config,
            std::path::Path::new("sh"),
            b"",
            fallback_span(&package),
        )
        .err()
        .expect("the consumer exits unsuccessfully");
        assert_eq!(error[0].code.as_ref(), "S2060");
        assert!(error[0].message.contains("47"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn early_stdin_close_keeps_response_and_exit_validation() {
        let (package, root) = temporary_package();
        // Larger than the pipe buffer: the child closes stdin before producing
        // output, so request delivery must fail regardless of scheduling.
        let input = vec![b' '; 2 * 1024 * 1024];
        for (script, expected) in [
            (
                r#"exec 0<&-; printf '%s' '{"format":1,"generated_sources":[{"identity":"answer","source":"namespace generated\npublic constant answer = 42\n"}],"diagnostics":[]}'"#,
                None,
            ),
            (
                "exec 0<&-; printf 'invalid JSON'",
                Some("malformed protocol JSON"),
            ),
            ("exec 0<&-; exit 47", Some("47")),
        ] {
            let config = crate::package::ConsumerConfig {
                name: "early-close".to_owned(),
                executable: crate::package::ConsumerExecutable::Command {
                    executable: "sh".into(),
                    arguments: vec!["-c".to_owned(), script.to_owned()],
                },
                declarations: Vec::new(),
                declarations_specified: true,
                root: None,
                interfaces: Vec::new(),
            };
            let result = execute_consumer(
                &package,
                &config,
                std::path::Path::new("sh"),
                &input,
                fallback_span(&package),
            );
            if let Some(expected) = expected {
                let failure = result.err().expect("response or exit status must reject");
                assert_eq!(failure[0].code.as_ref(), "S2060");
                assert!(failure[0].message.contains(expected), "{failure:?}");
            } else {
                let response = result.expect("successful tools need not read stdin");
                assert!(matches!(
                    &response.generated_sources[0],
                    GeneratedSource::Body { identity, source, cache_metadata: None }
                        if identity == "answer" && source == "namespace generated\npublic constant answer = 42\n"
                ));
            }
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn generated_sources_use_stable_paths_and_reject_traversal() {
        let (mut package, root) = temporary_package();
        let mut sources = vec![
            ("codec::typed-codec-a1".to_owned(), "source a".to_owned()),
            ("codec::typed-codec-b2".to_owned(), "source b".to_owned()),
        ];
        sources.reverse();
        add_generated_sources(
            &mut package,
            sources,
            Manifests::new(),
            PreparationContext { persist: true },
        )
        .unwrap();
        let first = root.join(".trn/generated/codec/typed-codec-a1.trn");
        let second = root.join(".trn/generated/codec/typed-codec-b2.trn");
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "source a");
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "source b");
        assert!(package.units.iter().any(|unit| unit.relative_path
            == std::path::Path::new(".trn/generated/codec/typed-codec-a1.trn")));
        let traversal = add_generated_sources(
            &mut package,
            vec![("../outside::source".to_owned(), "unsafe".to_owned())],
            Manifests::new(),
            PreparationContext { persist: true },
        );
        assert!(traversal.is_err());
        assert!(!root.parent().unwrap().join("outside/source.trn").exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn stale_generated_sources_are_removed_without_following_symlinks() {
        let (mut package, root) = temporary_package();
        let generated = root.join(".trn/generated");
        let outside = root.join("outside");
        std::fs::create_dir_all(generated.join("codec")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(generated.join("codec/renamed.trn"), "old").unwrap();
        std::fs::write(generated.join("codec/removed.trn"), "old").unwrap();
        std::fs::write(outside.join("keep.trn"), "outside").unwrap();
        std::os::unix::fs::symlink(&outside, generated.join("linked")).unwrap();
        add_generated_sources(
            &mut package,
            vec![("codec::renamed-now".to_owned(), "new".to_owned())],
            Manifests::new(),
            PreparationContext { persist: true },
        )
        .unwrap();
        assert!(!generated.join("codec/renamed.trn").exists());
        assert!(!generated.join("codec/removed.trn").exists());
        assert_eq!(
            std::fs::read_to_string(outside.join("keep.trn")).unwrap(),
            "outside"
        );
        add_generated_sources(
            &mut package,
            Vec::new(),
            Manifests::new(),
            PreparationContext { persist: true },
        )
        .unwrap();
        assert!(!generated.join("codec/renamed-now.trn").exists());
        assert_eq!(
            std::fs::read_to_string(outside.join("keep.trn")).unwrap(),
            "outside"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn editor_sources_preserve_build_inventory() {
        let (mut package, root) = temporary_package();
        let existing = root.join(".trn/generated/codec/build.trn");
        std::fs::create_dir_all(existing.parent().unwrap()).unwrap();
        std::fs::write(&existing, "build output").unwrap();
        add_generated_sources(
            &mut package,
            vec![("codec::overlay".to_owned(), "editor output".to_owned())],
            Manifests::new(),
            PreparationContext { persist: false },
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "build output");
        assert!(!root.join(".trn/generated/codec/overlay.trn").exists());
        let overlay = package
            .units
            .iter()
            .find(|unit| {
                unit.relative_path == std::path::Path::new(".trn/generated/codec/overlay.trn")
            })
            .unwrap();
        assert_eq!(overlay.source.text(), "editor output");
        add_generated_sources(
            &mut package,
            Vec::new(),
            Manifests::new(),
            PreparationContext { persist: false },
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(existing).unwrap(), "build output");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn verified_reuse_recovers_body_manifest_and_tool_changes() {
        let (mut package, root) = temporary_package();
        let script = r#"
request=$(cat)
case "$request" in
    *'"answer":{"marker":"valid","opaque":123456789012345678901234567890}'*)
        entry='{"identity":"answer","reuse":true}' ;;
    *'"reusable_sources":{}'*)
        [ ! -e require-offer ] || exit 1
        if [ -e force-reuse ]; then
            entry='{"identity":"answer","reuse":true}'
        else
            value=$(cat input)
            entry=$(printf '{"identity":"answer","source":"namespace generated\\npublic constant answer = %s\\n","cache_metadata":{"marker":"valid","opaque":123456789012345678901234567890}}' "$value")
        fi ;;
    *) exit 2 ;;
esac
printf '{"format":1,"generated_sources":[%s],"diagnostics":[]}\n' "$entry"
"#;
        package
            .consumer_configs
            .push(crate::package::ConsumerConfig {
                name: "codec".to_owned(),
                executable: crate::package::ConsumerExecutable::Command {
                    executable: "/bin/sh".into(),
                    arguments: vec!["-c".to_owned(), script.to_owned()],
                },
                declarations: Vec::new(),
                declarations_specified: true,
                root: None,
                interfaces: Vec::new(),
            });
        let output = root.join(".trn/generated/codec/answer.trn");
        let manifest = output.with_file_name("manifest.json");
        let build = |package: &Package, persist| {
            ConsumerPlan::resolve(package)?.prepare(&[], PreparationContext { persist })
        };
        let assert_answer = |expanded: Package, value| {
            let generated = expanded.units.last().unwrap();
            assert_eq!(
                generated.source.text(),
                format!("namespace generated\npublic constant answer = {value}\n"),
            );
        };

        fs::write(root.join("input"), "41").unwrap();
        assert_answer(build(&package, true).unwrap(), 41);
        let clean_manifest = fs::read_to_string(&manifest).unwrap();

        fs::write(root.join("input"), "42").unwrap();
        fs::write(root.join("require-offer"), "").unwrap();
        assert_answer(build(&package, true).unwrap(), 41);
        assert_answer(build(&package, false).unwrap(), 41);
        assert_eq!(fs::read_to_string(&manifest).unwrap(), clean_manifest);
        fs::remove_file(root.join("require-offer")).unwrap();

        fs::write(&output, "corrupt source").unwrap();
        assert_answer(build(&package, false).unwrap(), 42);
        assert_eq!(fs::read_to_string(&output).unwrap(), "corrupt source");
        assert_eq!(fs::read_to_string(&manifest).unwrap(), clean_manifest);
        assert_answer(build(&package, true).unwrap(), 42);

        let current = fs::read_to_string(&manifest).unwrap();
        fs::write(&manifest, current.replace("\"valid\"", "\"bad\"")).unwrap();
        fs::write(root.join("input"), "43").unwrap();
        assert_answer(build(&package, true).unwrap(), 43);

        fs::remove_file(&output).unwrap();
        fs::write(root.join("force-reuse"), "").unwrap();
        let error = build(&package, true).expect_err("unoffered reuse is invalid");
        assert!(
            error[0]
                .message
                .contains("unoffered generated source `answer`")
        );
        fs::remove_file(root.join("force-reuse")).unwrap();
        assert_answer(build(&package, true).unwrap(), 43);

        let crate::package::ConsumerExecutable::Command { arguments, .. } =
            &mut package.consumer_configs[0].executable
        else {
            unreachable!();
        };
        arguments.push("changed-tool-arguments".to_owned());
        fs::write(root.join("input"), "44").unwrap();
        assert_answer(build(&package, true).unwrap(), 44);

        reconcile_generated_sources(&package).unwrap();
        assert!(!manifest.exists());
        assert!(!output.exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn oversized_reuse_offers_are_dropped_and_cannot_be_requested() {
        const INPUT_LIMIT: usize = 4096;
        let (mut package, root) = temporary_package();
        let script = r#"
cat > request.json || exit 1
if [ -e reuse ]; then
    printf '%s\n' '{"format":1,"generated_sources":[{"identity":"answer","reuse":true}],"diagnostics":[]}'
else
    printf '{"format":1,"generated_sources":[{"identity":"answer","source":"namespace generated\\npublic constant answer = 41\\n","cache_metadata":{"padding":"%08192d"}}],"diagnostics":[]}\n' 0
fi
"#;
        package
            .consumer_configs
            .push(crate::package::ConsumerConfig {
                name: "codec".to_owned(),
                executable: crate::package::ConsumerExecutable::Command {
                    executable: "/bin/sh".into(),
                    arguments: vec!["-c".to_owned(), script.to_owned()],
                },
                declarations: Vec::new(),
                declarations_specified: true,
                root: None,
                interfaces: Vec::new(),
            });
        let plan = ConsumerPlan::resolve(&package).unwrap();
        plan.prepare(&[], PreparationContext { persist: true })
            .unwrap();
        fs::write(root.join("reuse"), "").unwrap();

        let context = PreparationContext { persist: false };
        run(&plan, &[], context, MAX_INPUT).expect("the cached output is reusable");
        let request = fs::read(root.join("request.json")).unwrap();
        assert!(request.len() > INPUT_LIMIT);
        let request: serde_json::Value = serde_json::from_slice(&request).unwrap();
        assert!(request["preparation"]["reusable_sources"]["answer"].is_object());

        let error = run(&plan, &[], context, INPUT_LIMIT)
            .expect_err("reuse was requested after its offer was dropped");
        assert_eq!(error[0].code.as_ref(), "S2060");
        assert!(
            error[0]
                .message
                .contains("unoffered generated source `answer`")
        );
        let request = fs::read(root.join("request.json")).unwrap();
        assert!(request.len() <= INPUT_LIMIT);
        let request: serde_json::Value = serde_json::from_slice(&request).unwrap();
        assert_eq!(
            request["preparation"]["reusable_sources"],
            serde_json::json!({})
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn manifest_publication_follows_source_publication() {
        let (mut package, root) = temporary_package();
        let directory = root.join(".trn/generated/codec");
        let manifest = directory.join(reuse::MANIFEST_NAME);
        fs::create_dir_all(directory.join("blocked.trn")).unwrap();
        fs::write(&manifest, "previous manifest").unwrap();
        let result = add_generated_sources(
            &mut package,
            vec![
                ("codec::answer".to_owned(), "new answer".to_owned()),
                ("codec::blocked".to_owned(), "new blocked".to_owned()),
            ],
            Manifests::from([("codec".to_owned(), b"new manifest".to_vec())]),
            PreparationContext { persist: true },
        );
        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&manifest).unwrap(), "previous manifest");
        assert_eq!(
            fs::read_to_string(directory.join("answer.trn")).unwrap(),
            "new answer",
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn publication_staging_failure_is_fatal_only_for_changed_sources() {
        let (mut package, root) = temporary_package();
        let output = root.join(".trn/generated/codec/answer.trn");
        let staging = root.join(".trn/generated-staging");
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(&output, "published").unwrap();
        fs::write(&staging, "user data").unwrap();

        let mut publish = |source: &str| {
            add_generated_sources(
                &mut package,
                vec![("codec::answer".to_owned(), source.to_owned())],
                Manifests::from([("codec".to_owned(), b"new manifest".to_vec())]),
                PreparationContext { persist: true },
            )
        };
        publish("published").unwrap();
        assert!(!output.with_file_name(reuse::MANIFEST_NAME).exists());
        let error = publish("changed").unwrap_err();
        assert!(error[0].message.contains("cannot persist generated file"));
        assert_eq!(fs::read_to_string(&output).unwrap(), "published");
        assert_eq!(fs::read_to_string(&staging).unwrap(), "user data");
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn manifest_symlink_is_replaced_or_unlinked() {
        let (mut package, root) = temporary_package();
        let directory = root.join(".trn/generated/codec");
        let manifest = directory.join(reuse::MANIFEST_NAME);
        let outside = root.join("user.json");
        fs::create_dir_all(&directory).unwrap();
        fs::write(&outside, "user data").unwrap();
        std::os::unix::fs::symlink(&outside, &manifest).unwrap();

        add_generated_sources(
            &mut package,
            vec![("codec::answer".to_owned(), "answer".to_owned())],
            Manifests::from([("codec".to_owned(), b"new manifest".to_vec())]),
            PreparationContext { persist: true },
        )
        .unwrap();
        assert!(fs::symlink_metadata(&manifest).unwrap().is_file());
        assert_eq!(fs::read_to_string(&manifest).unwrap(), "new manifest");
        assert_eq!(fs::read_to_string(&outside).unwrap(), "user data");

        fs::remove_file(&manifest).unwrap();
        let missing = root.join("absent.json");
        std::os::unix::fs::symlink(&missing, &manifest).unwrap();
        reconcile_generated_sources(&package).unwrap();
        assert!(!directory.exists());
        assert!(!missing.exists());
        assert_eq!(fs::read_to_string(&outside).unwrap(), "user data");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn publication_and_cleanup_preserve_manifest_directories() {
        let (mut package, root) = temporary_package();
        let directory = root.join(".trn/generated/codec");
        let manifest = directory.join(reuse::MANIFEST_NAME);
        let user_file = manifest.join("keep.trn");
        let output = directory.join("answer.trn");
        fs::create_dir_all(&manifest).unwrap();
        fs::write(&user_file, "user data").unwrap();

        add_generated_sources(
            &mut package,
            vec![("codec::answer".to_owned(), "answer".to_owned())],
            Manifests::from([("codec".to_owned(), b"new manifest".to_vec())]),
            PreparationContext { persist: true },
        )
        .unwrap();
        assert_eq!(fs::read_to_string(&output).unwrap(), "answer");
        assert_eq!(fs::read_to_string(&user_file).unwrap(), "user data");

        reconcile_generated_sources(&package).unwrap();
        assert!(!output.exists());
        assert_eq!(fs::read_to_string(&user_file).unwrap(), "user data");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn pruning_retired_consumers_preserves_staging() {
        let (mut package, root) = temporary_package();
        let generated = root.join(".trn/generated");
        let staging = root.join(".trn/generated-staging");
        add_generated_sources(
            &mut package,
            vec![("codec::answer".to_owned(), "answer".to_owned())],
            Manifests::new(),
            PreparationContext { persist: true },
        )
        .unwrap();
        let staged = staging.join(".trn-1-0.tmp");
        let user_file = generated.join("notes/.answer.trn-1-0.tmp");
        fs::write(&staged, "unpublished data").unwrap();
        fs::create_dir_all(user_file.parent().unwrap()).unwrap();
        fs::write(&user_file, "user data").unwrap();

        reconcile_generated_sources(&package).unwrap();
        assert!(!generated.join("codec").exists());
        assert_eq!(fs::read_to_string(&staged).unwrap(), "unpublished data");
        assert_eq!(fs::read_to_string(&user_file).unwrap(), "user data");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn verified_reuse_enforces_manifest_and_combined_body_limits() {
        let (_, root) = temporary_package();
        let directory = root.join(".trn/generated/codec");
        fs::create_dir_all(&directory).unwrap();
        let manifest = directory.join(reuse::MANIFEST_NAME);
        let body = "a".repeat(MAX_OUTPUT / 2 + 1);
        let entry = || reuse::Entry::new(&body, serde_json::from_str("{}").unwrap());
        fs::write(directory.join("a.trn"), &body).unwrap();
        fs::write(directory.join("b.trn"), &body).unwrap();
        let bytes = reuse::encode(
            "tool".to_owned(),
            BTreeMap::from([("a".to_owned(), entry()), ("b".to_owned(), entry())]),
        )
        .unwrap();
        fs::write(&manifest, &bytes).unwrap();
        let offers = reuse::load(&root, "codec", "tool");
        assert!(offers.bodies.contains_key("a"));
        assert!(!offers.bodies.contains_key("b"));
        drop(offers);

        // Valid JSON with a valid payload and digest is still a miss if oversized.
        fs::OpenOptions::new()
            .append(true)
            .open(&manifest)
            .unwrap()
            .write_all(&vec![b' '; reuse::MAX_MANIFEST])
            .unwrap();
        assert!(reuse::load(&root, "codec", "tool").bodies.is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn response_protocol_rejects_unknown_fields_and_missing_payloads() {
        assert!(
            serde_json::from_str::<ConsumerOutput>(
                r#"{"format":1,"generated_sources":[],"diagnostics":[],"other":true}"#
            )
            .is_err()
        );
        assert!(serde_json::from_str::<ConsumerOutput>(r#"{"format":1}"#).is_err());
        assert!(serde_json::from_str::<ConsumerOutput>(
            r#"{"format":1,"generated_sources":[],"diagnostics":[{"message":"missing origin"}]}"#
        )
        .is_ok());
        for malformed in [
            r#"{"identity":"answer","source":"text","reuse":true}"#,
            r#"{"identity":"answer","source":"text","cache_metadata":null}"#,
            r#"{"identity":"answer","source":"text","cache_metadata":[]}"#,
            r#"{"identity":"answer","reuse":false}"#,
            r#"{"identity":"answer","reuse":true,"cache_metadata":{}}"#,
            r#"{"identity":"answer","reuse":true,"source":null}"#,
        ] {
            assert!(
                serde_json::from_str::<GeneratedSource>(malformed).is_err(),
                "{malformed}"
            );
        }
    }

    #[test]
    fn generated_identities_reject_invalid_components() {
        for invalid in [
            "",
            ".",
            "..",
            "../outside",
            "nested/../outside",
            "nested//file",
            "a b",
        ] {
            assert!(
                !valid_generated_identity(invalid),
                "accepted invalid identity {invalid:?}"
            );
        }
        assert!(!valid_generated_identity("commands/help"));
        assert!(valid_generated_identity("typed-codec-a1"));
        assert!(!valid_consumer_name("../outside"));
    }

    #[test]
    fn consumer_diagnostic_spans_require_known_utf8_source_boundaries() {
        let package = Package::implicit("main.trn", "aéz".to_owned());
        let valid = crate::semantics::MetadataSpan {
            file: 0,
            path: "main.trn".to_owned(),
            start: 1,
            end: 3,
        };
        let split_character = crate::semantics::MetadataSpan {
            file: 0,
            path: "main.trn".to_owned(),
            start: 2,
            end: 3,
        };
        let unknown_source = crate::semantics::MetadataSpan {
            file: 42,
            path: "unknown.trn".to_owned(),
            start: 0,
            end: 0,
        };
        assert!(checked_source_span(&package, &valid).is_some());
        assert!(checked_source_span(&package, &split_character).is_none());
        assert!(checked_source_span(&package, &unknown_source).is_none());
    }

    #[test]
    fn diagnostics_keep_origin_order_and_metadata_spans() {
        let mut package = Package::implicit("main.trn", "é\nmain".to_owned());
        package.units.push(crate::SourceUnit {
            relative_path: "details.trn".into(),
            source: SourceFile::new(1, "details.trn".into(), "\n\nvalue".to_owned()),
            expected_namespace: None,
            prelude: false,
            role: SourceRole::Production,
        });
        // Exercise origins with the same numeric ID. Only the authored file has source text.
        let external_sources = ExternalSources::from([(1, ("published.trn".into(), 50))]);
        let origin = |file, path: &str, start, end| crate::semantics::MetadataSpan {
            file,
            path: path.to_owned(),
            start,
            end,
        };
        let response = [
            ("authored", Some(origin(1, "details.trn", 2, 7))),
            ("external", Some(origin(1, "published.trn", 10, 14))),
            ("must fall back", Some(origin(0, "main.trn", 1, 2))),
            ("no declaration", None),
            ("authored again", Some(origin(1, "details.trn", 3, 7))),
            ("external again", Some(origin(1, "published.trn", 30, 40))),
        ]
        .into_iter()
        .map(|(message, declaration)| ConsumerDiagnostic {
            message: message.to_owned(),
            declaration,
        })
        .collect();
        let mut failure = consumer_diagnostics_failure(&package, response, &external_sources);

        let rendered = failure
            .located_diagnostics()
            .map(|(source, diagnostic)| diagnostic.render(source))
            .collect::<String>();
        assert_eq!(
            rendered,
            concat!(
                "details.trn:3:1: error[S2061]: authored\n",
                "published.trn: error[S2061]: external\n",
                "  help: origin: published.trn bytes 10..14 (source unavailable; exported declaration metadata)\n",
                "main.trn:1:1: error[S2061]: must fall back\n",
                "main.trn:1:1: error[S2061]: no declaration\n",
                "details.trn:3:2: error[S2061]: authored again\n",
                "published.trn: error[S2061]: external again\n",
                "  help: origin: published.trn bytes 30..40 (source unavailable; exported declaration metadata)\n",
            )
        );
        let locations = failure
            .drain_located_diagnostics()
            .map(|(source, diagnostic)| (source.path().to_path_buf(), diagnostic.primary))
            .collect::<Vec<_>>();
        assert_eq!(
            locations,
            [
                ("details.trn", Some(Span::new(1, 2, 7))),
                ("published.trn", None),
                ("main.trn", Some(Span::new(0, 0, 0))),
                ("main.trn", Some(Span::new(0, 0, 0))),
                ("details.trn", Some(Span::new(1, 3, 7))),
                ("published.trn", None),
            ]
            .map(|(path, span)| (std::path::PathBuf::from(path), span))
        );
    }

    #[test]
    fn declaration_interfaces_validate_metadata_fingerprint() {
        let mut interface = crate::DeclarationInterface {
            format: 1,
            package: "example/library".to_owned(),
            fingerprint: String::new(),
            sources: std::collections::BTreeMap::new(),
            declarations: Vec::new(),
        };
        interface.fingerprint = format!(
            "{:x}",
            sha2::Sha256::digest(serde_json::to_vec(&interface).unwrap())
        );
        let serialized = serde_json::to_vec(&interface).unwrap();
        assert!(load_declaration_interface(&serialized).is_ok());
        interface.package.push_str("/tampered");
        let tampered = serde_json::to_vec(&interface).unwrap();
        assert!(load_declaration_interface(&tampered).is_err());
    }

    #[test]
    fn output_reader_retains_limit_plus_one_while_draining() {
        let input = vec![b'x'; MAX_OUTPUT + 4096];
        let output = read_bounded(std::io::Cursor::new(input)).unwrap();
        assert_eq!(output.len(), MAX_OUTPUT + 1);
    }
}
