//! Project the selected ownership decision, not the capabilities of the type.
use super::{
    Availability, Location, ProtocolError, Snapshot, ToolingEngine, location_for_span,
    semantic_fact_unavailable, semantic_optional_fact,
};
use crate::{
    SemanticPackage, SemanticUnit, Span, ValueType,
    semantics::{
        self, DestinationRead, ParameterContract, ReadReuse, TypedBinding, ungrouped_expression,
    },
    syntax::{SyntaxKind, SyntaxNode},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OwnershipExplanation {
    pub action: String,
    pub reason: String,
    pub implicit: bool,
    pub location: Location,
    pub evidence: Vec<OwnershipEvidence>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OwnershipEvidence {
    pub role: String,
    pub location: Location,
}

impl ToolingEngine {
    /// Explain one checked use, at a UTF-8 byte offset in this snapshot.
    ///
    /// # Errors
    /// Returns a protocol error for an expired snapshot, unrelated source or invalid offset.
    pub fn explain_ownership(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Availability<OwnershipExplanation>, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        if !document.source.text().is_char_boundary(offset) {
            return Err(ProtocolError::new(
                "invalid-position",
                "position must be a UTF-8 byte boundary within the source",
            ));
        }
        let Some(package) = snapshot
            .semantic
            .as_ref()
            .filter(|_| !snapshot.semantic_invalid)
        else {
            return Ok(semantic_fact_unavailable(snapshot));
        };
        let Some(unit) = package
            .units
            .iter()
            .find(|unit| unit.source.id() == document.source.id())
        else {
            return Ok(Availability::Unsupported);
        };
        let Some(site) = Site::at(package, unit, &unit.tree.root, offset, None, None) else {
            return Ok(Availability::Unsupported);
        };
        Ok(semantic_optional_fact(snapshot, site.explain(snapshot)))
    }
}

struct Site<'a> {
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    operation: &'a SyntaxNode,
    value: &'a SyntaxNode,
    binding: &'a TypedBinding,
    parameter: Option<&'a ParameterContract>,
}

impl<'a> Site<'a> {
    fn at(
        package: &'a SemanticPackage,
        unit: &'a SemanticUnit,
        node: &'a SyntaxNode,
        offset: usize,
        operation: Option<&'a SyntaxNode>,
        call: Option<&'a SyntaxNode>,
    ) -> Option<Self> {
        if offset < node.span.start || node.span.end < offset {
            return None;
        }
        let call = if node.kind == SyntaxKind::CallExpression {
            Some(node)
        } else {
            call
        };
        let operation = match node.kind {
            SyntaxKind::UnaryExpression
            | SyntaxKind::Binding
            | SyntaxKind::Assignment
            | SyntaxKind::ReturnStatement
            | SyntaxKind::CallExpression => Some(node),
            _ => operation,
        };
        let value = match node.kind {
            SyntaxKind::Name if node.name_override.is_none() => node,
            SyntaxKind::UnaryExpression if offset < node.children.last()?.span.start => {
                ungrouped_expression(node.children.last()?)
            }
            _ => {
                return node
                    .children
                    .iter()
                    .find_map(|child| Self::at(package, unit, child, offset, operation, call));
            }
        };
        let operation = operation?;
        let binding = package.ownership_binding(unit, value)?;
        let argument = if operation.kind == SyntaxKind::UnaryExpression {
            operation
        } else {
            value
        };
        let parameter = call.and_then(|call| {
            let contract = unit.checked_contract_at(package, call.span)?;
            unit.call_arguments(call, contract)
                .flatten()
                .find_map(|(_, parameter, operand)| {
                    (ungrouped_expression(operand).span == argument.span).then_some(parameter)
                })
        });
        Some(Self {
            package,
            unit,
            operation,
            value,
            binding,
            parameter,
        })
    }

    fn explain(&self, snapshot: &Snapshot) -> Option<OwnershipExplanation> {
        let mut evidence = Vec::new();
        let mut add = |role: &str, span| {
            if let Some(location) = location_for_span(snapshot, span) {
                evidence.push(OwnershipEvidence {
                    role: role.to_owned(),
                    location,
                });
            }
        };
        add("binding", self.binding.span);
        if let Some(parameter) = self.parameter {
            add("parameter", parameter.span);
        }
        let explicit = self.operation.kind == SyntaxKind::UnaryExpression;
        let (action, reason) = if explicit {
            self.explicit(&mut add)?
        } else {
            let decision = semantics::ownership_read(
                self.package,
                self.unit,
                self.operation,
                self.value,
                self.binding,
            )?;
            self.implicit(decision, &mut add)?
        };
        Some(OwnershipExplanation {
            action: action.to_owned(),
            reason,
            implicit: !explicit,
            location: location_for_span(snapshot, self.value.span)?,
            evidence,
        })
    }

    fn explicit(&self, add: &mut impl FnMut(&str, Span)) -> Option<(&'static str, String)> {
        if ungrouped_expression(self.operation.children.last()?).span != self.value.span {
            return None;
        }
        let operator = self
            .operation
            .unary_operator_text(self.unit.source.text())?;
        add("operation", self.operation.span);
        if operator == "move" {
            return Some((
                "move",
                "Explicit `move` consumes this binding's current value.".to_owned(),
            ));
        }
        let span = self.operation.span;
        let loan = self
            .unit
            .reference_provenance
            .get(&(span.start, span.end))?;
        add("lender", loan.owner);
        let (action, reason) = match operator {
            "ref" => ("borrow", "Explicit `ref` borrows the lender for reading."),
            "mutable ref" => (
                "borrow-mut",
                "Explicit `mutable ref` borrows the lender exclusively.",
            ),
            "shared ref" => (
                "share",
                "Explicit `shared ref` shares ownership of the storage, not a copy of its payload.",
            ),
            _ => return None,
        };
        Some((action, reason.to_owned()))
    }

    fn implicit(
        &self,
        decision: DestinationRead,
        add: &mut impl FnMut(&str, Span),
    ) -> Option<(&'static str, String)> {
        let (action, reason) = match decision {
            DestinationRead::Consuming => {
                if let Some(contract) = self
                    .unit
                    .checked_contract_at(self.package, self.operation.span)
                {
                    add("contract", contract.span);
                }
                (
                    "move",
                    "Invoking this consuming receiver or callable transfers ownership.",
                )
            }
            DestinationRead::LastUse => {
                add("last-use", self.value.span);
                (
                    "move",
                    "This by-value use can move the binding's current value: it is the last use on this path.",
                )
            }
            DestinationRead::CallableClone(reuse) => {
                let reason = "This by-value use clones the callable carrier.";
                let explanation = reuse.map_or_else(
                    || reason.to_owned(),
                    |witness| format!("{reason} {}", self.preservation_reason(witness, add)),
                );
                return Some(("clone", explanation));
            }
            DestinationRead::RequiredTransfer => (
                "move",
                "This owned destination requires the original payload; the storage cannot supply a snapshot.",
            ),
            DestinationRead::Copy => (
                "copy",
                "This by-value use copies a Copy value and leaves the binding available.",
            ),
            DestinationRead::AdaptiveInteger => (
                "value-read",
                "A by-value `int` read preserves the binding. Its representation determines the cost.",
            ),
            DestinationRead::Slot => (
                "value-read",
                "This by-value read preserves the payload in its availability or completion slot.",
            ),
            DestinationRead::Separate => (
                "value-read",
                "This object requires a separate value even at its final read because of its destruction contract.",
            ),
            DestinationRead::SharedStorage => (
                "value-read",
                "The destination reads a value from shared storage without consuming the owner.",
            ),
            DestinationRead::Preserve(witness) => {
                let why = self.preservation_reason(witness, add);
                return Some(if self.lowered_as_clone() {
                    (
                        "clone",
                        format!("This by-value argument is lowered as a clone. {why}"),
                    )
                } else {
                    (
                        "value-read",
                        format!("This by-value read preserves the original. {why}"),
                    )
                });
            }
            DestinationRead::Borrow
            | DestinationRead::BorrowMut
            | DestinationRead::Shared
            | DestinationRead::ThroughReference => {
                self.add_lenders(add);
                match decision {
                    DestinationRead::Borrow => (
                        "borrow",
                        "The destination requires `ref`: read-only access to the lender.",
                    ),
                    DestinationRead::BorrowMut => (
                        "borrow-mut",
                        "The destination requires `mutable ref`: exclusive access to the lender.",
                    ),
                    DestinationRead::Shared if self.clones_handle() => (
                        "clone-handle",
                        "The `shared ref` parameter receives a clone of the shared handle, not its payload.",
                    ),
                    DestinationRead::Shared => (
                        "share",
                        "The `shared ref` destination shares ownership of the storage, not a copy of its payload.",
                    ),
                    _ => (
                        "value-read",
                        "The destination reads a value through a reference rather than consuming its lender.",
                    ),
                }
            }
            DestinationRead::Other => return None,
        };
        Some((action, reason.to_owned()))
    }

    fn add_lenders(&self, add: &mut impl FnMut(&str, Span)) {
        let mut any = false;
        for lender in self.package.ownership_lenders(self.unit, self.value) {
            add("lender", lender);
            any = true;
        }
        if !any
            && !matches!(
                self.binding.value_type,
                ValueType::Reference(_)
                    | ValueType::MutableReference(_)
                    | ValueType::SharedReference(_)
            )
        {
            add("lender", self.binding.span);
        }
    }

    // Only direct source arguments with the same representation reach the
    // ordinary name branch. Other paths still have a semantic read witness.
    fn source_destination(&self) -> Option<&ValueType> {
        let parameter = self.parameter?;
        if self.operation.kind != SyntaxKind::CallExpression
            || self
                .unit
                .checked_invocation_at(self.operation.span)
                .is_some()
            || !self
                .package
                .units
                .iter()
                .any(|unit| unit.source.id() == parameter.span.file)
            || self
                .unit
                .functions_containing(self.value.span)
                .any(|function| {
                    function.is_anonymous && function.is_async
                        || (semantics::interpolatable::borrows_key(self.unit, function)
                            && function
                                .parameters
                                .first()
                                .is_some_and(|key| key.span == self.binding.span))
                })
        {
            return None;
        }
        let destination = parameter.element_value_type_ref()?;
        let storage = self
            .unit
            .flow_binding_types
            .get(&self.binding.span)
            .unwrap_or(&self.binding.value_type);
        (storage == destination
            && self.unit.inferred_value_type(self.value).as_ref() == Some(destination))
        .then_some(destination)
    }

    fn lowered_as_clone(&self) -> bool {
        semantics::clone_preserved_name(&self.binding.value_type, || {
            self.source_destination() == Some(&self.binding.value_type)
        })
    }

    fn clones_handle(&self) -> bool {
        matches!(self.source_destination(), Some(ValueType::SharedReference(expected))
            if semantics::clones_shared_handle(self.package, expected, &self.binding.value_type))
    }

    fn preservation_reason(
        &self,
        witness: ReadReuse,
        add: &mut impl FnMut(&str, Span),
    ) -> &'static str {
        let (role, span, reason) = match witness {
            ReadReuse::LaterRead(span) | ReadReuse::Completion(span)
                if in_finally(&self.unit.tree.root, span) =>
            {
                (
                    "cleanup-read",
                    span,
                    "The original is still read in `finally`.",
                )
            }
            ReadReuse::LaterRead(span) => {
                ("later-read", span, "A later read can still use this value.")
            }
            ReadReuse::Completion(span) => (
                "completion-read",
                span,
                "A completion path still needs the captured storage.",
            ),
            ReadReuse::Loop(span) => ("loop", span, "The loop can read this binding again."),
            ReadReuse::EarlierLoan(span) => (
                "earlier-loan",
                span,
                "An earlier loan is still active during this argument's evaluation.",
            ),
            ReadReuse::Capture(span) => (
                "capture",
                span,
                "The capturing callable can run more than once.",
            ),
        };
        add(role, span);
        reason
    }
}

fn in_finally(node: &SyntaxNode, read: Span) -> bool {
    node.span.start <= read.start
        && read.end <= node.span.end
        && (node.kind == SyntaxKind::FinallyClause
            || node.children.iter().any(|child| in_finally(child, read)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tooling::{SnapshotOptions, SourceInput};

    const URI: &str = "file:///workspace/ownership.trn";

    fn explain(text: &str, probes: &[&str]) -> Vec<OwnershipExplanation> {
        let mut engine = ToolingEngine::default();
        let snapshot = engine
            .open_snapshot(
                vec![SourceInput {
                    uri: URI.to_owned(),
                    text: text.to_owned(),
                }],
                None,
                None,
                SnapshotOptions {
                    semantic: true,
                    ..SnapshotOptions::default()
                },
            )
            .expect("open semantic snapshot");
        probes
            .iter()
            .map(|probe| {
                let offset = text.find(probe).expect("probe") + probe.len() - 1;
                match engine
                    .explain_ownership(&snapshot.snapshot_id, URI, offset)
                    .expect("query")
                {
                    Availability::Known(explanation) => explanation,
                    unavailable => panic!(
                        "{probe}: {unavailable:?}: {:?}",
                        engine.editor_diagnostics(&snapshot.snapshot_id, URI)
                    ),
                }
            })
            .collect()
    }

    fn witness(explanation: &OwnershipExplanation, role: &str) -> usize {
        explanation
            .evidence
            .iter()
            .find(|item| item.role == role)
            .unwrap_or_else(|| panic!("no {role}: {explanation:?}"))
            .location
            .span
            .start
    }

    #[test]
    fn later_read_changes_move_to_clone() {
        let once = "namespace app\nfunction take; text string\n    print; text\nfunction main;\n    item string = 'abc'\n    take; item\n";
        let twice = format!("{once}    print; item\n");
        let moved = &explain(once, &["take; item"])[0];
        let cloned = &explain(&twice, &["take; item"])[0];
        assert_eq!(moved.action, "move");
        assert!(moved.implicit);
        assert_eq!(witness(moved, "last-use"), once.rfind("item").unwrap());
        assert_eq!(cloned.action, "clone");
        assert_eq!(witness(cloned, "later-read"), twice.rfind("item").unwrap());
        assert_eq!(
            witness(cloned, "parameter"),
            twice.find("text string").unwrap()
        );
        assert_eq!(
            witness(cloned, "binding"),
            twice.find("item string").unwrap()
        );
    }

    #[test]
    fn callable_carriers_clone_even_on_last_use() {
        let text =
            include_str!("../../../../tests/conformance/run/shared-capture-invocation/case.trn");
        let answers = explain(text, &["invoke; method", "invoke; write"]);
        assert_eq!(answers[0].action, "clone");
        assert_eq!(
            witness(&answers[0], "binding"),
            text.find("method =").unwrap()
        );
        assert_eq!(answers[1].action, "clone");
        assert_eq!(
            witness(&answers[1], "later-read"),
            text.rfind("write").unwrap()
        );
    }

    #[test]
    fn adapter_clones_but_invocation_consumes() {
        let text = "namespace app\nfunction main;\n    shared = function int;\n        return 1\n    once consuming function to int = shared\n    print; (once;)\n";
        let answers = explain(text, &["= shared", "(once"]);
        assert_eq!(answers[0].action, "clone");
        assert_eq!(answers[1].action, "move");
    }

    #[test]
    fn uncertain_storage_does_not_change_other_reads() {
        let text = "namespace app\nfunction take; text string, flag bool\n    print; text, flag\nfunction choose; flag bool\n    if flag\n        item = 'abc'\n    take; item, flag\n    other = 'def'\n    take; other, flag\n";
        let answers = explain(text, &["item, flag", "take; item", "take; other"]);
        assert_eq!(answers[0].action, "copy");
        assert_eq!(answers[1].action, "value-read");
        assert!(answers[1].reason.contains("slot"));
        assert_eq!(answers[2].action, "move");
    }

    #[test]
    fn cleanup_and_disjoint_branches() {
        let text = "namespace app\nfunction take; text string\n    print; text\nfunction choose; flag bool, item string\n    if flag\n        take; item\n    else\n        print; item\nfunction main;\n    note string = 'abc'\n    try\n        take; note\n    finally\n        print; note\n";
        let answers = explain(text, &["take; item", "take; note"]);
        assert_eq!(answers[0].action, "move");
        assert_eq!(answers[1].action, "clone");
        assert_eq!(
            witness(&answers[1], "cleanup-read"),
            text.rfind("note").unwrap()
        );
    }

    #[test]
    fn explicit_move_and_parameter_loans() {
        let text = "namespace app\nfunction take; text string\n    print; text\nfunction observe; input ref string\n    print; input\nfunction edit; target mutable ref string\n    target = 'new'\nfunction main;\n    item string = 'abc'\n    observe; item\n    edit; item\n    take; move item\n";
        let answers = explain(text, &["observe; item", "edit; item", "take; move item"]);
        assert_eq!(answers[0].action, "borrow");
        assert_eq!(answers[1].action, "borrow-mut");
        assert_eq!(
            witness(&answers[1], "lender"),
            text.find("item string").unwrap()
        );
        assert_eq!(answers[2].action, "move");
        assert!(!answers[2].implicit);
        assert_eq!(
            witness(&answers[2], "operation"),
            text.rfind("move item").unwrap()
        );
    }

    #[test]
    fn shared_handle_is_not_a_payload_copy() {
        let text = "namespace app\nfunction read; handle shared ref bool, flag bool\n    print; handle, flag\nfunction main;\n    item bool = true\n    handle = shared ref item\n    other bool = false\n    read; handle, other\n";
        let answers = explain(
            text,
            &["shared ref item", "    read; handle", "handle, other"],
        );
        assert_eq!(answers[0].action, "share");
        assert!(!answers[0].implicit);
        assert_eq!(
            witness(&answers[0], "lender"),
            text.find("item bool").unwrap()
        );
        assert_eq!(answers[1].action, "clone-handle");
        assert_eq!(answers[2].action, "copy");
    }
}
