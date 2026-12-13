//! Prove that a shared list is read-only and any retained alias dies before a fork.

use std::collections::HashMap;

use super::Emitter;
use crate::{
    ScalarType, Span,
    checked_program::walk::find_node_by_span,
    semantics::{
        ClosureWrites, FunctionContract, SemanticPackage, SemanticUnit, SymbolKind, ValueType,
        argument_for_parameter, binding_reads_confined, binding_span_is_mutated,
        ungrouped_expression,
    },
    syntax::{SyntaxKind, SyntaxNode, call_is_unsafe},
};

impl Emitter<'_> {
    pub(super) fn observes_shared_list(
        &self,
        contract: &FunctionContract,
        args: &SyntaxNode,
        read: Span,
        prefix: &[SyntaxNode],
    ) -> bool {
        let Some(source) = shared_input(contract) else {
            return false;
        };
        if !argument_for_parameter(self.unit, args, contract, source)
            .is_some_and(|value| direct_read(value, read))
        {
            return false;
        }
        let mut proof = SharedListProof {
            package: self.package,
            proven: HashMap::new(),
        };
        if !proof.proves(contract) {
            return false;
        }
        if contract.parameters.len() == 1 {
            return true;
        }
        let Some(destination) = argument_for_parameter(self.unit, args, contract, 1 - source)
            .map(ungrouped_expression)
            .filter(|node| node.kind == SyntaxKind::Name)
            .and_then(|node| self.local_typed_binding(node))
        else {
            return false;
        };
        // No caller-owned writer, captures, or escapes. Check all uses, not
        // just the last textual occurrence: an earlier alias could outlive it.
        matches!(destination.value_type, ValueType::List(_))
            && prefix.iter().any(|node| node.span == destination.span)
            && binding_reads_confined(self.package, destination.span, |use_site| {
                prefix
                    .iter()
                    .find(|node| contains(node, use_site))
                    .is_some_and(|node| proof.writer_use(self.unit, node, use_site))
            })
    }
}

fn contains(node: &SyntaxNode, span: Span) -> bool {
    node.span.file == span.file && node.span.start <= span.start && span.end <= node.span.end
}

fn shared_input(contract: &FunctionContract) -> Option<usize> {
    let params = &contract.parameters;
    if !(1..=2).contains(&params.len()) {
        return None;
    }
    let source = params
        .iter()
        .position(|p| matches!(p.value_type, Some(ValueType::SharedReference(_))))?;
    if params.len() == 2 {
        let ValueType::MutableReference(writer) = params[1 - source].value_type.as_ref()? else {
            return None;
        };
        let ValueType::List(item) = writer.value_type_ref() else {
            return None;
        };
        if Some(item.value_type_ref()) != params[source].value_type.as_ref() {
            return None;
        }
    }
    Some(source)
}

struct SharedListProof<'a> {
    package: &'a SemanticPackage,
    proven: HashMap<Span, bool>,
}

impl<'a> SharedListProof<'a> {
    fn proves(&mut self, contract: &FunctionContract) -> bool {
        if let Some(&proven) = self.proven.get(&contract.span) {
            return proven;
        }
        // Decline cycles rather than depending on an unfinished proof. Cache
        // both outcomes so repeated forwarding does not revisit the same body.
        self.proven.insert(contract.span, false);
        let proven = self.proves_body(contract);
        self.proven.insert(contract.span, proven);
        proven
    }

    fn proves_body(&mut self, contract: &FunctionContract) -> bool {
        let Some(source) = shared_input(contract) else {
            return false;
        };
        let parameter = &contract.parameters[source];
        if contract.owner.is_some()
            || contract.is_anonymous
            || contract.is_async
            || contract.is_unsafe
            || contract.projected_provided
            || !contract.captures.is_empty()
            || parameter.mutable
            || contract
                .parameters
                .iter()
                .any(|param| param.optional || param.variadic)
            || !matches!(contract.return_type, Some(ValueType::Scalar(_)))
        {
            return false;
        }
        let Some(ValueType::SharedReference(payload)) = &parameter.value_type else {
            return false;
        };
        let ValueType::List(element) = payload.value_type_ref() else {
            return false;
        };
        let Some(unit) = self
            .package
            .units
            .iter()
            .find(|unit| unit.source.id() == contract.span.file)
        else {
            return false;
        };
        let Some(declaration) = find_node_by_span(&unit.tree.root, contract.span)
            .filter(|node| node.kind == SyntaxKind::FunctionDeclaration)
        else {
            return false;
        };
        let Some(body) = declaration
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        else {
            return false;
        };
        let writer = (contract.parameters.len() == 2).then(|| contract.parameters[1 - source].span);
        if let Some(writer) = writer
            && !binding_reads_confined(self.package, writer, |read| {
                self.writer_use(unit, body, read)
            })
        {
            return false;
        }
        !binding_span_is_mutated(
            self.package,
            unit,
            parameter.span,
            true,
            ClosureWrites::Include,
        ) && binding_reads_confined(self.package, parameter.span, |read| {
            self.observes_read(unit, body, read, element.value_type_ref(), writer)
        })
    }

    // A writer may accumulate handles and report its length, but must
    // never extract an alias, mutate through one, or pass it on unchecked.
    fn writer_use(&mut self, unit: &SemanticUnit, mut node: &SyntaxNode, read: Span) -> bool {
        loop {
            match (node.kind, node.children.as_slice()) {
                (SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction, _) => {
                    return false;
                }
                (SyntaxKind::MemberExpression, [receiver, member])
                    if direct_read(receiver, read) =>
                {
                    return text(unit, member) == "length";
                }
                (SyntaxKind::CallExpression, [callee, args]) => {
                    if let Some(receiver) = append_receiver(unit, callee, args)
                        && direct_read(receiver, read)
                    {
                        return true;
                    }
                    if let Some(contract) = self.source_helper(unit, node, callee)
                        && contract.parameters.len() == 2
                        && let Some(index) = shared_input(contract)
                        && argument_for_parameter(unit, args, contract, 1 - index)
                            .is_some_and(|arg| direct_read(arg, read))
                    {
                        return self.proves(contract);
                    }
                }
                _ => {}
            }
            let Some(child) = node.children.iter().find(|child| contains(child, read)) else {
                return false;
            };
            node = child;
        }
    }

    fn observes_read(
        &mut self,
        unit: &SemanticUnit,
        mut node: &SyntaxNode,
        read: Span,
        element: &ValueType,
        writer: Option<Span>,
    ) -> bool {
        loop {
            match (node.kind, node.children.as_slice()) {
                // Even a length-only reference in a closure would capture the handle.
                (SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction, _) => {
                    return false;
                }
                (SyntaxKind::MemberExpression, [receiver, member])
                    if text(unit, member) == "length"
                        && (direct_read(receiver, read)
                            || (matches!(
                                scalar_element(element),
                                Some(ScalarType::String | ScalarType::Bytes)
                            ) && indexed_read(receiver, read))) =>
                {
                    return true;
                }
                // A scalar return cannot retain an indexed place. Other uses
                // of an element need their own proof (e.g. scalar display).
                (SyntaxKind::ReturnStatement, [value])
                    if scalar_element(element).is_some() && indexed_read(value, read) =>
                {
                    return true;
                }
                (SyntaxKind::CallExpression, [_, _]) => {
                    if let Some(proven) = self.observes_argument(unit, node, read, element, writer)
                    {
                        return proven;
                    }
                }
                _ => {}
            }
            let Some(child) = node.children.iter().find(|child| contains(child, read)) else {
                return false;
            };
            node = child;
        }
    }

    fn observes_argument(
        &mut self,
        unit: &SemanticUnit,
        call: &SyntaxNode,
        read: Span,
        element: &ValueType,
        writer: Option<Span>,
    ) -> Option<bool> {
        let [callee, arguments] = call.children.as_slice() else {
            return None;
        };
        if let Some(receiver) = append_receiver(unit, callee, arguments)
            && direct_read(arguments.children[0].children.last()?, read)
        {
            // Only a writer whose uses we checked is a permitted sink.
            return Some(self.checked_writer(unit, receiver, writer));
        }
        let callee = ungrouped_expression(callee);
        if callee.kind != SyntaxKind::Name
            || call_is_unsafe(call)
            || call_is_unsafe(callee)
            || unit.checked_native_call_at(call.span).is_some()
        {
            return None;
        }
        let symbol = self
            .package
            .resolve_name_at(unit, callee.span.start, text(unit, callee))?;
        if symbol.compiler_identity() == "/core/output::print"
            && scalar_element(element).is_some()
            && arguments
                .children
                .iter()
                .any(|argument| indexed_read(argument.children.last().unwrap_or(argument), read))
        {
            return Some(true);
        }
        let contract = self.source_helper(unit, call, callee)?;
        let source = shared_input(contract)?;
        if !direct_read(
            argument_for_parameter(unit, arguments, contract, source)?,
            read,
        ) {
            return None;
        }
        if contract.parameters.len() == 2 {
            let destination = argument_for_parameter(unit, arguments, contract, 1 - source)?;
            if !self.checked_writer(unit, destination, writer) {
                return Some(false);
            }
        }
        Some(self.proves(contract))
    }

    fn checked_writer(
        &self,
        unit: &SemanticUnit,
        receiver: &SyntaxNode,
        writer: Option<Span>,
    ) -> bool {
        let receiver = ungrouped_expression(receiver);
        receiver.kind == SyntaxKind::Name
            && self
                .package
                .resolve_name_at(unit, receiver.span.start, text(unit, receiver))
                .and_then(|symbol| symbol.declaration_span)
                .is_some_and(|span| Some(span) == writer)
    }

    fn source_helper(
        &self,
        unit: &SemanticUnit,
        call: &SyntaxNode,
        callee: &SyntaxNode,
    ) -> Option<&'a FunctionContract> {
        let callee = ungrouped_expression(callee);
        if callee.kind != SyntaxKind::Name
            || call_is_unsafe(call)
            || call_is_unsafe(callee)
            || unit.checked_native_call_at(call.span).is_some()
        {
            return None;
        }
        let symbol = self
            .package
            .resolve_name_at(unit, callee.span.start, text(unit, callee))?;
        if symbol.kind != SymbolKind::Function {
            return None;
        }
        let span = symbol.declaration_span?;
        self.package
            .units
            .iter()
            .find(|unit| unit.source.id() == span.file)?
            .local_functions()
            .find(|contract| contract.span == span)
    }
}

fn append_receiver<'a>(
    unit: &SemanticUnit,
    callee: &'a SyntaxNode,
    args: &SyntaxNode,
) -> Option<&'a SyntaxNode> {
    let [receiver, member] = callee.children.as_slice() else {
        return None;
    };
    (callee.kind == SyntaxKind::MemberExpression
        && args.children.len() == 1
        && text(unit, member) == "append")
        .then_some(receiver)
}

fn text<'a>(unit: &'a SemanticUnit, node: &'a SyntaxNode) -> &'a str {
    node.name_override
        .as_deref()
        .unwrap_or_else(|| &unit.source.text()[node.span.start..node.span.end])
}

fn direct_read(node: &SyntaxNode, read: Span) -> bool {
    let node = ungrouped_expression(node);
    node.kind == SyntaxKind::Name && node.span == read
}

fn indexed_read(node: &SyntaxNode, read: Span) -> bool {
    let node = ungrouped_expression(node);
    node.kind == SyntaxKind::IndexExpression
        && node
            .children
            .first()
            .is_some_and(|receiver| direct_read(receiver, read))
}

fn scalar_element(element: &ValueType) -> Option<ScalarType> {
    let element = match element {
        ValueType::Reference(inner) => inner.value_type_ref(),
        other => other,
    };
    match element {
        ValueType::Scalar(scalar) => Some(*scalar),
        _ => None,
    }
}
