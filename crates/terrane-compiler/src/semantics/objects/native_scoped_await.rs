//! Use-site proof of a native method that returns a receiver-borrowing future.
use std::collections::BTreeMap;

use super::super::{
    diagnostics::{failure, unary_operator_text},
    expressions::infer_value_type,
    model::{SemanticFailure, SemanticPackage, SemanticUnit, ValueType},
    ungrouped_expression,
};
use super::{
    destination_projected_type, native_factories::render_selected_type, oracle_diagnostic_summary,
    projected_call_owner_identity,
};
use crate::rust_interop::projection::{ProjectedParameter, ProjectedScopedAwait, ProjectedType};
use crate::rust_interop::{CallQuestion, ProbeAnswer, ProjectionOracle};
use crate::{
    Span,
    syntax::{SyntaxKind, SyntaxNode},
};

#[derive(Clone)]
pub(super) struct Questions {
    completion: CallQuestion,
    transfer: CallQuestion,
}

pub(super) fn proof_failure(unit: &SemanticUnit, span: Span, reason: &str) -> SemanticFailure {
    failure(
        &unit.source,
        "T0119",
        format!("native borrowed await could not be proven: {reason}"),
        span,
    )
}

fn immediate_await(unit: &SemanticUnit, ancestor: &SyntaxNode, call: Span) -> bool {
    if ancestor.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, ancestor).as_deref() == Some("await")
        && ancestor
            .children
            .last()
            .is_some_and(|operand| ungrouped_expression(operand).span == call)
    {
        return true;
    }
    ancestor.children.iter().any(|child| {
        child.span.start <= call.start
            && call.end <= child.span.end
            && child.span != call
            && immediate_await(unit, child, call)
    })
}

pub(super) fn questions(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    callee: &SyntaxNode,
    parameters: &[ProjectedParameter],
    substitutions: &BTreeMap<String, ProjectedType>,
    requirement: &ProjectedScopedAwait,
) -> Result<(Questions, String), SemanticFailure> {
    if !immediate_await(unit, &unit.tree.root, call.span) {
        return Err(failure(
            &unit.source,
            "T0106",
            "borrowed projected async operation must be awaited immediately",
            call.span,
        ));
    }
    let receiver = callee
        .type_designator_head()
        .and_then(|callee| callee.children.first())
        .map(ungrouped_expression)
        .expect("projected scoped await is an instance method");
    if receiver.kind != SyntaxKind::Name
        || matches!(
            infer_value_type(unit, receiver, &unit.typed_bindings)?,
            Some(ValueType::SharedReference(_) | ValueType::InvocationScopedNative { .. })
        )
    {
        return Err(failure(
            &unit.source,
            "T0106",
            "borrowed projected async operation requires a stable, guard-free receiver across await",
            receiver.span,
        ));
    }
    let owner = projected_call_owner_identity(package, unit, callee)
        .and_then(|owner| destination_projected_type(package, &ValueType::Object(owner)).ok())
        .filter(|owner| !owner.contains_open_generic() && !owner.contains_opaque())
        .ok_or_else(|| proof_failure(unit, receiver.span, "the native receiver is not concrete"))?
        .rust_type();
    let arguments = parameters
        .iter()
        .map(|parameter| {
            if parameter.ty.contains_open_generic() || parameter.ty.contains_opaque() {
                return None;
            }
            let rust = parameter.ty.rust_type();
            Some(
                if matches!(
                    parameter.ty,
                    ProjectedType::Reference { .. }
                        | ProjectedType::BorrowedString
                        | ProjectedType::BorrowedBytes
                ) {
                    rust
                } else if parameter.borrowed_str {
                    "&str".to_owned()
                } else if parameter.mutable_borrow {
                    format!("&mut {rust}")
                } else if parameter.borrowed {
                    format!("&{rust}")
                } else {
                    rust
                },
            )
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| proof_failure(unit, call.span, "the native arguments are not concrete"))?;
    let output =
        render_selected_type(&requirement.exact_output, substitutions).ok_or_else(|| {
            proof_failure(
                unit,
                call.span,
                "the exact native future output cannot be named",
            )
        })?;
    let member = requirement
        .method
        .method
        .path
        .last()
        .expect("projected scoped await has a native method name");
    let member = crate::rust_ir::native_member_name(member);
    Ok((
        Questions {
            completion: CallQuestion::borrowed_method(&owner, &member, &arguments, &output, false),
            transfer: CallQuestion::borrowed_method(&owner, &member, &arguments, &output, true),
        },
        format!("<{owner}>::{member}"),
    ))
}

pub(super) fn prove<'a>(
    package: &mut SemanticPackage,
    sites: impl Iterator<Item = (usize, Span, &'a Questions)>,
) -> Result<BTreeMap<(usize, Span), bool>, SemanticFailure> {
    let sites = sites.collect::<Vec<_>>();
    let Some(&(first_unit, first_span, _)) = sites.first() else {
        return Ok(BTreeMap::new());
    };
    let workspace = package.root.join(".trn/dependencies");
    let identity = package.projection.native_proof_identity();
    let questions = sites
        .iter()
        .flat_map(|(_, _, questions)| [questions.completion.clone(), questions.transfer.clone()])
        .collect::<Vec<_>>();
    let report =
        ProjectionOracle::for_program(&workspace, &identity, package.projection.containment)
            .prove_calls(&questions)
            .map_err(|error| {
                proof_failure(
                    &package.units[first_unit],
                    first_span,
                    &oracle_diagnostic_summary(&error.message),
                )
            })?;
    package
        .native_probe_telemetry
        .record_execution(report.compiled_probe_count, report.wall_time_ms);
    let answers = report
        .evidence
        .iter()
        .map(|evidence| (&evidence.question, &evidence.answer))
        .collect::<BTreeMap<_, _>>();
    sites
        .into_iter()
        .map(|(unit, span, question)| {
            let reason = match answers.get(&question.completion).copied() {
                Some(ProbeAnswer::Yes) => {
                    return Ok((
                        (unit, span),
                        answers.get(&question.transfer).copied() == Some(&ProbeAnswer::Yes),
                    ));
                }
                Some(ProbeAnswer::Unknown { reason }) => oracle_diagnostic_summary(reason),
                _ => {
                    "the concrete receiver and arguments do not produce the required future output"
                        .to_owned()
                }
            };
            Err(proof_failure(&package.units[unit], span, &reason))
        })
        .collect()
}
