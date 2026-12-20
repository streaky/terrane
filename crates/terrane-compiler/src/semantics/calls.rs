use super::bindings::projected_function_binding_for_call;
use super::prelude::*;
use crate::rust_interop::projection::{
    NativeOperation, ProjectedParameter, checked_calls::BoundNativeCall,
    instantiate_receiver_lifetimes,
};
use std::borrow::Cow;

// Declaration collection and import materialization finish before validation.
// Later effect/lender updates refine these entries in place.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Declaration(usize, usize);

impl Declaration {
    pub(crate) fn owner(self, package: &SemanticPackage) -> &SemanticUnit {
        &package.units[self.0]
    }

    pub(super) fn get(self, package: &SemanticPackage) -> &FunctionContract {
        &self.owner(package).functions[self.1]
    }
}

#[derive(Clone, Copy, Debug)]
enum Selection {
    Declaration(Declaration),
    Record(usize),
    Closed(usize),
}

/// Ordinary sites point straight at the owning unit, never a namespace copy.
/// Only distinct closed signatures (including synthesized constructors) need storage.
#[derive(Clone, Debug, Default)]
pub(super) struct CheckedCalls {
    pub(super) native: BTreeMap<Span, CheckedNativeCall>,
    selected: BTreeMap<Span, Selection>,
    closed: Vec<(Option<Declaration>, FunctionContract)>,
    /// Written operand to parameter permutation, only for non-positional calls.
    reordered: BTreeMap<Span, Box<[usize]>>,
    /// Read-only operands with no lender binding. Check escape against final dispatch.
    temporary_loans: BTreeSet<Span>,
    /// An indirect call has no declaration or body to consult later. Keep the
    /// places its selected signature proved safe to observe synchronously.
    pub(super) indirect_observations: BTreeSet<Span>,
}

impl CheckedCalls {
    pub(super) fn closed_mut(&mut self) -> impl Iterator<Item = &mut FunctionContract> {
        self.closed.iter_mut().map(|(_, contract)| contract)
    }
}

impl SemanticUnit {
    pub(crate) fn checked_contract_at<'a>(
        &'a self,
        package: &'a SemanticPackage,
        span: Span,
    ) -> Option<&'a FunctionContract> {
        self.checked_callee_at(package, span)
            .map(|(selected, _, _)| selected)
    }

    pub(crate) fn checked_callee_at<'a>(
        &'a self,
        package: &'a SemanticPackage,
        span: Span,
    ) -> Option<(&'a FunctionContract, Option<Declaration>, bool)> {
        let calls = self.checked_calls.get()?;
        let selection = *calls.selected.get(&span)?;
        Some(match selection {
            Selection::Declaration(id) => (id.get(package), Some(id), false),
            Selection::Closed(index) | Selection::Record(index) => {
                let (id, contract) = &calls.closed[index];
                (contract, *id, matches!(selection, Selection::Record(_)))
            }
        })
    }

    /// A possible callback invocation, not a declaration selection. Use the same
    /// erased signature and assignment rules as validation, never the callee spelling.
    pub(crate) fn indirect_call_accepts(&self, call: &SyntaxNode, actual: &ValueType) -> bool {
        if self.checked_calls.get().is_none_or(|calls| {
            calls.selected.contains_key(&call.span) || calls.native.contains_key(&call.span)
        }) {
            return false;
        }
        matches!(
            indirect_signature(self, &call.children[0], &self.typed_bindings),
            Ok(Some(expected @ (ValueType::Function(..) | ValueType::AsyncFunction(..))))
                if super::types::value_types_compatible(&self.descriptors, &expected, actual)
        )
    }

    pub(crate) fn borrows_temporary(&self, span: Span) -> bool {
        self.checked_calls
            .get()
            .is_some_and(|calls| calls.temporary_loans.contains(&span))
    }

    pub(crate) fn checked_argument_slots(&self, span: Span) -> &[usize] {
        self.checked_calls
            .get()
            .and_then(|calls| calls.reordered.get(&span))
            .map_or(&[], Box::as_ref)
    }

    /// Visit supplied values in evaluation order, not declaration order. Earlier
    /// passes can inspect valid operands before call validation reports bad layouts.
    /// Once selected, the checked permutation is authoritative.
    pub(crate) fn call_arguments<'n, 'p>(
        &self,
        call: &'n SyntaxNode,
        contract: &'p FunctionContract,
    ) -> impl Iterator<Item = Result<(usize, &'p ParameterContract, &'n SyntaxNode), SemanticFailure>>
    {
        let checked = self
            .checked_calls
            .get()
            .filter(|calls| calls.selected.contains_key(&call.span));
        let slots = self.checked_argument_slots(call.span);
        let scalar = checked.and_then(|calls| match calls.native.get(&call.span) {
            Some(CheckedNativeCall::Scalar { operands, .. }) => Some(operands),
            _ => None,
        });
        let mut named = false;
        call.children[1]
            .children
            .iter()
            .enumerate()
            .map(move |(position, argument)| {
                let (index, parameter) = if checked.is_some() {
                    let index = if let Some(operands) = scalar {
                        operands[position].0
                    } else {
                        slots
                            .get(position)
                            .copied()
                            .unwrap_or_else(|| position.min(contract.parameters.len() - 1))
                    };
                    (index, &contract.parameters[index])
                } else {
                    resolve_call_parameter(self, argument, contract, position, &mut named)?
                };
                Ok((
                    index,
                    parameter,
                    argument.children.last().unwrap_or(argument),
                ))
            })
    }
}

struct CallChecks<'a> {
    contracts: &'a BTreeMap<Span, Declaration>,
    applications: BTreeMap<Span, Vec<usize>>,
    checked: CheckedCalls,
}

impl CallChecks<'_> {
    fn record(
        &mut self,
        package: &SemanticPackage,
        span: Span,
        selected: Cow<'_, FunctionContract>,
        record: bool,
    ) {
        let declaration = self.contracts.get(&selected.span).copied();
        let selection = if let Some(id) = declaration
            && (std::ptr::eq(id.get(package), selected.as_ref())
                || id.get(package) == selected.as_ref())
        {
            Selection::Declaration(id)
        } else {
            let variants = self.applications.entry(selected.span).or_default();
            let index = variants
                .iter()
                .copied()
                .find(|&index| &self.checked.closed[index].1 == selected.as_ref())
                .unwrap_or_else(|| {
                    let index = self.checked.closed.len();
                    self.checked
                        .closed
                        .push((declaration, selected.into_owned()));
                    variants.push(index);
                    index
                });
            if record {
                Selection::Record(index)
            } else {
                Selection::Closed(index)
            }
        };
        self.checked.selected.insert(span, selection);
    }
}

/// Result inference and argument checking must report the same broken binding
/// at its producer, before a dependent member or callback can mask the error.
pub(super) fn resolve_native_call<'a>(
    package: &'a SemanticPackage,
    unit: &SemanticUnit,
    callee: &SyntaxNode,
    is_unsafe: bool,
) -> Result<Option<BoundNativeCall<'a>>, SemanticFailure> {
    projected_function_binding_for_call(package, unit, callee, is_unsafe).map_err(|error| {
        let name = function_contract_for_call_with_safety(package, unit, callee, is_unsafe)
            .map_or_else(
                || node_text(&unit.source, callee),
                |contract| contract.name.as_str(),
            );
        failure(
            &unit.source,
            "T0119",
            format!("`{name}`: {error}"),
            callee.span,
        )
    })
}

pub(super) fn validate_calls(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    let contracts = package
        .units
        .iter()
        .enumerate()
        .flat_map(|(owner, unit)| {
            unit.functions
                .iter()
                .enumerate()
                .filter(move |(_, contract)| contract.span.file == unit.source.id())
                .map(move |(index, contract)| (contract.span, Declaration(owner, index)))
        })
        .collect();
    let work = super::parallel::source_work(&package.units);
    super::parallel::try_for_each_unit(package.units.iter(), work, |unit| {
        let bindings = call_site_bindings(unit, None);
        let mut checks = CallChecks {
            contracts: &contracts,
            applications: BTreeMap::new(),
            checked: CheckedCalls::default(),
        };
        validate_call_nodes(
            package,
            unit,
            &unit.tree.root,
            &mut checks,
            None,
            &bindings,
            false,
        )?;
        unit.checked_calls
            .set(checks.checked)
            .expect("check each semantic unit once");
        Ok(())
    })?;
    super::shared_reentry::validate(package)
}

pub(super) fn validate_string_member_expression(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Result<(), SemanticFailure> {
    let member = (node.kind == SyntaxKind::MemberExpression)
        .then(|| node.children.get(1))
        .flatten()
        .map(|member| node_text(&unit.source, member));
    let call_member = (node.kind == SyntaxKind::CallExpression)
        .then(|| node.children.first())
        .flatten()
        .filter(|callee| callee.kind == SyntaxKind::MemberExpression)
        .and_then(|callee| callee.children.get(1))
        .map(|member| node_text(&unit.source, member));
    if call_member == Some("append-utf8-ranges")
        && let [callee, arguments] = node.children.as_slice()
        && let [receiver, _] = callee.children.as_slice()
        && infer_receiver_value_type(unit, receiver, bindings)?
            == Some(ValueType::Scalar(ScalarType::Bytes))
    {
        let Some(ValueType::Function(parameters, _, _)) =
            infer_member_value_type(unit, callee, bindings)?
        else {
            unreachable!("byte range member has a fixed callable contract");
        };
        if arguments.children.len() != parameters.len()
            || arguments
                .children
                .iter()
                .any(|argument| argument.children.len() > 1)
        {
            return Err(failure(
                &unit.source,
                "T0012",
                "append-utf8-ranges expects four positional arguments",
                arguments.span,
            ));
        }
        for ((argument, parameter), name) in arguments.children.iter().zip(&parameters).zip([
            "output",
            "delimiter",
            "separator",
            "predicate",
        ]) {
            let value = argument.children.last().unwrap_or(argument);
            if let Some(actual) =
                super::expressions::infer_boundary_value_type(unit, value, bindings)?
            {
                super::types::validate_value_destination(
                    unit,
                    name,
                    parameter.value_type_ref(),
                    &actual,
                    value,
                    "T0012",
                )?;
            }
        }
    }
    if member == Some("length") || matches!(call_member, Some("concat" | "join")) {
        infer_value_type(unit, node, bindings)?;
    }
    Ok(())
}

fn assigned_value_expression(node: &SyntaxNode) -> Option<&SyntaxNode> {
    match node.kind {
        SyntaxKind::Binding | SyntaxKind::Assignment => {
            let target_span = node.children.first()?.span;
            node.children.iter().rev().find(|child| {
                child.span != target_span
                    && !matches!(
                        child.kind,
                        SyntaxKind::Visibility
                            | SyntaxKind::DeclarationQualifier
                            | SyntaxKind::TypeExpression
                    )
            })
        }
        SyntaxKind::ReturnStatement => node.children.first(),
        _ => None,
    }
}

fn validate_call_nodes<'a>(
    package: &SemanticPackage,
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
    checks: &mut CallChecks<'_>,
    active_function: Option<&'a FunctionContract>,
    scoped_bindings: &[TypedBinding],
    direct_callee: bool,
) -> Result<(), SemanticFailure> {
    if matches!(
        node.kind,
        SyntaxKind::ImportDeclaration
            | SyntaxKind::ObjectImport
            | SyntaxKind::ImportSelection
            | SyntaxKind::ImportAlias
            | SyntaxKind::NamespaceDeclaration
            | SyntaxKind::TypeExpression
    ) {
        return Ok(());
    }
    if !direct_callee && !package.projection.checked_calls.is_empty() {
        validate_invocation_only_callable_reference(package, unit, node)?;
    }
    let entered_function = is_function_node(node)
        .then(|| checks.contracts.get(&node.span).map(|id| id.get(package)))
        .flatten();
    let active_function = entered_function.or(active_function);
    let function_bindings =
        entered_function.map(|contract| call_site_bindings(unit, Some(contract)));
    let scoped_bindings = function_bindings.as_deref().unwrap_or(scoped_bindings);
    match validate_node_call_contracts(
        package,
        unit,
        node,
        checks,
        active_function,
        scoped_bindings,
    )? {
        CallTraversal::Macro => {
            return validate_macro_arguments(
                package,
                unit,
                node,
                checks,
                active_function,
                scoped_bindings,
            );
        }
        CallTraversal::Print => {
            return validate_print_arguments(
                package,
                unit,
                node,
                checks,
                active_function,
                scoped_bindings,
            );
        }
        CallTraversal::Ordinary => {}
    }
    if validate_loop_calls(
        package,
        unit,
        node,
        checks,
        active_function,
        scoped_bindings,
    )? {
        return Ok(());
    }
    validate_string_member_expression(unit, node, scoped_bindings)?;
    validate_coercion_family_expression(unit, node)?;
    for (index, child) in node.children.iter().enumerate() {
        if is_nonvalue_call_child(node, index, child) {
            continue;
        }
        let (child, direct_callee) = match (node.kind, index) {
            (SyntaxKind::CallExpression, 0) => {
                if let Some((source, _)) = numeric_coercion_call(&unit.source, child) {
                    (source, false)
                } else {
                    (child, true)
                }
            }
            (SyntaxKind::GroupExpression | SyntaxKind::AppliedType, 0) => (child, direct_callee),
            _ => (child, false),
        };
        validate_call_nodes(
            package,
            unit,
            child,
            checks,
            active_function,
            scoped_bindings,
            direct_callee,
        )?;
    }
    Ok(())
}

fn is_nonvalue_call_child(parent: &SyntaxNode, index: usize, child: &SyntaxNode) -> bool {
    if child.kind != SyntaxKind::Name {
        return false;
    }
    if parent.kind == SyntaxKind::Binding {
        // The broad syntax role labels every direct Name child of a binding,
        // including a bare reference in its initializer.
        return parent.assignment_target() == Some(child);
    }
    matches!(
        parent.kind.child_field(index, child.kind),
        "name"
            | "member"
            | "variant"
            | "variant-name"
            | "parameter-name"
            | "associated-name"
            | "annotation-type"
            | "modifier-type"
            | "target"
    ) || index == 0
        && (parent.kind == SyntaxKind::Parameter
            || parent.kind == SyntaxKind::Argument && parent.children.len() > 1)
}

fn validate_invocation_only_callable_reference(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    use crate::rust_interop::projection::ProjectedParameter;

    if !matches!(
        node.kind,
        SyntaxKind::Name | SyntaxKind::StaticMemberExpression | SyntaxKind::MemberExpression
    ) {
        return Ok(());
    }
    let Some(function) = projected_function_for_call(package, unit, node, false) else {
        return Ok(());
    };
    let message = if function.conditional_factory.is_some() {
        "native conditional factories are invocation-only; call the factory directly"
    } else if function.scoped_await.is_some() {
        "native borrowed async methods are invocation-only; call and await the method directly"
    } else if matches!(
        node.kind,
        SyntaxKind::Name | SyntaxKind::StaticMemberExpression
    ) && function
        .parameters
        .iter()
        .any(ProjectedParameter::requires_static_text_literal)
    {
        "native operations requiring a static string literal are invocation-only"
    } else {
        return Ok(());
    };
    Err(failure(&unit.source, "T0119", message, node.span))
}

#[inline(never)]
fn validate_loop_calls<'a>(
    package: &SemanticPackage,
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
    checks: &mut CallChecks<'_>,
    active_function: Option<&'a FunctionContract>,
    scoped_bindings: &[TypedBinding],
) -> Result<bool, SemanticFailure> {
    if let [target, collection, block] = node.children.as_slice()
        && node.kind == SyntaxKind::ForStatement
        && target.kind == SyntaxKind::ForTarget
    {
        validate_call_nodes(
            package,
            unit,
            collection,
            checks,
            active_function,
            scoped_bindings,
            false,
        )?;
        let collection_type =
            infer_value_type(unit, collection, scoped_bindings)?.ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0016",
                    "collection iteration requires an iterable value",
                    collection.span,
                )
            })?;
        let item_type = iterable_item_type(package, unit, collection_type).map_err(
            |(code, message, span)| {
                failure(&unit.source, code, message, span.unwrap_or(collection.span))
            },
        )?;
        let mut loop_bindings = scoped_bindings.to_vec();
        loop_bindings.extend(iteration_target_bindings(
            unit,
            target,
            collection.span.end,
            block.span,
            item_type,
        )?);
        validate_call_nodes(
            package,
            unit,
            block,
            checks,
            active_function,
            &loop_bindings,
            false,
        )?;
        return Ok(true);
    }
    Ok(false)
}

enum CallTraversal {
    Ordinary,
    Macro,
    Print,
}

// Per-call contract copies must not remain on the recursive traversal stack.
#[inline(never)]
#[expect(
    clippy::too_many_lines,
    reason = "one node validates callable forms in diagnostic precedence order"
)]
fn validate_node_call_contracts<'a>(
    package: &SemanticPackage,
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
    checks: &mut CallChecks<'_>,
    active_function: Option<&'a FunctionContract>,
    scoped_bindings: &[TypedBinding],
) -> Result<CallTraversal, SemanticFailure> {
    super::expressions::validate_static_owner(unit, node)?;
    if node.kind == SyntaxKind::Name && projected_macro_for_call(package, unit, node).is_some() {
        return Err(failure(
            &unit.source,
            "T0119",
            "native macros are invocation-only operations, not callable values",
            node.span,
        ));
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, _] = node.children.as_slice()
        && let Some(item) = projected_macro_for_call(package, unit, callee)
    {
        if crate::syntax::call_is_unsafe(node) {
            return Err(failure(
                &unit.source,
                "T0119",
                "native macro invocations must satisfy the safe Rust expression contract",
                node.span,
            ));
        }
        let binding = super::macros::macro_binding(package, unit, item, node.span)?;
        checks
            .checked
            .native
            .insert(node.span, CheckedNativeCall::Macro(binding.path().into()));
        return Ok(CallTraversal::Macro);
    }
    if node.kind == SyntaxKind::UnaryExpression
        && unary_operator_text(unit, node).as_deref() == Some("await")
        && !active_function.is_some_and(|function| function.is_async)
    {
        return Err(failure(
            &unit.source,
            "T0028",
            "`await` is valid only inside an async callable",
            node.span,
        ));
    }

    if let Some(value) = assigned_value_expression(node) {
        super::expressions::validate_applied_collection_type_value(unit, value)?;
    }
    if matches!(
        node.kind,
        SyntaxKind::IfStatement | SyntaxKind::WhileStatement
    ) && let Some(condition) = node.children.first()
    {
        super::expressions::validate_applied_collection_type_value(unit, condition)?;
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(arguments) = node.children.get(1)
    {
        for argument in &arguments.children {
            super::expressions::validate_applied_collection_type_value(
                unit,
                argument.children.last().unwrap_or(argument),
            )?;
        }
    }
    validate_resolved_assignment(package, unit, node, checks.contracts)?;
    validate_numeric_coercion_call(unit, node, scoped_bindings)?;
    if node.kind == SyntaxKind::CallExpression
        && let Some(arguments) = node.children.get(1)
    {
        for argument in &arguments.children {
            let value = argument.children.last().unwrap_or(argument);
            infer_value_type(unit, value, scoped_bindings)?;
        }
    }
    let mut requested_unsafe = false;
    let mut declaration = None;
    let mut selected_native = None;
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first()
    {
        let head = callee.type_designator_head().unwrap_or(callee);
        requested_unsafe = crate::syntax::call_is_unsafe(node)
            || crate::syntax::call_is_unsafe(callee)
            || crate::syntax::call_is_unsafe(head);
        declaration = if head.kind == SyntaxKind::Name {
            super::namespaces::named_function(package, unit, head, requested_unsafe)
                .and_then(|symbol| checks.contracts.get(&symbol.declaration_span?))
                .map(|id| id.get(package))
        } else {
            function_contract_for_call_with_safety(package, unit, head, requested_unsafe).map(
                |contract| {
                    // Re-exported functions and inherited methods can be namespace copies.
                    // Applied interfaces share a source span but have their own owner.
                    checks
                        .contracts
                        .get(&contract.span)
                        .map(|id| id.get(package))
                        .filter(|source| source.owner_identity == contract.owner_identity)
                        .unwrap_or(contract)
                },
            )
        };
        if !package.projection.checked_calls.is_empty() {
            selected_native = resolve_native_call(package, unit, callee, requested_unsafe)?;
        }
        if let (Some(contract), Some(BoundNativeCall::Scalar(binding)), [_, arguments]) =
            (declaration, selected_native, node.children.as_slice())
        {
            let mut operands = Vec::with_capacity(arguments.children.len());
            validate_call_arguments(
                package,
                unit,
                node,
                contract,
                scoped_bindings,
                CallAbi::Scalar(&mut operands),
                &mut checks.checked.temporary_loans,
            )?;
            checks.record(package, node.span, Cow::Borrowed(contract), false);
            checks.checked.native.insert(
                node.span,
                CheckedNativeCall::Scalar {
                    binding: binding.clone(),
                    operands: operands.into_boxed_slice(),
                },
            );
            return Ok(CallTraversal::Ordinary);
        }
        let opposite = declaration
            .is_none()
            .then(|| {
                function_contract_for_call_with_safety(package, unit, callee, !requested_unsafe)
            })
            .flatten();
        if declaration.is_none() && (requested_unsafe || opposite.is_some()) {
            let invocation = node_text(&unit.source, callee);
            let name = callee
                .children
                .last()
                .map_or(invocation, |member| node_text(&unit.source, member));
            let (message, help) = if requested_unsafe && opposite.is_some() {
                (
                    format!("`{name}` has no unsafe function declaration"),
                    format!("remove `unsafe` to call the safe `{name}` declaration"),
                )
            } else if requested_unsafe {
                (
                    format!("unsafe call `{name}` has no matching unsafe function declaration"),
                    format!("declare `unsafe function {name}` before calling it as unsafe"),
                )
            } else {
                (
                    format!("`{name}` is declared only as an unsafe function"),
                    format!("write `unsafe {invocation}; ...` to select the unsafe declaration"),
                )
            };
            return Err(SemanticFailure {
                source: unit.source.clone(),
                diagnostics: vec![Diagnostic::error("T0130", message, node.span).with_help(help)],
            });
        }
    }
    if node.kind == SyntaxKind::CallExpression {
        let inferred = infer_value_type(unit, node, scoped_bindings)?;
        // Collection elements always use erased callable storage, even when inferred.
        if let Some(expected) = inferred.as_ref()
            && collection_constructor_matches(unit, node, expected, scoped_bindings)
        {
            super::types::validate_inferred_collection_storage(&unit.source, expected, node)?;
        }
        if inferred.is_none()
            && let Some(callee) = node.children.first()
            && callee.kind == SyntaxKind::MemberExpression
        {
            infer_member_call_type(unit, callee, scoped_bindings)?;
        }
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, _] = node.children.as_slice()
        && super::display::is_print_callee(package, unit, callee)
    {
        return Ok(CallTraversal::Print);
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && declaration.is_none()
        && selected_native.is_none()
        && let Some(signature) = indirect_signature(unit, callee, scoped_bindings)?
        && let ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) = &signature
    {
        let variadic = parameters
            .last()
            .is_some_and(CallableParameterType::is_variadic);
        let fixed = parameters.len() - usize::from(variadic);
        if arguments.children.len() < fixed
            || (!variadic && arguments.children.len() != parameters.len())
        {
            let expected = if variadic {
                format!("at least {fixed}")
            } else {
                parameters.len().to_string()
            };
            return Err(failure(
                &unit.source,
                "T0012",
                format!(
                    "callable expects {expected} arguments, found {}",
                    arguments.children.len()
                ),
                arguments.span,
            ));
        }
        let mut borrows = Vec::new();
        let mut observes = None;
        for (index, argument) in arguments.children.iter().enumerate() {
            if argument.children.len() > 1 {
                return Err(failure(
                    &unit.source,
                    "T0012",
                    "calls through function values use positional arguments",
                    argument.span,
                ));
            }
            let expected = parameters
                .get(index)
                .or_else(|| parameters.last())
                .expect("validated callable argument has a parameter");
            let expected_type = expected.value_type_ref();
            let value = argument.children.last().unwrap_or(argument);
            if expected_type.is_ordinary_reference()
                && !matches!(
                    infer_value_type(unit, value, scoped_bindings)?,
                    Some(ValueType::SharedReference(_))
                )
                && let Some((owner, path)) = call_reference_origin(package, unit, value)
            {
                borrows.push((
                    owner,
                    path,
                    matches!(expected_type, ValueType::MutableReference(_)),
                    value.span,
                ));
            }
            let read_only = matches!(expected_type, ValueType::Reference(_))
                && !expected.requires_mutable_reference()
                && *observes.get_or_insert_with(|| {
                    package.callable_observes_argument(parameters, result.value_type_ref())
                });
            let place = super::ungrouped_expression(value);
            if read_only
                && matches!(signature, ValueType::Function(..))
                && matches!(
                    place.kind,
                    SyntaxKind::Name | SyntaxKind::IndexExpression | SyntaxKind::MemberExpression
                )
            {
                checks.checked.indirect_observations.insert(place.span);
            }
            checks
                .checked
                .temporary_loans
                .extend(validate_reference_argument(
                    package,
                    unit,
                    value,
                    expected_type,
                    scoped_bindings,
                    "callable argument",
                    Some(|| {
                        read_only
                            && (matches!(signature, ValueType::Function(..))
                                || directly_awaited(unit, node))
                    }),
                )?);
            if let Some(actual) =
                super::expressions::infer_boundary_value_type(unit, value, scoped_bindings)?
            {
                if matches!(expected_type, ValueType::MutableReference(_)) {
                    validate_mutable_reference_argument(package, unit, value, &actual)?;
                }
                let destination = match expected_type {
                    ValueType::Reference(inner)
                        if super::types::reference_target_types_equal(
                            package,
                            inner.value_type_ref(),
                            &actual,
                        ) =>
                    {
                        &actual
                    }
                    ValueType::MutableReference(inner)
                        if !matches!(actual, ValueType::MutableReference(_)) =>
                    {
                        inner.value_type_ref()
                    }
                    ValueType::SharedReference(inner)
                        if !matches!(
                            &actual,
                            ValueType::Reference(_)
                                | ValueType::MutableReference(_)
                                | ValueType::SharedReference(_)
                                | ValueType::InvocationScopedNative { .. }
                        ) =>
                    {
                        inner.value_type_ref()
                    }
                    expected => expected,
                };
                validate_value_destination(
                    unit,
                    "callable argument",
                    destination,
                    &actual,
                    value,
                    "T0012",
                )?;
            }
        }
        validate_call_borrow_aliases(unit, &borrows)?;
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
    {
        let callee = callable_designator(callee);
        if callee.kind == SyntaxKind::ConstructionExpression
            && let Some(class) = callee.children.first()
            && let Some(identity) = class_designator_identity(unit, class)
            && let Some(item) = package.projection.item(&identity.namespace, &identity.name)
            && matches!(
                item.kind,
                crate::rust_interop::projection::ProjectedKind::ForeignType { .. }
                    | crate::rust_interop::projection::ProjectedKind::Enum { .. }
            )
            && package
                .projection
                .projected_constructor(&identity.namespace, &identity.name)
                .is_none()
            && package
                .projection
                .native_record(&identity.namespace, &identity.name)
                .is_none()
        {
            return Err(failure(
                &unit.source,
                "T0117",
                format!(
                    "native class `{}` has no projected source constructor; use an admitted factory or enum variant",
                    identity.name
                ),
                callee.span,
            ));
        }
        let contract = declaration;
        let selected_contract = close_callable_contract(
            package,
            unit,
            node,
            callee,
            contract,
            requested_unsafe,
            scoped_bindings,
        );
        if selected_contract.is_none()
            && let Some(contract) = contract
            && !contract.generic_parameters.is_empty()
        {
            use super::generics::GenericSelectionFailure;
            let selection = super::generics::select_unit_callable_contract_result(
                Some(package),
                unit,
                node,
                contract,
                scoped_bindings,
            );
            let message = match selection {
                Err(GenericSelectionFailure::Unselected(parameters)) => format!(
                    "generic type parameter {} is unselected; write an explicit type argument or a destination selecting the result",
                    parameters
                        .iter()
                        .map(|name| format!("`{name}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                Err(GenericSelectionFailure::Bound {
                    parameter,
                    actual,
                    bound,
                }) => format!(
                    "type argument `{actual}` for `{parameter}` does not satisfy interface bound `{bound}`"
                ),
                Err(GenericSelectionFailure::Argument(message)) => message,
                Err(GenericSelectionFailure::InvalidArguments) | Ok(_) => {
                    "generic callable arguments cannot select a valid application".to_owned()
                }
            };
            return Err(failure(&unit.source, "T0012", message, callee.span));
        }
        let base_contract =
            selected_contract.or_else(|| contract.map(|c| (Cow::Borrowed(c), false)));
        if base_contract.is_none()
            && !arguments.children.is_empty()
            && callee.kind == SyntaxKind::ConstructionExpression
            && let Some(class) = callee.children.first()
            && let Some(identity) = class_designator_identity(unit, class)
            && package
                .projection
                .item(&identity.namespace, &identity.name)
                .is_none()
            && let Some(object) = unit.descriptors.iter().find(|object| {
                object.kind == ObjectKind::Class && object.identity.base() == identity.base()
            })
            && effective_object_fields(package, object)
                .iter()
                .all(|field| !field.required)
        {
            return Err(failure(
                &unit.source,
                "T0012",
                format!(
                    "class `{}` has an implicit constructor that accepts no arguments",
                    identity.name
                ),
                arguments.span,
            ));
        }
        let mut slots = Vec::new();
        if let Some((contract, record)) = base_contract {
            let specialization = unit.projected_call_specializations.get(&(
                node.span.file,
                node.span.start,
                node.span.end,
            ));
            let abi = CallAbi::Declared {
                native: selected_native
                    .and_then(BoundNativeCall::operation)
                    .map(|operation| &operation.parameters[..]),
                specialization,
                slots: &mut slots,
            };
            validate_call_arguments(
                package,
                unit,
                node,
                &contract,
                scoped_bindings,
                abi,
                &mut checks.checked.temporary_loans,
            )?;
            checks.record(package, node.span, contract, record);
        }
        if let Some(BoundNativeCall::Operation(operation)) = selected_native {
            let invocation = checked_invocation(unit, node, callee, operation)?;
            let call = if operation.is_protocol() {
                CheckedNativeCall::Protocol(invocation)
            } else {
                CheckedNativeCall::Invocation(invocation)
            };
            checks.checked.native.insert(node.span, call);
        }
        if !slots.is_empty() {
            checks
                .checked
                .reordered
                .insert(node.span, slots.into_boxed_slice());
        }
    }
    Ok(CallTraversal::Ordinary)
}

fn checked_invocation(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    callee: &SyntaxNode,
    operation: &NativeOperation,
) -> Result<std::sync::Arc<crate::rust_interop::projection::NativeInvocation>, SemanticFailure> {
    if operation.receiver.is_some()
        && let Some(receiver) = callee
            .type_designator_head()
            .and_then(|head| head.children.first())
        && let Some(ValueType::InvocationScopedNative { rust_type, .. }) =
            infer_value_type(unit, receiver, &unit.typed_bindings)?
    {
        let arguments = unit
            .projected_call_specializations
            .get(&(node.span.file, node.span.start, node.span.end))
            .into_iter()
            .flat_map(|s| &s.substitutions)
            .map(|(name, ty)| (name.clone(), ty.rust_type()))
            .collect();
        let operation = instantiate_receiver_lifetimes(operation, &rust_type, &arguments)
            .map_err(|reason| failure(&unit.source, "T0119", reason, node.span))?;
        return Ok(operation.invocation.clone());
    }
    Ok(operation.invocation.clone())
}

fn validate_macro_arguments<'a>(
    package: &SemanticPackage,
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
    checks: &mut CallChecks<'_>,
    active_function: Option<&'a FunctionContract>,
    scoped_bindings: &[TypedBinding],
) -> Result<(), SemanticFailure> {
    let arguments = &node.children[1];
    for argument in &arguments.children {
        if argument.children.len() > 1 {
            return Err(failure(
                &unit.source,
                "T0012",
                "native macro invocations use positional expression arguments",
                argument.span,
            ));
        }
        super::expressions::validate_applied_collection_type_value(
            unit,
            argument.children.last().unwrap_or(argument),
        )?;
        validate_call_nodes(
            package,
            unit,
            argument.children.last().unwrap_or(argument),
            checks,
            active_function,
            scoped_bindings,
            false,
        )?;
    }
    Ok(())
}

fn validate_print_arguments<'a>(
    package: &SemanticPackage,
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
    checks: &mut CallChecks<'_>,
    active_function: Option<&'a FunctionContract>,
    scoped_bindings: &[TypedBinding],
) -> Result<(), SemanticFailure> {
    let arguments = &node.children[1];
    for argument in &arguments.children {
        let value = argument.children.last().unwrap_or(argument);
        validate_call_nodes(
            package,
            unit,
            value,
            checks,
            active_function,
            scoped_bindings,
            false,
        )?;
        let value_type = transparent_value_type(infer_value_type(unit, value, scoped_bindings)?);
        let printable = |value_type: &ValueType| {
            super::display::supports_display(unit, value_type, value.span.start)
        };
        if !value_type
            .as_ref()
            .is_some_and(|value_type| match value_type {
                ValueType::Union(arms) => arms.iter().all(printable),
                _ => printable(value_type),
            })
        {
            return Err(failure(
                &unit.source,
                "T0035",
                format!(
                    "`print` requires a text-displayable value, found {}",
                    value_type.map_or_else(|| "unknown".to_owned(), |ty| ty.to_string())
                ),
                value.span,
            ));
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "projected source-generic and boxed-interface obligations share one argument pass"
)]
fn validate_native_argument(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    bindings: &[TypedBinding],
    parameter: &ProjectedParameter,
    native_parameter: &ProjectedParameter,
) -> Result<(), SemanticFailure> {
    // Specialization selects the native ABI, not a replacement source contract:
    // its closed parameters can erase generic bounds and interface obligations.
    let boxed_interface = matches!(
        parameter.ty,
        crate::rust_interop::projection::ProjectedType::OwnedInterface { .. }
    );
    let source_interface = parameter.generic_interface.is_some() || boxed_interface;
    if parameter.generic_parameter.is_none()
        && !source_interface
        && !native_parameter.requires_mutable_reference()
    {
        return Ok(());
    }
    let Some(actual) = infer_value_type(unit, value, bindings)? else {
        return Err(failure(
            &unit.source,
            "T0121",
            "immediate projected generic bounds require a concrete native or source object argument",
            value.span,
        ));
    };
    if native_parameter.requires_mutable_reference()
        && !super::reference_validation::mutable_reference_creation_is_valid(package, unit, value)
    {
        return Err(failure(
            &unit.source,
            "T0148",
            "native mutable-reference argument requires a mutable place or explicit mutable reference",
            value.span,
        ));
    }
    if !source_interface {
        return Ok(());
    }
    let identity = match &actual {
        ValueType::Object(identity) => identity,
        ValueType::Reference(inner)
        | ValueType::MutableReference(inner)
        | ValueType::SharedReference(inner) => {
            let ValueType::Object(identity) = inner.value_type_ref() else {
                return Err(failure(
                    &unit.source,
                    "T0121",
                    "immediate projected generic bounds require a concrete native or source object argument",
                    value.span,
                ));
            };
            identity
        }
        _ => {
            return Err(failure(
                &unit.source,
                "T0121",
                "immediate projected generic bounds require a concrete native or source object argument",
                value.span,
            ));
        }
    };
    if matches!(
        parameter.ty,
        crate::rust_interop::projection::ProjectedType::Generic(_)
    ) && package
        .projection
        .item(&identity.namespace, &identity.name)
        .is_some_and(|item| {
            matches!(
                item.kind,
                crate::rust_interop::projection::ProjectedKind::ForeignType { .. }
                    | crate::rust_interop::projection::ProjectedKind::Enum { .. }
            )
        })
    {
        // Native implementors are checked by the runtime-ABI bound proof;
        // this pass validates source classes and their interface adapters.
        return Ok(());
    }
    let Some(implementor) =
        package.find_nominal_descriptor(identity, |object| &object.identity == identity)
    else {
        return Err(failure(
            &unit.source,
            "T0121",
            "projected interface bounds require a source object argument",
            value.span,
        ));
    };
    let expected_rust_path = match &parameter.ty {
        crate::rust_interop::projection::ProjectedType::OwnedInterface { trait_path, .. } => {
            trait_path.clone()
        }
        crate::rust_interop::projection::ProjectedType::Generic(_) => parameter
            .generic_interface
            .clone()
            .expect("selected interface bound"),
        _ => parameter.ty.rust_type(),
    };
    let expected_base = expected_rust_path
        .split_once('<')
        .map_or(expected_rust_path.as_str(), |(base, _)| base);
    let required_item = package
        .projection
        .dependencies
        .iter()
        .flat_map(|dependency| &dependency.items)
        .find(|item| {
            item.rust_path == expected_base
                && matches!(
                    item.kind,
                    crate::rust_interop::projection::ProjectedKind::Interface(_)
                )
        });
    let required = required_item.map(|item| ObjectIdentity::new(&item.namespace, &item.name));
    let interface_matches_required = required.as_ref().is_some_and(|required| {
        boxed_interface
            && implementor.kind == ObjectKind::Interface
            && implementor.identity.base() == *required
    });
    let effective_interfaces = crate::semantics::effective_object_interfaces(package, implementor);
    let implemented = required.as_ref().and_then(|required| {
        effective_interfaces.iter().find(|implemented| {
            implemented.namespace == required.namespace && implemented.name == required.name
        })
    });
    let implements_required = implemented.is_some() || interface_matches_required;
    if !implements_required {
        return Err(failure(
            &unit.source,
            "T0121",
            format!(
                "object `{}` does not implement the projected bound `{expected_rust_path}`",
                implementor.identity.name
            ),
            value.span,
        ));
    }
    if let Some(crate::rust_interop::projection::ProjectedKind::Interface(interface)) =
        required_item.map(|item| &item.kind)
        && let Some(associated) = &interface.associated_type
        && let Some(expected) = parameter.associated_type.as_ref()
    {
        let application = implemented
            .and_then(|implemented| implemented.application.as_deref())
            .or_else(|| {
                interface_matches_required
                    .then_some(implementor.identity.application.as_deref())
                    .flatten()
            });
        let actual = application
            .map(|application| destination_projected_type(package, application))
            .transpose()
            .map_err(|_| {
                failure(
                    &unit.source,
                    "T0121",
                    "projected associated type is not representable at the generic call",
                    value.span,
                )
            })?;
        if actual.as_ref() != Some(expected.ty.as_ref()) {
            return Err(failure(
                &unit.source,
                "T0121",
                format!(
                    "object `{}` binds projected associated type `{}` incompatibly with `{}`",
                    implementor.identity.name,
                    associated.name,
                    expected.ty.rust_type()
                ),
                value.span,
            ));
        }
    }
    if implementor.kind != ObjectKind::Class && !boxed_interface {
        return Err(failure(
            &unit.source,
            "T0121",
            "interface-typed values cannot select a projected source generic bound",
            value.span,
        ));
    }
    if implementor.kind == ObjectKind::Interface
        && let crate::rust_interop::projection::ProjectedType::OwnedInterface {
            auto_traits, ..
        } = &parameter.ty
        && let Some((send, sync)) = package
            .projection
            .foreign_auto_traits(&implementor.identity.namespace, &implementor.identity.name)
        && let Some(requirement) = auto_traits.iter().find(|requirement| {
            requirement.ends_with("::Send") && !send || requirement.ends_with("::Sync") && !sync
        })
    {
        return Err(failure(
            &unit.source,
            "T0126",
            format!(
                "interface `{}` cannot cross the boxed projected boundary because its erased wrapper does not satisfy `{requirement}`",
                implementor.identity.name
            ),
            value.span,
        ));
    }
    let requires_static = parameter
        .generic_bounds
        .iter()
        .any(|bound| matches!(bound.as_str(), "'static" | "static"));
    let requires_send = parameter
        .generic_bounds
        .iter()
        .any(|bound| bound.ends_with("::Send") || bound == "Send");
    let requires_sync = parameter
        .generic_bounds
        .iter()
        .any(|bound| bound.ends_with("::Sync") || bound == "Sync");
    if implementor.kind == ObjectKind::Class {
        for (required, requirement, obligation) in [
            (requires_send, "`Send`", Some(AutoTraitObligation::Send)),
            (requires_sync, "`Sync`", Some(AutoTraitObligation::Sync)),
            (requires_static, "`'static`", None),
        ] {
            if required
                && let Some(field) = effective_object_fields(package, implementor)
                    .into_iter()
                    .find(|field| {
                        !field.is_static
                            && obligation.map_or_else(
                                || !value_type_is_owned_static(&field.value_type),
                                |obligation| {
                                    !value_type_satisfies_auto_trait(
                                        package,
                                        &field.value_type,
                                        obligation,
                                    )
                                },
                            )
                    })
            {
                return Err(failure(
                    &unit.source,
                    "T0126",
                    format!(
                        "class `{}` cannot cross the retained projected boundary because field `{}` does not satisfy its {requirement} obligation",
                        implementor.identity.name, field.name
                    ),
                    value.span,
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn validate_numeric_coercion_call(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::CallExpression {
        infer_numeric_coercion_type(unit, node, bindings)?;
    }
    Ok(())
}

pub(super) fn validate_coercion_family_expression(
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::MemberExpression && coercion_family_receiver(unit, node) {
        return Err(failure(
            &unit.source,
            "T0018",
            "`.coerce` and its policy members are not storable values before bound methods exist",
            node.span,
        ));
    }
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "Resolved assignments validate destination, callable specialization, and transfer contracts together"
)]
fn validate_resolved_assignment(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    contracts: &BTreeMap<Span, Declaration>,
) -> Result<(), SemanticFailure> {
    if !matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment) {
        return Ok(());
    }
    let name_node = node
        .assignment_target()
        .filter(|child| child.kind == SyntaxKind::Name);
    let Some(name_node) = name_node else {
        return Ok(());
    };
    let Some(initializer) = node.children.iter().rev().find(|child| {
        child.span != name_node.span
            && !matches!(
                child.kind,
                SyntaxKind::Visibility
                    | SyntaxKind::DeclarationQualifier
                    | SyntaxKind::TypeExpression
            )
    }) else {
        return Ok(());
    };
    let name = node_text(&unit.source, name_node);
    let destination = unit.bindings_named(name).rev().find(|binding| {
        if node.kind == SyntaxKind::Binding {
            binding.span == node.span
        } else {
            binding.is_visible_at(unit.source.id(), node.span.start)
        }
    });
    let mut actual = if let Some(actual) = resolved_call_type(package, unit, initializer, contracts)
    {
        actual
    } else if let Some(expected) =
        contextual_collection_destination(unit, initializer, &unit.typed_bindings)?
    {
        validate_collection_constructor_value(
            unit,
            initializer,
            &expected,
            node_text(&unit.source, name_node),
            &unit.typed_bindings,
        )?;
        expected
    } else if let Some(actual) =
        infer_collection_call_type(unit, initializer, &unit.typed_bindings)?
    {
        actual
    } else if initializer.kind != SyntaxKind::CallExpression
        || (node.kind == SyntaxKind::Assignment
            && destination
                .is_some_and(|binding| matches!(binding.value_type, ValueType::Object(_))))
    {
        // Constructors and member calls can replace an inferred object without
        // a named call contract. Check the settled type here: during binding
        // collection, scoped native producers still have provisional facades.
        let Some(actual) = infer_value_type(unit, initializer, &unit.typed_bindings)? else {
            return Ok(());
        };
        actual
    } else {
        return Ok(());
    };
    let Some(expected) = destination.map(|binding| {
        if binding.destination_arms.len() <= 1 {
            binding.value_type.clone()
        } else {
            ValueType::Union(
                binding
                    .destination_arms
                    .iter()
                    .copied()
                    .map(ValueType::Scalar)
                    .collect(),
            )
        }
    }) else {
        return Ok(());
    };
    let expected = match expected {
        ValueType::MutableReference(inner) if node.kind == SyntaxKind::Assignment => {
            if matches!(
                &actual,
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            ) && inner.value_type_ref() != &actual
            {
                return Err(failure(
                    &unit.source,
                    "T0149",
                    "assignment through a mutable reference requires a payload value, not a new reference",
                    initializer.span,
                ));
            }
            inner.value_type()
        }
        _ => expected,
    };
    if initializer.kind == SyntaxKind::Name
        && let Some(contract) = function_contract_for_call(package, unit, initializer)
    {
        match super::generics::close_generic_callable_value(
            unit,
            contract,
            &actual,
            &expected,
            initializer.span.start,
        ) {
            Ok(Some(closed)) => actual = closed,
            Err(()) => {
                return Err(failure(
                    &unit.source,
                    "T0012",
                    "generic callable type arguments do not satisfy their bounds",
                    initializer.span,
                ));
            }
            Ok(None) => {}
        }
    }
    validate_value_destination(unit, name, &expected, &actual, initializer, "T0002")
}

pub(super) fn bind_projected_native_arguments(
    expected: &ObjectIdentity,
    actual: &ObjectIdentity,
    bindings: &mut BTreeMap<String, ValueType>,
) -> Result<(), String> {
    for (name, expected_argument) in &expected.native_arguments {
        let actual_argument = expected
            .corresponding_native_argument(actual, name)
            .ok_or_else(|| name.clone())?;
        bind_projected_generics(expected_argument, actual_argument, bindings)?;
    }
    for (name, actual_argument) in &actual.native_arguments {
        if !expected.native_arguments.contains_key(name) {
            let expected_argument = actual
                .corresponding_native_argument(expected, name)
                .ok_or_else(|| name.clone())?;
            bind_projected_generics(expected_argument, actual_argument, bindings)?;
        }
    }
    Ok(())
}

pub(super) fn bind_projected_generics(
    expected: &ValueType,
    actual: &ValueType,
    bindings: &mut BTreeMap<String, ValueType>,
) -> Result<(), String> {
    if let ValueType::ProjectedGeneric(name) = expected {
        if let Some(previous) = bindings.get(name) {
            return (previous == actual)
                .then_some(())
                .ok_or_else(|| name.clone());
        }
        bindings.insert(name.clone(), actual.clone());
        return Ok(());
    }
    match (expected, actual) {
        (
            ValueType::Reference(expected) | ValueType::SharedReference(expected),
            ValueType::Reference(actual)
            | ValueType::MutableReference(actual)
            | ValueType::SharedReference(actual),
        )
        | (ValueType::MutableReference(expected), ValueType::MutableReference(actual))
        | (ValueType::List(expected), ValueType::List(actual))
        | (ValueType::Set(expected), ValueType::Set(actual))
        | (ValueType::UnorderedSet(expected), ValueType::UnorderedSet(actual))
        | (ValueType::Iterator(expected), ValueType::Iterator(actual)) => {
            bind_projected_generics(expected.value_type_ref(), actual.value_type_ref(), bindings)
        }
        (ValueType::Reference(expected) | ValueType::SharedReference(expected), actual) => {
            bind_projected_generics(expected.value_type_ref(), actual, bindings)
        }
        (ValueType::Optional(expected), ValueType::Optional(actual)) => {
            bind_projected_generics(expected, actual, bindings)
        }
        (ValueType::Optional(expected), actual)
            if actual != &ValueType::Scalar(ScalarType::None) =>
        {
            bind_projected_generics(expected, actual, bindings)
        }
        (
            ValueType::Map(expected_key, expected_value),
            ValueType::Map(actual_key, actual_value),
        )
        | (
            ValueType::UnorderedMap(expected_key, expected_value),
            ValueType::UnorderedMap(actual_key, actual_value),
        ) => {
            bind_projected_generics(
                expected_key.value_type_ref(),
                actual_key.value_type_ref(),
                bindings,
            )?;
            bind_projected_generics(
                expected_value.value_type_ref(),
                actual_value.value_type_ref(),
                bindings,
            )
        }
        (
            ValueType::Tuple(expected_item, expected_length),
            ValueType::Tuple(actual_item, actual_length),
        ) if expected_length == actual_length => bind_projected_generics(
            expected_item.value_type_ref(),
            actual_item.value_type_ref(),
            bindings,
        ),
        (ValueType::Object(expected), ValueType::Object(actual))
            if expected.namespace == actual.namespace
                && expected.name == actual.name
                && expected.is_unsafe == actual.is_unsafe
                && expected.type_arguments.len() == actual.type_arguments.len() =>
        {
            for (expected, actual) in expected.type_arguments.iter().zip(&actual.type_arguments) {
                bind_projected_generics(expected, actual, bindings)?;
            }
            bind_projected_native_arguments(expected, actual, bindings)
        }
        (
            ValueType::Function(expected_parameters, expected_result, _),
            ValueType::Function(actual_parameters, actual_result, _),
        )
        | (
            ValueType::AsyncFunction(expected_parameters, expected_result, _, _),
            ValueType::AsyncFunction(actual_parameters, actual_result, _, _),
        ) if expected_parameters.len() == actual_parameters.len() => {
            for (expected, actual) in expected_parameters.iter().zip(actual_parameters) {
                bind_projected_generics(
                    expected.value_type_ref(),
                    actual.value_type_ref(),
                    bindings,
                )?;
            }
            bind_projected_generics(
                expected_result.value_type_ref(),
                actual_result.value_type_ref(),
                bindings,
            )
        }
        _ => projected_generic_name(expected).map_or(Ok(()), Err),
    }
}

fn projected_generic_name(value_type: &ValueType) -> Option<String> {
    match value_type {
        ValueType::ProjectedGeneric(name) => Some(name.clone()),
        ValueType::Optional(inner) => projected_generic_name(inner),
        ValueType::List(item)
        | ValueType::Set(item)
        | ValueType::UnorderedSet(item)
        | ValueType::Tuple(item, _)
        | ValueType::Iterator(item) => projected_generic_name(item.value_type_ref()),
        ValueType::Map(key, value) | ValueType::UnorderedMap(key, value) => {
            projected_generic_name(key.value_type_ref())
                .or_else(|| projected_generic_name(value.value_type_ref()))
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => parameters
            .iter()
            .find_map(|parameter| projected_generic_name(parameter.value_type_ref()))
            .or_else(|| projected_generic_name(result.value_type_ref())),
        _ => None,
    }
}

fn substitute_callable_parameter_generics(
    parameter: &CallableParameterType,
    bindings: &BTreeMap<String, ValueType>,
) -> CallableParameterType {
    let value_type = substitute_projected_value_generics(parameter.value_type_ref(), bindings);
    parameter.with_element_type(ElementType::new(value_type))
}

pub(super) fn substitute_projected_value_generics(
    value_type: &ValueType,
    bindings: &BTreeMap<String, ValueType>,
) -> ValueType {
    match value_type {
        ValueType::ProjectedGeneric(name) => bindings
            .get(name)
            .cloned()
            .unwrap_or_else(|| value_type.clone()),
        ValueType::Reference(inner) => ValueType::Reference(ElementType::new(
            substitute_projected_value_generics(inner.value_type_ref(), bindings),
        )),
        ValueType::SharedReference(inner) => ValueType::SharedReference(ElementType::new(
            substitute_projected_value_generics(inner.value_type_ref(), bindings),
        )),
        ValueType::MutableReference(inner) => ValueType::MutableReference(ElementType::new(
            substitute_projected_value_generics(inner.value_type_ref(), bindings),
        )),
        ValueType::Optional(inner) => ValueType::Optional(Box::new(
            substitute_projected_value_generics(inner, bindings),
        )),
        ValueType::List(item) => ValueType::List(ElementType::new(
            substitute_projected_value_generics(item.value_type_ref(), bindings),
        )),
        ValueType::Set(item) => ValueType::Set(ElementType::new(
            substitute_projected_value_generics(item.value_type_ref(), bindings),
        )),
        ValueType::UnorderedSet(item) => ValueType::UnorderedSet(ElementType::new(
            substitute_projected_value_generics(item.value_type_ref(), bindings),
        )),
        ValueType::Iterator(item) => ValueType::Iterator(ElementType::new(
            substitute_projected_value_generics(item.value_type_ref(), bindings),
        )),
        ValueType::Map(key, value) => ValueType::Map(
            ElementType::new(substitute_projected_value_generics(
                key.value_type_ref(),
                bindings,
            )),
            ElementType::new(substitute_projected_value_generics(
                value.value_type_ref(),
                bindings,
            )),
        ),
        ValueType::UnorderedMap(key, value) => ValueType::UnorderedMap(
            ElementType::new(substitute_projected_value_generics(
                key.value_type_ref(),
                bindings,
            )),
            ElementType::new(substitute_projected_value_generics(
                value.value_type_ref(),
                bindings,
            )),
        ),
        ValueType::Tuple(item, length) => ValueType::Tuple(
            ElementType::new(substitute_projected_value_generics(
                item.value_type_ref(),
                bindings,
            )),
            *length,
        ),
        ValueType::Function(parameters, result, effects) => ValueType::Function(
            parameters
                .iter()
                .map(|parameter| substitute_callable_parameter_generics(parameter, bindings))
                .collect(),
            ElementType::new(substitute_projected_value_generics(
                result.value_type_ref(),
                bindings,
            )),
            effects.clone(),
        ),
        ValueType::AsyncFunction(parameters, result, transferability, effects) => {
            ValueType::AsyncFunction(
                parameters
                    .iter()
                    .map(|parameter| substitute_callable_parameter_generics(parameter, bindings))
                    .collect(),
                ElementType::new(substitute_projected_value_generics(
                    result.value_type_ref(),
                    bindings,
                )),
                *transferability,
                effects.clone(),
            )
        }
        _ => value_type.clone(),
    }
}

fn resolved_call_type(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    contracts: &BTreeMap<Span, Declaration>,
) -> Option<ValueType> {
    if node.kind == SyntaxKind::GroupExpression {
        return node
            .children
            .first()
            .and_then(|child| resolved_call_type(package, unit, child, contracts));
    }
    if unit.projected_call_specializations.contains_key(&(
        node.span.file,
        node.span.start,
        node.span.end,
    )) {
        return infer_value_type(unit, node, &unit.typed_bindings)
            .ok()
            .flatten();
    }
    let [callee, _] = node.children.as_slice() else {
        return None;
    };
    if node.kind != SyntaxKind::CallExpression || callee.kind != SyntaxKind::Name {
        return None;
    }
    let symbol = super::namespaces::named_function(
        package,
        unit,
        callee,
        crate::syntax::call_is_unsafe(node),
    )?;
    let declaration = symbol.declaration_span?;
    let contract = contracts.get(&declaration)?.get(package);
    if !contract.generic_parameters.is_empty() {
        let (selected, _) = close_callable_contract(
            package,
            unit,
            node,
            callee,
            Some(contract),
            crate::syntax::call_is_unsafe(node),
            &unit.typed_bindings,
        )?;
        let selected = selected.into_owned();
        let result = ElementType::new(
            selected
                .return_type
                .unwrap_or(ValueType::Scalar(ScalarType::None)),
        );
        return Some(if selected.is_async {
            ValueType::Task(result, selected.task_transferability)
        } else {
            result.value_type()
        });
    }
    let mut generic_bindings = BTreeMap::new();
    for (_, parameter, value) in unit.call_arguments(node, contract).flatten() {
        let Some(expected) = parameter.element_value_type_ref() else {
            continue;
        };
        let Some(actual) = infer_value_type(unit, value, &unit.typed_bindings)
            .ok()
            .flatten()
        else {
            continue;
        };
        if bind_projected_generics(expected, &actual, &mut generic_bindings).is_err() {
            return None;
        }
    }
    let result = ElementType::new(substitute_projected_value_generics(
        contract
            .return_type
            .as_ref()
            .unwrap_or(&ValueType::Scalar(ScalarType::None)),
        &generic_bindings,
    ));
    Some(if contract.is_async {
        ValueType::Task(result, contract.task_transferability)
    } else {
        result.value_type()
    })
}

fn resolve_call_parameter<'a>(
    unit: &SemanticUnit,
    argument: &SyntaxNode,
    contract: &'a FunctionContract,
    position: usize,
    named_seen: &mut bool,
) -> Result<(usize, &'a ParameterContract), SemanticFailure> {
    if let [name, _, ..] = argument.children.as_slice()
        && name.kind == SyntaxKind::Name
    {
        *named_seen = true;
        let name_text = node_text(&unit.source, name);
        let (index, parameter) = contract
            .parameters
            .iter()
            .enumerate()
            .find(|(_, parameter)| parameter.name == name_text)
            .ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0012",
                    format!(
                        "function `{}` has no parameter named `{name_text}`",
                        contract.name
                    ),
                    name.span,
                )
            })?;
        if parameter.variadic {
            return Err(failure(
                &unit.source,
                "T0012",
                format!(
                    "variadic parameter `{}` accepts positional arguments only",
                    parameter.name
                ),
                name.span,
            ));
        }
        return Ok((index, parameter));
    }
    if *named_seen {
        return Err(failure(
            &unit.source,
            "T0012",
            "positional arguments must precede named arguments",
            argument.span,
        ));
    }
    let parameter = contract.parameters.get(position).or_else(|| {
        contract
            .parameters
            .last()
            .filter(|parameter| parameter.variadic)
    });
    let parameter = parameter.ok_or_else(|| {
        failure(
            &unit.source,
            "T0012",
            format!("too many arguments for function `{}`", contract.name),
            argument.span,
        )
    })?;
    Ok((position.min(contract.parameters.len() - 1), parameter))
}

fn bind_destination_selected_callback(
    expected: &ValueType,
    actual: &ValueType,
    bindings: &mut BTreeMap<String, ValueType>,
) -> Result<bool, String> {
    let (
        ValueType::Function(_, expected_result, _)
        | ValueType::AsyncFunction(_, expected_result, _, _),
        ValueType::Function(_, actual_result, _) | ValueType::AsyncFunction(_, actual_result, _, _),
    ) = (expected, actual)
    else {
        return Ok(false);
    };
    if projected_generic_name(expected_result.value_type_ref()).is_none() {
        return Ok(false);
    }
    bind_projected_generics(
        expected_result.value_type_ref(),
        actual_result.value_type_ref(),
        bindings,
    )?;
    Ok(true)
}

fn shared_weak_observer_owner(
    unit: &SemanticUnit,
    value: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Option<Span> {
    let mut value = value;
    while value.kind == SyntaxKind::GroupExpression {
        value = value.children.first()?;
    }
    unit.reference_provenance
        .get(&(value.span.start, value.span.end))
        .map(|provenance| provenance.owner)
        .or_else(|| {
            (value.kind == SyntaxKind::Name)
                .then(|| {
                    let name = node_text(&unit.source, value);
                    unit.flow_binding_ids
                        .get(&(unit.source.id(), value.span.start, value.span.end))
                        .and_then(|span| {
                            unit.typed_bindings
                                .iter()
                                .find(|binding| binding.span == *span)
                        })
                        .or_else(|| {
                            bindings.iter().rev().find(|binding| {
                                binding.name == name
                                    && binding.is_visible_at(unit.source.id(), value.span.start)
                            })
                        })
                        .and_then(|binding| {
                            unit.reference_provenance
                                .get(&(binding.span.start, binding.span.end))
                        })
                        .map(|provenance| provenance.owner)
                })
                .flatten()
        })
}

/// Erased callable signatures have no named slots. Invalid arity is diagnosed
/// by call validation, not by the earlier ownership and capture passes.
pub(super) fn indirect_arguments<'a, 'p>(
    arguments: &'a SyntaxNode,
    parameters: &'p [CallableParameterType],
) -> impl Iterator<Item = (&'p CallableParameterType, &'a SyntaxNode)> {
    let tail = parameters
        .last()
        .filter(|parameter| parameter.is_variadic());
    parameters.iter().chain(tail.into_iter().cycle()).zip(
        arguments
            .children
            .iter()
            .map(|argument| argument.children.last().unwrap_or(argument)),
    )
}

pub(super) fn indirect_signature(
    unit: &SemanticUnit,
    callee: &SyntaxNode,
    bindings: &[TypedBinding],
) -> Result<Option<ValueType>, SemanticFailure> {
    let head = super::ungrouped_expression(callee);
    // A call-only operation (for example task-scope.spawn) has no value
    // signature. Only a stored field is an indirect member call.
    if matches!(
        head.kind,
        SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression
    ) && let [receiver, member] = head.children.as_slice()
    {
        let is_static = head.kind == SyntaxKind::StaticMemberExpression;
        let identity = if is_static {
            class_designator_identity(unit, receiver)
        } else if let Some(ValueType::Object(identity)) =
            infer_receiver_value_type(unit, receiver, bindings)?
        {
            Some(identity)
        } else {
            None
        };
        return Ok(identity.as_ref().and_then(|identity| {
            object_field_type(unit, identity, node_text(&unit.source, member), is_static)
        }));
    }
    if head.kind != SyntaxKind::Name {
        return infer_value_type(unit, callee, bindings);
    }
    if !unit
        .visible_binding_in(bindings, node_text(&unit.source, head), head.span.start)
        .is_some_and(TypedBinding::is_callable)
    {
        return Ok(None);
    }
    match infer_value_type(unit, callee, bindings)? {
        Some(signature @ (ValueType::Function(..) | ValueType::AsyncFunction(..))) => {
            Ok(Some(signature))
        }
        _ => Err(failure(
            &unit.source,
            "T0039",
            format!(
                "`{}` is a value and cannot be called",
                node_text(&unit.source, head)
            ),
            head.span,
        )),
    }
}

fn directly_awaited(unit: &SemanticUnit, call: &SyntaxNode) -> bool {
    super::ownership::immediate_await(unit, &unit.tree.root, call.span)
        == Some(super::ownership::ImmediateAwait::Direct)
}

fn validate_reference_argument(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    expected: &ValueType,
    bindings: &[TypedBinding],
    destination: &str,
    source_observation: Option<impl FnOnce() -> bool>,
) -> Result<Option<Span>, SemanticFailure> {
    if !expected.is_ordinary_reference() {
        return Ok(None);
    }
    let actual = infer_value_type(unit, value, bindings)?;
    if matches!(actual, Some(ValueType::SharedReference(_))) {
        // Shared ownership is not an ordinary borrow; destination validation
        // reports the incompatible declaration without changing its identity.
        return Ok(None);
    }
    let owner = shared_weak_observer_owner(unit, value, bindings).or_else(|| {
        let mut root = value;
        while matches!(
            root.kind,
            SyntaxKind::GroupExpression
                | SyntaxKind::MemberExpression
                | SyntaxKind::IndexExpression
        ) {
            root = root.children.first()?;
        }
        if root.kind != SyntaxKind::Name {
            return None;
        }
        let name = node_text(&unit.source, root);
        bindings
            .iter()
            .rev()
            .find(|binding| {
                binding.name == name && binding.is_visible_at(unit.source.id(), root.span.start)
            })
            .map(|binding| binding.span)
    });
    if owner.is_some_and(|owner| package.reference_owner_uses_shared_storage(unit, owner)) {
        return Err(failure(
            &unit.source,
            "T0141",
            format!(
                "a non-owning observer of shared storage cannot be passed to plain `ref` parameter `{destination}`; pass the owning shared reference to a `shared ref` parameter instead"
            ),
            value.span,
        ));
    }
    let Some(observes) = source_observation else {
        return Ok(None);
    };
    super::ownership::validate_implicit_reference_argument(package, unit, value, || {
        matches!(expected, ValueType::Reference(_))
            && actual
                .as_ref()
                .is_some_and(|ty| !ty.is_ordinary_reference())
            && observes()
    })
}

fn validate_mutable_reference_argument(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    actual: &ValueType,
) -> Result<(), SemanticFailure> {
    if matches!(actual, ValueType::MutableReference(_))
        || super::reference_validation::mutable_reference_creation_is_valid(package, unit, value)
    {
        return Ok(());
    }
    Err(failure(
        &unit.source,
        "T0148",
        "mutable reference parameter requires an existing mutable reference or mutable place",
        value.span,
    ))
}

pub(super) fn call_reference_origin(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> Option<(Span, Vec<ReferenceProjection>)> {
    match value.kind {
        SyntaxKind::GroupExpression => {
            call_reference_origin(package, unit, value.children.first()?)
        }
        SyntaxKind::MemberExpression => {
            let [receiver, member] = value.children.as_slice() else {
                return None;
            };
            let (owner, mut path) = call_reference_origin(package, unit, receiver)?;
            path.push(ReferenceProjection::Field(
                node_text(&unit.source, member).to_owned(),
            ));
            Some((owner, path))
        }
        SyntaxKind::IndexExpression => {
            let receiver = value.children.first()?;
            let (owner, mut path) = call_reference_origin(package, unit, receiver)?;
            path.push(ReferenceProjection::Element);
            Some((owner, path))
        }
        SyntaxKind::UnaryExpression => call_reference_origin(package, unit, value.children.last()?),
        SyntaxKind::CallExpression => super::ownership::expression_provenance(
            package,
            unit,
            value,
            &unit.reference_provenance,
            &unit.reference_return_lenders,
        )
        .map(|origin| (origin.owner, origin.path)),
        SyntaxKind::Name => {
            let declaration = package
                .resolve_name_at(unit, value.span.start, node_text(&unit.source, value))?
                .declaration_span?;
            let binding = unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == declaration);
            if binding.is_some_and(|binding| {
                matches!(
                    binding.value_type,
                    ValueType::Reference(_)
                        | ValueType::MutableReference(_)
                        | ValueType::SharedReference(_)
                )
            }) && let Some(provenance) = unit
                .reference_provenance
                .get(&(declaration.start, declaration.end))
            {
                return Some((provenance.owner, provenance.path.clone()));
            }
            Some((declaration, Vec::new()))
        }
        _ => None,
    }
}

pub(super) fn reference_paths_overlap(
    left: &[ReferenceProjection],
    right: &[ReferenceProjection],
) -> bool {
    for (left, right) in left.iter().zip(right) {
        match (left, right) {
            (ReferenceProjection::Field(left), ReferenceProjection::Field(right))
                if left != right =>
            {
                return false;
            }
            (left, right) if left != right => return true,
            _ => {}
        }
    }
    true
}

fn receiver_call_borrow(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    callee: &SyntaxNode,
    contract: &FunctionContract,
) -> Option<(Span, Vec<ReferenceProjection>, bool, Span)> {
    let (receiver, value_type, member) = typed_member_call(unit, callee)?;
    let mode = super::diagnostics::member_invocation_mode_at(
        package,
        unit,
        receiver,
        &value_type,
        &member,
    );
    if mode == InvocationMode::Consuming
        || !contract.parameters.iter().any(|parameter| {
            parameter.element_value_type_ref().is_some_and(|ty| {
                matches!(ty, ValueType::MutableReference(_))
                    || (mode == InvocationMode::Mutable && matches!(ty, ValueType::Reference(_)))
            })
        })
    {
        return None;
    }
    let (owner, path) = call_reference_origin(package, unit, receiver)?;
    // Checked shared cells keep their existing guarded reentry contract. These
    // are not Rust borrows of the referent held across the invocation boundary.
    if package.reference_owner_uses_shared_storage(unit, owner) {
        return None;
    }
    Some((owner, path, mode == InvocationMode::Mutable, receiver.span))
}

fn validate_call_borrow_aliases(
    unit: &SemanticUnit,
    borrows: &[(Span, Vec<ReferenceProjection>, bool, Span)],
) -> Result<(), SemanticFailure> {
    for (index, (owner, path, exclusive, _)) in borrows.iter().enumerate() {
        for (other_owner, other_path, other_exclusive, span) in &borrows[index + 1..] {
            if owner == other_owner
                && (*exclusive || *other_exclusive)
                && reference_paths_overlap(path, other_path)
            {
                return Err(failure(
                    &unit.source,
                    "T0149",
                    "call arguments contain overlapping places while one requires an exclusive mutable reference",
                    *span,
                ));
            }
        }
    }
    Ok(())
}

fn validate_union_generic_argument(
    unit: &SemanticUnit,
    value: &SyntaxNode,
    expected: &ValueType,
    actual: &ValueType,
) -> Result<(), SemanticFailure> {
    let mut has_union_argument = false;
    super::capabilities::walk_value_type(actual, &mut |value_type| {
        has_union_argument |= matches!(value_type, ValueType::Union(_));
    });
    let mut selects_generic = false;
    super::capabilities::walk_value_type(expected, &mut |value_type| {
        selects_generic |= matches!(
            value_type,
            ValueType::TypeParameter(_) | ValueType::ProjectedGeneric(_)
        );
    });
    if has_union_argument && selects_generic {
        return Err(failure(
            &unit.source,
            "T0012",
            "a local union cannot select a generic argument representation",
            value.span,
        ));
    }
    Ok(())
}

fn native_borrow_matches(
    expected: &ValueType,
    actual: &ValueType,
    native_parameter: Option<&crate::rust_interop::projection::ProjectedParameter>,
) -> bool {
    native_parameter.is_some_and(
        crate::rust_interop::projection::ProjectedParameter::preserves_borrowed_storage,
    ) && !matches!(
        expected,
        ValueType::Reference(_) | ValueType::MutableReference(_) | ValueType::SharedReference(_)
    ) && matches!(
        actual,
        ValueType::Reference(inner)
            | ValueType::MutableReference(inner)
            | ValueType::SharedReference(inner)
            if super::types::reference_storage_types_equal(expected, inner.value_type_ref())
    )
}

fn validate_argument_destination(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
    name: &str,
    (expected, actual): (&ValueType, &ValueType),
    native_parameter: Option<&crate::rust_interop::projection::ProjectedParameter>,
    generic_bindings: &mut BTreeMap<String, ValueType>,
) -> Result<(), SemanticFailure> {
    let native_callback = native_parameter.is_some();
    let generic_failure = |generic| {
        failure(
            &unit.source,
            "T0012",
            format!("projected generic `{generic}` is inferred as incompatible argument types"),
            value.span,
        )
    };
    validate_union_generic_argument(unit, value, expected, actual)?;
    if bind_destination_selected_callback(expected, actual, generic_bindings)
        .map_err(generic_failure)?
    {
        return Ok(());
    }
    // Native aliases and direct signatures may name the same storage through
    // different source nominals. Compare their proven native representations
    // at every call boundary, not only inside callback signatures.
    let canonical_types = (expected != actual).then(|| {
        let mut expected = expected.clone();
        let mut actual = actual.clone();
        super::objects::canonicalize_native_value_type(package, &mut expected);
        super::objects::canonicalize_native_value_type(package, &mut actual);
        (expected, actual)
    });
    let (expected, actual) = canonical_types
        .as_ref()
        .map_or((expected, actual), |(expected, actual)| (expected, actual));
    if native_borrow_matches(expected, actual, native_parameter) {
        return Ok(());
    }
    let validation_expected = match (expected, actual) {
        (
            ValueType::Reference(expected),
            ValueType::Reference(actual)
            | ValueType::MutableReference(actual)
            | ValueType::SharedReference(actual),
        ) if super::types::reference_target_types_equal(
            package,
            expected.value_type_ref(),
            actual.value_type_ref(),
        ) =>
        {
            ValueType::Reference(actual.clone())
        }
        (ValueType::MutableReference(expected), ValueType::MutableReference(actual))
            if super::types::reference_target_types_equal(
                package,
                expected.value_type_ref(),
                actual.value_type_ref(),
            ) =>
        {
            ValueType::MutableReference(actual.clone())
        }
        (ValueType::SharedReference(expected), ValueType::SharedReference(actual))
            if super::types::reference_target_types_equal(
                package,
                expected.value_type_ref(),
                actual.value_type_ref(),
            ) =>
        {
            ValueType::SharedReference(actual.clone())
        }
        (
            ValueType::Reference(_) | ValueType::SharedReference(_),
            ValueType::Reference(_)
            | ValueType::MutableReference(_)
            | ValueType::SharedReference(_),
        )
        | (ValueType::MutableReference(_), ValueType::MutableReference(_)) => expected.clone(),
        (ValueType::Reference(inner), _) if native_callback => inner.value_type(),
        (ValueType::Reference(inner), _)
            if super::types::reference_target_types_equal(
                package,
                inner.value_type_ref(),
                actual,
            ) =>
        {
            // Alias facades can name the same proven native storage differently.
            actual.clone()
        }
        (ValueType::MutableReference(inner) | ValueType::SharedReference(inner), _)
            if super::types::reference_target_types_equal(
                package,
                inner.value_type_ref(),
                actual,
            ) =>
        {
            inner.value_type()
        }
        _ => expected.clone(),
    };
    bind_projected_generics(&validation_expected, actual, generic_bindings)
        .map_err(generic_failure)?;
    validate_value_destination(unit, name, &validation_expected, actual, value, "T0012")
}

fn argument_conversion_failure(
    unit: &SemanticUnit,
    value: &SyntaxNode,
    contract: &FunctionContract,
    parameter: &str,
    types: (&ValueType, &ValueType),
    mut failure: SemanticFailure,
) -> SemanticFailure {
    if matches!(
        types,
        (
            ValueType::Scalar(ScalarType::String),
            ValueType::Scalar(ScalarType::Bool)
        )
    ) && value.has_line_leading_text_comparison(unit.source.text())
        && let Some(diagnostic) = failure.diagnostics.first_mut()
    {
        let help = format!(
            "Argument for `{}.{parameter}` is a comparison, not a text literal: `>` after a completed operand continues that expression. Add a comma before `>` if you intended a new text argument.",
            contract.name,
        );
        if let Some(existing) = &mut diagnostic.help {
            existing.push(' ');
            existing.push_str(&help);
        } else {
            diagnostic.help = Some(help);
        }
    }
    failure
}

enum CallAbi<'a> {
    Declared {
        native: Option<&'a [ProjectedParameter]>,
        specialization: Option<&'a ProjectedCallSpecialization>,
        slots: &'a mut Vec<usize>,
    },
    Scalar(&'a mut Vec<(usize, ScalarType)>),
}

#[expect(
    clippy::too_many_lines,
    reason = "argument binding, generic constraints and borrow aliases share one ordered validation pass"
)]
fn validate_call_arguments(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    contract: &FunctionContract,
    bindings: &[TypedBinding],
    mut abi: CallAbi<'_>,
    temporary_loans: &mut BTreeSet<Span>,
) -> Result<(), SemanticFailure> {
    let [callee, arguments] = call.children.as_slice() else {
        unreachable!()
    };
    let mut borrows = Vec::new();
    if let Some(receiver) = receiver_call_borrow(package, unit, callee, contract) {
        borrows.push(receiver);
    }
    let mut bound = BTreeSet::new();
    let mut generic_bindings = BTreeMap::new();
    for (position, binding) in unit.call_arguments(call, contract).enumerate() {
        let (parameter_index, parameter, value) = binding?;
        let argument = &arguments.children[position];
        if !parameter.variadic && !bound.insert(parameter.name.as_str()) {
            return Err(failure(
                &unit.source,
                "T0012",
                format!("parameter `{}` is bound more than once", parameter.name),
                argument.span,
            ));
        }
        let specialized_type = if let CallAbi::Declared {
            specialization,
            slots,
            ..
        } = &mut abi
        {
            // Omit identity maps and the implicit positional variadic tail.
            if !slots.is_empty() || (!parameter.variadic && parameter_index != position) {
                if slots.is_empty() {
                    slots.reserve_exact(arguments.children.len());
                    slots.extend(0..position);
                }
                slots.push(parameter_index);
            }
            specialization.and_then(|s| s.value_parameters.get(parameter_index)?.as_ref())
        } else {
            None
        };
        if let Some(expected) = specialized_type.or_else(|| parameter.element_value_type_ref()) {
            let is_native = !matches!(abi, CallAbi::Declared { native: None, .. });
            let native_parameter = match &mut abi {
                CallAbi::Declared { native: None, .. } => None,
                CallAbi::Declared {
                    native: Some(parameters),
                    specialization,
                    ..
                } => {
                    let original = parameters.get(parameter_index);
                    let selected = specialization
                        .and_then(|s| s.projected_parameters.get(parameter_index))
                        .or(original);
                    if let (Some(original), Some(selected)) = (original, selected) {
                        validate_native_argument(
                            package, unit, value, bindings, original, selected,
                        )?;
                    }
                    selected
                }
                CallAbi::Scalar(operands) => {
                    let ValueType::Scalar(ty) = expected else {
                        unreachable!("checked primitive declaration")
                    };
                    operands.push((parameter_index, *ty));
                    None
                }
            };
            if (expected.is_ordinary_reference()
                || native_parameter.is_some_and(ProjectedParameter::borrows_sequence))
                && !matches!(
                    infer_value_type(unit, value, bindings)?,
                    Some(ValueType::SharedReference(_))
                )
                && let Some((owner, path)) = call_reference_origin(package, unit, value)
            {
                borrows.push((
                    owner,
                    path,
                    matches!(expected, ValueType::MutableReference(_)),
                    value.span,
                ));
            }
            temporary_loans.extend(validate_reference_argument(
                package,
                unit,
                value,
                expected,
                bindings,
                &parameter.name,
                (!is_native).then_some(|| !contract.is_async || directly_awaited(unit, call)),
            )?);
            if contextual_collection_constructor_matches(unit, value, expected, bindings) {
                validate_collection_constructor_value(
                    unit,
                    value,
                    expected,
                    &parameter.name,
                    bindings,
                )?;
            } else if let Some(actual) =
                super::expressions::infer_boundary_value_type(unit, value, bindings)?
            {
                if matches!(expected, ValueType::MutableReference(_)) {
                    validate_mutable_reference_argument(package, unit, value, &actual)?;
                }
                validate_argument_destination(
                    package,
                    unit,
                    value,
                    &parameter.name,
                    (expected, &actual),
                    native_parameter,
                    &mut generic_bindings,
                )
                .map_err(|failure| {
                    argument_conversion_failure(
                        unit,
                        value,
                        contract,
                        &parameter.name,
                        (expected, &actual),
                        failure,
                    )
                })?;
            }
        }
    }
    validate_call_borrow_aliases(unit, &borrows)?;

    if let Some(missing) = contract.parameters.iter().find(|parameter| {
        !parameter.optional && !parameter.variadic && !bound.contains(parameter.name.as_str())
    }) {
        return Err(failure(
            &unit.source,
            "T0012",
            format!("missing required argument `{}`", missing.name),
            arguments.span,
        ));
    }
    Ok(())
}

pub(super) fn call_site_bindings(
    unit: &SemanticUnit,
    active_function: Option<&FunctionContract>,
) -> Vec<TypedBinding> {
    let mut bindings = unit
        .typed_bindings
        .iter()
        .filter(|binding| {
            let owner = unit.containing_function(binding.span);
            owner
                .is_none_or(|owner| active_function.is_some_and(|active| active.span == owner.span))
        })
        .cloned()
        .collect::<Vec<_>>();
    if let Some(function) = active_function {
        for capture in &function.captures {
            if let Some(binding) = unit.typed_bindings.iter().rev().find(|binding| {
                binding.name == *capture
                    && binding.is_visible_at(unit.source.id(), function.span.start)
            }) && !bindings
                .iter()
                .any(|existing| existing.span == binding.span)
            {
                bindings.push(binding.clone());
            }
        }
        bindings.extend(function.parameters.iter().filter_map(|parameter| {
            parameter
                .binding_value_type()
                .map(|value_type| TypedBinding {
                    name: parameter.name.clone(),
                    span: parameter.span,
                    visible_from: parameter.span.start,
                    scope: Some(function.span),
                    value_type,
                    destination_arms: Vec::new(),
                    storage_type: None,
                    mutable: false,
                })
        }));
    }
    bindings
}

pub(super) fn descriptor_construct_alias_history(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> BTreeMap<String, Vec<DescriptorAlias>> {
    let mut aliases = package
        .descriptor_constructs
        .iter()
        .filter_map(|(name, symbol)| Some((name.clone(), symbol.descriptor_identity()?.to_owned())))
        .collect::<BTreeMap<_, _>>();
    if let Some(namespace) = package.namespaces.get(&unit.namespace) {
        aliases.extend(namespace.symbols.iter().filter_map(|(name, symbol)| {
            Some((name.clone(), symbol.descriptor_identity()?.to_owned()))
        }));
    }
    aliases
        .into_iter()
        .map(|(name, identity)| {
            (
                name,
                vec![DescriptorAlias {
                    visible_from: 0,
                    scope: None,
                    identity,
                }],
            )
        })
        .collect()
}

fn callable_designator(mut callee: &SyntaxNode) -> &SyntaxNode {
    while matches!(
        callee.kind,
        SyntaxKind::GroupExpression | SyntaxKind::TypeExpression
    ) && let Some(inner) = callee.children.first()
    {
        callee = inner;
    }
    callee
}

pub(crate) fn selected_callable_contract<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    call: &SyntaxNode,
    is_unsafe: bool,
) -> Option<Cow<'a, FunctionContract>> {
    if let Some(contract) = unit.checked_contract_at(package, call.span) {
        return Some(Cow::Borrowed(contract));
    }
    let callee = callable_designator(call.children.first()?);
    let declaration = function_contract_for_call_with_safety(package, unit, callee, is_unsafe);
    close_callable_contract(
        package,
        unit,
        call,
        callee,
        declaration,
        is_unsafe,
        &unit.typed_bindings,
    )
    .map(|(contract, _)| contract)
}

fn close_callable_contract<'a>(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    callee: &SyntaxNode,
    declaration: Option<&'a FunctionContract>,
    is_unsafe: bool,
    bindings: &[TypedBinding],
) -> Option<(Cow<'a, FunctionContract>, bool)> {
    if let Some(contract) =
        super::enums::selected_enum_constructor_contract(package, unit, call, is_unsafe)
    {
        return Some((Cow::Owned(contract), false));
    }
    let Some(contract) = declaration else {
        return (!is_unsafe)
            .then(|| super::native_constructors::implicit_record_constructor(package, unit, call))
            .flatten()
            .map(|contract| (Cow::Owned(contract), true));
    };
    let designator = callee.type_designator_head()?;
    let contract = specialize_static_owner(package, unit, designator, contract)
        .map_or(Cow::Borrowed(contract), Cow::Owned);
    if contract.generic_parameters.is_empty() {
        if callee.kind == SyntaxKind::AppliedType {
            return None;
        }
        return Some((
            close_non_generic_contract(package, unit, call, callee, contract, bindings),
            false,
        ));
    }
    let (mut selected, substitutions) = super::generics::select_unit_callable_contract(
        Some(package),
        unit,
        call,
        &contract,
        bindings,
    )?;
    for parameter in &contract.generic_parameters {
        let Some(bound) = &parameter.bound else {
            continue;
        };
        // The intrinsic protocol's scalar implementations have no source descriptor.
        // Unit selection has already checked its canonical conformance relation.
        if super::interpolatable::is_protocol(bound) {
            continue;
        }
        // Unit selection already proved an enclosing parameter's declared bound.
        // Only concrete implementors need the package-wide interface lookup.
        if matches!(
            substitutions.get(&parameter.name),
            Some(ValueType::TypeParameter(_))
        ) {
            continue;
        }
        let Some(ValueType::Object(actual)) = substitutions.get(&parameter.name) else {
            return None;
        };
        let implementor = package.find_nominal_descriptor(actual, |_| true)?;
        let implements_bound = |interface: &ObjectIdentity| {
            interface.base() == bound.base()
                && interface.type_arguments == bound.type_arguments
                && interface.application == bound.application
                && interface.native_arguments == bound.native_arguments
        };
        if !implements_bound(actual)
            && !effective_object_interfaces(package, implementor)
                .iter()
                .any(implements_bound)
        {
            return None;
        }
    }
    canonicalize_selected_contract(package, &mut selected);
    Some((Cow::Owned(selected), false))
}

fn specialize_static_owner(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    designator: &SyntaxNode,
    contract: &FunctionContract,
) -> Option<FunctionContract> {
    if !contract.is_static || designator.kind != SyntaxKind::StaticMemberExpression {
        return None;
    }
    let receiver = designator.children.first()?;
    let identity = super::namespaces::class_designator_identity(unit, receiver)?;
    let effective_result = contract.effective_static_result(&identity);
    if identity.type_arguments.is_empty() {
        return effective_result.map(|result| {
            let mut specialized = contract.clone();
            specialized.return_type = Some(result);
            specialized
        });
    }
    let descriptor = package.find_nominal_descriptor(&identity, |_| true)?;
    let substitutions = descriptor
        .generic_parameters
        .iter()
        .zip(&identity.type_arguments)
        .map(|(parameter, argument)| (parameter.name.clone(), argument.clone()))
        .collect();
    let mut specialized = contract.clone();
    specialized.substitute_source_signature(&substitutions);
    if let Some(result) = effective_result {
        specialized.return_type = Some(result);
    }
    Some(specialized)
}

fn close_non_generic_contract<'a>(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    callee: &SyntaxNode,
    mut selected: Cow<'a, FunctionContract>,
    bindings: &[TypedBinding],
) -> Cow<'a, FunctionContract> {
    if callee.kind == SyntaxKind::ConstructionExpression
        && let Some(ValueType::Object(identity)) =
            infer_value_type(unit, call, bindings).ok().flatten()
        && let Some(descriptor) = super::member_inference::descriptor_contract(unit, &identity)
    {
        let selected = selected.to_mut();
        let substitutions = descriptor
            .generic_parameters
            .iter()
            .zip(&identity.type_arguments)
            .map(|(parameter, actual)| (parameter.name.clone(), actual.clone()))
            .collect();
        for parameter in &mut selected.parameters {
            parameter.value_type = parameter
                .value_type
                .as_ref()
                .map(|value_type| substitute_value_type(value_type, &substitutions));
        }
        selected.return_type = Some(ValueType::Object(identity));
    }
    if callee.kind == SyntaxKind::MemberExpression
        && let Some(
            ValueType::Function(parameters, result, effects)
            | ValueType::AsyncFunction(parameters, result, _, effects),
        ) = infer_member_value_type(unit, callee, bindings)
            .ok()
            .flatten()
    {
        if selected.return_type.as_ref() != Some(result.value_type_ref())
            || selected
                .parameters
                .iter()
                .zip(&parameters)
                .any(|(parameter, callable)| {
                    parameter.value_type.as_ref() != Some(callable.value_type_ref())
                })
        {
            let selected = selected.to_mut();
            for (parameter, callable) in selected.parameters.iter_mut().zip(parameters) {
                parameter.value_type = Some(callable.value_type());
            }
            selected.return_type = Some(result.value_type());
        }
        if let Some(owner) = selected.owner_identity.as_ref()
            && !owner.namespace.starts_with("/deps/")
            && super::member_inference::descriptor_contract(unit, owner)
                .is_some_and(|descriptor| descriptor.kind == ObjectKind::Interface)
        {
            let selected = selected.to_mut();
            selected.escaping_throwables = effects.possible_throwables();
            selected.thrown_types = effects
                .upper_bound
                .into_iter()
                .map(|bound| *bound)
                .collect();
        }
    }
    if let Cow::Owned(contract) = &mut selected {
        canonicalize_selected_contract(package, contract);
    }
    selected
}

// Refine only what the selected native input proves. Generic declarations can
// expose a shared borrow or adaptive int where the actual ABI is more precise.
pub(super) fn refine_native_callback_access(
    source: &mut ValueType,
    inputs: &[crate::rust_interop::projection::ProjectedCallbackInput],
    actual: &ValueType,
) {
    let (ValueType::Function(parameters, _, _) | ValueType::AsyncFunction(parameters, _, _, _)) =
        source
    else {
        return;
    };
    let (ValueType::Function(actual_parameters, _, _)
    | ValueType::AsyncFunction(actual_parameters, _, _, _)) = actual
    else {
        return;
    };
    for ((source, native), actual) in parameters.iter_mut().zip(inputs).zip(actual_parameters) {
        if native.borrow() == Some(true)
            && matches!(actual.value_type_ref(), ValueType::MutableReference(_))
            && let ValueType::Reference(inner) = source.value_type_ref()
        {
            *source.value_type_mut() = ValueType::MutableReference(inner.clone());
        } else if let (
            ValueType::Scalar(ScalarType::Int),
            crate::rust_interop::projection::ProjectedType::FixedInt(width),
            ValueType::Scalar(actual),
        ) = (source.value_type_ref(), &native.ty, actual.value_type_ref())
            && actual.rust_type() == Some(width.as_str())
        {
            *source.value_type_mut() = ValueType::Scalar(*actual);
        }
    }
}

fn canonicalize_selected_contract(package: &SemanticPackage, contract: &mut FunctionContract) {
    for value_type in contract
        .parameters
        .iter_mut()
        .filter_map(|parameter| parameter.value_type.as_mut())
        .chain(contract.return_type.iter_mut())
        .chain(contract.thrown_types.iter_mut())
    {
        super::objects::canonicalize_native_value_type(package, value_type);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{bind_projected_generics, substitute_projected_value_generics};
    use crate::ScalarType;
    use crate::semantics::{ElementType, ValueType};

    #[test]
    fn projected_generics_bind_through_maps_and_tuples() {
        let generic = || ElementType::new(ValueType::ProjectedGeneric("T".to_owned()));
        let integer = || ElementType::new(ValueType::Scalar(ScalarType::Int));
        let string = || ElementType::new(ValueType::Scalar(ScalarType::String));
        let mut bindings = BTreeMap::new();

        bind_projected_generics(
            &ValueType::Map(string(), generic()),
            &ValueType::Map(string(), integer()),
            &mut bindings,
        )
        .unwrap();
        bind_projected_generics(
            &ValueType::Tuple(generic(), Some(2)),
            &ValueType::Tuple(integer(), Some(2)),
            &mut bindings,
        )
        .unwrap();

        assert_eq!(
            substitute_projected_value_generics(&ValueType::Map(string(), generic()), &bindings),
            ValueType::Map(string(), integer())
        );
        assert!(
            bind_projected_generics(
                &ValueType::Tuple(generic(), Some(2)),
                &ValueType::List(integer()),
                &mut BTreeMap::new(),
            )
            .is_err()
        );
    }

    #[test]
    fn nominal_arguments_bind_without_native_metadata() {
        use crate::semantics::ObjectIdentity;

        let generic = ValueType::ProjectedGeneric("T".to_owned());
        let expected = ValueType::Object(
            ObjectIdentity::new("/deps/witness", "Container")
                .with_type_arguments(vec![generic.clone()])
                .with_native_parameters(vec!["T".to_owned()])
                .with_native_arguments(BTreeMap::from([("T".to_owned(), generic)])),
        );
        let integer = ValueType::Scalar(ScalarType::Int);
        let actual = ValueType::Object(
            ObjectIdentity::new("/deps/witness", "Container")
                .with_type_arguments(vec![integer.clone()]),
        );
        let mut bindings = BTreeMap::new();
        bind_projected_generics(&expected, &actual, &mut bindings).unwrap();
        assert_eq!(bindings["T"], integer);
        bindings.insert("T".to_owned(), ValueType::Scalar(ScalarType::String));
        assert!(bind_projected_generics(&expected, &actual, &mut bindings).is_err());

        let hidden = ValueType::Object(
            ObjectIdentity::new("/deps/witness", "Container")
                .with_type_arguments(vec![ValueType::Scalar(ScalarType::Int)])
                .with_native_arguments(BTreeMap::from([(
                    "Hidden".to_owned(),
                    ValueType::ProjectedGeneric("Hidden".to_owned()),
                )])),
        );
        assert!(bind_projected_generics(&hidden, &actual, &mut BTreeMap::new()).is_err());
    }

    #[test]
    fn native_binding_rejects_equal_valued_hidden_arguments() {
        use super::bind_projected_native_arguments;
        use crate::semantics::ObjectIdentity;
        let integer = ValueType::Scalar(ScalarType::Int);
        let written = ObjectIdentity::new("/deps/witness", "Container")
            .with_type_arguments(vec![integer.clone()]);
        let hidden = written
            .clone()
            .with_native_parameters(vec!["T".to_owned()])
            .with_native_arguments(BTreeMap::from([("Hidden".to_owned(), integer)]));
        assert!(bind_projected_native_arguments(&hidden, &written, &mut BTreeMap::new()).is_err());
        assert!(bind_projected_native_arguments(&written, &hidden, &mut BTreeMap::new()).is_err());
    }
}
