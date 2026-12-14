use std::{collections::BTreeMap, fmt::Write as _};

use crate::{
    ScalarType,
    checked_program::{CheckedFunction, walk::find_node_by_span},
    lowering::{
        borrowed_input_callable::AsyncLoanAbi,
        emitter::Emitter,
        helpers::{
            function_name, rust_generic_parameter_declarations, rust_name,
            rust_reference_element_type, rust_value_type, union_type_name_for_span,
        },
    },
    semantics::{
        ClosureWrites, FunctionContract, InvocationMode, ParameterContract, ValueType,
        binding_requires_mutable_storage, binding_storage_is_replaced, binding_store_value_is_read,
        class_has_concrete_field_loans,
    },
    syntax::{SyntaxKind, SyntaxNode},
};

#[path = "function_loan_signature.rs"]
mod function_loan_signature;
pub(super) use function_loan_signature::LoanSignature;

fn contains_unsafe_call(node: &SyntaxNode) -> bool {
    node.kind == SyntaxKind::UnsafeRustBlock
        || crate::syntax::call_is_unsafe(node)
        || node.children.iter().any(contains_unsafe_call)
}

impl Emitter<'_> {
    pub(in crate::lowering::emitter) fn function(&mut self, function: CheckedFunction<'_>) {
        let contract = function.contract;
        if self.unit.bundled
            && self.unit.namespace == "/core/streams"
            && self.registry.simple_standard_streams
            && (contract.is_async || contract.name == "make-read-buffer")
        {
            return;
        }
        self.emit_function_as(function, None, None);
    }

    pub(in crate::lowering::emitter) fn local_function(&mut self, function: CheckedFunction<'_>) {
        let outer_completion = std::mem::replace(&mut self.try_completion, false);
        let outer_loop = std::mem::replace(&mut self.in_loop, false);
        let outer_continue = self.continue_label.take();
        let outer_break = self.break_label.take();
        let outer_error = self.current_error.take();
        let outer_closure_depth = std::mem::replace(&mut self.closure_depth, 0);
        let outer_ranges = std::mem::take(&mut self.bounded_integer_ranges);
        let outer_list_borrows = std::mem::take(&mut self.list_append_borrows);
        let outer_captures = std::mem::take(&mut self.async_mutable_captures);
        let outer_fresh_lists = std::mem::take(&mut self.fresh_empty_lists);
        self.function(function);
        self.try_completion = outer_completion;
        self.in_loop = outer_loop;
        self.continue_label = outer_continue;
        self.break_label = outer_break;
        self.current_error = outer_error;
        self.closure_depth = outer_closure_depth;
        self.bounded_integer_ranges = outer_ranges;
        self.list_append_borrows = outer_list_borrows;
        self.async_mutable_captures = outer_captures;
        self.fresh_empty_lists = outer_fresh_lists;
    }

    fn consuming_method_needs_mutable_self(&self, node: &SyntaxNode) -> bool {
        fn rooted_in_this(emitter: &Emitter<'_>, node: &SyntaxNode) -> bool {
            if node.kind == SyntaxKind::GroupExpression {
                return node
                    .children
                    .first()
                    .is_some_and(|child| rooted_in_this(emitter, child));
            }
            if node.kind == SyntaxKind::Name {
                return emitter.text(node) == "this";
            }
            node.kind == SyntaxKind::MemberExpression
                && node
                    .children
                    .first()
                    .is_some_and(|receiver| rooted_in_this(emitter, receiver))
        }
        if node.kind == SyntaxKind::Assignment
            && node
                .children
                .first()
                .is_some_and(|target| rooted_in_this(self, target))
        {
            return true;
        }
        if node.kind == SyntaxKind::UnaryExpression
            && self.unary_operator(node).as_deref() == Some("move")
            && node
                .children
                .last()
                .is_some_and(|operand| rooted_in_this(self, operand))
        {
            return true;
        }
        if node.kind == SyntaxKind::CallExpression
            && node.children.first().is_some_and(|callee| {
                let mut callee = callee;
                while matches!(
                    callee.kind,
                    SyntaxKind::GroupExpression
                        | SyntaxKind::TypeExpression
                        | SyntaxKind::AppliedType
                ) {
                    let Some(inner) = callee.children.first() else {
                        return false;
                    };
                    callee = inner;
                }
                let [receiver, member] = callee.children.as_slice() else {
                    return false;
                };
                if callee.kind != SyntaxKind::MemberExpression || !rooted_in_this(self, receiver) {
                    return false;
                }
                let mut receiver = receiver;
                while receiver.kind == SyntaxKind::GroupExpression {
                    let Some(inner) = receiver.children.first() else {
                        return false;
                    };
                    receiver = inner;
                }
                let Some(value_type) = self.value_type(receiver) else {
                    return false;
                };
                match crate::semantics::member_invocation_mode_at(
                    self.package,
                    self.unit,
                    receiver,
                    &value_type,
                    self.text(member),
                ) {
                    InvocationMode::Mutable => true,
                    InvocationMode::Consuming => {
                        receiver.kind == SyntaxKind::MemberExpression
                            && crate::semantics::field_access_transfers(
                                self.package,
                                self.unit,
                                receiver,
                                true,
                            )
                            .expect("field transfer must be validated before lowering")
                    }
                    InvocationMode::Shared => false,
                }
            })
        {
            return true;
        }
        node.children
            .iter()
            .any(|child| self.consuming_method_needs_mutable_self(child))
    }

    pub(super) fn object_method(
        &mut self,
        function: CheckedFunction<'_>,
        name_override: Option<&str>,
    ) {
        let contract = function.contract;
        let receiver = if contract.name == "destruct" {
            if contract.is_async {
                "mut self: &mut Self"
            } else {
                "&mut self"
            }
        } else {
            match contract.written_invocation_mode {
                InvocationMode::Consuming
                    if self.consuming_method_needs_mutable_self(function.syntax) =>
                {
                    "mut self"
                }
                InvocationMode::Consuming => "self",
                InvocationMode::Mutable => "&mut self",
                InvocationMode::Shared => "&self",
            }
        };
        self.emit_function_as(function, Some(receiver), name_override);
    }

    pub(super) fn object_shared_async_method(&mut self, function: CheckedFunction<'_>) {
        let previous = std::mem::replace(&mut self.shared_async_receiver, true);
        let name = format!(
            "__terrane_shared_async_{}",
            function_name(self.package, function.contract)
        );
        let receiver = "__terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone";
        self.emit_function_as(function, Some(receiver), Some(&name));
        self.shared_async_receiver = previous;
    }

    pub(super) fn object_static_method(&mut self, function: CheckedFunction<'_>) {
        self.emit_function_as(
            function,
            None,
            Some(&format!(
                "terrane_static_{}",
                rust_name(&function.contract.name)
            )),
        );
    }

    fn emit_select_cursors(&mut self, function_span: crate::Span) {
        let selections = self
            .unit
            .selections
            .iter()
            .filter(|selection| {
                self.unit
                    .enclosing_function_spans
                    .get(&selection.span.start)
                    .copied()
                    .flatten()
                    == Some(function_span)
            })
            .map(|selection| selection.span.start)
            .collect::<Vec<_>>();
        for selection_start in selections {
            self.line(&format!(
                "let mut __terrane_select_cursor_{selection_start} = 0usize;"
            ));
        }
    }

    fn native_lender_signature_type(&self, value_type: &ValueType) -> Option<String> {
        let ValueType::Object(identity) = value_type else {
            return None;
        };
        let item = self
            .package
            .projection
            .item(&identity.namespace, &identity.name)?;
        let crate::rust_interop::projection::ProjectedKind::ForeignType {
            native_view_type,
            generic_parameters,
            ..
        } = &item.kind
        else {
            return None;
        };
        let native = identity
            .native_projection
            .as_deref()
            .filter(|native| {
                crate::rust_ir::rust_lifetimes(native)
                    .iter()
                    .any(|lifetime| lifetime != "'static")
            })
            .or(native_view_type.as_deref())?;
        let lifetimes = crate::rust_ir::rust_lifetimes(native);
        if !lifetimes.iter().any(|lifetime| lifetime != "'static") {
            return None;
        }
        let replacements = generic_parameters
            .iter()
            .map(|parameter| &parameter.name)
            .zip(&identity.type_arguments)
            .chain(identity.native_arguments.iter())
            .map(|(name, ty)| (name.clone(), rust_value_type(self.package, ty.clone())))
            .collect();
        let mut native = crate::rust_ir::instantiate_rust_generics(native, &replacements);
        for lifetime in lifetimes
            .iter()
            .filter(|lifetime| lifetime.as_str() != "'static")
        {
            native = native.replace(lifetime, "'a");
        }
        Some(
            self.package
                .projection
                .canonical_native_type(&native)
                .into_owned(),
        )
    }

    pub(in crate::lowering::emitter) fn invocation_scoped_type_generics(
        &self,
        node: &SyntaxNode,
        rust_type: &str,
        lifetimes: &[String],
    ) -> Vec<String> {
        let mut declarations = Vec::new();
        if node.kind == SyntaxKind::CallExpression
            && self.unit.selected_expression_types.contains_key(&(
                node.span.file,
                node.span.start,
                node.span.end,
            ))
            && let Some(callee) = node.children.first()
            && let Some(function) =
                self.projected_function_for_call(callee, crate::syntax::call_is_unsafe(node))
        {
            declarations.extend(
                function
                    .generic_parameters
                    .iter()
                    .filter(|parameter| {
                        rust_type
                            .split(|character: char| {
                                !character.is_ascii_alphanumeric() && character != '_'
                            })
                            .any(|token| token == parameter.name)
                    })
                    .map(|parameter| {
                        (
                            parameter.name.clone(),
                            parameter
                                .rust_bounds
                                .iter()
                                .map(|bound| {
                                    lifetimes.iter().enumerate().fold(
                                        bound.clone(),
                                        |bound, (index, lifetime)| {
                                            let binder = format!("for<{lifetime}>");
                                            let marker =
                                                format!("__terrane_lifetime_binder_{index}");
                                            bound
                                                .replace(&binder, &marker)
                                                .replace(lifetime, "'view")
                                                .replace(&marker, &binder)
                                        },
                                    )
                                })
                                .collect::<Vec<_>>(),
                        )
                    }),
            );
        }
        for child in &node.children {
            declarations.extend(
                self.invocation_scoped_type_generics(child, rust_type, lifetimes)
                    .into_iter()
                    .map(|declaration| {
                        if let Some((name, bounds)) = declaration.split_once(':') {
                            (
                                name.trim().to_owned(),
                                bounds
                                    .split(" + ")
                                    .map(str::trim)
                                    .map(str::to_owned)
                                    .collect(),
                            )
                        } else {
                            (declaration, Vec::new())
                        }
                    }),
            );
        }
        let mut merged =
            std::collections::BTreeMap::<String, std::collections::BTreeSet<String>>::new();
        for (name, bounds) in declarations {
            merged.entry(name).or_default().extend(bounds);
        }
        if !lifetimes.is_empty() {
            for bounds in merged.values_mut() {
                bounds.insert("'view".to_owned());
            }
        }
        merged
            .into_iter()
            .map(|(name, bounds)| {
                if bounds.is_empty() {
                    name
                } else {
                    format!(
                        "{name}: {}",
                        bounds.into_iter().collect::<Vec<_>>().join(" + ")
                    )
                }
            })
            .collect()
    }
    fn parameter_needs_shared_storage(&self, parameter: &ParameterContract) -> bool {
        self.reference_owner_uses_shared_storage(parameter.span)
            && (parameter.variadic
                || !matches!(
                    parameter.value_type,
                    Some(
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    )
                ))
    }

    fn emit_unused_parameters(&mut self, contract: &FunctionContract) {
        let unused_parameters = contract
            .parameters
            .iter()
            .filter(|parameter| {
                !binding_store_value_is_read(self.package, parameter.span, parameter.span)
            })
            .map(|parameter| {
                format!(
                    "&{}",
                    self.parameter_source_name(&parameter.name, parameter.span)
                )
            })
            .collect::<Vec<_>>();
        match unused_parameters.as_slice() {
            [] => {}
            [parameter] => self.line(&format!("let _ = {parameter};")),
            parameters => self.line(&format!("let _ = ({});", parameters.join(", "))),
        }
    }

    fn local_loan_carrier(&self, parameter: &ParameterContract, ty: &ValueType) -> bool {
        parameter.mutable
            && matches!(ty, ValueType::Object(id) if class_has_concrete_field_loans(self.package, id))
    }

    fn mutable_parameter_storage(
        &self,
        parameter: &ParameterContract,
        binding_type: Option<&ValueType>,
    ) -> bool {
        parameter.mutable
            && !binding_type.is_some_and(|ty| self.local_loan_carrier(parameter, ty))
            && !self.parameter_needs_shared_storage(parameter)
            && !self.unit.completion_capture_slots.contains(&parameter.span)
            && (!matches!(binding_type, Some(ValueType::SharedReference(_)))
                || binding_storage_is_replaced(
                    self.package,
                    self.binding_storage(),
                    parameter.span,
                    ClosureWrites::Include,
                    false,
                ))
    }

    fn emit_parameter_carriers(&mut self, contract: &FunctionContract) {
        for parameter in &contract.parameters {
            let shared = self.parameter_needs_shared_storage(parameter);
            let flow_type = self.unit.flow_binding_types.get(&parameter.span);
            let slot = self.unit.completion_capture_slots.contains(&parameter.span);
            let Some(source_type) = parameter.binding_value_type() else {
                continue;
            };
            let union_arm = match flow_type {
                Some(ValueType::Union(arms)) => arms.iter().position(|arm| arm == &source_type),
                _ => None,
            };
            if slot {
                let name = self.storage_name_at(&parameter.name, parameter.span);
                let source = self.parameter_source_name(&parameter.name, parameter.span);
                let carrier = if let Some(index) = union_arm {
                    format!(
                        "{}::Arm{index}({source})",
                        union_type_name_for_span(parameter.span)
                    )
                } else {
                    source
                };
                let binding = self
                    .unit
                    .typed_bindings
                    .iter()
                    .find(|binding| binding.span == parameter.span);
                let ty = binding.map_or_else(
                    || rust_value_type(self.package, source_type.clone()),
                    |binding| {
                        self.binding_rust_type(
                            binding,
                            self.binding_scalar_storage_type(binding),
                            false,
                        )
                    },
                );
                let ty = if union_arm.is_some() {
                    union_type_name_for_span(parameter.span)
                } else {
                    ty
                };
                if shared {
                    self.line(&format!(
                        "let mut {name}: Option<std::sync::Arc<TerraneSharedCell<{ty}>>> = Some(std::sync::Arc::new(TerraneSharedCell::new({carrier})));"
                    ));
                } else {
                    self.line(&format!("let mut {name}: Option<{ty}> = Some({carrier});"));
                }
                continue;
            }
            if !shared && !matches!(flow_type, Some(ValueType::Union(_))) {
                // A by-value receiver can retain shorter local loans. Give its
                // storage a fresh inferred lifetime before borrowing it mutably.
                if self.local_loan_carrier(parameter, &source_type) {
                    let name = self.parameter_source_name(&parameter.name, parameter.span);
                    let ty = rust_value_type(self.package, source_type);
                    self.line(&format!("let mut {name}: {ty} = {name};"));
                }
                continue;
            }
            let name = self.storage_name_at(&parameter.name, parameter.span);
            let source = self.parameter_source_name(&parameter.name, parameter.span);
            if shared {
                let value = if let Some(index) = union_arm {
                    let carrier = union_type_name_for_span(parameter.span);
                    format!("{carrier}::Arm{index}({source})")
                } else {
                    source
                };
                self.line(&format!(
                    "let {name} = std::sync::Arc::new(TerraneSharedCell::new({value}));"
                ));
            } else if let Some(index) = union_arm {
                let carrier = union_type_name_for_span(parameter.span);
                self.line(&format!(
                    "let mut {name}: {carrier} = {carrier}::Arm{index}({source});"
                ));
            }
        }
    }
    #[expect(
        clippy::too_many_lines,
        reason = "function lowering preserves one ordered signature and body pipeline"
    )]
    pub(in crate::lowering::emitter) fn emit_function_as(
        &mut self,
        function: CheckedFunction<'_>,
        receiver: Option<&str>,
        name_override: Option<&str>,
    ) {
        let node = function.syntax;
        let contract = function.contract;
        self.fresh_empty_lists.clear();

        let mut return_type = self
            .current_object
            .as_ref()
            .and_then(|object| contract.effective_static_result(object))
            .or_else(|| contract.return_type.clone());
        if matches!(
            return_type,
            Some(ValueType::InvocationScopedNative {
                concrete: false,
                ..
            })
        ) {
            return_type = self
                .unit
                .invocation_scoped_function_results
                .get(&(contract.span.file, contract.span.start, contract.span.end))
                .cloned();
        }
        let reference_lender = self
            .unit
            .reference_return_lenders
            .get(&(contract.span.file, contract.span.start, contract.span.end))
            .copied();
        let scoped_lifetime = if let Some(ValueType::InvocationScopedNative {
            rust_type,
            lifetimes,
            ..
        }) = &mut return_type
        {
            let result_lifetime = if reference_lender.is_some() {
                "'a"
            } else {
                "'view"
            };
            for lifetime in lifetimes
                .iter()
                .filter(|lifetime| lifetime.as_str() != "'static")
            {
                *rust_type = rust_type.replace(lifetime, result_lifetime);
            }
            Some(result_lifetime)
        } else {
            None
        };
        let scoped_type_generics = return_type
            .as_ref()
            .and_then(|return_type| match return_type {
                ValueType::InvocationScopedNative {
                    rust_type,
                    lifetimes,
                    ..
                } => Some(self.invocation_scoped_type_generics(node, rust_type, lifetimes)),
                _ => None,
            })
            .unwrap_or_default();
        let loan_signature = LoanSignature::new(
            self.package,
            receiver.and(self.current_object.as_ref()),
            contract,
            return_type.as_ref(),
            reference_lender,
        );
        let function_generics = {
            let mut generics = loan_signature.generics(reference_lender.is_some());
            if scoped_lifetime == Some("'view") {
                generics.push("'view".to_owned());
            }
            generics.extend(scoped_type_generics);
            generics.extend(rust_generic_parameter_declarations(
                self.package,
                &contract.generic_parameters,
            ));
            if generics.is_empty() {
                String::new()
            } else {
                format!("<{}>", generics.join(", "))
            }
        };
        if contract.is_unsafe || contains_unsafe_call(node) {
            self.line("#[allow(unsafe_code)]");
        }
        if receiver.is_none()
            && contract.owner.is_none()
            && (contract.name != "main"
                || self.package.artifact == crate::package::ArtifactKind::DynamicLibrary)
            && !self.unit.bundled
            && !self.package.function_is_referenced(contract.span)
        {
            self.line("#[allow(dead_code)]");
        }
        if contract.name == "destruct" && contract.is_async {
            self.line("#[allow(unused_mut)]");
        }
        self.line_start();
        let name =
            name_override.map_or_else(|| function_name(self.package, contract), str::to_owned);
        let async_main = contract.is_async && contract.name == "main" && receiver.is_none();
        write!(
            self.output,
            "{}{}{}fn {name}{}(",
            if contract.owner.is_some() || (receiver.is_none() && self.unit.bundled) {
                "pub "
            } else {
                ""
            },
            if contract.is_async && !async_main {
                "async "
            } else {
                ""
            },
            if contract.is_unsafe { "unsafe " } else { "" },
            function_generics,
        )
        .unwrap();
        if let Some(receiver) = receiver {
            self.output.push_str(loan_signature.receiver(receiver));
        }
        for (index, parameter) in contract.parameters.iter().enumerate() {
            if receiver.is_some() || index != 0 {
                self.output.push_str(", ");
            }
            let binding_type = parameter.binding_value_type();
            let native_mutable_reference =
                matches!(binding_type, Some(ValueType::MutableReference(_)));
            let mutable_storage = self.mutable_parameter_storage(parameter, binding_type.as_ref());
            let outer_lifetime = if reference_lender == Some(index) {
                "'a "
            } else if scoped_lifetime == Some("'view") {
                "'view "
            } else {
                ""
            };
            let named_type = binding_type.as_ref().and_then(|parameter| {
                loan_signature.parameter_type(self.package, parameter, index, outer_lifetime)
            });
            let ty = match (named_type, &binding_type, reference_lender == Some(index)) {
                (Some(named_type), _, _) => named_type,
                (_, Some(ValueType::MutableReference(item)), _) => format!(
                    "&{outer_lifetime}mut {}",
                    rust_reference_element_type(self.package, item),
                ),
                (_, Some(ValueType::Reference(item)), _) if !outer_lifetime.is_empty() => format!(
                    "&{outer_lifetime}{}",
                    rust_reference_element_type(self.package, item),
                ),
                (_, Some(value_type), true) => self
                    .native_lender_signature_type(value_type)
                    .unwrap_or_else(|| rust_value_type(self.package, value_type.clone())),
                _ => binding_type.map_or_else(
                    || "i128".to_owned(),
                    |value_type| rust_value_type(self.package, value_type),
                ),
            };
            let ty = if self.borrows_text_parameter(contract, index) {
                "&str".to_owned()
            } else {
                ty
            };
            let mutable = if mutable_storage && !native_mutable_reference {
                "mut "
            } else {
                ""
            };
            let name = self.parameter_source_name(&parameter.name, parameter.span);
            write!(self.output, "{mutable}{name}: {ty}").unwrap();
        }
        self.output.push(')');
        let function_errors = contract.throws && contract.name != "main";
        if function_errors
            || return_type
                .as_ref()
                .is_some_and(|ty| *ty != ValueType::Scalar(ScalarType::None))
        {
            let result = return_type.clone().map_or_else(
                || "()".to_owned(),
                |value_type| {
                    if let Some(ty) = loan_signature.result_type(self.package, &value_type) {
                        return ty;
                    }
                    match value_type {
                        ValueType::Reference(item) if reference_lender.is_some() => {
                            format!("&'a {}", rust_reference_element_type(self.package, &item))
                        }
                        ValueType::MutableReference(item) if reference_lender.is_some() => {
                            format!(
                                "&'a mut {}",
                                rust_reference_element_type(self.package, &item)
                            )
                        }
                        ValueType::InvocationScopedNative { rust_type, .. } => rust_type,
                        value_type if reference_lender.is_some() => self
                            .native_lender_signature_type(&value_type)
                            .unwrap_or_else(|| rust_value_type(self.package, value_type)),
                        value_type => rust_value_type(self.package, value_type),
                    }
                },
            );
            if function_errors {
                write!(self.output, " -> Result<{result}, TerraneError>").unwrap();
            } else {
                write!(self.output, " -> {result}").unwrap();
            }
        }
        if let Some(bound) = loan_signature.receiver_contents_bound() {
            write!(self.output, " where {bound}").unwrap();
        }
        let block = function.body;
        let body_is_empty = block.is_none_or(|block| block.syntax().children.is_empty());
        if body_is_empty && contract.parameters.is_empty() && !async_main && !function_errors {
            self.output.push_str(" {}\n");
            return;
        }
        if async_main && body_is_empty && contract.parameters.is_empty() {
            self.output.push_str(" {\n");
            self.indent += 1;
            self.line("__terrane_run(async move {});");
            self.indent -= 1;
            self.line("}");
            return;
        }
        self.output.push_str(" {\n");
        if async_main {
            self.indent += 1;
            self.line("__terrane_run(async move {");
        }
        let outer_return_type = std::mem::replace(&mut self.return_type, return_type);
        let outer_function_errors = std::mem::replace(&mut self.function_errors, function_errors);
        let outer_propagation = std::mem::replace(&mut self.propagate_errors, function_errors);
        let outer_function = self.current_function.replace(format!(
            "{}::{}",
            self.unit.namespace.trim_end_matches('/'),
            contract.name
        ));
        let borrowed_key = self.borrows_text_parameter(contract, 0);
        let materialize_key = borrowed_key && {
            let parameter = &contract.parameters[0];
            self.parameter_needs_shared_storage(parameter)
                || self.unit.completion_capture_slots.contains(&parameter.span)
                || matches!(
                    self.unit.flow_binding_types.get(&parameter.span),
                    Some(ValueType::Union(_))
                )
                || self.unit.typed_bindings.iter().any(|binding| {
                    binding.span == parameter.span && self.binding_is_reference_owner(binding)
                })
        };
        let outer_borrowed_key = std::mem::replace(
            &mut self.borrowed_interpolation_key,
            (borrowed_key && !materialize_key).then(|| contract.parameters[0].span),
        );
        let outer_parameter_types = std::mem::replace(
            &mut self.parameter_types,
            contract
                .parameters
                .iter()
                .filter_map(|parameter| {
                    parameter
                        .binding_value_type()
                        .map(|value_type| (parameter.name.clone(), value_type))
                })
                .collect(),
        );
        let previous_active_bindings = std::mem::take(&mut self.active_function_bindings);
        self.activate_function_bindings(contract);
        let previous_local_functions = std::mem::take(&mut self.active_local_functions);
        let local_functions = function.local_functions();
        self.active_local_functions = local_functions
            .iter()
            .map(|function| function.syntax.span)
            .collect();
        self.indent += 1;
        let group_frame = contract.is_async
            && self.unit.typed_bindings.iter().any(|binding| {
                binding.scope == Some(contract.span)
                    && matches!(binding.value_type, ValueType::TaskGroup(_))
            });
        if group_frame {
            self.line("__terrane_group_frame(async move {");
            self.indent += 1;
        }
        if materialize_key {
            // A source reference needs a stable String owner, not the borrowed
            // text ABI. Materialize once before ordinary parameter carriers.
            let parameter = &contract.parameters[0];
            let name = self.parameter_source_name(&parameter.name, parameter.span);
            self.line(&format!("let {name} = {name}.to_owned();"));
        }
        for function in local_functions {
            self.local_function(function);
        }
        self.emit_parameter_carriers(contract);
        self.emit_function_storage(contract);
        self.emit_unused_parameters(contract);
        self.emit_select_cursors(contract.span);
        if let Some(block) = block {
            self.block(block);
        }
        if function_errors
            && contract
                .return_type
                .clone()
                .is_none_or(|ty| ty == ValueType::Scalar(ScalarType::None))
            && block.is_none_or(crate::checked_program::CheckedBlock::may_fall_through)
        {
            self.line("Ok(())");
        }
        if group_frame {
            self.indent -= 1;
            self.line("}).await");
        }
        self.active_function_bindings = previous_active_bindings;
        self.active_local_functions = previous_local_functions;
        self.return_type = outer_return_type;
        self.function_errors = outer_function_errors;
        self.propagate_errors = outer_propagation;
        self.parameter_types = outer_parameter_types;
        self.borrowed_interpolation_key = outer_borrowed_key;
        self.current_function = outer_function;
        self.indent -= 1;
        if async_main {
            self.line("});");
            self.indent -= 1;
        }
        self.line("}");
    }

    // Branch and protected-region planning query the same declaration for
    // each store. Keep its typed record in the existing active-slot index.
    fn activate_function_bindings(&mut self, contract: &FunctionContract) {
        for binding in &self.unit.typed_bindings {
            if binding.scope != Some(contract.span)
                || matches!(binding.name.as_str(), "self" | "this")
            {
                continue;
            }
            if contract.parameters.iter().any(|p| p.span == binding.span)
                && !matches!(
                    self.unit.flow_binding_types.get(&binding.span),
                    Some(ValueType::Union(_))
                )
                && !self.unit.completion_capture_slots.contains(&binding.span)
            {
                continue;
            }
            self.active_function_bindings
                .entry(binding.span)
                .or_insert(binding);
        }
    }

    fn emit_function_storage(&mut self, contract: &FunctionContract) {
        let unit = self.unit;
        for binding in &unit.typed_bindings {
            let key = (binding.span.file, binding.span.start, binding.span.end);
            if !self.active_function_bindings.contains_key(&binding.span)
                || (self.shared_async_receiver
                    && unit
                        .field_observations
                        .shared_async
                        .fields
                        .contains_key(&binding.span))
                || contract
                    .parameters
                    .iter()
                    .any(|parameter| parameter.span == binding.span)
                || unit
                    .flow_binding_ids
                    .get(&key)
                    .is_some_and(|identity| *identity != binding.span)
                || !self.binding_storage().has_flow_slot(binding.span)
            {
                continue;
            }
            let name = self.binding_storage_name(binding);
            let ty = if matches!(self.flow_binding_type(binding), ValueType::Task(_, _))
                && self.task_binding_is_heterogeneous(binding)
            {
                Some(self.task_binding_rust_type(binding))
            } else if matches!(self.flow_binding_type(binding), ValueType::Task(_, _)) {
                None
            } else {
                Some(self.binding_rust_type(
                    binding,
                    self.binding_scalar_storage_type(binding),
                    self.reference_backed(binding),
                ))
            };
            if self.binding_may_be_unassigned(binding) {
                if let Some(ty) = &ty {
                    self.line(&format!("let mut {name}: Option<{ty}> = None;"));
                } else {
                    self.line(&format!("let mut {name} = None;"));
                }
            } else {
                let requires_mutable = if crate::semantics::binding_stores_are_independent(
                    self.package,
                    unit,
                    binding,
                ) {
                    false
                } else if self.reference_backed(binding) {
                    binding_storage_is_replaced(
                        self.package,
                        self.binding_storage(),
                        binding.span,
                        self.local_binding_closure_writes(),
                        true,
                    )
                } else {
                    binding_requires_mutable_storage(
                        self.package,
                        self.binding_storage(),
                        binding.span,
                        false,
                        self.local_binding_closure_writes(),
                    )
                };
                let mutable = if requires_mutable { "mut " } else { "" };
                if let Some(ty) = &ty {
                    self.line(&format!("let {mutable}{name}: {ty};"));
                } else {
                    self.line(&format!("let {mutable}{name};"));
                }
            }
            // A holder may be initialized on the only arm that reaches a
            // later read. Give each split borrow its owner's lexical scope,
            // but initialize it only when the owner is actually stored.
            if let Some(fields) = unit.field_observations.borrows.get(&binding.span) {
                let repeated = binding_storage_is_replaced(
                    self.package,
                    self.binding_storage(),
                    binding.span,
                    self.local_binding_closure_writes(),
                    true,
                );
                let mutable = if repeated { "mut " } else { "" };
                for (field, _) in fields {
                    self.line(&format!("let {mutable}__terrane_field_{};", field.start));
                }
            }
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "closure ownership, contracts, captures, and body lowering form one emission path"
    )]
    pub(in crate::lowering::emitter) fn anonymous_function(
        &mut self,
        function: CheckedFunction<'_>,
    ) -> String {
        let node = function.syntax;
        let contract = function.contract;
        let (mut captures, mut invocation_captures, mutable_captures) =
            self.anonymous_function_captures(node, contract);
        let parameter_layout = contract
            .parameters
            .iter()
            .map(|parameter| {
                let binding_type = parameter.binding_value_type();
                let native_mutable_reference =
                    matches!(binding_type, Some(ValueType::MutableReference(_)));
                let mutable_storage =
                    self.mutable_parameter_storage(parameter, binding_type.as_ref());
                let ty = match binding_type {
                    Some(ValueType::MutableReference(item)) if native_mutable_reference => {
                        format!("&mut {}", rust_reference_element_type(self.package, &item))
                    }
                    Some(value_type) => rust_value_type(self.package, value_type),
                    None => "i128".to_owned(),
                };
                let mutable = if mutable_storage && !native_mutable_reference {
                    "mut "
                } else {
                    ""
                };
                (
                    format!(
                        "{mutable}{}",
                        self.parameter_source_name(&parameter.name, parameter.span)
                    ),
                    ty,
                )
            })
            .collect::<Vec<_>>();
        let parameters = parameter_layout
            .iter()
            .map(|(name, ty)| format!("{name}: {ty}"))
            .collect::<Vec<_>>()
            .join(", ");
        let parameter_names = parameter_layout
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>();
        let parameter_types = parameter_layout
            .iter()
            .map(|(_, ty)| ty.clone())
            .collect::<Vec<_>>();
        let tuple_pattern = match parameter_names.as_slice() {
            [] => "()".to_owned(),
            [name] => format!("({name},)"),
            _ => format!("({})", parameter_names.join(", ")),
        };
        let tuple_type = match parameter_types.as_slice() {
            [] => "()".to_owned(),
            [ty] => format!("({ty},)"),
            _ => format!("({})", parameter_types.join(", ")),
        };
        let stateful_parameters = format!("{tuple_pattern}: {tuple_type}");
        let result = contract
            .return_type
            .clone()
            .unwrap_or(ValueType::Scalar(ScalarType::None));
        let result_type = if contract.throws {
            format!(
                "Result<{}, TerraneError>",
                rust_value_type(self.package, result.clone())
            )
        } else {
            rust_value_type(self.package, result.clone())
        };
        let outer_output = std::mem::take(&mut self.output);
        let outer_completion = std::mem::replace(&mut self.try_completion, false);
        let outer_loop = std::mem::replace(&mut self.in_loop, false);
        let outer_continue = self.continue_label.take();
        let outer_break = self.break_label.take();
        let outer_error = self.current_error.take();
        let outer_indent = self.indent;
        let outer_return_type = self.return_type.replace(result.clone());
        let outer_function_errors = std::mem::replace(&mut self.function_errors, contract.throws);
        let outer_propagation = std::mem::replace(&mut self.propagate_errors, contract.throws);
        let outer_borrowed_key = self.borrowed_interpolation_key.take();
        let outer_parameter_types = std::mem::replace(
            &mut self.parameter_types,
            contract
                .parameters
                .iter()
                .filter_map(|parameter| {
                    parameter
                        .binding_value_type()
                        .map(|ty| (parameter.name.clone(), ty))
                })
                .collect(),
        );
        let outer_async_mutable_captures =
            std::mem::replace(&mut self.async_mutable_captures, mutable_captures);
        let outer_fresh_empty_lists = std::mem::take(&mut self.fresh_empty_lists);
        let outer_active_bindings = std::mem::take(&mut self.active_function_bindings);
        let outer_active_local_functions = std::mem::take(&mut self.active_local_functions);
        self.closure_depth += 1;
        self.indent = outer_indent + 1;
        self.emit_select_cursors(contract.span);
        if let Some(block) = function.body {
            self.activate_function_bindings(contract);
            let local_functions = function.local_functions();
            self.active_local_functions = local_functions
                .iter()
                .map(|function| function.syntax.span)
                .collect();
            for function in local_functions {
                self.local_function(function);
            }
            self.emit_parameter_carriers(contract);
            self.emit_function_storage(contract);
            self.emit_unused_parameters(contract);
            self.block(block);
            if result == ValueType::Scalar(ScalarType::None) && block.may_fall_through() {
                self.line(if contract.throws { "Ok(())" } else { "()" });
            }
        }
        self.closure_depth -= 1;
        self.try_completion = outer_completion;
        self.in_loop = outer_loop;
        self.continue_label = outer_continue;
        self.break_label = outer_break;
        self.current_error = outer_error;
        let body = std::mem::replace(&mut self.output, outer_output);
        self.indent = outer_indent;
        self.return_type = outer_return_type;
        self.function_errors = outer_function_errors;
        self.propagate_errors = outer_propagation;
        self.parameter_types = outer_parameter_types;
        self.borrowed_interpolation_key = outer_borrowed_key;
        self.async_mutable_captures = outer_async_mutable_captures;
        self.fresh_empty_lists = outer_fresh_empty_lists;
        self.active_function_bindings = outer_active_bindings;
        self.active_local_functions = outer_active_local_functions;
        let invocation_guard =
            if contract.is_async && contract.written_invocation_mode == InvocationMode::Mutable {
                self.registry.uses_async_invocation_gate.set(true);
                captures.push_str("let __terrane_invocation = TerraneAsyncInvocationGate::new(); ");
                invocation_captures
                    .push_str("let __terrane_invocation = __terrane_invocation.share(); ");
                "let _invocation = __terrane_invocation.enter().await;\n"
            } else {
                ""
            };
        let borrowed_environment =
            contract.borrows_environment(self.unit, &self.unit.typed_bindings);
        if contract.is_async {
            let inputs = contract
                .parameters
                .iter()
                .filter_map(ParameterContract::callable_type)
                .collect::<Vec<_>>();
            let effects = crate::semantics::CallableEffects {
                borrowed_environment,
                ..crate::semantics::CallableEffects::from_contract(contract)
            };
            let result = crate::semantics::ElementType::new(result.clone());
            if let Some(abi) = AsyncLoanAbi::new(self.package, &inputs, &result, &effects) {
                let ty = abi.rust_type(
                    self.package,
                    &inputs,
                    &result,
                    contract.task_transferability,
                    &effects,
                );
                let closure = abi.closure(
                    &ty,
                    parameter_names.into_iter(),
                    &format!(
                        "{invocation_captures}Box::pin(async move {{\n{invocation_guard}{body}{}}}) as _",
                        "    ".repeat(outer_indent),
                    ),
                );
                return format!("{{ {captures}{closure} }}");
            }
        }
        let borrowed_inputs_constructor = if contract.is_async {
            None
        } else {
            let inputs = contract
                .parameters
                .iter()
                .filter_map(crate::semantics::ParameterContract::callable_type)
                .collect::<Vec<_>>();
            self.registry.borrowed_input_constructor(
                &inputs,
                contract.written_invocation_mode,
                borrowed_environment,
            )
        };
        let constructor = if let Some(constructor) = borrowed_inputs_constructor.as_deref() {
            constructor
        } else if borrowed_environment {
            match contract.written_invocation_mode {
                InvocationMode::Shared => "std::boxed::Box::new",
                InvocationMode::Mutable => {
                    self.registry.uses_borrowed_mutable_callable.set(true);
                    "TerraneBorrowedMutableCallable::new"
                }
                InvocationMode::Consuming => {
                    self.registry.uses_borrowed_consuming_callable.set(true);
                    "TerraneBorrowedConsumingCallable::new"
                }
            }
        } else {
            match contract.written_invocation_mode {
                InvocationMode::Shared => "std::sync::Arc::new",
                InvocationMode::Mutable => {
                    self.registry.uses_mutable_callable.set(true);
                    "TerraneMutableCallable::new"
                }
                InvocationMode::Consuming => {
                    self.registry.uses_consuming_callable.set(true);
                    "TerraneConsumingCallable::new"
                }
            }
        };
        let closure_parameters = if contract.written_invocation_mode == InvocationMode::Shared {
            parameters
        } else {
            stateful_parameters
        };
        if contract.is_async {
            let lifetime = if borrowed_environment { " + '_" } else { "" };
            let send = crate::lowering::helpers::future_send_bound(contract.task_transferability);
            format!(
                "{{ {captures}{constructor}(move |{closure_parameters}| -> std::pin::Pin<Box<dyn Future<Output = {result_type}>{send}{lifetime}>> {{ {invocation_captures}Box::pin(async move {{\n{invocation_guard}{body}{}}}) }}) }}",
                "    ".repeat(outer_indent)
            )
        } else {
            format!(
                "{{ {captures}{constructor}(move |{closure_parameters}| -> {result_type} {{\n{body}{}}}) }}",
                "    ".repeat(outer_indent)
            )
        }
    }

    fn capture_borrows_lexical_reference(&self, binding: &crate::semantics::TypedBinding) -> bool {
        matches!(
            binding.value_type,
            ValueType::Reference(_) | ValueType::MutableReference(_)
        ) && self
            .unit
            .reference_provenance
            .get(&(binding.span.start, binding.span.end))
            .is_some_and(|provenance| !self.reference_owner_uses_shared_storage(provenance.owner))
    }

    fn capture_needs_mut(
        &self,
        node: &SyntaxNode,
        binding: &crate::semantics::TypedBinding,
    ) -> bool {
        !matches!(binding.value_type, ValueType::MutableReference(_))
            && (!matches!(binding.value_type, ValueType::SharedReference(_))
                || crate::semantics::binding_storage_is_written_in(
                    self.package,
                    self.unit,
                    binding.span,
                    node.span,
                ))
            && crate::semantics::binding_span_is_mutated_in(
                self.package,
                self.unit,
                node,
                binding.span,
                true,
                crate::semantics::ClosureWrites::Include,
            )
    }

    fn anonymous_function_captures(
        &self,
        node: &SyntaxNode,
        contract: &FunctionContract,
    ) -> (String, String, BTreeMap<String, Option<crate::Span>>) {
        let mut captures = String::new();
        let mut invocation_captures = String::new();
        let mut mutable_captures = BTreeMap::new();
        for capture in &contract.captures {
            let binding = self.unit.typed_bindings.iter().rev().find(|binding| {
                binding.name == *capture && binding.is_visible_at(self.source.id(), node.span.start)
            });
            let name = binding.map_or_else(
                || rust_name(capture),
                |binding| self.binding_storage_name(binding).to_owned(),
            );
            let mutable = if contract.written_invocation_mode != InvocationMode::Shared
                && binding.is_some_and(|binding| self.capture_needs_mut(node, binding))
            {
                "mut "
            } else {
                ""
            };
            let source = if capture == "this" { "self" } else { &name };
            let snapshot_method = if binding
                .is_some_and(|binding| Some(binding.span) == self.borrowed_interpolation_key)
            {
                "to_owned"
            } else if self
                .async_mutable_captures
                .get(capture)
                .is_some_and(|span| *span == binding.map(|binding| binding.span))
            {
                "snapshot"
            } else {
                "clone"
            };
            let transfer =
                binding.is_some_and(|binding| self.value_type_owns_resource(&binding.value_type));
            let borrowed =
                binding.is_some_and(|binding| self.capture_borrows_lexical_reference(binding));
            let borrowed_shared_callable = binding.is_some_and(|binding| {
                matches!(&binding.value_type, ValueType::Function(_, _, effects)
                    if effects.borrowed_environment && effects.modes.written == InvocationMode::Shared)
            });
            if borrowed_shared_callable {
                write!(captures, "let {name} = &*{source}; ")
                    .expect("writing to a String cannot fail");
                continue;
            }
            let borrowed_mutable = borrowed
                && matches!(
                    binding.map(|binding| &binding.value_type),
                    Some(ValueType::MutableReference(_))
                );
            if contract.is_async && contract.written_invocation_mode == InvocationMode::Mutable {
                self.registry.uses_async_mutable_state.set(true);
                mutable_captures.insert(capture.clone(), binding.map(|binding| binding.span));
                write!(
                    captures,
                    "let {name} = TerraneAsyncMutableState::new({source}.{snapshot_method}()); "
                )
                .expect("writing to a String cannot fail");
                write!(invocation_captures, "let {name} = {name}.share(); ")
                    .expect("writing to a String cannot fail");
                continue;
            }
            if transfer || borrowed {
                // Repeatable captures borrow the exclusive handle, not move it.
                let reborrow = if borrowed_mutable {
                    match contract.written_invocation_mode {
                        InvocationMode::Shared => "&*",
                        InvocationMode::Mutable => "&mut *",
                        InvocationMode::Consuming => "",
                    }
                } else {
                    ""
                };
                write!(captures, "let {mutable}{name} = {reborrow}{source}; ")
                    .expect("writing to a String cannot fail");
            } else {
                write!(
                    captures,
                    "let {mutable}{name} = {source}.{snapshot_method}(); "
                )
                .expect("writing to a String cannot fail");
            }
            if borrowed_mutable && contract.written_invocation_mode == InvocationMode::Mutable {
                write!(invocation_captures, "let mut {name} = &mut *{name}; ")
                    .expect("writing to a String cannot fail");
            } else if borrowed_mutable && contract.written_invocation_mode == InvocationMode::Shared
            {
                write!(invocation_captures, "let {name} = &*{name}; ")
                    .expect("writing to a String cannot fail");
            } else if borrowed {
                write!(invocation_captures, "let {mutable}{name} = {name}; ")
                    .expect("writing to a String cannot fail");
            } else {
                write!(
                    invocation_captures,
                    "let {mutable}{name} = {name}.clone(); "
                )
                .expect("writing to a String cannot fail");
            }
        }
        (captures, invocation_captures, mutable_captures)
    }

    pub(in crate::lowering::emitter) fn block(
        &mut self,
        block: crate::checked_program::CheckedBlock<'_>,
    ) {
        use crate::lowering::emitter::branch_storage::Observation;
        let inherited = self.branch_initializers.len();
        for index in 0..inherited {
            let plan = self.branch_initializers[index];
            let body = block.syntax().span;
            if plan.target == body
                || matches!(plan.observer, Observation::Sibling(site) if body == site)
            {
                let node = find_node_by_span(&self.unit.tree.root, plan.statement)
                    .expect("planned loan prefix");
                let statement = crate::checked_program::CheckedStmt::new(node, self.unit);
                if plan.target == body
                    && !matches!(plan.observer, Observation::None)
                    && !matches!(
                        statement.kind,
                        crate::checked_program::stmt::StmtKind::Call { .. }
                    )
                {
                    let binding = self
                        .unit
                        .typed_bindings
                        .iter()
                        .find(|binding| binding.span == plan.statement)
                        .expect("planned loan storage");
                    self.line(&format!("let {};", self.binding_storage_name(binding)));
                }
                self.statement(statement);
            }
        }
        self.plan_branch_initializers(block);
        let mut statements = block.statements().enumerate();
        while let Some((index, statement)) = statements.next() {
            if self.branch_initializers[inherited..].iter().any(|plan| {
                plan.statement == statement.original.span
                    && !matches!(plan.observer, Observation::Original)
            }) {
                continue;
            }
            let rest = &block.syntax().children[index + 1..];
            if let Some(consumed) = self.emit_discarded_loan(statement, rest) {
                statements.nth(consumed - 1);
            } else {
                self.statement(statement);
            }
        }
        self.branch_initializers.truncate(inherited);
    }
}
