use super::super::prelude::*;
use crate::checked_program::{CheckedItem, CheckedProgram, walk};

pub(super) fn module_destination(unit: &SemanticUnit) -> ModuleDestination {
    if unit.bundled || unit.namespace == "/deps" || unit.namespace.starts_with("/deps/") {
        ModuleDestination::Support
    } else {
        ModuleDestination::Application
    }
}

pub(super) fn value_type_contains_callable(
    value_type: &ValueType,
    predicate: &impl Fn(bool, &[CallableParameterType], &CallableEffects) -> bool,
) -> bool {
    match value_type {
        ValueType::Function(parameters, result, effects)
        | ValueType::AsyncFunction(parameters, result, _, effects) => {
            predicate(
                matches!(value_type, ValueType::AsyncFunction(..)),
                parameters,
                effects,
            ) || parameters.iter().any(|parameter| {
                value_type_contains_callable(parameter.value_type_ref(), predicate)
            }) || value_type_contains_callable(result.value_type_ref(), predicate)
        }
        ValueType::Optional(inner) => value_type_contains_callable(inner, predicate),
        ValueType::Union(arms) => arms
            .iter()
            .any(|arm| value_type_contains_callable(arm, predicate)),
        ValueType::Iterator(value)
        | ValueType::IterationStep(value)
        | ValueType::AsyncIterationStep(value)
        | ValueType::ChannelPair(value)
        | ValueType::ChannelSender(value)
        | ValueType::ChannelReceiver(value)
        | ValueType::ChannelSendOutcome(value)
        | ValueType::ChannelReceiveOutcome(value)
        | ValueType::DocumentDecodeOutcome(value)
        | ValueType::List(value)
        | ValueType::Set(value)
        | ValueType::Tuple(value, _)
        | ValueType::UnorderedSet(value)
        | ValueType::Task(value, _)
        | ValueType::ScopedTask(value, _)
        | ValueType::TaskOutcome(value)
        | ValueType::TaskGroup(value)
        | ValueType::Reference(value)
        | ValueType::MutableReference(value)
        | ValueType::SharedReference(value) => {
            value_type_contains_callable(value.value_type_ref(), predicate)
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            value_type_contains_callable(key.value_type_ref(), predicate)
                || value_type_contains_callable(value.value_type_ref(), predicate)
        }
        _ => false,
    }
}
fn value_type_contains_shared_storage(value_type: &ValueType) -> bool {
    match value_type {
        ValueType::SharedReference(_) => true,
        ValueType::Union(arms) => arms.iter().any(value_type_contains_shared_storage),
        ValueType::Optional(inner) => value_type_contains_shared_storage(inner),
        ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::UnorderedSet(inner)
        | ValueType::Tuple(inner, _)
        | ValueType::Reference(inner)
        | ValueType::Iterator(inner)
        | ValueType::IterationStep(inner)
        | ValueType::AsyncIterationStep(inner)
        | ValueType::ChannelPair(inner)
        | ValueType::ChannelSender(inner)
        | ValueType::ChannelReceiver(inner)
        | ValueType::ChannelSendOutcome(inner)
        | ValueType::ChannelReceiveOutcome(inner)
        | ValueType::DocumentDecodeOutcome(inner)
        | ValueType::Task(inner, _)
        | ValueType::ScopedTask(inner, _)
        | ValueType::TaskOutcome(inner)
        | ValueType::TaskGroup(inner) => value_type_contains_shared_storage(inner.value_type_ref()),
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            value_type_contains_shared_storage(key.value_type_ref())
                || value_type_contains_shared_storage(value.value_type_ref())
        }
        ValueType::Function(parameters, result, _) => {
            parameters
                .iter()
                .any(|parameter| value_type_contains_shared_storage(parameter.value_type_ref()))
                || value_type_contains_shared_storage(result.value_type_ref())
        }
        ValueType::AsyncFunction(parameters, result, _, _) => {
            parameters
                .iter()
                .any(|parameter| value_type_contains_shared_storage(parameter.value_type_ref()))
                || value_type_contains_shared_storage(result.value_type_ref())
        }
        _ => false,
    }
}

fn package_uses_shared_storage(package: &SemanticPackage) -> bool {
    package.units.iter().any(|unit| {
        unit.typed_bindings.iter().any(|binding| {
            value_type_contains_shared_storage(&binding.value_type)
                || package.binding_uses_shared_storage(unit, binding)
        }) || unit.descriptors.iter().any(|descriptor| {
            descriptor.kind == crate::semantics::ObjectKind::Class
                && crate::semantics::effective_object_fields(package, descriptor)
                    .iter()
                    .any(|field| field.is_static)
        }) || unit.functions.iter().any(|function| {
            (function.owner.is_some()
                && !function.is_static
                && function.is_async
                && matches!(
                    function.written_invocation_mode,
                    InvocationMode::Shared | InvocationMode::Mutable
                ))
                || function.parameters.iter().any(|parameter| {
                    parameter
                        .value_type
                        .as_ref()
                        .is_some_and(value_type_contains_shared_storage)
                })
                || function
                    .return_type
                    .as_ref()
                    .is_some_and(value_type_contains_shared_storage)
        })
    })
}

fn test_runner(package: &SemanticPackage, tests: &[super::super::TestRunnerCase]) -> String {
    let mut output = String::from(
        r#"fn __terrane_test_hex(value: &str) -> String {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(value.len() * 2);
    for byte in value.as_bytes() {
        write!(encoded, "{byte:02x}").expect("writing to a string cannot fail");
    }
    encoded
}
fn __terrane_test_record(outcome: &str, error: &TerraneError) {
    let Ok(path) = std::env::var("TERRANE_TEST_RESULT") else { return; };
    let details = error.structured_details();
    let frames = error.source_frames();
    let mut record = format!(
        "1\n{}\n{}\n{}\n{}\n{}\n",
        outcome,
        __terrane_test_hex(&error.descriptor_name()),
        __terrane_test_hex(error.message()),
        details.len(),
        frames.len(),
    );
    for detail in details {
        record.push_str(&__terrane_test_hex(detail));
        record.push('\n');
    }
    for frame in frames {
        record.push_str(&__terrane_test_hex(&frame));
        record.push('\n');
    }
    let _ = std::fs::write(path, record);
}
fn main() {
    let selected = std::env::args().nth(1).unwrap_or_default();
    match selected.as_str() {
"#,
    );
    for (index, test) in tests.iter().enumerate() {
        let contract = package
            .units
            .iter()
            .flat_map(|unit| &unit.functions)
            .find(|contract| contract.span == test.span)
            .expect("test runner case must resolve to an analyzed function");
        let function = function_name(package, contract);
        let selector = index.to_string();
        write!(output, "        {selector:?} => {{ ").unwrap();
        let call = if test.is_async {
            format!("{function}().await")
        } else {
            format!("{function}()")
        };
        if test.is_async {
            output.push_str("__terrane_run(async move { ");
        }
        if test.throws {
            write!(
                output,
                "if let Err(error) = {call} {{ let skipped = error.descriptor_name() == \"/core/testing::test-skip\"; __terrane_test_record(if skipped {{ \"skipped\" }} else {{ \"failed\" }}, &error); std::process::exit(if skipped {{ 102 }} else {{ 101 }}); }}"
            )
            .unwrap();
        } else {
            write!(output, "{call};").unwrap();
        }
        if test.is_async {
            output.push_str(" });");
        }
        output.push_str(" }\n");
    }
    output.push_str(
        "        _ => { eprintln!(\"unknown Terrane test case\"); std::process::exit(103); }\n    }\n}\n",
    );
    output
}

pub(crate) fn lower(
    program: &CheckedProgram<'_>,
    debug_information: bool,
) -> Result<Program, LoweringFailure> {
    lower_with_tests(program, None, debug_information)
}

pub(crate) fn lower_tests(
    program: &CheckedProgram<'_>,
    tests: &[super::super::TestRunnerCase],
    debug_information: bool,
) -> Result<Program, LoweringFailure> {
    lower_with_tests(program, Some(tests), debug_information)
}

#[expect(
    clippy::too_many_lines,
    reason = "package lowering assembles one deterministic generated-crate prelude and unit set"
)]
fn lower_with_tests(
    program: &CheckedProgram<'_>,
    tests: Option<&[super::super::TestRunnerCase]>,
    debug_information: bool,
) -> Result<Program, LoweringFailure> {
    let package = program.package;
    let requirements = &program.requirements;
    debug_assert!(
        package.execution_requirements.is_consistent(),
        "semantic execution requirements must form a coherent strategy request"
    );
    let mut runtime = Vec::new();
    let mut globals = String::new();
    let uses_process_signals = requirements.process_signals;
    let simple_standard_streams = requirements.simple_standard_streams;
    let registry = LoweringRegistry {
        simple_standard_streams,
        typed_documents: requirements.typed_documents,
        ..LoweringRegistry::default()
    };
    for unit in &package.units {
        let emitter = Emitter::new(&registry, package, unit, false);
        for call in walk::calls(unit) {
            let parameters = unit
                .projected_call_specializations
                .get(&(call.span().file, call.span().start, call.span().end))
                .map(|specialization| specialization.projected_parameters.as_slice())
                .or_else(|| {
                    unit.checked_invocation_at(call.span())
                        .map(|function| function.parameters.as_slice())
                });
            let Some(parameters) = parameters else {
                continue;
            };
            for (slot, argument) in call.named_arguments(unit) {
                let Some(parameter) = parameters.get(slot) else {
                    continue;
                };
                let crate::rust_interop::projection::ProjectedType::Callback {
                    parameters: inputs,
                    ..
                } = &parameter.ty
                else {
                    continue;
                };
                let Some(contract) = emitter.contract_for_call(argument, false) else {
                    continue;
                };
                let contract = package
                    .units
                    .iter()
                    .filter(|owner| owner.source.id() == contract.span.file)
                    .flat_map(|owner| &owner.functions)
                    .find(|function| function.span == contract.span)
                    .unwrap_or(contract);
                for (index, (parameter, input)) in
                    contract.parameters.iter().zip(inputs).enumerate()
                {
                    if parameter.mutable
                        && matches!(
                            parameter.binding_value_type(),
                            Some(ValueType::Reference(_))
                        )
                        && input.native_mutable()
                    {
                        registry
                            .mutable_native_callback_parameters
                            .borrow_mut()
                            .insert((
                                (contract.span.file, contract.span.start, contract.span.end),
                                index,
                            ));
                    }
                }
            }
        }
    }
    let uses_shared_storage = package_uses_shared_storage(package);
    let uses_errors = tests.is_some() || requirements.structured_errors || requirements.task_scope;
    let uses_typed_documents = requirements.typed_documents;
    let uses_log_error = requirements.log_error;
    let has_native_await = package
        .units
        .iter()
        .any(|unit| !unit.checked_native_awaits.is_empty());
    let has_dependency = has_native_await
        || package
            .units
            .iter()
            .any(|unit| unit.namespace.starts_with("/deps/") && !unit.functions.is_empty());
    let catch_async_dependency = package.profile.panic != crate::package::PanicProfile::Abort
        && (has_native_await
            || package.units.iter().any(|unit| {
                unit.namespace.starts_with("/deps/")
                    && unit.functions.iter().any(|function| function.is_async)
            }));
    let omit_unit = |unit: &SemanticUnit| {
        !uses_process_signals && walk::is_process_subscription_unit(unit)
            || simple_standard_streams
                && matches!(unit.namespace.as_str(), "/core/io" | "/core/time")
    };
    let has_async = package
        .units
        .iter()
        .filter(|unit| {
            !(omit_unit(unit) || simple_standard_streams && unit.namespace == "/core/streams")
        })
        .any(|unit| {
            unit.functions
                .iter()
                .filter(|function| function.span.file == unit.source.id())
                .any(|function| function.is_async)
        });
    let has_async_entry = tests.into_iter().flatten().any(|test| test.is_async)
        || package
            .units
            .iter()
            .flat_map(|unit| &unit.functions)
            .any(|function| function.name == "main" && function.is_async);
    let package_has_callable =
        |predicate: &dyn Fn(bool, &[CallableParameterType], &CallableEffects) -> bool| {
            package
                .units
                .iter()
                .filter(|unit| unit.namespace != "/deps" && !unit.namespace.starts_with("/deps/"))
                .any(|unit| {
                    unit.typed_bindings.iter().any(|binding| {
                        value_type_contains_callable(&binding.value_type, &predicate)
                    }) || unit.descriptors.iter().any(|descriptor| {
                        descriptor.fields.iter().any(|field| {
                            value_type_contains_callable(&field.value_type, &predicate)
                        })
                    }) || unit
                        .functions
                        .iter()
                        .filter(|function| function.span.file == unit.source.id())
                        .any(|function| {
                            function.parameters.iter().any(|parameter| {
                                parameter.value_type.as_ref().is_some_and(|value_type| {
                                    value_type_contains_callable(value_type, &predicate)
                                })
                            }) || function.return_type.as_ref().is_some_and(|value_type| {
                                value_type_contains_callable(value_type, &predicate)
                            })
                        })
                })
        };
    let has_mutable_callables = package_has_callable(&|is_async, parameters, effects| {
        !effects.borrowed_environment
            && effects.modes.written == InvocationMode::Mutable
            && (is_async || !super::super::borrowed_input_callable::has_borrowed_inputs(parameters))
    });
    let has_consuming_callables = package_has_callable(&|is_async, parameters, effects| {
        !effects.borrowed_environment
            && effects.modes.written == InvocationMode::Consuming
            && (is_async || !super::super::borrowed_input_callable::has_borrowed_inputs(parameters))
    });
    let has_borrowed_mutable_callables = package_has_callable(&|is_async, parameters, effects| {
        effects.borrowed_environment
            && effects.modes.written == InvocationMode::Mutable
            && (is_async || !super::super::borrowed_input_callable::has_borrowed_inputs(parameters))
    });
    let has_borrowed_consuming_callables =
        package_has_callable(&|is_async, parameters, effects| {
            effects.borrowed_environment
                && effects.modes.written == InvocationMode::Consuming
                && (is_async
                    || !super::super::borrowed_input_callable::has_borrowed_inputs(parameters))
        });
    // Returning false visits the entire canonical callable type graph, including
    // annotations that need a runtime type without constructing a local value.
    let _ = package_has_callable(&|is_async, parameters, effects| {
        if !is_async
            && let Some(shape) = super::super::borrowed_input_callable::Shape::new(
                parameters,
                effects.modes.written,
                effects.borrowed_environment,
            )
        {
            registry.borrowed_input_callables.borrow_mut().insert(shape);
        }
        false
    });
    let has_channels = package.units.iter().any(|unit| {
        unit.typed_bindings.iter().any(|binding| {
            matches!(
                binding.value_type,
                ValueType::ChannelPair(_)
                    | ValueType::ChannelSender(_)
                    | ValueType::ChannelReceiver(_)
            )
        })
    });
    let projected_async_entry = package.projection.dependencies.iter().any(|dependency| {
        dependency.items.iter().any(|item| {
            matches!(
                &item.kind,
                crate::rust_interop::projection::ProjectedKind::Interface(interface)
                    if interface.send
                        && interface.methods.iter().any(|method| method.function.is_async)
            )
        })
    });
    let has_select = package.units.iter().any(|unit| !unit.selections.is_empty());
    let has_async_finally = requirements.async_finally;
    let has_task_groups = package.units.iter().any(|unit| {
        unit.typed_bindings
            .iter()
            .any(|binding| matches!(binding.value_type, ValueType::TaskGroup(_)))
    });
    let advanced_streams = !simple_standard_streams
        && package.units.iter().any(|unit| {
            matches!(
                unit.namespace.as_str(),
                "/core/streams" | "/core/filesystem"
            )
        });
    let native_cancellation = requirements.task_scope && has_async_entry
        || projected_async_entry
        || has_async_finally
        || has_task_groups
        || advanced_streams;
    let has_custom_throwable = has_dependency
        || package.units.iter().any(|unit| {
            unit.descriptors.iter().any(|object| {
                object.interfaces.iter().any(|interface| {
                    interface.namespace == "/core/errors" && interface.name == "throwable"
                })
            })
        });
    if has_dependency {
        registry.register_descriptor("/core/errors::dependency-error", "dependency-error");
        registry.register_descriptor("/core/errors::dependency-panic", "dependency-panic");
    }
    if uses_shared_storage {
        runtime.push(GeneratedModule {
            name: "shared-storage",
            source_files: vec!["shared_storage.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/shared_storage.rs"
            ))],
        });
    }
    if has_mutable_callables {
        runtime.push(GeneratedModule {
            name: "mutable-callable",
            source_files: vec!["mutable_callable.rs"],
            items: vec![Item::generated(&super::super::mutable_callable::runtime(
                "TerraneMutableCallable",
                "Arguments, Output",
                "Arguments",
            ))],
        });
    }
    if has_async {
        let mut source_files = Vec::new();
        let mut support = if native_cancellation {
            source_files.push("async_native.rs");
            include_str!("../../runtime/async_native.rs").to_owned()
        } else {
            source_files.push("async.rs");
            include_str!("../../runtime/async.rs").to_owned()
        };
        support.push_str(include_str!("../../runtime/async_destructor.rs"));
        source_files.push("async_destructor.rs");
        if has_select && !native_cancellation {
            support.push_str(include_str!("../../runtime/async_select.rs"));
            source_files.push("async_select.rs");
        }
        if has_async_entry {
            support.push_str(match package.execution_strategy {
                crate::execution::ExecutionStrategy::Local => {
                    source_files.push("executor_local.rs");
                    include_str!("../../runtime/executor_local.rs")
                }
                crate::execution::ExecutionStrategy::Parallel => {
                    source_files.push("executor_parallel.rs");
                    include_str!("../../runtime/executor_parallel.rs")
                }
            });
        }
        if catch_async_dependency {
            support.push_str(include_str!("../../runtime/async_dependency.rs"));
            source_files.push("async_dependency.rs");
        }
        if has_channels {
            support.push_str(include_str!("../../runtime/channels.rs"));
            source_files.push("channels.rs");
        }
        if requirements.task_scope && !native_cancellation {
            support.push_str(include_str!("../../runtime/async_cancellable.rs"));
            source_files.push("async_cancellable.rs");
        }
        if requirements.task_scope && (has_async_entry || has_task_groups) {
            support.push_str(include_str!("../../runtime/task_groups_native.rs"));
            source_files.push("task_groups_native.rs");
        }
        runtime.push(GeneratedModule {
            name: "async",
            source_files,
            items: vec![Item::generated(&support)],
        });
    }
    if requirements.task_scope {
        let (support, source_file) = if has_async_entry || has_task_groups {
            match package.execution_strategy {
                crate::execution::ExecutionStrategy::Local => (
                    include_str!("../../runtime/tasks_native_local.rs"),
                    "tasks_native_local.rs",
                ),
                crate::execution::ExecutionStrategy::Parallel => (
                    include_str!("../../runtime/tasks_native_parallel.rs"),
                    "tasks_native_parallel.rs",
                ),
            }
        } else {
            match package.execution_strategy {
                crate::execution::ExecutionStrategy::Local => (
                    include_str!("../../runtime/tasks_cooperative.rs"),
                    "tasks_cooperative.rs",
                ),
                crate::execution::ExecutionStrategy::Parallel => (
                    include_str!("../../runtime/tasks_threaded.rs"),
                    "tasks_threaded.rs",
                ),
            }
        };
        runtime.push(GeneratedModule {
            name: "tasks",
            source_files: vec![source_file],
            items: vec![Item::generated(support)],
        });
    }
    let mut uses_streams = false;
    let mut uses_filesystem = false;
    let mut uses_process = false;
    let mut uses_documents = false;
    let mut uses_json = false;
    let mut uses_yaml = false;
    let mut uses_urls = false;
    let mut uses_random = false;
    let mut uses_codecs = false;
    let mut uses_compression = false;
    let mut uses_uuid = false;
    let mut uses_networking = false;
    let mut uses_tls = false;
    let mut uses_concurrency = false;
    let mut uses_logging = false;
    let mut uses_time = false;
    let mut uses_child_process = false;
    for unit in package.units.iter().filter(|unit| !omit_unit(unit)) {
        match unit.namespace.as_str() {
            "/core/streams" => uses_streams = true,
            "/core/filesystem" => uses_filesystem = true,
            "/core/process" => uses_process = true,
            "/core/documents" => uses_documents = true,
            "/core/documents/json" => uses_json = true,
            "/core/documents/yaml" => uses_yaml = true,
            "/core/urls" => uses_urls = true,
            "/core/random" => uses_random = true,
            "/core/codecs" => uses_codecs = true,
            "/core/compression" => uses_compression = true,
            "/core/random/uuid" => uses_uuid = true,
            "/core/networking" => uses_networking = true,
            "/core/networking/tls" => uses_tls = true,
            "/core/concurrency" => uses_concurrency = true,
            "/core/logging" | "/core/logging/async" => uses_logging = true,
            "/core/time" => uses_time = true,
            "/core/process/child" => uses_child_process = true,
            _ => {}
        }
    }
    if uses_time || tests.is_some() {
        let (source_file, source) = if tests.is_some() {
            (
                "time_testing.rs",
                include_str!("../../runtime/time_testing.rs"),
            )
        } else {
            ("time_base.rs", include_str!("../../runtime/time_base.rs"))
        };
        runtime.push(GeneratedModule {
            name: "time",
            source_files: vec![source_file],
            items: vec![Item::generated(source)],
        });
    } else if native_cancellation || requirements.task_scope {
        runtime.push(GeneratedModule {
            name: "time",
            source_files: vec!["time_inactive.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/time_inactive.rs"
            ))],
        });
    }
    let uses_platform_capabilities = uses_random
        || uses_codecs
        || uses_compression
        || uses_uuid
        || uses_networking
        || uses_tls
        || uses_concurrency
        || uses_logging
        || uses_time
        || uses_process_signals
        || uses_child_process;
    let requires_platform_support = (uses_streams && advanced_streams)
        || uses_filesystem
        || uses_process
        || uses_documents
        || uses_json
        || uses_yaml
        || uses_urls
        || uses_platform_capabilities;
    if uses_streams || uses_filesystem {
        let mut source_files = vec!["platform_streams_sync.rs"];
        let mut items = vec![Item::generated(include_str!(
            "../../runtime/platform_streams_sync.rs"
        ))];
        if uses_streams && advanced_streams {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_streams.rs"
            )));
            source_files.push("platform_streams.rs");
        }
        if uses_streams {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_standard_streams.rs"
            )));
            source_files.push("platform_standard_streams.rs");
        }
        if uses_filesystem {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_files.rs"
            )));
            source_files.push("platform_files.rs");
        }
        runtime.push(GeneratedModule {
            name: "platform_streams",
            source_files,
            items,
        });
    }
    if uses_filesystem || uses_process {
        let mut source_files = Vec::new();
        let mut items = Vec::new();
        if uses_filesystem {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_system.rs"
            )));
            source_files.push("platform_system.rs");
        }
        if uses_process {
            if !uses_platform_capabilities {
                items.push(Item::generated(include_str!(
                    "../../runtime/platform_result_type.rs"
                )));
                source_files.push("platform_result_type.rs");
            }
            items.push(Item::generated(include_str!(
                "../../runtime/platform_process.rs"
            )));
            source_files.push("platform_process.rs");
            if tests.is_some() {
                items.push(Item::generated(include_str!(
                    "../../runtime/platform_testing.rs"
                )));
                source_files.push("platform_testing.rs");
                items.push(Item::generated(include_str!(
                    "../../runtime/platform_test_values.rs"
                )));
                source_files.push("platform_test_values.rs");
            }
        }
        runtime.push(GeneratedModule {
            name: "platform_system",
            source_files,
            items,
        });
    }
    if uses_documents || uses_json || uses_yaml || uses_urls {
        let mut source_files = Vec::new();
        let mut items = Vec::new();
        if uses_documents || uses_json || uses_yaml {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_data_base.rs"
            )));
            source_files.push("platform_data_base.rs");
        }
        if uses_documents {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_documents.rs"
            )));
            source_files.push("platform_documents.rs");
        }
        if uses_json {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_json.rs"
            )));
            source_files.push("platform_json.rs");
        }
        if uses_json || uses_yaml {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_json_write.rs"
            )));
            source_files.push("platform_json_write.rs");
        }
        if uses_yaml {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_yaml.rs"
            )));
            source_files.push("platform_yaml.rs");
        }
        if uses_urls {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_urls.rs"
            )));
            source_files.push("platform_urls.rs");
        }
        runtime.push(GeneratedModule {
            name: "platform_data",
            source_files,
            items,
        });
    }
    if uses_typed_documents.decode || uses_typed_documents.encode {
        runtime.push(GeneratedModule {
            name: "typed_documents",
            source_files: vec!["typed_documents.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/typed_documents.rs"
            ))],
        });
    }
    if uses_typed_documents.decode {
        runtime.push(GeneratedModule {
            name: "document_decode",
            source_files: vec!["document_decode.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/document_decode.rs"
            ))],
        });
    }
    if uses_typed_documents.encode {
        runtime.push(GeneratedModule {
            name: "document_encode",
            source_files: vec!["document_encode.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/document_encode.rs"
            ))],
        });
    }
    if uses_log_error {
        runtime.push(GeneratedModule {
            name: "logging_values",
            source_files: vec!["logging_values.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/logging_values.rs"
            ))],
        });
    }
    if uses_platform_capabilities {
        let mut source_files = vec!["platform_capability_types.rs", "platform_result_type.rs"];
        let mut items = vec![
            Item::generated(include_str!("../../runtime/platform_capability_types.rs")),
            Item::generated(include_str!("../../runtime/platform_result_type.rs")),
        ];
        if uses_random
            || uses_compression
            || uses_uuid
            || uses_networking
            || uses_tls
            || uses_concurrency
            || advanced_streams
        {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_int_conversion.rs"
            )));
            source_files.push("platform_int_conversion.rs");
        }
        if uses_random
            || uses_compression
            || uses_uuid
            || uses_networking
            || uses_tls
            || uses_concurrency
        {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_int_conversion_macro.rs"
            )));
            source_files.push("platform_int_conversion_macro.rs");
        }
        items.push(Item::generated(include_str!(
            "../../runtime/platform_capability_base.rs"
        )));
        source_files.push("platform_capability_base.rs");
        if uses_random {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_random.rs"
            )));
            source_files.push("platform_random.rs");
        }
        if uses_codecs {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_codecs.rs"
            )));
            source_files.push("platform_codecs.rs");
        }
        if uses_compression {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_compression.rs"
            )));
            source_files.push("platform_compression.rs");
        }
        if uses_uuid {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_uuid.rs"
            )));
            source_files.push("platform_uuid.rs");
        }
        if uses_networking {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_networking.rs"
            )));
            source_files.push("platform_networking.rs");
        }
        if uses_tls {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_tls.rs"
            )));
            source_files.push("platform_tls.rs");
        }
        if uses_concurrency {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_concurrency.rs"
            )));
            source_files.push("platform_concurrency.rs");
        }
        if uses_time {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_time.rs"
            )));
            source_files.push("platform_time.rs");
        }
        if uses_process_signals {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_signals.rs"
            )));
            source_files.push("platform_signals.rs");
        }
        if uses_child_process {
            items.push(Item::generated(include_str!(
                "../../runtime/platform_child_process.rs"
            )));
            source_files.push("platform_child_process.rs");
        }
        runtime.push(GeneratedModule {
            name: "platform_capabilities",
            source_files,
            items,
        });
    }
    if requirements.descriptor_runtime {
        runtime.push(descriptor_runtime_module());
    }
    if requirements.builtin_error_types {
        runtime.push(builtin_error_types_module());
    }
    emit_global_storage(package, &registry, &mut globals);
    // Lower callers first, then fill the dependency modules in their original
    // positions. Only an emitted shim name creates a wrapper requirement.
    let mut dependencies = Vec::new();
    let mut modules = program
        .units()
        .filter(|unit| !omit_unit(unit.semantic))
        .enumerate()
        .map(|(index, checked)| {
            let unit = checked.semantic;
            if unit.bundled && unit.namespace.starts_with("/deps/") {
                let mut emitter = Emitter::new(&registry, package, unit, debug_information);
                for object in unit.descriptors.iter().filter(|object| {
                    object.kind == crate::semantics::ObjectKind::Interface
                        && object.span.file == unit.source.id()
                        && object.identity.application.is_none()
                }) {
                    emitter.object_contract(object);
                }
                dependencies.push((index, unit, emitter.output));
                return Ok(Module {
                    source_path: unit.source_path.clone(),
                    namespace: unit.namespace.clone(),
                    destination: module_destination(unit),
                    items: Vec::new(),
                });
            }
            let mut emitter = Emitter::new(&registry, package, unit, debug_information);
            emitter.emit_union_types();
            let mut items = Vec::new();
            if !emitter.output.is_empty() {
                items.push(Item::generated(&emitter.output));
                emitter.output.clear();
            }
            for (span, item) in checked.items() {
                match item {
                    CheckedItem::NamespaceValue {
                        name,
                        scalar,
                        declaration,
                        initializers,
                    } => {
                        emitter.namespace_binding(name, scalar, declaration, &initializers);
                    }
                    CheckedItem::Function(function) => {
                        if tests.is_some()
                            && function.contract.owner.is_none()
                            && function.contract.name == "main"
                        {
                            emitter.emit_function_as(
                                function,
                                None,
                                Some(&format!("__terrane_application_main_f{}", span.file)),
                            );
                        } else {
                            emitter.function(function);
                        }
                    }
                    CheckedItem::Object(descriptor) => emitter.object_contract(descriptor),
                    CheckedItem::Enum(enumeration, descriptor) => {
                        emitter.enum_declaration(enumeration, descriptor);
                    }
                }
                if !emitter.output.is_empty() {
                    items.push(Item::sourced(span, &emitter.output));
                    emitter.output.clear();
                }
            }
            if let Some(failure) = emitter.failure {
                return Err(failure);
            }
            Ok(Module {
                source_path: unit.source_path.clone(),
                namespace: unit.namespace.clone(),
                destination: module_destination(unit),
                items,
            })
        })
        .collect::<Result<Vec<_>, LoweringFailure>>()?;
    if !dependencies.is_empty() {
        let wrappers = NativeWrapper::requested(
            dependencies.iter().map(|(_, unit, _)| *unit),
            &registry.native_wrappers.borrow(),
        );
        let imports = index_dependency_import_owners(package, &wrappers);
        for (index, unit, mut rust) in dependencies {
            emit_dependency_unit(package, &registry, unit, &wrappers, &imports, &mut rust);
            modules[index].items.push(Item::generated(&rust));
        }
    }
    let interfaces = registry.native_callback_interfaces.borrow();
    if !interfaces.is_empty() {
        let mut support = String::new();
        for identity in interfaces.iter() {
            emit_callback_interface(package, identity, &mut support);
        }
        runtime.push(GeneratedModule {
            name: "native-callback-interfaces",
            source_files: Vec::new(),
            items: vec![Item::generated(&support)],
        });
    }
    if !registry.borrowed_input_callables.borrow().is_empty() {
        let mut support = String::new();
        for shape in registry.borrowed_input_callables.borrow().iter() {
            support.push_str(&shape.runtime());
        }
        runtime.push(GeneratedModule {
            name: "borrowed-input-callables",
            source_files: Vec::new(),
            items: vec![Item::generated(&support)],
        });
    }
    let has_async_mutable_callables = registry.uses_async_invocation_gate.get();
    if has_async_mutable_callables {
        runtime.push(GeneratedModule {
            name: "async-invocation-gate",
            source_files: vec!["async_invocation_gate.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/async_invocation_gate.rs"
            ))],
        });
    }
    if registry.uses_async_mutable_state.get() {
        runtime.push(GeneratedModule {
            name: "async-mutable-state",
            source_files: vec!["async_mutable_state.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/async_mutable_state.rs"
            ))],
        });
    }
    if !has_mutable_callables && registry.uses_mutable_callable.get() {
        runtime.push(GeneratedModule {
            name: "mutable-callable",
            source_files: vec!["mutable_callable.rs"],
            items: vec![Item::generated(&super::super::mutable_callable::runtime(
                "TerraneMutableCallable",
                "Arguments, Output",
                "Arguments",
            ))],
        });
    }
    if has_consuming_callables || registry.uses_consuming_callable.get() {
        runtime.push(GeneratedModule {
            name: "consuming-callable",
            source_files: vec!["consuming_callable.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/consuming_callable.rs"
            ))],
        });
    }
    if has_borrowed_mutable_callables || registry.uses_borrowed_mutable_callable.get() {
        runtime.push(GeneratedModule {
            name: "borrowed-mutable-callable",
            source_files: vec!["borrowed_mutable_callable.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/borrowed_mutable_callable.rs"
            ))],
        });
    }
    if has_borrowed_consuming_callables || registry.uses_borrowed_consuming_callable.get() {
        runtime.push(GeneratedModule {
            name: "borrowed-consuming-callable",
            source_files: vec!["borrowed_consuming_callable.rs"],
            items: vec![Item::generated(include_str!(
                "../../runtime/borrowed_consuming_callable.rs"
            ))],
        });
    }
    if let Some(tests) = tests {
        modules.push(Module {
            source_path: "<compiler-generated test registry>".to_owned(),
            namespace: "/core/testing/runner".to_owned(),
            destination: ModuleDestination::Application,
            items: vec![Item::generated(&test_runner(package, tests))],
        });
    }
    if uses_errors || !registry.sites.borrow().is_empty() {
        let mut support = String::new();
        emit_error_support(
            &mut support,
            has_custom_throwable,
            has_dependency,
            registry.uses_float_coercion_error.get(),
            &registry,
        );
        runtime.insert(
            0,
            GeneratedModule {
                name: "errors",
                source_files: Vec::new(),
                items: vec![Item::generated(&support)],
            },
        );
    }
    Ok(Program {
        version: crate::VERSION,
        requires_platform_support,
        requires_child_process: uses_child_process,
        requires_process_signals: uses_process_signals,
        // Async support includes Tokio-typed destructor machinery even when the
        // entrypoint is synchronous (for example, a duration-only program).
        requires_async_runtime: has_async_entry
            || has_async
            || projected_async_entry
            || has_async_finally
            || has_task_groups,
        requires_blocking_runtime: advanced_streams || uses_filesystem || uses_networking,
        requires_runtime_sync: has_async_mutable_callables || (has_async && native_cancellation),
        runtime,
        globals: (!globals.is_empty())
            .then(|| Item::generated(&globals))
            .into_iter()
            .collect(),
        modules,
    })
}
