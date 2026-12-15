use super::super::prelude::*;
use super::InlineCompletion;
use crate::checked_program::CheckedStmt;
use crate::checked_program::stmt::{
    CheckedBinding, CheckedBlock, CheckedCatch, CheckedForClauses, CheckedIf,
    CheckedIterationTarget, CheckedPlace, CheckedRegion, CheckedSelect, CheckedSwitch, CheckedTry,
    StmtKind,
};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy)]
enum CompletionRoute {
    Return = 1,
    Error = 2,
    Break = 4,
    Continue = 8,
}

impl CompletionRoute {
    const INSIDE_OUT: [Self; 4] = [Self::Error, Self::Return, Self::Break, Self::Continue];

    fn label(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Return => "return",
            Self::Break => "break",
            Self::Continue => "continue",
        }
    }

    fn payload(self) -> &'static str {
        match self {
            Self::Error => "(__terrane_pending_error)",
            Self::Return => "(__terrane_pending_value)",
            Self::Break | Self::Continue => "",
        }
    }

    fn variant(self) -> &'static str {
        match self {
            Self::Return => "Return",
            Self::Error => "Error",
            Self::Break => "Break",
            Self::Continue => "Continue",
        }
    }
}

pub(super) struct InlineRoutes {
    initialized: HashSet<crate::Span>,
    stable_reference_stores: HashSet<crate::Span>,
}

#[derive(Default)]
struct InlineStores {
    initialized: HashSet<crate::Span>,
    shared_reads: HashSet<crate::Span>,
    opaque_reads: HashSet<crate::Span>,
    references: HashMap<crate::Span, Vec<(crate::Span, crate::Span)>>,
}

impl InlineStores {
    fn collect(&mut self, emitter: &Emitter<'_>, node: &SyntaxNode, function_body: bool) {
        fn shared_ref_operand<'a>(
            emitter: &Emitter<'_>,
            value: &'a SyntaxNode,
        ) -> Option<&'a SyntaxNode> {
            let value = crate::semantics::ungrouped_expression(value);
            if value.kind != SyntaxKind::UnaryExpression
                || emitter.unary_operator(value).as_deref() != Some("ref")
            {
                return None;
            }
            value
                .children
                .last()
                .map(crate::semantics::ungrouped_expression)
                .filter(|operand| operand.kind == SyntaxKind::Name)
        }
        if node.kind == SyntaxKind::UnaryExpression
            && let Some(operand) = shared_ref_operand(emitter, node)
        {
            self.shared_reads.insert(operand.span);
        }
        if matches!(
            node.kind,
            SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock
        ) {
            self.opaque_reads.insert(node.span);
        }
        if function_body {
            for statement in &node.children {
                if matches!(statement.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
                    && let Some(target) = statement.assignment_target()
                    && emitter.unit.flow_binding_ids.get(&(
                        statement.span.file,
                        statement.span.start,
                        statement.span.end,
                    )) == Some(&statement.span)
                    && statement.children.last().is_some_and(|value| {
                        value.span != target.span && value.kind != SyntaxKind::TypeExpression
                    })
                {
                    self.initialized.insert(statement.span);
                }
            }
        }
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && let Some(target) = node.assignment_target()
            && target.kind == SyntaxKind::Name
            && let Some(value) = node.children.last()
            && let Some(operand) = shared_ref_operand(emitter, value)
            && let Some(owner) = emitter.local_binding_identity(operand)
            && let Some(&binding) =
                emitter
                    .unit
                    .flow_binding_ids
                    .get(&(node.span.file, node.span.start, node.span.end))
        {
            self.references
                .entry(binding)
                .or_default()
                .push((node.span, owner));
        }
        for child in &node.children {
            self.collect(
                emitter,
                child,
                child.kind == SyntaxKind::Block
                    && matches!(
                        node.kind,
                        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
                    ),
            );
        }
    }
}

impl InlineRoutes {
    fn new(emitter: &Emitter<'_>) -> Self {
        let mut stores = InlineStores::default();
        stores.collect(emitter, &emitter.unit.tree.root, false);
        let function_at = |span: crate::Span| {
            emitter
                .unit
                .enclosing_function_spans
                .get(&span.start)
                .copied()
                .flatten()
        };
        let mut facts = Self {
            initialized: stores.initialized,
            stable_reference_stores: HashSet::new(),
        };
        let mut stable_lenders = HashMap::new();
        let bindings = emitter
            .unit
            .typed_bindings
            .iter()
            .map(|binding| (binding.span, binding))
            .collect::<HashMap<_, _>>();
        for (identity, writes) in stores.references {
            let Some(binding) = bindings.get(&identity) else {
                continue;
            };
            if !facts.initialized.contains(&identity)
                || !matches!(emitter.flow_binding_type(binding), ValueType::Reference(_))
                || emitter.reference_backed(binding)
                || emitter.is_reference_owner_span(identity)
            {
                continue;
            }
            let stable = writes
                .into_iter()
                .filter_map(|(store, owner)| {
                    let owner_binding = bindings.get(&owner)?;
                    if owner.end > store.start
                        || binding.scope != owner_binding.scope
                        || function_at(store) != binding.scope
                    {
                        return None;
                    }
                    (*stable_lenders.entry(owner).or_insert_with(|| {
                        facts.initialized.contains(&owner)
                            && matches!(
                                emitter.flow_binding_type(owner_binding),
                                ValueType::Scalar(_)
                            )
                            && !emitter.reference_backed(owner_binding)
                            && crate::semantics::binding_reads_confined(
                                emitter.package,
                                owner,
                                |read| {
                                    stores.shared_reads.contains(&read)
                                        && function_at(read) == owner_binding.scope
                                },
                            )
                    }))
                    .then_some(store)
                })
                .collect::<HashSet<_>>();
            // Widening the shared loans from these stores across a completion
            // join is harmless: every version lends from initialized storage
            // that is only borrowed immutably and is never moved or written.
            if stable.contains(&identity)
                && crate::semantics::binding_uses_confined(
                    emitter.package,
                    identity,
                    |read| !stores.opaque_reads.contains(&read),
                    |write| stable.contains(&write),
                )
            {
                facts.stable_reference_stores.extend(stable);
            }
        }
        facts
    }
}

impl Emitter<'_> {
    fn awaited_statement(&mut self, node: &SyntaxNode, discarded_call: Option<crate::Span>) {
        // A native await discards only its successful output, not the
        // owner constructed by the operand or the await's error channel.
        if let Some(expression) = self.lower_native_await(node, true) {
            self.line(&format!("{expression};"));
            return;
        }
        self.discarded_call = discarded_call;
        let expression = self.expression(node);
        self.discarded_call = None;
        self.line(&format!("{expression};"));
    }

    fn invalidate_fresh_lists(&mut self, referenced: &[crate::Span]) {
        self.fresh_empty_lists
            .retain(|binding| !referenced.contains(binding));
    }

    fn inlines_shared_view(&self, node: &SyntaxNode) -> bool {
        self.shared_async_receiver
            && self
                .unit
                .field_observations
                .shared_async
                .stores
                .contains(&node.span)
    }

    pub(super) fn statement(&mut self, statement: CheckedStmt<'_>) {
        let node = statement.syntax;
        if self.inlines_shared_view(node) {
            return;
        }
        if let StmtKind::LocalFunction(function) = statement.kind {
            if !self.active_local_functions.contains(&node.span) {
                self.local_function(function);
            }
            return;
        }
        if statement.has_debug_point() {
            self.debug_point(node, "user");
        }
        let referenced_fresh_lists = self.fresh_lists_referenced_by(node);
        if matches!(
            statement.kind,
            StmtKind::ForEach { .. } | StmtKind::ForClauses(_)
        ) {
            self.invalidate_fresh_lists(&referenced_fresh_lists);
        }
        match statement.kind {
            StmtKind::WithRegion(region) => self.with_region_statement(region),
            StmtKind::Match(checked) => self.enum_match_statement(node.span, checked),
            StmtKind::Switch(checked) => self.switch_statement(node.span, checked),
            StmtKind::Bind(binding) => {
                if !self.global_assignment(
                    binding.name,
                    binding.initializer,
                    binding.declared_global,
                ) {
                    self.binding(binding);
                }
            }
            StmtKind::Assign { place, value } => self.assignment(node, place, value),
            StmtKind::Call { callee, arguments } => {
                let expression = if let Some(expression) =
                    self.collection_mutation_statement(node, callee, arguments)
                {
                    expression
                } else {
                    self.discarded_call = Some(node.span);
                    let expression = self.expression(node);
                    self.discarded_call = None;
                    expression
                };
                self.line(&format!("{expression};"));
            }
            StmtKind::Initialize => {
                let expression = self.expression(node);
                self.line(&format!("let _ = {expression};"));
            }
            StmtKind::Await { discarded_call } => self.awaited_statement(node, discarded_call),
            StmtKind::Postfix { place, increment } => self.postfix(node, place, increment),
            StmtKind::If(checked) => self.if_statement(checked),
            StmtKind::InlineRust { unsafe_block } => self.inline_rust_statement(node, unsafe_block),
            StmtKind::While { condition, body } => {
                self.while_statement(condition, body, &referenced_fresh_lists);
            }
            StmtKind::ForEach {
                target,
                iterable,
                body,
            } => self.for_each(node, target, iterable, body),
            StmtKind::ForClauses(checked) => self.for_clauses(checked),
            StmtKind::Select(checked) => self.select_statement(node.span, checked),
            StmtKind::Return(value) => self.return_statement(value),
            StmtKind::Throw(value) => self.throw_statement(node, value),
            StmtKind::Try(checked) => self.try_statement(node, checked),
            StmtKind::Break => {
                let exit = self.break_exit();
                self.line(&format!("{exit};"));
            }
            StmtKind::Continue => {
                let exit = self.continue_exit();
                self.line(&format!("{exit};"));
            }
            StmtKind::Discard { .. } | StmtKind::Declaration => {}
            StmtKind::LocalFunction(_) => {
                unreachable!("local functions are handled before executable statements")
            }
        }
        self.emit_field_borrows(node);
        if let Some(&view) = self.view_lengths.get(&node.span) {
            let name = self.storage_name_at(
                self.text(node.assignment_target().expect("view store")),
                view,
            );
            let declare = if node.span == view { "let mut " } else { "" };
            self.line(&format!(
                "{declare}__terrane_length_{} = {name}.length();",
                view.start
            ));
        }
        self.emit_callable_drops_after(statement.original);
        self.invalidate_fresh_lists(&referenced_fresh_lists);
    }

    fn emit_field_borrows(&mut self, node: &SyntaxNode) {
        if let Some(fields) = self.unit.field_observations.borrows.get(&node.span) {
            let name = self.storage_name_at(
                self.text(node.assignment_target().expect("observed field owner")),
                node.span,
            );
            let declare = if self.active_function_bindings.contains_key(&node.span) {
                ""
            } else {
                "let "
            };
            for (field, path) in fields {
                let mut place = name.clone();
                for member in path {
                    place.push('.');
                    place.push_str(&rust_name(member));
                }
                self.line(&format!(
                    "{declare}__terrane_field_{} = &{place};",
                    field.start
                ));
            }
        }
    }

    fn return_statement(&mut self, operand: Option<&SyntaxNode>) {
        let value = operand.map_or_else(
            || "()".to_owned(),
            |value| {
                let value = if let Some(return_type) = self.return_type.clone() {
                    self.expression_as(value, return_type)
                } else {
                    self.expression(value)
                };
                Self::unwrapped_expression(value)
            },
        );
        let exit = self.return_exit(&value);
        self.line(&format!("{exit};"));
    }

    fn with_region_statement(&mut self, region: CheckedRegion<'_>) {
        self.line("{");
        self.indent += 1;
        self.statement(region.acquisition());
        self.block(region.body);
        self.indent -= 1;
        self.line("}");
    }

    pub(super) fn emit_callable_drops_after(&mut self, node: &SyntaxNode) {
        let key = (node.span.file, node.span.start, node.span.end);
        let drops = self
            .unit
            .callable_drops_after
            .get(&key)
            .into_iter()
            .flatten()
            .filter_map(|span| {
                self.unit
                    .typed_bindings
                    .iter()
                    .find(|binding| binding.span == *span)
            })
            .map(|binding| self.binding_storage_name(binding).to_owned())
            .collect::<Vec<_>>();
        for binding in drops {
            self.line(&format!("drop({binding});"));
        }
    }

    fn collection_mutation_statement(
        &mut self,
        node: &SyntaxNode,
        callee: &SyntaxNode,
        arguments: &SyntaxNode,
    ) -> Option<String> {
        let (receiver, receiver_type, operation) =
            collection_member_call(self.unit, callee, &self.unit.typed_bindings)
                .ok()
                .flatten()?;
        let list_append_vector = (operation == "append")
            .then(|| self.local_typed_binding(receiver))
            .flatten()
            .and_then(|binding| {
                self.list_append_borrows
                    .iter()
                    .rev()
                    .find(|borrow| borrow.binding == binding.span)
                    .map(|borrow| borrow.vector.clone())
            });
        let (setup, receiver_value) = self.live_receiver_parts(receiver);
        let mut argument_setup = String::new();
        let mut argument_index = 0;
        let mut stage_argument = |value: String| {
            let name = format!("__terrane_collection_argument_{argument_index}");
            argument_index += 1;
            write!(argument_setup, "let {name} = {value}; ").unwrap();
            name
        };
        let values = arguments
            .children
            .iter()
            .map(|argument| argument.children.last().unwrap_or(argument))
            .collect::<Vec<_>>();
        let mutation = self.collection_mutation_for_operation(
            node,
            (&receiver_type, &operation),
            &values,
            &mut stage_argument,
            list_append_vector,
            &receiver_value,
        );
        mutation.map(|mutation| format!("{{ {setup}{argument_setup}{mutation}; }}"))
    }

    fn collection_mutation_for_operation(
        &mut self,
        node: &SyntaxNode,
        (receiver_type, operation): (&ValueType, &str),
        values: &[&SyntaxNode],
        stage_argument: &mut impl FnMut(String) -> String,
        list_append_vector: Option<String>,
        receiver_value: &str,
    ) -> Option<String> {
        let unique = crate::semantics::collection_uses_unique_storage(self.package, receiver_type);
        match (receiver_type, operation) {
            (ValueType::List(item), "append") => {
                let value = stage_argument(self.expression_as(values[0], item.value_type()));
                if let Some(vector) = list_append_vector {
                    Some(format!("{vector}.push({value})"))
                } else {
                    let method = if unique
                        || matches!(
                            item.value_type_ref(),
                            ValueType::InvocationScopedNative { .. }
                        ) {
                        "push_unique"
                    } else {
                        "append"
                    };
                    Some(format!("({receiver_value}).{method}({value})"))
                }
            }
            (ValueType::List(item), "set") => {
                let index = self.expression_as(values[0], ValueType::Scalar(ScalarType::Int));
                let index = self.fallible(
                    format!("terrane_collection_support::index_from_int(&({index}))"),
                    node,
                );
                let index = stage_argument(index);
                let value = stage_argument(self.expression_as(values[1], item.value_type()));
                let method = if unique { "set_unique" } else { "set" };
                Some(self.fallible(
                    format!("({receiver_value}).{method}({index}, {value})"),
                    node,
                ))
            }
            (ValueType::List(_), "clear") => {
                let method = if unique { "clear_unique" } else { "clear" };
                Some(format!("({receiver_value}).{method}()"))
            }
            (ValueType::List(item), "sort" | "sort.descending") => {
                let comparator =
                    super::calls::list_sort_comparator(item, operation == "sort.descending");
                Some(format!("({receiver_value}).sort_by({comparator})"))
            }
            (ValueType::Map(key, value) | ValueType::UnorderedMap(key, value), "set") => {
                let key = stage_argument(self.expression_as(values[0], key.value_type()));
                let value = stage_argument(self.expression_as(values[1], value.value_type()));
                let method = if unique { "set_unique" } else { "set" };
                Some(format!("({receiver_value}).{method}({key}, {value})"))
            }
            (ValueType::Map(key, _) | ValueType::UnorderedMap(key, _), "remove.checked") => {
                let method = if unique {
                    "remove_checked_unique"
                } else {
                    "remove_checked"
                };
                Some(format!(
                    "let _ = ({receiver_value}).{method}(&({}))",
                    stage_argument(self.expression_as(values[0], key.value_type()))
                ))
            }
            (ValueType::Map(key, _) | ValueType::UnorderedMap(key, _), "remove") => {
                let key = stage_argument(self.expression_as(values[0], key.value_type()));
                let method = if unique { "remove_unique" } else { "remove" };
                Some(format!(
                    "let _ = {}",
                    self.fallible(format!("({receiver_value}).{method}(&({key}))"), node)
                ))
            }
            (ValueType::Set(item) | ValueType::UnorderedSet(item), "add") => Some(format!(
                "({receiver_value}).add({})",
                stage_argument(self.expression_as(values[0], item.value_type()))
            )),
            _ => None,
        }
    }

    pub(super) fn assigned_binding(&self, left: &SyntaxNode) -> Option<TypedBinding> {
        (left.kind == SyntaxKind::Name)
            .then(|| self.local_typed_binding(left).cloned())
            .flatten()
    }

    fn binding_write_type(&self, binding: &TypedBinding, storage: &TypedBinding) -> ValueType {
        // Keep the declared destination for unrelated kinds of flow refinement.
        if matches!(binding.value_type, ValueType::AsyncFunction(..))
            || binding.value_type.async_callable_item().is_some()
        {
            self.flow_binding_type(storage)
        } else {
            binding.value_type.clone()
        }
    }

    pub(super) fn assign_static_field(&mut self, left: &SyntaxNode, value: &str) -> bool {
        let [receiver, member] = left.children.as_slice() else {
            return false;
        };
        if left.kind != SyntaxKind::StaticMemberExpression {
            return false;
        }
        let Some(object) = self.class_designator(receiver) else {
            return false;
        };
        let storage = rust_static_field_name(self.package, &object.identity, self.text(member));
        let value_type = self.value_type(left).expect("validated static field type");
        if matches!(value_type, ValueType::Object(_)) {
            self.line(&format!("{storage}.replace({value});"));
        } else {
            let destination_type = rust_value_type(self.package, value_type);
            self.line(&format!(
                "{{ let __terrane_static_value: {destination_type} = {value}; *{storage}.lock().expect(\"static field lock poisoned\") = __terrane_static_value; }}"
            ));
        }
        true
    }

    #[expect(
        clippy::too_many_lines,
        reason = "assignment lowering keeps ownership-sensitive target forms in one dispatch"
    )]
    fn assignment(&mut self, node: &SyntaxNode, place: CheckedPlace<'_>, value: &SyntaxNode) {
        let target = place.syntax;
        if self.global_assignment(target, Some(value), false) {
            return;
        }
        if let Some((receiver, index)) = place.indexed
            && let Some(receiver_type) = self.receiver_value_type(receiver)
        {
            let (setup, receiver_value) = self.live_receiver_parts(receiver);
            let method =
                if crate::semantics::collection_uses_unique_storage(self.package, &receiver_type) {
                    "set_unique"
                } else {
                    "set"
                };
            match receiver_type {
                ValueType::List(item) => {
                    let index = self.expression_as(index, ValueType::Scalar(ScalarType::Int));
                    let index = self.fallible(
                        format!("terrane_collection_support::index_from_int(&({index}))"),
                        node,
                    );
                    let value = self.expression_as(value, item.value_type());
                    let mutation = self.fallible(
                        format!("({receiver_value}).{method}(__terrane_index, __terrane_value)"),
                        node,
                    );
                    self.line(&format!(
                        "{{ {setup} let __terrane_index = {index}; let __terrane_value = {value}; let _ = {mutation}; }}"
                    ));
                }
                ValueType::Map(key, value_type) | ValueType::UnorderedMap(key, value_type) => {
                    let key = self.expression_as(index, key.value_type());
                    let value = self.expression_as(value, value_type.value_type());
                    self.line(&format!(
                        "{{ {setup} let __terrane_key = {key}; let __terrane_value = {value}; ({receiver_value}).{method}(__terrane_key, __terrane_value); }}"
                    ));
                }
                _ => {}
            }
            return;
        }
        let (left, right) = (target, value);
        if let Some(ValueType::MutableReference(item)) = self.value_type(left) {
            let value = self.expression_as(right, item.value_type());
            let target = self.expression(left);
            self.line(&format!("*({target}) = {value};"));
            return;
        }
        let assigned_binding = self.assigned_binding(left);
        let union_binding = assigned_binding
            .as_ref()
            .filter(|binding| {
                !binding.destination_arms.is_empty()
                    || matches!(self.flow_binding_type(binding), ValueType::Union(_))
            })
            .cloned();
        let value_type = assigned_binding
            .as_ref()
            .map(|binding| self.binding_write_type(binding, binding))
            .or_else(|| self.value_type(left));
        let native_field_type = self.native_field_type(left);
        let field_value_type = match left.children.as_slice() {
            [receiver, member]
                if left.kind == SyntaxKind::MemberExpression
                    && self.object_field(receiver, self.text(member)) =>
            {
                native_field_type
                    .as_ref()
                    .map(crate::rust_interop::projection::ProjectedType::rust_type)
                    .or_else(|| {
                        value_type
                            .as_ref()
                            .map(|value_type| rust_value_type(self.package, value_type.clone()))
                    })
            }
            _ => None,
        };
        let source_field_type = native_field_type
            .as_ref()
            .filter(|projected| !projected.has_identity_representation())
            .and(value_type.as_ref())
            .map(|value_type| rust_value_type(self.package, value_type.clone()));
        let value = if let Some(binding) = union_binding {
            self.union_value(&binding, right)
        } else if let Some(value_type) = value_type {
            self.expression_as(right, value_type)
        } else {
            self.expression(right)
        };
        let value = if let Some(binding) = assigned_binding
            .as_ref()
            .filter(|binding| self.task_binding_is_heterogeneous(binding))
        {
            self.erase_task_write(binding, &value, right)
        } else {
            value
        };
        let value = if let Some(projected) = native_field_type.as_ref()
            && !projected.has_identity_representation()
        {
            let converted = projected_argument_expression(
                "__terrane_field_value",
                projected,
                self.package,
                self.registry,
            );
            let annotation = source_field_type
                .as_ref()
                .map_or(String::new(), |ty| format!(": {ty}"));
            // The source can exit the enclosing try. Only native conversion
            // belongs inside the foreign Result / `?` boundary.
            self.fallible(
                format!("{{ let __terrane_field_value{annotation} = {value}; (|| -> Result<_, crate::TerraneForeignError> {{ Ok({converted}) }})() }}"),
                node,
            )
        } else {
            value
        };
        if self.assign_static_field(left, &value) {
            return;
        }
        if let [receiver, member] = left.children.as_slice()
            && left.kind == SyntaxKind::MemberExpression
            && let Some(ValueType::Object(identity)) = self.receiver_value_type(receiver)
        {
            let (setup, receiver_value) = self.live_receiver_parts(receiver);
            let field = self.native_field_name(
                Some(&ValueType::Object(identity.clone())),
                self.text(member),
            );
            let required = source_field_is_required(self.package, &identity, self.text(member));
            let wrapped = self.wrapped_object_field(receiver, self.text(member));
            let target = match (wrapped, required) {
                (true, true) => format!("*({receiver_value}).terrane_field_{field}_slot_mut()"),
                (true, false) => format!("*({receiver_value}).terrane_field_{field}_mut()"),
                (false, _) => format!("({receiver_value}).{field}"),
            };
            let assigned = if required {
                "Some(__terrane_value)"
            } else {
                "__terrane_value"
            };
            let annotation = field_value_type.map_or_else(String::new, |ty| format!(": {ty}"));
            self.line(&format!(
                "{{ {setup} let __terrane_value{annotation} = {value}; {target} = {assigned}; }}"
            ));
            return;
        }
        if self.is_async_mutable_capture(left) {
            let target = self.local_storage_name(left);
            if self.reference_backed_name(left).is_some() {
                self.line(&format!(
                    "{{ let callable_capture_value = {value}; *{target}.snapshot().lock().expect(\"reference lock poisoned\") = callable_capture_value; }}"
                ));
                return;
            }
            self.line(&format!(
                "{{ let callable_capture_value = {value}; *{target}.lock() = callable_capture_value; }}"
            ));
            return;
        }
        let reference_backed = assigned_binding
            .as_ref()
            .is_some_and(|binding| self.reference_backed(binding));
        let conditional = assigned_binding
            .as_ref()
            .is_some_and(|binding| self.binding_may_be_unassigned(binding));
        if reference_backed && conditional {
            // Availability wraps the handle, not the payload. Evaluate the
            // RHS before inspecting the slot, and keep existing aliases live.
            let slot = self.local_storage_name(left);
            self.line(&format!(
                "{{ let __terrane_next = {value}; if let Some(__terrane_cell) = &{slot} {{ \
                 *__terrane_cell.lock().expect(\"reference lock poisoned\") = __terrane_next; \
                 }} else {{ let _ = {slot}.insert(std::sync::Arc::new(TerraneSharedCell::new(__terrane_next))); }} }}"
            ));
            return;
        }
        let previous_assignment_target = self.assignment_target;
        self.assignment_target = true;
        let target = if reference_backed {
            format!(
                "*{}.lock().expect(\"reference lock poisoned\")",
                self.local_storage_name(left)
            )
        } else if left.kind == SyntaxKind::Name && self.text(left) == "this" {
            let receiver = if self.shared_async_receiver {
                self.receiver_guard_expression(left)
            } else {
                self.raw_storage_name(left)
            };
            format!("*({receiver})")
        } else {
            self.expression(left)
        };
        self.assignment_target = previous_assignment_target;
        if conditional {
            self.line(&format!("let _ = {target}.insert({value});"));
        } else if assigned_binding.as_ref().is_some_and(|binding| {
            crate::semantics::binding_stores_are_independent(self.package, self.unit, binding)
        }) {
            self.line(&format!("let {target} = {value};"));
        } else {
            self.line(&format!("{target} = {value};"));
        }
        if let Some(binding) = &assigned_binding
            && !reference_backed
            && !self.emitted_store_is_read(binding.span, node.span)
        {
            self.line(&format!("let _ = &{target};"));
        }
    }

    // A read in the source can belong to only one continuation of a cloned
    // cleanup. Keep the ordinary dead-store observation on each emitted copy.
    pub(super) fn emitted_store_is_read(&self, binding: crate::Span, store: crate::Span) -> bool {
        !self.duplicated_cleanup && binding_store_value_is_read(self.package, binding, store)
    }

    fn rust_error_kind(&self, identity: &str, name: &str) -> String {
        if let Some(kind) = rust_builtin_error_kind(identity) {
            kind.to_owned()
        } else {
            let descriptor = self.registry.register_descriptor(identity, name);
            format!("Custom(DescriptorId({descriptor}))")
        }
    }

    fn rust_thrown_error_kind(&self, node: &SyntaxNode) -> String {
        if let Some(ValueType::Object(identity)) = self.value_type(node) {
            return self.rust_error_kind(&identity.qualified_base(), &identity.name);
        }
        let descriptor = if node.kind == SyntaxKind::CallExpression {
            node.children.first().unwrap_or(node)
        } else {
            node
        };
        let descriptor = if descriptor.kind == SyntaxKind::ConstructionExpression {
            descriptor.children.first().unwrap_or(descriptor)
        } else {
            descriptor
        };
        let symbol = self
            .package
            .resolve_name_at(self.unit, descriptor.span.start, self.text(descriptor))
            .expect("semantic throw must have a resolved descriptor");
        self.rust_error_kind(&symbol.identity, &symbol.name)
    }
    fn drain_select_operation(
        &mut self,
        select_index: usize,
        case_index: usize,
        operand: &SyntaxNode,
    ) {
        let await_operation =
            format!("__terrane_select_future_{select_index}_{case_index}.as_mut().await");
        if self.awaited_throws(operand) {
            let site = self.error_site(operand);
            self.line(&format!(
                "if let Some(Err(__terrane_select_error)) = {await_operation} {{ __terrane_select_cleanup_error_{select_index} = Some(__terrane_trace_error(__terrane_select_error, {site})); }}"
            ));
        } else {
            self.line(&format!("let _ = {await_operation};"));
        }
    }

    fn propagate_select_cleanup_error(&mut self, select_index: usize) {
        self.line(&format!(
            "if let Some(__terrane_select_cleanup_error) = __terrane_select_cleanup_error_{select_index}.take() {{"
        ));
        self.indent += 1;
        if self.try_completion {
            let exit = self.completion_error("__terrane_select_cleanup_error");
            self.line(&format!("{exit};"));
        } else if self.propagate_errors {
            self.line("return Err(__terrane_select_cleanup_error);");
        } else {
            self.line("__terrane_uncaught(__terrane_select_cleanup_error);");
        }
        self.indent -= 1;
        self.line("}");
    }

    #[expect(
        clippy::too_many_lines,
        reason = "selection construction, polling, cleanup, and dispatch must remain visibly ordered"
    )]
    fn select_statement(&mut self, span: crate::Span, select: CheckedSelect<'_>) {
        let index = span.start;
        let cases = select.cases();
        let has_throwing_case = cases.clone().any(|case| self.awaited_throws(case.future));
        let construction_throws = cases
            .clone()
            .map(|case| self.select_construction_throws(case.future))
            .collect::<Vec<_>>();
        let has_construction_failure = construction_throws.iter().any(|throws| *throws);
        let mut future_expressions = Vec::with_capacity(cases.len());
        for (case_index, case) in cases.clone().enumerate() {
            let prior_try_completion = self.try_completion;
            let prior_propagate_errors = self.propagate_errors;
            if construction_throws[case_index] {
                self.try_completion = false;
                self.propagate_errors = true;
            }
            future_expressions.push(self.expression(case.future));
            self.try_completion = prior_try_completion;
            self.propagate_errors = prior_propagate_errors;
        }
        self.line("{");
        self.indent += 1;
        self.line(&format!(
            "let mut __terrane_select_guard_{index} = __terrane_finally_guard();"
        ));
        if has_throwing_case || has_construction_failure {
            self.line(&format!(
                "let mut __terrane_select_cleanup_error_{index}: Option<TerraneError> = None;"
            ));
        }
        for (case_index, future) in future_expressions.iter().enumerate() {
            self.line(&format!(
                "let __terrane_select_control_{index}_{case_index} = __terrane_select_control();"
            ));
            if construction_throws[case_index] {
                self.line(&format!(
                    "let __terrane_select_unpinned_{index}_{case_index} = match (|| -> Result<_, TerraneError> {{ Ok({future}) }})() {{"
                ));
                self.indent += 1;
                self.line("__terrane_select_constructed => match __terrane_select_constructed {");
                self.indent += 1;
                self.line("Ok(__terrane_select_future) => __terrane_select_future,");
                self.line("Err(__terrane_select_error) => {");
                self.indent += 1;
                self.line(&format!(
                    "__terrane_select_cleanup_error_{index} = Some(__terrane_select_error);"
                ));
                for prior in (0..case_index).rev() {
                    self.line(&format!(
                        "__terrane_select_control_{index}_{prior}.request_cancel();"
                    ));
                }
                for (prior, case) in cases.clone().take(case_index).enumerate().rev() {
                    self.drain_select_operation(index, prior, case.future);
                }
                self.line("__terrane_wait_projected_cleanups().await;");
                self.line(&format!("__terrane_select_guard_{index}.finish();"));
                self.propagate_select_cleanup_error(index);
                self.line("unreachable!(\"select construction failure propagates\");");
                self.indent -= 1;
                self.line("}");
                self.indent -= 1;
                self.line("},");
                self.indent -= 1;
                self.line("};");
                self.line(&format!(
                    "let mut __terrane_select_future_{index}_{case_index} = std::pin::pin!(__terrane_select_operation(__terrane_select_control_{index}_{case_index}.clone(), __terrane_select_unpinned_{index}_{case_index}));"
                ));
            } else {
                self.line(&format!(
                    "let mut __terrane_select_future_{index}_{case_index} = std::pin::pin!(__terrane_select_operation(__terrane_select_control_{index}_{case_index}.clone(), {future}));"
                ));
            }
            self.line(&format!(
                "let mut __terrane_select_result_{index}_{case_index} = None;"
            ));
        }
        self.line(&format!(
            "let __terrane_select_winner_{index} = std::future::poll_fn(|__terrane_select_context| {{"
        ));
        self.indent += 1;
        self.line("if __terrane_cancellation_is_requested() { return std::task::Poll::Ready(usize::MAX); }");
        self.line(&format!(
            "for __terrane_select_offset in 0..{}usize {{",
            cases.len()
        ));
        self.indent += 1;
        self.line(&format!(
            "let __terrane_select_candidate = (__terrane_select_cursor_{index} + __terrane_select_offset) % {}usize;",
            cases.len()
        ));
        self.line("match __terrane_select_candidate {");
        self.indent += 1;
        for case_index in 0..cases.len() {
            self.line(&format!("{case_index} => {{"));
            self.indent += 1;
            self.line(&format!(
                "match Future::poll(__terrane_select_future_{index}_{case_index}.as_mut(), __terrane_select_context) {{"
            ));
            self.indent += 1;
            self.line("std::task::Poll::Ready(Some(__terrane_select_value)) => {");
            self.indent += 1;
            self.line(&format!(
                "__terrane_select_result_{index}_{case_index} = Some(__terrane_select_value);"
            ));
            self.line(&format!(
                "return std::task::Poll::Ready({case_index}usize);"
            ));
            self.indent -= 1;
            self.line("}");
            self.line(
                "std::task::Poll::Ready(None) => unreachable!(\"case cancellation starts only after winner selection\"),",
            );
            self.line("std::task::Poll::Pending => {}");
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
        }
        self.line("_ => unreachable!(\"select candidate is within the case count\"),");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.line("std::task::Poll::Pending");
        self.indent -= 1;
        self.line("}).await;");
        self.line(&format!(
            "if __terrane_select_winner_{index} == usize::MAX {{"
        ));
        self.indent += 1;
        for case_index in (0..cases.len()).rev() {
            self.line(&format!(
                "__terrane_select_control_{index}_{case_index}.request_cancel();"
            ));
        }
        for (case_index, case) in cases.clone().enumerate().rev() {
            self.drain_select_operation(index, case_index, case.future);
        }
        self.line("__terrane_wait_projected_cleanups().await;");
        self.line(&format!("__terrane_select_guard_{index}.finish();"));
        if has_throwing_case {
            self.propagate_select_cleanup_error(index);
        }
        self.line(&format!(
            "__terrane_finish_cancelled_select(__terrane_select_guard_{index}).await;"
        ));
        self.indent -= 1;
        self.line("}");
        self.line(&format!(
            "__terrane_select_cursor_{index} = (__terrane_select_winner_{index} + 1usize) % {}usize;",
            cases.len()
        ));
        self.line(&format!("match __terrane_select_winner_{index} {{"));
        self.indent += 1;
        for winner in 0..cases.len() {
            self.line(&format!("{winner} => {{"));
            self.indent += 1;
            for loser in (0..cases.len()).rev().filter(|loser| *loser != winner) {
                self.line(&format!(
                    "__terrane_select_control_{index}_{loser}.request_cancel();"
                ));
            }
            for (loser, case) in cases.clone().enumerate().rev() {
                if loser != winner {
                    self.drain_select_operation(index, loser, case.future);
                }
            }
            self.indent -= 1;
            self.line("}");
        }
        self.line("_ => unreachable!(\"selected winner is within the case count\"),");
        self.indent -= 1;
        self.line("}");
        self.line("__terrane_wait_projected_cleanups().await;");
        self.line(&format!("__terrane_select_guard_{index}.finish();"));
        if has_throwing_case {
            self.propagate_select_cleanup_error(index);
        }
        self.line(&format!("match __terrane_select_winner_{index} {{"));
        self.indent += 1;
        for (case_index, case) in cases.enumerate() {
            self.line(&format!("{case_index} => {{"));
            self.indent += 1;
            let output = format!(
                "__terrane_select_result_{index}_{case_index}.take().expect(\"selected case owns its ready result\")"
            );
            let output = self.traced_await_output(output, case.future);
            if let Some(binding) = case.result_binding() {
                let span = binding.span;
                let identity = self
                    .unit
                    .flow_binding_ids
                    .get(&(span.file, span.start, span.end))
                    .copied()
                    .unwrap_or(binding.span);
                let storage = self
                    .unit
                    .typed_bindings
                    .iter()
                    .find(|candidate| candidate.span == identity)
                    .unwrap_or(binding);
                let carrier = !storage.destination_arms.is_empty()
                    || matches!(self.flow_binding_type(storage), ValueType::Union(_));
                let output = if carrier {
                    let arms = self.union_arms(storage);
                    let index = arms
                        .iter()
                        .position(|arm| *arm == binding.value_type)
                        .expect("select result type belongs to flow union");
                    format!("{}::Arm{index}({output})", union_type_name(storage))
                } else {
                    output
                };
                let name = self.binding_storage_name(storage);
                if rust_value_is_copy(&self.flow_binding_type(storage))
                    && !binding_store_value_is_read(self.package, span, span)
                {
                    self.line(&format!("let _ = {output};"));
                } else if self.active_function_bindings.contains_key(&storage.span) {
                    if self.binding_may_be_unassigned(storage) {
                        self.line(&format!("let _ = {name}.insert({output});"));
                    } else {
                        self.line(&format!("{name} = {output};"));
                    }
                } else {
                    let ty = self.binding_rust_type(storage, None, false);
                    let output = if self.binding_may_be_unassigned(storage) {
                        format!("Some({output})")
                    } else {
                        output
                    };
                    self.line(&format!("let {name}: {ty} = {output};"));
                }
            } else {
                self.line(&format!("let _ = {output};"));
            }
            self.block(case.body);
            self.indent -= 1;
            self.line("}");
        }
        self.line("_ => unreachable!(\"selected winner is within the case count\"),");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
    }

    fn throw_statement(&mut self, node: &SyntaxNode, value: Option<&SyntaxNode>) {
        if let Some(current_error) = &self.current_error
            && value.is_none()
        {
            let frame = self.error_site(node);
            let error = format!("{current_error}.clone().at({frame})");
            if self.try_completion {
                let exit = self.completion_error(&error);
                self.line(&format!("{exit};"));
            } else if self.propagate_errors {
                self.line(&format!("return Err({error});"));
            } else {
                self.line(&format!("__terrane_uncaught({error});"));
            }
            return;
        }
        let Some(error_node) = value else {
            return;
        };
        let origin = self.error_site(node);
        let rethrow = self.is_throwable_value(error_node);
        let mut error = if rethrow {
            let value_type = self
                .value_type(error_node)
                .expect("semantic rethrow has a throwable value");
            format!(
                "{}.at({origin})",
                self.expression_as(error_node, value_type)
            )
        } else {
            let kind = self.rust_thrown_error_kind(error_node);
            if kind.starts_with("Custom(") {
                let value = self.expression(error_node);
                let message = if self.wrapped_object_field(error_node, "message") {
                    "value.terrane_field_message()"
                } else {
                    "&value.message"
                };
                if matches!(
                    self.value_type(error_node),
                    Some(ValueType::Object(identity))
                        if identity.qualified() == "/core/testing::test-failure"
                ) || self.is_builtin(error_node, "/core/testing::test-failure")
                {
                    format!(
                        "{{ let value = {value}; let rendered = value.render(); let original = {message}; let (message, rendered) = if &rendered == original {{ (rendered, None) }} else {{ (original.clone(), Some(rendered)) }}; let details = value.details.clone().into_iter().collect(); TerraneError::raised_with_rendered_message(TerraneErrorKind::{kind}, message, rendered, {origin}).with_structured_details(details) }}"
                    )
                } else {
                    format!(
                        "{{ let value = {value}; let rendered = value.render(); let original = {message}; let (message, rendered) = if &rendered == original {{ (rendered, None) }} else {{ (original.clone(), Some(rendered)) }}; TerraneError::raised_with_rendered_message(TerraneErrorKind::{kind}, message, rendered, {origin}) }}"
                    )
                }
            } else {
                format!("TerraneError::raised(TerraneErrorKind::{kind}, {origin})")
            }
        };
        if !rethrow && let Some(current_error) = &self.current_error {
            error = format!("{error}.with_cause({current_error}.clone())");
        }
        if self.try_completion {
            let exit = self.completion_error(&error);
            self.line(&format!("{exit};"));
        } else if self.propagate_errors {
            self.line(&format!("return Err({error});"));
        } else {
            self.line(&format!("__terrane_uncaught({error});"));
        }
    }

    pub(super) fn contains_await(&self, node: &SyntaxNode) -> bool {
        crate::syntax::contains_await(node, self.unit.source.text())
    }

    fn completion_exit(&self, route: CompletionRoute, value: Option<&str>) -> String {
        let (open, value, close) = value.map_or(("", "", ""), |value| ("(", value, ")"));
        let variant = route.variant();
        if let Some(label) = &self.completion_label {
            label.routes.set(label.routes.get() | route as u8);
            let index = label.index;
            if label.split_routes {
                let route = route.label();
                let payload = if open.is_empty() {
                    String::new()
                } else {
                    format!(" {value}")
                };
                return format!("break '__terrane_pending_{route}_{index}{payload}");
            }
            format!(
                "break '__terrane_completion_{index} TerraneCompletion::{variant}{open}{value}{close}"
            )
        } else {
            format!("return TerraneCompletion::{variant}{open}{value}{close}")
        }
    }

    fn return_exit(&self, value: &str) -> String {
        if self.try_completion {
            self.completion_exit(CompletionRoute::Return, Some(value))
        } else if self.function_errors {
            format!("return Ok({value})")
        } else if self.propagate_errors {
            format!("return Ok(Some({value}))")
        } else {
            format!("return {value}")
        }
    }

    fn break_exit(&self) -> String {
        if self.try_completion && !self.in_loop {
            self.completion_exit(CompletionRoute::Break, None)
        } else if let Some(label) = &self.break_label {
            format!("break '{label}")
        } else {
            "break".to_owned()
        }
    }

    fn continue_exit(&self) -> String {
        if self.try_completion && !self.in_loop {
            self.completion_exit(CompletionRoute::Continue, None)
        } else if let Some(label) = &self.continue_label {
            format!("break '{label}")
        } else if let Some(label) = &self.break_label {
            format!("continue '{label}")
        } else {
            "continue".to_owned()
        }
    }

    pub(super) fn completion_error(&self, error: &str) -> String {
        if let Some(index) = self.catch_label {
            format!("break '__terrane_catch_{index} {error}")
        } else {
            self.completion_exit(CompletionRoute::Error, Some(error))
        }
    }

    fn catch_condition(&self, index: usize, descriptors: &[SyntaxNode]) -> Option<String> {
        if descriptors.is_empty()
            || descriptors
                .iter()
                .any(|descriptor| self.is_builtin(descriptor, "/core/errors::throwable"))
        {
            return None;
        }
        Some(
            descriptors
                .iter()
                .map(|descriptor| {
                    let symbol = self
                        .package
                        .resolve_name_at(self.unit, descriptor.span.start, self.text(descriptor))
                        .expect("semantic catch must have a resolved descriptor");
                    format!(
                        "__terrane_error_{index}.kind == TerraneErrorKind::{}",
                        self.rust_error_kind(&symbol.identity, &symbol.name)
                    )
                })
                .collect::<Vec<_>>()
                .join(" || "),
        )
    }

    fn catch_body(&mut self, index: usize, clause: &CheckedCatch<'_>) {
        if let Some(alias) = clause.alias {
            let binding = self
                .unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == alias.span);
            let name = binding.map_or_else(
                || rust_name(self.text(alias)),
                |binding| self.binding_storage_name(binding).to_owned(),
            );
            // Keep the handler's reassignable/function-owned binding independent:
            // replacement throws must still attach the original envelope as cause.
            let value = format!("__terrane_error_{index}.clone()");
            if binding
                .is_some_and(|binding| self.active_function_bindings.contains_key(&binding.span))
            {
                if binding.is_some_and(|binding| self.binding_may_be_unassigned(binding)) {
                    self.line(&format!("let _ = {name}.insert({value});"));
                } else {
                    self.line(&format!("{name} = {value};"));
                }
            } else {
                self.line(&format!("let {name} = {value};"));
            }
        }
        let outer_error = self
            .current_error
            .replace(format!("__terrane_error_{index}"));
        self.block(clause.body);
        self.current_error = outer_error;
    }

    fn try_needs_inline_borrows(&self, node: &SyntaxNode) -> bool {
        if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && let Some(target) = node.assignment_target()
            && let Some(value) = node
                .children
                .last()
                .map(crate::semantics::ungrouped_expression)
            && let Some(binding) = self.local_typed_binding(value)
            && self.is_reference_owner_span(binding.span)
            && let Some(actual) = self.value_type(value)
            && let Some(destination) = self
                .active_function_bindings
                .get(&node.span)
                .map(|binding| binding.value_type.clone())
                .or_else(|| self.value_type(target))
            && crate::semantics::destination_read_transfers(
                self.package,
                self.unit,
                value,
                binding,
                &actual,
                &destination,
                self.binding_may_be_unassigned(binding),
            )
        {
            return true;
        }
        let operand = match node.kind {
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction => return false,
            // A closure would take the field on entry even if the moving
            // branch is only reached on the loop's last iteration.
            SyntaxKind::MemberExpression if self.moves_member(node) => return true,
            // A closure ties a retargeted reference to its previous lifetime
            // and captures a writer alongside the owner's handler reads.
            SyntaxKind::Assignment | SyntaxKind::Argument => {
                let value = if node.kind == SyntaxKind::Assignment {
                    node.assignment_target()
                } else {
                    node.children
                        .last()
                        .map(crate::semantics::ungrouped_expression)
                };
                if let Some(value) = value
                    && value.kind == SyntaxKind::Name
                    && matches!(
                        self.unit.inferred_value_type(value),
                        Some(ValueType::Reference(_) | ValueType::MutableReference(_))
                    )
                {
                    return true;
                }
                None
            }
            SyntaxKind::UnaryExpression if self.unary_operator(node).as_deref() == Some("move") => {
                node.children.last()
            }
            // Isolating a discarded receiver moves its empty storage out
            // and restores it at reset. Do not capture it by value in a
            // completion closure when the caller still needs the receiver.
            SyntaxKind::CallExpression
                if self
                    .loan_writer(CheckedStmt::new(node, self.unit))
                    .is_some() =>
            {
                return true;
            }
            SyntaxKind::CallExpression => node.children.first().and_then(|callee| {
                (callee.kind == SyntaxKind::MemberExpression)
                    .then(|| callee.children.first())
                    .flatten()
            }),
            _ => None,
        };
        if let Some(mut operand) = operand {
            while operand.kind == SyntaxKind::GroupExpression
                && let [inner] = operand.children.as_slice()
            {
                operand = inner;
            }
            if operand.kind == SyntaxKind::Name
                && let Some(owner) = self.local_binding_identity(operand)
                && self.is_reference_owner_span(owner)
                && self.initializer_consumes_binding(node, owner)
            {
                return true;
            }
        }
        node.children
            .iter()
            .any(|child| self.try_needs_inline_borrows(child))
    }

    fn loop_needs_completion_label(&self, node: &SyntaxNode) -> bool {
        match node.kind {
            SyntaxKind::FunctionDeclaration
            | SyntaxKind::AnonymousFunction
            | SyntaxKind::WhileStatement
            | SyntaxKind::ForStatement => false,
            SyntaxKind::TryStatement => !self.contains_await(node) && self.needs_inline_try(node),
            _ => node
                .children
                .iter()
                .any(|child| self.loop_needs_completion_label(child)),
        }
    }

    fn needs_inline_try(&self, node: &SyntaxNode) -> bool {
        (self.try_completion && self.completion_label.is_some())
            || self.unit.inline_completion_regions.contains(&node.span)
            || self.try_needs_inline_borrows(node)
    }

    // A local whose whole storage lifetime is inside the protected region
    // cannot distinguish the continuation edges, even if it is moved there.
    fn inline_storage_confined(&self, binding: crate::Span, region: crate::Span) -> bool {
        if binding.start < region.start || binding.end > region.end {
            return false;
        }
        let extents = self.indexes.inline_storage_extents.get_or_init(|| {
            let mut extents = std::collections::HashMap::new();
            for (&(file, start, end), &binding) in &self.unit.flow_binding_ids {
                let extent = extents.entry(binding).or_insert(binding);
                debug_assert_eq!(extent.file, file);
                extent.start = extent.start.min(start);
                extent.end = extent.end.max(end);
            }
            for (&(file, start, end), drops) in &self.unit.callable_drops_after {
                for &binding in drops {
                    let extent = extents.entry(binding).or_insert(binding);
                    debug_assert_eq!(extent.file, file);
                    extent.start = extent.start.min(start);
                    extent.end = extent.end.max(end);
                }
            }
            extents
        });
        extents
            .get(&binding)
            .is_some_and(|span| region.start <= span.start && span.end <= region.end)
    }

    fn inline_route_facts(&self) -> &InlineRoutes {
        self.indexes
            .inline_routes
            .get_or_init(|| InlineRoutes::new(self))
    }

    fn preserves_inline_storage(&self, node: &SyntaxNode, region: crate::Span) -> bool {
        let key = (node.span.file, node.span.start, node.span.end);
        if self
            .unit
            .callable_drops_after
            .get(&key)
            .is_some_and(|drops| {
                drops
                    .iter()
                    .any(|&binding| !self.inline_storage_confined(binding, region))
            })
        {
            return false;
        }
        match node.kind {
            SyntaxKind::FunctionDeclaration => return true,
            // Opaque effects or hoisted bindings without ordinary assignment nodes.
            SyntaxKind::AnonymousFunction
            | SyntaxKind::RustBlock
            | SyntaxKind::UnsafeRustBlock
            | SyntaxKind::ForTarget
            | SyntaxKind::MatchStatement
            | SyntaxKind::SelectStatement => return false,
            // A pending return can itself carry a Rust loan across the finalizer.
            SyntaxKind::ReturnStatement
                if !node.children.is_empty()
                    && self
                        .return_type
                        .as_ref()
                        .is_some_and(|ty| !matches!(ty, ValueType::Scalar(_))) =>
            {
                return false;
            }
            SyntaxKind::Binding | SyntaxKind::Assignment => {
                return self.inline_write_preserves_storage(node, region);
            }
            SyntaxKind::Name => {
                return !matches!(self.text(node), "this" | "self")
                    && self.local_typed_binding(node).is_none_or(|binding| {
                        rust_value_is_copy(&self.flow_binding_type(binding))
                            && !self.reference_backed(binding)
                            || self.inline_storage_confined(binding.span, region)
                    });
            }
            SyntaxKind::MemberExpression => {
                if let [receiver, member] = node.children.as_slice()
                    && self.text(member) == "length"
                    && crate::semantics::ungrouped_expression(receiver).kind == SyntaxKind::Name
                    && self
                        .receiver_value_type(receiver)
                        .as_ref()
                        .is_some_and(Self::length_yields_int)
                    && !matches!(
                        self.value_type(node),
                        Some(ValueType::Function(..) | ValueType::AsyncFunction(..))
                    )
                {
                    // This builtin only observes a named collection, and its
                    // owned result cannot carry out a borrow of the receiver.
                    return true;
                }
            }
            SyntaxKind::CallExpression => {
                if let [callee, args] = node.children.as_slice()
                    && self.is_builtin(callee, "/core/output::print")
                {
                    // Direct scalar display observes the place, even for
                    // non-Copy string/adaptive-int storage. Still inspect
                    // compound operands, which can contain consuming calls.
                    return args.children.iter().all(|argument| {
                        let value = crate::semantics::ungrouped_expression(
                            argument.children.last().unwrap_or(argument),
                        );
                        value.kind == SyntaxKind::Name
                            && !matches!(self.text(value), "this" | "self")
                            && matches!(self.value_type(value), Some(ValueType::Scalar(_)))
                            || self.preserves_inline_storage(value, region)
                    });
                }
            }
            _ => {}
        }
        node.children
            .iter()
            .all(|child| self.preserves_inline_storage(child, region))
    }

    fn inline_write_preserves_storage(&self, node: &SyntaxNode, region: crate::Span) -> bool {
        let key = (node.span.file, node.span.start, node.span.end);
        if let Some(target) = node.assignment_target() {
            if target.kind != SyntaxKind::Name {
                return false;
            }
            let identity = self
                .unit
                .flow_binding_ids
                .get(&key)
                .copied()
                .unwrap_or(node.span);
            let binding = self
                .active_function_bindings
                .get(&identity)
                .copied()
                .or_else(|| self.local_typed_binding(target));
            let target_key = (target.span.file, target.span.start, target.span.end);
            if let Some(binding) = binding
                && !self.inline_storage_confined(binding.span, region)
            {
                let facts = self.inline_route_facts();
                let initialized =
                    binding.span.end <= region.start && facts.initialized.contains(&binding.span);
                if initialized && facts.stable_reference_stores.contains(&node.span) {
                    return true;
                }
                if !(rust_value_is_copy(&self.flow_binding_type(binding))
                    && (self.binding_may_be_unassigned(binding)
                        || initialized
                        || self.unit.flow_availability.get(&target_key)
                            == Some(&crate::semantics::FlowAvailability::DefinitelyAssigned)))
                {
                    return false;
                }
                // The write to the initialized slot preserves its Rust
                // initialization; the operands can still move storage.
                return node
                    .children
                    .iter()
                    .filter(|child| child.span != target.span)
                    .all(|child| self.preserves_inline_storage(child, region));
            }
        }
        node.children
            .iter()
            .all(|child| self.preserves_inline_storage(child, region))
    }

    // Only join exits when the protected code cannot leave different Rust
    // initialization, move or loan states for a continuation. Do not inspect
    // the finalizer here: it executes after the join and can change that state.
    fn inline_routes_can_join(&self, attempt: CheckedTry<'_>) -> bool {
        let body = attempt.body.syntax();
        let mut region = body.span;
        if let Some(last) = attempt.catches().last() {
            region.end = last.body.syntax().span.end;
        }
        self.preserves_inline_storage(body, region)
            && attempt.catches().all(|catch| {
                catch
                    .alias
                    .is_none_or(|alias| self.inline_storage_confined(alias.span, region))
                    && self.preserves_inline_storage(catch.body.syntax(), region)
            })
    }

    fn inline_try(&mut self, attempt: CheckedTry<'_>, index: usize, result: &str) {
        let catches = attempt.catches().next().is_some();
        let body_normal = attempt.body.may_fall_through();
        let normal = body_normal || attempt.catches().any(|catch| catch.body.may_fall_through());
        let finally_falls_through = attempt.finally.is_none_or(CheckedBlock::may_fall_through);
        let split_routes = finally_falls_through && !self.inline_routes_can_join(attempt);
        self.line("#[allow(unused_labels, unreachable_code)]");
        self.line(&format!("'__terrane_after_{index}: {{"));
        self.indent += 1;
        if split_routes {
            // Keep separate Rust edges for a move followed by return, a
            // thrown error that reaches a handler, and loop exits. A tag
            // alone cannot prove which values survive each of these edges.
            for route in CompletionRoute::INSIDE_OUT.into_iter().rev() {
                let label = route.label();
                let binding = match route {
                    CompletionRoute::Return => format!("let __terrane_pending_value: {result} = "),
                    CompletionRoute::Error => {
                        "let __terrane_pending_error: TerraneError = ".to_owned()
                    }
                    CompletionRoute::Break | CompletionRoute::Continue => String::new(),
                };
                self.line(&format!("{binding}'__terrane_pending_{label}_{index}: {{"));
                self.indent += 1;
            }
        } else {
            self.line(&format!(
                "let __terrane_completion_{index}: TerraneCompletion<{result}> = '__terrane_completion_{index}: {{"
            ));
            self.indent += 1;
        }
        if catches {
            self.line(&format!("'__terrane_normal_{index}: {{"));
            self.indent += 1;
            self.line(&format!(
                "let __terrane_error_{index}: TerraneError = '__terrane_catch_{index}: {{"
            ));
            self.indent += 1;
        }
        let outer_loop = std::mem::replace(&mut self.in_loop, false);
        let outer_break = self.break_label.take();
        let outer_continue = self.continue_label.take();
        let outer_completion = std::mem::replace(&mut self.try_completion, true);
        let outer_propagation = std::mem::replace(&mut self.propagate_errors, true);
        let outer_function_errors = std::mem::replace(&mut self.function_errors, false);
        let outer_label = self.completion_label.replace(InlineCompletion {
            index,
            split_routes,
            routes: std::cell::Cell::new(0),
        });
        let outer_catch = std::mem::replace(&mut self.catch_label, catches.then_some(index));
        self.inline_try_body(attempt, index, catches, body_normal);
        self.in_loop = outer_loop;
        self.break_label = outer_break;
        self.continue_label = outer_continue;
        self.try_completion = outer_completion;
        self.propagate_errors = outer_propagation;
        self.function_errors = outer_function_errors;
        let routes = std::mem::replace(&mut self.completion_label, outer_label)
            .expect("inline try owns the current completion")
            .routes
            .get();
        self.catch_label = outer_catch;
        if split_routes {
            let outer_cleanup = self.duplicated_cleanup;
            self.duplicated_cleanup |= routes.count_ones() + u32::from(normal) > 1;
            if normal {
                if let Some(finally) = attempt.finally {
                    self.block(finally);
                }
                self.line(&format!("break '__terrane_after_{index};"));
            }
            for route in CompletionRoute::INSIDE_OUT {
                self.indent -= 1;
                self.line("};");
                if routes & route as u8 != 0 {
                    if let Some(finally) = attempt.finally {
                        self.block(finally);
                    }
                    let exit = self.dispatch_inline_route(route);
                    self.line(&format!("{exit};"));
                }
            }
            self.duplicated_cleanup = outer_cleanup;
        } else {
            if normal {
                self.line("TerraneCompletion::Normal");
            }
            self.indent -= 1;
            self.line("};");
            if normal || routes != 0 {
                if let Some(finally) = attempt.finally {
                    self.block(finally);
                }
                if finally_falls_through {
                    self.dispatch_inline_completion(index, routes, normal);
                }
            }
        }
        self.indent -= 1;
        self.line("}");
    }

    fn inline_try_body(
        &mut self,
        attempt: CheckedTry<'_>,
        index: usize,
        catches: bool,
        body_normal: bool,
    ) {
        self.block(attempt.body);
        self.catch_label = None;
        if !catches {
            return;
        }
        if body_normal {
            self.line(&format!("break '__terrane_normal_{index};"));
        }
        self.indent -= 1;
        self.line("};");
        let mut exhaustive = false;
        for clause in attempt.catches() {
            let condition = self.catch_condition(index, clause.descriptors);
            if let Some(condition) = condition {
                self.line(&format!("if {condition} {{"));
            } else {
                self.line("{");
                exhaustive = true;
            }
            self.indent += 1;
            let falls_through = clause.body.may_fall_through();
            self.catch_body(index, &clause);
            if falls_through {
                self.line(&format!("break '__terrane_normal_{index};"));
            }
            self.indent -= 1;
            self.line("}");
            if exhaustive {
                break;
            }
        }
        if !exhaustive {
            let exit = self.completion_error(&format!("__terrane_error_{index}"));
            self.line(&format!("{exit};"));
        }
        self.indent -= 1;
        self.line("}");
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the emitted try/catch/finally control flow is clearer as one auditable state machine"
    )]
    fn try_statement(&mut self, node: &SyntaxNode, attempt: CheckedTry<'_>) {
        let block = attempt.body;
        let asynchronous = attempt.asynchronous();
        let has_finally = attempt.finally.is_some();
        let cancellation_aware = asynchronous && has_finally;
        let closure_start = if asynchronous { "async {" } else { "(|| {" };
        let closure_end = if asynchronous { "}.await;" } else { "})();" };
        let index = self.try_counter;
        self.try_counter += 1;
        let result = self.return_type.clone().map_or_else(
            || "()".to_owned(),
            |value_type| rust_value_type(self.package, value_type),
        );
        if !asynchronous && self.needs_inline_try(node) {
            let referenced = self.fresh_lists_referenced_by(node);
            self.invalidate_fresh_lists(&referenced);
            self.inline_try(attempt, index, &result);
            return;
        }
        // A nested closure owns its own returns. Capturing an outer block
        // label would be illegal (and would skip the nested finalizer).
        let outer_label = self.completion_label.take();
        let outer_catch = self.catch_label.take();
        let mutable = if has_finally { "mut " } else { "" };
        if cancellation_aware {
            self.line(&format!(
                "let mut __terrane_finally_guard_{index} = __terrane_finally_guard();"
            ));
            self.line(&format!(
                "let __terrane_maybe_completion_{index}: Option<TerraneCompletion<{result}>> = __terrane_cancel_operation(&__terrane_finally_guard_{index}, async {{"
            ));
        } else {
            self.line(&format!(
                "let {mutable}__terrane_completion_{index}: TerraneCompletion<{result}> = {closure_start}"
            ));
        }
        self.indent += 1;
        self.line(&format!(
            "let __terrane_try_{index}: TerraneCompletion<{result}> = {closure_start}"
        ));
        self.indent += 1;
        let outer_loop = std::mem::replace(&mut self.in_loop, false);
        let outer_break = self.break_label.take();
        let outer_continue = self.continue_label.take();
        let outer_completion = std::mem::replace(&mut self.try_completion, true);
        let outer_propagation = std::mem::replace(&mut self.propagate_errors, true);
        let outer_function_errors = std::mem::replace(&mut self.function_errors, false);
        self.block(block);
        if block.may_fall_through() {
            self.line("TerraneCompletion::Normal");
        }
        self.function_errors = outer_function_errors;
        self.propagate_errors = outer_propagation;
        self.indent -= 1;
        self.line(closure_end);
        self.line(&format!("match __terrane_try_{index} {{"));
        self.indent += 1;
        self.line("TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),");
        self.line("TerraneCompletion::Break => return TerraneCompletion::Break,");
        self.line("TerraneCompletion::Continue => return TerraneCompletion::Continue,");
        self.line("TerraneCompletion::Normal => {}");
        self.line(&format!(
            "TerraneCompletion::Error(__terrane_error_{index}) => {{"
        ));
        self.indent += 1;
        self.line(&format!("let mut __terrane_handled_{index} = false;"));
        for clause in attempt.catches() {
            let condition = match self.catch_condition(index, clause.descriptors) {
                None => format!("!__terrane_handled_{index}"),
                Some(comparisons) if clause.descriptors.len() == 1 => {
                    format!("!__terrane_handled_{index} && {comparisons}")
                }
                Some(comparisons) => {
                    format!("!__terrane_handled_{index} && ({comparisons})")
                }
            };
            self.line(&format!("if {condition} {{"));
            self.indent += 1;
            self.line(&format!("__terrane_handled_{index} = true;"));
            self.catch_body(index, &clause);
            self.indent -= 1;
            self.line("}");
        }
        self.try_completion = outer_completion;
        self.in_loop = outer_loop;
        self.break_label = outer_break;
        self.continue_label = outer_continue;
        self.line(&format!("if !__terrane_handled_{index} {{"));
        self.indent += 1;
        self.line(&format!(
            "return TerraneCompletion::Error(__terrane_error_{index});"
        ));
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.line("TerraneCompletion::Normal");
        self.indent -= 1;
        if cancellation_aware {
            self.line("}).await;");
            self.line(&format!(
                "let __terrane_cancelled_{index} = __terrane_maybe_completion_{index}.is_none();"
            ));
            self.line(&format!(
                "let mut __terrane_completion_{index} = __terrane_maybe_completion_{index}.unwrap_or(TerraneCompletion::Normal);"
            ));
        } else {
            self.line(closure_end);
        }
        if let Some(finally) = attempt.finally {
            let (finally_start, finally_end) = if finally.contains_await() {
                ("async {", "}.await;")
            } else {
                ("(|| {", "})();")
            };
            self.line(&format!(
                "let __terrane_finally_{index}: TerraneCompletion<{result}> = {finally_start}"
            ));
            self.indent += 1;
            let outer_loop = std::mem::replace(&mut self.in_loop, false);
            let outer_break = self.break_label.take();
            let outer_continue = self.continue_label.take();
            let outer_completion = std::mem::replace(&mut self.try_completion, true);
            let outer_propagation = std::mem::replace(&mut self.propagate_errors, true);
            let outer_function_errors = std::mem::replace(&mut self.function_errors, false);
            self.block(finally);
            if finally.may_fall_through() {
                self.line("TerraneCompletion::Normal");
            }
            self.in_loop = outer_loop;
            self.break_label = outer_break;
            self.continue_label = outer_continue;
            self.function_errors = outer_function_errors;
            self.propagate_errors = outer_propagation;
            self.try_completion = outer_completion;
            self.indent -= 1;
            self.line(finally_end);
            self.line(&format!("match __terrane_finally_{index} {{"));
            self.indent += 1;
            self.line("TerraneCompletion::Normal => {}");
            self.line(&format!(
                "replacement => __terrane_completion_{index} = replacement,"
            ));
            self.indent -= 1;
            self.line("}");
        }
        if cancellation_aware {
            self.line(&format!(
                "if __terrane_cancelled_{index} && matches!(&__terrane_completion_{index}, TerraneCompletion::Normal) {{ __terrane_finish_cancelled_finally(__terrane_finally_guard_{index}).await; }}"
            ));
            self.line(&format!("__terrane_finally_guard_{index}.finish();"));
        }
        self.completion_label = outer_label;
        self.catch_label = outer_catch;
        self.dispatch_completion(attempt, index, attempt.may_fall_through());
    }

    fn dispatch_inline_route(&self, route: CompletionRoute) -> String {
        match route {
            CompletionRoute::Return => self.return_exit("__terrane_pending_value"),
            CompletionRoute::Error if self.try_completion => {
                self.completion_error("__terrane_pending_error")
            }
            CompletionRoute::Error if self.function_errors || self.propagate_errors => {
                "return Err(__terrane_pending_error)".to_owned()
            }
            CompletionRoute::Error => "__terrane_uncaught(__terrane_pending_error)".to_owned(),
            CompletionRoute::Break => self.break_exit(),
            CompletionRoute::Continue => self.continue_exit(),
        }
    }

    fn dispatch_inline_completion(&mut self, index: usize, routes: u8, normal: bool) {
        self.line(&format!("match __terrane_completion_{index} {{"));
        self.indent += 1;
        if normal {
            self.line("TerraneCompletion::Normal => {},");
        }
        for route in CompletionRoute::INSIDE_OUT {
            if routes & route as u8 == 0 {
                continue;
            }
            let exit = self.dispatch_inline_route(route);
            let payload = route.payload();
            let variant = route.variant();
            self.line(&format!("TerraneCompletion::{variant}{payload} => {exit},"));
        }
        self.line("_ => __terrane_generated_defect(\"unexpected inline try completion\"),");
        self.indent -= 1;
        self.line("}");
    }

    fn dispatch_completion(&mut self, attempt: CheckedTry<'_>, index: usize, normal: bool) {
        self.line(&format!("match __terrane_completion_{index} {{"));
        self.indent += 1;
        if normal {
            self.line("TerraneCompletion::Normal => {}");
        } else {
            self.line("TerraneCompletion::Normal => __terrane_generated_defect(\"non-fallthrough try completed normally\"),");
        }
        if self.try_completion {
            let returned = self.return_exit("value");
            let thrown = self.completion_error("error");
            self.line(&format!("TerraneCompletion::Return(value) => {returned},"));
            self.line(&format!("TerraneCompletion::Error(error) => {thrown},"));
        } else if self.function_errors {
            self.line("TerraneCompletion::Return(value) => return Ok(value),");
            self.line("TerraneCompletion::Error(error) => return Err(error),");
        } else if self.propagate_errors {
            self.line("TerraneCompletion::Return(value) => return Ok(Some(value)),");
            self.line("TerraneCompletion::Error(error) => return Err(error),");
        } else {
            self.line("TerraneCompletion::Return(value) => return value,");
            self.line("TerraneCompletion::Error(error) => __terrane_uncaught(error),");
        }
        if self.in_loop || self.try_completion {
            let broken = self.break_exit();
            self.line(&format!("TerraneCompletion::Break => {broken},"));
            if attempt.may_continue() {
                let continued = self.continue_exit();
                self.line(&format!("TerraneCompletion::Continue => {continued},"));
            } else {
                self.line("TerraneCompletion::Continue => __terrane_generated_defect(\"non-continuing try produced continue\"),");
            }
        } else {
            self.line("TerraneCompletion::Break | TerraneCompletion::Continue => __terrane_generated_defect(\"loop control escaped a non-loop try\"),");
        }
        self.indent -= 1;
        self.line("}");
    }

    pub(super) fn local_binding_closure_writes(&self) -> ClosureWrites {
        if self.closure_depth == 0 {
            ClosureWrites::Exclude
        } else {
            ClosureWrites::Include
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "binding lowering keeps typed storage, ownership, discard, and initialization in one path"
    )]
    fn binding(&mut self, checked: CheckedBinding<'_>) {
        let CheckedBinding {
            syntax: node,
            name: name_node,
            initializer,
            ..
        } = checked;
        let source_name = self.text(name_node);
        let binding = self
            .binding_storage()
            .binding(node.span)
            .or_else(|| self.binding_storage().binding(name_node.span));
        let canonical_span = self
            .unit
            .flow_binding_ids
            .get(&(node.span.file, node.span.start, node.span.end))
            .copied();
        let storage_binding = canonical_span
            .and_then(|span| self.binding_storage().binding(span))
            .or(binding);
        let discard = source_name == "_";
        let name = if discard {
            "_".to_owned()
        } else {
            storage_binding.map_or_else(
                || rust_name(source_name),
                |binding| self.binding_storage_name(binding).to_owned(),
            )
        };
        let reference_backed =
            storage_binding.is_some_and(|binding| self.reference_backed(binding));
        let storage_type =
            storage_binding.and_then(|binding| self.binding_scalar_storage_type(binding));
        if initializer.is_some_and(|initializer| initializer.kind == SyntaxKind::AnonymousFunction)
            && binding.is_some_and(|binding| {
                matches!(
                    &binding.value_type,
                    ValueType::Function(_, result, _)
                        if matches!(
                            result.value_type_ref(),
                            ValueType::InvocationScopedNative { .. }
                        )
                )
            })
        {
            return;
        }
        let ty = binding
            .filter(|binding| !matches!(binding.value_type, ValueType::Task(_, _)))
            .filter(|binding| {
                // Preserve the defining callable's inferred native borrowing ABI.
                // The surface callable type's `ref` does not encode `&mut`.
                !matches!(
                    binding.value_type,
                    ValueType::Function(..) | ValueType::AsyncFunction(..)
                ) || initializer
                    .and_then(|value| {
                        crate::semantics::callback_contract(self.package, self.unit, value)
                    })
                    .is_none_or(|alias| {
                        self.package
                            .units
                            .iter()
                            .flat_map(|unit| &unit.functions)
                            .find(|contract| contract.span == alias.span)
                            .is_none_or(|contract| {
                                !contract.parameters.iter().any(
                                    crate::ParameterContract::requires_mutable_native_reference,
                                )
                            })
                    })
            })
            .filter(|_| {
                initializer.is_none_or(|initializer| {
                    !self.anonymous_function_captures_borrowed_reference(initializer)
                })
            })
            .map(|_| {
                self.binding_rust_type(
                    storage_binding.expect("binding storage"),
                    storage_type,
                    reference_backed,
                )
            });
        assert!(
            initializer.is_some() || !self.text(node).contains('='),
            "analyzed initialized value binding must have a selected initializer"
        );
        let closure_writes = self.local_binding_closure_writes();
        let completion_slot = storage_binding
            .is_some_and(|binding| self.unit.completion_capture_slots.contains(&binding.span));
        let mutable = completion_slot
            || !reference_backed
                && binding.is_some_and(|binding| {
                    binding_requires_mutable_storage(
                        self.package,
                        self.binding_storage(),
                        node.span,
                        initializer.is_some(),
                        closure_writes,
                    ) && !matches!(
                        binding.value_type,
                        ValueType::Reference(_) | ValueType::SharedReference(_)
                    )
                });
        let deferred = storage_binding
            .is_some_and(|binding| self.active_function_bindings.contains_key(&binding.span));
        let mut release_previous = None;
        if let Some(previous_identity) = self.unit.flow_replacements.get(&node.span).copied()
            && storage_binding.is_none_or(|binding| binding.span != previous_identity)
            && let Some(previous) = self
                .unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == previous_identity)
            && !rust_value_is_copy(&self.flow_binding_type(previous))
            && self
                .binding_scalar_storage_type(previous)
                .is_none_or(|scalar| !rust_value_is_copy(&ValueType::Scalar(scalar)))
            && !self.binding_transferred_to_callable(
                &self.unit.tree.root,
                previous_identity,
                node.span.end,
            )
            && initializer.is_none_or(|initializer| {
                !self.initializer_consumes_binding(initializer, previous_identity)
            })
        {
            let previous_name = self.binding_storage_name(previous);
            release_previous = Some(if self.binding_may_be_unassigned(previous) {
                format!("drop({previous_name}.take());")
            } else {
                format!("drop({previous_name});")
            });
        }
        let mut value = initializer.map(|initializer| {
            let value = if let Some(binding) = storage_binding
                && (!binding.destination_arms.is_empty()
                    || matches!(self.flow_binding_type(binding), ValueType::Union(_)))
            {
                self.union_value(binding, initializer)
            } else if let Some(storage_type) = storage_type {
                self.expression_as(initializer, ValueType::Scalar(storage_type))
            } else if let Some(binding) = binding {
                let expected = self.binding_write_type(binding, storage_binding.unwrap_or(binding));
                self.expression_as(initializer, expected)
            } else {
                self.expression(initializer)
            };
            let value = Self::unwrapped_expression(value);
            let value = if let Some(binding) =
                storage_binding.filter(|binding| self.task_binding_is_heterogeneous(binding))
            {
                self.erase_task_write(binding, &value, initializer)
            } else {
                value
            };
            let value = if reference_backed {
                format!("std::sync::Arc::new(TerraneSharedCell::new({value}))")
            } else {
                value
            };
            if !deferred
                && storage_binding.is_some_and(|binding| self.binding_may_be_unassigned(binding))
            {
                format!("Some({value})")
            } else {
                value
            }
        });
        let consumes_destination = initializer.is_some_and(|initializer| {
            storage_binding
                .is_some_and(|binding| self.initializer_consumes_binding(initializer, binding.span))
        });
        if (release_previous.is_some() || consumes_destination)
            && let Some(initialized) = &value
        {
            let temporary = "__terrane_replacement".to_owned();
            self.line(&format!("let {temporary} = {initialized};"));
            value = Some(temporary);
        }
        if let Some(release) = release_previous {
            self.line(&release);
        }
        if deferred && initializer.is_none() {
            return;
        }
        let uncertain = !discard
            && deferred
            && storage_binding.is_some_and(|binding| self.binding_may_be_unassigned(binding));
        self.line_start();
        if discard {
            self.output.push_str("{ let _");
            if let Some(ty) = ty {
                write!(self.output, ": {ty}").unwrap();
            }
        } else if deferred {
            if uncertain {
                write!(self.output, "let _ = {name}.insert").unwrap();
            } else {
                write!(self.output, "{name}").unwrap();
            }
        } else {
            self.output.push_str("let ");
            if mutable {
                self.output.push_str("mut ");
            }
            write!(self.output, "{name}").unwrap();
            if let Some(ty) = ty {
                write!(self.output, ": {ty}").unwrap();
            }
        }
        if let Some(value) = value {
            if uncertain {
                write!(self.output, "({value})").unwrap();
            } else {
                write!(self.output, " = {value}").unwrap();
            }
        }
        if discard {
            self.output.push_str("; }\n");
        } else {
            self.output.push_str(";\n");
        }
        if !discard
            && initializer.is_some()
            && !self
                .emitted_store_is_read(binding.map_or(node.span, |binding| binding.span), node.span)
        {
            let borrow = if mutable && !deferred { "&mut " } else { "&" };
            self.line(&format!("let _ = {borrow}{name};"));
        }
        if binding.is_some_and(|binding| matches!(binding.value_type, ValueType::List(_)))
            && initializer.is_some_and(|initializer| self.text(initializer).trim() == "list")
        {
            self.fresh_empty_lists.push(node.span);
        }
    }

    pub(super) fn binding_rust_type(
        &self,
        binding: &TypedBinding,
        storage_type: Option<ScalarType>,
        reference_backed: bool,
    ) -> String {
        let flow_type = self.flow_binding_type(binding);
        let value_type = if let ValueType::Reference(item) = &flow_type
            && self
                .unit
                .reference_provenance
                .get(&(binding.span.start, binding.span.end))
                .is_some_and(|provenance| {
                    self.reference_owner_uses_shared_storage(provenance.owner)
                }) {
            format!(
                "std::sync::Weak<TerraneSharedCell<{}>>",
                rust_element_type(self.package, item.clone())
            )
        } else if let ValueType::Reference(item) = &flow_type
            && binding.mutable
            && item.value_type_ref().is_mutable_native_reference_target()
        {
            format!("&mut {}", rust_element_type(self.package, item.clone()))
        } else if !binding.destination_arms.is_empty() || matches!(flow_type, ValueType::Union(_)) {
            self.union_storage_type(binding, &flow_type)
        } else if let Some(storage_type) = storage_type {
            rust_type(storage_type).to_owned()
        } else {
            rust_value_type(self.package, flow_type)
        };
        if reference_backed {
            format!("std::sync::Arc<TerraneSharedCell<{value_type}>>")
        } else {
            value_type
        }
    }

    fn anonymous_function_captures_borrowed_reference(&self, node: &SyntaxNode) -> bool {
        if node.kind != SyntaxKind::AnonymousFunction {
            return false;
        }
        let Some(contract) = self.unit.function_contract_at(node) else {
            return false;
        };
        contract.captures.iter().any(|capture| {
            self.unit
                .typed_bindings
                .iter()
                .rev()
                .find(|binding| {
                    binding.name == *capture
                        && binding.is_visible_at(self.source.id(), node.span.start)
                })
                .is_some_and(|binding| {
                    matches!(binding.value_type, ValueType::Reference(_))
                        && self
                            .unit
                            .reference_provenance
                            .get(&(binding.span.start, binding.span.end))
                            .is_some_and(|provenance| {
                                !self.reference_owner_uses_shared_storage(provenance.owner)
                            })
                })
        })
    }

    fn postfix(&mut self, node: &SyntaxNode, value: &SyntaxNode, addition: bool) {
        let value_type = self.value_type(value);
        if let Some(storage) = self.global_storage(value) {
            self.line("{");
            self.indent += 1;
            self.line(&format!(
                "let mut value = {storage}.lock().expect(\"program-global lock poisoned\");"
            ));
            let failure = self.uninitialized_binding_failure(value);
            let current = format!("value.clone().unwrap_or_else(|| {failure})");
            let updated = self.postfix_updated_value(&current, value_type, addition, node);
            self.line(&format!("*value = Some({updated});"));
            self.indent -= 1;
            self.line("}");
            return;
        }
        let current = self.expression(value);
        let updated = self.postfix_updated_value(&current, value_type, addition, node);
        let previous_assignment_target = self.assignment_target;
        self.assignment_target = true;
        let target = self.expression(value);
        self.assignment_target = previous_assignment_target;
        if self
            .local_typed_binding(value)
            .is_some_and(|binding| self.binding_may_be_unassigned(binding))
        {
            self.line(&format!("let _ = {target}.insert({updated});"));
        } else {
            self.line(&format!("{target} = {updated};"));
        }
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "the optional recursive value type is matched as a complete lowering decision"
    )]
    pub(super) fn postfix_updated_value(
        &self,
        value: &str,
        value_type: Option<ValueType>,
        addition: bool,
        node: &SyntaxNode,
    ) -> String {
        if value_type == Some(ValueType::Scalar(ScalarType::Int)) {
            let operator = if addition { "+" } else { "-" };
            return format!("{value}.clone() {operator} terrane_int_support::Int::from(1_i128)");
        }
        if matches!(value_type, Some(ValueType::Scalar(ty)) if ty.is_integer()) {
            if addition
                && node
                    .children
                    .first()
                    .is_some_and(|target| self.binding_has_bounded_integer_range(target))
            {
                return format!("{value} + 1");
            }
            let helper = if addition {
                "fixed_addition"
            } else {
                "fixed_subtraction"
            };
            return self.fallible(format!("terrane_int_support::{helper}({value}, 1)"), node);
        }
        unreachable!("semantic analysis validated postfix integer target");
    }

    fn switch_statement(&mut self, span: crate::Span, switch: CheckedSwitch<'_>) {
        let selector = switch.selector;
        let name = format!("__terrane_switch_value_{}", span.start);
        let mut storage_type = selector.and_then(|selector| self.value_type(selector));
        if let Some(selector) = selector {
            if storage_type == Some(ValueType::Scalar(ScalarType::Int))
                && (self.small_int_binding(selector).is_some()
                    || matches!(
                        contextual_constant(self.source, selector, ScalarType::Int64),
                        Some(Ok(_))
                    ))
                && switch
                    .cases()
                    .filter_map(|case| case.tests)
                    .flatten()
                    .all(|candidate| {
                        self.small_int_binding(candidate).is_some()
                            || matches!(
                                contextual_constant(self.source, candidate, ScalarType::Int64),
                                Some(Ok(_))
                            )
                    })
            {
                storage_type = Some(ValueType::Scalar(ScalarType::Int64));
            }
            let value = match storage_type {
                Some(ValueType::Scalar(scalar)) if scalar.is_integer() || is_numeric(scalar) => {
                    self.expression_as(selector, ValueType::Scalar(scalar))
                }
                _ => self.receiver_guard_expression(selector),
            };
            self.line(&format!("let {name} = &({value});"));
        }
        let mut conditional = false;
        for case in switch.cases() {
            if let Some(tests) = case.tests {
                let condition = if let Some(selector) = selector {
                    tests
                        .iter()
                        .map(|candidate| {
                            self.switch_comparison(
                                selector,
                                candidate,
                                &name,
                                storage_type.as_ref(),
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" || ")
                } else {
                    self.control_condition(&tests[0])
                };
                let keyword = if conditional { "else if" } else { "if" };
                self.line(&format!("{keyword} {condition} {{"));
                conditional = true;
            } else if conditional {
                self.line("else {");
            } else {
                self.block(case.body);
                continue;
            }
            self.indent += 1;
            self.block(case.body);
            self.indent -= 1;
            self.line("}");
        }
    }

    fn switch_comparison(
        &mut self,
        selector: &SyntaxNode,
        candidate: &SyntaxNode,
        name: &str,
        storage_type: Option<&ValueType>,
    ) -> String {
        if storage_type == Some(&ValueType::Scalar(ScalarType::String)) {
            if let Some((setup, right)) = self.throwable_text_parts(candidate, false) {
                return format!("{{ {setup}{name}.as_str() == {right} }}");
            }
            let right = self.string_comparison_operand(candidate);
            return format!("{name}.as_str() == {right}");
        }
        if matches!(storage_type, Some(ValueType::Optional(_)))
            && self.value_type(candidate) == Some(ValueType::Scalar(ScalarType::None))
        {
            let right = self.receiver_guard_expression(candidate);
            return format!("{{ let _ = {right}; {name}.is_none() }}");
        }
        if storage_type == Some(&ValueType::Scalar(ScalarType::None))
            && matches!(self.value_type(candidate), Some(ValueType::Optional(_)))
        {
            let right = self.receiver_guard_expression(candidate);
            return format!("({right}).is_none()");
        }
        if storage_type == Some(&ValueType::Scalar(ScalarType::None))
            && self.value_type(candidate) == Some(ValueType::Scalar(ScalarType::None))
        {
            let right = self.receiver_guard_expression(candidate);
            return format!("{{ let _ = {right}; true }}");
        }
        let operation_type = if storage_type == Some(&ValueType::Scalar(ScalarType::Int64))
            && self.value_type(selector) == Some(ValueType::Scalar(ScalarType::Int))
        {
            Some(ScalarType::Int64)
        } else {
            self.numeric_operation_type(selector, candidate)
        };
        if let Some(operation_type) = operation_type {
            let right = self.expression_as(candidate, ValueType::Scalar(operation_type));
            let left = if storage_type == Some(&ValueType::Scalar(operation_type)) {
                name.to_owned()
            } else if operation_type == ScalarType::Int {
                format!("&terrane_int_support::Int::from(*{name} as i128)")
            } else {
                let rust_type = rust_type(operation_type);
                format!("&(*{name} as {rust_type})")
            };
            return format!("{left} == &({right})");
        }
        let right = self.receiver_guard_expression(candidate);
        format!("{name} == &({right})")
    }

    fn if_statement(&mut self, checked: CheckedIf<'_>) {
        if self.emit_guarded_integer_assignment(checked) {
            return;
        }
        let mut branches = checked.reachable_branches();
        let Some((condition, block)) = branches.next() else {
            return;
        };
        let Some(condition) = condition else {
            self.block(block);
            return;
        };
        let condition = self.control_condition(condition);
        self.line(&format!("if {condition} {{"));
        self.indent += 1;
        self.block(block);
        self.indent -= 1;
        for (condition, block) in branches {
            if let Some(condition) = condition {
                let condition = self.control_condition(condition);
                self.line(&format!("}} else if {condition} {{"));
            } else {
                self.line("} else {");
            }
            self.indent += 1;
            self.block(block);
            self.indent -= 1;
            if condition.is_none() {
                break;
            }
        }
        self.line("}");
    }
    pub(super) fn inactive_list_append_bindings(
        &self,
        boundary: &SyntaxNode,
        block: &SyntaxNode,
    ) -> Vec<crate::Span> {
        self.append_only_list_bindings(boundary, block)
            .into_iter()
            .filter(|binding| {
                !self
                    .list_append_borrows
                    .iter()
                    .any(|borrow| borrow.binding == *binding)
            })
            .collect()
    }

    fn begin_list_append_region(
        &mut self,
        append_bindings: Vec<crate::Span>,
        capacity_hint: Option<&(String, String)>,
    ) -> usize {
        let prior_borrow_count = self.list_append_borrows.len();
        if append_bindings.is_empty() {
            return prior_borrow_count;
        }
        self.line("{");
        self.indent += 1;
        for binding_span in append_bindings {
            let binding = self
                .unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == binding_span)
                .expect("append-only list binding must remain available during lowering");
            let item_type = match &binding.value_type {
                ValueType::List(item) => rust_element_type(self.package, item.clone()),
                _ => unreachable!("append-only list binding must retain its list type"),
            };
            let preallocation_limit = super::LIST_PREALLOCATION_LIMIT_BYTES;
            let vector = format!("__terrane_list_append_{}", self.list_append_counter);
            self.list_append_counter += 1;
            let storage = crate::lowering::binding_storage_rust_name(self.unit, binding);
            let storage = if self.binding_may_be_unassigned(binding) {
                format!("{storage}.as_mut().expect(\"flow-proven available binding\")")
            } else {
                storage.to_owned()
            };
            let accessor = if crate::semantics::collection_uses_unique_storage(
                self.package,
                &binding.value_type,
            ) {
                "make_unique_storage"
            } else {
                "make_unique"
            };
            self.line(&format!("let {vector} = {storage}.{accessor}();"));
            if let Some((start, end)) = capacity_hint {
                self.line(&format!(
                    "if let (Ok(__terrane_start), Ok(__terrane_end)) = (usize::try_from({start}), usize::try_from({end})) {{"
                ));
                self.indent += 1;
                self.line(&format!(
                    "let __terrane_capacity_limit = {preallocation_limit}usize / std::mem::size_of::<{item_type}>().max(1);"
                ));
                self.line(&format!(
                    "{vector}.reserve(__terrane_end.saturating_sub(__terrane_start).min(__terrane_capacity_limit));"
                ));
                self.indent -= 1;
                self.line("}");
            }
            self.list_append_borrows.push(ListAppendBorrow {
                binding: binding_span,
                vector,
            });
        }
        prior_borrow_count
    }

    fn end_list_append_region(&mut self, prior_borrow_count: usize) {
        if self.list_append_borrows.len() <= prior_borrow_count {
            return;
        }
        self.list_append_borrows.truncate(prior_borrow_count);
        self.indent -= 1;
        self.line("}");
    }

    fn emit_iterator_list_builder(
        &mut self,
        condition: &SyntaxNode,
        block: CheckedBlock<'_>,
    ) -> bool {
        let Some(builder) = self.iterator_list_builder(condition, block.syntax()) else {
            return false;
        };
        let prior_borrow_count = self.begin_list_append_region(vec![builder.binding], None);
        let vector = self
            .list_append_borrows
            .iter()
            .rev()
            .find(|borrow| borrow.binding == builder.binding)
            .expect("iterator list builder must own its append borrow")
            .vector
            .clone();
        let item = self
            .unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == builder.binding)
            .and_then(|binding| match &binding.value_type {
                ValueType::List(item) => Some(item.clone()),
                _ => None,
            })
            .expect("iterator list builder must retain its list item type");
        let item_type = item.value_type();
        let item_rust_type = rust_element_type(self.package, item);
        let loop_index = self.loop_counter;
        self.loop_counter += 1;
        let start = format!("__terrane_list_start_{loop_index}");
        let end = format!("__terrane_list_end_{loop_index}");
        let length = format!("__terrane_list_length_{loop_index}");
        let capacity_limit = format!("__terrane_list_capacity_limit_{loop_index}");
        let preallocation_limit = super::LIST_PREALLOCATION_LIMIT_BYTES;
        self.line(&format!("let {start} = {};", builder.index_read));
        self.line(&format!("let {end} = {};", builder.end));
        self.line(&format!("let {length} = ({start}..{end}).size_hint().0;"));
        self.line(&format!(
            "let {capacity_limit} = {preallocation_limit}usize / std::mem::size_of::<{item_rust_type}>().max(1);"
        ));
        self.line(&format!("if {length} <= {capacity_limit} {{"));
        self.indent += 1;
        self.line(&format!("{vector}.reserve({length});"));
        let iteration_index = format!("__terrane_list_index_{loop_index}");
        self.line(&format!("for {iteration_index} in {start}..{end} {{"));
        self.indent += 1;
        if builder.index_optional {
            self.line(&format!(
                "let _ = {}.insert({iteration_index});",
                builder.index
            ));
        } else {
            self.line(&format!("{} = {iteration_index};", builder.index));
        }
        for statement in builder.prefix {
            self.statement(CheckedStmt::new(statement, self.unit));
        }
        self.debug_point(builder.append, "user");
        let value = self.expression_as(builder.value, item_type);
        self.line(&format!("{vector}.push({value});"));
        self.indent -= 1;
        self.line("}");
        let final_index = format!("std::cmp::max({start}, {end})");
        if builder.index_optional {
            self.line(&format!("let _ = {}.insert({final_index});", builder.index));
        } else {
            self.line(&format!("{} = {final_index};", builder.index));
        }
        self.indent -= 1;
        self.line("} else {");
        self.indent += 1;
        self.line(&format!("{vector}.reserve({capacity_limit});"));
        self.emit_ordinary_while_loop(condition, block, Vec::new(), None);
        self.indent -= 1;
        self.line("}");
        self.line(&format!("let _ = &{};", builder.index));
        self.end_list_append_region(prior_borrow_count);
        true
    }

    fn while_statement(
        &mut self,
        condition: &SyntaxNode,
        block: CheckedBlock<'_>,
        referenced_fresh_lists: &[crate::Span],
    ) {
        if self.emit_iterator_list_builder(condition, block) {
            return;
        }
        self.invalidate_fresh_lists(referenced_fresh_lists);
        let append_bindings = self.inactive_list_append_bindings(condition, block.syntax());
        let capacity_hint = (!append_bindings.is_empty())
            .then(|| self.while_capacity_hint(condition, block.syntax()))
            .flatten();
        self.emit_ordinary_while_loop(condition, block, append_bindings, capacity_hint.as_ref());
    }

    fn emit_ordinary_while_loop(
        &mut self,
        condition: &SyntaxNode,
        block: CheckedBlock<'_>,
        append_bindings: Vec<crate::Span>,
        capacity_hint: Option<&(String, String)>,
    ) {
        let bounded_range = self.bounded_integer_range(condition, block.syntax());
        let has_bounded_range = bounded_range.is_some();
        let condition = self.control_condition(condition);
        let prior_borrow_count = self.begin_list_append_region(append_bindings, capacity_hint);
        let header = if condition == "true" {
            "loop {".to_owned()
        } else {
            format!("while {condition} {{")
        };
        let break_label = if self.loop_needs_completion_label(block.syntax()) {
            let index = self.loop_counter;
            self.loop_counter += 1;
            let label = format!("__terrane_break_{index}");
            self.line("#[allow(unused_labels)]");
            self.line(&format!("'{label}: {header}"));
            Some(label)
        } else {
            self.line(&header);
            None
        };
        self.indent += 1;
        let outer_continue = self.continue_label.take();
        let outer_break = std::mem::replace(&mut self.break_label, break_label);
        let outer_loop = std::mem::replace(&mut self.in_loop, true);
        if let Some(range) = bounded_range {
            self.bounded_integer_ranges.push(range);
        }
        self.block(block);
        if has_bounded_range {
            self.bounded_integer_ranges.pop();
        }
        self.in_loop = outer_loop;
        self.break_label = outer_break;
        self.continue_label = outer_continue;
        self.indent -= 1;
        self.line("}");
        self.end_list_append_region(prior_borrow_count);
    }

    fn native_sequence_iterator(&self, collection: &SyntaxNode, borrowed_iteration: bool) -> bool {
        if borrowed_iteration {
            return matches!(
                self.native_field_type(crate::semantics::ungrouped_expression(collection)),
                Some(crate::rust_interop::projection::ProjectedType::Sequence { item, .. })
                    if item.has_identity_representation()
            );
        }
        self.unary_operator(collection).as_deref() == Some("ref")
            && collection.children.last().is_some_and(|operand| {
                let [holder, member] = operand.children.as_slice() else { return false };
                if operand.kind != SyntaxKind::MemberExpression { return false; }
                let Some(ValueType::Object(identity)) = self.receiver_value_type(holder) else { return false };
                let Some(crate::rust_interop::projection::ProjectedItem {
                    kind: crate::rust_interop::projection::ProjectedKind::ForeignType { fields, .. }, ..
                }) = self.package.projection.item(&identity.namespace, &identity.name) else { return false };
                fields.iter().any(|field| field.name == self.text(member) && matches!(
                    &field.ty, crate::rust_interop::projection::ProjectedType::Sequence { item, .. }
                        if item.has_identity_representation()
                ))
            })
    }

    fn for_each(
        &mut self,
        node: &SyntaxNode,
        target: CheckedIterationTarget<'_>,
        collection: &SyntaxNode,
        block: CheckedBlock<'_>,
    ) {
        let collection_type = self.value_type(collection);
        let text_iteration = self.text_iteration_source(collection, node);
        let borrowed_iteration = self.implicitly_borrows_iteration(collection_type.as_ref());
        let scoped_iteration = text_iteration.is_some() || borrowed_iteration;
        if scoped_iteration {
            self.line("{");
            self.indent += 1;
        }
        let native_iterator = text_iteration.is_some()
            || self.native_sequence_iterator(collection, borrowed_iteration);
        let append_bindings = self.inactive_list_append_bindings(collection, block.syntax());
        let loop_index = self.loop_counter;
        self.loop_counter += 1;
        let (source, text_unit) = self.for_iterable_source(
            collection,
            node,
            collection_type.as_ref(),
            text_iteration,
            loop_index,
            borrowed_iteration,
        );
        let iterator = format!("__terrane_iterator_{loop_index}");
        let constructor = self.for_iterator_constructor(
            collection,
            &source,
            collection_type,
            native_iterator,
            text_unit,
            borrowed_iteration,
        );
        self.line(&format!("let mut {iterator} = {constructor};"));
        let prior_borrow_count = self.begin_list_append_region(append_bindings, None);
        let break_label = if self.loop_needs_completion_label(block.syntax()) {
            let label = format!("__terrane_break_{loop_index}");
            self.line("#[allow(unused_labels)]");
            self.line(&format!("'{label}: loop {{"));
            Some(label)
        } else {
            self.line("loop {");
            None
        };
        self.indent += 1;
        self.iteration_target_bindings(target, &iterator, loop_index, native_iterator);
        let outer_continue = self.continue_label.take();
        let outer_break = std::mem::replace(&mut self.break_label, break_label);
        let outer_loop = std::mem::replace(&mut self.in_loop, true);
        self.block(block);
        self.in_loop = outer_loop;
        self.break_label = outer_break;
        self.continue_label = outer_continue;
        self.indent -= 1;
        self.line("}");
        self.end_list_append_region(prior_borrow_count);
        if scoped_iteration {
            self.indent -= 1;
            self.line("}");
        }
    }

    fn for_clauses(&mut self, checked: CheckedForClauses<'_>) {
        let block = checked.body;
        let condition = checked.condition;
        let update = checked.update();
        self.statement(checked.initial());
        let mut append_bindings = self.inactive_list_append_bindings(condition, block.syntax());
        let update_append_bindings =
            self.append_only_list_bindings(update.original, block.syntax());
        append_bindings.retain(|binding| update_append_bindings.contains(binding));
        let capacity_hint = (!append_bindings.is_empty())
            .then(|| self.for_capacity_hint(condition, update.original, block.syntax()))
            .flatten();
        let condition = self.control_condition(condition);
        let prior_borrow_count =
            self.begin_list_append_region(append_bindings, capacity_hint.as_ref());
        let loop_index = self.loop_counter;
        self.loop_counter += 1;
        let continue_label = format!("__terrane_continue_{loop_index}");
        let break_label = format!("__terrane_break_{loop_index}");
        let header = if condition == "true" {
            format!("'{break_label}: loop {{")
        } else {
            format!("'{break_label}: while {condition} {{")
        };
        self.line(&header);
        self.indent += 1;
        self.line(&format!("'{continue_label}: {{"));
        self.indent += 1;
        let outer_continue = self.continue_label.replace(continue_label);
        let outer_break = self.break_label.replace(break_label);
        let outer_loop = std::mem::replace(&mut self.in_loop, true);
        self.block(block);
        self.in_loop = outer_loop;
        self.break_label = outer_break;
        self.continue_label = outer_continue;
        self.indent -= 1;
        self.line("}");
        self.statement(update);
        self.indent -= 1;
        self.line("}");
        self.end_list_append_region(prior_borrow_count);
    }

    fn iteration_target_bindings(
        &mut self,
        target: CheckedIterationTarget<'_>,
        iterator: &str,
        loop_index: usize,
        native_iterator: bool,
    ) {
        match target {
            CheckedIterationTarget::Value(name) => {
                self.iteration_single_target(name, iterator, native_iterator);
            }
            CheckedIterationTarget::KeyValue(key, value) => {
                let item = format!("__terrane_item_{loop_index}");
                self.line(&format!("let {item} = match {iterator}.next() {{"));
                self.indent += 1;
                self.line("terrane_collection_support::IterationStep::Item(item) => item,");
                self.line("terrane_collection_support::IterationStep::End => break,");
                self.indent -= 1;
                self.line("};");
                for (target, field) in [(key, "key"), (value, "value")] {
                    let target_span = target.span;
                    let binding = self
                        .unit
                        .typed_bindings
                        .iter()
                        .find(|binding| binding.span == target_span);
                    let identity = self
                        .unit
                        .flow_binding_ids
                        .get(&(target_span.file, target_span.start, target_span.end))
                        .copied()
                        .or_else(|| binding.map(|binding| binding.span));
                    let storage = identity.and_then(|identity| {
                        self.unit
                            .typed_bindings
                            .iter()
                            .find(|binding| binding.span == identity)
                    });
                    let name = storage.map_or_else(
                        || rust_name(self.text(target)),
                        |binding| self.binding_storage_name(binding).to_owned(),
                    );
                    let active = storage.is_some_and(|binding| {
                        self.active_function_bindings.contains_key(&binding.span)
                    });
                    let mut assigned = format!("{item}.{field}");
                    if let (Some(storage), Some(binding)) = (storage, binding)
                        && matches!(self.flow_binding_type(storage), ValueType::Union(_))
                    {
                        let index = self
                            .union_arms(storage)
                            .iter()
                            .position(|arm| *arm == binding.value_type)
                            .expect("for target type belongs to flow union");
                        assigned = format!("{}::Arm{index}({assigned})", union_type_name(storage));
                    }
                    let uncertain = active
                        && storage.is_some_and(|binding| self.binding_may_be_unassigned(binding));
                    if !active
                        && storage.is_some_and(|binding| self.binding_may_be_unassigned(binding))
                    {
                        assigned = format!("Some({assigned})");
                    }
                    let declaration = if active {
                        name.clone()
                    } else {
                        let mutable = if binding_span_is_mutated(
                            self.package,
                            self.unit,
                            target_span,
                            true,
                            ClosureWrites::Exclude,
                        ) {
                            "mut "
                        } else {
                            ""
                        };
                        format!("let {mutable}{name}")
                    };
                    if uncertain {
                        self.line(&format!("let _ = {name}.insert({assigned});"));
                    } else {
                        self.line(&format!("{declaration} = {assigned};"));
                    }
                    if !binding_store_value_is_read(self.package, target_span, target_span) {
                        self.line(&format!("let _ = &{name};"));
                    }
                }
            }
        }
    }

    fn iteration_single_target(
        &mut self,
        name: &SyntaxNode,
        iterator: &str,
        native_iterator: bool,
    ) {
        let name_span = name.span;
        let mutable = if binding_span_is_mutated(
            self.package,
            self.unit,
            name.span,
            true,
            ClosureWrites::Exclude,
        ) {
            "mut "
        } else {
            ""
        };
        let binding = self
            .unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == name_span);
        let identity = self
            .unit
            .flow_binding_ids
            .get(&(name_span.file, name_span.start, name_span.end))
            .copied()
            .or_else(|| binding.map(|binding| binding.span));
        let storage = identity.and_then(|identity| {
            self.unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == identity)
        });
        let storage_name = storage.map_or_else(
            || rust_name(self.text(name)),
            |binding| self.binding_storage_name(binding).to_owned(),
        );
        let active = storage
            .is_some_and(|binding| self.active_function_bindings.contains_key(&binding.span));
        let next = if native_iterator {
            format!("match {iterator}.next() {{ Some(item) => item, None => break }}")
        } else {
            format!(
                "match {iterator}.next() {{ terrane_collection_support::IterationStep::Item(item) => item, terrane_collection_support::IterationStep::End => break }}"
            )
        };
        let next = if let (Some(storage), Some(binding)) = (storage, binding)
            && matches!(self.flow_binding_type(storage), ValueType::Union(_))
        {
            let arms = self.union_arms(storage);
            let index = arms
                .iter()
                .position(|arm| *arm == binding.value_type)
                .expect("for target type belongs to flow union");
            format!("{}::Arm{index}({next})", union_type_name(storage))
        } else {
            next
        };
        let uncertain =
            active && storage.is_some_and(|binding| self.binding_may_be_unassigned(binding));
        let next =
            if !active && storage.is_some_and(|binding| self.binding_may_be_unassigned(binding)) {
                format!("Some({next})")
            } else {
                next
            };
        let declaration = if active {
            storage_name.clone()
        } else {
            format!("let {mutable}{storage_name}")
        };
        if uncertain {
            self.line(&format!("let _ = {storage_name}.insert({next});"));
        } else {
            self.line(&format!("{declaration} = {next};"));
        }
        if !binding_store_value_is_read(self.package, name_span, name_span) {
            self.line(&format!("let _ = &{storage_name};"));
        }
    }

    pub(super) fn escaped_construction(node: &SyntaxNode) -> ! {
        unreachable!(
            "construction expression at {}..{} escaped call lowering",
            node.span.start, node.span.end
        )
    }
}
