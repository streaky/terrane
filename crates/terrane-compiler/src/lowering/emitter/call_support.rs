use super::super::prelude::*;
use crate::checked_program::expr::AdaptiveIntegerArithmetic;

impl<'a> Emitter<'a> {
    pub(super) fn fallible(&self, call: impl AsRef<str>, node: &SyntaxNode) -> String {
        self.fallible_at(call.as_ref(), &self.error_site(node))
    }

    pub(super) fn fallible_at(&self, call: &str, site: &str) -> String {
        if self.try_completion {
            self.completion_result("raised", "fresh_error", call, site)
        } else if self.propagate_errors {
            format!("__terrane_raised_err({call}, {site})?")
        } else {
            format!("__terrane_raised({call}, {site})")
        }
    }

    pub(super) fn traced_at(&self, call: &str, site: &str) -> String {
        if self.try_completion {
            self.completion_result("traced", "trace_error", call, site)
        } else if self.propagate_errors {
            format!("__terrane_traced_err({call}, {site})?")
        } else {
            format!("__terrane_traced({call}, {site})")
        }
    }

    fn completion_result(&self, macro_stem: &str, map: &str, call: &str, site: &str) -> String {
        if self.completion_label.is_none() {
            return format!("__terrane_{macro_stem}_completion!({call}, {site})");
        }
        let exit = self.completion_error(&format!("__terrane_{map}(error, {site})"));
        format!("match {call} {{ Ok(value) => value, Err(error) => {{ {exit}; }} }}")
    }

    pub(super) fn error_site(&self, node: &SyntaxNode) -> String {
        let function = self
            .current_function
            .as_deref()
            .unwrap_or(self.unit.namespace.as_str());
        let site =
            self.registry
                .register_site(&self.unit.source_path, function, self.source, node.span);
        let (line, column) = self.source.line_column(node.span.start);
        let (end_line, end_column) = self.source.line_column(node.span.end);
        let comment = format!(
            "{}:{line}:{column}-{end_line}:{end_column}",
            self.unit.source_path
        );
        format!("__terrane_comment!({site}, {comment:?})")
    }

    pub(super) fn numeric_destination(
        &mut self,
        node: &SyntaxNode,
        source: ScalarType,
        destination: ScalarType,
    ) -> String {
        let value = self
            .namespace_scalar_place(node)
            .unwrap_or_else(|| self.receiver_expression(node));
        self.numeric_destination_value(node, &value, source, destination)
    }

    pub(super) fn numeric_destination_value(
        &self,
        node: &SyntaxNode,
        value: &str,
        source: ScalarType,
        destination: ScalarType,
    ) -> String {
        if destination == ScalarType::Int {
            if matches!(source, ScalarType::Float32 | ScalarType::Float64) {
                let helper = if source == ScalarType::Float32 {
                    "exact_int_f32"
                } else {
                    "exact_int_f64"
                };
                return self.fallible(format!("terrane_int_support::{helper}({value})"), node);
            }
            return if source == ScalarType::Uint128 {
                format!("terrane_int_support::adaptive(&({value}))")
            } else {
                format!("terrane_int_support::Int::from(({value}) as i128)")
            };
        }
        if source == ScalarType::Int && destination.is_integer() {
            return self.fallible(
                format!(
                    "terrane_int_support::coerce::<{}>(&({value}))",
                    rust_type(destination)
                ),
                node,
            );
        }
        if source == ScalarType::Int {
            let helper = if destination == ScalarType::Float32 {
                "exact_f32"
            } else {
                "exact_f64"
            };
            return self.fallible(format!("terrane_int_support::{helper}(&({value}))"), node);
        }
        if source.is_integer() && destination.is_integer() {
            if integer_range_contains(destination, source) {
                return format!("(({value}) as {})", rust_type(destination));
            }
            let conversion = self.fallible(
                format!(
                    "{}::try_from(source_value).map_err(|_| terrane_int_support::ArithmeticError::conversion_overflow(&source_value, \"{source}\", \"{destination}\", \"the value is outside the destination range\"))",
                    rust_type(destination)
                ),
                node,
            );
            return format!("{{ let source_value = {value}; {conversion} }}");
        }
        if source == ScalarType::Float32 && destination == ScalarType::Float64 {
            return format!("(({value}) as f64)");
        }
        if source.is_integer() {
            if exact_integer_float_widening(source, destination)
                || self.bounded_float_conversion_is_exact(node, destination)
            {
                return format!("(({value}) as {})", rust_type(destination));
            }
            let helper = if destination == ScalarType::Float32 {
                "exact_fixed_f32"
            } else {
                "exact_fixed_f64"
            };
            return self.fallible(format!("terrane_int_support::{helper}({value})"), node);
        }
        if destination.is_integer() {
            let helper = if source == ScalarType::Float32 {
                "exact_from_f32"
            } else {
                "exact_from_f64"
            };
            return self.fallible(
                format!(
                    "terrane_int_support::{helper}::<{}>({value})",
                    rust_type(destination)
                ),
                node,
            );
        }
        let conversion = self.fallible(
            "Err(terrane_int_support::ArithmeticError::conversion_overflow(&source_value, \"float64\", \"float32\", \"the floating value is not exactly representable\"))",
            node,
        );
        format!(
            "{{ let source_value = {value}; let converted = source_value as f32; if (converted as f64) == source_value {{ converted }} else {{ {conversion} }} }}"
        )
    }

    pub(super) fn append_utf8_ranges(
        &mut self,
        receiver: &SyntaxNode,
        arguments: &SyntaxNode,
        output: &SyntaxNode,
        delimiter: &SyntaxNode,
        separator: &SyntaxNode,
        accepts: &SyntaxNode,
    ) -> String {
        use crate::rust_interop::projection::ProjectedType;

        let (setup, bytes) = if let Some(leaf) =
            self.lower_borrowed_native_leaf(receiver, &ProjectedType::BorrowedBytes)
        {
            (String::new(), leaf)
        // An arbitrary predicate must not run while holding a shared byte guard.
        } else if self.receiver_needs_live_guard(receiver)
            || self.native_read_needs_snapshot(receiver, arguments, false, false)
        {
            (
                String::new(),
                format!("&({})", self.read_snapshot(receiver)),
            )
        } else {
            self.operand_reference_parts(receiver, false)
        };
        let output = self.expression_as(output, ValueType::Scalar(ScalarType::String));
        let delimiter = self.expression_as(delimiter, ValueType::Scalar(ScalarType::Uint8));
        let separator = self.borrowed_string_literal(separator).unwrap_or_else(|| {
            format!(
                "&({})",
                self.expression_as(separator, ValueType::Scalar(ScalarType::String))
            )
        });
        let accepts = if let Some(contract) = self
            .contract_for_call(accepts, false)
            .filter(|contract| {
                contract.owner.is_none()
                    && contract.captures.is_empty()
                    && contract.generic_parameters.is_empty()
                    && !contract.is_async
                    && !self.contract_requires_throwing_abi(contract, false)
                    && contract.return_type == Some(ValueType::Scalar(ScalarType::Bool))
                    && matches!(contract.parameters.as_slice(), [parameter]
                        if !parameter.optional
                            && parameter.binding_value_type() == Some(ValueType::Scalar(ScalarType::Uint8)))
            })
        {
            function_name(self.package, contract)
        } else {
            let value = self.expression_as(accepts, crate::semantics::byte_range_predicate_type());
            format!("{{ let predicate = {value}; move |byte| predicate(byte) }}")
        };
        format!(
            "{{ {setup} terrane_string_support::append_utf8_ranges({bytes}, {output}, {delimiter}, {separator}, {accepts}) }}"
        )
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn string_call(
        &mut self,
        node: &SyntaxNode,
        arguments: &SyntaxNode,
    ) -> Option<String> {
        let selection = string_call_selection(self.source, node)?;
        let subject = find_node_by_span(&self.unit.tree.root, selection.receiver)
            .expect("selected string receiver belongs to this syntax tree");
        if !matches!(
            self.receiver_value_type(subject),
            Some(ValueType::Scalar(ScalarType::String | ScalarType::Bytes))
        ) {
            return None;
        }
        let family = selection.family.source_name();
        let child = selection.child.as_str();
        let owned_decode = if family == "decode"
            && self.value_type(subject) == Some(ValueType::Scalar(ScalarType::Bytes))
        {
            let subject = crate::semantics::ungrouped_expression(subject);
            (subject.kind == SyntaxKind::UnaryExpression
                && self.unary_operator(subject).as_deref() == Some("move"))
            .then(|| self.expression(subject))
        } else {
            None
        };
        let borrowed_native_decode = if family == "decode" && owned_decode.is_none() {
            self.lower_borrowed_native_leaf(
                subject,
                &crate::rust_interop::projection::ProjectedType::BorrowedBytes,
            )
        } else {
            None
        };
        let direct_decode = owned_decode.is_some() || borrowed_native_decode.is_some();
        let prior_read_guards = self.borrowed_receiver_overrides.len();
        let mut guard_setup = String::new();
        self.prepare_read_guards(
            std::iter::once(subject).filter(|_| !direct_decode).chain(
                arguments
                    .children
                    .iter()
                    .map(|argument| argument.children.last().unwrap_or(argument)),
            ),
            &mut guard_setup,
        );
        let competing_guard = !self.has_read_guard(subject)
            && arguments.children.iter().any(|argument| {
                self.contains_guarded_read(argument.children.last().unwrap_or(argument))
            });
        let snapshot_receiver = !direct_decode
            && self.native_read_needs_snapshot(subject, arguments, competing_guard, false);
        let (receiver_setup, receiver) =
            if let Some(value) = owned_decode.as_ref().or(borrowed_native_decode.as_ref()) {
                let name = self.fresh_read_binding_name("decode_receiver");
                (format!("let {name} = {value}; "), name)
            } else if let Some(parts) = self.throwable_text_parts(subject, snapshot_receiver) {
                parts
            } else if snapshot_receiver {
                let value = self.read_snapshot(subject);
                let name = self.fresh_read_binding_name("string_receiver");
                (format!("let {name} = {value}; "), name)
            } else {
                self.borrowed_receiver_parts(subject)
            };
        let mut setup = if direct_decode || snapshot_receiver {
            format!("{receiver_setup}{guard_setup}")
        } else {
            format!("{guard_setup}{receiver_setup}")
        };
        let mut values = Vec::with_capacity(arguments.children.len());
        for (index, argument) in arguments.children.iter().enumerate() {
            let operand = argument.children.last().unwrap_or(argument);
            let value_type = self.receiver_value_type(operand);
            let name = format!("__terrane_string_argument_{index}");
            let literal = self.borrowed_string_literal(operand);
            let snapshot = self.native_read_needs_snapshot(operand, arguments, false, false);
            let expression = if let Some(literal) = literal {
                literal
            } else if let Some((owner_setup, text)) = self.throwable_text_parts(operand, snapshot) {
                setup.push_str(&owner_setup);
                text
            } else if matches!(
                value_type,
                Some(
                    ValueType::Scalar(ScalarType::String | ScalarType::Bytes) | ValueType::List(_)
                )
            ) && ((!self.receiver_needs_live_guard(operand)
                && self.read_borrow_is_stable_in(operand, arguments))
                || self.has_read_guard(operand))
            {
                let (owner_setup, reference) = self.operand_reference_parts(operand, false);
                setup.push_str(&owner_setup);
                reference
            } else {
                self.receiver_expression(operand)
            };
            write!(setup, "let {name} = {expression}; ").expect("writing to a String cannot fail");
            values.push(
                if value_type == Some(ValueType::Scalar(ScalarType::String)) {
                    format!("std::convert::AsRef::<str>::as_ref(&({name}))")
                } else {
                    name
                },
            );
        }
        let result = match (family, child) {
            ("trim", "default") => {
                format!("terrane_string_support::trim(&({receiver}))")
            }
            ("trim", mode @ ("start" | "end")) => {
                let helper = if mode == "start" {
                    "trim_start"
                } else {
                    "trim_end"
                };
                let pattern = values
                    .first()
                    .map_or_else(|| "None".to_owned(), |value| format!("Some(&({value}))"));
                format!("terrane_string_support::{helper}(&({receiver}), {pattern})")
            }
            ("contains", "default") => format!("({receiver}).contains({})", values[0]),
            ("contains", "start") => format!("({receiver}).starts_with({})", values[0]),
            ("contains", "end") => format!("({receiver}).ends_with({})", values[0]),
            ("find", "default") => {
                format!(
                    "terrane_string_support::find(&({receiver}), &({}))",
                    values[0]
                )
            }
            ("find", "all") => {
                format!(
                    "terrane_string_support::find_all(&({receiver}), &({}))",
                    values[0]
                )
            }
            ("find", "count") => format!(
                "terrane_int_support::Int::from(terrane_string_support::find_all(&({receiver}), &({})).len() as i128)",
                values[0]
            ),
            ("upper", mode) => {
                let helper = match mode {
                    "default" => "upper",
                    "first" => "upper_first",
                    "words" => "upper_words",
                    _ => unreachable!(),
                };
                format!("terrane_string_support::{helper}(&({receiver}))")
            }
            ("lower", mode) => {
                let helper = match mode {
                    "default" => "lower",
                    "first" => "lower_first",
                    _ => unreachable!(),
                };
                format!("terrane_string_support::{helper}(&({receiver}))")
            }
            ("case-fold", _) => format!("terrane_string_support::case_fold(&({receiver}))"),
            ("normalise", form) => {
                format!("terrane_string_support::normalise(&({receiver}), {form:?})")
            }
            ("split", _) => {
                format!(
                    "terrane_string_support::split(&({receiver}), &({}))",
                    values[0]
                )
            }
            ("replace", _) => {
                let argument_nodes = arguments
                    .children
                    .iter()
                    .map(|argument| argument.children.last().unwrap_or(argument))
                    .collect::<Vec<_>>();
                let first_type = self.value_type(argument_nodes[0]);
                let second_type = self.value_type(argument_nodes[1]);
                if first_type == Some(ValueType::Scalar(ScalarType::String)) {
                    format!(
                        "terrane_string_support::replace(&({receiver}), &({}), &({}))",
                        values[0], values[1]
                    )
                } else if second_type == Some(ValueType::Scalar(ScalarType::String)) {
                    format!(
                        "terrane_string_support::replace_broadcast(&({receiver}), ({}).as_slice(), &({}))",
                        values[0], values[1]
                    )
                } else {
                    self.fallible(
                        format!(
                            "terrane_string_support::replace_many(&({receiver}), ({}).as_slice(), ({}).as_slice())",
                            values[0], values[1]
                        ),
                        node,
                    )
                }
            }
            ("encode", _) => {
                format!(
                    "terrane_string_support::encode(&({receiver}), {})",
                    values[0]
                )
            }
            ("decode", _) if owned_decode.is_some() => self.fallible(
                format!(
                    "terrane_string_support::decode_owned({receiver}, {})",
                    values[0]
                ),
                node,
            ),
            ("decode", _) => self.fallible(
                format!(
                    "terrane_string_support::decode(&({receiver}), {})",
                    values[0]
                ),
                node,
            ),
            _ => unreachable!("semantic analysis validated string family"),
        };
        self.borrowed_receiver_overrides.truncate(prior_read_guards);
        Some(if setup.is_empty() {
            result
        } else {
            format!("{{ {setup}{result} }}")
        })
    }

    pub(super) fn adaptive_arithmetic_result(
        &self,
        expression: String,
        node: &SyntaxNode,
        may_fail: bool,
    ) -> String {
        if may_fail {
            self.fallible(expression, node)
        } else {
            // The semantic proof excludes a source-level completion edge.
            format!("({expression}).expect(\"proved infallible integer arithmetic\")")
        }
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn arithmetic_family(
        &mut self,
        family: ArithmeticFamily,
        child: &str,
        receiver_node: &SyntaxNode,
        arguments: &SyntaxNode,
        call: &SyntaxNode,
    ) -> String {
        let Some(ValueType::Scalar(receiver_type)) = self.receiver_value_type(receiver_node) else {
            unreachable!("validated arithmetic receiver");
        };
        let shift = matches!(
            family,
            ArithmeticFamily::ShiftLeft | ArithmeticFamily::ShiftRight
        );
        let receiver = if shift {
            self.shift_operand(receiver_node, receiver_type)
        } else if receiver_type == ScalarType::Int {
            self.expression_as(receiver_node, ValueType::Scalar(ScalarType::Int))
        } else {
            Self::unwrapped_expression(self.receiver_expression(receiver_node))
        };
        let argument_node = arguments
            .children
            .first()
            .and_then(|argument| argument.children.last());
        let argument = argument_node.map(|argument| {
            if shift {
                if receiver_type == ScalarType::Int {
                    self.shift_operand(argument, ScalarType::Int)
                } else {
                    self.fixed_shift_count_operand(argument)
                }
            } else {
                self.expression_as(argument, ValueType::Scalar(receiver_type))
            }
        });
        if receiver_type == ScalarType::Int {
            if let Some(operation) = AdaptiveIntegerArithmetic::for_family(family) {
                let helper = operation.helper();
                let expression = format!("({receiver}).{helper}(&({}))", argument.unwrap());
                return if child == "checked" {
                    format!("({expression}).ok()")
                } else {
                    let may_fail = crate::semantics::adaptive_integer_may_fail(
                        self.package,
                        self.unit,
                        operation,
                        receiver_node,
                        argument_node.unwrap(),
                    );
                    self.adaptive_arithmetic_result(expression, call, may_fail)
                };
            }
            return match family {
                ArithmeticFamily::Add => format!("({receiver} + {})", argument.unwrap()),
                ArithmeticFamily::Subtract => format!("({receiver} - {})", argument.unwrap()),
                ArithmeticFamily::Multiply => format!("({receiver} * {})", argument.unwrap()),
                ArithmeticFamily::Negate => format!("-({receiver})"),
                _ => unreachable!("fallible adaptive helper handled above"),
            };
        }
        let operation = match family {
            ArithmeticFamily::Add => "addition",
            ArithmeticFamily::Subtract => "subtraction",
            ArithmeticFamily::Multiply => "multiplication",
            ArithmeticFamily::Divide => "division",
            ArithmeticFamily::Remainder => "remainder",
            ArithmeticFamily::DivRem => "div_rem",
            ArithmeticFamily::Negate => "negation",
            ArithmeticFamily::ShiftLeft => "shift_left",
            ArithmeticFamily::ShiftRight => "shift_right",
        };
        let helper = if child == "default" {
            format!("fixed_{operation}")
        } else {
            format!("fixed_{operation}_{child}")
        };
        let expression = if family == ArithmeticFamily::Negate {
            format!("terrane_int_support::{helper}({receiver})")
        } else if shift {
            format!(
                "terrane_int_support::{helper}({receiver}, &({}))",
                argument.unwrap()
            )
        } else {
            format!(
                "terrane_int_support::{helper}({receiver}, {})",
                argument.unwrap()
            )
        };
        if family.fixed_helper_can_fail(child) {
            self.fallible(expression, call)
        } else {
            expression
        }
    }

    fn numeric_coercion_types(
        &self,
        receiver: &SyntaxNode,
        arguments: &SyntaxNode,
    ) -> Option<(ScalarType, ScalarType)> {
        let destination = arguments
            .children
            .first()
            .and_then(|argument| argument.children.last())
            .or_else(|| arguments.children.first())?;
        let ValueType::Scalar(source) = self.receiver_value_type(receiver)? else {
            return None;
        };
        Some((source, self.descriptor_type(destination)?))
    }

    pub(super) fn numeric_coercion(
        &mut self,
        method: &crate::BoundMethod,
        receiver: &SyntaxNode,
        callee: &SyntaxNode,
        arguments: &SyntaxNode,
    ) -> String {
        if arguments.children.len() == 2 {
            let callback = arguments.children[1]
                .children
                .last()
                .unwrap_or(&arguments.children[1]);
            let source_type = self
                .receiver_value_type(receiver)
                .expect("validated conversion callback source has a static type");
            let callback_type = self
                .value_type(callback)
                .expect("validated conversion callback has a static function type");
            let source = self.expression_as(receiver, source_type);
            let callback_throws = matches!(
                &callback_type,
                ValueType::Function(_, _, effects) if effects.requires_throwing_abi()
            );
            let callback_expression = self.expression_as(callback, callback_type);
            let invocation = format!("({callback_expression})({source})");
            if !callback_throws {
                return invocation;
            }
            let site = self.error_site(callee);
            return self.traced_at(&invocation, &site);
        }
        let policy = match method.child {
            "default" => CoercionPolicy::Default,
            child => CoercionPolicy::from_member(child)
                .expect("validated coercion family child must select a policy"),
        };
        let Some((source, destination)) = self.numeric_coercion_types(receiver, arguments) else {
            unreachable!(
                "semantic analysis admitted a non-scalar numeric coercion at {}..{}",
                callee.span.start, callee.span.end
            );
        };
        let operand = crate::semantics::ungrouped_expression(receiver);
        let receiver_is_borrowed = source == ScalarType::Int
            && operand.kind == SyntaxKind::Name
            && self.lazy_namespace_binding_type(operand).is_some();

        if destination.is_integer() {
            if policy == CoercionPolicy::Default && !receiver_is_borrowed {
                if source == destination {
                    return if destination == ScalarType::Int
                        && self.small_int_binding(receiver).is_some()
                    {
                        self.expression_as(receiver, ValueType::Scalar(ScalarType::Int))
                    } else {
                        self.receiver_expression(receiver)
                    };
                }
                return self.numeric_destination(receiver, source, destination);
            }
            let helper = match policy {
                CoercionPolicy::Default => "coerce",
                CoercionPolicy::Checked => "checked_coerce",
                CoercionPolicy::Wrap => "wrapping_coerce",
                CoercionPolicy::Saturate => "saturating_coerce",
                CoercionPolicy::Lossy => {
                    unreachable!("lossy coercion cannot select an integer destination")
                }
            };
            let receiver = self.receiver_expression(receiver);
            let source = if receiver_is_borrowed {
                receiver
            } else {
                format!("&({receiver})")
            };
            let call = format!(
                "terrane_int_support::{helper}::<{}>({source})",
                rust_type(destination)
            );
            return if policy == CoercionPolicy::Default {
                self.fallible(call, callee)
            } else {
                call
            };
        }

        self.numeric_float_coercion(
            source,
            destination,
            receiver,
            callee,
            receiver_is_borrowed,
            policy,
        )
    }

    fn numeric_float_coercion(
        &mut self,
        source: ScalarType,
        destination: ScalarType,
        receiver: &SyntaxNode,
        callee: &SyntaxNode,
        receiver_is_borrowed: bool,
        policy: CoercionPolicy,
    ) -> String {
        let receiver = self.receiver_expression(receiver);
        let value = if receiver_is_borrowed {
            format!("*({receiver})")
        } else {
            receiver.clone()
        };
        let fallible = match (source, destination) {
            (ScalarType::Int, ScalarType::Float32) => Some(format!(
                "terrane_int_support::coerce_to_f32({})",
                if receiver_is_borrowed {
                    receiver
                } else {
                    format!("&({receiver})")
                }
            )),
            (ScalarType::Int, ScalarType::Float64) => Some(format!(
                "terrane_int_support::coerce_to_f64({})",
                if receiver_is_borrowed {
                    receiver
                } else {
                    format!("&({receiver})")
                }
            )),
            (ScalarType::Uint128, ScalarType::Float32) => {
                Some(format!("terrane_int_support::coerce_fixed_to_f32({value})"))
            }
            (ScalarType::Float64, ScalarType::Float32) if policy != CoercionPolicy::Lossy => {
                Some(format!("terrane_int_support::coerce_f64_to_f32({value})"))
            }
            _ => None,
        };
        if let Some(call) = fallible {
            if policy == CoercionPolicy::Checked {
                return format!("({call}).ok()");
            }
            self.registry.uses_float_coercion_error.set(true);
            return self.fallible(call, callee);
        }

        let converted = if source == destination {
            value
        } else {
            format!("(({value}) as {})", rust_type(destination))
        };
        if policy == CoercionPolicy::Checked {
            format!("Some({converted})")
        } else {
            converted
        }
    }

    pub(super) fn descriptor_identity(&self, node: &SyntaxNode) -> Option<String> {
        if node.kind == SyntaxKind::TypeExpression {
            return node
                .children
                .first()
                .and_then(|child| self.descriptor_identity(child));
        }
        if node.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = node.children.as_slice()
            && self.text(member) == "type"
        {
            return self
                .value_type(receiver)
                .and_then(|value_type| match value_type {
                    ValueType::Scalar(value_type) => Some(format!("type:{value_type}")),
                    _ => None,
                });
        }
        crate::semantics::descriptor_expression_type(self.package, self.unit, node)
            .map(|scalar| format!("type:{scalar}"))
    }

    pub(super) fn descriptor_type(&self, node: &SyntaxNode) -> Option<ScalarType> {
        let resolved = crate::semantics::descriptor_expression_type(self.package, self.unit, node);
        resolved.or_else(|| {
            (node.kind == SyntaxKind::TypeExpression)
                .then(|| {
                    node.children
                        .first()
                        .and_then(|child| self.descriptor_type(child))
                })
                .flatten()
        })
    }

    fn callee_is_unsafe(callee: &SyntaxNode) -> bool {
        crate::syntax::call_is_unsafe(callee)
    }

    /// Interface receivers dispatch through the Terrane protocol ABI, even
    /// when their method also has Rust projection metadata.
    pub(super) fn interface_call_dispatch(&self, callee: &SyntaxNode) -> bool {
        let Some(callee) = callee.type_designator_head() else {
            return false;
        };
        let [receiver, _] = callee.children.as_slice() else {
            return false;
        };
        if callee.kind != SyntaxKind::MemberExpression {
            return false;
        }
        let Some(ValueType::Object(identity)) = self.receiver_value_type(receiver) else {
            return false;
        };
        self.package
            .units
            .iter()
            .flat_map(|unit| &unit.descriptors)
            .any(|descriptor| {
                descriptor.identity == identity && descriptor.kind == ObjectKind::Interface
            })
    }

    pub(super) fn projected_function_for_call(
        &self,
        callee: &SyntaxNode,
        is_unsafe: bool,
    ) -> Option<&'a crate::rust_interop::projection::ProjectedFunction> {
        self.bound_projected_function_for_call(callee, is_unsafe)
            .map(|binding| binding.operation.as_ref())
    }

    pub(super) fn bound_projected_function_for_call(
        &self,
        mut callee: &SyntaxNode,
        is_unsafe: bool,
    ) -> Option<crate::rust_interop::projection::checked_calls::BoundNativeCall<'a>> {
        let is_unsafe = is_unsafe || Self::callee_is_unsafe(callee);
        while matches!(
            callee.kind,
            SyntaxKind::GroupExpression | SyntaxKind::TypeExpression | SyntaxKind::AppliedType
        ) {
            callee = callee.children.first()?;
        }
        if callee.kind == SyntaxKind::ConstructionExpression {
            let identity = &self.class_designator(callee.children.first()?)?.identity;
            return self
                .package
                .projection
                .bind_native_constructor(&identity.namespace, &identity.name)
                .ok()
                .flatten();
        }
        if callee.kind == SyntaxKind::Name {
            let lookup_name = if is_unsafe {
                format!("unsafe::{}", self.text(callee))
            } else {
                self.text(callee).to_owned()
            };
            let symbol =
                self.package
                    .resolve_name_at(self.unit, callee.span.start, &lookup_name)?;
            return self
                .package
                .projection
                .bind_native_function(&symbol.namespace, &symbol.name)
                .ok()
                .flatten();
        }
        let [receiver, member] = callee.children.as_slice() else {
            return None;
        };
        let (identity, is_static) = if callee.kind == SyntaxKind::StaticMemberExpression {
            (self.class_designator(receiver)?.identity.clone(), true)
        } else {
            let identity = match self.value_type(receiver)? {
                ValueType::Object(identity)
                | ValueType::InvocationScopedNative {
                    family: identity, ..
                } => identity,
                ValueType::Reference(item)
                | ValueType::MutableReference(item)
                | ValueType::SharedReference(item) => match item.value_type() {
                    ValueType::Object(identity)
                    | ValueType::InvocationScopedNative {
                        family: identity, ..
                    } => identity,
                    _ => return None,
                },
                _ => return None,
            };
            (identity, false)
        };
        self.package
            .projection
            .bind_native_method(
                &identity.namespace,
                &identity.name,
                identity.native_projection.as_deref(),
                self.text(member),
                is_static,
                is_unsafe,
            )
            .ok()
            .flatten()
    }

    pub(super) fn contract_for_call(
        &self,
        mut callee: &SyntaxNode,
        mut is_unsafe: bool,
    ) -> Option<&FunctionContract> {
        is_unsafe |= Self::callee_is_unsafe(callee);
        while matches!(
            callee.kind,
            SyntaxKind::GroupExpression | SyntaxKind::TypeExpression | SyntaxKind::AppliedType
        ) {
            callee = callee.children.first()?;
            is_unsafe |= Self::callee_is_unsafe(callee);
        }
        if let [receiver, member] = callee.children.as_slice()
            && matches!(
                callee.kind,
                SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression
            )
        {
            let is_static = callee.kind == SyntaxKind::StaticMemberExpression;
            if is_static
                && receiver
                    .type_designator_head()
                    .is_some_and(|head| head.kind == SyntaxKind::Name && self.text(head) == "self")
            {
                // `self::`'s target is specialized later; operand and callable
                // lowering still use the checked declaration's lexical ABI.
                let lexical = crate::semantics::class_designator_identity(self.unit, receiver)?;
                return crate::semantics::method_contract_with_safety(
                    self.package,
                    &lexical,
                    self.text(member),
                    true,
                    is_unsafe,
                );
            }
            let object = if is_static {
                self.class_designator(receiver)
            } else {
                self.receiver_value_type(receiver).and_then(|value_type| {
                    let identity = match value_type {
                        ValueType::Object(identity) => identity,
                        ValueType::InvocationScopedNative { family, .. } => family,
                        _ => return None,
                    };
                    self.unit.descriptors.iter().find(|object| {
                        object.identity.namespace == identity.namespace
                            && object.identity.name == identity.name
                            && object.identity.application == identity.application
                    })
                })
            }?;
            return effective_object_methods(self.unit, object)
                .into_iter()
                .find(|contract| {
                    contract.name == self.text(member)
                        && contract.is_static == is_static
                        && contract.is_unsafe == is_unsafe
                });
        }
        if callee.kind == SyntaxKind::ConstructionExpression {
            let object = callee
                .children
                .first()
                .and_then(|designator| self.class_designator(designator))?;
            return effective_object_methods(self.unit, object)
                .into_iter()
                .find(|contract| contract.name == "construct" && !contract.is_static);
        }
        if callee.kind != SyntaxKind::Name {
            return None;
        }
        let lookup_name = if is_unsafe {
            format!("unsafe::{}", self.text(callee))
        } else {
            self.text(callee).to_owned()
        };
        let symbol = self
            .package
            .resolve_name_at(self.unit, callee.span.start, &lookup_name)?;
        let span = symbol.declaration_span?;
        self.package
            .units
            .iter()
            .flat_map(|unit| &unit.functions)
            .find(|contract| contract.span == span)
    }

    pub(super) fn trait_dispatch_throws(
        &self,
        callee: &SyntaxNode,
        contract: &FunctionContract,
    ) -> bool {
        if contract.is_static || !self.unit.has_trait_slot_effects() {
            return false;
        }
        let Some(callee) = callee.type_designator_head() else {
            return false;
        };
        if callee.kind != SyntaxKind::MemberExpression {
            return false;
        }
        let Some(receiver) = callee.children.first() else {
            return false;
        };
        // A method body calls its own storage, not the virtual class carrier.
        if receiver
            .type_designator_head()
            .is_some_and(|head| head.kind == SyntaxKind::Name && self.text(head) == "this")
        {
            return false;
        }
        self.receiver_value_type(receiver).is_some_and(|receiver| {
            self.package
                .trait_carrier_throws(self.unit, &receiver, contract)
        })
    }

    pub(super) fn contract_requires_throwing_abi(
        &self,
        contract: &FunctionContract,
        value_requires_throwing_abi: bool,
    ) -> bool {
        contract.throws
            || (value_requires_throwing_abi
                && self.package.units.iter().any(|unit| {
                    unit.source.id() == contract.span.file && unit.namespace.starts_with("/deps/")
                }))
    }
}
