//! Complete the raw invocation inside its planned loan, panic and error boundaries.
use super::InvocationSite;
use crate::{
    lowering::prelude::*,
    rust_interop::projection::{
        ProjectedFunction, ProjectedType, Receiver,
        native_binding::{NativeExecution, OutputConversion, native_failure},
    },
    semantics::ProjectedCallSpecialization,
};
use terrane_interface_ir::{BoundMacro, native::operations::NativeFailure};

#[derive(Clone, Copy)]
pub(super) enum MacroCompletion<'a> {
    Inline,
    ForeignResult {
        binding: BoundMacro<'a>,
        propagate_operands: bool,
    },
}

pub(super) struct Completion<'a> {
    pub(super) contract: Option<&'a FunctionContract>,
    pub(super) projected_function: Option<&'a ProjectedFunction>,
    pub(super) binding_target: Option<&'a str>,
    pub(super) specialization: Option<&'a ProjectedCallSpecialization>,
    pub(super) native_struct_view: Option<bool>,
    pub(super) native_macro: Option<MacroCompletion<'a>>,
    pub(super) callable_field: Option<super::target::CallableField>,
    pub(super) projected_interface_dispatch: bool,
    pub(super) uses_direct_native_receiver: bool,
    pub(super) producer: Option<&'a ProjectedFunction>,
    pub(super) native_owned_argument_future: bool,
}

pub(super) struct CallSetup {
    pub(super) guard: Option<String>,
    pub(super) arguments: String,
    pub(super) receiver: String,
    pub(super) inputs: String,
}
impl CallSetup {
    fn into_prefix(self) -> String {
        let mut prefix = if let Some(mut guard) = self.guard {
            guard.push_str(&self.arguments);
            guard
        } else {
            self.arguments
        };
        prefix.push_str(&self.receiver);
        prefix.push_str(&self.inputs);
        prefix
    }
}
impl Emitter<'_> {
    #[expect(
        clippy::too_many_lines,
        reason = "terminal mapping preserves nested result, guard and async completion boundaries"
    )]
    pub(super) fn complete_invocation(
        &mut self,
        site: &InvocationSite<'_>,
        completion: &Completion<'_>,
        setup: CallSetup,
        name: String,
        values: &[String],
        call: String,
    ) -> String {
        let InvocationSite { node, callee, .. } = *site;
        let Completion {
            contract,
            projected_function,
            binding_target,
            specialization,
            native_struct_view,
            native_macro,
            callable_field,
            projected_interface_dispatch,
            uses_direct_native_receiver,
            producer,
            native_owned_argument_future,
        } = *completion;
        let projected_error = projected_function.is_some_and(|f| f.error.is_some());
        let foreign_method = if native_struct_view == Some(false) {
            // Native field assembly already supplies its conversion Result.
            None
        } else if specialization.is_some_and(|specialization| specialization.direct_projected_call)
            || (contract.is_none() && uses_direct_native_receiver)
        {
            projected_function
        } else {
            contract.as_ref().and_then(|contract| {
                if projected_interface_dispatch
                    || !matches!(
                        callee.kind,
                        SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression
                    )
                {
                    return None;
                }
                projected_function
                    .filter(|method| !contract.is_static || method.enum_operation.is_some())
            })
        };
        let enum_operation = foreign_method
            .and_then(|method| method.enum_operation.as_ref())
            .filter(|operation| !matches!(operation, crate::rust_interop::projection::ProjectedEnumOperation::SelectOptionalVariant { .. }));
        let call = enum_operation
            .and_then(|operation| {
                let [receiver, _member] = callee.children.as_slice() else {
                    return None;
                };
                let applied = self
                    .class_designator(receiver)
                    .and_then(|object| object.identity.native_projection.clone())
                    .or_else(|| match self.value_type(receiver)? {
                        ValueType::Object(identity) => identity.into_native_projection(),
                        _ => None,
                    });
                let (bound_owner, _) = binding_target
                    .and_then(|path| path.rsplit_once("::"))
                    .expect("checked enum operation has a native owner target");
                let owner = applied
                    .as_deref()
                    .unwrap_or(bound_owner)
                    .replacen('<', "::<", 1);
                let receiver = if matches!(
                    operation,
                    crate::rust_interop::projection::ProjectedEnumOperation::Construct { .. }
                ) {
                    None
                } else if foreign_method
                    .is_some_and(|method| method.native_receiver() == Some(Receiver::Move))
                {
                    Some(self.consuming_native_receiver_expression(receiver))
                } else {
                    Some(self.receiver_expression(receiver))
                };
                Some(projected_enum_call(
                    operation,
                    &owner,
                    receiver.as_deref(),
                    values,
                ))
            })
            .unwrap_or(call);
        let chain_role = foreign_method
            .and_then(|method| method.chain_role)
            .or_else(|| {
                if callee.kind != SyntaxKind::Name {
                    return None;
                }
                self.package
                    .resolve_name_at(self.unit, callee.span.start, self.text(callee))
                    .and_then(|symbol| {
                        self.package
                            .projection
                            .item(&symbol.namespace, &symbol.name)
                    })
                    .and_then(|item| match &item.kind {
                        crate::rust_interop::projection::ProjectedKind::Function(function) => {
                            function.chain_role
                        }
                        _ => None,
                    })
            });
        if let Some(method) = producer {
            let call = if method.error.is_some() {
                self.wrap_foreign_method(node, callee, method, specialization, name, call)
            } else {
                call
            };
            return self.emit_native_producer(node, &setup.into_prefix(), call, method);
        }
        if matches!(
            chain_role,
            Some(
                crate::rust_interop::projection::ChainRole::Root
                    | crate::rust_interop::projection::ChainRole::Continue
            )
        ) {
            return call;
        }
        let direct_projected_call =
            specialization.is_some_and(|specialization| specialization.direct_projected_call);
        let macro_binding = match native_macro {
            Some(MacroCompletion::ForeignResult {
                binding,
                propagate_operands,
            }) => Some((binding, propagate_operands)),
            Some(MacroCompletion::Inline) | None => None,
        };
        let foreign_error = native_struct_view.is_some()
            || macro_binding.is_some()
            || (direct_projected_call && native_macro.is_none())
            || foreign_method.is_some()
            || (callee.kind == SyntaxKind::Name
                && self
                    .package
                    .resolve_name_at(self.unit, callee.span.start, self.text(callee))
                    .and_then(|symbol| symbol.identity.rsplit_once("::"))
                    .and_then(|(namespace, name)| self.package.projection.item(namespace, name))
                    .is_some_and(|item| {
                        matches!(
                            &item.kind,
                            crate::rust_interop::projection::ProjectedKind::Function(_)
                        )
                    }));
        let call = if let Some((binding, propagate_operands)) = macro_binding {
            self.wrap_native_macro(binding, &call, propagate_operands)
        } else if let Some(method) = foreign_method {
            self.wrap_foreign_method(node, callee, method, specialization, name, call)
        } else {
            call
        };
        let call = if foreign_method.is_none()
            && (contract.as_ref().is_some_and(|contract| contract.is_unsafe)
                || specialization
                    .is_some_and(|specialization| specialization.direct_projected_call)
                    && projected_function.is_some_and(|function| function.is_unsafe))
        {
            format!("unsafe {{ {call} }}")
        } else {
            call
        };
        let function_value_call = (contract.is_none() || callable_field.is_some())
            && matches!(
                self.value_type(callee),
                Some(ValueType::Function(_, _, effects)) if effects.requires_throwing_abi()
            )
            && (callee.kind == SyntaxKind::Name || callable_field.is_some());
        let dependency_contract = contract.as_ref().is_some_and(|contract| {
            !projected_interface_dispatch
                && self.package.units.iter().any(|unit| {
                    unit.source.id() == contract.span.file && unit.namespace.starts_with("/deps/")
                })
        });
        let needs_error_mapping = contract.as_ref().is_some_and(|contract| contract.throws)
            || projected_error
            || dependency_contract
            || foreign_error
            || function_value_call;
        let site = if needs_error_mapping {
            self.error_site(node)
        } else {
            String::new()
        };
        let dependency_boundary = dependency_contract
            || self
                .package
                .resolve_name_at(self.unit, callee.span.start, self.text(callee))
                .is_some_and(|symbol| symbol.identity.starts_with("/deps/"));
        let map_errors = |call: String| {
            if !needs_error_mapping {
                return call;
            }
            if foreign_error || dependency_boundary {
                self.fallible_at(&call, &site)
            } else if self.try_completion {
                format!("__terrane_traced_completion!({call}, {site})")
            } else if self.propagate_errors {
                format!("__terrane_traced_err({call}, {site})?")
            } else {
                format!("__terrane_traced({call}, {site})")
            }
        };
        let result = if contract.as_ref().is_some_and(|contract| contract.is_async)
            && matches!(self.value_type(node), Some(ValueType::Task(_, _)))
        {
            if foreign_error || dependency_boundary {
                let completed = format!("__terrane_raised_err(__terrane_future.await, {site})");
                let completed = if foreign_method.is_none()
                    && let Some(specialization) = specialization
                {
                    projected_result_expression(&completed, &specialization.projected_result)
                } else {
                    completed
                };
                if native_owned_argument_future {
                    format!("async move {{ let __terrane_future = {call}; {completed} }}")
                } else {
                    format!("{{ let __terrane_future = {call}; async move {{ {completed} }} }}")
                }
            } else {
                call
            }
        } else {
            let mapped = map_errors(call);
            if foreign_method.is_none()
                && let Some(specialization) = specialization
            {
                projected_result_expression(&mapped, &specialization.projected_result)
            } else {
                mapped
            }
        };
        let guarded = setup.guard.is_some();
        let mut prefix = setup.into_prefix();
        if guarded {
            write!(prefix, "let __terrane_call_result = {result}; ").expect("String output");
            Self::render_native_region(&prefix, "__terrane_call_result".to_owned())
        } else {
            Self::render_native_region(&prefix, result)
        }
    }

    fn wrap_native_macro(
        &self,
        binding: BoundMacro<'_>,
        call: &str,
        propagate_operands: bool,
    ) -> String {
        // Operand conversions use `?` inside this Result, but the macro still
        // controls if and how often each operand is evaluated.
        let (error, panic_conversion) = if propagate_operands {
            self.registry.uses_macro_operand_errors.set(true);
            ("crate::TerraneMacroError", ".into()")
        } else {
            ("crate::TerraneForeignError", "")
        };
        if self.package.profile.panic == crate::package::PanicProfile::Abort {
            return format!("(|| -> Result<_, {error}> {{ Ok({call}) }})()");
        }
        let path = binding.path();
        let (crate_name, member) = crate::rust_ir::rust_callable_origin(path)
            .expect("bound expression macro has a dependency-qualified Rust path");
        let dependency = self
            .package
            .projection
            .package_for_rust_crate(&crate_name)
            .unwrap_or(&crate_name);
        format!(
            "std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<_, {error}> {{ Ok({call}) }})).unwrap_or_else(|payload| Err(crate::__terrane_dependency_panic(payload, {dependency:?}, {member:?}){panic_conversion}))"
        )
    }

    pub(in crate::lowering::emitter) fn lower_native_await(
        &mut self,
        node: &SyntaxNode,
        discard_output: bool,
    ) -> Option<String> {
        let plan = self.unit.checked_native_await_at(node.span)?;
        let operand = crate::semantics::ungrouped_expression(
            node.children.last().expect("checked native await operand"),
        );
        let owner = if operand.kind == SyntaxKind::Name {
            self.moved_name(operand)
        } else {
            self.expression(operand)
        };
        let failure = native_failure(plan.result_error.as_deref(), plan.error_optional_depth);
        let unwind = self.package.profile.panic != crate::package::PanicProfile::Abort;
        let pin = if plan.future_is_pinned_box {
            "std::convert::identity"
        } else {
            "Box::pin"
        };
        let invocation = || {
            let future = "std::future::IntoFuture::into_future(__terrane_await_owner)";
            if plan.future_is_pinned_box {
                format!("__terrane_await({future}).await")
            } else {
                format!("__terrane_await(Box::pin({future})).await")
            }
        };
        let converted = (!discard_output).then(|| {
            let projected = match (failure, &plan.projected_result) {
                (NativeFailure::OptionalResult(_), ProjectedType::Optional(inner)) => {
                    inner.as_ref()
                }
                _ => &plan.projected_result,
            };
            projected_result_expression("value", projected)
        });
        let result = if !unwind && matches!(failure, NativeFailure::Infallible) {
            let invocation = invocation();
            converted.map_or_else(
                || format!("let _ = {invocation};"),
                |converted| format!("let value = {invocation}; {converted}"),
            )
        } else {
            let (crate_name, member) = crate::rust_ir::rust_callable_origin(&plan.rust_path)
                .expect("checked await has a dependency-qualified Rust origin");
            let dependency = self
                .package
                .projection
                .package_for_rust_crate(&crate_name)
                .unwrap_or(&crate_name);
            let mapped = if unwind {
                // Pass the owner itself so conversion and polling are both
                // caught; constructing the owner stays in the caller.
                let mapped = self.map_native_failure(
                    failure,
                    "output",
                    converted.as_deref(),
                    dependency,
                    &member,
                    true,
                );
                format!(
                    "match __terrane_await(crate::__terrane_dependency_into_future_unwind(__terrane_await_owner, {pin})).await {{ Ok(output) => {mapped}, Err(payload) => Err(crate::__terrane_dependency_panic(payload, {dependency:?}, {member:?})) }}"
                )
            } else {
                self.map_native_failure(
                    failure,
                    &invocation(),
                    converted.as_deref(),
                    dependency,
                    &member,
                    true,
                )
            };
            self.fallible(mapped, node)
        };
        Some(format!(
            "{{ let __terrane_await_owner = {owner}; {result} }}"
        ))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the native failure ABI and panic boundary wrap the same invocation"
    )]
    fn wrap_foreign_method(
        &mut self,
        node: &SyntaxNode,
        callee: &SyntaxNode,
        method: &ProjectedFunction,
        specialization: Option<&ProjectedCallSpecialization>,
        name: String,
        call: String,
    ) -> String {
        let callable_head = callee.type_designator_head().unwrap_or(callee);
        let verified_path = self
            .unit
            .checked_native_call_at(node.span)
            .and_then(|checked| checked.target_path.as_deref());
        let (dependency, member) = if callable_head.kind == SyntaxKind::Name {
            let member = verified_path.or(method.native_path.as_deref()).map_or_else(
                || {
                    method
                        .native_owner
                        .as_deref()
                        .map_or_else(|| name, |owner| format!("{owner}::{}", method.name))
                },
                str::to_owned,
            );
            let (crate_name, member) = crate::rust_ir::rust_callable_origin(&member)
                .unwrap_or_else(|| ("dependency".to_owned(), member));
            let dependency = self
                .package
                .resolve_name_at(
                    self.unit,
                    callable_head.span.start,
                    self.text(callable_head),
                )
                .and_then(|symbol| {
                    self.package
                        .projection
                        .dependency_for_namespace(&symbol.namespace)
                        .map(|dependency| dependency.package.as_str())
                })
                .or_else(|| self.package.projection.package_for_rust_crate(&crate_name))
                .map_or(crate_name, str::to_owned);
            (dependency, member)
        } else {
            let native_path = verified_path.or(method.native_path.as_deref()).map_or_else(
                || {
                    let owner = method
                        .native_owner
                        .clone()
                        .or_else(|| {
                            self.projected_receiver_identity(&callable_head.children[0])
                                .and_then(|identity| {
                                    self.package
                                        .projection
                                        .foreign_rust_path(&identity.namespace, &identity.name)
                                        .map(str::to_owned)
                                })
                        })
                        .unwrap_or_else(|| "dependency::ForeignType".to_owned());
                    format!("{owner}::{}", method.name)
                },
                str::to_owned,
            );
            let (crate_name, member) = crate::rust_ir::rust_callable_origin(&native_path)
                .unwrap_or_else(|| {
                    (
                        native_path
                            .split("::")
                            .next()
                            .unwrap_or("dependency")
                            .trim()
                            .to_owned(),
                        native_path,
                    )
                });
            let dependency = self
                .package
                .projection
                .package_for_rust_crate(&crate_name)
                .map_or(crate_name, str::to_owned);
            (dependency, member)
        };
        let call = if method.is_unsafe {
            format!("unsafe {{ {call} }}")
        } else {
            call
        };
        let execution = method.native_execution();
        let failure = method.native_failure();
        let invocation = match execution {
            NativeExecution::IntoFuture { .. } => {
                "std::future::IntoFuture::into_future(__terrane_call).await".to_owned()
            }
            NativeExecution::Future => "__terrane_call.await".to_owned(),
            NativeExecution::Immediate => call.clone(),
        };
        let discarded_unit = execution == NativeExecution::Immediate
            && matches!(failure, NativeFailure::Infallible)
            && self.discarded_call == Some(node.span);
        let unwind_call = if discarded_unit {
            format!("{{ let _ = {call}; }}")
        } else {
            call.clone()
        };
        let caught = match execution {
            NativeExecution::IntoFuture { .. } => "crate::__terrane_dependency_await_unwind(std::future::IntoFuture::into_future(__terrane_call)).await".to_owned(),
            NativeExecution::Future => "crate::__terrane_dependency_await_unwind(__terrane_call).await".to_owned(),
            NativeExecution::Immediate => format!(
                "std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<_, crate::TerraneForeignError> {{ Ok({unwind_call}) }}))"
            ),
        };
        let projected_result = specialization.map_or(&method.result, |specialization| {
            &specialization.projected_result
        });
        let converted = if let (NativeFailure::OptionalResult(_), ProjectedType::Optional(inner)) =
            (failure, projected_result)
        {
            projected_result_expression("value", inner)
        } else if discarded_unit {
            "()".to_owned()
        } else if self.borrowed_native_leaf_exit == Some(node.span)
            && matches!(
                projected_result.native_output(),
                OutputConversion::CopyBorrowedLeaf
            )
        {
            "value".to_owned()
        } else {
            projected_result_expression("value", projected_result)
        };
        let invocation = if self.package.profile.panic == crate::package::PanicProfile::Abort {
            invocation
        } else if execution != NativeExecution::Immediate {
            format!(
                "{caught}.map_err(|payload| crate::__terrane_dependency_panic(payload, {dependency:?}, {member:?}))?"
            )
        } else {
            format!(
                "match {caught} {{ Ok(result) => result?, Err(payload) => return Err(crate::__terrane_dependency_panic(payload, {dependency:?}, {member:?})) }}"
            )
        };
        let mapped = self.map_native_failure(
            failure,
            &invocation,
            (!discarded_unit).then_some(converted.as_str()),
            &dependency,
            &member,
            method.scoped_await.is_some(),
        );
        // Keep future construction in the caller's loan region, but pin the
        // native Future before capturing it in the completion wrapper.
        if method.scoped_await.is_some() {
            return if self.package.profile.panic == crate::package::PanicProfile::Abort {
                format!("{{ let __terrane_call = Box::pin({call}); async move {{ {mapped} }} }}")
            } else {
                format!(
                    "{{ let __terrane_constructed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {call})).map(Box::pin); async move {{ let __terrane_call = __terrane_constructed.map_err(|payload| crate::__terrane_dependency_panic(payload, {dependency:?}, {member:?}))?; {mapped} }} }}"
                )
            };
        }
        match execution {
            NativeExecution::Future | NativeExecution::IntoFuture { deferred: true } => {
                format!("{{ let __terrane_call = {call}; Box::pin(async move {{ {mapped} }}) }}")
            }
            NativeExecution::IntoFuture { deferred: false } => {
                format!("{{ let __terrane_call = {call}; async {{ {mapped} }}.await }}")
            }
            NativeExecution::Immediate => {
                format!("(|| -> Result<_, crate::TerraneForeignError> {{ {mapped} }})()")
            }
        }
    }

    fn map_native_failure(
        &self,
        failure: NativeFailure<Option<&str>>,
        invocation: &str,
        converted: Option<&str>,
        dependency: &str,
        member: &str,
        display_proven: bool,
    ) -> String {
        if matches!(failure, NativeFailure::Infallible) {
            return converted.map_or_else(
                || format!("{{ let _ = {invocation}; Ok::<_, crate::TerraneForeignError>(()) }}"),
                |converted| format!(
                    "{{ let value = {invocation}; Ok::<_, crate::TerraneForeignError>({converted}) }}"
                ),
            );
        }
        let projected_error_identity = failure.error_type().and_then(|rust_path| {
            self.package
                .projection
                .projected_error_identity(rust_path)
                .map(|(namespace, name)| (format!("{namespace}::{name}"), name.to_owned()))
        });
        let (error_kind, error_message) = projected_error_identity.map_or_else(
                || {
                    (
                        "TERRANE_DEPENDENCY_ERROR".to_owned(),
                        format!(
                            "format!(\"Rust dependency `{{}}` member `{{}}` failed: {{error}}\", {dependency:?}, {member:?})"
                        ),
                    )
                },
                |(identity, name)| {
                    let descriptor = self.registry.register_descriptor(&identity, &name);
                    (
                        format!("DescriptorId({descriptor})"),
                        if display_proven {
                            "::std::string::ToString::to_string(&error)"
                        } else {
                            "error.to_string()"
                        }
                        .to_owned(),
                    )
                },
            );
        let error = format!(
            "Err(crate::TerraneForeignError(crate::TerraneError::custom_raised(crate::{error_kind}, {error_message}, crate::TERRANE_NO_SITE)))"
        );
        match (failure, converted) {
            (NativeFailure::OptionalResult(_), Some(converted)) => format!(
                "match {invocation} {{ None => Ok(None), Some(Ok(value)) => Ok(Some({converted})), Some(Err(error)) => {error} }}"
            ),
            (NativeFailure::OptionalResult(_), None) => format!(
                "match {invocation} {{ None | Some(Ok(_)) => Ok(()), Some(Err(error)) => {error} }}"
            ),
            (NativeFailure::Result(_), converted) => {
                let (pattern, output) = converted.map_or(("_", "()"), |value| ("value", value));
                format!(
                    "match {invocation} {{ Ok({pattern}) => Ok({output}), Err(error) => {error} }}"
                )
            }
            (NativeFailure::Infallible, _) => unreachable!("infallible result handled above"),
        }
    }
}
#[expect(
    clippy::too_many_lines,
    reason = "enum construction and extraction keep their mirrored field mapping visible together"
)]
fn projected_enum_call(
    operation: &crate::rust_interop::projection::ProjectedEnumOperation,
    owner: &str,
    receiver: Option<&str>,
    values: &[String],
) -> String {
    match operation {
        crate::rust_interop::projection::ProjectedEnumOperation::SelectOptionalVariant {
            ..
        } => {
            unreachable!("optional variant selection has a scoped receiver")
        }
        crate::rust_interop::projection::ProjectedEnumOperation::Construct {
            variant,
            unit,
            conversion,
            payload,
            ..
        } => {
            if *unit {
                return format!("{owner}::{variant}");
            }
            if let Some(payload) = payload {
                let bindings = (0..payload.fields.len())
                    .map(|index| format!("field_{index}"))
                    .collect::<Vec<_>>();
                let body = match payload.style {
                    crate::rust_interop::projection::ProjectedEnumPayloadStyle::Tuple => {
                        format!("{owner}::{variant}({})", bindings.join(", "))
                    }
                    crate::rust_interop::projection::ProjectedEnumPayloadStyle::Struct => {
                        let fields = payload
                            .fields
                            .iter()
                            .zip(&bindings)
                            .map(|(field, binding)| format!("r#{field}: {binding}"))
                            .collect::<Vec<_>>()
                            .join(", ");
                        format!("{owner}::{variant} {{ {fields} }}")
                    }
                };
                let binding = if bindings.is_empty() {
                    "()".to_owned()
                } else {
                    format!("({},)", bindings.join(", "))
                };
                return format!(
                    "{{ let {binding} = ({}).terrane_into_fields(); {body} }}",
                    values[0]
                );
            }
            let arguments = values
                .iter()
                .map(|value| match conversion {
                    crate::rust_interop::projection::ProjectedEnumPayloadConversion::Into => {
                        format!("({value}).into()")
                    }
                    _ => value.clone(),
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("{owner}::{variant}({arguments})")
        }
        crate::rust_interop::projection::ProjectedEnumOperation::VariantName {
            variants,
            exhaustive,
        } => {
            let receiver = receiver.expect("enum inspection has a receiver");
            let mut arms = variants
                .iter()
                .map(|variant| format!("{owner}::{variant} {{ .. }} => {variant:?}.to_owned()"))
                .collect::<Vec<_>>();
            if !exhaustive {
                arms.push("_ => \"unknown\".to_owned()".to_owned());
            }
            format!("match &{receiver} {{ {} }}", arms.join(", "))
        }
        crate::rust_interop::projection::ProjectedEnumOperation::Extract {
            variant,
            conversion,
            payload_rust_type,
            payload,
        } => {
            let receiver = receiver.expect("enum extraction has a receiver");
            if let Some(payload) = payload {
                let bindings = (0..payload.fields.len())
                    .map(|index| format!("field_{index}"))
                    .collect::<Vec<_>>();
                let pattern = match payload.style {
                    crate::rust_interop::projection::ProjectedEnumPayloadStyle::Tuple => {
                        format!("{owner}::{variant}({})", bindings.join(", "))
                    }
                    crate::rust_interop::projection::ProjectedEnumPayloadStyle::Struct => {
                        let fields = payload
                            .fields
                            .iter()
                            .zip(&bindings)
                            .map(|(field, binding)| format!("r#{field}: {binding}"))
                            .collect::<Vec<_>>()
                            .join(", ");
                        format!("{owner}::{variant} {{ {fields} }}")
                    }
                };
                let constructor = enum_payload_constructor_name(payload_rust_type);
                return format!(
                    "match {receiver} {{ {pattern} => Some({constructor}({})), _ => None }}",
                    bindings.join(", ")
                );
            }
            let value = match conversion {
                crate::rust_interop::projection::ProjectedEnumPayloadConversion::Identity
                | crate::rust_interop::projection::ProjectedEnumPayloadConversion::Into => {
                    "value".to_owned()
                }
                crate::rust_interop::projection::ProjectedEnumPayloadConversion::AsRefString => {
                    format!("<{payload_rust_type} as AsRef<str>>::as_ref(&value).to_owned()")
                }
                crate::rust_interop::projection::ProjectedEnumPayloadConversion::AsRefBytes => {
                    format!("<{payload_rust_type} as AsRef<[u8]>>::as_ref(&value).to_vec()")
                }
                crate::rust_interop::projection::ProjectedEnumPayloadConversion::DerefString => {
                    format!("<{payload_rust_type} as std::ops::Deref>::deref(&value).to_owned()")
                }
                crate::rust_interop::projection::ProjectedEnumPayloadConversion::DerefBytes => {
                    format!("<{payload_rust_type} as std::ops::Deref>::deref(&value).to_vec()")
                }
            };
            format!("match {receiver} {{ {owner}::{variant}(value) => Some({value}), _ => None }}")
        }
    }
}
