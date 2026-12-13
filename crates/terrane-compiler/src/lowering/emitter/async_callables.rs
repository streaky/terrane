use super::super::prelude::*;
use crate::lowering::borrowed_input_callable::AsyncLoanAbi;

impl Emitter<'_> {
    fn async_callable_arms(
        &self,
        node: &SyntaxNode,
        moved: bool,
        operands: Option<(&str, &str)>,
        mut render_arm: impl FnMut(AsyncLoanAbi<'_>) -> String,
    ) -> Option<String> {
        let reachable = self.unit.async_callable_joined_reads.get(&node.span)?;
        let binding = self.local_typed_binding(node)?;
        let ValueType::Union(arms) = self.unit.flow_binding_types.get(&binding.span)? else {
            return None;
        };
        let name = union_type_name(binding);
        let storage = if moved {
            self.owned_storage_value(node)
        } else {
            self.available_storage_reference(binding, node, false)
        };
        let mut output = if let Some((values, _)) = operands {
            format!("(match ({storage}, ({values})) {{ ")
        } else {
            format!("(match {storage} {{ ")
        };
        for &index in reachable {
            let ValueType::AsyncFunction(parameters, result, _, effects) = &arms[index] else {
                unreachable!("async callable storage arm must be callable");
            };
            let abi = AsyncLoanAbi::new(self.package, parameters, result, effects)
                .expect("planned async callable arm must have an invocation ABI");
            let variant = format!("{name}::Arm{index}(callable)");
            let pattern = if let Some((_, arguments)) = operands {
                format!("({variant}, ({arguments}))")
            } else {
                variant
            };
            write!(output, "{pattern} => {}, ", render_arm(abi)).expect("writing to String");
        }
        if reachable.len() < arms.len() {
            output.push_str("_ => unreachable!(\"flow-proven async callable origin\"), ");
        }
        output.push_str("})");
        Some(output)
    }

    pub(super) fn joined_async_callable_value(
        &self,
        node: &SyntaxNode,
        moved: bool,
    ) -> Option<String> {
        if !self
            .unit
            .async_callable_joined_reads
            .contains_key(&node.span)
        {
            return None;
        }
        let ValueType::AsyncFunction(parameters, result, transferability, effects) =
            self.value_type(node)?
        else {
            return None;
        };
        let abi = AsyncLoanAbi::new(self.package, &parameters, &result, &effects)?;
        let ty = abi.rust_type(
            self.package,
            &parameters,
            &result,
            transferability,
            &effects,
        );
        self.async_callable_arms(node, moved, None, |source| {
            let capture = if moved {
                "callable"
            } else {
                "callable.clone()"
            };
            if source == abi {
                capture.to_owned()
            } else {
                let adapter = abi.forwarding_closure(
                    &ty,
                    parameters.len(),
                    &source,
                    false,
                    effects.requires_throwing_abi(),
                    || rust_element_type(self.package, result.clone()),
                );
                format!("{{ let callable = {capture}; {adapter} }}")
            }
        })
    }

    pub(super) fn joined_async_callable_invocation(
        &self,
        callee: &SyntaxNode,
        values: &[String],
    ) -> Option<String> {
        let node = crate::semantics::ungrouped_expression(callee);
        let moved = node.unary_operator_text(self.source.text()) == Some("move");
        let operand = if moved {
            crate::semantics::ungrouped_expression(node.children.last()?)
        } else {
            node
        };
        if !self
            .unit
            .async_callable_joined_reads
            .contains_key(&operand.span)
        {
            return None;
        }
        let ValueType::AsyncFunction(parameters, result, _, effects) = self.value_type(operand)?
        else {
            return None;
        };
        let destination = AsyncLoanAbi::new(self.package, &parameters, &result, &effects)?;
        // Evaluate each actual exactly once, after evaluating the target and
        // outside the match arms. Only the selected carrier is invoked.
        let mut arguments = String::new();
        let mut operands = String::new();
        for (index, value) in values.iter().enumerate() {
            write!(arguments, "__terrane_argument_{index}, ").expect("writing to String");
            operands.push_str(value);
            operands.push_str(", ");
        }
        self.async_callable_arms(operand, moved, Some((&operands, &arguments)), |abi| {
            let witness = if abi.has_witness() { "None" } else { "" };
            destination.adapt_future(
                format!("callable({arguments}{witness})"),
                &abi,
                false,
                effects.requires_throwing_abi(),
                || rust_element_type(self.package, result.clone()),
            )
        })
    }
}
