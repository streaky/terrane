use terrane_interface_ir::{BoundMacro, MacroOperand};
use terrane_ir_interop::public_bindings::ExpressionMacro;

use super::prelude::*;
use crate::rust_interop::projection::{ProjectedParameter, ProjectedType};

pub(crate) type NestedMacroInputs =
    std::collections::BTreeMap<(u32, usize, usize), Vec<ProjectedParameter>>;

pub(super) fn macro_parameters(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    arguments: &SyntaxNode,
    binding: BoundMacro<'_>,
    joint_graph: bool,
) -> Result<(Vec<ProjectedParameter>, Option<Box<NestedMacroInputs>>), SemanticFailure> {
    fn check(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        arguments: &SyntaxNode,
        binding: BoundMacro<'_>,
        joint_graph: bool,
        nested: &mut NestedMacroInputs,
    ) -> Result<Vec<ProjectedParameter>, SemanticFailure> {
        arguments
            .children
            .iter()
            .enumerate()
            .map(|(index, argument)| {
                let value =
                    super::ungrouped_expression(argument.children.last().unwrap_or(argument));
                let parameter = macro_argument(package, unit, value, index, joint_graph, binding)?;
                if value.kind == SyntaxKind::CallExpression
                    && let [callee, arguments] = value.children.as_slice()
                    && let Some(item) = projected_macro_for_call(package, unit, callee)
                {
                    let binding = macro_binding(package, unit, item, value.span)?;
                    let inputs = check(package, unit, arguments, binding, joint_graph, nested)?;
                    nested.insert((value.span.file, value.span.start, value.span.end), inputs);
                }
                Ok(parameter)
            })
            .collect()
    }

    let mut nested = NestedMacroInputs::new();
    let inputs = check(package, unit, arguments, binding, joint_graph, &mut nested)?;
    Ok((inputs, (!nested.is_empty()).then(|| Box::new(nested))))
}

pub(super) fn macro_binding<'p>(
    package: &'p SemanticPackage,
    unit: &SemanticUnit,
    item: &crate::rust_interop::projection::ProjectedItem,
    span: crate::source::Span,
) -> Result<BoundMacro<'p>, SemanticFailure> {
    package.projection.bind_macro(item).map_err(|error| {
        failure(
            &unit.source,
            "T0119",
            format!("cannot invoke native macro `{}`: {error}", item.name),
            span,
        )
    })
}

fn macro_argument(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    index: usize,
    joint_native_graph: bool,
    binding: BoundMacro<'_>,
) -> Result<ProjectedParameter, SemanticFailure> {
    let mut value = value;
    while value.kind == SyntaxKind::GroupExpression && value.children.len() == 1 {
        value = &value.children[0];
    }
    let call = (value.kind == SyntaxKind::CallExpression)
        .then_some(value.children.first())
        .flatten();
    let nested_macro =
        call.is_some_and(|callee| projected_macro_for_call(package, unit, callee).is_some());
    let native_producer = || {
        call.and_then(|callee| {
            projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(value))
        })
        .is_some_and(|function| {
            matches!(function.result, ProjectedType::InvocationScoped { .. })
                || matches!(
                    function.chain_role,
                    Some(
                        crate::rust_interop::projection::ChainRole::Root
                            | crate::rust_interop::projection::ChainRole::Continue
                    )
                )
        })
    };
    if (binding.admits(MacroOperand::NestedExpansion) && nested_macro)
        || (binding.admits(MacroOperand::ScopedProducer) && joint_native_graph && native_producer())
    {
        // The enclosing callback proves this complete producer/macro expression.
        // Do not demand a detached concrete type for an intermediate whose
        // lifetime and generics are selected jointly by that native graph.
        return Ok(parameter(
            index,
            ProjectedType::Generic("__MacroTokens".to_owned()),
            false,
            false,
        ));
    }
    let actual = infer_value_type(unit, value, &unit.typed_bindings)?.ok_or_else(|| {
        failure(
            &unit.source,
            "T0119",
            "native macro argument requires a concrete projected type",
            value.span,
        )
    })?;
    let (actual, borrowed, mutable) = match actual {
        ValueType::Reference(item) | ValueType::SharedReference(item) => {
            (item.value_type(), true, false)
        }
        ValueType::MutableReference(item) => (item.value_type(), true, true),
        actual => (actual, false, false),
    };
    let operand = match (borrowed, mutable, value.kind) {
        (true, true, _) => MacroOperand::MutablePlace,
        (true, false, _) => MacroOperand::SharedPlace,
        (false, _, SyntaxKind::Literal) => MacroOperand::Literal,
        (false, _, _) => MacroOperand::Expression,
    };
    if !binding.admits(operand) {
        return Err(failure(
            &unit.source,
            "T0119",
            "unsupported native macro operand",
            value.span,
        ));
    }
    let ty = if value.kind == SyntaxKind::Literal && actual == ValueType::Scalar(ScalarType::String)
    {
        ProjectedType::BorrowedString
    } else {
        super::objects::destination_projected_type(package, &actual).map_err(|error| {
            failure(
                &unit.source,
                "T0119",
                format!("native macro argument cannot be projected: {error}"),
                value.span,
            )
        })?
    };
    if borrowed && !ty.has_identity_representation() {
        return Err(failure(
            &unit.source,
            "T0119",
            "native macro reference argument requires an identity-preserving native loan",
            value.span,
        ));
    }
    Ok(parameter(index, ty, borrowed, mutable))
}

fn parameter(
    index: usize,
    ty: ProjectedType,
    borrowed: bool,
    mutable_borrow: bool,
) -> ProjectedParameter {
    ProjectedParameter {
        borrowed_str: false,
        name: format!("argument_{index}"),
        ty,
        borrowed,
        borrow_lifetime: None,
        mutable_borrow,
        generic_parameter: None,
        generic_bounds: Vec::new(),
        generic_interface: None,
        associated_type: None,
    }
}

pub(super) fn input_conversion_errors(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    errors: &mut std::collections::BTreeSet<String>,
) {
    let [callee, arguments] = node.children.as_slice() else {
        return;
    };
    if node.kind != SyntaxKind::CallExpression {
        return;
    }
    let Some(item) = projected_macro_for_call(package, unit, callee) else {
        return;
    };
    let Ok(binding) = macro_binding(package, unit, item, node.span) else {
        return;
    };
    let joint_native_graph = unit
        .projected_call_specializations
        .get(&(node.span.file, node.span.start, node.span.end))
        .is_some_and(|selection| {
            matches!(
                selection.value_type,
                ValueType::InvocationScopedNative { concrete: true, .. }
            )
        })
        || unit.invocation_scoped_result_at(node.span).is_some();
    for (index, argument) in arguments.children.iter().enumerate() {
        let value = argument.children.last().unwrap_or(argument);
        let Ok(parameter) =
            macro_argument(package, unit, value, index, joint_native_graph, binding)
        else {
            continue;
        };
        let actual = infer_value_type(unit, value, &unit.typed_bindings)
            .ok()
            .flatten();
        super::native_constructors::native_value_conversion_errors(
            unit,
            value,
            &parameter.ty,
            actual.as_ref(),
            errors,
        );
    }
}

pub(super) fn macro_probe(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    result: &ProjectedType,
    inputs: &[ProjectedParameter],
    nested: Option<&NestedMacroInputs>,
) -> Result<
    (
        crate::rust_interop::CallQuestion,
        crate::rust_interop::CallQuestion,
    ),
    SemanticFailure,
> {
    fn expansion(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        call: (&SyntaxNode, &[ProjectedParameter]),
        parameters: &mut Vec<String>,
        nested: Option<&NestedMacroInputs>,
    ) -> Result<String, SemanticFailure> {
        let (call, inputs) = call;
        let [callee, arguments] = call.children.as_slice() else {
            unreachable!("checked native macro invocation");
        };
        let item = projected_macro_for_call(package, unit, callee)
            .expect("checked macro has its public declaration");
        let binding = macro_binding(package, unit, item, call.span)?;
        let arguments = arguments
            .children
            .iter()
            .zip(inputs)
            .map(|(argument, parameter)| {
                let value =
                    super::ungrouped_expression(argument.children.last().unwrap_or(argument));
                let span = value.span;
                if let Some(inputs) =
                    nested.and_then(|inputs| inputs.get(&(span.file, span.start, span.end)))
                {
                    expansion(package, unit, (value, inputs), parameters, nested)
                } else {
                    Ok(operand(unit, value, parameter, parameters))
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(binding.invoke(&arguments).to_string())
    }

    fn operand(
        unit: &SemanticUnit,
        value: &SyntaxNode,
        parameter: &ProjectedParameter,
        parameters: &mut Vec<String>,
    ) -> String {
        if value.kind == SyntaxKind::Literal {
            let token =
                crate::lowering::helpers::native_macro_literal(node_text(&unit.source, value));
            return match parameter.ty {
                ProjectedType::Int => format!("{token}_i64"),
                ProjectedType::Float => format!("{token}_f64"),
                _ => token,
            };
        }
        let name = format!("argument_{}", parameters.len());
        parameters.push(format!(
            "{}{}: {}",
            if parameter.mutable_borrow { "mut " } else { "" },
            name,
            parameter.ty.rust_type()
        ));
        if parameter.borrowed {
            ExpressionMacro.borrowed_operand(&name, parameter.mutable_borrow)
        } else {
            name
        }
    }
    let mut parameters = Vec::new();
    let invocation = expansion(package, unit, (node, inputs), &mut parameters, nested)?;
    let parameters = parameters.join(", ");
    let expansion_source = format!(
        "#[allow(dead_code, unused_variables, unused_mut)] fn __terrane_macro_probe({parameters}) {{ let _ = {invocation}; }}\nfn main() {{}}\n"
    );
    let result_source = format!(
        "#[allow(dead_code, unused_variables, unused_mut)] fn __terrane_macro_probe({parameters}) -> {} {{ core::convert::Into::into({invocation}) }}\nfn main() {{}}\n",
        result.rust_type()
    );
    let label = format!("native macro at {}:{}", unit.source_path, node.span.start);
    Ok((
        crate::rust_interop::CallQuestion::new(format!("{label}: expansion"), expansion_source),
        crate::rust_interop::CallQuestion::new(format!("{label}: result"), result_source),
    ))
}
