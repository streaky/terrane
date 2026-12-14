use super::super::prelude::*;
use crate::checked_program::{
    CheckedExpr, CheckedStmt,
    expr::{
        AdaptiveIntegerArithmetic, BinaryExpr, BinaryOperator, CheckedLiteral,
        FixedIntegerArithmetic, InterpolationPart, UnaryExpr, UnaryOperator,
    },
};
use crate::lowering::borrowed_input_callable::AsyncLoanAbi;
use proc_macro2::{Delimiter, TokenStream, TokenTree};

fn unary_token(operator: UnaryOperator) -> &'static str {
    match operator {
        UnaryOperator::Not | UnaryOperator::Complement => "!",
        UnaryOperator::Negate => "-",
        UnaryOperator::Borrow
        | UnaryOperator::BorrowMut
        | UnaryOperator::Share
        | UnaryOperator::Await
        | UnaryOperator::Move => {
            unreachable!("structural unary operation has no Rust token")
        }
    }
}

fn binary_token(operator: BinaryOperator) -> &'static str {
    use BinaryOperator as Op;
    match operator {
        Op::Or => "||",
        Op::And => "&&",
        Op::Equal => "==",
        Op::NotEqual => "!=",
        Op::Less => "<",
        Op::LessOrEqual => "<=",
        Op::Greater => ">",
        Op::GreaterOrEqual => ">=",
        Op::BitOr => "|",
        Op::BitXor => "^",
        Op::BitAnd => "&",
        Op::ShiftLeft => "<<",
        Op::ShiftRight => ">>",
        Op::Add => "+",
        Op::Subtract => "-",
        Op::Multiply => "*",
        Op::Divide => "/",
        Op::Remainder => "%",
        Op::Identity => unreachable!("identity is not a Rust binary token"),
    }
}

fn checked_literal(literal: CheckedLiteral<'_>) -> String {
    match literal {
        CheckedLiteral::Boolean(value) => value.to_string(),
        CheckedLiteral::Bytes(text) => {
            let value = terrane_lexer::unescape_bytes(text)
                .expect("lexer rejects malformed byte escapes before lowering");
            format!("Vec::<u8>::from({value:?})")
        }
        CheckedLiteral::Integer(text) => integer_literal(&text.replace('_', ""))
            .expect("checked integer spelling")
            .to_string(),
        CheckedLiteral::Float(text) => text.replace('_', ""),
        CheckedLiteral::String(text) => format!(
            "String::from({:?})",
            terrane_lexer::string_literal_value(text)
        ),
        CheckedLiteral::BlockString(text) => {
            format!("String::from({:?})", terrane_lexer::block_string(text))
        }
        CheckedLiteral::TailString(text) | CheckedLiteral::VerbatimString(text) => {
            format!("String::from({text:?})")
        }
    }
}

fn integer_literal_for_adaptive(literal: CheckedLiteral<'_>) -> String {
    let CheckedLiteral::Integer(text) = literal else {
        unreachable!("semantic analysis accepted a non-integer adaptive literal");
    };
    adaptive_literal(text)
}

fn callable_adapter_parameters(
    package: &SemanticPackage,
    parameters: &[CallableParameterType],
    mode: InvocationMode,
) -> (String, String, String) {
    let names = (0..parameters.len())
        .map(|index| format!("argument_{index}"))
        .collect::<Vec<_>>();
    let types = parameters
        .iter()
        .map(|parameter| {
            if parameter.is_variadic() {
                rust_value_type(package, ValueType::List(parameter.element_type()))
            } else {
                rust_element_type(package, parameter.element_type())
            }
        })
        .collect::<Vec<_>>();
    let declarations = names
        .iter()
        .zip(&types)
        .map(|(name, ty)| format!("{name}: {ty}"))
        .collect::<Vec<_>>()
        .join(", ");
    let tuple_names = match names.as_slice() {
        [] => "()".to_owned(),
        [name] => format!("({name},)"),
        _ => format!("({})", names.join(", ")),
    };
    let tuple_types = match types.as_slice() {
        [] => "()".to_owned(),
        [ty] => format!("({ty},)"),
        _ => format!("({})", types.join(", ")),
    };
    let closure_parameters = if mode == InvocationMode::Shared {
        declarations
    } else {
        format!("{tuple_names}: {tuple_types}")
    };
    (closure_parameters, names.join(", "), tuple_names)
}

fn callable_constructor(
    registry: &LoweringRegistry,
    mode: InvocationMode,
    borrowed_environment: bool,
    parameters: Option<&[CallableParameterType]>,
) -> std::borrow::Cow<'static, str> {
    if let Some(constructor) = parameters.and_then(|parameters| {
        registry.borrowed_input_constructor(parameters, mode, borrowed_environment)
    }) {
        return std::borrow::Cow::Owned(constructor);
    }
    if borrowed_environment {
        return std::borrow::Cow::Borrowed(match mode {
            InvocationMode::Shared => "std::boxed::Box::new",
            InvocationMode::Mutable => {
                registry.uses_borrowed_mutable_callable.set(true);
                "TerraneBorrowedMutableCallable::new"
            }
            InvocationMode::Consuming => {
                registry.uses_borrowed_consuming_callable.set(true);
                "TerraneBorrowedConsumingCallable::new"
            }
        });
    }
    std::borrow::Cow::Borrowed(match mode {
        InvocationMode::Shared => "std::sync::Arc::new",
        InvocationMode::Mutable => {
            registry.uses_mutable_callable.set(true);
            "TerraneMutableCallable::new"
        }
        InvocationMode::Consuming => {
            registry.uses_consuming_callable.set(true);
            "TerraneConsumingCallable::new"
        }
    })
}

impl<'facts> Emitter<'facts> {
    pub(super) fn descriptor_expression(&self, value_type: &ValueType) -> String {
        let descriptor = crate::semantics::materialized_descriptor(self.unit, value_type)
            .expect("every source-visible descriptor must have one canonical contract");
        let contract = descriptor.contract;
        let kind = match contract.kind {
            ObjectKind::Class => "class",
            ObjectKind::Interface => "interface",
            ObjectKind::Trait => "trait",
            ObjectKind::Enum => "enum",
            ObjectKind::Type => "type",
        };
        let inherently_identity_bearing =
            crate::semantics::application_is_resource_owning(self.package, value_type)
                || matches!(
                    value_type,
                    ValueType::Reference(_)
                        | ValueType::MutableReference(_)
                        | ValueType::SharedReference(_)
                );
        let fields = if contract.builtin.is_some() {
            String::new()
        } else {
            effective_object_fields(self.package, contract)
                .into_iter()
                .filter(|field| !field.is_static)
                .map(|field| {
                    format!(
                        "TerraneFieldMetadata {{ name: {:?}, external_name: {:?}, defaulted: {}, optional: {}, secret: {} }}",
                        field.name,
                        field.metadata.external_name,
                        field.metadata.defaulted,
                        field.metadata.optional,
                        field.metadata.secret
                    )
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!(
            "TerraneDescriptor {{ identity: {:?}, name: {:?}, kind: {kind:?}, inherently_identity_bearing: {inherently_identity_bearing}, fields: &[{fields}] }}",
            descriptor.identity, descriptor.name
        )
    }

    pub(super) fn awaited_throws(&self, operand: &SyntaxNode) -> bool {
        self.task_value_throws(operand)
    }

    pub(super) fn expression_throws_synchronously(&self, node: &SyntaxNode) -> bool {
        if crate::semantics::operation_may_fail_before_commit(self.package, self.unit, node) {
            return true;
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node.children.first()
        {
            let projected = self
                .unit
                .checked_native_call_at(node.span)
                .map(|checked| checked.operation.as_ref())
                .or_else(|| {
                    self.projected_function_for_call(callee, crate::syntax::call_is_unsafe(node))
                });
            if projected.is_some_and(|function| {
                function.native_execution()
                    == crate::rust_interop::projection::native_binding::NativeExecution::Immediate
            }) && !self.interface_call_dispatch(callee)
            {
                return true;
            }
            let contract = self.contract_for_call(callee, crate::syntax::call_is_unsafe(node));
            let callable_throws = contract.is_none()
                && self.value_type(callee).is_some_and(|value_type| {
                    matches!(
                        value_type,
                        ValueType::Function(_, _, ref effects)
                            if effects.requires_throwing_abi()
                    )
                });
            if contract.is_some_and(|contract| {
                !contract.is_async
                    && (contract.throws || self.trait_dispatch_throws(callee, contract))
            }) || callable_throws
            {
                return true;
            }
        }
        node.children
            .iter()
            .any(|child| self.expression_throws_synchronously(child))
    }

    pub(super) fn select_construction_throws(&self, mut operand: &SyntaxNode) -> bool {
        while operand.kind == SyntaxKind::GroupExpression
            && let [grouped] = operand.children.as_slice()
        {
            operand = grouped;
        }
        if operand.kind != SyntaxKind::CallExpression {
            return self.expression_throws_synchronously(operand);
        }
        operand
            .children
            .iter()
            .skip(1)
            .any(|argument| self.expression_throws_synchronously(argument))
    }

    pub(super) fn traced_await_output(
        &mut self,
        output: impl AsRef<str>,
        operand: &SyntaxNode,
    ) -> String {
        let output = output.as_ref();
        if !self.awaited_throws(operand) {
            return output.to_owned();
        }
        let site = self.error_site(operand);
        self.traced_at(output, &site)
    }

    fn await_expression(&mut self, node: &SyntaxNode, operand: &SyntaxNode) -> String {
        if let Some(awaited) = self.lower_native_await(node, false) {
            return awaited;
        }
        let mut direct = operand;
        while direct.kind == SyntaxKind::GroupExpression
            && let [inner] = direct.children.as_slice()
        {
            direct = inner;
        }
        let previous = self.direct_await_operand.replace(direct.span);
        let future = self.expression(operand);
        self.direct_await_operand = previous;
        let awaited = format!("__terrane_await({future}).await");
        self.traced_await_output(awaited, operand)
    }

    pub(super) fn non_consuming_capture_read(&self, node: &SyntaxNode) -> bool {
        crate::semantics::reusable_capture_read(self.unit, node)
    }

    pub(super) fn moved_name(&self, operand: &SyntaxNode) -> String {
        if let Some(value) = self.joined_async_callable_value(operand, true) {
            return value;
        }
        let source_name = self.text(operand);
        let narrowed = narrowed_value_type(self.unit, operand, &self.unit.typed_bindings)
            .or_else(|| {
                self.parameter_types
                    .iter()
                    .rev()
                    .find(|(name, _)| name == source_name)
                    .and_then(|(_, value_type)| {
                        narrowed_optional_type(self.unit, operand, value_type.clone())
                    })
            })
            .or_else(|| {
                let binding = self.local_typed_binding(operand)?;
                let ValueType::Optional(inner) = self.flow_binding_type(binding) else {
                    return None;
                };
                (self.value_type(operand).as_ref() == Some(inner.as_ref())).then_some(*inner)
            });
        let mut storage = self.owned_storage_value(operand);
        if let Some(binding) = self.reference_backed_name(operand) {
            let physical_type = self.flow_binding_type(binding);
            if crate::semantics::value_type_is_cloneable(self.package, self.unit, &physical_type) {
                // Consume the original handle, leaving other shared owners
                // intact. Only materialize a separate value if another owner
                // still holds this storage.
                let copy = match &physical_type {
                    value if rust_value_is_copy(value) => "*guard",
                    ValueType::Object(identity) if self.object_requires_separation(identity) => {
                        "guard.terrane_separate()"
                    }
                    _ => "guard.clone()",
                };
                storage = format!(
                    "(match std::sync::Arc::try_unwrap({storage}) {{ Ok(cell) => cell.into_inner(), Err(owner) => {{ let guard = owner.lock().expect(\"reference lock poisoned\"); {copy} }} }})"
                );
            }
        }
        if let Some(binding) = self.local_typed_binding(operand)
            && let ValueType::Union(arms) = self.flow_binding_type(binding)
            && let Some(value_type) = self.value_type(operand)
            && let Some(index) = arms.iter().position(|arm| *arm == value_type)
        {
            let variant = union_type_name(binding);
            return format!(
                "(match {storage} {{ {variant}::Arm{index}(value) => value, _ => unreachable!(\"semantic type refinement\") }})"
            );
        }
        if narrowed.is_some() {
            format!("{storage}.expect(\"semantic optional narrowing\")")
        } else {
            storage
        }
    }

    fn unary_expression(
        &mut self,
        UnaryExpr {
            node,
            operator,
            operand,
        }: UnaryExpr<'_>,
    ) -> String {
        match operator {
            UnaryOperator::Borrow => match self.value_type(operand) {
                Some(ValueType::Reference(_)) => self.expression(operand),
                Some(ValueType::MutableReference(_)) => {
                    format!("&*({})", self.expression(operand))
                }
                _ => self.reference_address_expression(operand),
            },
            UnaryOperator::BorrowMut => self.mutable_reference_address_expression(operand),
            UnaryOperator::Share => match self.value_type(operand) {
                Some(ValueType::SharedReference(_)) => {
                    format!("({}).clone()", self.expression(operand))
                }
                Some(ValueType::Reference(_)) => unreachable!(
                    "semantic analysis rejects promoting a non-owning ref to shared ownership"
                ),
                _ => self.reference_storage_expression(operand),
            },
            UnaryOperator::Await => self.await_expression(node, operand),
            UnaryOperator::Move => {
                let operand = crate::semantics::ungrouped_expression(operand);
                match operand.kind {
                    SyntaxKind::Name => self.moved_name(operand),
                    SyntaxKind::MemberExpression
                        if matches!(self.value_type(operand), Some(ValueType::Optional(_))) =>
                    {
                        let previous = std::mem::replace(&mut self.assignment_target, true);
                        let place = self.expression(operand);
                        self.assignment_target = previous;
                        format!("std::mem::take(&mut {place})")
                    }
                    _ => self.expression(operand),
                }
            }
            UnaryOperator::Not | UnaryOperator::Negate | UnaryOperator::Complement => {
                let token = unary_token(operator);
                let operand = if self.is_adaptive_expression(operand) {
                    self.adaptive_expression(operand)
                } else if let Some(value_type) = self.receiver_value_type(operand) {
                    self.expression_as(operand, value_type)
                } else {
                    self.receiver_expression(operand)
                };
                format!("{token}{operand}")
            }
        }
    }

    pub(super) fn source_applied_function_parts(
        &self,
        node: &SyntaxNode,
    ) -> Option<(&FunctionContract, Vec<String>)> {
        if matches!(
            node.kind,
            SyntaxKind::GroupExpression | SyntaxKind::TypeExpression
        ) {
            return self.source_applied_function_parts(node.children.first()?);
        }
        if node.kind != SyntaxKind::AppliedType {
            return None;
        }
        let contract =
            self.contract_for_call(node.children.first()?, crate::syntax::call_is_unsafe(node))?;
        let (ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _)) = self.value_type(node)?
        else {
            return None;
        };
        let mut substitutions =
            crate::semantics::explicit_callable_arguments(self.unit, node, contract)?;
        for (parameter, actual) in contract.parameters.iter().zip(&parameters) {
            crate::semantics::bind_generic_type(
                &parameter.element_value_type()?,
                actual.value_type_ref(),
                &mut substitutions,
            )
            .ok()?;
        }
        if let Some(expected) = &contract.return_type {
            crate::semantics::bind_generic_type(
                expected,
                result.value_type_ref(),
                &mut substitutions,
            )
            .ok()?;
        }
        let arguments = contract
            .generic_parameters
            .iter()
            .map(|parameter| {
                substitutions
                    .get(&parameter.name)
                    .map(|value_type| rust_value_type(self.package, value_type.clone()))
            })
            .collect::<Option<Vec<_>>>()?;
        Some((contract, arguments))
    }

    pub(super) fn source_applied_function(&self, node: &SyntaxNode) -> Option<String> {
        let (contract, arguments) = self.source_applied_function_parts(node)?;
        let name = if contract.is_static {
            let mut callee = node;
            while matches!(
                callee.kind,
                SyntaxKind::GroupExpression | SyntaxKind::TypeExpression | SyntaxKind::AppliedType
            ) {
                callee = callee.children.first()?;
            }
            if callee.kind == SyntaxKind::StaticMemberExpression
                && let [receiver, member] = callee.children.as_slice()
                && let Some(target) =
                    self.self_static_method_target(receiver, member, contract.is_unsafe, &arguments)
            {
                return Some(target);
            }
            let owner = callee
                .children
                .first()
                .filter(|_| callee.kind == SyntaxKind::StaticMemberExpression)
                .and_then(|receiver| {
                    crate::semantics::class_designator_identity(self.unit, receiver)
                })
                .or_else(|| contract.owner_identity.clone())?;
            format!(
                "{}::terrane_static_{}",
                rust_source_type_application(self.package, &owner).replacen('<', "::<", 1),
                rust_name(&contract.name)
            )
        } else {
            function_name(self.package, contract)
        };
        Some(format!("{}::<{}>", name, arguments.join(", ")))
    }

    fn initialization_expression(
        &mut self,
        storage: &SyntaxNode,
        initializer: &SyntaxNode,
        operations: &[SyntaxNode],
    ) -> String {
        let name = self.local_storage_name(storage);
        let mut body = format!("let mut {name} = {};", self.expression(initializer));
        let previous = self.self_initializers.len();
        if crate::semantics::self_construction_designator(self.unit, initializer).is_some()
            && let Some(ValueType::Object(identity)) = self.value_type(initializer)
        {
            self.self_initializers.push((storage.span, identity));
        }
        for operation in operations {
            let output = std::mem::take(&mut self.output);
            self.statement(CheckedStmt::new(operation, self.unit));
            let emitted = std::mem::replace(&mut self.output, output);
            body.push_str(&emitted);
        }
        self.self_initializers.truncate(previous);
        format!("{{ {body} {name} }}")
    }

    fn interpolated_string(&mut self, parts: &[SyntaxNode]) -> String {
        if let [part] = parts
            && let InterpolationPart::Value {
                operand,
                use_renderer,
                ..
            } = InterpolationPart::new(part, self.unit)
            && self.value_type(operand) == Some(ValueType::Scalar(ScalarType::String))
        {
            return if use_renderer {
                self.interpolation_renderer_call(operand)
            } else {
                self.expression_as(operand, ValueType::Scalar(ScalarType::String))
            };
        }
        let output = self.fresh_read_binding_name("interpolated");
        let mut body = String::new();
        let mut literal_capacity = 0usize;
        for part in parts {
            match InterpolationPart::new(part, self.unit) {
                InterpolationPart::Text(text) => {
                    let text = terrane_lexer::interpreted_text(text);
                    literal_capacity += text.len();
                    write!(body, "{output}.push_str({text:?});").unwrap();
                }
                InterpolationPart::Value {
                    operand,
                    key,
                    use_renderer,
                } => {
                    if use_renderer {
                        let call = self.interpolation_renderer_call(operand);
                        write!(body, "{{ let __terrane_rendered = {call}; {output}.push_str(&__terrane_rendered); }}").unwrap();
                    } else {
                        body.push_str(&self.write_interpolation(operand, key, &output));
                    }
                }
            }
        }
        format!(
            "{{ let mut {output} = String::with_capacity({literal_capacity}); {body} {output} }}"
        )
    }

    pub(super) fn expression(&mut self, node: &SyntaxNode) -> String {
        self.checked_expression(CheckedExpr::new(node, self.unit, self.package))
    }

    pub(super) fn checked_expression(&mut self, expression: CheckedExpr<'_, 'facts>) -> String {
        match expression {
            CheckedExpr::Pipeline { node, plan } => self.sequential_pipeline(node, &plan),
            CheckedExpr::Initialize {
                storage,
                constructor,
                operations,
            } => self.initialization_expression(storage, constructor, operations),
            CheckedExpr::Interpolate(parts) => self.interpolated_string(parts),
            CheckedExpr::Literal(literal) => checked_literal(literal),
            CheckedExpr::Closure(function) => self.anonymous_function(function),
            CheckedExpr::Apply { node, spelling } => {
                self.source_applied_function(node).map_or_else(
                    || spelling.to_owned(),
                    |function| format!("std::sync::Arc::new({function})"),
                )
            }
            CheckedExpr::Rust {
                node,
                unsafe_boundary,
            } => self.inline_rust_expression(node, unsafe_boundary),
            CheckedExpr::SelfDescriptor => {
                let identity = self
                    .current_object
                    .as_ref()
                    .expect("`self` is only lowered in an object method");
                self.descriptor_expression(&ValueType::Object(identity.clone()))
            }
            CheckedExpr::Read(node) => {
                if !self.assignment_target
                    && let Some(value) = self.joined_async_callable_value(node, false)
                {
                    return value;
                }
                if self.is_async_mutable_capture(node) {
                    let name = self.local_storage_name(node);
                    if self.assignment_target {
                        return name;
                    }
                    if self.reference_backed_name(node).is_some() {
                        let guard = format!(
                            "({name}.snapshot()).lock().expect(\"reference lock poisoned\")"
                        );
                        let value = self.narrowed_storage_projection(node, &guard, false);
                        let value = value.unwrap_or(guard);
                        return format!("{{ let value = ({value}).clone(); value }}");
                    }
                    let guard = format!("{name}.lock()");
                    if let Some(value) = self.narrowed_storage_projection(node, &guard, false)
                        && self.value_type(node).as_ref().is_some_and(|ty| {
                            crate::semantics::value_type_is_cloneable(self.package, self.unit, ty)
                        })
                    {
                        return format!("({value}).clone()");
                    }
                    return format!("{name}.snapshot()");
                }
                let binding = self.local_typed_binding(node);
                match self.value_type(node) {
                    Some(value_type @ ValueType::Descriptor(_))
                        if binding.is_none_or(|binding| binding.scope.is_none()) =>
                    {
                        self.descriptor_expression(&value_type)
                    }
                    _ => self.name(node),
                }
            }
            CheckedExpr::Group(operand) | CheckedExpr::PostfixValue(operand) => {
                self.expression(operand)
            }
            CheckedExpr::Unary(operation) => self.unary_expression(operation),
            CheckedExpr::Binary(operation) => self.binary(operation),
            CheckedExpr::Membership {
                value,
                scalar,
                category,
            } => self.type_membership(value, scalar, category),
            CheckedExpr::Member { node, .. } => self.member(node, None),
            CheckedExpr::StaticMember(node) => self.static_member(node),
            CheckedExpr::ConstructionDesignator(node) => Self::escaped_construction(node),
            CheckedExpr::Index(node) => self.index(node),
            CheckedExpr::Call(call) => self.lower_bridge_call(call, false),
            CheckedExpr::TypeSpelling(spelling) => spelling.to_owned(),
        }
    }

    fn object_field_moves_from_temporary(&self, node: &SyntaxNode) -> bool {
        let [receiver, member] = node.children.as_slice() else {
            return false;
        };
        let mut producer = receiver;
        while producer.kind == SyntaxKind::GroupExpression {
            let [grouped] = producer.children.as_slice() else {
                return false;
            };
            producer = grouped;
        }
        if !matches!(
            producer.kind,
            SyntaxKind::CallExpression | SyntaxKind::ConstructionExpression
        ) {
            return false;
        }
        let Some(receiver_type) = self.value_type(receiver) else {
            return false;
        };
        let ValueType::Object(identity) = &receiver_type else {
            return false;
        };
        // Only a direct owned field can move: references, required-field slots,
        // native projections, and destructor-backed storage keep their copy path.
        !self.value_type_owns_resource(&receiver_type)
            && !self.object_requires_separation(identity)
            && self.native_field_type(node).is_none()
            && !source_field_is_required(self.package, identity, self.text(member))
            && !self.wrapped_object_field(receiver, self.text(member))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "destination-directed lowering keeps every recursive value form in one auditable dispatch"
    )]
    pub(in crate::lowering) fn expression_as(
        &mut self,
        node: &SyntaxNode,
        value_type: ValueType,
    ) -> String {
        if value_type == ValueType::Scalar(ScalarType::String)
            && let Some(name) = self.borrowed_key_name(node)
        {
            return format!("{name}.to_owned()");
        }
        if let ValueType::Object(expected) = &value_type
            && crate::semantics::interpolatable::is_protocol(expected)
            && let Some(actual) = self.value_type(node)
            && actual != value_type
            && !matches!(actual, ValueType::Union(_) | ValueType::Object(_))
        {
            let value = match actual {
                ValueType::Reference(inner)
                | ValueType::MutableReference(inner)
                | ValueType::SharedReference(inner) => self.expression_as(node, inner.value_type()),
                _ => self.expression_as(node, actual),
            };
            let facade = rust_object_type_name(self.package, expected);
            return format!("{facade}(Box::new({value}))");
        }
        if node.kind == SyntaxKind::Name
            && !self.is_async_mutable_capture(node)
            && self.value_type(node).is_some_and(|actual| {
                actual == value_type
                    || (matches!(
                        (&actual, &value_type),
                        (ValueType::Object(_), ValueType::Object(_))
                    ) && crate::semantics::reference_target_types_equal(
                        self.package,
                        &actual,
                        &value_type,
                    ))
            })
            && let Some(value) = self.narrowed_storage_name(node, true, false)
        {
            return value;
        }
        if node.kind == SyntaxKind::Name
            && !matches!(
                value_type,
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            )
            && let Some(binding) = self.local_typed_binding(node)
            && self.binding_may_be_unassigned(binding)
            && (matches!(binding.value_type, ValueType::InvocationScopedNative { .. })
                || matches!(&binding.value_type, ValueType::Object(identity)
                    if self.package.projection.item(&identity.namespace, &identity.name).is_some()))
            && !matches!(value_type, ValueType::Optional(_))
            && !self.package.native_value_is_copyable(&binding.value_type)
            && !crate::semantics::value_type_is_cloneable(
                self.package,
                self.unit,
                &binding.value_type,
            )
        {
            return self.owned_storage_value(node);
        }
        if node.kind == SyntaxKind::Name
            && self.value_type(node).as_ref() == Some(&value_type)
            && !matches!(
                value_type,
                ValueType::Scalar(ScalarType::Int)
                    | ValueType::Reference(_)
                    | ValueType::SharedReference(_)
            )
            && self
                .local_typed_binding(node)
                .is_some_and(|binding| self.binding_may_be_unassigned(binding))
            && !matches!(&value_type, ValueType::Object(identity) if self.object_requires_separation(identity))
        {
            if self.value_type_owns_resource(&value_type) {
                return self.moved_name(node);
            }
            return self.expression(node);
        }
        if node.kind == SyntaxKind::GroupExpression
            && let [grouped] = node.children.as_slice()
        {
            return self.expression_as(grouped, value_type);
        }
        if !self.assignment_target
            && let Some(ValueType::MutableReference(item)) = self.value_type(node)
            && item.value_type() == value_type
        {
            let referent = item.value_type();
            if rust_value_is_copy(&referent) {
                return format!("*({})", self.expression(node));
            }
            if !self.value_type_owns_resource(&referent)
                && !crate::semantics::value_type_contains_nonclone_foreign(self.unit, &referent)
            {
                return format!("(*({})).clone()", self.expression(node));
            }
            unreachable!("semantic analysis rejects copying a noncloneable mutable referent");
        }
        if !self.assignment_target
            && let Some(actual) = self.value_type(node)
            && let ValueType::Reference(item) | ValueType::SharedReference(item) = actual
            && item.value_type() == value_type
        {
            return self.receiver_expression(node);
        }
        if !self.assignment_target
            && let Some(ValueType::Optional(inner)) = self.value_type(node)
            && *inner == value_type
        {
            let expression = self.expression(node);
            if node.kind == SyntaxKind::UnaryExpression
                && UnaryExpr::new(node, self.unit).operator == UnaryOperator::Move
            {
                return expression;
            }
            return format!(
                "({expression}).as_ref().expect(\"semantic optional narrowing\").clone()"
            );
        }
        if node.kind == SyntaxKind::MemberExpression
            && !self.assignment_target
            && self.value_type(node).as_ref() == Some(&value_type)
            && self.member_materializes_owned_value(node)
        {
            return self.expression(node);
        }
        if !self.assignment_target
            && node.kind == SyntaxKind::MemberExpression
            && !matches!(
                value_type,
                ValueType::Reference(_) | ValueType::MutableReference(_)
            )
            && !self.value_type_owns_resource(&value_type)
            && self.value_type(node).as_ref() == Some(&value_type)
            && let Some(receiver) = node.children.first()
            && (matches!(
                self.value_type(receiver),
                Some(
                    ValueType::Reference(_)
                        | ValueType::MutableReference(_)
                        | ValueType::SharedReference(_)
                )
            ) || self.reference_backed_name(receiver).is_some()
                || self.shared_async_receiver && self.text(receiver) == "this"
                || self.static_storage_name(receiver).is_some())
            && matches!(
                self.receiver_value_type(receiver),
                Some(ValueType::Object(_))
            )
            && self
                .native_field_type(node)
                .is_none_or(|projected| projected.has_identity_representation())
        {
            // Materialize the owned snapshot inside the receiver's borrow/lock,
            // rather than cloning an already copied member a second time.
            return self.member(node, Some(&value_type));
        }
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
        {
            let constructor = match value_type.clone() {
                ValueType::List(item) if self.is_builtin(callee, "/core/collections::list") => {
                    Some(("List", item))
                }
                ValueType::Tuple(item, _)
                    if self.is_builtin(callee, "/core/collections::tuple") =>
                {
                    Some(("Tuple", item))
                }
                ValueType::Set(item) if self.is_builtin(callee, "/core/collections::set") => {
                    Some(("Set", item))
                }
                ValueType::UnorderedSet(item)
                    if self.is_builtin(callee, "/core/collections::unordered-set") =>
                {
                    Some(("UnorderedSet", item))
                }
                _ => None,
            };
            if let Some((kind, item)) = constructor {
                let scoped_items = matches!(
                    item.value_type_ref(),
                    ValueType::InvocationScopedNative { .. }
                );
                let scoped_rust_type =
                    scoped_items.then(|| rust_element_type(self.package, item.clone()));
                let values = arguments
                    .children
                    .iter()
                    .map(|argument| argument.children.last().unwrap_or(argument))
                    .map(|value| {
                        if scoped_items {
                            let rust_type = scoped_rust_type
                                .as_deref()
                                .expect("scoped item Rust type was computed");
                            let expression = self.expression(value);
                            if matches!(
                                self.value_type(value),
                                Some(ValueType::InvocationScopedNative { rust_type: actual, .. })
                                    if crate::rust_ir::rust_type_constructors_match(rust_type, &actual)
                            ) {
                                // Identity Into fixes the input and output to one
                                // lifetime. A direct value coercion lets Copy views
                                // retain the snapshot's shorter lender region.
                                format!("{{ let value: {rust_type} = {expression}; value }}")
                            } else {
                                format!("{{ let value: {rust_type} = ({expression}).into(); value }}")
                            }
                        } else {
                            self.expression_as(value, item.value_type())
                        }
                    })
                    .collect::<Vec<_>>();
                return format!(
                    "terrane_collection_support::{kind}::<{}>::new(vec![{}])",
                    rust_element_type(self.package, item),
                    values.join(", ")
                );
            }
            if let ValueType::Entry(key, value) = value_type.clone()
                && self.is_builtin(callee, "/core/collections::entry")
            {
                let [key_argument, value_argument] = arguments.children.as_slice() else {
                    unreachable!("semantic analysis validates entry constructor arity");
                };
                let key_node = key_argument.children.last().unwrap_or(key_argument);
                let value_node = value_argument.children.last().unwrap_or(value_argument);
                let key_expression = self.expression_as(key_node, key.value_type());
                let value_expression = self.expression_as(value_node, value.value_type());
                return format!(
                    "terrane_collection_support::Entry::<{}, {}>::new({key_expression}, {value_expression})",
                    rust_element_type(self.package, key),
                    rust_element_type(self.package, value),
                );
            }
            let map_constructor = match value_type.clone() {
                ValueType::Map(key, value) if self.is_builtin(callee, "/core/collections::map") => {
                    Some(("Map", key, value))
                }
                ValueType::UnorderedMap(key, value)
                    if self.is_builtin(callee, "/core/collections::unordered-map") =>
                {
                    Some(("UnorderedMap", key, value))
                }
                _ => None,
            };
            if let Some((kind, key, value)) = map_constructor {
                return self.map_constructor(arguments, kind, key, value);
            }
        }
        let mut producer = node;
        while producer.kind == SyntaxKind::GroupExpression && producer.children.len() == 1 {
            producer = &producer.children[0];
        }
        if let ValueType::InvocationScopedNative {
            rust_type: expected,
            concrete: true,
            ..
        } = &value_type
            && match self.value_type(node) {
                Some(ValueType::InvocationScopedNative {
                    rust_type: actual, ..
                }) => !crate::rust_ir::rust_type_constructors_match(expected, &actual),
                None if self.unit.invocation_scoped_result_at(node.span).is_some() => {
                    producer.kind == SyntaxKind::CallExpression
                        && producer.children.first().is_some_and(|callee| {
                            self.projected_function_for_call(
                                callee,
                                crate::syntax::call_is_unsafe(producer),
                            )
                            .is_some_and(|function| function.destination_result.is_some())
                        })
                }
                _ => false,
            }
        {
            let expected = crate::rust_ir::rust_lifetimes(expected)
                .iter()
                .fold(expected.clone(), |expected, lifetime| {
                    expected.replace(lifetime, "'_")
                });
            let expected = if producer.kind == SyntaxKind::CallExpression
                && let Some(callee) = producer.children.first()
                && let Some(function) = self
                    .projected_function_for_call(callee, crate::syntax::call_is_unsafe(producer))
            {
                let replacements = function
                    .generic_parameters
                    .iter()
                    .map(|parameter| (parameter.name.clone(), "_".to_owned()))
                    .collect();
                crate::rust_ir::instantiate_rust_generics(&expected, &replacements)
            } else {
                expected
            };
            return format!(
                "{{ let value: {expected} = ({}).into(); value }}",
                self.expression(node)
            );
        }
        if let ValueType::Optional(inner) = value_type {
            // A typed Rust block supplies the complete destination ABI, including
            // its Option carrier; its opaque body is not a scalar to lift.
            if matches!(
                node.kind,
                SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock
            ) {
                return self.expression(node);
            }
            let actual = self.value_type(node);
            let same_transport = actual.as_ref().is_some_and(|actual| {
                let ValueType::Optional(actual_inner) = actual else {
                    return false;
                };
                if actual_inner == &inner {
                    return true;
                }
                // Native aliases/provenance do not create another optional layer.
                let mut actual = actual.clone();
                let mut expected = ValueType::Optional(inner.clone());
                crate::semantics::canonicalize_native_value_type(self.package, &mut actual);
                crate::semantics::canonicalize_native_value_type(self.package, &mut expected);
                rust_value_type(self.package, actual) == rust_value_type(self.package, expected)
            });
            if !same_transport
                && let Some(ValueType::Optional(actual_inner)) = &actual
                && let (ValueType::Scalar(source), ValueType::Scalar(destination)) =
                    (actual_inner.as_ref(), inner.as_ref())
                && is_numeric(*source)
                && is_numeric(*destination)
            {
                let expression = self.expression_as(node, actual.clone().unwrap());
                let converted = self.numeric_destination_value(
                    node,
                    "__terrane_optional_value",
                    *source,
                    *destination,
                );
                return format!(
                    "match {expression} {{ Some(__terrane_optional_value) => Some({converted}), None => None }}"
                );
            }
            return if same_transport {
                let expression = self.expression(node);
                let reused = match node.kind {
                    SyntaxKind::Name => {
                        self.binding_value_is_reused(node) || self.non_consuming_capture_read(node)
                    }
                    SyntaxKind::MemberExpression => node
                        .children
                        .as_slice()
                        .first()
                        .zip(node.children.get(1))
                        .is_some_and(|(receiver, member)| {
                            self.object_field(receiver, self.text(member))
                        }),
                    _ => false,
                };
                if !rust_value_is_copy(inner.as_ref())
                    && !self.value_type_owns_resource(inner.as_ref())
                    && reused
                {
                    format!("({expression}).clone()")
                } else {
                    expression
                }
            } else if self.text(node).trim() == "none"
                || actual == Some(ValueType::Scalar(ScalarType::None))
            {
                "None".to_owned()
            } else {
                format!("Some({})", self.expression_as(node, *inner))
            };
        }
        if let ValueType::Reference(item) = &value_type
            && let Some(ValueType::MutableReference(actual)) = self.value_type(node)
            && crate::semantics::reference_target_types_equal(
                self.package,
                actual.value_type_ref(),
                item.value_type_ref(),
            )
        {
            return format!("&*({})", self.expression(node));
        }
        if let ValueType::MutableReference(item) = &value_type {
            if self.value_type(node) == Some(value_type.clone()) {
                return self.expression(node);
            }
            if self.value_type(node).as_ref().is_some_and(|actual| {
                crate::semantics::reference_target_types_equal(
                    self.package,
                    item.value_type_ref(),
                    actual,
                )
            }) {
                return self.mutable_reference_address_expression(node);
            }
        }
        if let ValueType::Reference(item) = &value_type {
            if node.kind == SyntaxKind::UnaryExpression
                && UnaryExpr::new(node, self.unit).operator == UnaryOperator::Borrow
            {
                return self.expression(node);
            }
            if self.value_type(node) == Some(value_type.clone()) {
                let mut value = node;
                while value.kind == SyntaxKind::GroupExpression {
                    let Some(grouped) = value.children.first() else {
                        break;
                    };
                    value = grouped;
                }
                if value.kind == SyntaxKind::Name && self.reference_uses_shared_storage(value) {
                    return format!("({}).clone()", self.expression(node));
                }
                return self.expression(node);
            }
            if self.value_type(node).as_ref().is_some_and(|actual| {
                crate::semantics::reference_target_types_equal(
                    self.package,
                    item.value_type_ref(),
                    actual,
                )
            }) {
                return self.reference_address_expression(node);
            }
        }
        if let ValueType::SharedReference(expected) = &value_type {
            if node.kind == SyntaxKind::UnaryExpression {
                return self.expression(node);
            }
            let existing_storage = self.value_type(node).is_some_and(|actual| {
                let ValueType::SharedReference(actual) = actual else {
                    return false;
                };
                crate::semantics::reference_target_types_equal(
                    self.package,
                    expected.value_type_ref(),
                    actual.value_type_ref(),
                )
            });
            return if existing_storage {
                format!("({}).clone()", self.expression(node))
            } else {
                self.reference_storage_expression(node)
            };
        }
        if let ValueType::Object(expected) = &value_type
            && self.text(node) == "this"
            && let Some(actual) = &self.current_object
        {
            let copy = if self.object_requires_separation(actual) {
                "self.terrane_separate()"
            } else {
                "self.clone()"
            };
            if actual == expected && self.package.class_has_dispatch_variants(expected) {
                return format!(
                    "{}::Own({copy})",
                    rust_object_type_name(self.package, expected)
                );
            }
            if self
                .package
                .class_dispatch_descendants(expected)
                .iter()
                .any(|descendant| descendant.identity == *actual)
            {
                return format!(
                    "{}::{}({copy})",
                    rust_object_type_name(self.package, expected),
                    rust_object_type_name(self.package, actual)
                );
            }
        }
        if let ValueType::Object(expected) = &value_type
            && let Some(ValueType::Object(actual)) = self.value_type(node)
            && actual != *expected
            && let Some(destination) = self
                .unit
                .descriptors
                .iter()
                .find(|object| {
                    object.identity.namespace == expected.namespace
                        && object.identity.name == expected.name
                })
                .or_else(|| {
                    self.package
                        .resolve_name_at(self.unit, node.span.start, &expected.name)
                        .and_then(|symbol| {
                            self.package
                                .units
                                .iter()
                                .find(|unit| unit.namespace == symbol.namespace)
                                .and_then(|unit| {
                                    unit.descriptors
                                        .iter()
                                        .find(|object| object.name == symbol.name)
                                })
                        })
                })
                .or_else(|| {
                    self.package.units.iter().find_map(|unit| {
                        unit.descriptors.iter().find(|object| {
                            object.identity.namespace == expected.namespace
                                && object.identity.name == expected.name
                                && object.kind == ObjectKind::Interface
                        })
                    })
                })
        {
            let expression = if self.text(node) == "this" {
                if self.object_requires_separation(&actual) {
                    "self.terrane_separate()".to_owned()
                } else {
                    "self.clone()".to_owned()
                }
            } else {
                self.expression_as(node, ValueType::Object(actual.clone()))
            };
            if destination.kind == ObjectKind::Interface {
                return format!(
                    "<{}>::from({expression})",
                    rust_object_type_name(self.package, expected)
                );
            }
            if self
                .package
                .class_dispatch_descendants(expected)
                .iter()
                .any(|descendant| descendant.identity == actual)
            {
                return format!(
                    "{}::{}({expression})",
                    rust_object_type_name(self.package, expected),
                    rust_object_type_name(self.package, &actual)
                );
            }
        }
        if let ValueType::Scalar(destination) = value_type
            && (node.kind != SyntaxKind::Literal
                || self.value_type(node) != Some(ValueType::Scalar(destination)))
            && let Some(Ok(constant)) = contextual_constant(self.source, node, destination)
        {
            return match constant {
                ContextualConstant::Integer(value) if destination == ScalarType::Int => {
                    adaptive_literal(&value.to_string())
                }
                ContextualConstant::Integer(value) => value.to_string(),
                ContextualConstant::Float32(value) => float32_literal(value),
                ContextualConstant::Float64(value) => float64_literal(value),
            };
        }
        if let ValueType::Scalar(destination) = value_type
            && let Some(ValueType::Scalar(source)) = self.value_type(node)
            && source != destination
            && is_numeric(source)
            && is_numeric(destination)
        {
            return self.numeric_destination(node, source, destination);
        }
        if let ValueType::Scalar(expected) = &value_type
            && let Some(
                ValueType::Reference(inner)
                | ValueType::MutableReference(inner)
                | ValueType::SharedReference(inner),
            ) = self.value_type(node)
            && inner.value_type_ref() == &ValueType::Scalar(*expected)
        {
            return format!("({}).clone()", self.expression(node));
        }
        if let ValueType::Scalar(scalar) = value_type
            && scalar != ScalarType::Int
            && scalar.is_integer()
            && node.kind == SyntaxKind::UnaryExpression
            && let UnaryExpr {
                operator: UnaryOperator::Negate,
                operand,
                ..
            } = UnaryExpr::new(node, self.unit)
        {
            return format!("-{}", self.expression(operand));
        }
        if self
            .native_field_type(node)
            .is_some_and(|projected| !projected.has_identity_representation())
        {
            return self.expression(node);
        }
        if let Some(value) = self.widen_async_callable_collection(node, &value_type) {
            return value;
        }
        if node.kind == SyntaxKind::MemberExpression
            && let ValueType::Object(identity) = &value_type
            && !self.value_type_owns_resource(&value_type)
        {
            if self.object_field_moves_from_temporary(node) {
                return self.expression(node);
            }
            let expression = self.expression(node);
            return if self.object_requires_separation(identity) {
                format!("({expression}).terrane_separate()")
            } else {
                format!("({expression}).clone()")
            };
        }
        if node.kind == SyntaxKind::MemberExpression
            && matches!(
                &value_type,
                ValueType::Scalar(ScalarType::String | ScalarType::Bytes)
                    | ValueType::List(_)
                    | ValueType::Map(_, _)
                    | ValueType::StringList
                    | ValueType::TextRangeList
                    | ValueType::Set(_)
                    | ValueType::Tuple(_, _)
                    | ValueType::Range
                    | ValueType::Entry(_, _)
                    | ValueType::UnorderedMap(_, _)
                    | ValueType::UnorderedSet(_)
            )
            && node.children.first().is_none_or(|receiver| {
                !matches!(self.value_type(receiver), Some(ValueType::Descriptor(_)))
            })
        {
            return format!("({}).clone()", self.expression(node));
        }
        if matches!(&value_type, ValueType::AsyncFunction(..))
            && !(matches!(
                node.kind,
                SyntaxKind::Name
                    | SyntaxKind::StaticMemberExpression
                    | SyntaxKind::MemberExpression
            ) && self.contract_for_call(node, false).is_some())
            && let Some(actual) = self.value_type(node)
            && let Some(adapter) = self.async_callable_adapter(&value_type, &actual)
        {
            let capture = self.expression_as(node, actual);
            return format!("{{ let callable = {capture}; {adapter} }}");
        }
        if self
            .unit
            .async_callable_joined_reads
            .contains_key(&node.span)
            && self.value_type(node).as_ref() == Some(&value_type)
            && let Some(value) = self.joined_async_callable_value(node, false)
        {
            return value;
        }
        match value_type {
            ValueType::List(item)
                if matches!(
                    item.value_type_ref(),
                    ValueType::InvocationScopedNative { .. }
                ) =>
            {
                self.expression(node)
            }
            ValueType::Scalar(ScalarType::Int) => self.adaptive_expression(node),
            ValueType::Scalar(ScalarType::Float32)
                if self.value_type(node) == Some(ValueType::Scalar(ScalarType::Float64)) =>
            {
                format!("({}) as f32", self.expression(node))
            }
            ValueType::Scalar(ScalarType::String)
                if node.kind == SyntaxKind::Name
                    && self.lazy_namespace_binding_type(node).is_some() =>
            {
                format!("(*{}).clone()", self.namespace_name(node))
            }
            value_type @ ValueType::List(_)
                if node.kind == SyntaxKind::Name
                    && self.is_builtin(node, "/core/collections::list") =>
            {
                rust_empty_collection(self.package, &value_type)
                    .expect("list is an empty collection constructor")
            }
            value_type @ ValueType::Tuple(_, _)
                if node.kind == SyntaxKind::Name
                    && self.is_builtin(node, "/core/collections::tuple") =>
            {
                rust_empty_collection(self.package, &value_type)
                    .expect("tuple is an empty collection constructor")
            }
            value_type @ ValueType::Set(_)
                if node.kind == SyntaxKind::Name
                    && self.is_builtin(node, "/core/collections::set") =>
            {
                rust_empty_collection(self.package, &value_type)
                    .expect("set is an empty collection constructor")
            }
            value_type @ ValueType::UnorderedSet(_)
                if node.kind == SyntaxKind::Name
                    && self.is_builtin(node, "/core/collections::unordered-set") =>
            {
                rust_empty_collection(self.package, &value_type)
                    .expect("unordered set is an empty collection constructor")
            }
            value_type @ ValueType::Map(_, _)
                if node.kind == SyntaxKind::Name
                    && self.is_builtin(node, "/core/collections::map") =>
            {
                rust_empty_collection(self.package, &value_type)
                    .expect("map is an empty collection constructor")
            }
            value_type @ ValueType::UnorderedMap(_, _)
                if node.kind == SyntaxKind::Name
                    && self.is_builtin(node, "/core/collections::unordered-map") =>
            {
                rust_empty_collection(self.package, &value_type)
                    .expect("unordered map is an empty collection constructor")
            }
            ValueType::PlatformStreamHandle | ValueType::PlatformCapability
                if node.kind == SyntaxKind::MemberExpression =>
            {
                format!("({}).clone()", self.expression(node))
            }
            ValueType::Object(_)
                if node.kind == SyntaxKind::Name
                    && self
                        .value_type(node)
                        .as_ref()
                        .is_some_and(|value_type| self.value_type_owns_resource(value_type)) =>
            {
                self.expression(node)
            }
            ValueType::Object(name)
                if node.kind == SyntaxKind::Name && self.object_requires_separation(&name) =>
            {
                format!("({}).terrane_separate()", self.expression(node))
            }
            value_type @ ValueType::Object(_)
                if node.kind == SyntaxKind::MemberExpression
                    && !self.value_type_owns_resource(&value_type)
                    && node.children.first().is_some_and(|receiver| {
                        self.binding_value_is_reused(receiver)
                            || self.non_consuming_capture_read(receiver)
                    }) =>
            {
                let expression = self.expression(node);
                if let ValueType::Object(name) = &value_type
                    && self.object_requires_separation(name)
                {
                    format!("({expression}).terrane_separate()")
                } else {
                    format!("({expression}).clone()")
                }
            }

            ValueType::Scalar(ScalarType::String | ScalarType::Bytes)
            | ValueType::List(_)
            | ValueType::Map(_, _)
            | ValueType::StringList
            | ValueType::TextRangeList
            | ValueType::Set(_)
            | ValueType::Tuple(_, _)
            | ValueType::Range
            | ValueType::Entry(_, _)
            | ValueType::UnorderedMap(_, _)
            | ValueType::UnorderedSet(_)
            | ValueType::Object(_)
                if self.text(node) == "this"
                    || node.kind == SyntaxKind::Name
                        && !self.is_async_mutable_capture(node)
                        && (self.binding_value_is_reused(node)
                            || self.non_consuming_capture_read(node)) =>
            {
                format!("({}).clone()", self.expression(node))
            }
            ValueType::List(_)
            | ValueType::Map(_, _)
            | ValueType::Set(_)
            | ValueType::Tuple(_, _)
            | ValueType::Range
            | ValueType::Entry(_, _)
            | ValueType::UnorderedMap(_, _)
            | ValueType::UnorderedSet(_)
            | ValueType::Object(_)
                if node.kind == SyntaxKind::Name =>
            {
                self.expression(node)
            }
            ValueType::AsyncFunction(..) | ValueType::Function(..)
                if node.kind == SyntaxKind::MemberExpression
                    && matches!(
                        node.children.as_slice(),
                        [receiver, member]
                            if self.callable_object_field(receiver, self.text(member))
                    ) =>
            {
                self.member(node, Some(&value_type))
            }
            ValueType::AsyncFunction(parameters, result, transferability, expected_effects)
                if matches!(
                    node.kind,
                    SyntaxKind::Name | SyntaxKind::StaticMemberExpression
                ) =>
            {
                let expected_mode = expected_effects.modes.written;
                let (declarations, arguments, tuple_arguments) =
                    callable_adapter_parameters(self.package, &parameters, expected_mode);
                let constructor = callable_constructor(
                    self.registry,
                    expected_mode,
                    expected_effects.borrowed_environment,
                    None,
                );
                let send = future_send_bound(transferability);
                let expected_throws = expected_effects.requires_throwing_abi();
                let actual = self.value_type(node);
                let (actual_mode, value_requires_throwing_abi) = match &actual {
                    Some(ValueType::AsyncFunction(_, _, _, effects)) => {
                        (effects.modes.written, effects.requires_throwing_abi())
                    }
                    _ => (InvocationMode::Shared, false),
                };
                if let Some(call) =
                    self.native_callable_invocation(node, &parameters, expected_throws, true)
                {
                    if let Some(abi) =
                        AsyncLoanAbi::new(self.package, &parameters, &result, &expected_effects)
                    {
                        let ty = abi.rust_type(
                            self.package,
                            &parameters,
                            &result,
                            transferability,
                            &expected_effects,
                        );
                        return abi.closure(
                            &ty,
                            (0..parameters.len()).map(|index| format!("argument_{index}")),
                            &format!("Box::pin(async move {{ {call} }}) as _"),
                        );
                    }
                    return format!(
                        "{constructor}(move |{declarations}| -> std::pin::Pin<Box<dyn Future<Output = _>{send}>> {{ Box::pin(async move {{ {call} }}) }})"
                    );
                }
                if let Some(contract) = self.contract_for_call(node, false) {
                    let actual_throws =
                        self.contract_requires_throwing_abi(contract, value_requires_throwing_abi);
                    let function = if node.kind == SyntaxKind::StaticMemberExpression {
                        self.static_member(node)
                    } else {
                        function_name(self.package, contract)
                    };
                    if let Some(abi) =
                        AsyncLoanAbi::new(self.package, &parameters, &result, &expected_effects)
                    {
                        let ty = abi.rust_type(
                            self.package,
                            &parameters,
                            &result,
                            transferability,
                            &expected_effects,
                        );
                        let output = if expected_throws && !actual_throws {
                            format!(
                                "Box::pin(async move {{ Ok({function}({arguments}).await) }}) as _"
                            )
                        } else {
                            format!("Box::pin({function}({arguments})) as _")
                        };
                        return abi.closure(
                            &ty,
                            (0..parameters.len()).map(|index| format!("argument_{index}")),
                            &output,
                        );
                    }
                    let future = if expected_throws && !actual_throws {
                        format!("Box::pin(async move {{ Ok({function}({arguments}).await) }})")
                    } else {
                        format!("Box::pin({function}({arguments}))")
                    };
                    format!(
                        "{constructor}(move |{declarations}| -> std::pin::Pin<Box<dyn Future<Output = _>{send}>> {{ {future} }})"
                    )
                } else if actual_mode == expected_mode
                    && (!expected_throws || value_requires_throwing_abi)
                {
                    let callable = self.expression(node);
                    if expected_mode == InvocationMode::Consuming
                        || expected_effects.borrowed_environment
                    {
                        callable
                    } else {
                        format!("({callable}).clone()")
                    }
                } else {
                    let callable = self.expression(node);
                    let capture = if actual_mode == InvocationMode::Consuming
                        || actual.as_ref().is_some_and(|value_type| {
                            !crate::semantics::value_type_is_cloneable(
                                self.package,
                                self.unit,
                                value_type,
                            )
                        }) {
                        callable
                    } else {
                        format!("({callable}).clone()")
                    };
                    let invocation = if actual_mode == InvocationMode::Shared {
                        format!("callable({arguments})")
                    } else {
                        format!("callable.call({tuple_arguments})")
                    };
                    let future = if expected_throws && !value_requires_throwing_abi {
                        format!(
                            "{{ let callable_future = {invocation}; Box::pin(async move {{ Ok(callable_future.await) }}) }}"
                        )
                    } else {
                        format!("Box::pin({invocation})")
                    };
                    format!(
                        "{{ let callable = {capture}; {constructor}(move |{declarations}| -> std::pin::Pin<Box<dyn Future<Output = _>{send}>> {{ {future} }}) }}"
                    )
                }
            }
            ValueType::AsyncFunction(parameters, result, transferability, expected_effects)
                if node.kind == SyntaxKind::MemberExpression =>
            {
                let [receiver, member] = node.children.as_slice() else {
                    return String::new();
                };
                let receiver_type = self
                    .value_type(receiver)
                    .expect("bound object method receiver must have a static type");
                let receiver = self.expression_as(receiver, receiver_type);
                let expected_mode = expected_effects.modes.written;
                let method_contract = self.contract_for_call(node, false);
                let actual_mode = method_contract.map_or(InvocationMode::Shared, |contract| {
                    contract.written_invocation_mode
                });
                let (declarations, arguments, _) =
                    callable_adapter_parameters(self.package, &parameters, expected_mode);
                let constructor = callable_constructor(
                    self.registry,
                    expected_mode,
                    expected_effects.borrowed_environment,
                    None,
                );
                let send = future_send_bound(transferability);
                let expected_throws = expected_effects.requires_throwing_abi();
                let value_requires_throwing_abi = matches!(
                    self.value_type(node),
                    Some(ValueType::AsyncFunction(_, _, _, effects))
                        if effects.requires_throwing_abi()
                );
                let actual_throws =
                    method_contract.map_or(value_requires_throwing_abi, |contract| {
                        self.contract_requires_throwing_abi(contract, value_requires_throwing_abi)
                            || self.trait_dispatch_throws(node, contract)
                    });
                let method = rust_name(self.text(member));
                let (capture, invocation, call) = match actual_mode {
                    InvocationMode::Shared => (
                        format!("std::sync::Arc::new({receiver})"),
                        "let receiver = receiver.clone(); ",
                        format!("receiver.{method}({arguments}).await"),
                    ),
                    InvocationMode::Mutable => {
                        self.registry.uses_async_invocation_gate.set(true);
                        self.registry.uses_async_mutable_state.set(true);
                        (
                            format!(
                                "(TerraneAsyncInvocationGate::new(), TerraneAsyncMutableState::new({receiver}))"
                            ),
                            "let __terrane_gate = receiver.0.share(); let receiver = receiver.1.share(); ",
                            format!(
                                "{{ let _invocation = __terrane_gate.enter().await; \
                                 let mut value = receiver.snapshot(); \
                                 let result = value.{method}({arguments}).await; \
                                 *receiver.lock() = value; result }}"
                            ),
                        )
                    }
                    InvocationMode::Consuming => (
                        receiver,
                        "",
                        format!("receiver.{method}({arguments}).await"),
                    ),
                };
                let body = if expected_throws && !actual_throws {
                    format!("Ok({call})")
                } else {
                    call
                };
                if let Some(abi) =
                    AsyncLoanAbi::new(self.package, &parameters, &result, &expected_effects)
                {
                    let ty = abi.rust_type(
                        self.package,
                        &parameters,
                        &result,
                        transferability,
                        &expected_effects,
                    );
                    let closure = abi.closure(
                        &ty,
                        (0..parameters.len()).map(|index| format!("argument_{index}")),
                        &format!("{invocation}Box::pin(async move {{ {body} }}) as _"),
                    );
                    return format!("{{ let receiver = {capture}; {closure} }}");
                }
                format!(
                    "{{ let receiver = {capture}; {constructor}(move |{declarations}| -> std::pin::Pin<Box<dyn Future<Output = _>{send}>> {{ {invocation}Box::pin(async move {{ {body} }}) }}) }}"
                )
            }
            ValueType::Function(parameters, _, expected_effects)
                if node.kind == SyntaxKind::MemberExpression =>
            {
                let [receiver, member] = node.children.as_slice() else {
                    unreachable!("bound method member has a receiver and selector")
                };
                let value_type = self.value_type(node);
                let value_requires_throwing_abi = matches!(
                    &value_type,
                    Some(ValueType::Function(_, _, effects)) if effects.requires_throwing_abi()
                );
                let method_contract = self.contract_for_call(node, false);
                let actual_throws =
                    method_contract.map_or(value_requires_throwing_abi, |contract| {
                        self.contract_requires_throwing_abi(contract, value_requires_throwing_abi)
                            || self.trait_dispatch_throws(node, contract)
                    });
                let actual_mode = method_contract.map_or_else(
                    || match &value_type {
                        Some(ValueType::Function(_, _, effects)) => effects.modes.written,
                        _ => InvocationMode::Shared,
                    },
                    |contract| contract.written_invocation_mode,
                );
                let expected_mode = expected_effects.modes.written;
                let expected_throws = expected_effects.requires_throwing_abi();
                let receiver_type = self
                    .value_type(receiver)
                    .expect("bound object method receiver must have a static type");
                let receiver = self.expression_as(receiver, receiver_type.clone());
                let (declarations, arguments, _) =
                    callable_adapter_parameters(self.package, &parameters, expected_mode);
                let argument_values = (0..parameters.len())
                    .map(|index| format!("argument_{index}"))
                    .collect::<Vec<_>>();
                let constructor = callable_constructor(
                    self.registry,
                    expected_mode,
                    expected_effects.borrowed_environment,
                    Some(&parameters),
                );
                let mutable = if actual_mode == InvocationMode::Mutable {
                    "mut "
                } else {
                    ""
                };
                if self.text(member) == "to-string"
                    && matches!(receiver_type, ValueType::Scalar(scalar) if scalar != ScalarType::Bytes)
                {
                    let body = "terrane_scalar_support::scalar_text(&receiver)";
                    let body = if expected_throws {
                        format!("Ok({body})")
                    } else {
                        body.to_owned()
                    };
                    return format!(
                        "{{ let receiver = {receiver}; {constructor}(move |{declarations}| {body}) }}"
                    );
                }
                if let ValueType::Scalar(float_type @ (ScalarType::Float32 | ScalarType::Float64)) =
                    receiver_type
                    && let Some(body) = self.float_call(
                        float_type,
                        self.text(member),
                        "receiver",
                        &argument_values,
                        node,
                    )
                {
                    let body = if expected_throws {
                        format!("Ok({body})")
                    } else {
                        body
                    };
                    return format!(
                        "{{ let {mutable}receiver = {receiver}; {constructor}(move |{declarations}| {body}) }}"
                    );
                }
                let method_name = self.contract_for_call(node, false).map_or_else(
                    || rust_name(self.text(member)),
                    |contract| function_name(self.package, contract),
                );
                let borrowed_arguments = self
                    .contract_for_call(node, false)
                    .filter(|contract| {
                        parameters.iter().enumerate().any(|(index, _)| {
                            self.interface_read_parameter(contract, index).is_some()
                                || self.borrows_text_parameter(contract, index)
                        })
                    })
                    .map(|contract| {
                        parameters
                            .iter()
                            .enumerate()
                            .map(|(index, parameter)| {
                                let name = format!("argument_{index}");
                                if self.borrows_text_parameter(contract, index) {
                                    return format!("&{name}");
                                }
                                if self.interface_read_parameter(contract, index).is_some_and(
                                    |projected| matches!(projected.ty,
                                        crate::rust_interop::projection::ProjectedType::Sequence { .. })
                                ) {
                                    return format!("({name}).as_vec()");
                                }
                                if self.interface_read_parameter(contract, index).is_some()
                                    && !matches!(
                                        parameter.value_type_ref(),
                                        ValueType::Reference(_)
                                            | ValueType::MutableReference(_)
                                    )
                                {
                                    format!("&{name}")
                                } else {
                                    name
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    });
                let method_arguments = borrowed_arguments.as_deref().unwrap_or(&arguments);
                let call = format!("receiver.{method_name}({method_arguments})");
                let body = if expected_throws && !actual_throws {
                    format!("Ok({call})")
                } else {
                    call
                };
                format!(
                    "{{ let {mutable}receiver = {receiver}; {constructor}(move |{declarations}| {body}) }}"
                )
            }
            ValueType::Function(parameters, _, expected_effects)
                if matches!(
                    node.kind,
                    SyntaxKind::Name | SyntaxKind::StaticMemberExpression
                ) =>
            {
                let expected_mode = expected_effects.modes.written;
                let (declarations, arguments, tuple_arguments) =
                    callable_adapter_parameters(self.package, &parameters, expected_mode);
                let constructor = callable_constructor(
                    self.registry,
                    expected_mode,
                    expected_effects.borrowed_environment,
                    Some(&parameters),
                );
                let expected_throws = expected_effects.requires_throwing_abi();
                let actual = self.value_type(node);
                let (actual_mode, value_requires_throwing_abi) = match &actual {
                    Some(ValueType::Function(_, _, effects)) => {
                        (effects.modes.written, effects.requires_throwing_abi())
                    }
                    _ => (InvocationMode::Shared, false),
                };
                if let Some(call) =
                    self.native_callable_invocation(node, &parameters, expected_throws, false)
                {
                    return format!("{constructor}(move |{declarations}| {call})");
                }
                if let Some(contract) = self.contract_for_call(node, false) {
                    let actual_throws =
                        self.contract_requires_throwing_abi(contract, value_requires_throwing_abi);
                    let borrows_text = self.borrows_text_parameter(contract, 0);
                    let function = if node.kind == SyntaxKind::StaticMemberExpression {
                        self.static_member(node)
                    } else {
                        function_name(self.package, contract)
                    };
                    if expected_mode == InvocationMode::Shared
                        && !borrows_text
                        && (!expected_throws || actual_throws)
                    {
                        format!("std::sync::Arc::new({function})")
                    } else {
                        let arguments = if borrows_text {
                            format!("&{arguments}")
                        } else {
                            arguments
                        };
                        let call = format!("{function}({arguments})");
                        let body = if expected_throws && !actual_throws {
                            format!("Ok({call})")
                        } else {
                            call
                        };
                        format!("{constructor}(move |{declarations}| {body})")
                    }
                } else if actual_mode == expected_mode
                    && (!expected_throws || value_requires_throwing_abi)
                {
                    let callable = self.expression(node);
                    if expected_mode == InvocationMode::Consuming
                        || expected_effects.borrowed_environment
                    {
                        callable
                    } else {
                        format!("({callable}).clone()")
                    }
                } else {
                    let callable = self.expression(node);
                    let capture = if actual_mode == InvocationMode::Consuming
                        || actual.as_ref().is_some_and(|value_type| {
                            !crate::semantics::value_type_is_cloneable(
                                self.package,
                                self.unit,
                                value_type,
                            )
                        }) {
                        callable
                    } else {
                        format!("({callable}).clone()")
                    };
                    let call = if actual_mode == InvocationMode::Shared {
                        format!("callable({arguments})")
                    } else {
                        format!("callable.call({tuple_arguments})")
                    };
                    let body = if expected_throws && !value_requires_throwing_abi {
                        format!("Ok({call})")
                    } else {
                        call
                    };
                    format!(
                        "{{ let callable = {capture}; {constructor}(move |{declarations}| {body}) }}"
                    )
                }
            }
            ValueType::AsyncFunction(parameters, _, transferability, expected_effects) => {
                let callable = self.expression(node);
                let actual = self.value_type(node);
                let (actual_mode, actual_throws) = match &actual {
                    Some(ValueType::AsyncFunction(_, _, _, effects)) => {
                        (effects.modes.written, effects.requires_throwing_abi())
                    }
                    _ => (InvocationMode::Shared, false),
                };
                let expected_mode = expected_effects.modes.written;
                let expected_throws = expected_effects.requires_throwing_abi();
                if actual_mode == expected_mode && (!expected_throws || actual_throws) {
                    callable
                } else {
                    let (declarations, arguments, tuple_arguments) =
                        callable_adapter_parameters(self.package, &parameters, expected_mode);
                    let constructor = callable_constructor(
                        self.registry,
                        expected_mode,
                        expected_effects.borrowed_environment,
                        None,
                    );
                    let capture = if actual_mode == InvocationMode::Consuming
                        || actual.as_ref().is_some_and(|value_type| {
                            !crate::semantics::value_type_is_cloneable(
                                self.package,
                                self.unit,
                                value_type,
                            )
                        }) {
                        callable
                    } else {
                        format!("({callable}).clone()")
                    };
                    let invocation = if actual_mode == InvocationMode::Shared {
                        format!("callable({arguments})")
                    } else {
                        format!("callable.call({tuple_arguments})")
                    };
                    let future = if expected_throws && !actual_throws {
                        format!(
                            "{{ let callable_future = {invocation}; Box::pin(async move {{ Ok(callable_future.await) }}) }}"
                        )
                    } else {
                        format!("Box::pin({invocation})")
                    };
                    let send = future_send_bound(transferability);
                    format!(
                        "{{ let callable = {capture}; {constructor}(move |{declarations}| -> std::pin::Pin<Box<dyn Future<Output = _>{send}>> {{ {future} }}) }}"
                    )
                }
            }
            ValueType::Function(parameters, _, expected_effects) => {
                let callable = self.expression(node);
                let actual = self.value_type(node);
                let (actual_mode, actual_throws) = match &actual {
                    Some(ValueType::Function(_, _, effects)) => {
                        (effects.modes.written, effects.requires_throwing_abi())
                    }
                    _ => (InvocationMode::Shared, false),
                };
                let expected_mode = expected_effects.modes.written;
                let expected_throws = expected_effects.requires_throwing_abi();
                if actual_mode == expected_mode && (!expected_throws || actual_throws) {
                    callable
                } else {
                    let (declarations, arguments, tuple_arguments) =
                        callable_adapter_parameters(self.package, &parameters, expected_mode);
                    let constructor = callable_constructor(
                        self.registry,
                        expected_mode,
                        expected_effects.borrowed_environment,
                        Some(&parameters),
                    );
                    let capture = if actual_mode == InvocationMode::Consuming {
                        callable
                    } else {
                        format!("({callable}).clone()")
                    };
                    let call = if actual_mode == InvocationMode::Shared {
                        format!("callable({arguments})")
                    } else {
                        format!("callable.call({tuple_arguments})")
                    };
                    let body = if expected_throws && !actual_throws {
                        format!("Ok({call})")
                    } else {
                        call
                    };
                    format!(
                        "{{ let callable = {capture}; {constructor}(move |{declarations}| {body}) }}"
                    )
                }
            }
            _ => self.expression(node),
        }
    }

    pub(super) fn map_constructor(
        &mut self,
        arguments: &SyntaxNode,
        kind: &str,
        key: ElementType,
        value: ElementType,
    ) -> String {
        let entries = arguments
            .children
            .iter()
            .map(|argument| {
                let value_node = argument.children.last().unwrap_or(argument);
                if argument.children.len() < 2
                    && matches!(self.value_type(value_node), Some(ValueType::Entry(_, _)))
                {
                    return self.expression_as(
                        value_node,
                        ValueType::Entry(key.clone(), value.clone()),
                    );
                }
                let name = argument
                    .children
                    .first()
                    .map(|name| self.text(name).to_owned())
                    .expect("validated named map entry");
                let value_expression = self.expression_as(value_node, value.value_type());
                format!(
                    "terrane_collection_support::Entry::new(String::from({name:?}), {value_expression})"
                )
            })
            .collect::<Vec<_>>();
        format!(
            "terrane_collection_support::{kind}::<{}, {}>::new(vec![{}])",
            rust_element_type(self.package, key),
            rust_element_type(self.package, value),
            entries.join(", ")
        )
    }

    pub(super) fn adaptive_expression(&mut self, node: &SyntaxNode) -> String {
        let expression = CheckedExpr::new(node, self.unit, self.package);
        match expression {
            CheckedExpr::Literal(literal) => integer_literal_for_adaptive(literal),
            CheckedExpr::Read(node) if self.small_int_binding(node).is_some() => {
                // A mutable async environment wraps the compact representation.
                // Load the value, not the cell, before widening it to `int`.
                let value = self.checked_expression(expression);
                format!("terrane_int_support::Int::from(({value}) as i128)")
            }
            CheckedExpr::Read(node) if self.is_async_mutable_capture(node) => {
                self.checked_expression(expression)
            }
            CheckedExpr::Read(node) if self.lazy_namespace_binding_type(node).is_some() => {
                format!("(*{}).clone()", self.namespace_name(node))
            }
            CheckedExpr::Read(node) => {
                let value = self.name(node);
                if self
                    .local_typed_binding(node)
                    .is_some_and(|binding| self.binding_may_be_unassigned(binding))
                {
                    value
                } else {
                    format!("({value}).clone()")
                }
            }
            CheckedExpr::Group(operand) => format!("({})", self.adaptive_expression(operand)),
            CheckedExpr::Unary(UnaryExpr {
                node,
                operator,
                operand,
            }) => match operator {
                UnaryOperator::Await => self.await_expression(node, operand),
                UnaryOperator::Move
                    if crate::semantics::ungrouped_expression(operand).kind == SyntaxKind::Name =>
                {
                    let operand = crate::semantics::ungrouped_expression(operand);
                    let value = self.moved_name(operand);
                    if self.small_int_binding(operand).is_some() {
                        format!("terrane_int_support::Int::from(({value}) as i128)")
                    } else {
                        value
                    }
                }
                UnaryOperator::Move => self.adaptive_expression(operand),
                UnaryOperator::Not | UnaryOperator::Negate | UnaryOperator::Complement => {
                    format!(
                        "{}{}",
                        unary_token(operator),
                        self.adaptive_expression(operand)
                    )
                }
                UnaryOperator::Borrow | UnaryOperator::BorrowMut | UnaryOperator::Share => {
                    self.checked_expression(expression)
                }
            },
            CheckedExpr::Binary(operation) => self.adaptive_binary(operation),
            CheckedExpr::Member {
                receiver,
                name: "length",
                ..
            } => {
                let expression = self.checked_expression(expression);
                if self
                    .receiver_value_type(receiver)
                    .as_ref()
                    .is_some_and(Self::length_yields_int)
                {
                    expression
                } else {
                    format!("terrane_int_support::Int::from({expression})")
                }
            }
            CheckedExpr::Member { node, receiver, .. }
                if matches!(
                    self.receiver_value_type(receiver),
                    Some(ValueType::Object(_))
                ) && self
                    .native_field_type(node)
                    .is_none_or(|projected| projected.has_identity_representation()) =>
            {
                if self.member_materializes_owned_value(node) {
                    return self.checked_expression(expression);
                }
                format!("({}).clone()", self.checked_expression(expression))
            }
            _ => self.checked_expression(expression),
        }
    }

    fn stable_adaptive_place(&mut self, node: &SyntaxNode) -> Option<String> {
        if node.kind != SyntaxKind::Name
            || !self.is_adaptive_expression(node)
            || self.small_int_binding(node).is_some()
            || self.is_async_mutable_capture(node)
        {
            return None;
        }
        if let Some(place) = self.namespace_scalar_place(node) {
            return Some(place);
        }
        let binding = self.local_typed_binding(node)?;
        if self.reference_backed(binding) {
            return None;
        }
        if let Some(value) = self.narrowed_storage_name(node, false, false) {
            return Some(format!("*{value}"));
        }
        if self.binding_may_be_unassigned(binding) {
            let value = self.available_storage_reference(binding, node, false);
            return Some(format!("*({value})"));
        }
        Some(self.expression(node))
    }

    fn adaptive_comparison_operand(&mut self, node: &SyntaxNode, scalar: ScalarType) -> String {
        if node.kind == SyntaxKind::GroupExpression
            && let [inner] = node.children.as_slice()
        {
            return self.adaptive_comparison_operand(inner, scalar);
        }
        // Rust comparison operators borrow places, including dereferenced refinements.
        // Shared/captured reads still need snapshots before evaluating a sibling operand.
        if scalar == ScalarType::Int
            && let Some(place) = self.stable_adaptive_place(node)
        {
            return place;
        }
        if node.kind == SyntaxKind::Name
            && let Some(
                ValueType::Reference(item)
                | ValueType::MutableReference(item)
                | ValueType::SharedReference(item),
            ) = self.value_type(node)
            && item.value_type() == ValueType::Scalar(scalar)
        {
            if self.receiver_needs_live_guard(node) || self.contains_guarded_read(node) {
                return self.expression_as(node, ValueType::Scalar(scalar));
            }
            return format!("*({})", self.expression(node));
        }
        self.expression_as(node, ValueType::Scalar(scalar))
    }

    // A shift count has its own representation, independent of the left operand.
    // Only the adaptive Int methods require lifting the count to Int.
    pub(super) fn fixed_shift_count_operand(&mut self, node: &SyntaxNode) -> String {
        let node = crate::semantics::ungrouped_expression(node);
        if let Some(place) = self.stable_adaptive_place(node) {
            return place;
        }
        if self.small_int_binding(node).is_some() {
            return self.expression(node);
        }
        let Some(ValueType::Scalar(scalar)) = self.receiver_value_type(node) else {
            unreachable!("checked shift count is an integer");
        };
        self.shift_operand(node, scalar)
    }

    pub(super) fn shift_operand(&mut self, node: &SyntaxNode, destination: ScalarType) -> String {
        let node = crate::semantics::ungrouped_expression(node);
        let value = match self.value_type(node) {
            Some(ValueType::Scalar(source)) => self
                .namespace_scalar_place(node)
                .map(|place| (source, place)),
            Some(
                ValueType::Reference(item)
                | ValueType::MutableReference(item)
                | ValueType::SharedReference(item),
            ) => match item.value_type() {
                ValueType::Scalar(source) => Some((source, self.receiver_expression(node))),
                _ => None,
            },
            _ => None,
        };
        if let Some((source, value)) = value {
            if source == destination {
                value
            } else {
                self.numeric_destination_value(node, &value, source, destination)
            }
        } else {
            self.expression_as(node, ValueType::Scalar(destination))
        }
    }

    fn adaptive_binary(
        &mut self,
        BinaryExpr {
            node,
            left,
            operator,
            right,
        }: BinaryExpr<'_>,
    ) -> String {
        use BinaryOperator as Op;
        let token = binary_token(operator);
        let operation = operator.adaptive_arithmetic();
        if operation.is_none()
            && !matches!(
                operator,
                Op::Add | Op::Subtract | Op::Multiply | Op::BitAnd | Op::BitOr | Op::BitXor
            )
        {
            let left = self.expression_as(left, ValueType::Scalar(ScalarType::Int));
            let right = self.expression_as(right, ValueType::Scalar(ScalarType::Int));
            return format!("({left} {token} {right})");
        }

        let may_fail = operation.is_some_and(|operation| {
            crate::semantics::adaptive_integer_may_fail(
                self.package,
                self.unit,
                operation,
                left,
                right,
            )
        });
        let operand = |emitter: &mut Self, operand| {
            if operation.is_some_and(AdaptiveIntegerArithmetic::is_shift) {
                emitter.shift_operand(operand, ScalarType::Int)
            } else {
                emitter.expression_as(operand, ValueType::Scalar(ScalarType::Int))
            }
        };
        let right_core = crate::semantics::ungrouped_expression(right);
        // Keep the left-hand snapshot when evaluating the right-hand side might
        // call user code, take a value, suspend or otherwise invalidate the place.
        let left_place = if matches!(right_core.kind, SyntaxKind::Name | SyntaxKind::Literal) {
            self.stable_adaptive_place(crate::semantics::ungrouped_expression(left))
        } else {
            None
        };
        let borrow_left = left_place.is_some();
        let left = left_place.unwrap_or_else(|| operand(self, left));
        let right_place = self.stable_adaptive_place(right_core);
        let borrow_right = right_place.is_some();
        let right = right_place.unwrap_or_else(|| operand(self, right));
        if let Some(operation) = operation {
            let helper = operation.helper();
            self.adaptive_arithmetic_result(
                format!("({left}).{helper}(&({right}))"),
                node,
                may_fail,
            )
        } else if borrow_left || borrow_right {
            format!("(&({left}) {token} &({right}))")
        } else {
            format!("({left} {token} {right})")
        }
    }

    pub(super) fn is_adaptive_expression(&self, node: &SyntaxNode) -> bool {
        self.value_type(node) == Some(ValueType::Scalar(ScalarType::Int))
    }

    pub(super) fn numeric_operation_type(
        &self,
        left: &SyntaxNode,
        right: &SyntaxNode,
    ) -> Option<ScalarType> {
        self.numeric_operation_type_with_references(left, right, false)
    }

    fn numeric_operation_type_with_references(
        &self,
        left: &SyntaxNode,
        right: &SyntaxNode,
        unwrap_references: bool,
    ) -> Option<ScalarType> {
        let scalar = |value_type| match value_type {
            ValueType::Scalar(scalar) => Some(scalar),
            ValueType::Reference(item)
            | ValueType::MutableReference(item)
            | ValueType::SharedReference(item)
                if unwrap_references =>
            {
                match item.value_type() {
                    ValueType::Scalar(scalar) => Some(scalar),
                    _ => None,
                }
            }
            _ => None,
        };
        let left_type = self.value_type(left).and_then(scalar);
        let right_type = self.value_type(right).and_then(scalar);
        if let Some(left_type) = left_type
            && is_numeric(left_type)
            && matches!(
                contextual_constant(self.source, right, left_type),
                Some(Ok(_))
            )
        {
            return Some(left_type);
        }
        if let Some(right_type) = right_type
            && is_numeric(right_type)
            && matches!(
                contextual_constant(self.source, left, right_type),
                Some(Ok(_))
            )
        {
            return Some(right_type);
        }
        match (left_type, right_type) {
            (Some(left), Some(right)) if left == right && is_numeric(left) => Some(left),
            (Some(left), Some(right)) if left.is_integer() && right.is_integer() => {
                Some(promoted_integer_type(left, right))
            }
            _ => None,
        }
    }
    fn borrowed_optional_presence_check(&mut self, place: &SyntaxNode, operator: &str) -> String {
        let (setup, value) = self.borrowed_receiver_parts(place);
        let presence = format!(
            "({value}).{}()",
            if operator == "==" {
                "is_none"
            } else {
                "is_some"
            }
        );
        if setup.is_empty() {
            presence
        } else {
            format!("{{ {setup} {presence} }}")
        }
    }

    pub(super) fn optional_presence_check(
        &mut self,
        operand: &SyntaxNode,
        operator: &str,
    ) -> String {
        let mut place = operand;
        while place.kind == SyntaxKind::GroupExpression
            && let Some(inner) = place.children.first()
        {
            place = inner;
        }
        if matches!(
            self.value_type(place),
            Some(
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            )
        ) {
            return self.borrowed_optional_presence_check(place, operator);
        }
        if place.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = place.children.as_slice()
            && matches!(
                self.receiver_value_type(receiver),
                Some(ValueType::Object(_) | ValueType::TaskOutcome(_))
            )
            && matches!(self.value_type(place), Some(ValueType::Optional(_)))
            && !self.is_throwable_value(receiver)
        {
            let member_name = self.text(member).to_owned();
            let task_outcome = matches!(
                self.receiver_value_type(receiver),
                Some(ValueType::TaskOutcome(_))
            );
            let (setup, receiver_value) = self.borrowed_receiver_parts(receiver);
            let access = if task_outcome {
                format!("&({receiver_value}).{member_name}")
            } else {
                let field = self
                    .native_field_name(self.receiver_value_type(receiver).as_ref(), &member_name);
                let required = self.receiver_value_type(receiver).is_some_and(|ty| {
                    matches!(ty, ValueType::Object(identity)
                        if source_field_is_required(self.package, &identity, &member_name))
                });
                let wrapped = self.wrapped_object_field(receiver, &member_name);
                match (wrapped, required) {
                    (true, true) => format!(
                        "({receiver_value}).terrane_field_{field}_slot().as_ref().expect(\"required field initialized\")"
                    ),
                    (true, false) => {
                        format!("({receiver_value}).terrane_field_{field}()")
                    }
                    (false, true) => format!(
                        "({receiver_value}).{field}.as_ref().expect(\"required field initialized\")"
                    ),
                    (false, false) => format!("&({receiver_value}).{field}"),
                }
            };
            let presence = format!(
                "({access}).{}",
                if operator == "==" {
                    "is_none()"
                } else {
                    "is_some()"
                }
            );
            return if setup.is_empty() {
                presence
            } else {
                format!("{{ {setup} {presence} }}")
            };
        }
        let value = if self.is_async_mutable_capture(place) {
            self.expression(place)
        } else if place.kind == SyntaxKind::Name {
            if let Some(binding) = self
                .local_typed_binding(place)
                .filter(|binding| binding.scope.is_some())
            {
                let storage = self.available_storage_reference(binding, place, false);
                if self.reference_backed(binding) {
                    return format!(
                        "{{ let __terrane_present = ({storage}).lock().expect(\"reference lock poisoned\").{}(); __terrane_present }}",
                        if operator == "==" {
                            "is_none"
                        } else {
                            "is_some"
                        }
                    );
                }
                storage
            } else {
                self.expression(operand)
            }
        } else {
            self.expression(operand)
        };
        if operator == "==" {
            format!("({value}).is_none()")
        } else {
            format!("({value}).is_some()")
        }
    }
    pub(super) fn optional_none_comparison(
        &mut self,
        left: &SyntaxNode,
        operator: &str,
        right: &SyntaxNode,
    ) -> Option<String> {
        if !matches!(operator, "==" | "!=") {
            return None;
        }
        let left_type = self.receiver_value_type(left);
        let right_type = self.receiver_value_type(right);
        let is_optional = |value_type| matches!(value_type, Some(ValueType::Optional(_)));
        let left_is_none = self.text(left).trim() == "none"
            || left_type == Some(ValueType::Scalar(ScalarType::None));
        let right_is_none = self.text(right).trim() == "none"
            || right_type == Some(ValueType::Scalar(ScalarType::None));
        if is_optional(left_type) && right_is_none {
            return Some(self.optional_presence_check(left, operator));
        }
        if left_is_none && is_optional(right_type) {
            return Some(self.optional_presence_check(right, operator));
        }
        let optional_origin = |mut operand: &SyntaxNode| {
            while operand.kind == SyntaxKind::GroupExpression
                && let Some(inner) = operand.children.first()
            {
                operand = inner;
            }
            self.local_typed_binding(operand).is_some_and(|binding| {
                matches!(self.flow_binding_type(binding), ValueType::Optional(_))
            })
        };
        let refined = if right_is_none && optional_origin(left) {
            Some(left)
        } else if left_is_none && optional_origin(right) {
            Some(right)
        } else {
            None
        };
        refined.map(|operand| self.optional_presence_check(operand, operator))
    }
    pub(super) fn string_comparison_operand(&mut self, node: &SyntaxNode) -> String {
        if let Some(name) = self.borrowed_key_name(node) {
            return name.to_owned();
        }
        if node.kind == SyntaxKind::Literal {
            crate::lowering::helpers::native_macro_literal(self.text(node))
        } else {
            format!("({}).as_str()", self.receiver_expression(node))
        }
    }

    pub(super) fn string_comparison_parts(
        &mut self,
        node: &SyntaxNode,
        snapshot: bool,
    ) -> (String, String) {
        if let Some(name) = self.borrowed_key_name(node) {
            return (String::new(), name.to_owned());
        }
        if let Some(parts) = self.throwable_text_parts(node, snapshot) {
            return parts;
        }
        if let Some(literal) = self.borrowed_string_literal(node) {
            return (String::new(), literal);
        }
        let name = self.fresh_read_binding_name("comparison_text");
        let value = if snapshot {
            self.read_snapshot(node)
        } else {
            format!("&({})", self.receiver_expression(node))
        };
        (
            format!("let {name} = {value}; "),
            format!("{name}.as_str()"),
        )
    }

    fn object_comparison_operand(&mut self, node: &SyntaxNode) -> (String, String) {
        if self.contains_guarded_read(node) {
            // Value lowering materializes guarded fields inside their own bounded
            // scope. Release that guard before evaluating a sibling, which may
            // reach the same owner through either the original handle or an alias.
            (String::new(), self.expression(node))
        } else {
            self.borrowed_receiver_parts(node)
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "binary lowering keeps operand effects and operator selection in source order"
    )]
    fn binary(&mut self, operation: BinaryExpr<'_>) -> String {
        use BinaryOperator as Op;
        let BinaryExpr {
            node,
            left,
            operator,
            right,
        } = operation;
        let mut result_type = None;
        if operator == Op::Add
            && *result_type.insert(operation.scalar_type(self.unit)) == Some(ScalarType::String)
        {
            return self.string_addition(node);
        }
        if operator == Op::Identity {
            let left_type = self.value_type(left);
            let right_type = self.value_type(right);
            let reference_items = match (&left_type, &right_type) {
                (
                    Some(ValueType::Reference(left) | ValueType::SharedReference(left)),
                    Some(ValueType::Reference(right) | ValueType::SharedReference(right)),
                ) => Some((left, right)),
                _ => None,
            };
            if let Some((left_item, right_item)) = reference_items
                && left_item == right_item
            {
                let left_expression = self.expression(left);
                let right_expression = self.expression(right);
                let left_pointer = if matches!(left_type, Some(ValueType::Reference(_))) {
                    if self.reference_uses_shared_storage(left) {
                        "std::sync::Weak::as_ptr(__terrane_identity_left)"
                    } else {
                        "std::ptr::from_ref(*__terrane_identity_left)"
                    }
                } else {
                    "std::sync::Arc::as_ptr(__terrane_identity_left)"
                };
                let right_pointer = if matches!(right_type, Some(ValueType::Reference(_))) {
                    if self.reference_uses_shared_storage(right) {
                        "std::sync::Weak::as_ptr(__terrane_identity_right)"
                    } else {
                        "std::ptr::from_ref(*__terrane_identity_right)"
                    }
                } else {
                    "std::sync::Arc::as_ptr(__terrane_identity_right)"
                };
                return format!(
                    "{{ let __terrane_identity_left = &({left_expression}); let __terrane_identity_right = &({right_expression}); std::ptr::eq({left_pointer}, {right_pointer}) }}"
                );
            }
            let result = matches!(
                (
                    self.descriptor_identity(left),
                    self.descriptor_identity(right),
                ),
                (Some(left), Some(right)) if left == right
            );
            let mut effects = Vec::new();
            if let Some(effect) = self.identity_operand_effect(left) {
                effects.push(effect);
            }
            if let Some(effect) = self.identity_operand_effect(right) {
                effects.push(effect);
            }
            return if effects.iter().all(String::is_empty) {
                result.to_string()
            } else {
                format!("{{ {} {result} }}", effects.join(" "))
            };
        }
        let token = binary_token(operator);
        if let Some(comparison) = self.optional_none_comparison(left, token, right) {
            return comparison;
        }
        let comparison = operator.is_comparison();
        if comparison
            && self.value_type(left) == Some(ValueType::Scalar(ScalarType::String))
            && self.value_type(right) == Some(ValueType::Scalar(ScalarType::String))
        {
            if self.throwable_text_member(left).is_none()
                && self.throwable_text_member(right).is_none()
            {
                let left = self.string_comparison_operand(left);
                let right = self.string_comparison_operand(right);
                return format!("({left} {token} {right})");
            }
            let snapshot_left = self.read_index_needs_snapshot(left, right);
            let (left_setup, left) = self.string_comparison_parts(left, snapshot_left);
            let (right_setup, right) = self.string_comparison_parts(right, false);
            return format!("{{ {left_setup}{right_setup}({left} {token} {right}) }}");
        }
        if comparison && let Some(value_type @ ValueType::Object(_)) = self.value_type(left) {
            // Borrow stable operands without moving them. Guarded reads instead
            // produce bounded snapshots before sibling evaluation.
            let (trait_name, method) = match operator {
                Op::Equal => ("PartialEq", "eq"),
                Op::NotEqual => ("PartialEq", "ne"),
                Op::Less => ("PartialOrd", "lt"),
                Op::LessOrEqual => ("PartialOrd", "le"),
                Op::Greater => ("PartialOrd", "gt"),
                Op::GreaterOrEqual => ("PartialOrd", "ge"),
                _ => unreachable!("comparison operator checked above"),
            };
            let rust_type = rust_value_type(self.package, value_type);
            let (left_setup, left) = self.object_comparison_operand(left);
            let (right_setup, right) = self.object_comparison_operand(right);
            return format!(
                "{{ {left_setup} let __terrane_comparison_left = &({left}); \
                 {right_setup} let __terrane_comparison_right = &({right}); \
                 <{rust_type} as std::cmp::{trait_name}>::{method}(\
                 __terrane_comparison_left, __terrane_comparison_right) }}"
            );
        }
        let left_is_small = self.small_int_binding(left).is_some()
            || matches!(
                contextual_constant(self.source, left, ScalarType::Int64),
                Some(Ok(_))
            );
        let right_is_small = self.small_int_binding(right).is_some()
            || matches!(
                contextual_constant(self.source, right, ScalarType::Int64),
                Some(Ok(_))
            );
        if comparison && left_is_small && right_is_small {
            let left = if self.small_int_binding(left).is_some() {
                self.expression(left)
            } else {
                self.expression_as(left, ValueType::Scalar(ScalarType::Int64))
            };
            let right = if self.small_int_binding(right).is_some() {
                self.expression(right)
            } else {
                self.expression_as(right, ValueType::Scalar(ScalarType::Int64))
            };
            return format!("({left} {token} {right})");
        }
        if comparison
            && (self.is_adaptive_expression(left)
                || self.numeric_operation_type_with_references(left, right, true)
                    == Some(ScalarType::Int))
        {
            let left = self.adaptive_comparison_operand(left, ScalarType::Int);
            let right = self.adaptive_comparison_operand(right, ScalarType::Int);
            return format!("({left} {token} {right})");
        }
        let result_type = *result_type.get_or_insert_with(|| operation.scalar_type(self.unit));
        if result_type == Some(ScalarType::Int) {
            return self.adaptive_binary(operation);
        }
        if let Some(operation_type) = result_type
            && let Some(arithmetic) = operation.fixed_integer_arithmetic(self.unit, operation_type)
        {
            let (left, right) = if operator.shift_helper().is_some() {
                let left = self.shift_operand(left, operation_type);
                let right = self.fixed_shift_count_operand(right);
                (left, format!("&({right})"))
            } else {
                let operation_type = ValueType::Scalar(operation_type);
                let left =
                    Self::unwrapped_expression(self.expression_as(left, operation_type.clone()));
                let right = Self::unwrapped_expression(self.expression_as(right, operation_type));
                (left, right)
            };
            return match arithmetic {
                FixedIntegerArithmetic::Checked(helper) => {
                    let call = format!("terrane_int_support::fixed_{helper}({left}, {right})");
                    self.fallible(call, node)
                }
                FixedIntegerArithmetic::PositiveRemainder => {
                    format!("({left}).rem_euclid({right})")
                }
            };
        }
        let operation_type = if comparison {
            self.numeric_operation_type_with_references(left, right, true)
        } else {
            self.numeric_operation_type(left, right)
        };
        if let Some(operation_type) = operation_type {
            let left = if comparison {
                self.adaptive_comparison_operand(left, operation_type)
            } else {
                self.expression_as(left, ValueType::Scalar(operation_type))
            };
            let right = if comparison {
                self.adaptive_comparison_operand(right, operation_type)
            } else {
                self.expression_as(right, ValueType::Scalar(operation_type))
            };
            return format!("({left} {token} {right})");
        }
        format!(
            "({} {token} {})",
            self.receiver_expression(left),
            self.receiver_expression(right)
        )
    }

    fn type_membership(
        &mut self,
        value: &SyntaxNode,
        descriptor_type: Option<ScalarType>,
        descriptor_category: Option<TypeCategory>,
    ) -> String {
        if let Some(binding) = self.union_binding(value)
            && let Some(category) = descriptor_category
        {
            let union_name = union_type_name(&binding);
            let expression = self.available_storage_reference(&binding, value, false);
            let matching = self
                .union_arms(&binding)
                .iter()
                .enumerate()
                .filter(|(_, arm)| {
                    crate::semantics::descriptor_conforms_to(self.unit, arm, category)
                })
                .map(|(index, _)| format!("{union_name}::Arm{index}(_)"))
                .collect::<Vec<_>>();
            return if matching.is_empty() {
                format!("{{ let _ = &{expression}; false }}")
            } else {
                format!("matches!(&{expression}, {})", matching.join(" | "))
            };
        }
        if let Some(binding) = self.union_binding(value)
            && let Some(descriptor) = descriptor_type
            && let Some(index) = self
                .union_arms(&binding)
                .iter()
                .position(|arm| *arm == ValueType::Scalar(descriptor))
        {
            let union_name = union_type_name(&binding);
            let expression = self.available_storage_reference(&binding, value, false);
            return format!("matches!(&{expression}, {union_name}::Arm{index}(_))");
        }
        let value_type = self.value_type(value);
        if let Some(category) = descriptor_category {
            return self.category_membership(value, value_type, category);
        }
        if let Some(destination) = descriptor_type
            && let Some(result) = contextual_constant(self.source, value, destination)
        {
            return result.is_ok().to_string();
        }
        let optional_inner = match value_type.clone() {
            Some(ValueType::Optional(inner)) => Some(*inner),
            _ => None,
        };
        if let Some(inner) = optional_inner {
            let value = self.expression(value);
            return match descriptor_type {
                Some(ScalarType::None) => format!("({value}).is_none()"),
                Some(descriptor) if inner == ValueType::Scalar(descriptor) => {
                    format!("({value}).is_some()")
                }
                _ => format!("{{ let _ = {value}; false }}"),
            };
        }
        let result = matches!(
            (value_type, descriptor_type),
            (Some(ValueType::Scalar(value)), Some(descriptor)) if value == descriptor
        );
        let effect = if value.kind == SyntaxKind::Name {
            let expression = Self::unwrapped_expression(self.expression(value));
            format!("let _ = &{expression};")
        } else {
            Self::discarded_expression(self.expression(value))
        };
        format!("{{ {effect} {result} }}")
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "category membership matches the optional recursive value type as one decision"
    )]
    pub(super) fn category_membership(
        &mut self,
        node: &SyntaxNode,
        value_type: Option<ValueType>,
        category: TypeCategory,
    ) -> String {
        let optional_inner = match value_type.clone() {
            Some(ValueType::Optional(inner)) => Some(*inner),
            _ => None,
        };
        if let Some(inner) = optional_inner {
            let value = self.expression(node);
            let conforms = crate::semantics::descriptor_conforms_to(self.unit, &inner, category);
            return if conforms {
                format!("({value}).is_some()")
            } else {
                format!("{{ let _ = {value}; false }}")
            };
        }
        let result = value_type.as_ref().is_some_and(|value_type| {
            crate::semantics::descriptor_conforms_to(self.unit, value_type, category)
        });
        let effect = if node.kind == SyntaxKind::Name {
            let expression = Self::unwrapped_expression(self.expression(node));
            format!("let _ = &{expression};")
        } else {
            Self::discarded_expression(self.expression(node))
        };
        format!("{{ {effect} {result} }}")
    }

    pub(super) fn identity_operand_effect(&mut self, node: &SyntaxNode) -> Option<String> {
        let effect = if node.kind == SyntaxKind::MemberExpression
            && node
                .children
                .get(1)
                .is_some_and(|member| self.text(member) == "type")
        {
            node.children.first()?
        } else {
            node
        };
        matches!(self.value_type(effect), Some(ValueType::Scalar(_)))
            .then(|| Self::discarded_expression(self.expression(effect)))
    }

    pub(super) fn unwrapped_expression(mut expression: String) -> String {
        let bytes = expression.as_bytes();
        if bytes.len() <= 2 || bytes.first() != Some(&b'(') || bytes.last() != Some(&b')') {
            return expression;
        }
        let Ok(mut tokens) = expression.parse::<TokenStream>() else {
            return expression;
        };
        let mut wrappers = 0;
        loop {
            let remaining = &bytes[wrappers..bytes.len() - wrappers];
            if remaining.len() <= 2
                || remaining.first() != Some(&b'(')
                || remaining.last() != Some(&b')')
            {
                break;
            }
            let mut current = tokens.clone().into_iter();
            let Some(TokenTree::Group(group)) = current.next() else {
                break;
            };
            if group.delimiter() != Delimiter::Parenthesis || current.next().is_some() {
                break;
            }
            let inner = group.stream();
            // A top-level comma may form a tuple; conservatively keep generic
            // and closure wrappers too. Rust IR canonicalization removes extras.
            if inner.is_empty()
                || inner
                    .clone()
                    .into_iter()
                    .any(|token| matches!(token, TokenTree::Punct(punct) if punct.as_char() == ','))
            {
                break;
            }
            wrappers += 1;
            tokens = inner;
        }
        if wrappers != 0 {
            // Ordinary comments disappear from tokens, so the final ')' byte need
            // not close the group. Only strip bytes that preserve its token stream.
            let candidate = &expression[wrappers..expression.len() - wrappers];
            let Ok(candidate_tokens) = candidate.parse::<TokenStream>() else {
                return expression;
            };
            if candidate_tokens.to_string() != tokens.to_string() {
                return expression;
            }
            expression.truncate(expression.len() - wrappers);
            drop(expression.drain(..wrappers));
        }
        expression
    }

    pub(super) fn discarded_expression(expression: String) -> String {
        format!("let _ = {};", Self::unwrapped_expression(expression))
    }

    pub(super) fn binding_value_is_reused(&self, node: &SyntaxNode) -> bool {
        self.local_typed_binding(node).is_some_and(|binding| {
            binding_read_value_is_reused(self.package, binding.span, node.span)
        })
    }

    pub(in crate::lowering) fn value_type(&self, node: &SyntaxNode) -> Option<ValueType> {
        if node.kind == SyntaxKind::Name
            && !self.self_initializers.is_empty()
            && let Some(binding) = self.local_binding_identity(node)
            && let Some((_, identity)) = self
                .self_initializers
                .iter()
                .rev()
                .find(|(span, _)| *span == binding)
        {
            return Some(ValueType::Object(identity.clone()));
        }
        if let Some(effective) = &self.current_object
            && let Some(designator) =
                crate::semantics::self_construction_designator(self.unit, node)
        {
            let mut effective = effective.clone();
            if designator.kind == SyntaxKind::AppliedType
                && let Some(ValueType::Object(written)) = self.unit.inferred_value_type(node)
            {
                effective = effective.with_type_arguments(written.type_arguments.clone());
            }
            return Some(ValueType::Object(effective));
        }
        if let Some(value_type) =
            self.unit
                .flow_types
                .get(&(node.span.file, node.span.start, node.span.end))
        {
            return Some(value_type.clone());
        }
        if let Some(value_type) = self.unit.inferred_value_type(node) {
            return Some(value_type);
        }
        match node.kind {
            SyntaxKind::Literal => match self.text(node).trim() {
                text if text.starts_with("b'") => Some(ValueType::Scalar(ScalarType::Bytes)),
                text if text.starts_with('\'') || text.starts_with('>') => {
                    Some(ValueType::Scalar(ScalarType::String))
                }
                text if text.contains('.') => Some(ValueType::Scalar(ScalarType::Float64)),
                text if text.chars().all(|character| {
                    character.is_ascii_hexdigit() || matches!(character, '_' | 'x' | 'o' | 'b')
                }) =>
                {
                    Some(ValueType::Scalar(ScalarType::Int))
                }
                _ => None,
            },
            SyntaxKind::Name => {
                let name = self.text(node).trim();
                self.unit
                    .typed_bindings
                    .iter()
                    .rev()
                    .find(|binding| {
                        binding.name == name
                            && binding.is_visible_at(self.source.id(), node.span.start)
                    })
                    .map(|binding| {
                        narrowed_value_type(self.unit, node, &self.unit.typed_bindings)
                            .unwrap_or_else(|| binding.value_type.clone())
                    })
                    .or_else(|| {
                        self.parameter_types
                            .iter()
                            .find(|(parameter, _)| parameter == name)
                            .map(|(_, value_type)| {
                                narrowed_value_type(self.unit, node, &self.unit.typed_bindings)
                                    .unwrap_or_else(|| value_type.clone())
                            })
                    })
            }
            SyntaxKind::TypeExpression
            | SyntaxKind::GroupExpression
            | SyntaxKind::UnaryExpression => node
                .children
                .last()
                .and_then(|child| self.value_type(child)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Emitter;

    #[test]
    fn unwrap_expression_boundaries() {
        for (input, expected) in [
            ("((a + b))", "a + b"),
            ("( (a + b) )", " (a + b) "),
            ("(a, b)", "(a, b)"),
            ("(a,)", "(a,)"),
            ("(f::<A, B>())", "(f::<A, B>())"),
            ("(|a, b| a < b)", "(|a, b| a < b)"),
            ("(a) + (b)", "(a) + (b)"),
            ("(a)(b)", "(a)(b)"),
            ("()", "()"),
            ("( )", "( )"),
            ("((()))", "()"),
            ("(\"unterminated)", "(\"unterminated)"),
            (" (a + b) ", " (a + b) "),
            ("(true) // see (docs)", "(true) // see (docs)"),
            ("((true) // see (docs)\n)", "(true) // see (docs)\n"),
            ("((true) /* docs */)", "(true) /* docs */"),
            ("(/* docs */ true)", "/* docs */ true"),
            ("(\"// see (docs)\")", "\"// see (docs)\""),
            ("(r#\")(\"#)", "r#\")(\"#"),
            ("(b')')", "b')'"),
        ] {
            assert_eq!(
                Emitter::unwrapped_expression(input.to_owned()),
                expected,
                "{input:?}"
            );
        }
    }
}
