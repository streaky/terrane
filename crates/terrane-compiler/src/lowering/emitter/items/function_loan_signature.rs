use std::collections::{BTreeMap, BTreeSet};

use crate::{
    lowering::helpers::{rust_reference_element_type, rust_value_type_named_loans},
    semantics::{FunctionContract, HelperLoanInput, SemanticPackage, ValueType},
};

#[derive(Default)]
pub(super) struct LoanSignature {
    borrows_receiver: bool,
    parameters: BTreeMap<usize, String>,
    result: Option<String>,
    lifetimes: BTreeMap<String, BTreeSet<String>>,
}

impl LoanSignature {
    pub(super) fn new(
        package: &SemanticPackage,
        contract: &FunctionContract,
        result: Option<&ValueType>,
        reference_lender: Option<usize>,
    ) -> Self {
        let aggregate_result = result.is_some_and(|result| {
            !matches!(
                result,
                ValueType::Reference(_) | ValueType::MutableReference(_)
            ) && has_source_reference(result)
        });
        if !aggregate_result
            && !contract.parameters.iter().any(|parameter| {
                matches!(&parameter.value_type, Some(ValueType::MutableReference(item))
                if has_source_reference(item.value_type_ref()))
            })
        {
            return Self::default();
        }
        let Some(summary) = package.aggregate_helper_loan_summary(contract.span) else {
            return Self::default();
        };
        let mut plan = Self::default();
        if aggregate_result {
            let lifetime = "'loan_result".to_owned();
            plan.result = Some(lifetime.clone());
            plan.lifetimes.entry(lifetime.clone()).or_default();
            for &source in &summary.result {
                plan.link(contract, source, &lifetime, reference_lender);
            }
        }
        // A generic receiver carries its loans in Self's type arguments. The
        // receiver borrow stays call-scoped; an explicit writer parameter, by
        // contrast, must name the lifetimes of any borrowed leaves it stores.
        for (writer, sources) in summary.parameter_stores() {
            if !matches!(&contract.parameters[writer].value_type, Some(ValueType::MutableReference(item))
                if has_source_reference(item.value_type_ref()))
                || sources
                    .iter()
                    .all(|&source| source == HelperLoanInput::Parameter(writer))
            {
                continue;
            }
            let lifetime = plan.name_parameter(contract, writer, reference_lender);
            for &source in sources {
                plan.link(contract, source, &lifetime, reference_lender);
            }
        }
        plan
    }

    fn name_parameter(
        &mut self,
        contract: &FunctionContract,
        index: usize,
        reference_lender: Option<usize>,
    ) -> String {
        self.parameters.entry(index).or_insert_with(|| {
            if reference_lender == Some(index)
                && matches!(&contract.parameters[index].value_type, Some(ValueType::Reference(item) | ValueType::MutableReference(item))
                    if !has_source_reference(item.value_type_ref()))
            {
                "'a".to_owned()
            } else {
                format!("'loan_arg{index}")
            }
        }).clone()
    }

    fn link(
        &mut self,
        contract: &FunctionContract,
        source: HelperLoanInput,
        destination: &str,
        reference_lender: Option<usize>,
    ) {
        let source = match source {
            HelperLoanInput::Parameter(index) => index,
            HelperLoanInput::ReceiverContents => return,
            HelperLoanInput::ReceiverPlace => {
                self.borrows_receiver = true;
                self.lifetimes
                    .entry("'loan_self".to_owned())
                    .or_default()
                    .insert(destination.to_owned());
                return;
            }
        };
        if !contract.parameters[source]
            .binding_value_type()
            .as_ref()
            .is_some_and(has_source_reference)
        {
            // A generic value already carries its own lifetime in its type.
            return;
        }
        let lender = self.name_parameter(contract, source, reference_lender);
        if lender != destination {
            self.lifetimes
                .entry(lender)
                .or_default()
                .insert(destination.to_owned());
        }
    }

    pub(super) fn generics(&self, has_reference_lender: bool) -> Vec<String> {
        let mut generics = Vec::new();
        if has_reference_lender {
            generics.push(self.lifetime_declaration("'a"));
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

    pub(super) fn receiver<'a>(&self, receiver: &'a str) -> &'a str {
        if self.borrows_receiver {
            match receiver {
                "&self" => "&'loan_self self",
                "&mut self" => "&'loan_self mut self",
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

    pub(super) fn parameter_type(
        &self,
        package: &SemanticPackage,
        parameter: &ValueType,
        index: usize,
        outer_lifetime: &str,
    ) -> Option<String> {
        let lifetime = self.parameters.get(&index)?;
        let value = match parameter {
            ValueType::MutableReference(item) if has_source_reference(item.value_type_ref()) => {
                let target = rust_value_type_named_loans(package, item.value_type(), lifetime);
                format!("&{outer_lifetime}mut {target}")
            }
            ValueType::Reference(item) if has_source_reference(item.value_type_ref()) => {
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

    pub(super) fn result_type(
        &self,
        package: &SemanticPackage,
        result: &ValueType,
    ) -> Option<String> {
        self.result
            .as_ref()
            .map(|lifetime| rust_value_type_named_loans(package, result.clone(), lifetime))
    }
}

fn has_source_reference(ty: &ValueType) -> bool {
    match ty {
        ValueType::Reference(_) | ValueType::MutableReference(_) => true,
        ValueType::Optional(inner) => has_source_reference(inner),
        ValueType::List(item)
        | ValueType::Tuple(item, _)
        | ValueType::Set(item)
        | ValueType::UnorderedSet(item)
        | ValueType::SharedReference(item) => has_source_reference(item.value_type_ref()),
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            has_source_reference(key.value_type_ref())
                || has_source_reference(value.value_type_ref())
        }
        ValueType::Object(identity) => {
            identity.type_arguments.iter().any(has_source_reference)
                || identity
                    .application
                    .as_deref()
                    .is_some_and(has_source_reference)
        }
        _ => false,
    }
}
