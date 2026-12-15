use super::InvocationSite;
use crate::lowering::emitter::members::GuardScope;
use crate::lowering::prelude::*;
use crate::rust_interop::projection::{NativeDispatch, NativeInvocation};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CallableField {
    Static,
    Instance,
}

pub(super) struct TargetContext<'a> {
    pub(super) contract: Option<&'a FunctionContract>,
    pub(super) dependency_contract: bool,
    pub(super) native_macro_path: Option<&'a str>,
    pub(super) callable_field: Option<CallableField>,
    pub(super) projected_function: Option<&'a NativeInvocation>,
    pub(super) specialization: Option<&'a crate::semantics::ProjectedCallSpecialization>,
    pub(super) shared_async_receiver: bool,
    pub(super) guarded_method_receiver: Option<&'a (String, String)>,
    pub(super) native_owned_argument_future: bool,
}

pub(super) struct InvocationTarget {
    pub(super) name: String,
    pub(super) native_input_setup: String,
    pub(super) native_receiver_setup: String,
    pub(super) native_member_receiver: Option<String>,
    pub(super) owns_async_receiver: bool,
}

impl Emitter<'_> {
    #[expect(
        clippy::too_many_lines,
        reason = "target selection and receiver dispatch share call-lowering state"
    )]
    pub(super) fn invocation_target(
        &mut self,
        site: &InvocationSite<'_>,
        context: &TargetContext<'_>,
        shared_argument_setup: &mut String,
        native_arguments: &mut String,
    ) -> InvocationTarget {
        let InvocationSite {
            node,
            callee,
            source_method_application,
            ..
        } = *site;
        let TargetContext {
            contract,
            dependency_contract,
            native_macro_path,
            callable_field,
            projected_function,
            specialization,
            shared_async_receiver,
            guarded_method_receiver,
            native_owned_argument_future,
        } = *context;
        let target_path = projected_function.map(|function| function.target_path.as_str());
        let mut native_member_receiver = None;
        let native_receiver = callee.children.first().filter(|_| {
            projected_function.is_some() && callee.kind == SyntaxKind::MemberExpression
        });
        let chain_receiver =
            native_receiver.is_some_and(|receiver| self.unclosed_native_graph(receiver));
        let expression_scoped_receiver = native_receiver.is_some_and(|receiver| {
            matches!(
                self.value_type(receiver),
                Some(ValueType::InvocationScopedNative {
                    expression_scoped: true,
                    ..
                })
            )
        });
        // Source receiver/argument evaluation belongs to the caller's error/async
        // context, not inside the native call's synchronous panic catcher.
        let stage_future_receiver = !chain_receiver
            && !native_owned_argument_future
            && projected_function.is_some_and(|function| !function.immediate());
        // A temporary loan or checked conversion can stage an otherwise
        // infallible argument. Use the actual operand prefix, not its effects,
        // to decide whether a computed receiver must precede it.
        let stage_immediate_receiver = if let (Some(receiver), Some(function)) =
            (native_receiver, projected_function)
            && function.immediate()
            && function.chain_role.is_none()
            && !chain_receiver
            && !expression_scoped_receiver
            && guarded_method_receiver.is_none()
        {
            let receiver = crate::semantics::ungrouped_expression(receiver);
            if receiver.kind == SyntaxKind::Name {
                !native_arguments.is_empty()
                    && function
                        .receiver
                        .is_some_and(crate::rust_interop::projection::Receiver::consumes)
            } else {
                !native_arguments.is_empty()
                    || function.dispatch == NativeDispatch::Qualified
                    || self.contains_await(receiver)
                    || self.expression_throws_synchronously(receiver)
            }
        } else {
            false
        };
        let mut native_input_setup = String::new();
        let mut native_receiver_setup = String::new();
        let mut owns_async_receiver = false;
        let mut native_input_index = 0;
        let mut stage_native_input = |value: String| {
            let name = format!("__terrane_native_input_{native_input_index}");
            native_input_index += 1;
            write!(native_input_setup, "let {name} = {value}; ").unwrap();
            name
        };
        let name = if let Some(path) = native_macro_path {
            path.to_owned()
        } else if let Some(function) = self.source_applied_function(callee) {
            function
        } else if callee.kind == SyntaxKind::ConstructionExpression
            && crate::semantics::self_construction_designator(self.unit, node).is_some()
            && let Some(ValueType::Object(effective)) = self.value_type(node)
        {
            format!(
                "{}::terrane_construct",
                rust_source_type_application(self.package, &effective).replacen('<', "::<", 1)
            )
        } else if callee.kind == SyntaxKind::ConstructionExpression {
            callee
                .children
                .first()
                .and_then(|designator| self.class_designator(designator))
                .map_or_else(String::new, |object| {
                    let identity = match self.value_type(node) {
                        Some(ValueType::Object(identity))
                            if identity.namespace == object.identity.namespace
                                && identity.name == object.identity.name
                                && identity.is_unsafe == object.identity.is_unsafe =>
                        {
                            identity
                        }
                        _ => object.identity.clone(),
                    };
                    format!(
                        "{}::terrane_construct",
                        rust_source_type_application(self.package, &identity)
                            .replacen('<', "::<", 1)
                    )
                })
        } else if callable_field == Some(CallableField::Static) {
            format!("({})", self.expression(callee))
        } else if let [receiver, member] = callee.children.as_slice()
            && callee.kind == SyntaxKind::StaticMemberExpression
            && let Some(target) = self.self_static_method_target(
                receiver,
                member,
                crate::syntax::call_is_unsafe(node),
                &[],
            )
        {
            target
        } else if let [receiver, member] = callee.children.as_slice()
            && callee.kind == SyntaxKind::StaticMemberExpression
            && let Some(object) = self.class_designator(receiver)
        {
            let applied_identity = crate::semantics::class_designator_identity(self.unit, receiver)
                .unwrap_or_else(|| object.identity.clone());
            if let Some(target) = specialization.and_then(|plan| plan.native_target.as_ref()) {
                target.clone()
            } else if specialization
                .is_some_and(|specialization| specialization.direct_projected_call)
                && let Some(path) = target_path
            {
                rust_value_path(path)
            } else if let Some(contract) = contract.filter(|_| dependency_contract) {
                self.projected_static_target(contract, projected_function, &applied_identity)
            } else {
                let rust_type = rust_source_type_application(self.package, &applied_identity);
                format!(
                    "{}::terrane_static_{}",
                    rust_type.replacen('<', "::<", 1),
                    rust_name(self.text(member))
                )
            }
        } else if let [receiver, member] = callee.children.as_slice()
            && callable_field == Some(CallableField::Instance)
        {
            let mode = self
                .value_type(callee)
                .and_then(|value_type| match value_type {
                    ValueType::Function(_, _, effects)
                    | ValueType::AsyncFunction(_, _, _, effects) => Some(effects.modes.written),
                    _ => None,
                });
            if mode == Some(InvocationMode::Mutable) {
                // The owned mutable carrier synchronizes its environment through
                // &self. Borrow the stored payload without cloning its state or
                // requiring a mutable borrow of the initialization slot.
                if let Some((setup, place, _)) = self.projected_field_place_parts(
                    callee,
                    receiver,
                    member,
                    false,
                    GuardScope::Expression,
                ) {
                    shared_argument_setup.push_str(&setup);
                    place
                } else {
                    self.expression(callee)
                }
            } else {
                format!("({})", self.expression(callee))
            }
        } else if callee.kind == SyntaxKind::Name
            && matches!(
                self.value_type(callee),
                Some(ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects))
                    if effects.modes.written == InvocationMode::Consuming
            )
            && let Some(payload) = self.narrowed_storage_name(callee, true, false)
        {
            payload
        } else if let Some(contract) = &contract
            && contract.owner.is_none()
        {
            if (specialization.is_some_and(|specialization| specialization.direct_projected_call)
                || projected_function.is_some_and(|operation| {
                    operation.chain_role == Some(crate::rust_interop::projection::ChainRole::Root)
                }))
                && let Some(path) = target_path
            {
                rust_value_path(path)
            } else {
                if dependency_contract {
                    self.registry
                        .native_wrappers
                        .borrow_mut()
                        .insert(contract.span);
                }
                function_name(self.package, contract)
            }
        } else if let Some(projected) = projected_function
            && projected.dispatch == NativeDispatch::ScopedAwait
            && let [receiver, _] = callee.children.as_slice()
        {
            let receiver = crate::semantics::ungrouped_expression(receiver);
            native_member_receiver = Some(if receiver.kind == SyntaxKind::CallExpression {
                // Evaluate before the inputs, but borrow only where the native
                // future is built. A select case moves this owner into its task.
                let owner = stage_native_input(self.expression(receiver));
                format!("&{owner}")
            } else {
                let (_, loan) = self.native_receiver_loan(receiver, false, false);
                stage_native_input(loan)
            });
            specialization
                .and_then(|plan| plan.native_target.clone())
                .expect("immediately awaited native method has a proven target")
        } else if let [receiver, _member] = callee.children.as_slice()
            && let Some(projected) = projected_function
            && let Some(identity) = self.projected_receiver_identity(receiver)
            && let Some(path) = self
                .package
                .projection
                .foreign_rust_path(&identity.namespace, &identity.name)
                .map(str::to_owned)
            && self
                .package
                .projection
                .borrowed_struct_view(&path)
                .is_some()
        {
            let consuming = projected
                .receiver
                .is_some_and(crate::rust_interop::projection::Receiver::consumes);
            let source = if consuming {
                self.consuming_native_receiver_expression(receiver)
            } else if let Some((_, receiver)) = &guarded_method_receiver {
                format!("&*({receiver})")
            } else {
                format!("&({})", self.native_receiver_expression(receiver, false))
            };
            let owner = format!("__terrane_descriptor_owner_{}", node.span.start);
            let view_name = format!("__terrane_descriptor_view_{}", node.span.start);
            write!(shared_argument_setup, "let {owner} = {source}; ").expect("writing cannot fail");
            let (setup, view) = projected_descriptor_view(self.package, &path, &owner, consuming)
                .expect("descriptor view has a native constructor");
            write!(shared_argument_setup, "{setup}let {view_name} = {view}; ")
                .expect("writing cannot fail");
            if let Some(native_path) = projected.native_path() {
                native_member_receiver = Some(if consuming {
                    view_name
                } else {
                    format!("&{view_name}")
                });
                native_path.to_owned()
            } else {
                format!("({view_name}).{}", rust_name(&projected.name))
            }
        } else if let [receiver, _member] = callee.children.as_slice()
            && let Some(projected) = projected_function
            && let Some(native_path) = projected.native_path()
        {
            let receiver = crate::semantics::ungrouped_expression(receiver);
            let stage_receiver = stage_future_receiver || stage_immediate_receiver;
            let receiver = match projected.receiver {
                Some(
                    mode @ (crate::rust_interop::projection::Receiver::Borrow
                    | crate::rust_interop::projection::Receiver::MutableBorrow),
                ) => {
                    let mutable = mode == crate::rust_interop::projection::Receiver::MutableBorrow;
                    if let Some((_, guard)) = &guarded_method_receiver {
                        let borrow = if mutable { "&mut " } else { "&" };
                        format!("{borrow}*({guard})")
                    } else if stage_immediate_receiver {
                        let (setup, loan) =
                            self.stage_native_method_loan(receiver, mutable, native_arguments);
                        native_receiver_setup = setup;
                        loan
                    } else {
                        let (setup, loan) =
                            self.native_receiver_loan(receiver, mutable, stage_receiver);
                        native_receiver_setup.push_str(&setup);
                        if stage_receiver {
                            // Establish the lender's type before a qualified native
                            // invocation imposes its deref target as a coercion context.
                            stage_native_input(loan)
                        } else {
                            loan
                        }
                    }
                }
                Some(crate::rust_interop::projection::Receiver::Move) => {
                    let value = self.consuming_native_receiver_expression(receiver);
                    if stage_receiver {
                        stage_native_input(value)
                    } else {
                        value
                    }
                }
                Some(crate::rust_interop::projection::Receiver::DerefMove(depth)) => {
                    let value = format!(
                        "{}({})",
                        "*".repeat(depth),
                        self.consuming_native_receiver_expression(receiver)
                    );
                    if stage_receiver {
                        stage_native_input(value)
                    } else {
                        value
                    }
                }
                Some(crate::rust_interop::projection::Receiver::BoxedMove) => {
                    let value = format!(
                        "Box::new({})",
                        self.consuming_native_receiver_expression(receiver)
                    );
                    if stage_receiver {
                        stage_native_input(value)
                    } else {
                        value
                    }
                }
                _ => self.receiver_expression(receiver),
            };
            let receiver = if native_owned_argument_future {
                Self::staged_native_future_receiver(&receiver, shared_argument_setup)
            } else {
                receiver
            };
            native_member_receiver = Some(receiver);
            native_path.to_owned()
        } else if let [receiver, _] = callee.children.as_slice()
            && let Some(
                crate::rust_interop::projection::ProjectedEnumOperation::SelectOptionalVariant {
                    path,
                },
            ) = projected_function.and_then(|operation| operation.enum_operation.as_ref())
        {
            native_member_receiver = Some(self.native_receiver_expression(receiver, false));
            format!("(|input| match input {{ Some({path}(value)) => Some(value), _ => None }})")
        } else if let [receiver, _member] = callee.children.as_slice()
            && let Some(projected) = projected_function
            && expression_scoped_receiver
        {
            let mutable = matches!(
                projected.receiver,
                Some(crate::rust_interop::projection::Receiver::MutableBorrow)
            );
            // A completed scoped producer can propagate an error to its caller.
            // Only an open chain belongs inside the future constructor's catcher.
            let receiver = self.native_receiver_expression(receiver, mutable);
            let receiver = if native_owned_argument_future {
                Self::staged_native_future_receiver(&receiver, shared_argument_setup)
            } else if stage_future_receiver {
                let receiver = if projected
                    .receiver
                    .is_some_and(crate::rust_interop::projection::Receiver::consumes)
                {
                    receiver
                } else {
                    format!("&{}({receiver})", if mutable { "mut " } else { "" })
                };
                stage_native_input(receiver)
            } else {
                receiver
            };
            format!("({receiver}).{}", projected.name)
        } else if shared_async_receiver
            && let Some(contract) = &contract
            && let [receiver, _member] = callee.children.as_slice()
        {
            let identity = self
                .receiver_value_type(receiver)
                .and_then(|value_type| match value_type {
                    ValueType::Object(identity) => Some(identity),
                    _ => None,
                })
                .expect("shared async receiver resolves to an object type");
            let owner =
                rust_source_type_application(self.package, &identity).replacen('<', "::<", 1);
            format!(
                "{owner}::__terrane_shared_async_{}",
                function_name(self.package, contract)
            )
        } else if contract
            .as_ref()
            .is_some_and(|contract| contract.owner.is_some())
            && let [receiver, _member] = callee.children.as_slice()
            && !self
                .value_type(receiver)
                .is_some_and(|receiver_type| match receiver_type {
                    ValueType::TypeParameter(_) => true,
                    ValueType::Reference(item)
                    | ValueType::MutableReference(item)
                    | ValueType::SharedReference(item) => {
                        matches!(item.value_type(), ValueType::TypeParameter(_))
                    }
                    _ => false,
                })
        {
            let contract = contract.as_ref().expect("method contract exists");
            let projected_receiver = projected_function.and_then(|operation| operation.receiver);
            let mut receiver_setup = String::new();
            let receiver_expression = if let Some((_, receiver)) = &guarded_method_receiver {
                receiver.clone()
            } else if projected_function.is_none() {
                if contract.written_invocation_mode == InvocationMode::Consuming {
                    let owned = self.consuming_native_receiver_expression(receiver);
                    if shared_argument_setup.is_empty() {
                        owned
                    } else {
                        let name = self.fresh_read_binding_name("call_receiver");
                        receiver_setup = format!("let {name} = {owned}; ");
                        name
                    }
                } else {
                    let staged = self.stage_receiver(
                        receiver,
                        contract.written_invocation_mode == InvocationMode::Mutable,
                    );
                    owns_async_receiver = contract.is_async && staged.owns_value;
                    receiver_setup = staged.setup;
                    staged.place
                }
            } else if matches!(
                projected_receiver,
                Some(
                    crate::rust_interop::projection::Receiver::Borrow
                        | crate::rust_interop::projection::Receiver::MutableBorrow
                )
            ) {
                let mutable = projected_receiver
                    == Some(crate::rust_interop::projection::Receiver::MutableBorrow);
                if contract.is_async {
                    let (setup, loan) =
                        self.native_receiver_loan(receiver, mutable, stage_future_receiver);
                    native_receiver_setup.push_str(&setup);
                    loan
                } else if stage_immediate_receiver {
                    let (setup, loan) =
                        self.stage_native_method_loan(receiver, mutable, native_arguments);
                    native_receiver_setup = setup;
                    loan
                } else if let Some(narrowed) = self.narrowed_storage_name(receiver, false, mutable)
                {
                    narrowed
                } else {
                    let native = self.native_receiver_expression(receiver, mutable);
                    if mutable {
                        native
                    } else {
                        format!("&{native}")
                    }
                }
            } else if projected_receiver
                .is_some_and(crate::rust_interop::projection::Receiver::consumes)
                || contract.written_invocation_mode == InvocationMode::Consuming
            {
                let owned = self.consuming_native_receiver_expression(receiver);
                if projected_receiver == Some(crate::rust_interop::projection::Receiver::BoxedMove)
                {
                    format!("Box::new({owned})")
                } else if let Some(crate::rust_interop::projection::Receiver::DerefMove(depth)) =
                    projected_receiver
                {
                    format!("{}({owned})", "*".repeat(depth))
                } else {
                    owned
                }
            } else if contract.written_invocation_mode == InvocationMode::Shared
                && receiver.kind == SyntaxKind::IndexExpression
                && let Some((setup, place)) = self.borrowed_index_place_parts(receiver)
            {
                receiver_setup = setup;
                place
            } else if contract.written_invocation_mode == InvocationMode::Mutable {
                self.native_receiver_expression(receiver, true)
            } else {
                self.receiver_expression(receiver)
            };
            shared_argument_setup.insert_str(0, &receiver_setup);
            let receiver = if projected_function.is_none()
                || self.text(receiver) == "this" && self.closure_depth == 0
            {
                receiver_expression
            } else if contract.is_async {
                match projected_receiver {
                    Some(
                        crate::rust_interop::projection::Receiver::Borrow
                        | crate::rust_interop::projection::Receiver::MutableBorrow
                        | crate::rust_interop::projection::Receiver::Move
                        | crate::rust_interop::projection::Receiver::BoxedMove,
                    ) => receiver_expression,
                    _ if contract.written_invocation_mode == InvocationMode::Mutable => {
                        format!("&mut {receiver_expression}")
                    }
                    _ if contract.written_invocation_mode == InvocationMode::Shared => {
                        format!("&{receiver_expression}")
                    }
                    _ => receiver_expression,
                }
            } else {
                receiver_expression
            };
            let receiver = if native_owned_argument_future {
                Self::staged_native_future_receiver(&receiver, shared_argument_setup)
            } else if stage_future_receiver
                || stage_immediate_receiver
                    && projected_receiver
                        .is_some_and(crate::rust_interop::projection::Receiver::consumes)
            {
                let receiver = if !contract.is_async
                    && projected_receiver
                        == Some(crate::rust_interop::projection::Receiver::MutableBorrow)
                {
                    format!("&mut ({receiver})")
                } else {
                    receiver
                };
                stage_native_input(receiver)
            } else {
                receiver
            };
            let method_name = if specialization
                .is_some_and(|specialization| specialization.direct_projected_call)
                && let Some(projected) = projected_function
            {
                rust_name(&projected.name)
            } else {
                function_name(self.package, contract)
            };
            format!("({receiver}).{method_name}")
        } else if callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = callee.children.as_slice()
            && self
                .value_type(receiver)
                .is_some_and(|receiver_type| match receiver_type {
                    ValueType::TypeParameter(_) => true,
                    ValueType::Reference(item)
                    | ValueType::MutableReference(item)
                    | ValueType::SharedReference(item) => {
                        matches!(item.value_type_ref(), ValueType::TypeParameter(_))
                    }
                    _ => false,
                })
            && contract
                .as_ref()
                .is_some_and(|contract| contract.owner.is_some())
        {
            let contract = contract.as_ref().expect("bounded method contract exists");
            let receiver_expression = if let Some((_, receiver)) = guarded_method_receiver {
                receiver.clone()
            } else if contract.written_invocation_mode == InvocationMode::Consuming {
                let value = self.consuming_native_receiver_expression(receiver);
                if shared_argument_setup.is_empty() {
                    format!("Box::new({value})")
                } else {
                    let name = self.fresh_read_binding_name("call_receiver");
                    shared_argument_setup
                        .insert_str(0, &format!("let {name} = Box::new({value}); "));
                    name
                }
            } else {
                let staged = self.stage_receiver(
                    receiver,
                    contract.written_invocation_mode == InvocationMode::Mutable,
                );
                shared_argument_setup.insert_str(0, &staged.setup);
                owns_async_receiver = contract.is_async && staged.owns_value;
                staged.place
            };
            format!("({receiver_expression}).{}", rust_name(self.text(member)))
        } else if matches!(
            self.value_type(callee),
            Some(ValueType::Function(_, _, effects))
                if effects.borrowed_environment && effects.modes.written == InvocationMode::Shared
        ) && let Some((setup, place)) =
            self.borrowed_index_place_parts(crate::semantics::ungrouped_expression(callee))
        {
            shared_argument_setup.push_str(&setup);
            place
        } else {
            self.expression(callee)
        };
        let native_path_generics = projected_function
            .and_then(|projected| {
                projected
                    .native_path()
                    .or(projected.native_owner.as_deref())
            })
            .map_or_default(crate::rust_ir::rust_type_parameter_names);
        let name = if native_path_generics.is_empty() {
            name
        } else {
            let mut replacements = specialization.map_or_default(|specialization| {
                specialization
                    .substitutions
                    .iter()
                    .map(|(name, projected)| (name.clone(), projected.rust_type()))
                    .collect::<BTreeMap<_, _>>()
            });
            // The receiver's instantiated identity is the canonical source of owner
            // substitutions for trait-qualified calls whose method has no own generics.
            if let Some(projected) = projected_function
                && let Some(owner) = projected.native_owner.as_deref()
                && let [receiver, _member] = callee.children.as_slice()
                && let Some(identity) = self.projected_receiver_identity(receiver)
            {
                for generic in crate::rust_ir::rust_type_parameter_names(owner) {
                    let value = identity.native_arguments.get(&generic).or_else(|| {
                        identity
                            .native_parameters
                            .iter()
                            .position(|parameter| parameter == &generic)
                            .and_then(|index| identity.type_arguments.get(index))
                    });
                    if let Some(value) = value {
                        replacements
                            .entry(generic)
                            .or_insert_with(|| rust_value_type(self.package, value.clone()));
                    }
                }
            }
            crate::rust_ir::instantiate_rust_generics(&name, &replacements)
        };
        let name = self.specialize_target_name(
            name,
            node,
            projected_function,
            specialization,
            &native_path_generics,
            source_method_application,
        );
        InvocationTarget {
            name,
            native_input_setup,
            native_receiver_setup,
            native_member_receiver,
            owns_async_receiver,
        }
    }

    fn stage_native_method_loan(
        &mut self,
        receiver: &SyntaxNode,
        mutable: bool,
        arguments: &mut String,
    ) -> (String, String) {
        let staged = self.stage_receiver(receiver, mutable);
        let borrow = if mutable { "&mut " } else { "&" };
        let place = staged.place;
        // Capture the owner or selectors first, not a loan across argument
        // effects. A live indexed place can require another fallible lookup;
        // finish it in the caller, outside the dependency's panic boundary.
        let loan = if staged.owns_value || staged.setup.is_empty() {
            format!("{borrow}({place})")
        } else {
            let name = self.fresh_read_binding_name("native_receiver");
            write!(arguments, "let {name} = {borrow}({place}); ").unwrap();
            name
        };
        (staged.setup, loan)
    }

    fn contextual_native_result(&self, node: &SyntaxNode) -> Option<ValueType> {
        self.unit
            .enclosing_function_spans
            .get(&node.span.start)
            .copied()
            .flatten()
            .and_then(|span| {
                self.unit
                    .invocation_scoped_function_results
                    .get(&(span.file, span.start, span.end))
            })
            .cloned()
            .or_else(|| self.value_type(node))
    }

    fn specialize_target_name(
        &self,
        name: String,
        node: &SyntaxNode,
        projected_function: Option<&NativeInvocation>,
        specialization: Option<&crate::semantics::ProjectedCallSpecialization>,
        native_path_generics: &BTreeSet<String>,
        source_method_application: Option<&SyntaxNode>,
    ) -> String {
        if projected_function
            .is_some_and(|function| function.dispatch == NativeDispatch::ScopedAwait)
        {
            // Method binders are inferred from the checked operands, including
            // any binders that occur only in the method's Rust bounds.
            return name;
        }
        if let Some(specialization) =
            specialization.filter(|specialization| !specialization.generic_arguments.is_empty())
        {
            let mut generic_arguments = specialization
                .generic_arguments
                .iter()
                .enumerate()
                .filter_map(|(index, argument)| {
                    use crate::rust_interop::projection::ProjectedType;
                    let projected = projected_function?;
                    let template = projected.rust_generic_arguments.get(index)?;
                    // Concrete UFCS owner arguments already belong to the trait path.
                    if matches!(template, ProjectedType::Foreign { .. })
                        && projected
                            .native_path()
                            .is_some_and(|path| path.starts_with('<'))
                    {
                        return None;
                    }
                    // `rust_generic_arguments` is the ordered list of actual native
                    // function generics; destination-only owner binders are not turbofish args.
                    if let ProjectedType::Generic(name) = template
                        && native_path_generics.contains(name)
                    {
                        return None;
                    }
                    let callback_generic = match template {
                        ProjectedType::Callback { .. } => true,
                        ProjectedType::Generic(name) => {
                            projected.parameters.iter().any(|parameter| {
                                parameter.generic_parameter.as_deref() == Some(name.as_str())
                                    && matches!(parameter.ty, ProjectedType::Callback { .. })
                            })
                        }
                        _ => false,
                    };
                    let native = argument.rust_type();
                    Some(
                        if callback_generic
                            || projected
                                .generic_parameters
                                .iter()
                                .any(|parameter| parameter.name == native)
                        {
                            "_".to_owned()
                        } else {
                            self.package
                                .projection
                                .canonical_native_type(&native)
                                .into_owned()
                        },
                    )
                })
                .collect::<Vec<_>>();
            if let (
                Some(projected),
                Some(ValueType::InvocationScopedNative {
                    rust_type: actual, ..
                }),
            ) = (projected_function, self.contextual_native_result(node))
                && let crate::rust_interop::projection::ProjectedType::InvocationScoped {
                    rust_type: template,
                    ..
                } = &projected.result
            {
                let template_arguments = crate::rust_ir::rust_type_arguments(template);
                let actual_arguments = crate::rust_ir::rust_type_arguments(&actual);
                for argument in &mut generic_arguments {
                    if actual_arguments.contains(argument) {
                        continue;
                    }
                    if let Some((_, replacement)) = template_arguments
                        .iter()
                        .zip(&actual_arguments)
                        .find(|(template, _)| *template == argument)
                    {
                        argument.clone_from(replacement);
                    } else if template_arguments.contains(argument) {
                        "_".clone_into(argument);
                    }
                }
            }
            if generic_arguments.is_empty() {
                name
            } else {
                format!("{name}::<{}>", generic_arguments.join(", "))
            }
        } else if let Some((_, arguments)) = source_method_application
            .and_then(|application| self.source_applied_function_parts(application))
        {
            format!("{name}::<{}>", arguments.join(", "))
        } else {
            name
        }
    }
}
