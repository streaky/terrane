//! Shared invocation pipeline after builtin/intrinsic dispatch. Source calls take the
//! same ordering path, without a projected ABI or a native completion boundary.
use super::{
    InvocationSite, NativeBridgeCall,
    construct::{StructConstruction, macro_invocation},
    inputs::{OperandAbi, PreparedInputs},
    result::{CallSetup, Completion, MacroCompletion},
    target::{CallableField, InvocationTarget, TargetContext},
};
use crate::lowering::prelude::*;
use crate::rust_interop::projection::native_nominals::RecordStorage;

impl Emitter<'_> {
    #[expect(
        clippy::too_many_lines,
        reason = "sequence the selected ABI, ordered operands, target, invocation and completion"
    )]
    pub(in crate::lowering::emitter) fn emit_invocation(
        &mut self,
        site: &InvocationSite<'_>,
        bridge: &NativeBridgeCall<'_>,
        argument_values: Vec<&SyntaxNode>,
        argument_first: bool,
    ) -> String {
        let InvocationSite {
            node,
            callee,
            source_callee,
            ..
        } = *site;
        let is_unsafe = bridge.is_unsafe;
        let native_macro =
            crate::semantics::projected_macro_for_call(self.package, self.unit, callee).map(
                |item| {
                    self.package
                        .projection
                        .bind_macro(item)
                        .expect("macro binding checked before lowering")
                },
            );
        let native_macro_path = native_macro.map(terrane_interface_ir::BoundMacro::path);
        let macro_completion = native_macro.map(|binding| {
            // A jointly proven graph needs no conversion Result in an abort build.
            if self.package.profile.panic == crate::package::PanicProfile::Abort
                && (bridge.selection.is_some_and(|s| {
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
        let specialization = bridge.selection;
        let projected_operation = bridge.instantiated_operation(self, source_callee);
        let projected_function = projected_operation.as_deref();
        let mut projected_parameters = projected_function.map(|function| {
            std::borrow::Cow::Borrowed(
                specialization.map_or(function.parameters.as_slice(), |plan| {
                    plan.projected_parameters.as_slice()
                }),
            )
        });
        let projected_interface_dispatch = self.interface_call_dispatch(callee);
        let callable_field = if self.callable_static_field(callee) {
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
        let checked_native = bridge.checked_contract.is_some();
        let legacy_contract = if native_macro_path.is_some() || checked_native {
            None
        } else {
            crate::semantics::selected_callable_contract(self.package, self.unit, node, is_unsafe)
                .or_else(|| self.contract_for_call(callee, is_unsafe).cloned())
        }
        .map(|mut contract| {
            if let Some(canonical) = self
                .package
                .units
                .iter()
                .filter(|owner| owner.source.id() == contract.span.file)
                .flat_map(|unit| &unit.functions)
                .find(|function| function.span == contract.span)
            {
                for (parameter, current) in
                    contract.parameters.iter_mut().zip(&canonical.parameters)
                {
                    parameter.mutable = current.mutable;
                }
            }
            contract.throws = contract.throws || self.trait_dispatch_throws(callee, &contract);
            contract
        });
        let contract = bridge.checked_contract.or(legacy_contract.as_ref());
        let native_struct = (callee.kind == SyntaxKind::ConstructionExpression)
            .then(|| {
                let designator = callee.children.first()?;
                let object = self.class_designator(designator)?;
                let ValueType::Object(identity) = self.value_type(node)? else {
                    return None;
                };
                (identity.namespace == object.identity.namespace
                    && identity.name == object.identity.name
                    && identity.is_unsafe == object.identity.is_unsafe)
                    .then(|| {
                        self.package
                            .projection
                            .native_record(&object.identity.namespace, &object.identity.name)
                    })
                    .flatten()
            })
            .flatten();
        let native_struct_view =
            native_struct.map(|record| record.storage == RecordStorage::BorrowedView);
        if projected_parameters.is_none()
            && native_struct_view == Some(false)
            && let Some(record) = native_struct
        {
            projected_parameters = Some(std::borrow::Cow::Owned(
                record
                    .fields
                    .iter()
                    .map(
                        |field| crate::rust_interop::projection::ProjectedParameter {
                            name: field.name.clone(),
                            ty: field.ty.clone(),
                            borrow_lifetime: None,
                            borrowed: false,
                            mutable_borrow: false,
                            borrowed_str: false,
                            generic_parameter: None,
                            generic_bounds: Vec::new(),
                            generic_interface: None,
                            associated_type: None,
                        },
                    )
                    .collect(),
            ));
        }
        let region_producer = self.native_producer(node.span);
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
            native_conversion_inputs,
            native_field_values,
            native_field_converted,
            shared_async_receiver,
            guarded_method_receiver,
            native_owned_argument_future,
        } = self.prepare_invocation_inputs(
            site,
            &OperandAbi {
                projected_function,
                projected_parameters: projected_parameters.as_deref(),
                specialization,
                contract,
                struct_fields: native_struct.map(|record| record.fields),
                native_struct_view,
                projected_interface_dispatch,
            },
            argument_values,
            argument_first,
            native_macro.is_some(),
            region_producer,
        );
        self.try_completion = caller_try_completion;
        self.propagate_errors = caller_propagate_errors;
        let joined_async = contract
            .is_none()
            .then(|| self.joined_async_callable_invocation(callee, &values))
            .flatten();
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
                    native_macro_path,
                    callable_field,
                    operation: bridge.operation,
                    projected_function,
                    target_path: bridge.target_path,
                    specialization,
                    shared_async_receiver: shared_async_receiver.is_some(),
                    guarded_method_receiver: guarded_method_receiver.as_ref(),
                    native_owned_argument_future,
                },
                &mut shared_argument_setup,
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
        let mut ordered_native_inputs = String::new();
        for (name, expression) in native_conversion_inputs {
            let setup = if checked_native {
                &mut ordered_native_inputs
            } else {
                &mut native_input_setup
            };
            writeln!(setup, "let {name} = {expression};").expect("writing cannot fail");
        }
        if checked_native {
            ordered_native_inputs.push_str(&native_input_setup);
            native_input_setup = ordered_native_inputs;
        }
        if projected_function.is_some_and(|function| function.scoped_await.is_some())
            && self.package.profile.panic != crate::package::PanicProfile::Abort
        {
            // The native invocation catcher owns the loan, not its lender.
            let receiver = &mut values[0];
            write!(
                native_input_setup,
                "let __terrane_scoped_await_receiver = {receiver}; "
            )
            .expect("String output");
            "__terrane_scoped_await_receiver".clone_into(receiver);
        }
        let callable_type = self.value_type(callee);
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
            && crate::lowering::borrowed_input_callable::AsyncLoanAbi::new(
                self.package,
                parameters,
                result,
                effects,
            )
            .is_some_and(|abi| abi.has_witness())
        {
            values.push("None".to_owned());
        }
        let call = if let Some(joined) = joined_async {
            joined
        } else if let Some(record) = native_struct {
            self.render_struct_invocation(
                site,
                &StructConstruction {
                    fields: record.fields,
                    native_path: record.rust_path,
                    borrowed_view: record.storage != RecordStorage::Native,
                    native_struct_view: native_struct_view == Some(true),
                    ordered_fields: native_field_values
                        .as_deref()
                        .expect("checked native record operands"),
                    converted_fields: &native_field_converted,
                },
                contract.expect("native record has a checked constructor"),
                &name,
            )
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
        } else if let Some(binding) = native_macro {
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
                contract,
                projected_function,
                binding_target: bridge.target_path,
                specialization,
                native_struct_view,
                native_macro: macro_completion,
                callable_field,
                projected_interface_dispatch,
                uses_direct_native_receiver,
                producer: region_producer
                    .then(|| projected_function.expect("planned native producer")),
                native_owned_argument_future,
            },
            CallSetup {
                guard: guarded_method_receiver.map(|(setup, _)| setup),
                arguments: shared_argument_setup,
                receiver: native_receiver_setup,
                inputs: native_input_setup,
            },
            name,
            &values,
            call,
        )
    }
}
