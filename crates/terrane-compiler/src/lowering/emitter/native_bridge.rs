//! Connect a projected operation and its checked ABI to its lexical lowering region.
mod construct;
mod inputs;
mod invocation;
mod result;
mod target;

use std::fmt::Write as _;

use terrane_interface_ir::{
    Receiver as PublicReceiver,
    native::{ArgumentConversion, NativeBinding, NativeTarget, ResultConversion},
};

use super::Emitter;
use crate::{
    ScalarType,
    lowering::helpers::rust_name,
    rust_interop::projection::Receiver,
    semantics::{ObjectIdentity, ValueType},
    syntax::{SyntaxKind, SyntaxNode},
};

pub(super) struct InvocationSite<'a> {
    pub(super) node: &'a SyntaxNode,
    pub(super) source_callee: &'a SyntaxNode,
    pub(super) callee: &'a SyntaxNode,
    pub(super) arguments: &'a SyntaxNode,
    pub(super) source_method_application: Option<&'a SyntaxNode>,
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
                .unit
                .checked_invocation_at(call.span)
                .is_some_and(|operation| {
                    operation.receiver == Some(Receiver::Borrow)
                        && operation.immediate()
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

    /// Evaluate the receiver's selectors and each supplied argument in source
    /// order. Only the invocation may borrow the place or catch a native panic.
    pub(super) fn scalar_method(
        &mut self,
        node: &SyntaxNode,
        callee: &SyntaxNode,
        arguments: &SyntaxNode,
        binding: &NativeBinding,
        operands: &[(usize, ScalarType)],
    ) -> String {
        let NativeTarget::InherentMethod { owner, name } = binding.target() else {
            unreachable!("checked scalar receiver")
        };
        let mutable = binding.receiver() == PublicReceiver::Mutable;
        let mode = if mutable {
            Receiver::MutableBorrow
        } else {
            Receiver::Borrow
        };
        let receiver = &callee.children[0];
        let region = self.receiver_region(callee, Some(mode), false);
        let (mut setup, place) = if region.is_some() {
            // A lending producer belongs to the invocation, after conversions
            // and inside the same panic boundary as its terminal.
            (String::new(), None)
        } else {
            let staged = self.stage_receiver(receiver, mutable);
            (staged.setup, Some(staged.place))
        };
        for (argument, &(slot, ty)) in arguments.children.iter().zip(operands) {
            let value = argument.children.last().unwrap_or(argument);
            let expression = self.expression_as(value, ValueType::Scalar(ty));
            let expression = match binding.arguments()[slot] {
                ArgumentConversion::Identity => expression,
                ArgumentConversion::CheckedInteger(integer) => self.fallible(
                    format!(
                        "terrane_int_support::coerce::<{}>(&({expression}))",
                        integer.rust_name()
                    ),
                    value,
                ),
            };
            write!(setup, "let __terrane_arg_{slot} = {expression}; ").unwrap();
        }
        let mut call = if let Some(region) = region {
            self.native_regions.push(region);
            let value = self.native_receiver_expression(receiver, mutable);
            format!("({value}).{}(", rust_name(name))
        } else {
            format!("__terrane_receiver.{}(", rust_name(name))
        };
        for slot in 0..operands.len() {
            write!(call, "__terrane_arg_{slot},").unwrap();
        }
        call.push(')');
        if self.package.profile.panic != crate::package::PanicProfile::Abort {
            let (origin, member) =
                crate::rust_ir::rust_callable_origin(&format!("{owner}::{name}"))
                    .expect("checked native method has a qualified owner");
            let dependency = self
                .package
                .projection
                .package_for_rust_crate(&origin)
                .unwrap_or(&origin);
            call = self.fallible(
                format!("std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {call})).map_err(|payload| crate::__terrane_dependency_panic(payload, {dependency:?}, {member:?}))"),
                node,
            );
        }
        if let Some(place) = place {
            // A field getter or index can borrow through a temporary guard.
            // Keep it alive through the call, but acquire it only after the
            // operands and outside the dependency's panic boundary.
            let borrow = if mutable { "&mut" } else { "&" };
            call = format!("match {borrow} ({place}) {{ __terrane_receiver => {call} }}");
        } else {
            call = self.finish_native_region(call);
        }
        if self.discarded_call == Some(node.span) && binding.result() != ResultConversion::Unit {
            return format!("{{ {setup}let _ = {call}; }}");
        }
        if let ResultConversion::WidenInteger(integer) = binding.result() {
            call = if integer.rust_name().starts_with('u') {
                format!("terrane_int_support::Int::from_u128(({call}) as u128)")
            } else {
                format!("terrane_int_support::Int::from(({call}) as i128)")
            };
        }
        format!("{{ {setup}{call} }}")
    }
}
