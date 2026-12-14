//! Connect a projected operation and its checked ABI to its lexical lowering region.
mod construct;
mod inputs;
mod invocation;
mod result;
mod target;

use std::{borrow::Cow, fmt::Write as _};

use terrane_interface_ir::{
    Receiver as PublicReceiver,
    native::{ArgumentConversion, NativeBinding, NativeTarget},
};

use super::Emitter;
use crate::{
    ScalarType,
    checked_program::expr::CheckedCall,
    lowering::helpers::rust_name,
    rust_interop::projection::{ProjectedFunction, Receiver, instantiate_receiver_lifetimes},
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
                .checked_projected_call_at(call.span)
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
        let chained = region.is_some();
        let mut call = if let Some(region) = region {
            self.native_regions.push(region);
            let value = self.native_receiver_expression(receiver, mutable);
            format!("({value}).{}(", rust_name(name))
        } else {
            let borrow = if mutable { "&mut" } else { "&" };
            let place = place.expect("staged receiver");
            write!(setup, "let __terrane_receiver = {borrow} ({place}); ").unwrap();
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
        if chained {
            call = self.finish_native_region(call);
        }
        format!("{{ {setup}{call} }}")
    }
}

impl<'a> CheckedCall<'_, 'a> {
    pub(super) fn instantiated_operation(
        &self,
        emitter: &Emitter<'_>,
        callee: &SyntaxNode,
    ) -> Option<Cow<'a, ProjectedFunction>> {
        let function = self.native?.projected()?;
        let receiver = callee
            .children
            .first()
            .and_then(|r| emitter.receiver_value_type(r));
        let Some(ValueType::InvocationScopedNative { rust_type, .. }) = receiver else {
            return Some(Cow::Borrowed(function));
        };
        let arguments = self
            .specialization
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
