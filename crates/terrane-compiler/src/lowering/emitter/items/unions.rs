use std::fmt::Write as _;

use crate::{
    ScalarType,
    lowering::{
        emitter::Emitter,
        helpers::{rust_value_type, union_type_name},
    },
    semantics::{TypedBinding, ValueType, contextual_constant, is_numeric},
    syntax::SyntaxNode,
};

fn async_lenders(ty: &ValueType) -> Option<&[usize]> {
    let ValueType::AsyncFunction(_, _, _, effects) = ty else {
        return None;
    };
    effects.async_result_lenders.as_deref()
}

fn async_callable_arms(arms: &[ValueType]) -> bool {
    arms.iter().all(|arm| async_lenders(arm).is_some())
}

impl Emitter<'_> {
    pub(in crate::lowering::emitter) fn flow_binding_type(
        &self,
        binding: &TypedBinding,
    ) -> ValueType {
        self.unit
            .flow_binding_types
            .get(&binding.span)
            .cloned()
            .unwrap_or_else(|| binding.value_type.clone())
    }

    pub(in crate::lowering::emitter) fn union_binding(
        &self,
        node: &SyntaxNode,
    ) -> Option<TypedBinding> {
        self.local_typed_binding(node)
            .filter(|binding| {
                !binding.destination_arms.is_empty()
                    || matches!(self.flow_binding_type(binding), ValueType::Union(_))
            })
            .cloned()
            .map(|mut binding| {
                binding.value_type = self.flow_binding_type(&binding);
                binding
            })
    }

    pub(in crate::lowering::emitter) fn union_arms(
        &self,
        binding: &TypedBinding,
    ) -> Vec<ValueType> {
        if let ValueType::Union(arms) = self.flow_binding_type(binding) {
            arms
        } else {
            binding
                .destination_arms
                .iter()
                .copied()
                .map(ValueType::Scalar)
                .collect()
        }
    }

    pub(in crate::lowering::emitter) fn union_value(
        &mut self,
        binding: &TypedBinding,
        value: &SyntaxNode,
    ) -> String {
        let arms = self.union_arms(binding);
        let actual = self.value_type(value);
        if let Some(ValueType::Union(source_arms)) = &actual
            && let Some(source) = self.union_binding(value)
        {
            let source_name = union_type_name(&source);
            let destination_name = union_type_name(binding);
            let storage = self.available_storage_reference(&source, value, false);
            let mut result = format!("match ({storage}).clone() {{ ");
            for (index, arm) in source_arms.iter().enumerate() {
                let destination = arms
                    .iter()
                    .position(|candidate| candidate == arm)
                    .expect("validated local union destination");
                write!(result, "{source_name}::Arm{index}(value) => {destination_name}::Arm{destination}(value), ")
                    .expect("writing to a String cannot fail");
            }
            result.push('}');
            return result;
        }
        let selected = actual
            .as_ref()
            .and_then(|actual| arms.iter().find(|arm| *arm == actual))
            .cloned()
            .or_else(|| {
                let lenders = actual.as_ref().and_then(async_lenders)?;
                arms.iter()
                    .find(|arm| async_lenders(arm) == Some(lenders))
                    .cloned()
            })
            .or_else(|| {
                // Function-owned storage may span several typed declarations. Contextual
                // literals (for example an empty list) take the active declaration's
                // type, not the union of every value stored in the slot.
                arms.iter().find(|arm| *arm == &binding.value_type).cloned()
            })
            .or_else(|| {
                let actual_scalar = actual.and_then(|actual| match actual {
                    ValueType::Scalar(scalar) => Some(scalar),
                    _ => None,
                });
                arms.iter().find_map(|arm| {
                    let ValueType::Scalar(scalar) = arm else {
                        return None;
                    };
                    (contextual_constant(self.source, value, *scalar).is_some()
                        || actual_scalar
                            .is_some_and(|actual| is_numeric(actual) && is_numeric(*scalar)))
                    .then(|| arm.clone())
                })
            })
            .expect("validated union destination");
        let index = arms
            .iter()
            .position(|arm| *arm == selected)
            .expect("selected union arm belongs to destination");
        format!(
            "{}::Arm{index}({})",
            union_type_name(binding),
            self.expression_as(value, selected)
        )
    }

    pub(in crate::lowering::emitter) fn union_storage_type(
        &self,
        binding: &TypedBinding,
        flow_type: &ValueType,
    ) -> String {
        let name = union_type_name(binding);
        if let ValueType::Union(arms) = flow_type
            && async_callable_arms(arms)
        {
            let types = arms
                .iter()
                .map(|arm| rust_value_type(self.package, arm.clone()))
                .collect::<Vec<_>>()
                .join(", ");
            format!("{name}<{types}>")
        } else {
            name
        }
    }

    pub(in crate::lowering::emitter) fn emit_union_types(&mut self) {
        let mut emitted = std::collections::BTreeSet::new();
        let unit = self.unit;
        for binding in &unit.typed_bindings {
            if binding.destination_arms.is_empty()
                && !matches!(self.flow_binding_type(binding), ValueType::Union(_))
            {
                continue;
            }
            let name = union_type_name(binding);
            if !emitted.insert(name.clone()) {
                continue;
            }
            let arms = self.union_arms(binding);
            if async_callable_arms(&arms) {
                // The payload types bind their own lifetimes and can mention
                // type parameters of the enclosing source function.
                let parameters = (0..arms.len())
                    .map(|index| format!("A{index}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                self.line("#[allow(dead_code)]");
                self.line("#[derive(Clone)]");
                self.line(&format!("enum {name}<{parameters}> {{"));
                self.indent += 1;
                for index in 0..arms.len() {
                    self.line(&format!("Arm{index}(A{index}),"));
                }
                self.indent -= 1;
                self.line("}");
                continue;
            }
            let arm_types = arms
                .iter()
                .map(|arm| rust_value_type(self.package, arm.clone()))
                .collect::<Vec<_>>();
            let borrowed = arm_types.iter().any(|arm| arm.contains('&'));
            let lifetime = if borrowed { "<'a>" } else { "" };
            self.line("#[allow(dead_code)]");
            if !arms.iter().any(|arm| self.value_type_owns_resource(arm)) {
                self.line("#[derive(Clone)]");
            }
            self.line(&format!("enum {name}{lifetime} {{"));
            self.indent += 1;
            for (index, arm) in arm_types.iter().enumerate() {
                let arm = if borrowed {
                    std::borrow::Cow::Owned(arm.replace('&', "&'a "))
                } else {
                    std::borrow::Cow::Borrowed(arm.as_str())
                };
                self.line(&format!("Arm{index}({arm}),"));
            }
            self.indent -= 1;
            self.line("}");
            let printable = |arm: &ValueType| {
                matches!(arm, ValueType::Scalar(scalar) if *scalar != ScalarType::Bytes)
                    || matches!(arm, ValueType::StringView(_))
            };
            if arms.iter().any(printable) {
                self.line(&format!(
                    "impl{lifetime} terrane_scalar_support::ScalarDisplay for {name}{lifetime} {{"
                ));
                self.indent += 1;
                self.line("fn write_scalar(&self, output: &mut String) {");
                self.indent += 1;
                self.line("match self {");
                self.indent += 1;
                for (index, arm) in arms.iter().enumerate() {
                    if printable(arm) {
                        self.line(&format!(
                            "Self::Arm{index}(value) => terrane_scalar_support::ScalarDisplay::write_scalar(value, output),"
                        ));
                    } else {
                        self.line(&format!(
                            "Self::Arm{index}(_) => unreachable!(\"semantic display refinement excludes this union arm\"),"
                        ));
                    }
                }
                self.indent -= 1;
                self.line("}");
                self.indent -= 1;
                self.line("}");
                self.indent -= 1;
                self.line("}");
            }
        }
    }
}
