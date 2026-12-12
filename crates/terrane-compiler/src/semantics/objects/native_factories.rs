use super::super::prelude::*;
use super::{
    bind_projected_native_generics, closed_projected_value_type, destination_projected_type,
    oracle_diagnostic_summary, substitute_projected_generic,
};
use crate::rust_interop::projection::{
    ProjectedConditionalFactory, ProjectedFunction, ProjectedKind, ProjectedParameter,
    ProjectedType, native_binding::native_failure,
};
use crate::rust_interop::{CallQuestion, ProbeAnswer, ProjectionOracle};
use terrane_interface_ir::native::operations::NativeFailure;
use terrane_interface_ir::native::requirements::{
    AppliedPath, AssociatedRequirement, Bound, BoundModifier, GenericParameter, NativeType,
    Predicate, ReferenceMutability, TypeArgument, TypeArguments,
};

// An associated projection used only as a native argument of a nameable carrier.
// It has a checked Rust spelling, but does not declare a source nominal type.
pub(super) const NATIVE_ASSOCIATED_ARGUMENT: &str = "host-native-associated-argument";

pub(super) fn render_selected_type(
    ty: &NativeType,
    bindings: &BTreeMap<String, ProjectedType>,
) -> Option<String> {
    Selection {
        bindings,
        static_lifetimes: BTreeSet::new(),
    }
    .ty(ty)
}

pub(super) fn render_selected_parameter(parameter: &ProjectedParameter) -> Option<String> {
    if parameter.ty.contains_open_generic() || parameter.ty.contains_opaque() {
        return None;
    }
    if parameter.borrowed_str {
        let text = if parameter.requires_static_text_literal() {
            "&'static str"
        } else {
            "&str"
        };
        return Some(text.to_owned());
    }
    let rust = parameter.ty.rust_type();
    if matches!(
        parameter.ty,
        ProjectedType::Reference { .. }
            | ProjectedType::BorrowedString
            | ProjectedType::BorrowedBytes
    ) {
        Some(rust)
    } else if parameter.mutable_borrow {
        Some(format!("&mut {rust}"))
    } else if parameter.borrowed {
        Some(format!("&{rust}"))
    } else {
        Some(rust)
    }
}

pub(super) const fn completion_error_failure(answer: Option<&ProbeAnswer>) -> Option<&'static str> {
    match answer {
        Some(ProbeAnswer::Yes) => None,
        Some(ProbeAnswer::No) => Some("the native completion error does not implement Display"),
        _ => Some("could not prove Display for the native completion error"),
    }
}

pub(super) fn completion_error_question(
    output: &str,
    failure: NativeFailure<Option<&str>>,
) -> Option<CallQuestion> {
    match failure {
        NativeFailure::Infallible => None,
        NativeFailure::Result(_) => Some(CallQuestion::completion_error_display(output, false)),
        NativeFailure::OptionalResult(_) => {
            Some(CallQuestion::completion_error_display(output, true))
        }
    }
}

fn path(path: &[String]) -> String {
    path.join("::")
}

struct Selection<'a> {
    bindings: &'a BTreeMap<String, ProjectedType>,
    static_lifetimes: BTreeSet<&'a str>,
}

impl Selection<'_> {
    fn lifetime<'a>(&self, lifetime: &'a str) -> Option<&'a str> {
        if self.static_lifetimes.contains(lifetime) || lifetime == "'static" {
            Some("'static")
        } else if lifetime == "'_" {
            Some("'_")
        } else {
            None
        }
    }

    fn applied(&self, path_: &AppliedPath, outer_trait: bool) -> Option<String> {
        let mut rendered = path(&path_.path);
        if let Some(arguments) = &path_.arguments {
            let TypeArguments::AngleBracketed {
                arguments,
                bindings,
            } = arguments
            else {
                return None;
            };
            if !outer_trait && !bindings.is_empty() {
                return None;
            }
            let arguments = arguments
                .iter()
                .map(|argument| match argument {
                    TypeArgument::Lifetime { name } => self.lifetime(name).map(str::to_owned),
                    TypeArgument::Type { type_ } => self.ty(type_),
                })
                .collect::<Option<Vec<_>>>()?;
            if !arguments.is_empty() {
                rendered.push('<');
                rendered.push_str(&arguments.join(", "));
                rendered.push('>');
            }
        }
        Some(rendered)
    }

    fn ty(&self, ty: &NativeType) -> Option<String> {
        Some(match ty {
            NativeType::Path { path } => self.applied(path, false)?,
            NativeType::Parameter { name } => {
                let selected = self.bindings.get(name)?;
                if selected.contains_open_generic() || selected.contains_opaque() {
                    return None;
                }
                selected.rust_type()
            }
            NativeType::Primitive { name } => name.clone(),
            NativeType::Tuple { elements } => {
                let elements = elements
                    .iter()
                    .map(|item| self.ty(item))
                    .collect::<Option<Vec<_>>>()?;
                let trailing = if elements.len() == 1 { "," } else { "" };
                format!("({}{trailing})", elements.join(", "))
            }
            NativeType::Slice { element } => format!("[{}]", self.ty(element)?),
            NativeType::Reference {
                lifetime,
                mutability,
                pointee,
            } => {
                let lifetime = match lifetime {
                    Some(lifetime) => format!("{} ", self.lifetime(lifetime)?),
                    None => String::new(),
                };
                let mutable = if *mutability == ReferenceMutability::Mutable {
                    "mut "
                } else {
                    ""
                };
                format!("&{lifetime}{mutable}{}", self.ty(pointee)?)
            }
            NativeType::Associated {
                name,
                arguments: None,
                self_type,
                trait_: Some(trait_),
            } => {
                format!(
                    "<{} as {}>::{name}",
                    self.ty(self_type)?,
                    self.applied(trait_, true)?
                )
            }
            NativeType::Dynamic { traits, lifetime } => {
                let mut bounds = traits
                    .iter()
                    .map(|trait_| {
                        if !trait_.for_lifetimes.is_empty() {
                            return None;
                        }
                        self.applied(&trait_.trait_, false)
                    })
                    .collect::<Option<Vec<_>>>()?;
                if let Some(lifetime) = lifetime {
                    bounds.push(self.lifetime(lifetime)?.to_owned());
                }
                format!("dyn {}", bounds.join(" + "))
            }
            _ => return None,
        })
    }
}

fn associated_arguments(
    factory: &ProjectedConditionalFactory,
    bindings: &BTreeMap<String, ProjectedType>,
) -> BTreeMap<String, ProjectedType> {
    let generics = &factory.construction.generics;
    let mut selected = BTreeMap::new();
    let mut inspect =
        |subject: &NativeType,
         lifetimes: &[terrane_interface_ir::native::requirements::LifetimeBinder],
         bounds: &[Bound]| {
            for bound in bounds {
                let Bound::Trait {
                    for_lifetimes,
                    trait_,
                    modifier: BoundModifier::None,
                } = bound
                else {
                    continue;
                };
                let Some(TypeArguments::AngleBracketed {
                    bindings: equalities,
                    ..
                }) = &trait_.arguments
                else {
                    continue;
                };
                let selection = Selection {
                    bindings,
                    static_lifetimes: lifetimes
                        .iter()
                        .chain(for_lifetimes)
                        .map(|binder| binder.name.as_str())
                        .collect(),
                };
                let (Some(owner), Some(trait_path)) =
                    (selection.ty(subject), selection.applied(trait_, true))
                else {
                    continue;
                };
                for binding in equalities {
                    let AssociatedRequirement::Equality {
                        type_: NativeType::Parameter { name },
                    } = &binding.requirement
                    else {
                        continue;
                    };
                    if !bindings.contains_key(name) && binding.arguments.is_none() {
                        let rust_path = format!("<{owner} as {trait_path}>::{}", binding.name);
                        // A candidate type can be proposed from one lifetime. The
                        // independent invocation proof must still check the full HRTB.
                        selected
                            .entry(name.clone())
                            .or_insert_with(|| ProjectedType::Foreign {
                                name: NATIVE_ASSOCIATED_ARGUMENT.to_owned(),
                                base_rust_path: rust_path.clone(),
                                rust_path,
                                arguments: Vec::new(),
                            });
                    }
                }
            }
        };
    for parameter in &generics.parameters {
        if let GenericParameter::Type { name, bounds, .. } = parameter {
            inspect(&NativeType::Parameter { name: name.clone() }, &[], bounds);
        }
    }
    for predicate in &generics.predicates {
        if let Predicate::Bound {
            for_lifetimes,
            subject,
            bounds,
        } = predicate
        {
            inspect(subject, for_lifetimes, bounds);
        }
    }
    selected
}

pub(super) fn close_arguments(
    factory: &ProjectedConditionalFactory,
    bindings: &mut BTreeMap<String, ProjectedType>,
) {
    loop {
        let associated = associated_arguments(factory, bindings);
        if associated.is_empty() {
            break;
        }
        bindings.extend(associated);
    }
}

pub(super) fn construction_question(
    unit: &SemanticUnit,
    span: Span,
    native_path: &str,
    parameters: &[ProjectedParameter],
    result: &ProjectedType,
) -> Result<CallQuestion, SemanticFailure> {
    let invalid = || {
        construction_failure(
            unit,
            span,
            "operands or result do not select a concrete native representation",
        )
    };
    if result.contains_open_generic() || result.contains_opaque() {
        return Err(invalid());
    }
    let arguments = parameters
        .iter()
        .map(render_selected_parameter)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(invalid)?;
    Ok(CallQuestion::native_factory(
        native_path,
        &arguments,
        Some(&result.rust_type()),
    ))
}

pub(super) fn construction_failure(
    unit: &SemanticUnit,
    span: Span,
    reason: &str,
) -> SemanticFailure {
    failure(
        &unit.source,
        "T0119",
        format!("native factory construction could not be proven: {reason}"),
        span,
    )
}

pub(super) fn prove_constructions<'a>(
    package: &mut SemanticPackage,
    sites: impl Iterator<Item = (usize, Span, &'a CallQuestion)>,
) -> Result<(), SemanticFailure> {
    let sites = sites.collect::<Vec<_>>();
    let Some(&(first_unit, first_span, _)) = sites.first() else {
        return Ok(());
    };
    let workspace = package.root.join(".trn/dependencies");
    let identity = package.projection.native_proof_identity();
    let report =
        ProjectionOracle::for_program(&workspace, &identity, package.projection.containment)
            .prove_calls(
                &sites
                    .iter()
                    .map(|(_, _, question)| (*question).clone())
                    .collect::<Vec<_>>(),
            )
            .map_err(|error| {
                construction_failure(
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
    for (unit, span, question) in sites {
        let reason = match answers.get(question).copied() {
            Some(ProbeAnswer::Yes) => continue,
            Some(ProbeAnswer::Unknown { reason }) => oracle_diagnostic_summary(reason),
            Some(ProbeAnswer::No) => {
                "native arguments do not satisfy the selected construction".to_owned()
            }
            _ => "the selected constructor or carrier cannot be named".to_owned(),
        };
        return Err(construction_failure(&package.units[unit], span, &reason));
    }
    Ok(())
}

fn await_failure(unit: &SemanticUnit, span: Span, reason: &str) -> SemanticFailure {
    failure(
        &unit.source,
        "T0119",
        format!("native factory await could not be proven: {reason}"),
        span,
    )
}

type Factory<'a> = (&'a ProjectedFunction, &'a ProjectedConditionalFactory);

struct AwaitQuestion {
    completion: CallQuestion,
    error_display: Option<CallQuestion>,
    transfer: CallQuestion,
    pinned_box: CallQuestion,
    plan: CheckedNativeAwait,
}

struct PendingAwait {
    unit: usize,
    span: Span,
    questions: Vec<AwaitQuestion>,
}

fn factories(package: &SemanticPackage) -> impl Iterator<Item = Factory<'_>> {
    package
        .projection
        .dependencies
        .iter()
        .flat_map(|dependency| &dependency.items)
        .filter_map(|item| {
            let ProjectedKind::Function(function) = &item.kind else {
                return None;
            };
            function.conditional_factory.as_ref()?;
            let binding = package
                .projection
                .bind_native_function(&item.namespace, &item.name)
                .ok()
                .flatten()?;
            let operation = binding.operation.as_ref();
            let factory = operation.conditional_factory.as_deref()?;
            Some((operation, factory))
        })
}

pub(super) fn has_candidates(package: &SemanticPackage) -> bool {
    factories(package).next().is_some()
}

fn await_owner(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Option<ProjectedType> {
    if node.kind != SyntaxKind::UnaryExpression
        || unary_operator_text(unit, node).as_deref() != Some("await")
        || unit.checked_native_await_at(node.span).is_some()
    {
        return None;
    }
    let operand = ungrouped_expression(node.children.last()?);
    // A direct call must obtain its construction proof before using its result
    // as evidence for the independent await query.
    if operand.kind == SyntaxKind::CallExpression
        && let Some(callee) = operand.children.first()
        && !unit
            .projected_call_specializations
            .contains_key(&span_key(operand.span))
        && projected_function_for_call(
            package,
            unit,
            callee,
            crate::syntax::call_is_unsafe(operand),
        )
        .is_some_and(|function| function.conditional_factory.is_some())
    {
        return None;
    }
    let operand_type @ ValueType::Object(_) = infer_value_type(unit, operand, &unit.typed_bindings)
        .ok()
        .flatten()?
    else {
        return None;
    };
    let owner @ ProjectedType::Foreign { .. } =
        destination_projected_type(package, &operand_type).ok()?
    else {
        return None;
    };
    (!owner.contains_open_generic() && !owner.contains_opaque()).then_some(owner)
}

// Test the converted type, not the carrier's spelling or its Output. This
// resolves aliases and the particular IntoFuture impl's generic selection,
// and does not require naming the boxed pointee.
fn pinned_box_question(owner: &str) -> CallQuestion {
    CallQuestion::new(
        format!("pinned boxed native future for {owner}"),
        format!(
            "#![deny(elided_lifetimes_in_paths)]\nextern crate alloc;\n\
             trait PinnedBox {{}}\n\
             impl<T: ?Sized> PinnedBox for ::core::pin::Pin<::alloc::boxed::Box<T>> {{}}\n\
             fn check<T: ::core::future::IntoFuture>() where T::IntoFuture: PinnedBox {{}}\n\
             fn main() {{ check::<{owner}>(); }}\n"
        ),
    )
}

fn completion_questions(
    package: &SemanticPackage,
    owner: &ProjectedType,
    factories: &[Factory<'_>],
) -> Option<Vec<AwaitQuestion>> {
    let ProjectedType::Foreign {
        base_rust_path: owner_path,
        ..
    } = owner
    else {
        return None;
    };
    let mut matched = false;
    let mut questions = Vec::new();
    for &(function, factory) in factories {
        let ProjectedType::Foreign { base_rust_path, .. } = &function.result else {
            continue;
        };
        if base_rust_path != owner_path {
            continue;
        }
        matched = true;
        let mut bindings = BTreeMap::new();
        if bind_projected_native_generics(&function.result, owner, &mut bindings).is_err() {
            continue;
        }
        let selection = Selection {
            bindings: &bindings,
            static_lifetimes: BTreeSet::new(),
        };
        for candidate in &factory.awaitability {
            let Some(output) = selection.ty(&candidate.exact_output) else {
                continue;
            };
            let result = bindings
                .iter()
                .fold(candidate.result.clone(), |result, (name, selected)| {
                    substitute_projected_generic(&result, name, selected)
                });
            if result.contains_open_generic() || result.contains_opaque() {
                continue;
            }
            let Some(mut value_type) = closed_projected_value_type(package, &result) else {
                continue;
            };
            super::canonicalize_native_value_type(package, &mut value_type);
            let rust_owner = owner.rust_type();
            questions.push(AwaitQuestion {
                completion: CallQuestion::future(&rust_owner, Some(&output)),
                error_display: completion_error_question(
                    &output,
                    native_failure(candidate.error.as_deref(), candidate.error_optional_depth),
                ),
                transfer: CallQuestion::owned_send_future(&rust_owner, &output),
                pinned_box: pinned_box_question(&rust_owner),
                plan: CheckedNativeAwait {
                    projected_result: result,
                    result_error: candidate.error.clone(),
                    error_optional_depth: candidate.error_optional_depth,
                    rust_path: format!("<{rust_owner} as std::future::IntoFuture>::into_future"),
                    value_type,
                    transferable: false,
                    future_is_pinned_box: false,
                },
            });
        }
    }
    matched.then_some(questions)
}

pub(super) fn select_awaits(package: &mut SemanticPackage) -> Result<bool, SemanticFailure> {
    let factories = factories(package).collect::<Vec<_>>();
    if factories.is_empty() {
        return Ok(false);
    }
    let mut pending = Vec::new();
    for (index, unit) in package.units.iter().enumerate() {
        let mut nodes = vec![&unit.tree.root];
        while let Some(node) = nodes.pop() {
            nodes.extend(node.children.iter().rev());
            if let Some(owner) = await_owner(package, unit, node)
                && let Some(questions) = completion_questions(package, &owner, &factories)
            {
                pending.push(PendingAwait {
                    unit: index,
                    span: node.span,
                    questions,
                });
            }
        }
    }
    if pending.is_empty() {
        return Ok(false);
    }
    let workspace = package.root.join(".trn/dependencies");
    let identity = package.projection.native_proof_identity();
    let report =
        ProjectionOracle::for_program(&workspace, &identity, package.projection.containment)
            .prove_calls(
                &pending
                    .iter()
                    .flat_map(|site| {
                        site.questions.iter().flat_map(|question| {
                            [
                                &question.completion,
                                &question.transfer,
                                &question.pinned_box,
                            ]
                            .into_iter()
                            .chain(question.error_display.iter())
                            .cloned()
                        })
                    })
                    .collect::<Vec<_>>(),
            )
            .map_err(|error| {
                await_failure(
                    &package.units[pending[0].unit],
                    pending[0].span,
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
    for site in pending {
        let unit = &mut package.units[site.unit];
        let mut display_failure = None;
        let mut selected = site.questions.into_iter().filter_map(|question| {
            if answers.get(&question.completion).copied() != Some(&ProbeAnswer::Yes) {
                return None;
            }
            if let Some(display) = &question.error_display
                && let Some(reason) = completion_error_failure(answers.get(display).copied())
            {
                display_failure = Some(reason);
                return None;
            }
            let mut plan = question.plan;
            plan.transferable = answers.get(&question.transfer).copied() == Some(&ProbeAnswer::Yes);
            plan.future_is_pinned_box =
                answers.get(&question.pinned_box).copied() == Some(&ProbeAnswer::Yes);
            Some(plan)
        });
        let Some(plan) = selected.next() else {
            let reason = display_failure.unwrap_or(
                "the selected carrier does not have a supported native IntoFuture completion",
            );
            return Err(await_failure(unit, site.span, reason));
        };
        if selected.any(|other| {
            other.projected_result != plan.projected_result
                || other.result_error != plan.result_error
                || other.error_optional_depth != plan.error_optional_depth
        }) {
            return Err(await_failure(
                unit,
                site.span,
                "native IntoFuture completion is ambiguous",
            ));
        }
        unit.checked_native_awaits.insert(site.span, plan);
    }
    Ok(true)
}
