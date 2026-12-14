use std::collections::{BTreeMap, BTreeSet};

use crate::{
    lowering::helpers::{
        OBJECT_FIELD_LOAN_LIFETIME, rust_reference_element_type, rust_value_type_named_loans,
    },
    semantics::{
        FunctionContract, HelperLoanInput, ObjectIdentity, SemanticPackage, ValueType,
        class_has_concrete_field_loans, has_explicit_loans,
    },
};

#[derive(Default)]
pub(in crate::lowering::emitter::items) struct LoanSignature {
    borrows_receiver: bool,
    receiver_has_field_lifetime: bool,
    boxed_execution_loan: bool,
    parameters: BTreeMap<usize, String>,
    result: Option<String>,
    reference_result_lender: Option<usize>,
    lifetimes: BTreeMap<String, BTreeSet<String>>,
}

impl LoanSignature {
    pub(in crate::lowering::emitter::items) fn new(
        package: &SemanticPackage,
        receiver: Option<&ObjectIdentity>,
        contract: &FunctionContract,
        result: Option<&ValueType>,
        reference_lender: Option<usize>,
    ) -> Self {
        Self::plan(package, receiver, false, contract, result, reference_lender)
    }

    pub(in crate::lowering::emitter::items) fn new_dispatch(
        package: &SemanticPackage,
        receiver: &ObjectIdentity,
        contract: &FunctionContract,
        result: Option<&ValueType>,
        reference_lender: Option<usize>,
    ) -> Self {
        Self::plan(
            package,
            Some(receiver),
            true,
            contract,
            result,
            reference_lender,
        )
    }

    pub(in crate::lowering::emitter::items) fn new_interface(
        package: &SemanticPackage,
        receiver: &ObjectIdentity,
        contract: &FunctionContract,
    ) -> Self {
        let mut plan = Self::new_dispatch(
            package,
            receiver,
            contract,
            contract.return_type.as_ref(),
            None,
        );
        if contract.is_async {
            for (index, parameter) in contract.parameters.iter().enumerate() {
                if parameter
                    .value_type
                    .as_ref()
                    .is_some_and(|ty| has_source_reference(package, ty))
                {
                    plan.boxed_execution_loan = true;
                    let lifetime = plan.name_parameter(package, contract, index, None);
                    plan.add_execution_bound(lifetime);
                }
            }
            if plan.boxed_execution_loan && plan.borrows_receiver {
                plan.add_execution_bound("'loan_self".to_owned());
            }
        }
        plan
    }

    fn add_execution_bound(&mut self, lifetime: String) {
        self.lifetimes
            .entry(lifetime)
            .or_default()
            .insert("'loan_run".to_owned());
    }

    pub(in crate::lowering::emitter::items) fn boxed_future_lifetime(
        &self,
        mode: crate::InvocationMode,
    ) -> &'static str {
        if self.boxed_execution_loan {
            "'loan_run"
        } else if mode == crate::InvocationMode::Consuming {
            "'static"
        } else {
            "'_"
        }
    }

    fn plan(
        package: &SemanticPackage,
        receiver: Option<&ObjectIdentity>,
        dispatch: bool,
        contract: &FunctionContract,
        result: Option<&ValueType>,
        reference_lender: Option<usize>,
    ) -> Self {
        let has_source_reference = |ty: &ValueType| has_source_reference(package, ty);
        let reference_result_lender = reference_lender.filter(|&index| {
            // The outer borrow names the selected lender; its contents
            // lifetime is independent and must be reproduced in the result.
            matches!(result, Some(ValueType::Reference(item) | ValueType::MutableReference(item))
                if has_source_reference(item.value_type_ref()))
                && matches!(&contract.parameters[index].value_type,
                    Some(ValueType::Reference(item) | ValueType::MutableReference(item))
                    if has_source_reference(item.value_type_ref()))
        });
        let receiver_has_field_lifetime = !contract.is_static
            && receiver
                .or(contract.owner_identity.as_ref())
                .is_some_and(|identity| class_has_concrete_field_loans(package, identity));
        let aggregate_result = result.is_some_and(|result| {
            !matches!(
                result,
                ValueType::Reference(_) | ValueType::MutableReference(_)
            ) && has_source_reference(result)
        });
        let mut plan = Self {
            receiver_has_field_lifetime,
            reference_result_lender,
            ..Self::default()
        };
        if let Some(index) = reference_result_lender {
            plan.name_parameter(package, contract, index, reference_lender);
        }
        if !aggregate_result
            && !receiver_has_field_lifetime
            && !contract.parameters.iter().any(|parameter| {
                matches!(&parameter.value_type, Some(ValueType::MutableReference(item) | ValueType::SharedReference(item))
                if has_source_reference(item.value_type_ref()))
            })
        {
            return plan;
        }
        let summary = if dispatch && let Some(receiver) = receiver {
            package.aggregate_dispatch_loan_summary(receiver, contract.span)
        } else {
            package.aggregate_helper_loan_summary(contract.span)
        };
        let Some(summary) = summary else {
            return plan;
        };
        if aggregate_result {
            let lifetime = "'loan_result".to_owned();
            plan.result = Some(lifetime.clone());
            plan.lifetimes.entry(lifetime.clone()).or_default();
            for &source in &summary.result {
                plan.link(
                    package,
                    contract,
                    source,
                    (&lifetime, result),
                    reference_lender,
                );
            }
        }
        // Generic receiver loans already travel in Self's type arguments. For
        // concrete fields the class's lifetime is also part of Self, distinct
        // from the call-scoped `&mut self` borrow.
        if receiver_has_field_lifetime && let Some(sources) = summary.receiver_stores() {
            for &source in sources {
                plan.link(
                    package,
                    contract,
                    source,
                    (OBJECT_FIELD_LOAN_LIFETIME, None),
                    reference_lender,
                );
            }
        }
        for (writer, sources) in summary.parameter_stores() {
            if !matches!(&contract.parameters[writer].value_type, Some(ValueType::MutableReference(item) | ValueType::SharedReference(item))
                if has_source_reference(item.value_type_ref()))
                || sources
                    .iter()
                    .all(|&source| source == HelperLoanInput::Parameter(writer))
            {
                continue;
            }
            let lifetime = plan.name_parameter(package, contract, writer, reference_lender);
            for &source in sources {
                plan.link(
                    package,
                    contract,
                    source,
                    (&lifetime, contract.parameters[writer].value_type.as_ref()),
                    reference_lender,
                );
            }
        }
        plan
    }

    fn name_parameter(
        &mut self,
        package: &SemanticPackage,
        contract: &FunctionContract,
        index: usize,
        reference_lender: Option<usize>,
    ) -> String {
        self.parameters.entry(index).or_insert_with(|| {
            if reference_lender == Some(index)
                && matches!(&contract.parameters[index].value_type, Some(ValueType::Reference(item) | ValueType::MutableReference(item))
                    if !has_source_reference(package, item.value_type_ref()))
            {
                "'a".to_owned()
            } else {
                format!("'loan_arg{index}")
            }
        }).clone()
    }

    fn link(
        &mut self,
        package: &SemanticPackage,
        contract: &FunctionContract,
        source: HelperLoanInput,
        (destination, storage): (&str, Option<&ValueType>),
        reference_lender: Option<usize>,
    ) {
        let source = match source {
            HelperLoanInput::Parameter(index) => index,
            HelperLoanInput::ReceiverContents => {
                if self.receiver_has_field_lifetime && destination != OBJECT_FIELD_LOAN_LIFETIME {
                    self.lifetimes
                        .entry(OBJECT_FIELD_LOAN_LIFETIME.to_owned())
                        .or_default()
                        .insert(destination.to_owned());
                }
                return;
            }
            HelperLoanInput::ReceiverPlace => {
                self.borrows_receiver = true;
                self.lifetimes
                    .entry("'loan_self".to_owned())
                    .or_default()
                    .insert(destination.to_owned());
                return;
            }
        };
        let Some(ty) = contract.parameters[source]
            .binding_value_type()
            .filter(|ty| has_source_reference(package, ty))
        else {
            // A generic value already carries its own lifetime in its type.
            return;
        };
        let lender = self.name_parameter(package, contract, source, reference_lender);
        if lender != destination {
            // Shared cells are invariant: a one-way outlives bound would
            // allow shortening a loan through one alias while another could
            // still read it. Equate only the payloads, not the writer borrow.
            if crate::semantics::retains_shared_loan(package, &ty, storage) {
                self.lifetimes
                    .entry(destination.to_owned())
                    .or_default()
                    .insert(lender.clone());
            }
            self.lifetimes
                .entry(lender)
                .or_default()
                .insert(destination.to_owned());
        }
    }

    pub(in crate::lowering::emitter::items) fn generics(
        &self,
        has_reference_lender: bool,
    ) -> Vec<String> {
        let mut generics = Vec::new();
        if has_reference_lender {
            generics.push(self.lifetime_declaration("'a"));
        }
        if self.boxed_execution_loan {
            generics.push("'loan_run".to_owned());
        }
        if self.borrows_receiver {
            generics.push(self.lifetime_declaration("'loan_self"));
        }
        generics.extend(
            self.parameters
                .values()
                .filter(|name| name.as_str() != "'a")
                .map(|name| self.lifetime_declaration(name)),
        );
        generics.extend(
            self.result
                .iter()
                .map(|name| self.lifetime_declaration(name)),
        );
        generics
    }

    pub(in crate::lowering::emitter::items) fn receiver_contents_bound(&self) -> Option<String> {
        self.lifetimes
            .contains_key(OBJECT_FIELD_LOAN_LIFETIME)
            .then(|| self.lifetime_declaration(OBJECT_FIELD_LOAN_LIFETIME))
    }

    pub(in crate::lowering::emitter::items) fn receiver<'a>(&self, receiver: &'a str) -> &'a str {
        if self.borrows_receiver {
            match receiver {
                "&self" => "&'loan_self self",
                "&mut self" => "&'loan_self mut self",
                _ => receiver,
            }
        } else if self.boxed_execution_loan {
            match receiver {
                "&self" => "&'loan_run self",
                "&mut self" => "&'loan_run mut self",
                _ => receiver,
            }
        } else {
            receiver
        }
    }

    fn lifetime_declaration(&self, name: &str) -> String {
        self.lifetimes
            .get(name)
            .filter(|bounds| !bounds.is_empty())
            .map_or_else(
                || name.to_owned(),
                |bounds| {
                    format!(
                        "{name}: {}",
                        bounds
                            .iter()
                            .map(String::as_str)
                            .collect::<Vec<_>>()
                            .join(" + ")
                    )
                },
            )
    }

    pub(in crate::lowering::emitter::items) fn parameter_type(
        &self,
        package: &SemanticPackage,
        parameter: &ValueType,
        index: usize,
        outer_lifetime: &str,
    ) -> Option<String> {
        let lifetime = self.parameters.get(&index)?;
        let outer_lifetime = if self.boxed_execution_loan && outer_lifetime.is_empty() {
            "'loan_run "
        } else {
            outer_lifetime
        };
        let value = match parameter {
            ValueType::MutableReference(item)
                if has_source_reference(package, item.value_type_ref()) =>
            {
                let target = rust_value_type_named_loans(package, item.value_type(), lifetime);
                format!("&{outer_lifetime}mut {target}")
            }
            ValueType::Reference(item) if has_source_reference(package, item.value_type_ref()) => {
                let target = rust_value_type_named_loans(package, item.value_type(), lifetime);
                format!("&{outer_lifetime}{target}")
            }
            ValueType::MutableReference(item) => {
                format!(
                    "&{lifetime} mut {}",
                    rust_reference_element_type(package, item)
                )
            }
            ValueType::Reference(item) => {
                format!("&{lifetime} {}", rust_reference_element_type(package, item))
            }
            parameter => rust_value_type_named_loans(package, parameter.clone(), lifetime),
        };
        Some(value)
    }

    pub(in crate::lowering::emitter::items) fn result_type(
        &self,
        package: &SemanticPackage,
        result: &ValueType,
    ) -> Option<String> {
        if let Some(index) = self.reference_result_lender {
            let (item, mutable) = match result {
                ValueType::Reference(item) => (item, ""),
                ValueType::MutableReference(item) => (item, "mut "),
                _ => unreachable!("only reference results have an outer lender"),
            };
            let target =
                rust_value_type_named_loans(package, item.value_type(), &self.parameters[&index]);
            return Some(format!("&'a {mutable}{target}"));
        }
        self.result
            .as_ref()
            .map(|lifetime| rust_value_type_named_loans(package, result.clone(), lifetime))
    }
}

fn has_source_reference(package: &SemanticPackage, ty: &ValueType) -> bool {
    has_explicit_loans(ty, &|identity| {
        class_has_concrete_field_loans(package, identity)
    })
}
