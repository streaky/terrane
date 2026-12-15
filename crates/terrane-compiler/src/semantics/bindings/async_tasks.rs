use std::collections::{BTreeMap, BTreeSet};

use crate::{
    InvocationMode, Span,
    syntax::{SyntaxKind, SyntaxNode},
};

use super::{BindingEvent, projected_function_for_call, span_key};
use crate::semantics::{
    diagnostics::{failure, node_text, unary_operator_text},
    expressions::{call_base_contract, call_base_designator, infer_value_type},
    generics::substitute_value_type,
    member_inference::descriptor_contract,
    model::{
        FunctionContract, ObjectKind, SemanticFailure, SemanticPackage, SemanticUnit,
        TaskTransferability, TypedBinding, ValueType,
    },
    namespaces::instance_call_identity,
    objects::{OverrideEffectEdges, TraitSlot, effective_object_fields, trait_slot},
};

pub(super) fn collect_suspension_points(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    spans: &mut Vec<Span>,
) {
    if node.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, node).as_deref() == Some("await")
    {
        spans.push(node.span);
    }
    for child in &node.children {
        collect_suspension_points(unit, child, spans);
    }
}

pub(super) fn reference_has_stable_lender(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    contract: &FunctionContract,
    reference: &TypedBinding,
    suspension: Span,
) -> bool {
    let parameter = contract.parameters.iter().any(|parameter| {
        parameter.span.file == reference.span.file
            && parameter.span.start <= reference.span.start
            && reference.span.end <= parameter.span.end
    });
    let provenance = unit
        .reference_provenance
        .get(&(reference.span.start, reference.span.end));
    let Some(owner_span) = provenance
        .map(|provenance| provenance.owner)
        .or_else(|| parameter.then_some(reference.span))
    else {
        return false;
    };
    let Some(owner) = unit
        .typed_bindings
        .iter()
        .find(|owner| owner.span == owner_span)
    else {
        return false;
    };
    // Source parameters are external lenders retained by the async call's
    // borrowed input contract. Local owners stay in the same pinned future.
    // The ownership pass separately validates exclusivity and invalidation.
    owner.scope.is_some_and(|scope| {
        scope.file == suspension.file
            && scope.start <= suspension.start
            && suspension.end <= scope.end
    }) && provenance.is_none_or(|provenance| {
        provenance
            .lifetime_end
            .is_none_or(|end| suspension.end <= end.start)
    }) && (contract.task_transferability == TaskTransferability::Local
        || value_type_satisfies_auto_trait(
            package,
            &reference.value_type,
            AutoTraitObligation::Send,
        ))
}

#[derive(Clone, Copy)]
pub(in crate::semantics) enum AutoTraitObligation {
    Send,
    Sync,
    Static,
}

pub(in crate::semantics) fn value_type_satisfies_auto_trait(
    package: &SemanticPackage,
    value_type: &ValueType,
    obligation: AutoTraitObligation,
) -> bool {
    value_type_satisfies_auto_trait_with_policy(package, None, value_type, obligation)
}

pub(in crate::semantics) fn value_type_satisfies_capture_auto_trait(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    position: usize,
    value_type: &ValueType,
    obligation: AutoTraitObligation,
) -> bool {
    value_type_satisfies_auto_trait_with_policy(
        package,
        Some((unit, position)),
        value_type,
        obligation,
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "Recursive auto-trait proof cases stay aligned with the complete semantic value shape"
)]
fn value_type_satisfies_auto_trait_with_policy(
    package: &SemanticPackage,
    context: Option<(&SemanticUnit, usize)>,
    value_type: &ValueType,
    obligation: AutoTraitObligation,
) -> bool {
    fn satisfies(
        package: &SemanticPackage,
        value_type: &ValueType,
        obligation: AutoTraitObligation,
        visiting: &mut BTreeSet<String>,
        context: Option<(&SemanticUnit, usize)>,
    ) -> bool {
        if matches!(obligation, AutoTraitObligation::Static)
            && !value_type_is_owned_static(value_type)
        {
            return false;
        }
        match value_type {
            ValueType::InvocationScopedNative {
                rust_type,
                concrete: true,
                ..
            } => package
                .native_capabilities
                .get(rust_type)
                .is_some_and(|capability| match obligation {
                    AutoTraitObligation::Send => capability.send,
                    AutoTraitObligation::Sync => capability.sync,
                    AutoTraitObligation::Static => false,
                }),
            ValueType::InvocationScopedNative { .. } => false,
            ValueType::Reference(inner) => satisfies(
                package,
                inner.value_type_ref(),
                AutoTraitObligation::Sync,
                visiting,
                context,
            ),
            ValueType::Object(identity) => {
                if let Some(capability) = package.native_capability(identity) {
                    return match obligation {
                        AutoTraitObligation::Send => capability.send,
                        AutoTraitObligation::Sync => capability.sync,
                        AutoTraitObligation::Static => {
                            identity.type_arguments.iter().all(|argument| {
                                satisfies(package, argument, obligation, visiting, context)
                            })
                        }
                    };
                }
                if let Some((send, sync)) = package
                    .projection
                    .foreign_auto_traits(&identity.namespace, &identity.name)
                {
                    return match obligation {
                        AutoTraitObligation::Send => send,
                        AutoTraitObligation::Sync => sync,
                        AutoTraitObligation::Static => {
                            identity.type_arguments.iter().all(|argument| {
                                satisfies(package, argument, obligation, visiting, context)
                            })
                        }
                    };
                }
                let key = format!("{}::{}", identity.namespace, identity.name);
                if !visiting.insert(key.clone()) {
                    return true;
                }
                let result = package
                    .units
                    .iter()
                    .flat_map(|unit| &unit.descriptors)
                    .find(|object| object.identity.base() == identity.base())
                    .is_some_and(|object| match object.kind {
                        ObjectKind::Interface => true,
                        ObjectKind::Class => {
                            let substitutions = object
                                .generic_parameters
                                .iter()
                                .zip(&identity.type_arguments)
                                .map(|(parameter, argument)| {
                                    (parameter.name.clone(), argument.clone())
                                })
                                .collect();
                            effective_object_fields(package, object)
                                .into_iter()
                                .all(|field| {
                                    field.is_static
                                        || satisfies(
                                            package,
                                            &substitute_value_type(
                                                &field.value_type,
                                                &substitutions,
                                            ),
                                            obligation,
                                            visiting,
                                            context,
                                        )
                                })
                        }
                        ObjectKind::Enum => package
                            .units
                            .iter()
                            .flat_map(|unit| &unit.source_enums)
                            .find(|enumeration| enumeration.identity.base() == identity.base())
                            .is_some_and(|enumeration| {
                                let substitutions = object
                                    .generic_parameters
                                    .iter()
                                    .zip(&identity.type_arguments)
                                    .map(|(parameter, argument)| {
                                        (parameter.name.clone(), argument.clone())
                                    })
                                    .collect();
                                enumeration.variants.iter().all(|variant| {
                                    variant.payload.iter().all(|field| {
                                        satisfies(
                                            package,
                                            &substitute_value_type(
                                                &field.value_type,
                                                &substitutions,
                                            ),
                                            obligation,
                                            visiting,
                                            context,
                                        )
                                    })
                                })
                            }),
                        ObjectKind::Trait | ObjectKind::Type => false,
                    });
                visiting.remove(&key);
                result
            }
            // Endpoints share a mutex-protected queue. Moving or sharing
            // an endpoint moves items between tasks, never a shared item ref.
            ValueType::ChannelPair(item)
            | ValueType::ChannelSender(item)
            | ValueType::ChannelReceiver(item) => satisfies(
                package,
                item.value_type_ref(),
                match obligation {
                    AutoTraitObligation::Send | AutoTraitObligation::Sync => {
                        AutoTraitObligation::Send
                    }
                    AutoTraitObligation::Static => AutoTraitObligation::Static,
                },
                visiting,
                context,
            ),
            ValueType::Optional(inner) => satisfies(package, inner, obligation, visiting, context),
            ValueType::MutableReference(inner)
            | ValueType::Iterator(inner)
            | ValueType::IterationStep(inner)
            | ValueType::List(inner)
            | ValueType::Set(inner)
            | ValueType::Tuple(inner, _)
            | ValueType::UnorderedSet(inner)
            | ValueType::ChannelSendOutcome(inner)
            | ValueType::ChannelReceiveOutcome(inner)
            | ValueType::TaskGroup(inner)
            | ValueType::TaskOutcome(inner) => satisfies(
                package,
                inner.value_type_ref(),
                obligation,
                visiting,
                context,
            ),
            ValueType::SharedReference(inner) => match obligation {
                AutoTraitObligation::Send => {
                    satisfies(
                        package,
                        inner.value_type_ref(),
                        AutoTraitObligation::Send,
                        visiting,
                        context,
                    ) && satisfies(
                        package,
                        inner.value_type_ref(),
                        AutoTraitObligation::Sync,
                        visiting,
                        context,
                    )
                }
                AutoTraitObligation::Sync | AutoTraitObligation::Static => satisfies(
                    package,
                    inner.value_type_ref(),
                    obligation,
                    visiting,
                    context,
                ),
            },
            ValueType::Map(key, value)
            | ValueType::Entry(key, value)
            | ValueType::UnorderedMap(key, value) => {
                satisfies(package, key.value_type_ref(), obligation, visiting, context)
                    && satisfies(
                        package,
                        value.value_type_ref(),
                        obligation,
                        visiting,
                        context,
                    )
            }
            // Shared and mutex-backed mutable carriers are Sync; consuming
            // carriers are only Send. Body invocation is a separate concern.
            ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
                if effects.borrowed_environment {
                    return false;
                }
                match obligation {
                    AutoTraitObligation::Send | AutoTraitObligation::Static => true,
                    AutoTraitObligation::Sync => effects.modes.written != InvocationMode::Consuming,
                }
            }
            ValueType::Task(_, transferability) | ValueType::ScopedTask(_, transferability) => {
                match obligation {
                    AutoTraitObligation::Send => *transferability != TaskTransferability::Local,
                    AutoTraitObligation::Sync => false,
                    AutoTraitObligation::Static => true,
                }
            }
            ValueType::TypeParameter(name) => {
                !matches!(obligation, AutoTraitObligation::Static)
                    && context.is_none_or(|(unit, position)| {
                        unit.type_parameter_at(position, name)
                            .and_then(|parameter| parameter.bound.as_ref())
                            .is_some_and(|bound| {
                                interface_bound_proves_trait(package, bound, obligation)
                            })
                    })
            }
            ValueType::ProjectedGeneric(_) => {
                !matches!(obligation, AutoTraitObligation::Static) && context.is_none()
            }
            _ => true,
        }
    }

    satisfies(
        package,
        value_type,
        obligation,
        &mut BTreeSet::new(),
        context,
    )
}

fn interface_bound_proves_trait(
    package: &SemanticPackage,
    bound: &crate::semantics::ObjectIdentity,
    obligation: AutoTraitObligation,
) -> bool {
    let Some((unit, object)) = package.units.iter().find_map(|unit| {
        unit.descriptors
            .iter()
            .find(|object| object.identity.base() == bound.base())
            .map(|object| (unit, object))
    }) else {
        return false;
    };
    if object.kind != ObjectKind::Interface {
        return false;
    }
    let native_traits = package
        .projection
        .item(&bound.namespace, &bound.name)
        .and_then(|item| match &item.kind {
            crate::rust_interop::projection::ProjectedKind::Interface(interface) => {
                Some((interface.send, interface.sync))
            }
            _ => None,
        });
    let (send, sync) = crate::semantics::protocol_transfer_capabilities(
        object,
        native_traits,
        unit.functions.iter().any(|method| {
            method
                .owner_identity
                .as_ref()
                .is_some_and(|owner| owner.base() == object.identity.base())
                && method.is_async
        }),
    );
    match obligation {
        AutoTraitObligation::Send => send,
        AutoTraitObligation::Sync => sync,
        AutoTraitObligation::Static => false,
    }
}

pub(super) fn value_type_is_task_transferable(
    package: &SemanticPackage,
    value_type: &ValueType,
) -> bool {
    match value_type {
        ValueType::Reference(_) | ValueType::MutableReference(_) => false,
        ValueType::Optional(inner) => value_type_is_task_transferable(package, inner),
        ValueType::Union(arms) => arms
            .iter()
            .all(|arm| value_type_is_task_transferable(package, arm)),
        ValueType::Object(identity) => {
            if !identity.namespace.starts_with("/deps/") {
                true
            } else if let Some(capability) = package.native_capability(identity) {
                capability.send
            } else {
                package
                    .projection
                    .projected_type_is_send(&identity.namespace, &identity.name)
            }
        }
        ValueType::ChannelPair(_)
        | ValueType::ChannelSender(_)
        | ValueType::ChannelReceiver(_)
        | ValueType::ChannelSendOutcome(_)
        | ValueType::ChannelReceiveOutcome(_) => {
            value_type_satisfies_auto_trait(package, value_type, AutoTraitObligation::Send)
        }
        ValueType::Iterator(inner)
        | ValueType::IterationStep(inner)
        | ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::Tuple(inner, _)
        | ValueType::UnorderedSet(inner)
        | ValueType::TaskOutcome(inner)
        | ValueType::TaskGroup(inner)
        | ValueType::SharedReference(inner) => {
            value_type_is_task_transferable(package, inner.value_type_ref())
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            value_type_is_task_transferable(package, key.value_type_ref())
                && value_type_is_task_transferable(package, value.value_type_ref())
        }
        // An owning callable carrier can be sent even when calling it
        // produces a local (non-Send) future.
        ValueType::AsyncFunction(_, _, _, effects) => !effects.borrowed_environment,
        ValueType::Task(_, transferability) | ValueType::ScopedTask(_, transferability) => {
            *transferability != TaskTransferability::Local
        }
        _ => true,
    }
}

pub(in crate::semantics) fn value_type_is_owned_static(value_type: &ValueType) -> bool {
    match value_type {
        ValueType::Reference(_) | ValueType::MutableReference(_) => false,
        ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
            !effects.borrowed_environment
        }
        ValueType::Optional(inner) => value_type_is_owned_static(inner),
        ValueType::Union(arms) => arms.iter().all(value_type_is_owned_static),
        ValueType::Iterator(inner)
        | ValueType::IterationStep(inner)
        | ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::Tuple(inner, _)
        | ValueType::UnorderedSet(inner)
        | ValueType::TaskOutcome(inner)
        | ValueType::TaskGroup(inner)
        | ValueType::SharedReference(inner) => value_type_is_owned_static(inner.value_type_ref()),
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            value_type_is_owned_static(key.value_type_ref())
                && value_type_is_owned_static(value.value_type_ref())
        }
        _ => true,
    }
}

// A local override makes calls through its slot local, not the overridden body.
// In particular, unrelated classes may compose the very same trait body.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum FutureSource {
    Body(Span),
    Class(Span),
    Trait(TraitSlot),
}

pub(in crate::semantics) struct FutureOverrides<'a> {
    edges: &'a OverrideEffectEdges,
    parents: BTreeMap<FutureSource, Vec<FutureSource>>,
}

impl<'a> FutureOverrides<'a> {
    pub(in crate::semantics) fn new(edges: &'a OverrideEffectEdges) -> Self {
        Self {
            edges,
            parents: BTreeMap::new(),
        }
    }

    fn source(
        &mut self,
        unit: &SemanticUnit,
        head: &SyntaxNode,
        method: &FunctionContract,
    ) -> FutureSource {
        use FutureSource::{Body, Class, Trait};

        if head.kind != SyntaxKind::MemberExpression {
            return Body(method.span);
        }
        let root = if self.edges.declarations.contains_key(&method.span) {
            Class(method.span)
        } else if !self.edges.traits.is_empty()
            && let Some(receiver) = head
                .children
                .first()
                .and_then(|node| instance_call_identity(unit, node))
            && let Some(slot) = trait_slot(unit, &receiver, method)
            && self.edges.traits.contains_key(&slot)
        {
            Trait(slot)
        } else {
            return Body(method.span);
        };

        // Index only slots reached by concrete async calls. An entry (even
        // with no parents) means its edges are shared by all calls and passes.
        if self.parents.contains_key(&root) {
            return root;
        }
        self.parents.insert(root, Vec::new());
        let mut pending = vec![root];
        while let Some(slot) = pending.pop() {
            let (method, children) = match slot {
                Class(span) => (span, &self.edges.declarations[&span]),
                Trait(key) => (key.1, &self.edges.traits[&key]),
                Body(_) => unreachable!("only virtual slots have overrides"),
            };
            self.parents.entry(Body(method)).or_default().push(slot);
            for &child in children {
                let source = if self.edges.declarations.contains_key(&child.1) {
                    Class(child.1)
                } else if self.edges.traits.contains_key(&child) {
                    Trait(child)
                } else {
                    Body(child.1)
                };
                self.parents
                    .entry(source)
                    .or_insert_with(|| {
                        if !matches!(source, Body(_)) {
                            pending.push(source);
                        }
                        Vec::new()
                    })
                    .push(slot);
            }
        }
        root
    }
}

// A direct call keeps its concrete future. An input loan prevents the task
// itself from being spawned, but not a caller that owns the lender. Propagate
// genuinely local bodies through direct calls before imposing that restriction.
#[derive(Default)]
struct DirectFutures {
    callers: BTreeMap<FutureSource, Vec<Span>>,
    borrowed: Vec<Span>,
    transfer: BTreeMap<Span, TaskTransferability>,
}

impl DirectFutures {
    fn resolve(mut self, overrides: &FutureOverrides<'_>) -> BTreeMap<Span, TaskTransferability> {
        let mut local_slots = BTreeSet::new();
        let mut local = self
            .transfer
            .iter()
            .filter_map(|(&span, &transfer)| {
                (transfer == TaskTransferability::Local).then_some(FutureSource::Body(span))
            })
            .collect::<Vec<_>>();
        while let Some(callee) = local.pop() {
            for &slot in overrides.parents.get(&callee).into_iter().flatten() {
                if local_slots.insert(slot) {
                    local.push(slot);
                }
            }
            for caller in self.callers.remove(&callee).into_iter().flatten() {
                if self.transfer.insert(caller, TaskTransferability::Local)
                    != Some(TaskTransferability::Local)
                {
                    local.push(FutureSource::Body(caller));
                }
            }
        }
        for span in self.borrowed {
            self.transfer.insert(span, TaskTransferability::Local);
        }
        self.transfer
    }
}

fn concrete_input_transfers(package: &SemanticPackage, ty: &ValueType) -> bool {
    value_type_is_task_transferable(package, ty)
        || (crate::semantics::has_explicit_loans(ty, &|_| false)
            && value_type_satisfies_auto_trait(package, ty, AutoTraitObligation::Send))
}

fn awaits_local_value(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    operand: &SyntaxNode,
) -> bool {
    let operand = super::super::ungrouped_expression(operand);
    if operand.kind != SyntaxKind::CallExpression {
        return matches!(
            infer_value_type(unit, operand, &unit.typed_bindings),
            Ok(Some(ValueType::Task(_, TaskTransferability::Local)))
        );
    }
    let Some(callee) = operand.children.first() else {
        return false;
    };
    if !call_base_designator(callee)
        .is_some_and(|head| unit.flow_binding_ids.contains_key(&span_key(head.span)))
        && call_base_contract(unit, operand, &unit.typed_bindings)
            .is_ok_and(|contract| contract.is_some())
    {
        return false;
    }
    let Ok(Some(ValueType::AsyncFunction(_, _, TaskTransferability::Local, _))) =
        infer_value_type(unit, callee, &unit.typed_bindings)
    else {
        return false;
    };
    // Direct channel operations are concrete futures holding the queue and
    // possibly an item. Their local task contract still forbids spawning
    // the operation itself; an erased callable has no such concrete proof.
    if callee.kind == SyntaxKind::MemberExpression
        && let [receiver, _] = callee.children.as_slice()
        && let Ok(Some(endpoint @ (ValueType::ChannelSender(_) | ValueType::ChannelReceiver(_)))) =
            infer_value_type(unit, receiver, &unit.typed_bindings)
    {
        return !value_type_is_task_transferable(package, &endpoint);
    }
    true
}

fn has_concrete_future(
    unit: &SemanticUnit,
    head: &SyntaxNode,
    contract: &FunctionContract,
) -> bool {
    if head.kind == SyntaxKind::Name {
        return contract.owner.is_none() && !contract.is_anonymous;
    }
    // Classes (including composed traits) and static methods emit concrete
    // futures. Interface dispatch instead boxes the future at the slot ABI.
    contract.owner_identity.as_ref().is_some_and(|owner| {
        !owner.namespace.starts_with("/deps/")
            && descriptor_contract(unit, owner)
                .is_some_and(|object| matches!(object.kind, ObjectKind::Class | ObjectKind::Trait))
    })
}

// A transferable future can borrow a Sync input or ignore the borrow.
// An owner kept alive by the enclosing future must itself be Send.
fn lender_transfers(package: &SemanticPackage, unit: &SemanticUnit, value: &SyntaxNode) -> bool {
    infer_value_type(unit, value, &unit.typed_bindings)
        .ok()
        .flatten()
        .is_some_and(|ty| value_type_satisfies_auto_trait(package, &ty, AutoTraitObligation::Send))
}

fn async_boundary_transferability(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    function_span: Span,
    overrides: &mut FutureOverrides<'_>,
    direct: &mut DirectFutures,
) -> TaskTransferability {
    if node.span != function_span
        && matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        )
    {
        return TaskTransferability::Transferable;
    }
    if unit
        .checked_native_await_at(node.span)
        .is_some_and(|plan| !plan.transferable)
    {
        return TaskTransferability::Local;
    }
    if node.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, node).as_deref() == Some("await")
        && node
            .children
            .last()
            .is_some_and(|operand| awaits_local_value(package, unit, operand))
    {
        return TaskTransferability::Local;
    }
    let scoped_await_transferable = (node.kind == SyntaxKind::CallExpression)
        .then(|| {
            unit.projected_call_specializations
                .get(&span_key(node.span))
        })
        .flatten()
        .and_then(|specialization| specialization.scoped_await_transferable);
    if let Some(future_transferable) = scoped_await_transferable {
        let lender_transferable = node
            .children
            .first()
            .and_then(SyntaxNode::type_designator_head)
            .and_then(|head| head.children.first())
            .is_some_and(|receiver| lender_transfers(package, unit, receiver));
        if !future_transferable || !lender_transferable {
            return TaskTransferability::Local;
        }
    }
    let mut boundary = TaskTransferability::Transferable;
    if node.kind == SyntaxKind::CallExpression
        && scoped_await_transferable.is_none()
        && let Ok(Some(contract)) = call_base_contract(unit, node, &unit.typed_bindings)
        && contract.is_async
        && let Some(callee) = node.children.first()
        && let Some(head) = call_base_designator(callee)
        && !unit.flow_binding_ids.contains_key(&span_key(head.span))
    {
        if contract.task_transferability == TaskTransferability::Local
            && projected_function_for_call(
                package,
                unit,
                callee,
                crate::syntax::call_is_unsafe(node),
            )
            .is_some()
        {
            boundary = TaskTransferability::RustProven;
        } else if has_concrete_future(unit, head, contract) {
            if let Some(arguments) = node.children.get(1) {
                for (index, parameter) in contract.parameters.iter().enumerate() {
                    if matches!(parameter.value_type, Some(ValueType::Reference(_)))
                        && let Some(value) = crate::semantics::argument_for_parameter(
                            unit, arguments, contract, index,
                        )
                        && crate::semantics::ownership::is_computed_value(value)
                        && !lender_transfers(package, unit, value)
                    {
                        return TaskTransferability::Local;
                    }
                }
            }
            let source = overrides.source(unit, head, contract);
            direct
                .callers
                .entry(source)
                .or_default()
                .push(function_span);
        } else if contract.task_transferability == TaskTransferability::Local {
            return TaskTransferability::Local;
        }
    }
    node.children
        .iter()
        .map(|child| {
            async_boundary_transferability(package, unit, child, function_span, overrides, direct)
        })
        .chain([boundary])
        .min_by_key(|transferability| match transferability {
            TaskTransferability::Local => 0,
            TaskTransferability::RustProven => 1,
            TaskTransferability::Transferable => 2,
        })
        .expect("the node contributes its own boundary")
}

fn direct_futures(package: &SemanticPackage, overrides: &mut FutureOverrides<'_>) -> DirectFutures {
    fn callable_nodes<'a>(node: &'a SyntaxNode, nodes: &mut BTreeMap<Span, &'a SyntaxNode>) {
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            nodes.insert(node.span, node);
        }
        for child in &node.children {
            callable_nodes(child, nodes);
        }
    }
    // Same-namespace units also carry sibling declarations. Only the owner
    // has the body and binding events for the declaration's byte offsets.
    let mut direct = DirectFutures::default();
    for unit in &package.units {
        // Projected declarations have no source body to infer. Keep their
        // explicit boundary contract (including Rust-owned callback entry).
        if unit.namespace.starts_with("/deps/")
            || !unit.local_functions().any(|contract| contract.is_async)
        {
            continue;
        }
        let mut nodes = BTreeMap::new();
        callable_nodes(&unit.tree.root, &mut nodes);
        let mut suspensions = Vec::new();
        collect_suspension_points(unit, &unit.tree.root, &mut suspensions);
        unit.functions
            .iter()
            .filter(|contract| contract.is_async && contract.span.file == unit.source.id())
            .for_each(|contract| {
                let boundary =
                    nodes
                        .get(&contract.span)
                        .map_or(TaskTransferability::Transferable, |node| {
                            async_boundary_transferability(
                                package,
                                unit,
                                node,
                                contract.span,
                                overrides,
                                &mut direct,
                            )
                        });
                if contract.parameters.iter().any(|parameter| {
                    parameter
                        .value_type
                        .as_ref()
                        .is_some_and(|ty| crate::semantics::has_explicit_loans(ty, &|_| false))
                }) {
                    direct.borrowed.push(contract.span);
                }
                let values_transfer = contract.parameters.iter().all(|parameter| {
                    parameter
                        .value_type
                        .as_ref()
                        .is_none_or(|value_type| concrete_input_transfers(package, value_type))
                }) && unit.typed_bindings.iter().all(|binding| {
                    if binding.span.start < contract.span.start
                        || binding.span.end > contract.span.end
                        || concrete_input_transfers(package, &binding.value_type)
                    {
                        return true;
                    }
                    let Some(events) = package.binding_events.get(&span_key(binding.span)) else {
                        return true;
                    };
                    let live_across_suspension = suspensions.iter().any(|suspension| {
                        suspension.start >= binding.visible_from
                            && suspension.end <= contract.span.end
                            && events.iter().any(|event| {
                                matches!(
                                    event,
                                    BindingEvent::Read { span, .. }
                                        if span.start > suspension.end
                                )
                            })
                    });
                    !live_across_suspension
                });
                let transferability = if boundary == TaskTransferability::Local || !values_transfer
                {
                    TaskTransferability::Local
                } else {
                    boundary
                };
                direct.transfer.insert(contract.span, transferability);
            });
    }
    direct
}

pub(in crate::semantics) fn infer_task_transferability(
    package: &mut SemanticPackage,
    overrides: &mut FutureOverrides<'_>,
) -> bool {
    let updates = direct_futures(package, overrides).resolve(overrides);
    let mut changed = false;
    for unit in &mut package.units {
        for contract in &mut unit.functions {
            if let Some(transferability) = updates.get(&contract.span) {
                changed |= contract.task_transferability != *transferability;
                contract.task_transferability = *transferability;
            }
        }
    }
    for unit in &mut package.units {
        for contract in &mut unit.functions {
            if !contract.is_async {
                continue;
            }
            contract.execution_requirements.tasks.local =
                contract.task_transferability == TaskTransferability::Local;
            contract.execution_requirements.tasks.transferable =
                contract.task_transferability != TaskTransferability::Local;
        }
    }
    synchronize_execution_requirements(package);
    changed
}

pub(in crate::semantics) fn synchronize_execution_requirements(package: &mut SemanticPackage) {
    let contracts = package
        .units
        .iter()
        .flat_map(|unit| &unit.functions)
        .map(|contract| {
            (
                span_key(contract.span),
                (
                    contract.task_transferability,
                    contract.execution_requirements,
                ),
            )
        })
        .collect::<BTreeMap<_, _>>();
    for unit in &mut package.units {
        for contract in unit
            .function_aliases
            .values_mut()
            .chain(unit.function_contracts_by_span.values_mut())
        {
            if let Some((transferability, requirements)) = contracts.get(&span_key(contract.span)) {
                contract.task_transferability = *transferability;
                contract.execution_requirements = *requirements;
            }
        }
    }
    let mut requirements = crate::execution::ExecutionRequirements::default();
    for contract in package
        .units
        .iter()
        .flat_map(|unit| &unit.functions)
        .filter(|contract| {
            contract.is_async
                && (contract.name == "main" || package.function_is_referenced(contract.span))
        })
    {
        requirements.merge(contract.execution_requirements);
    }
    package.execution_requirements = requirements;
    if package
        .units
        .iter()
        .flat_map(|unit| &unit.functions)
        .any(|contract| contract.name == "main" && contract.is_async)
    {
        package.execution_requirements.runtime.context = true;
        package.execution_requirements.runtime.wake_support = true;
    }
    if package.units.iter().any(|unit| {
        unit.typed_bindings
            .iter()
            .any(|binding| binding.value_type == ValueType::TaskScope)
    }) {
        package.execution_requirements.runtime.wake_support = true;
    }
    if package.units.iter().any(|unit| {
        [
            "host-read-async",
            "host-write-async",
            "host-stream-read-into-async",
            "host-tcp-read-into-async",
            "host-tls-read-into-async",
            "host-tcp-connect-async",
            "host-tcp-connect-host-async",
            "host-tcp-accept-async",
            "host-tcp-read-async",
            "host-tcp-write-async",
            "host-udp-send-to-async",
            "host-udp-receive-from-async",
            "host-dns-lookup-async",
            "host-tls-client-async",
            "host-tls-read-async",
            "host-tls-write-async",
            "host-tls-shutdown-async",
            "host-time-sleep-until",
            "host-process-signal-next",
            "host-child-spawn",
            "host-child-capture-async",
            "host-child-wait",
            "host-child-send-signal",
            "host-child-write",
            "host-child-close-input",
            "host-child-read-stdout",
            "host-child-read-stderr",
        ]
        .iter()
        .any(|name| unit.source.text().contains(name))
    }) {
        package.execution_requirements.runtime.context = true;
        package.execution_requirements.runtime.wake_support = true;
        package.execution_requirements.runtime.blocking_delegation = true;
    }
}

pub(in crate::semantics) fn validate_suspension_ownership(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    for unit in &package.units {
        let mut awaits = Vec::new();
        collect_suspension_points(unit, &unit.tree.root, &mut awaits);
        for contract in unit.local_functions().filter(|contract| contract.is_async) {
            for binding in unit.typed_bindings.iter().filter(|binding| {
                matches!(
                    binding.value_type,
                    ValueType::Reference(_) | ValueType::MutableReference(_)
                ) && binding.span.file == contract.span.file
                    && binding.span.start >= contract.span.start
                    && binding.span.end <= contract.span.end
            }) {
                let Some(events) = package.binding_events.get(&span_key(binding.span)) else {
                    continue;
                };
                if let Some(suspension) = awaits.iter().find(|suspension| {
                    unit.containing_function(**suspension)
                        .is_some_and(|owner| owner.span == contract.span)
                        && suspension.start >= binding.visible_from
                        && suspension.end <= contract.span.end
                        && events.iter().any(|event| {
                            matches!(
                                event,
                                BindingEvent::Read { span, .. } if span.start > suspension.end
                            )
                        })
                        && !reference_has_stable_lender(
                            package,
                            unit,
                            contract,
                            binding,
                            **suspension,
                        )
                }) {
                    return Err(failure(
                        &unit.source,
                        "T0073",
                        format!(
                            "non-owning reference `{}` remains live across `await`; end its use before suspension or transfer owned state",
                            binding.name
                        ),
                        *suspension,
                    ));
                }
            }
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "Keeps task consumption traversal and its diagnostics together."
)]
pub(in crate::semantics) fn validate_task_consumption(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    fn discarded_task(
        unit: &SemanticUnit,
        node: &SyntaxNode,
    ) -> Result<Option<Span>, SemanticFailure> {
        for child in &node.children {
            if node.kind == SyntaxKind::Block
                && child.kind == SyntaxKind::CallExpression
                && matches!(
                    infer_value_type(unit, child, &unit.typed_bindings)?,
                    Some(
                        ValueType::Task(_, _)
                            | ValueType::ScopedTask(_, _)
                            | ValueType::TaskGroup(_)
                    )
                )
            {
                return Ok(Some(child.span));
            }
            if let Some(span) = discarded_task(unit, child)? {
                return Ok(Some(span));
            }
        }
        Ok(None)
    }

    fn consumed(
        unit: &SemanticUnit,
        node: &SyntaxNode,
        binding: &TypedBinding,
        consuming: bool,
    ) -> bool {
        let move_operand = node.kind == SyntaxKind::UnaryExpression
            && unary_operator_text(unit, node).as_deref() == Some("move");
        let await_operand = node.kind == SyntaxKind::UnaryExpression
            && unary_operator_text(unit, node).as_deref() == Some("await");
        let assignment_value = node.kind == SyntaxKind::Assignment;
        let task_consumer = node.kind == SyntaxKind::CallExpression
            && node.children.first().is_some_and(|callee| {
                let [receiver, member] = callee.children.as_slice() else {
                    return false;
                };
                callee.kind == SyntaxKind::MemberExpression
                    && matches!(
                        infer_value_type(unit, receiver, &unit.typed_bindings),
                        Ok(Some(ValueType::TaskScope | ValueType::TaskGroup(_)))
                    )
                    && matches!(node_text(&unit.source, member), "join" | "spawn")
            });
        if consuming
            && node.kind == SyntaxKind::Name
            && node_text(&unit.source, node) == binding.name
            && unit
                .typed_bindings
                .iter()
                .rev()
                .find(|candidate| {
                    candidate.name == binding.name
                        && candidate.is_visible_at(unit.source.id(), node.span.start)
                })
                .is_some_and(|candidate| candidate.span == binding.span)
        {
            return true;
        }
        node.children.iter().enumerate().any(|(index, child)| {
            consumed(
                unit,
                child,
                binding,
                consuming
                    || move_operand
                    || await_operand
                    || (assignment_value && index == 1)
                    || (task_consumer && index == 1),
            )
        })
    }

    for unit in &package.units {
        if let Some(span) = discarded_task(unit, &unit.tree.root)? {
            return Err(failure(
                &unit.source,
                "T0076",
                "task must be awaited, joined, or bound for later consumption",
                span,
            ));
        }
        for binding in unit.typed_bindings.iter().filter(|binding| {
            matches!(
                binding.value_type,
                ValueType::Task(_, _) | ValueType::ScopedTask(_, _)
            )
        }) {
            if !consumed(unit, &unit.tree.root, binding, false) {
                return Err(failure(
                    &unit.source,
                    "T0076",
                    format!(
                        "task `{}` must be awaited or joined before its scope ends",
                        binding.name
                    ),
                    binding.span,
                ));
            }
        }
    }

    Ok(())
}
pub(in crate::semantics) fn validate_task_transferability(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    fn visit(unit: &SemanticUnit, node: &SyntaxNode) -> Result<Option<Span>, SemanticFailure> {
        if node.kind == SyntaxKind::CallExpression
            && let Some(callee) = node.children.first()
            && callee.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = callee.children.as_slice()
            && node_text(&unit.source, member) == "spawn"
            && matches!(
                infer_value_type(unit, receiver, &unit.typed_bindings)?,
                Some(ValueType::TaskScope | ValueType::TaskGroup(_))
            )
            && let Some(arguments) = node.children.get(1)
            && let Some(argument) = arguments.children.first()
        {
            let callable = argument.children.last().unwrap_or(argument);
            if matches!(
                infer_value_type(unit, callable, &unit.typed_bindings)?,
                Some(
                    ValueType::AsyncFunction(_, _, TaskTransferability::Local, _)
                        | ValueType::Task(_, TaskTransferability::Local)
                )
            ) {
                return Ok(Some(callable.span));
            }
        }
        for child in &node.children {
            if let Some(span) = visit(unit, child)? {
                return Ok(Some(span));
            }
        }
        Ok(None)
    }

    for unit in &package.units {
        for binding in &unit.typed_bindings {
            if let ValueType::TaskGroup(item) = &binding.value_type
                && (!value_type_satisfies_auto_trait(
                    package,
                    item.value_type_ref(),
                    AutoTraitObligation::Send,
                ) || !value_type_is_owned_static(item.value_type_ref()))
            {
                return Err(failure(
                    &unit.source,
                    "T0104",
                    "task-group child results must be transferable owned values",
                    binding.span,
                ));
            }
        }
    }
    if package.execution_strategy != crate::execution::ExecutionStrategy::Parallel {
        return Ok(());
    }
    for unit in &package.units {
        if let Some(span) = visit(unit, &unit.tree.root)? {
            return Err(failure(
                &unit.source,
                "T0104",
                "executor-local async callable cannot be spawned by the threaded executor",
                span,
            ));
        }
    }
    Ok(())
}
