use super::super::prelude::*;
use crate::lowering::borrowed_input_callable::AsyncLoanAbi;

impl Emitter<'_> {
    /// Render a widening adapter for the value named `callable`.
    pub(super) fn async_callable_adapter(
        &self,
        destination: &ValueType,
        source: &ValueType,
    ) -> Option<String> {
        let (
            ValueType::AsyncFunction(parameters, result, transfer, effects),
            ValueType::AsyncFunction(
                source_parameters,
                source_result,
                source_transfer,
                source_effects,
            ),
        ) = (destination, source)
        else {
            return None;
        };
        let abi = AsyncLoanAbi::new(self.package, parameters, result, effects)?;
        let source_abi = AsyncLoanAbi::new(
            self.package,
            source_parameters,
            source_result,
            source_effects,
        )?;
        let widen_throws =
            effects.requires_throwing_abi() && !source_effects.requires_throwing_abi();
        if !widen_throws
            && abi == source_abi
            && future_send_bound(*transfer) == future_send_bound(*source_transfer)
        {
            return None;
        }
        let ty = abi.rust_type(self.package, parameters, result, *transfer, effects);
        Some(abi.forwarding_closure(
            &ty,
            parameters.len(),
            &source_abi,
            widen_throws,
            effects.requires_throwing_abi(),
            || rust_element_type(self.package, result.clone()),
        ))
    }

    pub(super) fn widen_async_callable_collection(
        &mut self,
        node: &SyntaxNode,
        destination: &ValueType,
    ) -> Option<String> {
        let dest_item = match destination {
            ValueType::List(item)
            | ValueType::Tuple(item, _)
            | ValueType::Entry(_, item)
            | ValueType::Map(_, item)
            | ValueType::UnorderedMap(_, item) => item.value_type_ref(),
            _ => return None,
        };
        if !matches!(dest_item, ValueType::AsyncFunction(..)) {
            return None;
        }
        let source = self.value_type(node)?;
        let (source_item, constructor) = match (destination, &source) {
            (ValueType::List(_), ValueType::List(item)) => (item, "List"),
            (ValueType::Tuple(..), ValueType::Tuple(item, _)) => (item, "Tuple"),
            (ValueType::Entry(key, _), ValueType::Entry(source_key, item)) if key == source_key => {
                (item, "Entry")
            }
            (ValueType::Map(key, _), ValueType::Map(source_key, item)) if key == source_key => {
                (item, "Map")
            }
            (ValueType::UnorderedMap(key, _), ValueType::UnorderedMap(source_key, item))
                if key == source_key =>
            {
                (item, "UnorderedMap")
            }
            _ => return None,
        };
        let adapter = self.async_callable_adapter(dest_item, source_item.value_type_ref())?;
        let value = self.expression_as(node, source);
        // A literal is destination-typed when constructed. Only an existing
        // value with a different element ABI needs to rebuild its carrier.
        match constructor {
            "Entry" => Some(format!(
                "{{ let entry = {value}; let callable = entry.value; terrane_collection_support::Entry::new(entry.key, {adapter}) }}"
            )),
            "List" | "Tuple" => Some(format!(
                "terrane_collection_support::{constructor}::new(({value}).into_vec().into_iter().map(|callable| {adapter}).collect())"
            )),
            _ => Some(format!(
                "terrane_collection_support::{constructor}::new(({value}).into_iter().map(|(key, callable)| terrane_collection_support::Entry::new(key, {adapter})).collect())"
            )),
        }
    }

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
