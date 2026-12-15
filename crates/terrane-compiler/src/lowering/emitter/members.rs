#[derive(Clone, Copy)]
pub(super) enum GuardScope {
    Expression,
    Place,
}

pub(super) struct StagedReceiver {
    pub(super) setup: String,
    pub(super) place: String,
    pub(super) owns_value: bool,
}

struct ReceiverPath {
    read: String,
    write: Option<String>,
    owns_value: bool,
}

// Index syntax once per source. None denotes an explicit move; for a method
// receiver keep the member so the active lowering context can check its mode.
fn collect_member_moves<'a>(
    emitter: &Emitter<'_>,
    node: &'a SyntaxNode,
    sites: &mut std::collections::HashMap<crate::Span, Option<&'a SyntaxNode>>,
) {
    use crate::semantics::ungrouped_expression;

    if node.kind == SyntaxKind::UnaryExpression
        && emitter.unary_operator(node).as_deref() == Some("move")
        && let Some(operand) = node.children.last().map(ungrouped_expression)
        && operand.kind == SyntaxKind::MemberExpression
    {
        sites.insert(operand.span, None);
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first().map(ungrouped_expression)
        && callee.kind == SyntaxKind::MemberExpression
        && let [receiver, member] = callee.children.as_slice()
        && let receiver = ungrouped_expression(receiver)
        && receiver.kind == SyntaxKind::MemberExpression
    {
        sites.insert(receiver.span, Some(member));
    }
    for child in &node.children {
        collect_member_moves(emitter, child, sites);
    }
}

use super::super::prelude::*;

fn float_target_method(operation: FloatMemberOperation) -> Option<&'static str> {
    Some(match operation {
        FloatMemberOperation::SquareRoot => "sqrt",
        FloatMemberOperation::CubeRoot => "cbrt",
        FloatMemberOperation::Sine => "sin",
        FloatMemberOperation::Cosine => "cos",
        FloatMemberOperation::Tangent => "tan",
        FloatMemberOperation::ArcSine => "asin",
        FloatMemberOperation::ArcCosine => "acos",
        FloatMemberOperation::ArcTangent => "atan",
        FloatMemberOperation::NaturalLog => "ln",
        FloatMemberOperation::Exponential => "exp",
        FloatMemberOperation::BinaryExponential => "exp2",
        FloatMemberOperation::ExponentialMinusOne => "exp_m1",
        FloatMemberOperation::NaturalLogOnePlus => "ln_1p",
        FloatMemberOperation::BinaryLog => "log2",
        FloatMemberOperation::DecimalLog => "log10",
        FloatMemberOperation::Absolute => "abs",
        FloatMemberOperation::NextUp => "next_up",
        FloatMemberOperation::NextDown => "next_down",
        FloatMemberOperation::Hypotenuse => "hypot",
        FloatMemberOperation::Power => "powf",
        FloatMemberOperation::IntegerPower => "powi",
        FloatMemberOperation::ArcTangentTwo => "atan2",
        FloatMemberOperation::Logarithm => "log",
        FloatMemberOperation::CopySign => "copysign",
        _ => return None,
    })
}

fn float_clamp_call(rust_type: &str, receiver: &str, lower: &str, upper: &str) -> String {
    format!(
        "{{ let terrane_value: {rust_type} = {receiver}; \
         let terrane_lower: {rust_type} = {lower}; \
         let terrane_upper: {rust_type} = {upper}; \
         if terrane_value.is_nan() {{ terrane_value }} \
         else if terrane_lower.is_nan() || terrane_upper.is_nan() \
         || terrane_lower > terrane_upper {{ {rust_type}::NAN }} \
         else {{ \
         let terrane_lowered = if terrane_value == 0.0 && terrane_lower == 0.0 {{ \
         if terrane_value.is_sign_positive() || terrane_lower.is_sign_positive() \
         {{ 0.0 }} else {{ -0.0 }} \
         }} else {{ terrane_value.max(terrane_lower) }}; \
         if terrane_lowered == 0.0 && terrane_upper == 0.0 {{ \
         if terrane_lowered.is_sign_negative() || terrane_upper.is_sign_negative() \
         {{ -0.0 }} else {{ 0.0 }} \
         }} else {{ terrane_lowered.min(terrane_upper) }} \
         }} }}"
    )
}

fn float_extreme_call(
    rust_type: &str,
    operation: FloatMemberOperation,
    receiver: &str,
    other: &str,
) -> String {
    let (zero_selection, method) = if operation == FloatMemberOperation::Minimum {
        (
            "if terrane_receiver.is_sign_negative() || \
             terrane_argument.is_sign_negative() { -0.0 } else { 0.0 }",
            "min",
        )
    } else {
        (
            "if terrane_receiver.is_sign_positive() || \
             terrane_argument.is_sign_positive() { 0.0 } else { -0.0 }",
            "max",
        )
    };
    format!(
        "{{ let terrane_receiver: {rust_type} = {receiver}; \
         let terrane_argument: {rust_type} = {other}; \
         if terrane_receiver == 0.0 && terrane_argument == 0.0 {{ \
         {zero_selection} }} else {{ terrane_receiver.{method}(terrane_argument) }} }}"
    )
}

impl Emitter<'_> {
    pub(super) fn moves_member(&self, node: &SyntaxNode) -> bool {
        let sites = self.indexes.member_moves.get_or_init(|| {
            let mut sites = std::collections::HashMap::new();
            collect_member_moves(self, &self.unit.tree.root, &mut sites);
            sites
        });
        let Some(method) = sites.get(&node.span) else {
            return false;
        };
        method.is_none_or(|member| {
            self.value_type(node).is_some_and(|ty| {
                crate::semantics::member_invocation_mode_at(
                    self.package,
                    self.unit,
                    node,
                    &ty,
                    self.text(member),
                ) == InvocationMode::Consuming
            }) && crate::semantics::field_access_transfers(self.package, self.unit, node, true)
                .expect("field transfer must be validated before lowering")
        })
    }

    pub(super) fn length_yields_int(receiver_type: &ValueType) -> bool {
        matches!(
            receiver_type,
            ValueType::List(_)
                | ValueType::Map(_, _)
                | ValueType::Set(_)
                | ValueType::Tuple(_, _)
                | ValueType::UnorderedMap(_, _)
                | ValueType::UnorderedSet(_)
        )
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "string-view dispatch matches the optional recursive receiver type as one decision"
    )]
    pub(super) fn direct_string_view_length(
        &mut self,
        receiver: &SyntaxNode,
        receiver_type: Option<ValueType>,
        member: &SyntaxNode,
    ) -> Option<String> {
        use crate::rust_interop::projection::ProjectedType;

        if self.text(member) != "length" {
            return None;
        }
        if receiver_type == Some(ValueType::Scalar(ScalarType::Bytes)) {
            let bytes = self.lower_borrowed_native_leaf(receiver, &ProjectedType::BorrowedBytes)?;
            return Some(format!("({bytes}).len() as i128"));
        }
        let Some(ValueType::StringView(unit)) = receiver_type else {
            return None;
        };
        receiver.children.first().map(|source| {
            let place = self
                .namespace_scalar_place(source)
                .or_else(|| self.observed_field_place(source));
            if unit == crate::semantics::TextUnit::Bytes
                && place.is_none()
                && let Some(text) =
                    self.lower_borrowed_native_leaf(source, &ProjectedType::BorrowedString)
            {
                return format!("({text}).len() as i128");
            }
            let (setup, source) = place.map_or_else(
                || self.borrowed_receiver_parts(source),
                |place| (String::new(), place),
            );
            let length = match unit {
                crate::semantics::TextUnit::Bytes => format!("({source}).len() as i128"),
                crate::semantics::TextUnit::Scalars => {
                    format!("({source}).chars().count() as i128")
                }
                crate::semantics::TextUnit::Graphemes => {
                    format!("terrane_string_support::length(&({source})) as i128")
                }
            };
            if setup.is_empty() {
                length
            } else {
                format!("{{ {setup}{length} }}")
            }
        })
    }

    fn collection_index(&mut self, node: &SyntaxNode) -> String {
        if self.value_type(node) == Some(ValueType::Scalar(ScalarType::Int)) {
            let value = self.expression_as(node, ValueType::Scalar(ScalarType::Int));
            self.fallible(
                format!("terrane_collection_support::index_from_int(&({value}))"),
                node,
            )
        } else {
            format!("({}) as usize", self.expression(node))
        }
    }

    /// Bracket reads of guarded storage observe a value before a competing
    /// selector, unlike a method call, which captures the receiver identity.
    /// Borrowed and owned results must observe the same version.
    fn indexed_collection_parts(
        &mut self,
        collection: &SyntaxNode,
        selector: &SyntaxNode,
        collection_type: &ValueType,
        scope: GuardScope,
    ) -> (String, String) {
        if self.receiver_needs_live_guard(collection) {
            if self.read_index_needs_snapshot(collection, selector)
                && !crate::semantics::collection_uses_unique_storage(self.package, collection_type)
            {
                let snapshot = self.read_snapshot(collection);
                let name = self.fresh_read_binding_name("index_collection");
                return (format!("let {name} = {snapshot}; "), name);
            }
            return self.receiver_place_parts(collection, false, scope);
        }
        if matches!(scope, GuardScope::Place) && self.read_borrow_is_stable_in(collection, selector)
        {
            return self.receiver_place_parts(collection, false, scope);
        }
        let staged = self.stage_receiver(collection, false);
        (staged.setup, staged.place)
    }

    pub(super) fn index(&mut self, node: &SyntaxNode) -> String {
        let [receiver, index] = node.children.as_slice() else {
            return String::new();
        };
        let receiver_type = self.receiver_value_type(receiver);
        let indexed_collection = receiver_type.as_ref().filter(|ty| {
            !self.assignment_target
                && match ty {
                    ValueType::List(item) => !matches!(
                        item.value_type_ref(),
                        ValueType::InvocationScopedNative { .. }
                    ),
                    ValueType::Tuple(..)
                    | ValueType::StringList
                    | ValueType::Map(..)
                    | ValueType::UnorderedMap(..) => true,
                    _ => false,
                }
        });
        let staged_index = indexed_collection.is_some();
        let (setup, receiver) = if let Some(ty) = indexed_collection {
            self.indexed_collection_parts(receiver, index, ty, GuardScope::Expression)
        } else {
            self.index_read_receiver_parts(receiver, index)
        };
        let result = match receiver_type {
            Some(ValueType::Scalar(ScalarType::Bytes)) => {
                if self.value_type(index) == Some(ValueType::Range) {
                    let range = self.expression(index);
                    self.fallible(
                        format!(
                            "terrane_collection_support::byte_slice(&({receiver}), &({range}))"
                        ),
                        node,
                    )
                } else {
                    let index = self.collection_index(index);
                    self.fallible(
                        format!("terrane_collection_support::byte_at(&({receiver}), {index})"),
                        node,
                    )
                }
            }
            Some(ValueType::List(item))
                if matches!(
                    item.value_type_ref(),
                    ValueType::InvocationScopedNative { .. }
                ) && !self.package.native_value_is_copyable(item.value_type_ref()) =>
            {
                let index = self.collection_index(index);
                self.fallible(
                    format!(
                        "{{ let __terrane_receiver = {receiver}; let __terrane_index = {index}; __terrane_receiver.into_unique_vec().into_iter().nth(__terrane_index).ok_or_else(|| terrane_collection_support::IndexError::from_usize(__terrane_index)) }}"
                    ),
                    node,
                )
            }
            Some(ValueType::List(_) | ValueType::Tuple(_, _) | ValueType::StringList) => {
                let index = self.collection_index(index);
                if receiver_type == Some(ValueType::StringList) {
                    self.fallible(
                        format!(
                            "{{ let __terrane_index = {index}; ({receiver}).get(__terrane_index).cloned().ok_or_else(|| terrane_collection_support::IndexError::from_usize(__terrane_index)) }}"
                        ),
                        node,
                    )
                } else if staged_index {
                    let lookup =
                        self.fallible(format!("({receiver}).get_or_error(__terrane_index)"), node);
                    format!("{{ let __terrane_index = {index}; {lookup} }}")
                } else {
                    self.fallible(format!("({receiver}).get_or_error({index})"), node)
                }
            }
            Some(ValueType::Map(key, _) | ValueType::UnorderedMap(key, _)) => {
                let index_value = self.expression_as(index, key.value_type());
                if staged_index {
                    let lookup =
                        self.fallible(format!("({receiver}).get_or_error(__terrane_key)"), node);
                    format!("{{ let __terrane_key = &({index_value}); {lookup} }}")
                } else {
                    self.fallible(format!("({receiver}).get_or_error(&({index_value}))"), node)
                }
            }
            _ => String::new(),
        };
        if setup.is_empty() {
            result
        } else {
            format!("{{ {setup}{result} }}")
        }
    }

    pub(super) fn receiver_value_type(&self, receiver: &SyntaxNode) -> Option<ValueType> {
        self.value_type(receiver)
            .map(|value_type| match value_type {
                ValueType::Reference(item)
                | ValueType::MutableReference(item)
                | ValueType::SharedReference(item) => item.value_type(),
                value_type => value_type,
            })
    }

    pub(super) fn receiver_expression(&mut self, receiver: &SyntaxNode) -> String {
        if let Some(name) = self.borrowed_key_name(receiver) {
            return name.to_owned();
        }
        if self.assignment_target
            && receiver.kind == SyntaxKind::Name
            && let Some(binding) = self.local_typed_binding(receiver)
            && self.binding_may_be_unassigned(binding)
            && !self.reference_backed(binding)
        {
            return self.available_storage_reference(binding, receiver, true);
        }
        match self.value_type(receiver) {
            Some(ValueType::SharedReference(_)) => format!(
                "({{ let __terrane_value = {}.lock().expect(\"shared reference lock poisoned\").clone(); __terrane_value }})",
                self.expression(receiver)
            ),
            Some(ValueType::Reference(_)) if self.reference_uses_shared_storage(receiver) => {
                format!(
                    "({{ let __terrane_owner = {}.upgrade().expect(\"reference expired\"); let __terrane_value = __terrane_owner.lock().expect(\"reference lock poisoned\").clone(); __terrane_value }})",
                    self.expression(receiver)
                )
            }
            Some(ValueType::MutableReference(_)) => {
                format!("(*({})).clone()", self.expression(receiver))
            }
            Some(ValueType::Reference(item))
                if matches!(item.value_type_ref(), ValueType::TypeParameter(_)) =>
            {
                self.expression(receiver)
            }
            Some(ValueType::Reference(_)) => format!("({}).clone()", self.expression(receiver)),
            _ => self.expression(receiver),
        }
    }

    fn plain_reference_receiver_place(&mut self, receiver: &SyntaxNode) -> Option<String> {
        let receiver = crate::semantics::ungrouped_expression(receiver);
        let item = match self.value_type(receiver)? {
            ValueType::Reference(item) => item,
            ValueType::MutableReference(item) => {
                let name = self.text(receiver);
                if receiver.kind != SyntaxKind::Name
                    || self.assignment_target
                    || self.receiver_needs_live_guard(receiver)
                    || (self.closure_depth != 0 && name == "this")
                    || (self.closure_depth != 0
                        && self
                            .unit
                            .functions_containing(receiver.span)
                            .any(|contract| {
                                contract.is_anonymous
                                    // Shared closures capture an exclusive loan as
                                    // `&*source`; observation can use that place.
                                    && contract.written_invocation_mode != InvocationMode::Shared
                                    && contract.captures.iter().any(|capture| capture == name)
                            }))
                {
                    return None;
                }
                item
            }
            _ => return None,
        };
        if !matches!(item.value_type_ref(), ValueType::TypeParameter(_))
            && !self.reference_uses_shared_storage(receiver)
            && self.borrowed_key_name(receiver).is_none()
        {
            Some(format!("(*({}))", self.expression(receiver)))
        } else {
            None
        }
    }

    // Only walk physical instance fields rooted in an ordinary, unguarded loan.
    // Owned reads still snapshot, and accessor-backed fields keep their slot semantics.
    fn observed_field_place(&mut self, node: &SyntaxNode) -> Option<String> {
        let node = crate::semantics::ungrouped_expression(node);
        if self.assignment_target || node.kind != SyntaxKind::MemberExpression {
            return None;
        }
        if let Some(field) = self.unit.field_observations.reads.get(&node.span) {
            return Some(format!("(*__terrane_field_{})", field.start));
        }
        let [holder, member] = node.children.as_slice() else {
            return None;
        };
        let holder = crate::semantics::ungrouped_expression(holder);
        let ValueType::Object(identity) = self.receiver_value_type(holder)? else {
            return None;
        };
        object_member_type(self.unit, &identity, self.text(member), false)?;
        if self.is_throwable_value(holder)
            || self
                .native_field_type(node)
                .is_some_and(|ty| !ty.has_identity_representation())
        {
            return None;
        }
        let base = match self.value_type(holder)? {
            ValueType::Reference(_) | ValueType::MutableReference(_)
                if holder.kind == SyntaxKind::Name
                    && self.static_storage_name(holder).is_none()
                    && self.reference_backed_name(holder).is_none()
                    && !(self.shared_async_receiver && self.text(holder) == "this") =>
            {
                self.plain_reference_receiver_place(holder)?
            }
            ValueType::Object(_) => self.observed_field_place(holder)?,
            _ => return None,
        };
        let (place, accessor) = self.object_field_place(holder, member, false, &base);
        (!accessor).then_some(place)
    }

    pub(super) fn consuming_native_receiver_expression(&mut self, receiver: &SyntaxNode) -> String {
        if receiver.kind == SyntaxKind::GroupExpression
            && let [grouped] = receiver.children.as_slice()
        {
            return self.consuming_native_receiver_expression(grouped);
        }
        if let Some(ValueType::Reference(item) | ValueType::MutableReference(item)) =
            self.value_type(receiver)
            && matches!(
                item.value_type_ref(),
                ValueType::InvocationScopedNative { .. }
            )
            && self.package.native_value_is_copyable(item.value_type_ref())
        {
            return self.native_receiver_expression(receiver, false);
        }
        if receiver.kind == SyntaxKind::Name
            && self.value_type(receiver).is_some_and(|value_type| {
                self.value_type_owns_resource(&value_type)
                    || (matches!(value_type, ValueType::InvocationScopedNative { .. })
                        && !self.package.native_value_is_copyable(&value_type))
                    || matches!(value_type, ValueType::Object(identity)
                        if self.package.projection.item(&identity.namespace, &identity.name).is_none())
            })
        {
            return self.moved_name(receiver);
        }
        match self.value_type(receiver) {
            Some(value_type @ ValueType::Object(_)) => self.expression_as(receiver, value_type),
            _ => self.receiver_expression(receiver),
        }
    }

    pub(super) fn native_receiver_expression(
        &mut self,
        receiver: &SyntaxNode,
        mutable: bool,
    ) -> String {
        // A grouped native receiver is still a place, not an owned expression.
        let receiver = crate::semantics::ungrouped_expression(receiver);
        if !mutable && let Some(place) = self.namespace_scalar_place(receiver) {
            return place;
        }
        if let [holder, member] = receiver.children.as_slice()
            && receiver.kind == SyntaxKind::MemberExpression
            && let Some(ValueType::Object(identity)) = self.receiver_value_type(holder)
            && let Some(crate::rust_interop::projection::ProjectedItem {
                kind: crate::rust_interop::projection::ProjectedKind::ForeignType { fields, .. },
                ..
            }) = self
                .package
                .projection
                .item(&identity.namespace, &identity.name)
            && let Some(field) = fields.iter().find(|field| field.name == self.text(member))
        {
            let field = crate::rust_ir::native_member_name(&field.rust_name).into_owned();
            let holder = self.native_receiver_expression(holder, mutable);
            return format!("({holder}).{field}");
        }
        if let [holder, member] = receiver.children.as_slice()
            && receiver.kind == SyntaxKind::MemberExpression
            && self
                .receiver_value_type(holder)
                .is_some_and(|value_type| matches!(value_type, ValueType::Object(_)))
            && !self.is_throwable_value(holder)
            && !self.receiver_needs_live_guard(holder)
            && self
                .receiver_value_type(receiver)
                .is_some_and(|value_type| {
                    matches!(
                        value_type,
                        ValueType::Object(_) | ValueType::TypeParameter(_)
                    )
                })
        {
            let holder_value = self.native_receiver_expression(holder, mutable);
            let (place, borrowed) = self.object_field_place(holder, member, mutable, &holder_value);
            return if borrowed {
                format!("*({place})")
            } else {
                place
            };
        }
        if matches!(
            self.value_type(receiver),
            Some(ValueType::Reference(_) | ValueType::MutableReference(_))
        ) {
            return format!("*({})", self.receiver_guard_expression(receiver));
        }
        if matches!(self.value_type(receiver), Some(ValueType::Object(_)))
            && let Some(narrowed) = self.narrowed_storage_name(receiver, false, mutable)
        {
            return narrowed;
        }
        if receiver.kind == SyntaxKind::Name
            && matches!(
                self.value_type(receiver),
                Some(ValueType::Object(_) | ValueType::InvocationScopedNative { .. })
            )
            && !self.receiver_needs_live_guard(receiver)
        {
            if let Some(binding) = self.local_typed_binding(receiver)
                && self.binding_may_be_unassigned(binding)
            {
                return self.available_storage_reference(binding, receiver, mutable);
            }
            return self.raw_storage_name(receiver);
        }
        self.receiver_guard_expression(receiver)
    }

    pub(super) fn mutable_receiver_expression(&mut self, receiver: &SyntaxNode) -> String {
        if let Some(narrowed) = self.narrowed_storage_name(receiver, false, true) {
            return narrowed;
        }
        if receiver.kind == SyntaxKind::Name
            && let Some(binding) = self.local_typed_binding(receiver)
            && self.binding_may_be_unassigned(binding)
            && !self.reference_backed(binding)
        {
            return self.available_storage_reference(binding, receiver, true);
        }
        if matches!(
            self.value_type(receiver),
            Some(ValueType::MutableReference(_))
        ) {
            return format!("&mut {}", self.native_receiver_expression(receiver, true));
        }
        format!("&mut {}", self.receiver_expression(receiver))
    }

    pub(super) fn static_storage_name(&self, node: &SyntaxNode) -> Option<String> {
        if node.kind == SyntaxKind::GroupExpression {
            return self.static_storage_name(node.children.first()?);
        }
        if node.kind != SyntaxKind::StaticMemberExpression {
            return None;
        }
        let [class, member] = node.children.as_slice() else {
            return None;
        };
        let object = self.class_designator(class)?;
        let name = self.text(member);
        if self
            .package
            .projection
            .constant_for_native(
                &object.identity.namespace,
                &object.identity.name,
                object.identity.native_projection.as_deref(),
                name,
            )
            .is_some()
        {
            return None;
        }
        let field = effective_object_fields(self.package, object)
            .into_iter()
            .find(|field| field.is_static && field.name == name)?;
        let storage = rust_static_field_name(self.package, &object.identity, name);
        Some(if matches!(field.value_type, ValueType::Object(_)) {
            format!("{storage}.handle()")
        } else {
            storage
        })
    }

    pub(super) fn receiver_needs_live_guard(&self, receiver: &SyntaxNode) -> bool {
        self.shared_async_receiver && self.text(receiver) == "this"
            || self.is_async_mutable_capture(receiver)
            || self.static_storage_name(receiver).is_some()
            || matches!(
                self.value_type(receiver),
                Some(ValueType::SharedReference(_))
            )
            || self.reference_uses_shared_storage(receiver)
            || self.reference_backed_name(receiver).is_some()
            || matches!(
                receiver.kind,
                SyntaxKind::MemberExpression
                    | SyntaxKind::GroupExpression
                    | SyntaxKind::IndexExpression
            ) && receiver
                .children
                .first()
                .is_some_and(|holder| self.receiver_needs_live_guard(holder))
    }

    fn static_receiver_parts(&mut self, receiver: &SyntaxNode) -> Option<(String, String)> {
        let storage = self.static_storage_name(receiver)?;
        Some(
            if matches!(
                self.receiver_value_type(receiver),
                Some(ValueType::Object(_))
            ) {
                let owner = self.fresh_read_binding_name("owner");
                (
                    format!("let {owner} = {storage}; "),
                    format!("{owner}.lock().expect(\"static field lock poisoned\")"),
                )
            } else {
                (
                    String::new(),
                    format!("{storage}.lock().expect(\"static field lock poisoned\")"),
                )
            },
        )
    }

    // Capture shared identity before arguments, but acquire its guard only when
    // the returned place expression is evaluated. Nested fields stay live.
    pub(super) fn live_receiver_parts(&mut self, receiver: &SyntaxNode) -> (String, String) {
        self.receiver_place_parts(receiver, true, GuardScope::Expression)
    }

    pub(super) fn borrowed_receiver_parts(&mut self, receiver: &SyntaxNode) -> (String, String) {
        self.receiver_place_parts(receiver, false, GuardScope::Expression)
    }

    /// Evaluate the receiver's selectors and retain its owner, not a loan of
    /// the selected payload. Only the invocation may borrow the returned place.
    pub(super) fn stage_receiver(
        &mut self,
        receiver: &SyntaxNode,
        mutable: bool,
    ) -> StagedReceiver {
        let mut setup = String::new();
        let ReceiverPath {
            read,
            write,
            owns_value,
        } = self.stage_receiver_path(receiver, mutable, &mut setup);
        StagedReceiver {
            setup,
            place: write.unwrap_or(read),
            owns_value,
        }
    }

    fn stage_receiver_path(
        &mut self,
        receiver: &SyntaxNode,
        mutable: bool,
        setup: &mut String,
    ) -> ReceiverPath {
        let receiver = crate::semantics::ungrouped_expression(receiver);
        // Use the live-place owner capture (including promotion and weak
        // upgrade) even for a read. Do not take the guard until a place is used.
        if let Some((prefix, place)) = self
            .static_receiver_parts(receiver)
            .or_else(|| self.guarded_receiver_parts(receiver, true, GuardScope::Expression))
        {
            setup.push_str(&prefix);
            return ReceiverPath {
                read: place,
                write: None,
                owns_value: false,
            };
        }
        if let Some(place) = self.staged_reference_receiver_place(receiver, mutable, setup) {
            return ReceiverPath {
                read: place,
                write: None,
                owns_value: false,
            };
        }
        if receiver.kind == SyntaxKind::Name
            && (self.text(receiver) == "this"
                || self
                    .local_typed_binding(receiver)
                    .is_some_and(|binding| binding.scope.is_some()))
        {
            let (prefix, place) =
                self.receiver_place_parts(receiver, mutable, GuardScope::Expression);
            setup.push_str(&prefix);
            return ReceiverPath {
                read: place,
                write: None,
                owns_value: false,
            };
        }
        if receiver.kind == SyntaxKind::MemberExpression
            && let [holder, member] = receiver.children.as_slice()
            && self.is_physical_field_place(receiver, holder, member)
            && self
                .native_field_type(receiver)
                .is_none_or(|field| field.has_identity_representation())
        {
            let holder_path = self.stage_receiver_path(holder, mutable, setup);
            let read = self
                .object_field_place(holder, member, false, &holder_path.read)
                .0;
            let write = mutable.then(|| {
                self.object_field_place(
                    holder,
                    member,
                    true,
                    holder_path.write.as_deref().unwrap_or(&holder_path.read),
                )
                .0
            });
            return ReceiverPath {
                read,
                write,
                owns_value: holder_path.owns_value,
            };
        }
        if receiver.kind == SyntaxKind::IndexExpression
            && let [collection, selector] = receiver.children.as_slice()
            && let Some(
                collection_type @ (ValueType::List(_)
                | ValueType::Tuple(_, _)
                | ValueType::StringList
                | ValueType::Map(_, _)
                | ValueType::UnorderedMap(_, _)),
            ) = self.receiver_value_type(collection)
        {
            return self.stage_receiver_index(
                receiver,
                collection,
                selector,
                &collection_type,
                mutable,
                setup,
            );
        }
        let name = self.fresh_read_binding_name("receiver_owner");
        let value = self.expression(receiver);
        let mutability = if mutable { "mut " } else { "" };
        write!(setup, "let {mutability}{name} = {value}; ")
            .expect("writing to a String cannot fail");
        ReceiverPath {
            read: name,
            write: None,
            owns_value: true,
        }
    }

    fn stage_receiver_index(
        &mut self,
        receiver: &SyntaxNode,
        collection: &SyntaxNode,
        selector: &SyntaxNode,
        collection_type: &ValueType,
        mutable: bool,
        setup: &mut String,
    ) -> ReceiverPath {
        let collection = self.stage_receiver_path(collection, mutable, setup);
        let selector_name = self.fresh_read_binding_name("receiver_index");
        let (selector, operand, error, item) = match collection_type {
            ValueType::Map(key, item) | ValueType::UnorderedMap(key, item) => (
                // The key selects a place before later arguments run. Keep its
                // value, not a loan across those arguments or a move of a local.
                if crate::semantics::ungrouped_expression(selector).kind == SyntaxKind::Name
                    && !rust_value_is_copy(key.value_type_ref())
                    && self.value_type(selector).as_ref() == Some(key.value_type_ref())
                {
                    self.read_snapshot(selector)
                } else {
                    self.expression_as(selector, key.value_type())
                },
                format!("&{selector_name}"),
                "ok_or(terrane_collection_support::MissingKey)".to_owned(),
                Some(item),
            ),
            _ => {
                let value = self.expression_as(selector, ValueType::Scalar(ScalarType::Int));
                (
                    self.fallible(
                        format!("terrane_collection_support::index_from_int(&({value}))"),
                        receiver,
                    ),
                    selector_name.clone(),
                    format!(
                        "ok_or_else(|| terrane_collection_support::IndexError::from_usize({selector_name}))"
                    ),
                    match collection_type {
                        ValueType::List(item) => Some(item),
                        _ => None,
                    },
                )
            }
        };
        let read = format!("({}).get({operand})", collection.read);
        let present = match collection_type {
            ValueType::Map(..) | ValueType::UnorderedMap(..) => format!("{read}.is_some()"),
            ValueType::StringList => format!("{selector_name} < ({}).len()", collection.read),
            _ => format!("({selector_name} as i128) < ({}).length()", collection.read),
        };
        let check = self.fallible(format!("({present}).then_some(()).{error}"), receiver);
        // An invalid receiver index fails before any subsequent selector or
        // argument. The check must neither pin a loan nor separate COW storage.
        write!(setup, "let {selector_name} = {selector}; {check}; ")
            .expect("writing to a String cannot fail");
        let finish = |lookup| {
            if collection.owns_value {
                // Arguments cannot invalidate a selector into a fresh, owned
                // receiver. This access may take place inside its async task.
                format!("{lookup}.expect(\"checked receiver index\")")
            } else {
                self.fallible(format!("{lookup}.{error}"), receiver)
            }
        };
        let write = item.filter(|_| mutable).map(|item| {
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
            finish(format!(
                "({}).{accessor}({operand})",
                collection.write.as_deref().unwrap_or(&collection.read)
            ))
        });
        ReceiverPath {
            read: finish(read),
            write,
            owns_value: collection.owns_value,
        }
    }

    fn borrowed_receiver_handle(&mut self, receiver: &SyntaxNode) -> String {
        if self.is_async_mutable_capture(receiver) {
            return format!("{}.snapshot()", self.local_storage_name(receiver));
        }
        if receiver.kind == SyntaxKind::Name
            && let Some(binding) = self
                .local_typed_binding(receiver)
                .filter(|binding| binding.scope.is_some())
        {
            self.available_storage_reference(binding, receiver, false)
        } else {
            self.expression(receiver)
        }
    }

    fn borrowed_statement_owner(&self, receiver: &SyntaxNode) -> Option<String> {
        if self.is_async_mutable_capture(receiver) {
            return None;
        }
        let receiver = crate::semantics::ungrouped_expression(receiver);
        let loan = self.unit.statement_owner_loans.get(&(
            receiver.span.file,
            receiver.span.start,
            receiver.span.end,
        ))?;
        let binding = self.unit.typed_bindings.get(loan.binding_index)?;
        Some(self.available_storage_reference(binding, receiver, false))
    }

    fn guarded_receiver_parts(
        &mut self,
        receiver: &SyntaxNode,
        mutable: bool,
        scope: GuardScope,
    ) -> Option<(String, String)> {
        let (owner, message) = if matches!(
            self.value_type(receiver),
            Some(ValueType::SharedReference(_))
        ) {
            let owner = if mutable {
                self.borrowed_statement_owner(receiver)
                    .unwrap_or_else(|| format!("({}).clone()", self.expression(receiver)))
            } else {
                self.borrowed_receiver_handle(receiver)
            };
            (owner, "shared reference lock poisoned")
        } else if self.reference_uses_shared_storage(receiver) {
            let handle = if mutable {
                self.expression(receiver)
            } else {
                self.borrowed_receiver_handle(receiver)
            };
            (
                format!("({handle}).upgrade().expect(\"reference expired\")"),
                "reference lock poisoned",
            )
        } else if self.reference_backed_name(receiver).is_some() {
            let owner = if mutable {
                self.borrowed_statement_owner(receiver)
                    .unwrap_or_else(|| self.reference_storage_expression(receiver))
            } else {
                self.borrowed_receiver_handle(receiver)
            };
            (owner, "reference lock poisoned")
        } else {
            return None;
        };
        let owner_name = self.fresh_read_binding_name("owner");
        let (setup, guard) = self.capture_read_guard(
            format!("let {owner_name} = {owner}; "),
            format!("{owner_name}.lock().expect({message:?})"),
            scope,
        );
        let value = self
            .narrowed_storage_projection(receiver, &guard, mutable)
            .unwrap_or(guard);
        Some((setup, value))
    }

    fn capture_read_guard(
        &mut self,
        mut setup: String,
        guard: String,
        scope: GuardScope,
    ) -> (String, String) {
        if matches!(scope, GuardScope::Place) {
            let name = self.fresh_read_binding_name("read_guard");
            write!(setup, "let {name} = {guard}; ").expect("writing to a String cannot fail");
            (setup, name)
        } else {
            (setup, guard)
        }
    }

    pub(super) fn projected_field_place_parts(
        &mut self,
        receiver: &SyntaxNode,
        holder: &SyntaxNode,
        member: &SyntaxNode,
        mutable: bool,
        scope: GuardScope,
    ) -> Option<(String, String, bool)> {
        if !self.is_physical_field_place(receiver, holder, member) {
            return None;
        }
        let (setup, holder_value) = self.receiver_place_parts(holder, mutable, scope);
        let (value, borrowed) = self.object_field_place(holder, member, mutable, &holder_value);
        Some((setup, value, borrowed))
    }

    fn is_physical_field_place(
        &self,
        receiver: &SyntaxNode,
        holder: &SyntaxNode,
        member: &SyntaxNode,
    ) -> bool {
        Self::intrinsic_physical_field(self.receiver_value_type(holder).as_ref(), self.text(member))
            || matches!(self.receiver_value_type(holder), Some(ValueType::Object(_)))
                && !self.is_throwable_value(holder)
                && self.native_field_type(receiver).is_none_or(|field| {
                    field.has_identity_representation()
                        || matches!(field, crate::rust_interop::projection::ProjectedType::Sequence { item, .. }
                            if item.has_identity_representation())
                })
    }

    pub(super) fn object_field_place(
        &self,
        holder: &SyntaxNode,
        member: &SyntaxNode,
        mutable: bool,
        holder_value: &str,
    ) -> (String, bool) {
        let field =
            self.native_field_name(self.receiver_value_type(holder).as_ref(), self.text(member));
        let wrapped = self.wrapped_object_field(holder, self.text(member));
        let required = self.receiver_value_type(holder).is_some_and(|value| {
            matches!(value, ValueType::Object(identity) if source_field_is_required(self.package, &identity, self.text(member)))
        });
        let suffix = if mutable { "_mut" } else { "" };
        let borrow = if mutable { "as_mut" } else { "as_ref" };
        let value = match (wrapped, required) {
            (true, _) => format!("({holder_value}).terrane_field_{field}{suffix}()"),
            (false, true) => format!(
                "({holder_value}).{field}.{borrow}().expect(\"required field initialized\")"
            ),
            (false, false) => format!("({holder_value}).{field}"),
        };
        (value, wrapped || required)
    }

    pub(super) fn receiver_place_parts(
        &mut self,
        receiver: &SyntaxNode,
        mutable: bool,
        scope: GuardScope,
    ) -> (String, String) {
        if !mutable && let Some(field) = self.shared_async_view_source(receiver) {
            return self.receiver_place_parts(field, false, scope);
        }
        if !mutable && let Some(field) = self.unit.field_observations.reads.get(&receiver.span) {
            return (String::new(), format!("(*__terrane_field_{})", field.start));
        }
        if !mutable
            && receiver.kind == SyntaxKind::Name
            && let Some(identity) = self.local_binding_identity(receiver)
            && let Some((_, place)) = self
                .borrowed_receiver_overrides
                .iter()
                .rev()
                .find(|(candidate, _)| *candidate == identity)
        {
            return (String::new(), place.clone());
        }
        if receiver.kind == SyntaxKind::GroupExpression
            && let [grouped] = receiver.children.as_slice()
        {
            return self.receiver_place_parts(grouped, mutable, scope);
        }
        if !mutable && let Some(place) = self.namespace_scalar_place(receiver) {
            return (String::new(), place);
        }
        if let Some((setup, guard)) = self.static_receiver_parts(receiver) {
            return self.capture_read_guard(setup, guard, scope);
        }
        if self.shared_async_receiver && self.text(receiver) == "this" {
            return self.capture_read_guard(
                String::new(),
                "__terrane_shared_handle.lock().expect(\"shared async receiver lock poisoned\")"
                    .to_owned(),
                scope,
            );
        }
        if let Some(parts) = self.guarded_receiver_parts(receiver, mutable, scope) {
            return parts;
        }
        if let Some(guard) = self.async_mutable_capture_guard(receiver) {
            // The state instance already fixes receiver identity. In
            // expression scope, lock only where the receiver is used, after
            // selectors and arguments have been evaluated.
            let guard = if mutable && matches!(scope, GuardScope::Place) {
                format!("&mut *({guard})")
            } else {
                guard
            };
            let (setup, guard) = self.capture_read_guard(String::new(), guard, scope);
            let value = self
                .narrowed_storage_projection(receiver, &guard, mutable)
                .unwrap_or(guard);
            return (setup, value);
        }
        if receiver.kind == SyntaxKind::MemberExpression
            && let [holder, member] = receiver.children.as_slice()
            && let Some((setup, value, _)) =
                self.projected_field_place_parts(receiver, holder, member, mutable, scope)
        {
            return (setup, value);
        }
        if mutable
            && receiver.kind == SyntaxKind::IndexExpression
            && receiver.children.first().is_some_and(|collection| {
                matches!(
                    self.receiver_value_type(collection),
                    Some(ValueType::List(_) | ValueType::Map(_, _) | ValueType::UnorderedMap(_, _))
                )
            })
        {
            let address = self.mutable_reference_address_expression(receiver);
            let name = self.fresh_read_binding_name("receiver_place");
            return (format!("let {name} = {address}; "), name);
        }
        if !mutable && let Some(parts) = self.borrowed_index_place_parts(receiver) {
            return parts;
        }
        if receiver.kind != SyntaxKind::Name {
            let name = self.fresh_read_binding_name("receiver_value");
            return (
                format!(
                    "let {name} = &{}({}); ",
                    if mutable { "mut " } else { "" },
                    self.expression(receiver)
                ),
                name,
            );
        }
        (String::new(), self.named_receiver_place(receiver, mutable))
    }

    fn named_receiver_place(&mut self, receiver: &SyntaxNode, mutable: bool) -> String {
        if matches!(
            self.value_type(receiver),
            Some(ValueType::Reference(_) | ValueType::MutableReference(_))
        ) {
            self.expression(receiver)
        } else {
            self.narrowed_storage_name(receiver, false, mutable)
                .unwrap_or_else(|| {
                    self.local_typed_binding(receiver)
                        .filter(|binding| self.binding_may_be_unassigned(binding))
                        .map_or_else(
                            || self.raw_storage_name(receiver),
                            |binding| self.available_storage_reference(binding, receiver, mutable),
                        )
                })
        }
    }
    pub(super) fn borrowed_index_place_parts(
        &mut self,
        receiver: &SyntaxNode,
    ) -> Option<(String, String)> {
        let [collection, index] = receiver.children.as_slice() else {
            return None;
        };
        if receiver.kind != SyntaxKind::IndexExpression {
            return None;
        }
        let collection_type = self.receiver_value_type(collection)?;
        if matches!(
            collection_type,
            ValueType::List(_) | ValueType::Tuple(_, _) | ValueType::StringList
        ) {
            let (mut setup, collection) = self.indexed_collection_parts(
                collection,
                index,
                &collection_type,
                GuardScope::Place,
            );
            let index = self.expression_as(index, ValueType::Scalar(ScalarType::Int));
            let index = self.fallible(
                format!("terrane_collection_support::index_from_int(&({index}))"),
                receiver,
            );
            let index_name = self.fresh_read_binding_name("index");
            write!(setup, "let {index_name} = {index}; ").expect("writing to a String cannot fail");
            let place = self.fallible(
                format!("({collection}).get({index_name}).ok_or_else(|| terrane_collection_support::IndexError::from_usize({index_name}))"),
                receiver,
            );
            let reference = self.fresh_read_binding_name("index_place");
            write!(setup, "let {reference} = {place}; ").expect("writing to a String cannot fail");
            return Some((setup, reference));
        }
        if let ValueType::Map(key, _) | ValueType::UnorderedMap(key, _) = &collection_type {
            let (mut setup, collection) = self.indexed_collection_parts(
                collection,
                index,
                &collection_type,
                GuardScope::Place,
            );
            let key_value = self.expression_as(index, key.value_type());
            let key_name = self.fresh_read_binding_name("map_key");
            write!(setup, "let {key_name} = &({key_value}); ")
                .expect("writing to a String cannot fail");
            let place = self.fallible(
                format!(
                    "({collection}).get({key_name}).ok_or(terrane_collection_support::MissingKey)"
                ),
                receiver,
            );
            let reference = self.fresh_read_binding_name("index_place");
            write!(setup, "let {reference} = {place}; ").expect("writing to a String cannot fail");
            return Some((setup, reference));
        }
        None
    }

    pub(super) fn receiver_guard_expression(&mut self, receiver: &SyntaxNode) -> String {
        if let Some(storage) = self.static_storage_name(receiver) {
            return format!("{storage}.lock().expect(\"static field lock poisoned\")");
        }
        if self.shared_async_receiver && self.text(receiver) == "this" {
            return "__terrane_shared_handle.lock().expect(\"shared async receiver lock poisoned\")".to_owned();
        }
        if let Some(narrowed) = self.narrowed_storage_name(receiver, false, true) {
            return narrowed;
        }
        if receiver.kind == SyntaxKind::Name
            && let Some(binding) = self.local_typed_binding(receiver)
            && self.binding_may_be_unassigned(binding)
            && !self.reference_backed(binding)
        {
            return self.available_storage_reference(binding, receiver, true);
        }
        match self.value_type(receiver) {
            Some(ValueType::SharedReference(_)) => format!(
                "{}.lock().expect(\"shared reference lock poisoned\")",
                self.expression(receiver)
            ),
            Some(ValueType::Reference(_)) if self.reference_uses_shared_storage(receiver) => {
                let guard = "__terrane_owner.lock().expect(\"reference lock poisoned\")";
                if self.narrowed_optional_reference(receiver) {
                    format!("({guard}).as_ref().expect(\"semantic optional narrowing\")")
                } else {
                    guard.to_owned()
                }
            }
            Some(ValueType::MutableReference(_)) => self.expression(receiver),
            _ if self.reference_backed_name(receiver).is_some() => {
                let owner = if self.is_async_mutable_capture(receiver) {
                    format!("({}.snapshot())", self.local_storage_name(receiver))
                } else {
                    self.raw_storage_name(receiver)
                };
                format!("{owner}.lock().expect(\"reference lock poisoned\")")
            }
            _ => self.expression(receiver),
        }
    }

    pub(super) fn wrap_receiver_guard(
        &mut self,
        receiver: &SyntaxNode,
        expression: String,
    ) -> String {
        if self.static_storage_name(receiver).is_some()
            || !self.assignment_target && self.reference_backed_name(receiver).is_some()
            || self.is_async_mutable_capture(receiver)
                && !self.reference_uses_shared_storage(receiver)
        {
            format!("{{ let __terrane_result = {expression}; __terrane_result }}")
        } else if self.reference_uses_shared_storage(receiver) {
            format!(
                "({{ let __terrane_owner = {}.upgrade().expect(\"reference expired\"); {expression} }})",
                self.expression(receiver)
            )
        } else {
            expression
        }
    }

    pub(super) fn borrowed_expression(&mut self, node: &SyntaxNode) -> String {
        if node.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = node.children.as_slice()
            && matches!(self.value_type(receiver), Some(ValueType::Entry(_, _)))
            && matches!(self.text(member), "key" | "value")
        {
            return format!("({}).{}", self.expression(receiver), self.text(member));
        }
        self.expression(node)
    }

    pub(super) fn display_expression(&mut self, node: &SyntaxNode) -> String {
        if matches!(self.value_type(node), Some(ValueType::Descriptor(_))) {
            format!("({}).name", self.borrowed_expression(node))
        } else if matches!(
            self.value_type(node),
            Some(
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            )
        ) {
            self.receiver_expression(node)
        } else {
            self.borrowed_expression(node)
        }
    }

    pub(super) fn class_designator(&self, node: &SyntaxNode) -> Option<&DescriptorContract> {
        let node = node.type_designator_head()?;
        let name = self.text(node);
        if name == "self" {
            let identity = self.current_object.as_ref()?;
            // An inherited body keeps its lexical unit, which need not import
            // the descendant for which we are emitting the method.
            return self.package.find_nominal_descriptor(identity, |object| {
                object.identity == *identity
                    && matches!(object.kind, ObjectKind::Class | ObjectKind::Enum)
            });
        }
        if self.unit.typed_bindings.iter().rev().any(|binding| {
            binding.name == name && binding.is_visible_at(self.unit.source.id(), node.span.start)
        }) {
            return None;
        }
        self.unit.descriptors.iter().find(|object| {
            object.name == name && matches!(object.kind, ObjectKind::Class | ObjectKind::Enum)
        })
    }

    pub(super) fn static_member(&mut self, node: &SyntaxNode) -> String {
        let [receiver, member] = node.children.as_slice() else {
            return String::new();
        };
        let Some(object) = self
            .enum_designator(receiver)
            .or_else(|| self.class_designator(receiver))
        else {
            return String::new();
        };
        let member_name = self.text(member);
        if self
            .package
            .units
            .iter()
            .flat_map(|unit| &unit.source_enums)
            .any(|contract| {
                contract.identity.namespace == object.identity.namespace
                    && contract.identity.name == object.identity.name
                    && contract
                        .variants
                        .iter()
                        .any(|variant| variant.name == member_name)
            })
        {
            return format!(
                "{}::{}",
                rust_source_type_application(self.package, &object.identity),
                rust_object_name(member_name)
            );
        }
        if let Some(owner) = self
            .package
            .projection
            .native_enum(&object.identity.namespace, &object.identity.name)
            && let Some(variant) = owner.variant(member_name)
        {
            let owner = object
                .identity
                .native_projection
                .as_deref()
                .unwrap_or(&owner.item.rust_path)
                .replacen('<', "::<", 1);
            return format!("{owner}::{}", variant.name);
        }
        if let Some(constant) = self.package.projection.constant_for_native(
            &object.identity.namespace,
            &object.identity.name,
            object.identity.native_projection.as_deref(),
            member_name,
        ) {
            return constant.rust_path.clone();
        }
        if let Some(storage) = self.static_storage_name(node) {
            return format!(
                "{{ let __terrane_value = {storage}.lock().expect(\"static field lock poisoned\").clone(); __terrane_value }}"
            );
        }
        if let Some(target) = self.self_static_method_target(receiver, member, false, &[]) {
            return target;
        }
        let owner = crate::semantics::class_designator_identity(self.unit, receiver)
            .unwrap_or_else(|| object.identity.clone());
        format!(
            "{}::terrane_static_{}",
            rust_source_type_application(self.package, &owner).replacen('<', "::<", 1),
            rust_name(member_name)
        )
    }

    // Field reads borrow the indexed item even when the collection is not
    // known to be unique. Only the selected field needs a copy contract.
    fn indexed_object_field(&self, receiver: &SyntaxNode, name: &str) -> bool {
        crate::semantics::field_base(receiver).kind == SyntaxKind::IndexExpression
            && self.object_field(receiver, name)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "member lowering keeps one ordered dispatch across scalar and collection surfaces"
    )]
    pub(super) fn member(
        &mut self,
        node: &SyntaxNode,
        owned_snapshot: Option<&ValueType>,
    ) -> String {
        let [receiver, member] = node.children.as_slice() else {
            return String::new();
        };
        if let Some(field) = self.unit.field_observations.reads.get(&node.span) {
            return format!("(*__terrane_field_{})", field.start);
        }
        if let Some(view) = self
            .view_lengths
            .get(&crate::semantics::ungrouped_expression(receiver).span)
        {
            return format!(
                "terrane_int_support::Int::from(__terrane_length_{})",
                view.start
            );
        }
        let receiver_type = self.receiver_value_type(receiver);
        if self.text(member) != "type" && self.is_throwable_value(receiver) {
            let (setup, receiver) = if owned_snapshot.is_some() {
                (String::new(), self.expression(receiver))
            } else {
                self.borrowed_receiver_parts(receiver)
            };
            let value = match self.text(member) {
                "descriptor" => format!("({receiver}).descriptor_name().to_owned()"),
                "message" => format!("({receiver}).message().to_owned()"),
                "cause" => format!(
                    "({receiver}).detail.as_ref().and_then(|detail| detail.cause.as_deref()).cloned()"
                ),
                "render" => format!(
                    "std::sync::Arc::new({{ let error = ({receiver}).clone(); move || error.render() }})"
                ),
                name => {
                    unreachable!("semantic analysis admitted unknown throwable member `{name}`")
                }
            };
            return if setup.is_empty() {
                value
            } else {
                format!("{{ {setup} {value} }}")
            };
        }
        if matches!(receiver_type, Some(ValueType::DocumentDecodeOutcome(_))) {
            let receiver = self.expression(receiver);
            return match self.text(member) {
                "failed" => format!("({receiver}).diagnostics.length() != 0"),
                "value" => format!("({receiver}).value.clone()"),
                "diagnostics" => format!("({receiver}).diagnostics.clone()"),
                name => unreachable!(
                    "semantic analysis admitted unknown document outcome member `{name}`"
                ),
            };
        }
        if receiver_type == Some(ValueType::DocumentDiagnostic) {
            let receiver = self.expression(receiver);
            return match self.text(member) {
                "path" => format!("({receiver}).path.clone()"),
                "expected" => format!("({receiver}).expected.clone()"),
                "actual-kind" => format!("({receiver}).actual_kind.clone()"),
                "reason" => format!("({receiver}).reason.to_owned()"),
                "message" => format!("({receiver}).message.clone()"),
                "source" => format!("({receiver}).source.clone()"),
                "field-source" => format!("({receiver}).field_source.clone()"),
                name => unreachable!(
                    "semantic analysis admitted unknown document diagnostic member `{name}`"
                ),
            };
        }
        let declared_object_member = match &receiver_type {
            Some(ValueType::Object(identity)) => {
                object_member_type(self.unit, identity, self.text(member), false).is_some()
            }
            _ => false,
        };
        if self.text(member) == "type" && !declared_object_member {
            let value_type = self
                .value_type(receiver)
                .expect("type reflection requires a known receiver type");
            let descriptor = self.descriptor_expression(&value_type);
            let receiver = self.expression(receiver);
            return format!("{{ let _ = &({receiver}); {descriptor} }}");
        }
        if let Some(ValueType::Descriptor(identity)) = &receiver_type {
            let float_scalar =
                descriptor_contract_by_identity(self.unit, identity).and_then(|contract| {
                    match contract.builtin {
                        Some(BuiltinDescriptor::Scalar(
                            scalar @ (ScalarType::Float32 | ScalarType::Float64),
                        )) => Some(scalar),
                        _ => None,
                    }
                });
            if let Some(scalar) = float_scalar {
                let rust_type = rust_type(scalar);
                let value = match self.text(member) {
                    "radix" => Some(format!(
                        "terrane_int_support::Int::from(i128::from({rust_type}::RADIX))"
                    )),
                    "significand-digits" => Some(format!(
                        "terrane_int_support::Int::from(i128::from({rust_type}::MANTISSA_DIGITS))"
                    )),
                    "epsilon" => Some(format!("{rust_type}::EPSILON")),
                    "minimum-positive-normal" => Some(format!("{rust_type}::MIN_POSITIVE")),
                    "minimum-positive-subnormal" => Some(format!("{rust_type}::from_bits(1)")),
                    "minimum" => Some(format!("{rust_type}::MIN")),
                    "maximum" => Some(format!("{rust_type}::MAX")),
                    _ => None,
                };
                if let Some(value) = value {
                    let receiver = self.expression(receiver);
                    return format!("{{ let _ = &({receiver}); {value} }}");
                }
            }
            let receiver = self.expression(receiver);
            return match self.text(member) {
                "name" => format!("({receiver}).name.to_owned()"),
                "kind" => format!("({receiver}).kind.to_owned()"),
                "identity" => format!("({receiver}).identity.to_owned()"),
                "inherently-identity-bearing" => {
                    format!("({receiver}).inherently_identity_bearing")
                }
                "field-count" => {
                    format!("terrane_int_support::Int::from(({receiver}).fields.len() as i128)")
                }
                "field-names" => format!(
                    "({receiver}).fields.iter().map(|field| field.name.to_owned()).collect::<Vec<String>>()"
                ),
                "field-external-names" => format!(
                    "({receiver}).fields.iter().map(|field| field.external_name.to_owned()).collect::<Vec<String>>()"
                ),
                "field-defaulted" => format!(
                    "terrane_collection_support::List::new(({receiver}).fields.iter().map(|field| field.defaulted).collect::<Vec<bool>>())"
                ),
                "field-optional" => format!(
                    "terrane_collection_support::List::new(({receiver}).fields.iter().map(|field| field.optional).collect::<Vec<bool>>())"
                ),
                "field-secret" => format!(
                    "terrane_collection_support::List::new(({receiver}).fields.iter().map(|field| field.secret).collect::<Vec<bool>>())"
                ),
                _ => String::new(),
            };
        }
        if matches!(
            receiver_type,
            Some(ValueType::Function(..) | ValueType::AsyncFunction(..))
        ) && matches!(
            self.text(member),
            "contracts"
                | "throwable-contract"
                | "escaping-throwables"
                | "invocation-mode"
                | "exact-invocation-mode"
        ) {
            let Some(
                ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects),
            ) = receiver_type.as_ref()
            else {
                unreachable!("callable reflection requires callable effects");
            };
            let reflected = match self.text(member) {
                "escaping-throwables" => effects
                    .escaping
                    .iter()
                    .map(|identity| {
                        identity
                            .rsplit_once("::")
                            .map_or(identity.as_str(), |(_, name)| name)
                    })
                    .collect::<Vec<_>>()
                    .join("|"),
                "throwable-contract" => effects
                    .upper_bound
                    .as_deref()
                    .map_or_default(ToString::to_string),
                "invocation-mode" => effects.modes.written.reflection_name().to_owned(),
                "exact-invocation-mode" => effects.modes.exact.reflection_name().to_owned(),
                _ if effects.requires_throwing_abi() => "throws".to_owned(),
                _ => String::new(),
            };
            return format!(
                "{{ let _ = {}; {:?}.to_owned() }}",
                self.expression(receiver),
                reflected
            );
        }
        if let Some(ValueType::TaskOutcome(_)) = &receiver_type {
            let receiver = self.expression(receiver);
            return match self.text(member) {
                "completed" => format!("({receiver}).completed"),
                "cancelled" => format!("({receiver}).cancelled"),
                "value" => format!("({receiver}).value.clone()"),
                "error" => format!("({receiver}).error"),
                _ => String::new(),
            };
        }
        if matches!(receiver_type, Some(ValueType::IterationStep(_))) {
            let receiver = self.expression(receiver);
            return match self.text(member) {
                "item" => format!(
                    "matches!(&({receiver}), terrane_collection_support::IterationStep::Item(_))"
                ),
                "end" => format!(
                    "matches!(&({receiver}), terrane_collection_support::IterationStep::End)"
                ),
                "value" => format!(
                    "match &({receiver}) {{ terrane_collection_support::IterationStep::Item(value) => Some(value.clone()), terrane_collection_support::IterationStep::End => None }}"
                ),
                _ => unreachable!("semantic analysis admitted unknown iteration step member"),
            };
        }
        if matches!(
            receiver_type,
            Some(
                ValueType::PlatformOpenResult
                    | ValueType::PlatformReadResult
                    | ValueType::PlatformWriteResult
                    | ValueType::PlatformUnitResult
            )
        ) {
            let receiver = self.expression(receiver);
            return match self.text(member) {
                "handle" | "data" | "completed" | "message" => {
                    format!("({receiver}).{}.clone()", self.text(member))
                }
                "error-kind" => format!("({receiver}).error_kind.to_owned()"),
                name => format!("({receiver}).{name}"),
            };
        }
        if let Some(length) =
            self.direct_string_view_length(receiver, receiver_type.clone(), member)
        {
            return length;
        }
        let required_field = receiver_type
            .as_ref()
            .and_then(|value_type| match value_type {
                ValueType::Object(identity) => Some(identity),
                _ => None,
            })
            .is_some_and(|identity| {
                source_field_is_required(self.package, identity, self.text(member))
            });
        let required_field_type = receiver_type
            .as_ref()
            .and_then(|value_type| match value_type {
                ValueType::Object(identity) => {
                    object_member_type(self.unit, identity, self.text(member), false)
                }
                _ => None,
            });
        let required_field_copy = required_field_type.as_ref().is_some_and(rust_value_is_copy);
        let explicit_field_move = required_field && self.moves_member(node);
        let wrapped_field = self.wrapped_object_field(receiver, self.text(member));
        let indexed_field =
            !self.assignment_target && self.indexed_object_field(receiver, self.text(member));
        if (matches!(
            self.value_type(receiver),
            Some(
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            )
        ) || self.reference_backed_name(receiver).is_some()
            || self.shared_async_receiver && self.text(receiver) == "this"
            || self.static_storage_name(receiver).is_some()
            || indexed_field)
            && matches!(receiver_type, Some(ValueType::Object(_)))
        {
            let conversion = self
                .native_field_type(node)
                .filter(|field| !field.has_identity_representation());
            let indexed_field_type = (indexed_field && conversion.is_none())
                .then(|| self.value_type(node))
                .flatten();
            let owned_snapshot = if !self.assignment_target && !explicit_field_move {
                owned_snapshot
                    .or(required_field_type.as_ref())
                    .or(indexed_field_type.as_ref())
            } else {
                owned_snapshot
            };
            let (guard_setup, guard) = if explicit_field_move {
                self.receiver_place_parts(receiver, true, GuardScope::Expression)
            } else if indexed_field {
                self.borrowed_receiver_parts(receiver)
            } else {
                (String::new(), self.receiver_guard_expression(receiver))
            };
            let field = self.native_field_name(receiver_type.as_ref(), self.text(member));
            let copy_suffix = if owned_snapshot.is_some() {
                ""
            } else {
                ".clone()"
            };
            let access = if self.assignment_target && !required_field && !wrapped_field {
                format!("({guard}).{field}")
            } else if required_field {
                if wrapped_field && required_field_copy {
                    format!("*({guard}).terrane_field_{field}()")
                } else if wrapped_field {
                    format!("({guard}).terrane_field_{field}()")
                } else if required_field_copy {
                    format!("*({guard}).{field}.as_ref().expect(\"required field initialized\")")
                } else if explicit_field_move {
                    format!("({guard}).{field}.take().expect(\"required field initialized\")")
                } else {
                    format!("({guard}).{field}.as_ref().expect(\"required field initialized\")")
                }
            } else if wrapped_field {
                format!("({guard}).terrane_field_{field}(){copy_suffix}")
            } else if conversion.is_some() {
                format!("({guard}).{field}")
            } else {
                format!("({guard}).{field}{copy_suffix}")
            };
            let access = if let Some(projected) = conversion {
                self.native_field_result(node, &access, &projected)
            } else {
                access
            };
            let access = if let Some(value_type) = owned_snapshot {
                if rust_value_is_copy(value_type) {
                    // Wrapped getters return &T; required Copy slots above
                    // have already been dereferenced.
                    if wrapped_field && !required_field {
                        format!("*({access})")
                    } else {
                        access
                    }
                } else if let ValueType::Object(identity) = value_type
                    && self.object_requires_separation(identity)
                {
                    format!("({access}).terrane_separate()")
                } else {
                    format!("({access}).clone()")
                }
            } else {
                access
            };
            let access = if indexed_field {
                access
            } else {
                self.wrap_receiver_guard(receiver, access)
            };
            if self.assignment_target {
                return access;
            }
            return if guard_setup.is_empty() {
                format!("({{ let __terrane_snapshot = {access}; __terrane_snapshot }})")
            } else {
                format!("{{ {guard_setup} let __terrane_snapshot = {access}; __terrane_snapshot }}")
            };
        }
        let receiver_node = receiver;
        let member_name = self.text(member);
        let callable_length = member_name == "length"
            && matches!(
                self.value_type(node),
                Some(ValueType::Function(..) | ValueType::AsyncFunction(..))
            );
        if member_name == "length"
            && !callable_length
            && !self.assignment_target
            && receiver_type.as_ref().is_some_and(Self::length_yields_int)
            && self
                .native_field_type(crate::semantics::ungrouped_expression(receiver_node))
                .is_none_or(|field| field.has_identity_representation())
        {
            // Collection length only observes storage. In particular, do not
            // snapshot a generic field through a shared async receiver: that
            // would require Clone even when length itself has no such bound.
            let (setup, place) = if let Some(name) = self.borrowed_key_name(receiver_node) {
                (String::new(), name.to_owned())
            } else {
                self.receiver_place_parts(receiver_node, false, GuardScope::Place)
            };
            let length = format!("terrane_int_support::Int::from(({place}).length())");
            return if setup.is_empty() {
                length
            } else {
                format!("{{ {setup}{length} }}")
            };
        }
        let observation_source = match (member_name, &receiver_type) {
            ("start" | "end", Some(ValueType::TextRangeView(_))) => {
                // A range view is represented by its source range. Borrow it
                // for a boundary read without changing standalone view values.
                let view = crate::semantics::ungrouped_expression(receiver_node);
                match view.children.as_slice() {
                    [source, axis]
                        if view.kind == SyntaxKind::MemberExpression
                            && matches!(self.text(axis), "bytes" | "scalars" | "graphemes")
                            && self.receiver_value_type(source) == Some(ValueType::TextRange) =>
                    {
                        Some(source)
                    }
                    _ => None,
                }
            }
            ("text", Some(ValueType::TextRange))
            | ("bytes" | "scalars" | "graphemes", Some(ValueType::Scalar(ScalarType::String)))
            | ("key" | "value", Some(ValueType::Entry(_, _)))
            | ("mantissa" | "exponent", Some(ValueType::FloatDecomposition(_))) => {
                Some(receiver_node)
            }
            ("length", Some(ty))
                if !callable_length
                    && (Self::length_yields_int(ty)
                        || matches!(
                            ty,
                            ValueType::Scalar(ScalarType::Bytes | ScalarType::String)
                                | ValueType::StringView(_)
                                | ValueType::StringList
                                | ValueType::TextRangeList
                        )) =>
            {
                Some(receiver_node)
            }
            (name, Some(ValueType::Scalar(ScalarType::Float32 | ScalarType::Float64)))
                if float_member_contract(name)
                    .is_some_and(|contract| contract.parameters.is_none()) =>
            {
                Some(receiver_node)
            }
            _ => None,
        };
        let receiver = if explicit_field_move && required_field {
            let (setup, place) =
                self.receiver_place_parts(receiver_node, true, GuardScope::Expression);
            if setup.is_empty() {
                place
            } else {
                format!("{{ {setup}{place} }}")
            }
        } else if !self.assignment_target
            && let Some(place) = observation_source.and_then(|source| {
                self.namespace_scalar_place(source)
                    .or_else(|| self.plain_reference_receiver_place(source))
                    .or_else(|| self.observed_field_place(source))
            })
        {
            place
        } else {
            self.receiver_expression(receiver_node)
        };
        if callable_length {
            return format!("({receiver}).length");
        }
        match self.text(member) {
            "bytes" if receiver_type == Some(ValueType::Scalar(ScalarType::String)) => {
                format!("({receiver}).as_bytes().to_vec()")
            }
            "scalars" if receiver_type == Some(ValueType::Scalar(ScalarType::String)) => {
                format!("({receiver}).chars().map(|value| value.to_string()).collect::<Vec<_>>()")
            }
            "graphemes" if receiver_type == Some(ValueType::Scalar(ScalarType::String)) => {
                format!("terrane_string_support::graphemes(&({receiver})).collect::<Vec<_>>()")
            }
            "text" if receiver_type == Some(ValueType::TextRange) => {
                format!("({receiver}).text().to_owned()")
            }
            "bytes" | "scalars" | "graphemes" if receiver_type == Some(ValueType::TextRange) => {
                receiver
            }
            boundary @ ("start" | "end")
                if matches!(receiver_type, Some(ValueType::TextRangeView(_))) =>
            {
                let method = match (receiver_type, boundary) {
                    (
                        Some(ValueType::TextRangeView(crate::semantics::TextUnit::Bytes)),
                        "start",
                    ) => "byte_start",
                    (Some(ValueType::TextRangeView(crate::semantics::TextUnit::Bytes)), "end") => {
                        "byte_end"
                    }
                    (
                        Some(ValueType::TextRangeView(crate::semantics::TextUnit::Scalars)),
                        "start",
                    ) => "scalar_start",
                    (
                        Some(ValueType::TextRangeView(crate::semantics::TextUnit::Scalars)),
                        "end",
                    ) => "scalar_end",
                    (
                        Some(ValueType::TextRangeView(crate::semantics::TextUnit::Graphemes)),
                        "start",
                    ) => "grapheme_start",
                    (
                        Some(ValueType::TextRangeView(crate::semantics::TextUnit::Graphemes)),
                        "end",
                    ) => "grapheme_end",
                    _ => unreachable!("semantic analysis validated text-range boundary"),
                };
                format!("terrane_int_support::Int::from(({receiver}).{method}() as i128)")
            }
            "length" => match &receiver_type {
                Some(
                    ValueType::StringView(crate::semantics::TextUnit::Bytes)
                    | ValueType::Scalar(ScalarType::Bytes),
                ) => {
                    format!("({receiver}).len() as i128")
                }
                Some(
                    ValueType::StringView(
                        crate::semantics::TextUnit::Scalars | crate::semantics::TextUnit::Graphemes,
                    )
                    | ValueType::StringList
                    | ValueType::TextRangeList,
                ) => format!("({receiver}).len() as i128"),
                Some(receiver_type) if Self::length_yields_int(receiver_type) => {
                    format!("terrane_int_support::Int::from(({receiver}).length())")
                }
                _ => format!("terrane_string_support::length(&{receiver}) as i128"),
            },
            "key" if matches!(receiver_type, Some(ValueType::Entry(_, _))) => {
                format!("({receiver}).key.clone()")
            }
            "value" if matches!(receiver_type, Some(ValueType::Entry(_, _))) => {
                format!("({receiver}).value.clone()")
            }
            name @ ("mantissa" | "exponent")
                if matches!(receiver_type, Some(ValueType::FloatDecomposition(_))) =>
            {
                format!("({receiver}).{name}")
            }
            name if matches!(
                receiver_type,
                Some(ValueType::Scalar(ScalarType::Float32 | ScalarType::Float64))
            ) && float_member_contract(name)
                .is_some_and(|contract| contract.parameters.is_none()) =>
            {
                let operation = float_member_contract(name)
                    .expect("validated floating property")
                    .operation;
                match operation {
                    FloatMemberOperation::Finite => format!("({receiver}).is_finite()"),
                    FloatMemberOperation::Infinite => format!("({receiver}).is_infinite()"),
                    FloatMemberOperation::NotANumber => format!("({receiver}).is_nan()"),
                    FloatMemberOperation::NegativeSign => {
                        format!("({receiver}).is_sign_negative()")
                    }
                    FloatMemberOperation::Zero => format!("({receiver}) == 0.0"),
                    FloatMemberOperation::Normal => format!("({receiver}).is_normal()"),
                    FloatMemberOperation::Subnormal => format!("({receiver}).is_subnormal()"),
                    _ => unreachable!("callable floating member used as a property"),
                }
            }
            name if wrapped_field && required_field && required_field_copy => {
                format!("*({receiver}).terrane_field_{}()", rust_name(name))
            }
            name if wrapped_field && required_field && explicit_field_move => {
                let name = rust_name(name);
                let receiver = self.mutable_receiver_expression(receiver_node);
                format!(
                    "({receiver}).terrane_field_{name}_slot_mut().take().expect(\"required field initialized\")"
                )
            }
            name if wrapped_field && required_field => {
                let access = format!("({receiver}).terrane_field_{}()", rust_name(name));
                if owned_snapshot.is_some() && !explicit_field_move {
                    format!("({access}).clone()")
                } else {
                    access
                }
            }
            name if wrapped_field => {
                format!("({receiver}).terrane_field_{}().clone()", rust_name(name))
            }
            name => {
                let field = self.native_field_name(receiver_type.as_ref(), name);
                let access = if required_field && !self.assignment_target {
                    let required_access = format!(
                        "({receiver}).{field}.as_ref().expect(\"required field initialized\")"
                    );
                    if required_field_copy {
                        format!("*{required_access}")
                    } else if explicit_field_move {
                        format!(
                            "({receiver}).{field}.take().expect(\"required field initialized\")"
                        )
                    } else {
                        required_access
                    }
                } else {
                    format!("{receiver}.{field}")
                };
                let access = if owned_snapshot.is_some()
                    && required_field
                    && !explicit_field_move
                    && matches!(
                        required_field_type,
                        Some(ValueType::Function(..) | ValueType::AsyncFunction(..))
                    ) {
                    format!("({access}).clone()")
                } else {
                    access
                };
                if !self.assignment_target
                    && let Some(projected) = self.native_field_type(node)
                    && !projected.has_identity_representation()
                {
                    self.native_field_result(node, &access, &projected)
                } else {
                    access
                }
            }
        }
    }

    pub(super) fn member_materializes_owned_value(&self, node: &SyntaxNode) -> bool {
        if self.moves_member(node) {
            return true;
        }
        let [receiver, member] = node.children.as_slice() else {
            return false;
        };
        let name = self.text(member);
        match self.receiver_value_type(receiver) {
            Some(
                ValueType::PlatformOpenResult
                | ValueType::PlatformReadResult
                | ValueType::PlatformWriteResult
                | ValueType::PlatformUnitResult,
            ) => matches!(
                name,
                "handle" | "data" | "completed" | "message" | "error-kind"
            ),
            Some(ValueType::DocumentDecodeOutcome(_)) => matches!(name, "value" | "diagnostics"),
            Some(ValueType::DocumentDiagnostic) => true,
            Some(ValueType::TextRange) => name == "text",
            Some(ValueType::Entry(_, _)) => matches!(name, "key" | "value"),
            Some(ValueType::Object(_)) if self.is_throwable_value(receiver) => {
                matches!(name, "descriptor" | "message" | "cause" | "render")
            }
            Some(ValueType::Object(identity)) => {
                if self.indexed_object_field(receiver, name) {
                    return true;
                }
                self.value_type(node) == Some(ValueType::Scalar(ScalarType::Int))
                    && !source_field_is_required(self.package, &identity, name)
                    && (self.shared_async_receiver && self.text(receiver) == "this"
                        || self.static_storage_name(receiver).is_some()
                        || self.reference_backed_name(receiver).is_some()
                        || self.wrapped_object_field(receiver, name)
                        || matches!(
                            self.value_type(receiver),
                            Some(
                                ValueType::Reference(_)
                                    | ValueType::MutableReference(_)
                                    | ValueType::SharedReference(_)
                            )
                        ))
            }
            _ => false,
        }
    }

    fn intrinsic_physical_field(receiver: Option<&ValueType>, name: &str) -> bool {
        receiver.is_some_and(|receiver| {
            matches!(
                receiver,
                ValueType::PlatformOpenResult
                    | ValueType::PlatformReadResult
                    | ValueType::PlatformWriteResult
                    | ValueType::PlatformUnitResult
            ) && crate::semantics::platform_result_member_type(receiver, name).is_some()
        })
    }

    pub(super) fn native_field_type(
        &self,
        node: &SyntaxNode,
    ) -> Option<crate::rust_interop::projection::ProjectedType> {
        if node.kind != SyntaxKind::MemberExpression {
            return None;
        }
        let [receiver, member] = node.children.as_slice() else {
            return None;
        };
        let ValueType::Object(identity) = self.receiver_value_type(receiver)? else {
            return None;
        };
        crate::semantics::projected_stored_field_type(self.package, &identity, self.text(member))
    }

    fn native_field_result(
        &self,
        node: &SyntaxNode,
        value: &str,
        ty: &crate::rust_interop::projection::ProjectedType,
    ) -> String {
        if self.value_type(node).is_some_and(|value_type| {
            crate::semantics::value_type_contains_nonclone_foreign(self.unit, &value_type)
        }) {
            projected_result_expression(value, ty)
        } else {
            Self::borrowed_field_result(&format!("&({value})"), ty)
        }
    }

    fn borrowed_field_result(
        reference: &str,
        ty: &crate::rust_interop::projection::ProjectedType,
    ) -> String {
        use crate::rust_interop::projection::ProjectedType;
        match ty {
            ProjectedType::Sequence { item, .. } => {
                let converted = Self::borrowed_field_result("__terrane_field_item", item);
                format!(
                    "terrane_collection_support::List::new(({reference}).iter().map(|__terrane_field_item| {converted}).collect())"
                )
            }
            ProjectedType::Optional(item) => {
                let converted = Self::borrowed_field_result("__terrane_field_item", item);
                format!("({reference}).as_ref().map(|__terrane_field_item| {converted})")
            }
            ProjectedType::Bool
            | ProjectedType::Int
            | ProjectedType::RustInt(_)
            | ProjectedType::FixedInt(_)
            | ProjectedType::Float32
            | ProjectedType::Float
            | ProjectedType::Char
            | ProjectedType::None => projected_result_expression(&format!("(*({reference}))"), ty),
            _ => projected_result_expression(&format!("(*({reference})).clone()"), ty),
        }
    }

    pub(super) fn native_field_name(
        &self,
        receiver_type: Option<&ValueType>,
        name: &str,
    ) -> String {
        if let Some(ValueType::Object(identity)) = receiver_type
            && let Some(record) = self
                .package
                .projection
                .native_record(&identity.namespace, &identity.name)
            && record.storage
                == crate::rust_interop::projection::native_nominals::RecordStorage::Native
            && let Some(field) = record.field(name)
        {
            return crate::rust_ir::native_member_name(&field.rust_name).into_owned();
        }
        rust_name(name)
    }

    pub(super) fn float_call(
        &self,
        float_type: ScalarType,
        operation: &str,
        receiver: &str,
        arguments: &[String],
        node: &SyntaxNode,
    ) -> Option<String> {
        let contract = float_member_contract(operation)?;
        (contract.parameters?.len() == arguments.len()).then_some(())?;
        let rust_type = match float_type {
            ScalarType::Float32 => "f32",
            ScalarType::Float64 => "f64",
            _ => unreachable!("float members require a float receiver"),
        };
        if let Some(method) = float_target_method(contract.operation) {
            return Some(if let Some(argument) = arguments.first() {
                format!("({receiver}).{method}({argument})")
            } else {
                format!("({receiver}).{method}()")
            });
        }
        let call = match contract.operation {
            FloatMemberOperation::SineCosine => format!(
                "{{ let terrane_sine_cosine = ({receiver}).sin_cos(); \
                 terrane_collection_support::Tuple::new(vec![\
                 terrane_sine_cosine.0, terrane_sine_cosine.1]) }}"
            ),
            operation @ (FloatMemberOperation::Round
            | FloatMemberOperation::Floor
            | FloatMemberOperation::Ceiling
            | FloatMemberOperation::Truncate) => {
                let helper = if float_type == ScalarType::Float32 {
                    "rounded_f32"
                } else {
                    "rounded_f64"
                };
                let mode = match operation {
                    FloatMemberOperation::Round => "TiesEven",
                    FloatMemberOperation::Floor => "Floor",
                    FloatMemberOperation::Ceiling => "Ceiling",
                    FloatMemberOperation::Truncate => "Truncate",
                    _ => unreachable!(),
                };
                self.fallible(
                    format!(
                        "terrane_int_support::{helper}({receiver}, \
                         terrane_int_support::FloatRounding::{mode})"
                    ),
                    node,
                )
            }
            FloatMemberOperation::FractionalPart => format!(
                "{{ let terrane_receiver: {rust_type} = {receiver}; \
                 let terrane_fraction = terrane_receiver.fract(); \
                 if terrane_fraction == 0.0 {{ \
                 0.0_{rust_type}.copysign(terrane_receiver) \
                 }} else {{ terrane_fraction }} }}"
            ),
            FloatMemberOperation::Clamp => {
                float_clamp_call(rust_type, receiver, &arguments[0], &arguments[1])
            }
            FloatMemberOperation::Decompose => {
                let helper = if float_type == ScalarType::Float32 {
                    "decompose_f32"
                } else {
                    "decompose_f64"
                };
                format!("terrane_scalar_support::{helper}({receiver})")
            }
            FloatMemberOperation::ScaleBinary => {
                let helper = if float_type == ScalarType::Float32 {
                    "scale_binary_f32"
                } else {
                    "scale_binary_f64"
                };
                format!(
                    "terrane_scalar_support::{helper}({receiver}, {})",
                    arguments[0]
                )
            }
            operation @ (FloatMemberOperation::Minimum | FloatMemberOperation::Maximum) => {
                float_extreme_call(rust_type, operation, receiver, &arguments[0])
            }
            FloatMemberOperation::MultiplyAdd => {
                format!("({receiver}).mul_add({}, {})", arguments[0], arguments[1])
            }
            FloatMemberOperation::Finite
            | FloatMemberOperation::Infinite
            | FloatMemberOperation::NotANumber
            | FloatMemberOperation::NegativeSign
            | FloatMemberOperation::Zero
            | FloatMemberOperation::Normal
            | FloatMemberOperation::Subnormal => return None,
            _ => unreachable!("direct floating operation bypasses structured lowering"),
        };
        Some(call)
    }
}
