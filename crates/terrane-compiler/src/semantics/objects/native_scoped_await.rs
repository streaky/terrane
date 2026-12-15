//! Use-site proof of a native method that returns a receiver-borrowing future.
use std::collections::BTreeMap;

use super::super::{
    bindings::projected_receiver_chain_role,
    diagnostics::failure,
    expressions::infer_value_type,
    model::{SemanticFailure, SemanticPackage, SemanticUnit, ValueType},
    ownership::immediate_await,
    scoped_regions::contains_loan,
    ungrouped_expression,
};
use super::{
    destination_projected_type,
    native_factories::{
        completion_error_failure, completion_error_question, render_selected_parameter,
        render_selected_type,
    },
    oracle_diagnostic_summary, projected_call_owner_identity,
};
use crate::rust_interop::projection::{
    ChainRole, NativeOperation, ProjectedParameter, ProjectedType,
};
use crate::rust_interop::{CallQuestion, ProbeAnswer, ProjectionOracle};
use crate::{
    Span,
    syntax::{SyntaxKind, SyntaxNode},
};

#[derive(Clone)]
pub(super) struct Questions {
    completion: CallQuestion,
    error_display: Option<CallQuestion>,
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

pub(super) fn questions(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    callee: &SyntaxNode,
    parameters: &[ProjectedParameter],
    substitutions: &BTreeMap<String, ProjectedType>,
    operation: &NativeOperation,
) -> Result<(Questions, String), SemanticFailure> {
    if immediate_await(unit, &unit.tree.root, call.span).is_none() {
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
    let ty = infer_value_type(unit, receiver, &unit.typed_bindings)?;
    let valid_receiver = match receiver.kind {
        // Local provenance and storage are checked after binding analysis.
        SyntaxKind::Name => !matches!(
            ty,
            Some(ValueType::SharedReference(_) | ValueType::InvocationScopedNative { .. })
        ),
        // A completed call can supply its own owner. A chain producer can
        // still have a nominal facade while borrowing another value.
        SyntaxKind::CallExpression => {
            matches!(&ty, Some(value @ ValueType::Object(_)) if !contains_loan(value))
                && !matches!(
                    projected_receiver_chain_role(package, unit, receiver),
                    Some(ChainRole::Root | ChainRole::Continue)
                )
                && !crate::syntax::contains_await(receiver, unit.source.text())
        }
        _ => false,
    };
    if !valid_receiver {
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
        .map(render_selected_parameter)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| proof_failure(unit, call.span, "the native arguments are not concrete"))?;
    let requirement = operation
        .scoped_await
        .as_deref()
        .expect("projected borrowed await has a scoped method requirement");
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
            error_display: completion_error_question(&output, operation.native_failure()),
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
        .flat_map(|(_, _, question)| {
            [&question.completion, &question.transfer]
                .into_iter()
                .chain(question.error_display.iter())
                .cloned()
        })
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
                    if let Some(display) = &question.error_display
                        && let Some(reason) =
                            completion_error_failure(answers.get(display).copied())
                    {
                        return Err(proof_failure(&package.units[unit], span, reason));
                    }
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
