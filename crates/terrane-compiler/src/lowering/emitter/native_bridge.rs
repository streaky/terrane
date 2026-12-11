//! Connect a projected operation and its checked ABI to its lexical lowering region.
mod construct;
mod inputs;
mod invocation;
mod result;
mod target;

use std::borrow::Cow;

use super::Emitter;
use crate::{
    rust_interop::projection::{ProjectedFunction, instantiate_receiver_lifetimes},
    semantics::{FunctionContract, ObjectIdentity, ProjectedCallSpecialization, ValueType},
    syntax::{SyntaxNode, call_is_unsafe},
};

pub(super) struct InvocationSite<'a> {
    pub(super) node: &'a SyntaxNode,
    pub(super) source_callee: &'a SyntaxNode,
    pub(super) callee: &'a SyntaxNode,
    pub(super) arguments: &'a SyntaxNode,
    pub(super) source_method_application: Option<&'a SyntaxNode>,
}

pub(super) struct NativeBridgeCall<'a> {
    pub(super) operation: Option<&'a ProjectedFunction>,
    pub(super) selection: Option<&'a ProjectedCallSpecialization>,
    checked_contract: Option<&'a FunctionContract>,
    target_path: Option<&'a str>,
    is_unsafe: bool,
}

impl Emitter<'_> {
    fn projected_receiver_identity(&self, receiver: &SyntaxNode) -> Option<ObjectIdentity> {
        self.class_designator(receiver)
            .map(|object| object.identity.clone())
            .or_else(|| match self.value_type(receiver)? {
                ValueType::Object(identity) => Some(identity),
                ValueType::Reference(item)
                | ValueType::MutableReference(item)
                | ValueType::SharedReference(item) => match item.value_type() {
                    ValueType::Object(identity)
                    | ValueType::InvocationScopedNative {
                        family: identity, ..
                    } => Some(identity),
                    _ => None,
                },
                ValueType::InvocationScopedNative { family, .. } => Some(family),
                _ => None,
            })
    }

    /// Observe native text or bytes before the caller's existing loan ends.
    /// A shared handle may need a lexical guard and cannot use this path.
    pub(super) fn lower_borrowed_native_leaf(
        &mut self,
        subject: &SyntaxNode,
        leaf: &crate::rust_interop::projection::ProjectedType,
    ) -> Option<String> {
        use crate::rust_interop::projection::Receiver;
        use crate::syntax::SyntaxKind;

        let call = crate::semantics::ungrouped_expression(subject);
        let [callee, arguments] = call.children.as_slice() else {
            return None;
        };
        if call.kind != SyntaxKind::CallExpression || !arguments.children.is_empty() {
            return None;
        }
        let callee = callee.type_designator_head()?;
        let receiver = crate::semantics::ungrouped_expression(callee.children.first()?);
        if callee.kind != SyntaxKind::MemberExpression
            || receiver.kind != SyntaxKind::Name
            || !matches!(self.value_type(receiver), Some(ValueType::Reference(_)))
            || !self
                .projected_function_for_call(callee, call_is_unsafe(call))
                .is_some_and(|operation| {
                    operation.receiver == Some(Receiver::Borrow)
                        && !operation.is_async
                        && !operation.into_future
                        && operation.chain_role.is_none()
                        && &operation.result == leaf
                })
        {
            return None;
        }
        let previous = self.borrowed_native_leaf_exit.replace(call.span);
        let native = self.expression(call);
        self.borrowed_native_leaf_exit = previous;
        Some(native)
    }

    pub(super) fn lower_bridge_call(&mut self, node: &SyntaxNode, argument_first: bool) -> String {
        let [callee, _] = node.children.as_slice() else {
            return String::new();
        };
        let producer = (!argument_first)
            .then(|| self.native_regions.last()?.producer(node.span))
            .flatten();
        if let Some(binding) = producer.and_then(|p| p.staged.as_ref()) {
            return binding.clone();
        }
        let is_unsafe = call_is_unsafe(node) || call_is_unsafe(callee);
        let key = (node.span.file, node.span.start, node.span.end);
        let checked = self.unit.checked_native_call_at(node.span);
        let fallback = if checked.is_none() && producer.is_none() {
            self.bound_projected_function_for_call(callee, is_unsafe)
        } else {
            None
        };
        let operation = checked
            .map(|checked| checked.operation.as_ref())
            .or_else(|| producer.map(|producer| producer.operation))
            .or_else(|| fallback.map(|binding| binding.operation.as_ref()));
        let checked_contract = checked.and_then(|checked| checked.scalar_contract.as_ref());
        let plan = NativeBridgeCall {
            operation,
            is_unsafe,
            checked_contract,
            target_path: checked
                .and_then(|checked| checked.target_path.as_deref())
                .or_else(|| {
                    fallback.and_then(|binding| binding.target_path.map(std::sync::Arc::as_ref))
                }),
            selection: if checked_contract.is_none() {
                self.unit.projected_call_specializations.get(&key)
            } else {
                None
            },
        };
        let region = if argument_first || producer.is_some() || checked_contract.is_some() {
            None
        } else {
            operation.and_then(|op| self.plan_native_region(callee, op))
        };
        let has_region = region.is_some();
        if let Some(region) = region {
            self.native_regions.push(region);
        }
        let result = self.call_with_order(node, argument_first, &plan);
        if has_region {
            self.finish_native_region(result)
        } else {
            result
        }
    }
}

impl<'a> NativeBridgeCall<'a> {
    pub(super) fn instantiated_operation(
        &self,
        emitter: &Emitter<'_>,
        callee: &SyntaxNode,
    ) -> Option<Cow<'a, ProjectedFunction>> {
        let function = self.operation?;
        let receiver = callee
            .children
            .first()
            .and_then(|r| emitter.receiver_value_type(r));
        let Some(ValueType::InvocationScopedNative { rust_type, .. }) = receiver else {
            return Some(Cow::Borrowed(function));
        };
        let arguments = self
            .selection
            .into_iter()
            .flat_map(|s| &s.substitutions)
            .map(|(name, ty)| (name.clone(), ty.rust_type()))
            .collect();
        Some(
            instantiate_receiver_lifetimes(function, &rust_type, &arguments)
                .expect("analyzed native receiver lifetime instantiation"),
        )
    }
}
