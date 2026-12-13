//! Prove that a named helper does not retain or change a shared list carrier.

use std::collections::HashMap;

use super::Emitter;
use crate::{
    ScalarType, Span,
    checked_program::walk::find_node_by_span,
    semantics::{
        ClosureWrites, FunctionContract, SemanticPackage, SemanticUnit, SymbolKind, ValueType,
        binding_reads_confined, binding_span_is_mutated, ungrouped_expression,
    },
    syntax::{SyntaxKind, SyntaxNode, call_is_unsafe},
};

impl Emitter<'_> {
    pub(super) fn observes_shared_list(&self, contract: &FunctionContract) -> bool {
        SharedListProof {
            package: self.package,
            proven: HashMap::new(),
        }
        .proves(contract)
    }
}

struct SharedListProof<'a> {
    package: &'a SemanticPackage,
    proven: HashMap<Span, bool>,
}

impl SharedListProof<'_> {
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
        let [parameter] = contract.parameters.as_slice() else {
            return false;
        };
        if contract.owner.is_some()
            || contract.is_anonymous
            || contract.is_async
            || contract.is_unsafe
            || contract.projected_provided
            || !contract.captures.is_empty()
            || parameter.mutable
            || parameter.optional
            || parameter.variadic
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
        !binding_span_is_mutated(
            self.package,
            unit,
            parameter.span,
            true,
            ClosureWrites::Include,
        ) && binding_reads_confined(self.package, parameter.span, |read| {
            self.observes_read(unit, body, read, element.value_type_ref())
        })
    }

    fn observes_read(
        &mut self,
        unit: &SemanticUnit,
        mut node: &SyntaxNode,
        read: Span,
        element: &ValueType,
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
                (SyntaxKind::CallExpression, [callee, arguments]) => {
                    if let Some(proven) =
                        self.observes_argument(unit, node, callee, arguments, read, element)
                    {
                        return proven;
                    }
                }
                _ => {}
            }
            let Some(child) = node.children.iter().find(|child| {
                child.span.file == read.file
                    && child.span.start <= read.start
                    && read.end <= child.span.end
            }) else {
                return false;
            };
            node = child;
        }
    }

    fn observes_argument(
        &mut self,
        unit: &SemanticUnit,
        call: &SyntaxNode,
        callee: &SyntaxNode,
        arguments: &SyntaxNode,
        read: Span,
        element: &ValueType,
    ) -> Option<bool> {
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
        let [argument] = arguments.children.as_slice() else {
            return None;
        };
        if symbol.kind != SymbolKind::Function
            || !direct_read(argument.children.last().unwrap_or(argument), read)
        {
            return None;
        }
        let span = symbol.declaration_span?;
        let contract = self
            .package
            .units
            .iter()
            .find(|unit| unit.source.id() == span.file)?
            .local_functions()
            .find(|contract| contract.span == span)?;
        Some(self.proves(contract))
    }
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
