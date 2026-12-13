use super::super::prelude::*;
use crate::Symbol;
use std::fmt::Write as _;

fn compiler_singleton_rust_name(symbol: Option<&Symbol>) -> Option<String> {
    let symbol = symbol?;
    if let Some(encoding) = symbol.identity.strip_prefix("/core/encodings::") {
        let variant = match encoding {
            "utf8" => "Utf8",
            "utf16-le" => "Utf16Le",
            "utf16-be" => "Utf16Be",
            "utf32-le" => "Utf32Le",
            "utf32-be" => "Utf32Be",
            _ => return None,
        };
        return Some(format!("terrane_string_support::Encoding::{variant}"));
    }
    let policy = match symbol.compiler_identity() {
        "/core/concurrency::channel-block" => "Block",
        "/core/concurrency::channel-fail-send" => "FailSend",
        "/core/concurrency::channel-drop-newest" => "DropNewest",
        "/core/concurrency::channel-drop-oldest" => "DropOldest",
        _ => return None,
    };
    Some(format!("TerraneChannelOverflow::{policy}"))
}

impl<'unit> Emitter<'unit> {
    pub(super) fn name(&self, node: &SyntaxNode) -> String {
        let source_name = self.text(node);
        if source_name == "none" {
            return "()".to_owned();
        }
        if source_name == "this" {
            if self.shared_async_receiver {
                return "{ let __terrane_value = __terrane_shared_handle.lock().expect(\"shared async receiver lock poisoned\").clone(); __terrane_value }".to_owned();
            }
            return self.receiver_capture_name(node);
        }
        if let Some(name) = self.narrowed_name(node) {
            return name;
        }
        if let Some((_, local)) = self
            .namespace_initializer
            .as_ref()
            .filter(|(name, _)| name == source_name)
        {
            return local.clone();
        }
        if let Some(name) = self.borrowed_key_name(node) {
            return format!("{name}.to_owned()");
        }
        let resolved = self
            .package
            .resolve_name_at(self.unit, node.span.start, source_name);
        if let Some(singleton) = compiler_singleton_rust_name(resolved) {
            return singleton;
        }
        let Some(symbol) = self
            .package
            .resolve_name_at(self.unit, node.span.start, source_name)
        else {
            return rust_name(source_name);
        };
        if symbol.kind == SymbolKind::Function
            && let Some(contract) = self.contract_for_call(node, false)
            && contract.owner.is_none()
            && self.package.units.iter().any(|unit| {
                unit.source.id() == contract.span.file && !unit.namespace.starts_with("/deps/")
            })
        {
            return function_name(self.package, contract);
        }
        if symbol.kind != SymbolKind::Binding {
            return rust_name(source_name);
        }
        if symbol.global {
            let storage = global_binding_name(&symbol.name);
            let failure = self.uninitialized_binding_failure(node);
            return format!(
                "{storage}.lock().expect(\"program-global lock poisoned\").clone().unwrap_or_else(|| {failure})"
            );
        }
        let Some(span) = symbol.declaration_span else {
            return rust_name(source_name);
        };
        if let Some(binding) = self.local_typed_binding(node)
            && self.binding_may_be_unassigned(binding)
            && !self.assignment_target
        {
            if matches!(self.flow_binding_type(binding), ValueType::Task(_, _)) {
                return self.owned_storage_value(node);
            }
            let access = self.available_storage_reference(binding, node, false);
            if self.reference_backed(binding) {
                return format!(
                    "({{ let __terrane_value = {access}.lock().expect(\"reference lock poisoned\").clone(); __terrane_value }})"
                );
            }
            if self.value_type_owns_resource(&self.flow_binding_type(binding)) {
                return access;
            }
            return if self
                .value_type(node)
                .as_ref()
                .is_some_and(rust_value_is_copy)
            {
                format!("*{access}")
            } else {
                format!("{access}.clone()")
            };
        }
        if let Some(binding) = self.local_typed_binding(node)
            && self.reference_backed(binding)
        {
            return format!(
                "({{ let __terrane_value = {}.lock().expect(\"reference lock poisoned\").clone(); __terrane_value }})",
                self.local_storage_name(node)
            );
        }
        let name = namespace_binding_name(span.file, &symbol.name);
        if self.lazy_namespace_binding_type(node).is_some() {
            format!("&*{name}")
        } else if self.is_namespace_binding_span(span) {
            name
        } else {
            self.local_storage_name(node)
        }
    }

    fn receiver_capture_name(&self, node: &SyntaxNode) -> String {
        if self.closure_depth == 0 {
            return "self".to_owned();
        }
        let closure = self
            .unit
            .functions_containing(node.span)
            .filter(|function| {
                function.is_anonymous && function.captures.iter().any(|capture| capture == "this")
            })
            .min_by_key(|function| function.span.end - function.span.start);
        if let Some(closure) = closure
            && let Some(binding) = self.unit.typed_bindings.iter().rev().find(|binding| {
                binding.name == "this"
                    && binding.is_visible_at(self.source.id(), closure.span.start)
            })
        {
            return self.binding_storage_name(binding).to_owned();
        }
        "this".to_owned()
    }

    pub(super) fn raw_storage_name(&self, node: &SyntaxNode) -> String {
        let source_name = self.text(node);
        if source_name == "this" && self.closure_depth == 0 {
            "self".to_owned()
        } else {
            self.local_storage_name(node)
        }
    }

    pub(super) fn uninitialized_binding_failure(&self, node: &SyntaxNode) -> String {
        let (line, column) = self.source.line_column(node.span.start);
        format!(
            "__terrane_uninitialized_binding({:?}, {:?}, {line}, {column})",
            self.text(node),
            display_path(self.source.path())
        )
    }

    // Ordinary namespace reads yield &*STORAGE. A caller that supplies the
    // borrow itself needs the payload place, not a reference to that place.
    pub(super) fn namespace_scalar_place(&self, node: &SyntaxNode) -> Option<String> {
        let node = crate::semantics::ungrouped_expression(node);
        if node.kind != SyntaxKind::Name
            || !matches!(
                self.lazy_namespace_binding_type(node),
                Some(ValueType::Scalar(_))
            )
        {
            return None;
        }
        Some(format!("*{}", self.namespace_name(node)))
    }

    pub(super) fn namespace_name(&self, node: &SyntaxNode) -> String {
        self.package
            .resolve_name_at(self.unit, node.span.start, self.text(node))
            .and_then(|symbol| {
                symbol
                    .declaration_span
                    .map(|span| namespace_binding_name(span.file, &symbol.name))
            })
            .unwrap_or_else(|| rust_name(self.text(node)))
    }
    pub(super) fn local_binding_identity(&self, node: &SyntaxNode) -> Option<crate::Span> {
        let symbol_span = self
            .package
            .resolve_name_at(self.unit, node.span.start, self.text(node))
            .filter(|symbol| symbol.kind == SymbolKind::Binding && !symbol.global)?
            .declaration_span?;
        Some(
            self.unit
                .flow_binding_ids
                .get(&(node.span.file, node.span.start, node.span.end))
                .copied()
                .unwrap_or(symbol_span),
        )
    }

    pub(super) fn binding_storage_name(&self, binding: &TypedBinding) -> &'unit str {
        crate::lowering::binding_storage_rust_name(self.unit, binding)
    }

    pub(super) fn parameter_source_name(&self, name: &str, span: crate::Span) -> String {
        let unit = if self.unit.source.id() == span.file {
            self.unit
        } else {
            self.package
                .units
                .iter()
                .find(|unit| unit.source.id() == span.file)
                .unwrap_or(self.unit)
        };
        crate::lowering::parameter_source_rust_name(unit, name, span)
    }

    pub(super) fn storage_name_at(&self, name: &str, span: crate::Span) -> String {
        crate::lowering::StorageNames::for_unit(self.unit)
            .at(span)
            .map_or_else(|| rust_name(name), str::to_owned)
    }

    pub(super) fn local_storage_name(&self, node: &SyntaxNode) -> String {
        self.local_binding_identity(node).map_or_else(
            || rust_name(self.text(node)),
            |span| self.storage_name_at(self.text(node), span),
        )
    }

    pub(super) fn local_typed_binding(&self, node: &SyntaxNode) -> Option<&TypedBinding> {
        let identity = self.local_binding_identity(node)?;
        self.unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == identity)
    }

    pub(super) fn binding_scalar_storage_type(&self, binding: &TypedBinding) -> Option<ScalarType> {
        binding
            .storage_type
            .filter(|_| !matches!(self.flow_binding_type(binding), ValueType::Union(_)))
            .filter(|_| {
                !self.reference_backed(binding) && !self.binding_is_reference_owner(binding)
            })
            .filter(|_| {
                !binding_span_is_mutated(
                    self.package,
                    self.unit,
                    binding.span,
                    true,
                    ClosureWrites::Include,
                )
            })
    }

    pub(super) fn binding_may_be_unassigned(&self, binding: &TypedBinding) -> bool {
        if self.unit.completion_capture_slots.contains(&binding.span) {
            return true;
        }
        self.unit
            .flow_availability
            .iter()
            .any(|(key, availability)| {
                *availability == crate::semantics::FlowAvailability::MayBeUnassigned
                    // Hoisted storage must be initialized before completion closures
                    // capture it. Inline declarations already initialize their slots.
                    && (self.active_function_bindings.contains_key(&binding.span)
                        || (key.1, key.2) != (binding.span.start, binding.span.end))
                    && self.unit.flow_binding_ids.get(key) == Some(&binding.span)
            })
    }

    pub(super) fn initializer_consumes_binding(
        &self,
        node: &SyntaxNode,
        identity: crate::Span,
    ) -> bool {
        if node.kind == SyntaxKind::UnaryExpression
            && self.unary_operator(node).as_deref() == Some("move")
            && let Some(mut operand) = node.children.last()
        {
            while operand.kind == SyntaxKind::GroupExpression
                && let Some(inner) = operand.children.first()
            {
                operand = inner;
            }
            if self.local_binding_identity(operand) == Some(identity) {
                return true;
            }
        }
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node.children.first()
            && callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = callee.children.as_slice()
            && self.local_binding_identity(receiver) == Some(identity)
            && (self
                .contract_for_call(callee, false)
                .is_some_and(|contract| {
                    contract.written_invocation_mode == InvocationMode::Consuming
                })
                || self
                    .receiver_value_type(receiver)
                    .is_some_and(|value_type| {
                        let ValueType::Object(object) = value_type else {
                            return false;
                        };
                        crate::rust_interop::projection::bound_operation(
                            self.package.projection.bind_native_method(
                                &object.namespace,
                                &object.name,
                                object.native_projection.as_deref(),
                                self.text(member),
                                false,
                                false,
                            ),
                        )
                        .is_some_and(|method| {
                            method
                                .receiver
                                .is_some_and(crate::rust_interop::projection::Receiver::consumes)
                        })
                    }))
        {
            return true;
        }
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            return node.kind == SyntaxKind::AnonymousFunction
                && self
                    .unit
                    .functions
                    .iter()
                    .find(|contract| contract.span == node.span)
                    .is_some_and(|contract| {
                        self.unit
                            .typed_bindings
                            .iter()
                            .find(|binding| binding.span == identity)
                            .is_some_and(|binding| {
                                contract.captures.contains(&binding.name)
                                    && self.value_type_owns_resource(&binding.value_type)
                            })
                    });
        }
        node.children
            .iter()
            .any(|child| self.initializer_consumes_binding(child, identity))
    }

    pub(super) fn binding_transferred_to_callable(
        &self,
        node: &SyntaxNode,
        identity: crate::Span,
        before: usize,
    ) -> bool {
        if node.span.start >= before {
            return false;
        }
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) && !(node.span.start <= identity.start && identity.end <= node.span.end)
        {
            return false;
        }
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && let Some(name_index) = node.children.iter().position(|child| child.kind == SyntaxKind::Name)
            && let Some(initializer) = binding_initializer(node, name_index)
            && initializer.kind == SyntaxKind::MemberExpression
            && let Some(receiver) = initializer.children.first()
            && receiver.kind == SyntaxKind::Name
            && self.local_binding_identity(receiver) == Some(identity)
            && self.contract_for_call(initializer, false).is_some()
            && !self.binding_value_is_reused(receiver)
            && !self.non_consuming_capture_read(receiver)
            && self.local_typed_binding(receiver).is_some_and(|binding| {
                !self.reference_backed(binding) && !self.binding_may_be_unassigned(binding)
            })
            && self.value_type(receiver).is_some_and(|value_type| {
                !rust_value_is_copy(&value_type)
                    && !matches!(&value_type, ValueType::Object(object) if self.object_requires_separation(object))
            })
        {
            return true;
        }
        node.children
            .iter()
            .any(|child| self.binding_transferred_to_callable(child, identity, before))
    }

    pub(super) fn available_storage_reference(
        &self,
        binding: &TypedBinding,
        node: &SyntaxNode,
        mutable: bool,
    ) -> String {
        let storage = self.local_storage_name(node);
        if !self.binding_may_be_unassigned(binding) {
            return format!("&{}{storage}", if mutable { "mut " } else { "" });
        }
        let access = if mutable { "as_mut" } else { "as_ref" };
        if self
            .unit
            .flow_availability
            .get(&(node.span.file, node.span.start, node.span.end))
            == Some(&crate::semantics::FlowAvailability::MayBeUnassigned)
        {
            let failure = self.uninitialized_binding_failure(node);
            format!("{storage}.{access}().unwrap_or_else(|| {failure})")
        } else {
            format!("{storage}.{access}().expect(\"flow-proven available binding\")")
        }
    }

    pub(super) fn operand_reference_parts(
        &mut self,
        operand: &SyntaxNode,
        mutable: bool,
    ) -> (String, String) {
        if operand.kind == SyntaxKind::GroupExpression
            && let [inner] = operand.children.as_slice()
        {
            return self.operand_reference_parts(inner, mutable);
        }
        let prefix = if mutable { "&mut " } else { "&" };
        if !mutable && let Some(place) = self.namespace_scalar_place(operand) {
            return (String::new(), format!("&{place}"));
        }
        if mutable
            && matches!(
                self.value_type(operand),
                Some(ValueType::MutableReference(_))
            )
        {
            return (
                String::new(),
                self.mutable_reference_address_expression(operand),
            );
        }
        if mutable
            && operand.kind == SyntaxKind::IndexExpression
            && matches!(
                operand
                    .children
                    .first()
                    .and_then(|receiver| self.receiver_value_type(receiver)),
                Some(ValueType::List(_) | ValueType::Map(_, _) | ValueType::UnorderedMap(_, _))
            )
        {
            return (
                String::new(),
                self.mutable_reference_address_expression(operand),
            );
        }
        if operand.kind == SyntaxKind::MemberExpression
            && let [holder, member] = operand.children.as_slice()
        {
            let borrowed = matches!(
                self.value_type(operand),
                Some(
                    ValueType::Reference(_)
                        | ValueType::MutableReference(_)
                        | ValueType::SharedReference(_)
                )
            ) || self.wrapped_object_field(holder, self.text(member))
                || self.receiver_value_type(holder).is_some_and(|value| {
                    matches!(value, ValueType::Object(identity) if source_field_is_required(self.package, &identity, self.text(member)))
                });
            let (setup, place) = if mutable {
                self.live_receiver_parts(operand)
            } else {
                self.borrowed_receiver_parts(operand)
            };
            let dereference = if borrowed { "*" } else { "" };
            return (setup, format!("{prefix}{dereference}({place})"));
        }
        if !mutable && operand.kind == SyntaxKind::IndexExpression {
            let (setup, place) = self.borrowed_receiver_parts(operand);
            return (setup, format!("&*({place})"));
        }
        if self.receiver_needs_live_guard(operand) {
            let (setup, place) = if mutable {
                self.live_receiver_parts(operand)
            } else {
                self.borrowed_receiver_parts(operand)
            };
            return (setup, format!("{prefix}*({place})"));
        }
        let reference = if let Some(reference) = self.narrowed_storage_name(operand, false, mutable)
        {
            reference
        } else if let Some(binding) = self.local_typed_binding(operand)
            && self.active_function_bindings.contains_key(&binding.span)
            && self.binding_may_be_unassigned(binding)
        {
            self.available_storage_reference(binding, operand, mutable)
        } else if self.narrowed_optional_name(operand).is_some() {
            let borrow = if mutable { "as_mut" } else { "as_ref" };
            format!(
                "{prefix}*{}.{borrow}().expect(\"semantic optional narrowing\")",
                self.raw_storage_name(operand)
            )
        } else if matches!(
            self.value_type(operand),
            Some(ValueType::Reference(_) | ValueType::MutableReference(_))
        ) {
            format!(
                "{prefix}{}",
                self.native_receiver_expression(operand, mutable)
            )
        } else if operand.kind == SyntaxKind::Name {
            format!("{prefix}{}", self.raw_storage_name(operand))
        } else {
            format!("{prefix}{}", self.expression(operand))
        };
        (String::new(), reference)
    }

    pub(super) fn staged_native_argument_reference(
        &mut self,
        operand: &SyntaxNode,
        mutable: bool,
        setup: &mut String,
        index: &mut usize,
    ) -> String {
        let (owner_setup, reference) = self.operand_reference_parts(operand, mutable);
        if owner_setup.is_empty() {
            return reference;
        }
        let name = format!("__terrane_native_reference_{index}");
        *index += 1;
        write!(setup, "{owner_setup}let {name} = {reference}; ")
            .expect("writing to a String cannot fail");
        name
    }

    pub(super) fn owned_native_argument(&mut self, node: &SyntaxNode) -> String {
        if node.kind == SyntaxKind::Name
            && let Some(binding) = self.local_typed_binding(node)
            && self.active_function_bindings.contains_key(&binding.span)
            && self.binding_may_be_unassigned(binding)
            && !self.reference_backed(binding)
            && !self.binding_value_is_reused(node)
            && !self.non_consuming_capture_read(node)
            && !self.value_type_owns_resource(&self.flow_binding_type(binding))
            && !matches!(
                self.value_type(node),
                Some(
                    ValueType::Reference(_)
                        | ValueType::MutableReference(_)
                        | ValueType::SharedReference(_)
                )
            )
        {
            self.moved_name(node)
        } else {
            self.expression(node)
        }
    }

    pub(super) fn owned_storage_value(&self, node: &SyntaxNode) -> String {
        let storage = self.raw_storage_name(node);
        let Some(binding) = self
            .local_typed_binding(node)
            .filter(|binding| self.binding_may_be_unassigned(binding))
        else {
            return storage;
        };
        if rust_value_is_copy(&self.flow_binding_type(binding)) {
            return format!(
                "*({})",
                self.available_storage_reference(binding, node, false)
            );
        }
        if self
            .unit
            .flow_availability
            .get(&(node.span.file, node.span.start, node.span.end))
            == Some(&crate::semantics::FlowAvailability::MayBeUnassigned)
        {
            format!(
                "{storage}.take().unwrap_or_else(|| {})",
                self.uninitialized_binding_failure(node)
            )
        } else {
            format!("{storage}.take().expect(\"flow-proven availability\")")
        }
    }
    pub(super) fn is_throwable_value(&self, node: &SyntaxNode) -> bool {
        matches!(
            self.receiver_value_type(node),
            Some(ValueType::Object(identity))
                if identity.namespace == "/core/errors" && identity.name == "throwable"
        )
    }

    pub(super) fn list_append_binding(&self, node: &SyntaxNode) -> Option<crate::Span> {
        let [callee, arguments] = node.children.as_slice() else {
            return None;
        };
        let [receiver, member] = callee.children.as_slice() else {
            return None;
        };
        (node.kind == SyntaxKind::CallExpression
            && callee.kind == SyntaxKind::MemberExpression
            && receiver.kind == SyntaxKind::Name
            && self.text(member) == "append"
            && arguments.children.len() == 1)
            .then_some(())?;
        let binding = self.local_typed_binding(receiver)?;
        matches!(binding.value_type, ValueType::List(_)).then_some(binding.span)
    }

    pub(super) fn append_only_list_bindings(
        &self,
        condition: &SyntaxNode,
        block: &SyntaxNode,
    ) -> Vec<crate::Span> {
        fn collect(
            emitter: &Emitter<'_>,
            node: &SyntaxNode,
            statement_position: bool,
            candidates: &mut Vec<crate::Span>,
        ) {
            if statement_position
                && let Some(binding) = emitter.list_append_binding(node)
                && !candidates.contains(&binding)
            {
                candidates.push(binding);
            }
            for child in &node.children {
                collect(emitter, child, node.kind == SyntaxKind::Block, candidates);
            }
        }

        fn uses(
            emitter: &Emitter<'_>,
            node: &SyntaxNode,
            statement_position: bool,
            binding: crate::Span,
        ) -> (usize, usize) {
            let reference = usize::from(
                node.kind == SyntaxKind::Name
                    && emitter
                        .local_typed_binding(node)
                        .is_some_and(|candidate| candidate.span == binding),
            );
            let append = usize::from(
                statement_position && emitter.list_append_binding(node) == Some(binding),
            );
            node.children
                .iter()
                .fold((reference, append), |(references, appends), child| {
                    let (child_references, child_appends) =
                        uses(emitter, child, node.kind == SyntaxKind::Block, binding);
                    (references + child_references, appends + child_appends)
                })
        }

        let mut candidates = Vec::new();
        collect(self, block, false, &mut candidates);
        candidates.retain(|binding| {
            let Some(binding) = self
                .unit
                .typed_bindings
                .iter()
                .find(|candidate| candidate.span == *binding)
                .filter(|candidate| {
                    candidate.is_visible_at(self.source.id(), condition.span.start)
                })
            else {
                return false;
            };
            if self
                .unit
                .flow_availability
                .iter()
                .any(|(key, availability)| {
                    key.0 == block.span.file
                        && block.span.start <= key.1
                        && key.2 <= block.span.end
                        && *availability == crate::semantics::FlowAvailability::MayBeUnassigned
                        && self.unit.flow_binding_ids.get(key) == Some(&binding.span)
                })
            {
                return false;
            }
            if let ValueType::List(item) = &binding.value_type
                && !crate::semantics::value_type_is_cloneable(
                    self.package,
                    self.unit,
                    item.value_type_ref(),
                )
            {
                return false;
            }
            let (condition_references, _) = uses(self, condition, false, binding.span);
            let (references, appends) = uses(self, block, false, binding.span);
            condition_references == 0 && appends > 0 && references == appends
        });
        candidates
    }

    fn contains_loop_early_exit(&self, node: &SyntaxNode, loop_depth: usize) -> bool {
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            return false;
        }
        if matches!(
            node.kind,
            SyntaxKind::ReturnStatement | SyntaxKind::ThrowStatement
        ) || (node.kind == SyntaxKind::BreakStatement && loop_depth == 0)
            || (node.kind == SyntaxKind::CallExpression
                && node
                    .children
                    .first()
                    .is_some_and(|callee| self.is_builtin(callee, "/core/process::exit")))
        {
            return true;
        }
        let child_loop_depth = loop_depth
            + usize::from(matches!(
                node.kind,
                SyntaxKind::WhileStatement | SyntaxKind::ForStatement
            ));
        node.children
            .iter()
            .any(|child| self.contains_loop_early_exit(child, child_loop_depth))
    }

    pub(super) fn while_capacity_hint(
        &self,
        condition: &SyntaxNode,
        block: &SyntaxNode,
    ) -> Option<(String, String)> {
        self.list_append_capacity_hint(condition, None, block)
            .map(|(_, start, end, _)| (start, end))
    }

    pub(super) fn for_capacity_hint(
        &self,
        condition: &SyntaxNode,
        update: &SyntaxNode,
        block: &SyntaxNode,
    ) -> Option<(String, String)> {
        self.list_append_capacity_hint(condition, Some(update), block)
            .map(|(_, start, end, _)| (start, end))
    }

    fn list_append_capacity_hint(
        &self,
        condition: &SyntaxNode,
        update: Option<&SyntaxNode>,
        block: &SyntaxNode,
    ) -> Option<(String, String, String, bool)> {
        fn mutation_count(
            emitter: &Emitter<'_>,
            node: &SyntaxNode,
            binding: &TypedBinding,
        ) -> usize {
            let own = usize::from(
                matches!(
                    node.kind,
                    SyntaxKind::Assignment | SyntaxKind::PostfixExpression
                ) && node.children.first().is_some_and(|target| {
                    emitter
                        .local_typed_binding(target)
                        .is_some_and(|target_binding| target_binding.span == binding.span)
                }),
            );
            own + node
                .children
                .iter()
                .map(|child| mutation_count(emitter, child, binding))
                .sum::<usize>()
        }

        fn is_direct_increment(
            emitter: &Emitter<'_>,
            statement: &SyntaxNode,
            binding: &TypedBinding,
        ) -> bool {
            statement.kind == SyntaxKind::PostfixExpression
                && statement.children.first().is_some_and(|target| {
                    emitter
                        .local_typed_binding(target)
                        .is_some_and(|target_binding| target_binding.span == binding.span)
                })
                && emitter.source.text()[statement.span.start..statement.span.end]
                    .trim_end()
                    .ends_with("++")
        }

        let [left, right] = condition.children.as_slice() else {
            return None;
        };
        (self.source.text()[left.span.end..right.span.start].trim() == "<").then_some(())?;
        let binding = self.local_typed_binding(left)?;
        let ValueType::Scalar(storage) = binding.value_type else {
            return None;
        };
        let (signed, width) = fixed_integer_shape(storage)?;
        let declaration = find_node_by_span(&self.unit.tree.root, binding.span)?;
        let name_index = declaration
            .children
            .iter()
            .position(|child| child.kind == SyntaxKind::Name)?;
        let initializer = binding_initializer(declaration, name_index)?;
        let ContextualConstant::Integer(lower) =
            contextual_constant(self.source, initializer, storage)?.ok()?
        else {
            return None;
        };
        (lower == BigInt::from(0_u8)).then_some(())?;
        let update_mutations = update.map_or(0, |update| mutation_count(self, update, binding));
        (mutation_count(self, block, binding) + update_mutations == 1).then_some(())?;
        let direct_increment_count = update.map_or_else(
            || {
                block
                    .children
                    .iter()
                    .filter(|statement| is_direct_increment(self, statement, binding))
                    .count()
            },
            |update| usize::from(is_direct_increment(self, update, binding)),
        );
        (direct_increment_count == 1).then_some(())?;
        (!self.contains_loop_early_exit(block, 0)).then_some(())?;

        let end = if right.kind == SyntaxKind::Name {
            let upper = self.local_typed_binding(right)?;
            let ValueType::Scalar(upper_type) = upper.value_type else {
                return None;
            };
            fixed_integer_shape(upper_type)?;
            let upper_update_mutations =
                update.map_or(0, |update| mutation_count(self, update, upper));
            (mutation_count(self, block, upper) + upper_update_mutations == 0).then_some(())?;
            self.name(right)
        } else {
            (right.kind == SyntaxKind::Literal).then_some(())?;
            format!(
                "({} as {}{width})",
                self.text(right),
                if signed { "i" } else { "u" }
            )
        };
        Some((
            self.local_storage_name(left),
            self.name(left),
            end,
            self.binding_may_be_unassigned(binding),
        ))
    }

    pub(super) fn fresh_lists_referenced_by(&self, node: &SyntaxNode) -> Vec<crate::Span> {
        fn uses_binding(emitter: &Emitter<'_>, node: &SyntaxNode, binding: &TypedBinding) -> bool {
            (node.kind == SyntaxKind::Name
                && emitter
                    .local_typed_binding(node)
                    .is_some_and(|resolved| resolved.span == binding.span))
                || node
                    .children
                    .iter()
                    .any(|child| uses_binding(emitter, child, binding))
        }

        self.fresh_empty_lists
            .iter()
            .copied()
            .filter(|span| {
                self.unit
                    .typed_bindings
                    .iter()
                    .find(|binding| binding.span == *span)
                    .is_some_and(|binding| uses_binding(self, node, binding))
            })
            .collect()
    }

    pub(super) fn iterator_list_builder<'a>(
        &self,
        condition: &SyntaxNode,
        block: &'a SyntaxNode,
    ) -> Option<IteratorListBuilder<'a>> {
        let (index, index_read, end, index_optional) =
            self.list_append_capacity_hint(condition, None, block)?;
        let [left, right] = condition.children.as_slice() else {
            return None;
        };
        let index_binding = self.local_typed_binding(left)?;
        if right.kind == SyntaxKind::Name {
            let end_binding = self.local_typed_binding(right)?;
            (end_binding.value_type == index_binding.value_type).then_some(())?;
        }
        let [prefix @ .., append, increment] = block.children.as_slice() else {
            return None;
        };
        prefix
            .iter()
            .all(|statement| statement.kind == SyntaxKind::Binding)
            .then_some(())?;
        (increment.kind == SyntaxKind::PostfixExpression
            && increment.children.first().is_some_and(|target| {
                self.local_typed_binding(target)
                    .is_some_and(|binding| binding.span == index_binding.span)
            })
            && self.source.text()[increment.span.start..increment.span.end]
                .trim_end()
                .ends_with("++"))
        .then_some(())?;
        let binding = self.list_append_binding(append)?;
        self.fresh_empty_lists.contains(&binding).then_some(())?;
        let append_bindings = self.inactive_list_append_bindings(condition, block);
        (append_bindings.as_slice() == [binding]).then_some(())?;
        let [_, arguments] = append.children.as_slice() else {
            return None;
        };
        let [value] = arguments.children.as_slice() else {
            return None;
        };
        (!crate::syntax::contains_await(block, self.unit.source.text())).then_some(())?;
        (!(self.propagate_errors || self.function_errors || self.try_completion)
            || !self.expression_throws_synchronously(block))
        .then_some(())?;
        Some(IteratorListBuilder {
            binding,
            index,
            index_read,
            index_optional,
            end,
            prefix,
            append,
            value: value.children.last().unwrap_or(value),
        })
    }

    pub(super) fn binding_has_bounded_integer_range(&self, node: &SyntaxNode) -> bool {
        self.local_typed_binding(node).is_some_and(|binding| {
            self.bounded_integer_ranges
                .iter()
                .rev()
                .any(|range| range.binding == binding.span)
        })
    }

    pub(super) fn bounded_integer_range(
        &self,
        condition: &SyntaxNode,
        block: &SyntaxNode,
    ) -> Option<BoundedIntegerRange> {
        fn mutation_count(
            emitter: &Emitter<'_>,
            node: &SyntaxNode,
            binding: &TypedBinding,
        ) -> usize {
            let own = usize::from(
                matches!(
                    node.kind,
                    SyntaxKind::Assignment | SyntaxKind::PostfixExpression
                ) && node.children.first().is_some_and(|target| {
                    emitter
                        .local_typed_binding(target)
                        .is_some_and(|target_binding| target_binding.span == binding.span)
                }),
            );
            own + node
                .children
                .iter()
                .map(|child| mutation_count(emitter, child, binding))
                .sum::<usize>()
        }
        let [left, right] = condition.children.as_slice() else {
            return None;
        };
        (self.source.text()[left.span.end..right.span.start].trim() == "<").then_some(())?;
        let binding = self.local_typed_binding(left)?;
        let ValueType::Scalar(storage) = binding.value_type else {
            return None;
        };
        fixed_integer_shape(storage)?;
        let ContextualConstant::Integer(upper) =
            contextual_constant(self.source, right, storage)?.ok()?
        else {
            return None;
        };
        let declaration = find_node_by_span(&self.unit.tree.root, binding.span)?;
        let name_index = declaration
            .children
            .iter()
            .position(|child| child.kind == SyntaxKind::Name)?;
        let initializer = binding_initializer(declaration, name_index)?;
        let ContextualConstant::Integer(lower) =
            contextual_constant(self.source, initializer, storage)?.ok()?
        else {
            return None;
        };
        (lower <= upper).then_some(())?;

        let direct_increment_count = block
            .children
            .iter()
            .filter(|statement| {
                statement.kind == SyntaxKind::PostfixExpression
                    && statement.children.first().is_some_and(|target| {
                        self.local_typed_binding(target)
                            .is_some_and(|target_binding| target_binding.span == binding.span)
                    })
                    && self.source.text()[statement.span.start..statement.span.end]
                        .trim_end()
                        .ends_with("++")
            })
            .count();
        (direct_increment_count == 1).then_some(())?;

        (mutation_count(self, &self.unit.tree.root, binding) == 1).then_some(())?;
        Some(BoundedIntegerRange {
            binding: binding.span,
            lower,
            upper,
        })
    }

    pub(super) fn bounded_float_conversion_is_exact(
        &self,
        node: &SyntaxNode,
        destination: ScalarType,
    ) -> bool {
        let Some(binding) = self.local_typed_binding(node) else {
            return false;
        };
        let precision = match destination {
            ScalarType::Float32 => 24,
            ScalarType::Float64 => 53,
            _ => return false,
        };
        let limit = BigInt::from(1_u8) << precision;
        self.bounded_integer_ranges.iter().rev().any(|range| {
            range.binding == binding.span && range.lower >= -&limit && range.upper <= limit
        })
    }

    pub(super) fn small_int_binding(&self, node: &SyntaxNode) -> Option<ScalarType> {
        if node.kind != SyntaxKind::Name {
            return None;
        }
        self.local_typed_binding(node)
            .filter(|binding| !self.is_namespace_binding_span(binding.span))
            .and_then(|binding| self.binding_scalar_storage_type(binding))
    }

    pub(super) fn lazy_namespace_binding_type(&self, node: &SyntaxNode) -> Option<ValueType> {
        if self
            .namespace_initializer
            .as_ref()
            .is_some_and(|(name, _)| name == self.text(node))
        {
            return None;
        }
        let symbol = self
            .package
            .resolve_name_at(self.unit, node.span.start, self.text(node))?;
        if symbol.global {
            return None;
        }
        let span = symbol.declaration_span?;
        if !self.is_namespace_binding_span(span) {
            return None;
        }
        let owner = self
            .package
            .units
            .iter()
            .find(|unit| unit.source.id() == span.file)?;
        owner
            .typed_bindings
            .iter()
            .find(|binding| binding.span == span)
            .map(|binding| binding.value_type.clone())
    }

    pub(super) fn is_namespace_binding_span(&self, span: crate::Span) -> bool {
        self.package
            .units
            .iter()
            .find(|unit| unit.source.id() == span.file)
            .is_some_and(|unit| {
                unit.tree.root.children.iter().any(|candidate| {
                    candidate.span == span
                        && matches!(candidate.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
                })
            })
    }

    pub(super) fn append_defaults(
        &self,
        contract: &FunctionContract,
        values: &mut [Option<String>],
    ) {
        if values.iter().all(Option::is_some) {
            return;
        }
        let Some(owner) = self
            .package
            .units
            .iter()
            .find(|unit| unit.source.id() == contract.span.file)
        else {
            return;
        };
        let Some(function) = find_node(
            &owner.tree.root,
            SyntaxKind::FunctionDeclaration,
            contract.span,
        ) else {
            return;
        };
        let Some(parameters) = function
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::ParameterList)
        else {
            return;
        };
        for (index, parameter) in parameters.children.iter().enumerate() {
            if values[index].is_some() || !contract.parameters[index].optional {
                continue;
            }
            if let Some(default) = parameter.children.last() {
                let borrowed_key = self.borrows_text_parameter(contract, index);
                let text = &owner.source.text()[default.span.start..default.span.end];
                if borrowed_key
                    && default.kind == SyntaxKind::Literal
                    && (text.starts_with('\'') || text.starts_with('"'))
                {
                    let value = terrane_lexer::string_literal_value(text);
                    values[index] = Some(format!("{value:?}"));
                    continue;
                }
                let destination = contract.parameters[index].value_type.clone();
                let value = destination
                    .and_then(|destination| match destination {
                        ValueType::Scalar(destination) => {
                            contextual_constant(&owner.source, default, destination)
                                .and_then(Result::ok)
                                .map(|constant| lower_contextual_constant(constant, destination))
                        }
                        ValueType::Optional(_)
                            if &owner.source.text()[default.span.start..default.span.end]
                                == "none" =>
                        {
                            Some("None".to_owned())
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| literal_or_text(&owner.source, default));
                values[index] = Some(if borrowed_key {
                    format!("AsRef::<str>::as_ref(&({value}))")
                } else {
                    value
                });
            }
        }
    }

    pub(super) fn is_builtin(&self, node: &SyntaxNode, identity: &str) -> bool {
        let SyntaxKind::Name = node.kind else {
            return false;
        };
        self.package
            .resolve_name_at(self.unit, node.span.start, self.text(node))
            .is_some_and(|symbol| symbol.compiler_identity() == identity)
    }

    pub(super) fn unary_operator(&self, node: &SyntaxNode) -> Option<String> {
        node.children
            .iter()
            .find(|child| child.kind == SyntaxKind::UnaryOperator)
            .map(|operator| {
                self.text(operator)
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
    }

    pub(super) fn instance_field(
        &self,
        receiver: &SyntaxNode,
        name: &str,
    ) -> Option<&crate::semantics::ObjectField> {
        let ValueType::Object(identity) = self.receiver_value_type(receiver)? else {
            return None;
        };
        // Like method lookup, match a non-exact receiver only for a type
        // application. Fields also require a generic storage declaration.
        let object = self.package.find_nominal_descriptor(&identity, |object| {
            object.identity == identity
                || (!identity.type_arguments.is_empty() && !object.generic_parameters.is_empty())
        })?;
        effective_object_fields(self.package, object)
            .into_iter()
            .find(|field| !field.is_static && field.name == name)
            .map(|field| field.field)
    }

    pub(super) fn object_field(&self, receiver: &SyntaxNode, name: &str) -> bool {
        self.instance_field(receiver, name).is_some()
    }

    pub(super) fn callable_object_field(&self, receiver: &SyntaxNode, name: &str) -> bool {
        self.instance_field(receiver, name).is_some_and(|field| {
            matches!(
                field.value_type,
                ValueType::Function(..) | ValueType::AsyncFunction(..)
            )
        })
    }
    pub(super) fn callable_static_field(&self, node: &SyntaxNode) -> bool {
        let [class, member] = node.children.as_slice() else {
            return false;
        };
        node.kind == SyntaxKind::StaticMemberExpression
            && self.static_storage_name(node).is_some()
            && self.class_designator(class).is_some_and(|object| {
                effective_object_fields(self.package, object)
                    .iter()
                    .any(|field| {
                        field.is_static
                            && field.name == self.text(member)
                            && matches!(
                                field.value_type,
                                ValueType::Function(..) | ValueType::AsyncFunction(..)
                            )
                    })
            })
    }

    pub(super) fn wrapped_object_field(&self, receiver: &SyntaxNode, name: &str) -> bool {
        let Some(ValueType::Object(identity)) = self.receiver_value_type(receiver) else {
            return false;
        };
        let Some(object) = self
            .unit
            .descriptors
            .iter()
            .find(|object| object.identity == identity)
        else {
            return false;
        };
        self.package.class_has_dispatch_variants(&identity)
            && !(self.text(receiver) == "this" && self.current_object.is_some())
            && effective_object_fields(self.package, object)
                .iter()
                .any(|field| field.name == name)
    }

    pub(super) fn value_type_owns_resource(&self, value_type: &ValueType) -> bool {
        if let ValueType::Union(arms) = value_type {
            return arms.iter().any(|arm| self.value_type_owns_resource(arm));
        }
        if matches!(
            value_type,
            ValueType::Function(_, _, effects)
                | ValueType::AsyncFunction(_, _, _, effects)
                if effects.modes.written == InvocationMode::Consuming
        ) {
            return true;
        }
        crate::semantics::application_is_resource_owning(self.package, value_type)
    }

    pub(super) fn object_requires_separation(&self, identity: &ObjectIdentity) -> bool {
        let Some(object) = self
            .unit
            .descriptors
            .iter()
            .find(|object| object.identity == *identity)
        else {
            return false;
        };
        if object.resource_owning {
            return false;
        }
        effective_object_methods(self.unit, object)
            .iter()
            .any(|method| method.name == "destruct")
            || self
                .package
                .class_dispatch_descendants(identity)
                .iter()
                .any(|descendant| object_has_destructor(self.package, &descendant.identity))
            || (object.kind == ObjectKind::Interface
                && self.unit.descriptors.iter().any(|candidate| {
                    candidate.interfaces.contains(&object.identity)
                        && (effective_object_methods(self.unit, candidate)
                            .iter()
                            .any(|method| method.name == "destruct")
                            || self
                                .package
                                .class_dispatch_descendants(&candidate.identity)
                                .iter()
                                .any(|descendant| {
                                    object_has_destructor(self.package, &descendant.identity)
                                }))
                }))
    }

    pub(super) fn reference_storage_expression(&mut self, operand: &SyntaxNode) -> String {
        if let Some(binding) = self.reference_backed_name(operand) {
            if self.binding_may_be_unassigned(binding) {
                let handle = self.available_storage_reference(binding, operand, false);
                return format!("({handle}).clone()");
            }
            format!("({}).clone()", self.local_storage_name(operand))
        } else {
            format!(
                "std::sync::Arc::new(TerraneSharedCell::new({}))",
                self.expression(operand)
            )
        }
    }

    pub(super) fn narrowed_optional_name(&self, operand: &SyntaxNode) -> Option<ValueType> {
        if operand.kind != SyntaxKind::Name {
            return None;
        }
        narrowed_value_type(self.unit, operand, &self.unit.typed_bindings).or_else(|| {
            self.parameter_types
                .iter()
                .rev()
                .find(|(name, _)| name == self.text(operand))
                .and_then(|(_, value_type)| {
                    narrowed_optional_type(self.unit, operand, value_type.clone())
                })
        })
    }

    pub(super) fn mutable_reference_address_expression(&mut self, operand: &SyntaxNode) -> String {
        if let [receiver, index] = operand.children.as_slice()
            && operand.kind == SyntaxKind::IndexExpression
            && let Some(collection_type @ ValueType::List(item)) =
                &self.receiver_value_type(receiver)
        {
            let accessor =
                if crate::semantics::collection_uses_unique_storage(self.package, collection_type)
                    || !crate::semantics::value_type_is_cloneable(
                        self.package,
                        self.unit,
                        item.value_type_ref(),
                    )
                {
                    "get_mut_unique"
                } else {
                    "get_mut"
                };
            let (setup, receiver) = self.live_receiver_parts(receiver);
            let index = self.expression_as(index, ValueType::Scalar(ScalarType::Int));
            let index = self.fallible(
                format!("terrane_collection_support::index_from_int(&({index}))"),
                operand,
            );
            let item = self.fallible(
                format!("({receiver}).{accessor}(__terrane_index).ok_or_else(|| terrane_collection_support::IndexError::from_usize(__terrane_index))"),
                operand,
            );
            return format!("{{ {setup}let __terrane_index = {index}; {item} }}");
        }
        if let [receiver, key] = operand.children.as_slice()
            && operand.kind == SyntaxKind::IndexExpression
            && let Some(
                collection_type @ (ValueType::Map(key_type, item)
                | ValueType::UnorderedMap(key_type, item)),
            ) = &self.receiver_value_type(receiver)
        {
            let accessor =
                if crate::semantics::collection_uses_unique_storage(self.package, collection_type)
                    || !crate::semantics::value_type_is_cloneable(
                        self.package,
                        self.unit,
                        item.value_type_ref(),
                    )
                {
                    "get_mut_unique"
                } else {
                    "get_mut"
                };
            let key = self.expression_as(key, key_type.value_type());
            let (setup, receiver) = self.live_receiver_parts(receiver);
            let item = self.fallible(
                format!("({receiver}).{accessor}(&(__terrane_key)).ok_or(terrane_collection_support::MissingKey)"),
                operand,
            );
            return format!("{{ {setup}let __terrane_key = {key}; {item} }}");
        }
        if let [receiver, member] = operand.children.as_slice()
            && operand.kind == SyntaxKind::MemberExpression
            && let Some((setup, place, borrowed)) = self.projected_field_place_parts(
                operand,
                receiver,
                member,
                true,
                super::members::GuardScope::Place,
            )
        {
            let address = if borrowed {
                place
            } else {
                format!("&mut {place}")
            };
            return if setup.is_empty() {
                address
            } else {
                format!("{{ {setup}{address} }}")
            };
        }
        if matches!(
            self.value_type(operand),
            Some(ValueType::MutableReference(_))
        ) {
            return format!("&mut *({})", self.expression(operand));
        }
        format!("&mut {}", self.receiver_expression(operand))
    }

    pub(super) fn reference_address_expression(&mut self, operand: &SyntaxNode) -> String {
        if operand.kind == SyntaxKind::GroupExpression
            && let Some(inner) = operand.children.first()
        {
            return self.reference_address_expression(inner);
        }
        if let Some(place) = self.namespace_scalar_place(operand) {
            return format!("&{place}");
        }
        if self.reference_backed_name(operand).is_some() {
            return format!(
                "std::sync::Arc::downgrade(&{})",
                self.reference_storage_expression(operand)
            );
        }
        if matches!(
            self.value_type(operand),
            Some(ValueType::SharedReference(_))
        ) {
            return format!("std::sync::Arc::downgrade(&{})", self.expression(operand));
        }
        if self
            .value_type(operand)
            .is_some_and(|value_type| !rust_value_is_copy(&value_type))
            && let Some(reference) = self.narrowed_storage_name(operand, false, false)
        {
            return reference;
        }
        if self.narrowed_optional_name(operand).is_some() {
            let source_name = self.name(operand);
            return format!("&*{source_name}.as_ref().expect(\"semantic optional narrowing\")");
        }
        if operand.kind == SyntaxKind::Name {
            if let Some(binding) = self.local_typed_binding(operand)
                && self.binding_may_be_unassigned(binding)
            {
                return self.available_storage_reference(binding, operand, false);
            }
            return format!("&{}", self.raw_storage_name(operand));
        }
        if operand.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = operand.children.as_slice()
        {
            let projected_borrow = self.wrapped_object_field(receiver, self.text(member))
                || self.receiver_value_type(receiver).is_some_and(|value| {
                    matches!(value, ValueType::Object(identity) if source_field_is_required(self.package, &identity, self.text(member)))
                });
            let (setup, place) = self.borrowed_receiver_parts(operand);
            let address = if projected_borrow {
                place
            } else {
                format!("&({place})")
            };
            return if setup.is_empty() {
                address
            } else {
                format!("{{ {setup}{address} }}")
            };
        }
        if let Some(address) = self.collection_reference_address_expression(operand) {
            return address;
        }
        let message = format!(
            "validated reference expression `{}` has no native address lowering",
            self.text(operand)
        );
        self.failure.get_or_insert(LoweringFailure {
            span: operand.span,
            message,
        });
        "{ compile_error!(\"internal reference-address lowering failure\") }".to_owned()
    }

    fn collection_reference_address_expression(&mut self, operand: &SyntaxNode) -> Option<String> {
        if operand.kind == SyntaxKind::IndexExpression
            && operand.children.first().is_some_and(|collection| {
                self.receiver_value_type(collection).is_some_and(|ty| {
                    crate::semantics::collection_uses_unique_storage(self.package, &ty)
                })
            })
            && let Some((setup, place)) = self.borrowed_index_place_parts(operand)
        {
            return Some(format!("{{ {setup}{place} }}"));
        }
        if operand.kind == SyntaxKind::IndexExpression
            && let [receiver, index] = operand.children.as_slice()
            && matches!(
                self.receiver_value_type(receiver),
                Some(ValueType::List(_) | ValueType::Tuple(_, _))
            )
        {
            return Some(self.list_reference_address_expression(operand, receiver, index));
        }
        if operand.kind == SyntaxKind::IndexExpression
            && let [receiver, key] = operand.children.as_slice()
            && let Some(ValueType::Map(key_type, _) | ValueType::UnorderedMap(key_type, _)) =
                self.receiver_value_type(receiver)
        {
            let receiver = self.expression(receiver);
            let key = self.expression_as(key, key_type.value_type());
            return Some(self.fallible(
                format!("({receiver}).get(&({key})).ok_or(terrane_collection_support::MissingKey)"),
                operand,
            ));
        }
        None
    }

    fn list_reference_address_expression(
        &mut self,
        operand: &SyntaxNode,
        receiver: &SyntaxNode,
        index: &SyntaxNode,
    ) -> String {
        let receiver = self.expression(receiver);
        let index = self.expression_as(index, ValueType::Scalar(ScalarType::Int));
        let converted_index = self.fallible(
            format!("terrane_collection_support::index_from_int(&({index}))"),
            operand,
        );
        let item = self.fallible(
            format!(
                "({receiver}).get(__terrane_index).ok_or_else(|| terrane_collection_support::IndexError::from_usize(__terrane_index))"
            ),
            operand,
        );
        format!("{{ let __terrane_index = {converted_index}; {item} }}")
    }

    pub(super) fn reference_backed_name(&self, node: &SyntaxNode) -> Option<&TypedBinding> {
        if node.kind != SyntaxKind::Name {
            return None;
        }
        let span = self
            .package
            .resolve_name_at(self.unit, node.span.start, self.text(node))?
            .declaration_span?;
        self.unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == span && self.reference_backed(binding))
    }

    pub(super) fn reference_backed(&self, binding: &TypedBinding) -> bool {
        self.package.binding_uses_shared_storage(self.unit, binding)
    }

    pub(super) fn reference_uses_shared_storage(&self, node: &SyntaxNode) -> bool {
        // Owning shared handles use the cell directly. Only an ordinary borrow
        // of shared-backed storage is represented by a weak observer.
        if matches!(
            self.value_type(node),
            Some(ValueType::SharedReference(_) | ValueType::MutableReference(_))
        ) {
            return false;
        }
        let provenance = self
            .unit
            .reference_provenance
            .get(&(node.span.start, node.span.end))
            .or_else(|| {
                self.local_typed_binding(node).and_then(|binding| {
                    self.unit
                        .reference_provenance
                        .get(&(binding.span.start, binding.span.end))
                })
            });
        provenance
            .is_some_and(|provenance| self.reference_owner_uses_shared_storage(provenance.owner))
    }

    pub(super) fn reference_owner_uses_shared_storage(&self, owner: crate::Span) -> bool {
        self.package
            .reference_owner_uses_shared_storage(self.unit, owner)
    }

    pub(super) fn binding_is_reference_owner(&self, binding: &TypedBinding) -> bool {
        self.is_reference_owner_span(binding.span)
    }

    pub(super) fn is_reference_owner_span(&self, owner: crate::Span) -> bool {
        self.unit
            .reference_owner_spans
            .contains(&(owner.start, owner.end))
            || self
                .unit
                .reference_provenance
                .values()
                .any(|provenance| provenance.owner == owner)
    }

    pub(super) fn text<'a>(&'a self, node: &'a SyntaxNode) -> &'a str {
        node.name_override
            .as_deref()
            .unwrap_or_else(|| &self.source.text()[node.span.start..node.span.end])
    }
    pub(super) fn rust_block_body(&self, node: &SyntaxNode) -> String {
        let body = self
            .text(node)
            .split_once('\n')
            .map_or("", |(_, body)| body);
        let lines = body.lines().collect::<Vec<_>>();
        let indentation = lines
            .iter()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.len() - line.trim_start_matches([' ', '\t']).len())
            .min()
            .unwrap_or(0);
        lines
            .into_iter()
            .map(|line| line.get(indentation..).unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn rust_block_needs_snapshot(&self, binding: &TypedBinding, node: &SyntaxNode) -> bool {
        if self.reference_backed(binding)
            || self.borrowed_interpolation_key == Some(binding.span)
            || self.binding_is_reference_owner(binding)
            || self.binding_may_be_unassigned(binding)
            || matches!(&binding.value_type, ValueType::Object(object) if self.object_requires_separation(object))
            || binding_read_value_is_reused(self.package, binding.span, node.span)
        {
            return true;
        }
        // A last lexical read of a captured value can execute on every invocation.
        // Rust identifiers are opaque to source capture inference, so compare owners.
        self.unit.functions_containing(node.span).any(|contract| {
            contract.written_invocation_mode != InvocationMode::Consuming
                && !(contract.span.start <= binding.span.start
                    && binding.span.end <= contract.span.end)
        })
    }

    pub(super) fn rust_block_clone_prelude(&self, node: &SyntaxNode) -> String {
        let identifiers = crate::rust_ir::rust_free_value_identifiers(&self.rust_block_body(node));
        // Keep snapshot creation in declaration order, but never snapshot a
        // shadowed enclosing binding on behalf of the selected native value.
        self.unit
            .typed_bindings
            .iter()
            .filter(|binding| {
                let name = crate::lowering::binding_storage_rust_name(self.unit, binding);
                !matches!(
                    binding.value_type,
                    ValueType::Reference(_) | ValueType::MutableReference(_)
                ) && (!rust_value_is_copy(&binding.value_type)
                    || self.binding_may_be_unassigned(binding))
                    && identifiers.contains(name)
                    && crate::lowering::rust_value_binding_at(self.unit, node.span.start, name)
                        .is_some_and(|(_, selected)| selected.span == binding.span)
                    && self.rust_block_needs_snapshot(binding, node)
            })
            .map(|binding| {
                let name = crate::lowering::binding_storage_rust_name(self.unit, binding);
                if self.binding_may_be_unassigned(binding) {
                    let value = format!(
                        "{name}.as_ref().expect(\"flow-proven available inline Rust capture\")"
                    );
                    if rust_value_is_copy(&binding.value_type) {
                        format!("let {name} = *{value};")
                    } else {
                        format!("let {name} = {value}.clone();")
                    }
                } else if self.borrowed_interpolation_key == Some(binding.span) {
                    format!("let {name} = {name}.to_owned();")
                } else {
                    format!("let {name} = {name}.clone();")
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub(super) fn inline_rust_expression(
        &self,
        node: &SyntaxNode,
        unsafe_boundary: bool,
    ) -> String {
        let body = self.rust_block_body(node);
        let prelude = self.rust_block_clone_prelude(node);
        if !unsafe_boundary && prelude.is_empty() && syn::parse_str::<syn::Expr>(&body).is_ok() {
            return format!("({body})");
        }
        let boundary = if unsafe_boundary { "unsafe " } else { "" };
        format!("{boundary}{{ {prelude} {body} }}")
    }

    pub(super) fn inline_rust_statement(&mut self, node: &SyntaxNode, unsafe_block: bool) {
        if unsafe_block {
            self.line("unsafe {");
        } else {
            self.line("{");
        }
        self.indent += 1;
        let prelude = self.rust_block_clone_prelude(node);
        if !prelude.is_empty() {
            self.line(&prelude);
        }
        for line in self.rust_block_body(node).lines() {
            self.line(line);
        }
        self.indent -= 1;
        self.line("}");
    }

    pub(super) fn control_condition(&mut self, mut node: &SyntaxNode) -> String {
        while node.kind == SyntaxKind::GroupExpression
            && let [grouped] = node.children.as_slice()
        {
            node = grouped;
        }
        let object_truth = matches!(self.value_type(node), Some(ValueType::Object(_)));
        let expression = self.expression(node);
        if object_truth {
            format!("({expression}).truth()")
        } else if node.kind == SyntaxKind::BinaryExpression {
            Self::unwrapped_expression(expression)
        } else {
            expression
        }
    }

    pub(super) fn line_start(&mut self) {
        for _ in 0..self.indent {
            self.output.push_str("    ");
        }
    }

    pub(super) fn debug_point(&mut self, node: &SyntaxNode, role: &str) {
        if !self.debug_information {
            return;
        }
        let comment = format!(
            "/* terrane-debug-point:{}:{}:{}:{role} */",
            node.span.file, node.span.start, node.span.end
        );
        self.line(&format!("__terrane_debug_point!({comment:?});"));
    }

    pub(super) fn narrowed_optional_reference(&self, node: &SyntaxNode) -> bool {
        let key = (node.span.file, node.span.start, node.span.end);
        let Some(identity) = self.unit.flow_binding_ids.get(&key) else {
            return false;
        };
        let physical = self.unit.flow_binding_types.get(identity).or_else(|| {
            self.unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == *identity)
                .map(|binding| &binding.value_type)
        });
        let (Some(ValueType::Reference(physical)), Some(ValueType::Reference(present))) =
            (physical, self.unit.flow_types.get(&key))
        else {
            return false;
        };
        matches!(physical.value_type_ref(), ValueType::Optional(inner)
            if inner.as_ref() == present.value_type_ref())
    }

    fn storage_refinement(&self, node: &SyntaxNode) -> Option<(&ValueType, String)> {
        if self
            .unit
            .async_callable_joined_reads
            .contains_key(&node.span)
        {
            return None;
        }
        let key = (node.span.file, node.span.start, node.span.end);
        let identity = *self.unit.flow_binding_ids.get(&key)?;
        let physical = self.unit.flow_binding_types.get(&identity).or_else(|| {
            self.unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == identity)
                .map(|binding| &binding.value_type)
        })?;
        let value_type = self.unit.flow_types.get(&key)?;
        let variant = match physical {
            ValueType::Union(arms) => {
                let index = arms.iter().position(|arm| arm == value_type)?;
                format!("{}::Arm{index}", union_type_name_for_span(identity))
            }
            ValueType::Optional(inner) if inner.as_ref() == value_type => "Some".to_owned(),
            _ => return None,
        };
        Some((value_type, variant))
    }

    fn storage_refinement_expression(access: &str, variant: &str) -> String {
        format!(
            "match {access} {{ {variant}(value) => value, _ => unreachable!(\"flow-proven storage refinement\") }}"
        )
    }

    pub(super) fn narrowed_storage_projection(
        &self,
        node: &SyntaxNode,
        guard: &str,
        mutable: bool,
    ) -> Option<String> {
        if self.narrowed_optional_reference(node) {
            return Some(format!(
                "({guard}).as_ref().expect(\"semantic optional narrowing\")"
            ));
        }
        let (_, variant) = self.storage_refinement(node)?;
        let access = format!("&{}*{guard}", if mutable { "mut " } else { "" });
        Some(Self::storage_refinement_expression(&access, &variant))
    }

    pub(super) fn narrowed_storage_name(
        &self,
        node: &SyntaxNode,
        owned: bool,
        mutable: bool,
    ) -> Option<String> {
        if self.assignment_target {
            return None;
        }
        if self.narrowed_optional_reference(node) {
            return (!self.reference_uses_shared_storage(node)).then(|| {
                format!(
                    "({}).as_ref().expect(\"semantic optional narrowing\")",
                    self.local_storage_name(node)
                )
            });
        }
        let (value_type, variant) = self.storage_refinement(node)?;
        let shared = self
            .local_typed_binding(node)
            .is_some_and(|binding| self.reference_backed(binding));
        let copy = rust_value_is_copy(value_type)
            || matches!(value_type, ValueType::Reference(_))
            || (owned && self.package.native_value_is_copyable(value_type));
        let take = owned
            && !mutable
            && !shared
            && !copy
            && !matches!(value_type, ValueType::MutableReference(_))
            && !self.binding_value_is_reused(node)
            && !self.non_consuming_capture_read(node);
        let mutable_storage = mutable && !shared;
        let access = if take {
            self.owned_storage_value(node)
        } else {
            self.local_typed_binding(node).map_or_else(
                || {
                    format!(
                        "{}{}",
                        if mutable_storage { "&mut " } else { "&" },
                        self.local_storage_name(node)
                    )
                },
                |binding| self.available_storage_reference(binding, node, mutable_storage),
            )
        };
        let access = if shared {
            format!(
                "&{}*({access}).lock().expect(\"reference lock poisoned\")",
                if mutable { "mut " } else { "" }
            )
        } else {
            access
        };
        let value = Self::storage_refinement_expression(&access, &variant);
        let value = if mutable || take {
            format!("({value})")
        } else if copy {
            format!("*({value})")
        } else if owned && !self.value_type_owns_resource(value_type) {
            format!("({value}).clone()")
        } else {
            format!("({value})")
        };
        Some(
            if shared && owned && !self.value_type_owns_resource(value_type) {
                format!("{{ let __terrane_value = {value}; __terrane_value }}")
            } else {
                value
            },
        )
    }

    fn narrowed_name(&self, node: &SyntaxNode) -> Option<String> {
        let shared = self
            .local_typed_binding(node)
            .is_some_and(|binding| self.reference_backed(binding));
        if let Some(value) = self.narrowed_storage_name(node, shared, false) {
            return Some(value);
        }
        let source_name = self.text(node);
        let narrowed = (!self.assignment_target)
            .then(|| {
                narrowed_value_type(self.unit, node, &self.unit.typed_bindings).or_else(|| {
                    self.parameter_types
                        .iter()
                        .rev()
                        .find(|(name, _)| name == source_name)
                        .and_then(|(_, value_type)| {
                            narrowed_optional_type(self.unit, node, value_type.clone())
                        })
                })
            })
            .flatten();
        if let Some(narrowed) = narrowed {
            let access = format!(
                "{}.as_ref().expect(\"semantic optional narrowing\")",
                self.local_storage_name(node)
            );
            return Some(if rust_value_is_copy(&narrowed) {
                format!("*{access}")
            } else {
                format!("{access}.clone()")
            });
        }
        None
    }

    pub(super) fn line(&mut self, text: &str) {
        self.line_start();
        self.output.push_str(text);
        self.output.push('\n');
    }
}
