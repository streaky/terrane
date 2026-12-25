//! Shared invocation pipeline after builtin/intrinsic dispatch. Source calls take the
//! same ordering path, without a projected ABI or a native completion boundary.
use super::{
    InvocationSite,
    construct::macro_invocation,
    inputs::PreparedInputs,
    result::{CallSetup, Completion, MacroCompletion},
    target::{CallableField, InvocationTarget, TargetContext},
};
use crate::checked_program::expr::CheckedCall;
use crate::lowering::prelude::*;

impl Emitter<'_> {
    #[expect(
        clippy::too_many_lines,
        reason = "sequence the selected ABI, ordered operands, target, invocation and completion"
    )]
    pub(in crate::lowering::emitter) fn emit_invocation(
        &mut self,
        site: &InvocationSite<'_>,
        checked: CheckedCall<'_, '_>,
        argument_values: Vec<&SyntaxNode>,
        argument_first: bool,
    ) -> String {
        let InvocationSite { node, callee, .. } = *site;
        let contract = checked.contract();
        let specialization = checked.specialization;
        let projected_function = checked.native.and_then(|native| native.invocation());
        let native_macro_path = match checked.native {
            Some(crate::semantics::CheckedNativeCall::Macro(path)) => Some(path.as_ref()),
            _ => None,
        };
        let macro_completion = native_macro_path.map(|binding| {
            // A jointly proven graph needs no conversion Result in an abort build.
            if self.package.profile.panic == crate::package::PanicProfile::Abort
                && (specialization.is_some_and(|s| {
                    matches!(
                        s.value_type,
                        ValueType::InvocationScopedNative { concrete: true, .. }
                    )
                }) || self.unit.invocation_scoped_result_at(node.span).is_some())
            {
                MacroCompletion::Inline
            } else {
                MacroCompletion::ForeignResult {
                    binding,
                    propagate_operands: self.try_completion || self.propagate_errors,
                }
            }
        });
        let record = checked.record_owner().and_then(|owner| {
            self.package
                .projection
                .native_record(&owner.namespace, &owner.name)
                .map(|binding| (owner, binding))
        });
        let projected_interface_dispatch = matches!(
            checked.native,
            Some(crate::semantics::CheckedNativeCall::Protocol(_))
        );
        let callable_field = if self.unit.static_access(callee).is_some() {
            Some(CallableField::Static)
        } else if callee.kind == SyntaxKind::MemberExpression
            && matches!(
                callee.children.as_slice(),
                [receiver, member] if self.callable_object_field(receiver, self.text(member))
            )
        {
            Some(CallableField::Instance)
        } else {
            None
        };
        let operand_result = matches!(
            macro_completion,
            Some(MacroCompletion::ForeignResult {
                propagate_operands: true,
                ..
            })
        );
        let caller_try_completion = self.try_completion;
        let caller_propagate_errors = self.propagate_errors;
        if operand_result {
            // These expressions stay inside the macro expansion, so their
            // errors must exit its Result closure, not the caller's try block.
            self.try_completion = false;
            self.propagate_errors = true;
        }
        let PreparedInputs {
            mut values,
            mut shared_argument_setup,
            shared_async_receiver,
            guarded_method_receiver,
            native_owned_argument_future,
        } = self.prepare_invocation_inputs(
            site,
            checked,
            record.map(|(_, binding)| binding),
            argument_values,
            argument_first,
            projected_interface_dispatch,
        );
        self.try_completion = caller_try_completion;
        self.propagate_errors = caller_propagate_errors;
        if let Some((owner, binding)) = record {
            let result = self.render_struct_invocation(node, owner, binding, &values);
            return Self::render_native_region(&shared_argument_setup, result);
        }
        let joined_async = contract
            .is_none()
            .then(|| self.joined_async_callable_invocation(callee, &values))
            .flatten();
        // A staged receiver precedes the source-ordered operand stream. Do
        // not split conversions and loan setup into independently ordered lists.
        let mut native_arguments = if projected_function.is_some() && !argument_first {
            std::mem::take(&mut shared_argument_setup)
        } else {
            String::new()
        };
        let InvocationTarget {
            name,
            mut native_input_setup,
            native_receiver_setup,
            native_member_receiver,
            owns_async_receiver,
        } = if joined_async.is_some() {
            InvocationTarget {
                name: String::new(),
                native_input_setup: String::new(),
                native_receiver_setup: String::new(),
                native_member_receiver: None,
                owns_async_receiver: false,
            }
        } else {
            self.invocation_target(
                site,
                &TargetContext {
                    contract,
                    dependency_contract: checked.dependency_contract,
                    native_macro_path,
                    callable_field,
                    projected_function,
                    specialization,
                    shared_async_receiver: shared_async_receiver.is_some(),
                    guarded_method_receiver: guarded_method_receiver.as_ref(),
                    native_owned_argument_future,
                },
                &mut shared_argument_setup,
                &mut native_arguments,
            )
        };
        if let Some(handle_setup) = &shared_async_receiver {
            values.insert(0, "__terrane_shared_call_handle".to_owned());
            shared_argument_setup.insert_str(0, handle_setup);
        }
        let uses_direct_native_receiver = native_member_receiver.is_some();
        if let Some(receiver) = native_member_receiver {
            values.insert(0, receiver);
        }
        if native_input_setup.is_empty() {
            native_input_setup = native_arguments;
        } else {
            native_input_setup.push_str(&native_arguments);
        }
        let callable_type = (contract.is_none() || callable_field.is_some())
            .then(|| self.value_type(callee))
            .flatten();
        let callable_mode = callable_type
            .as_ref()
            .and_then(|value_type| match value_type {
                ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
                    Some(effects.modes.written)
                }
                _ => None,
            });
        if joined_async.is_none()
            && (contract.is_none() || callable_field.is_some())
            && let Some(ValueType::AsyncFunction(parameters, result, _, effects)) = &callable_type
            && let Some(witness) = crate::lowering::borrowed_input_callable::AsyncLoanAbi::new(
                self.package,
                parameters,
                result,
                effects,
            )
            .and_then(|abi| abi.witness())
        {
            values.push(witness.to_owned());
        }
        let call = if let Some(joined) = joined_async {
            joined
        } else if (contract.is_none() || callable_field.is_some())
            && matches!(
                callable_mode,
                Some(InvocationMode::Mutable | InvocationMode::Consuming)
            )
        {
            let arguments = match values.as_slice() {
                [] => "()".to_owned(),
                [value] => format!("({value},)"),
                _ => format!("({})", values.join(", ")),
            };
            format!("{name}.call({arguments})")
        } else if let Some(binding) = native_macro_path {
            macro_invocation(
                binding,
                &values,
                &specialization
                    .expect("macro result destination is proven")
                    .projected_result,
            )
        } else {
            format!("{name}({})", values.join(", "))
        };
        let call = if owns_async_receiver {
            // The owner and explicit operands were evaluated in the caller.
            // Move those values into the task before constructing its loan.
            format!("async move {{ {call}.await }}")
        } else {
            call
        };
        self.complete_invocation(
            site,
            &Completion {
                checked: &checked,
                native_macro: macro_completion,
                callable_field,
                projected_interface_dispatch,
                uses_direct_native_receiver,
                native_owned_argument_future,
            },
            CallSetup {
                guard: guarded_method_receiver.map(|(setup, _)| setup),
                arguments: shared_argument_setup,
                receiver: native_receiver_setup,
                inputs: native_input_setup,
            },
            &values,
            call,
        )
    }
}
