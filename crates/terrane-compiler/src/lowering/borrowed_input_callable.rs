//! Stateful callable erasure must bind borrowed inputs at each invocation, not
//! in a stored Arguments tuple. Shapes are authority-only; payload/result types
//! remain generic, so this also works inside generic source functions.
use std::fmt::Write as _;

use crate::semantics::{
    CallableEffects, CallableParameterType, ElementType, InvocationMode, SemanticPackage,
    TaskTransferability, ValueType, class_has_concrete_field_loans, has_explicit_loans,
    has_invariant_loans,
};

pub(super) fn has_borrowed_inputs(parameters: &[CallableParameterType]) -> bool {
    parameters.iter().any(|parameter| {
        matches!(
            parameter.value_type_ref(),
            ValueType::Reference(_) | ValueType::MutableReference(_)
        )
    })
}

/// A repeatable callable owns its environment, but each invocation can lend
/// from its arguments. A future's execution borrow need not survive in its
/// completed value.
#[derive(PartialEq)]
pub(super) struct AsyncLoanAbi<'a> {
    lenders: std::borrow::Cow<'a, [usize]>,
    split: bool,
    invariant_result: bool,
    independent_payloads: Vec<usize>,
    writer_lenders: Vec<(usize, usize, bool)>,
}

impl<'a> AsyncLoanAbi<'a> {
    pub(super) fn new(
        package: &SemanticPackage,
        parameters: &[CallableParameterType],
        result: &ElementType,
        effects: &'a CallableEffects,
    ) -> Option<Self> {
        if effects.modes.written != InvocationMode::Shared || effects.borrowed_environment {
            return None;
        }
        let has_loans = |ty: &ValueType| {
            has_explicit_loans(ty, &|identity| {
                class_has_concrete_field_loans(package, identity)
            })
        };
        let result_type = result.value_type_ref();
        let lenders = effects.invocation_result_lenders(parameters, result_type, has_loans);
        let invariant_result = has_invariant_loans(package, result_type);
        let mut writer_parameters = std::collections::BTreeSet::new();
        let writer_lenders: Vec<_> = effects
            .async_writer_lenders
            .iter()
            .filter_map(|&(writer, input)| {
                let destination = parameters[writer].value_type_ref();
                let source = parameters[input].value_type_ref();
                if !has_loans(destination) || !has_loans(source) {
                    return None;
                }
                writer_parameters.extend([writer, input]);
                Some((
                    writer,
                    input,
                    crate::semantics::retains_shared_loan(package, source, Some(destination)),
                ))
            })
            .collect();
        let mut borrowed = false;
        let mut execution_only = false;
        let mut independent_payloads = Vec::new();
        for (index, parameter) in parameters.iter().enumerate() {
            let ty = parameter.value_type_ref();
            if has_loans(ty) {
                borrowed = true;
                let lends = lenders.contains(&index);
                execution_only |= !lends;
                let invariant = has_invariant_loans(package, ty)
                    || (parameter.requires_mutable_reference()
                        && matches!(ty, ValueType::Reference(item) if has_loans(item.value_type_ref())));
                if (invariant || writer_parameters.contains(&index)) && !(lends && invariant_result)
                {
                    independent_payloads.push(index);
                }
            }
        }
        if !borrowed {
            return None;
        }
        // An empty invariant result must be produced at the caller-chosen
        // lifetime: unlike a covariant result, it cannot shorten from 'static.
        let split = (execution_only && !lenders.is_empty())
            || !independent_payloads.is_empty()
            || (invariant_result && lenders.is_empty());
        Some(Self {
            lenders,
            split,
            invariant_result,
            independent_payloads,
            writer_lenders,
        })
    }

    pub(super) fn has_witness(&self) -> bool {
        self.split
    }

    pub(super) fn rust_type(
        &self,
        package: &SemanticPackage,
        parameters: &[CallableParameterType],
        result: &ElementType,
        transferability: TaskTransferability,
        effects: &CallableEffects,
    ) -> String {
        let mut inputs = Vec::with_capacity(parameters.len() + usize::from(self.split));
        for (index, parameter) in parameters.iter().enumerate() {
            let outer = if self.split && !self.lenders.contains(&index) {
                "'run"
            } else {
                "'loan"
            };
            let ty = if parameter.is_variadic() {
                ValueType::List(parameter.element_type())
            } else if parameter.requires_mutable_reference()
                && let ValueType::Reference(item) = parameter.value_type_ref()
            {
                ValueType::MutableReference(item.clone())
            } else {
                parameter.element_type().value_type()
            };
            let has_inner_loans = |item: &ElementType| {
                has_explicit_loans(item.value_type_ref(), &|identity| {
                    class_has_concrete_field_loans(package, identity)
                })
            };
            let input = if self.independent_payloads.binary_search(&index).is_ok() {
                let payload = format!("'arg{index}");
                match ty {
                    ValueType::MutableReference(item) if has_inner_loans(&item) => format!(
                        "&{outer} mut {}",
                        super::helpers::rust_value_type_named_loans(
                            package,
                            item.value_type(),
                            &payload
                        )
                    ),
                    ValueType::Reference(item) if has_inner_loans(&item) => format!(
                        "&{outer} {}",
                        super::helpers::rust_value_type_named_loans(
                            package,
                            item.value_type(),
                            &payload
                        )
                    ),
                    _ => super::helpers::rust_value_type_named_loans(package, ty, &payload),
                }
            } else {
                super::helpers::rust_value_type_named_loans(package, ty, outer)
            };
            inputs.push(input);
        }
        let binder = self.bind_input_lifetimes(&mut inputs);
        let result_lifetime = if self.lenders.is_empty() && !self.invariant_result {
            "'static"
        } else {
            "'loan"
        };
        let result = super::helpers::rust_value_type_named_loans(
            package,
            result.value_type(),
            result_lifetime,
        );
        let output = if effects.requires_throwing_abi() {
            format!("Result<{result}, TerraneError>")
        } else {
            result
        };
        let send = super::helpers::future_send_bound(transferability);
        let future_lifetime = if self.split { "'run" } else { "'loan" };
        format!(
            "std::sync::Arc<dyn for<{binder}> Fn({}) -> std::pin::Pin<Box<dyn Future<Output = {output}>{send} + {future_lifetime}>> + Send + Sync>",
            inputs.join(", "),
        )
    }

    fn bind_input_lifetimes(&self, inputs: &mut Vec<String>) -> String {
        let mut binder = if self.split { "'run, 'loan" } else { "'loan" }.to_owned();
        if self.split {
            // References in this zero-storage witness express outlives
            // bounds that cannot be written on a higher-ranked Fn binder.
            let mut witness = "&'run &'loan ()".to_owned();
            for &index in &self.independent_payloads {
                let target = if self.lenders.contains(&index) {
                    "'loan"
                } else {
                    "'run"
                };
                write!(binder, ", 'arg{index}").expect("writing to String");
                write!(witness, ", &{target} &'arg{index} ()").expect("writing to String");
            }
            let parameter_lifetime = |index| {
                if self.independent_payloads.binary_search(&index).is_ok() {
                    format!("'arg{index}")
                } else if self.lenders.contains(&index) {
                    "'loan".to_owned()
                } else {
                    "'run".to_owned()
                }
            };
            for &(writer, input, invariant) in &self.writer_lenders {
                let writer = parameter_lifetime(writer);
                let input = parameter_lifetime(input);
                write!(witness, ", &{writer} &{input} ()").expect("writing to String");
                if invariant {
                    write!(witness, ", &{input} &{writer} ()").expect("writing to String");
                }
            }
            if self.independent_payloads.is_empty() && self.writer_lenders.is_empty() {
                inputs.push(format!("Option<{witness}>"));
            } else {
                inputs.push(format!("Option<({witness})>"));
            }
        }
        binder
    }

    pub(super) fn closure(
        &self,
        rust_type: &str,
        parameters: impl Iterator<Item = String>,
        body: &str,
    ) -> String {
        let parameters = parameters
            .chain(self.split.then(|| "_".to_owned()))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{{ let __terrane_callable: {rust_type} = std::sync::Arc::new(move |{parameters}| {{ {body} }}); __terrane_callable }}"
        )
    }

    pub(super) fn forwarding_closure(
        &self,
        rust_type: &str,
        arity: usize,
        source: &Self,
        widen_throws: bool,
        destination_throws: bool,
        render_payload: impl FnOnce() -> String,
    ) -> String {
        let parameters = || (0..arity).map(|index| format!("argument_{index}"));
        // The destination witness establishes the bounds needed to
        // specialize the source invocation. Its value is immaterial, and
        // the physical witness types can differ across origins.
        let arguments = parameters()
            .chain(source.split.then(|| "None".to_owned()))
            .collect::<Vec<_>>()
            .join(", ");
        let invocation = format!("callable({arguments})");
        let body = self.adapt_future(
            invocation,
            source,
            widen_throws,
            destination_throws,
            render_payload,
        );
        self.closure(rust_type, parameters(), &body)
    }

    pub(super) fn adapt_future(
        &self,
        invocation: String,
        source: &Self,
        widen_throws: bool,
        destination_throws: bool,
        render_payload: impl FnOnce() -> String,
    ) -> String {
        let shorten =
            source.lenders.is_empty() && !source.invariant_result && !self.lenders.is_empty();
        if shorten || widen_throws {
            // Future::Output is invariant in the erased future. Coerce the
            // completed value, not the original boxed future.
            let (coercion, value) = if shorten {
                let payload = render_payload();
                let ty = if destination_throws && !widen_throws {
                    format!("Result<{payload}, TerraneError>")
                } else {
                    payload
                };
                (
                    format!("let value: {ty} = callable_future.await; "),
                    "value",
                )
            } else {
                (String::new(), "callable_future.await")
            };
            let output = if widen_throws {
                format!("Ok({value})")
            } else {
                value.to_owned()
            };
            format!(
                "{{ let callable_future = {invocation}; Box::pin(async move {{ {coercion}{output} }}) as _ }}"
            )
        } else {
            invocation
        }
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Shape {
    inputs: Vec<u8>,
    mutable: bool,
    borrowed_environment: bool,
}

impl Shape {
    pub(super) fn new(
        parameters: &[CallableParameterType],
        mode: InvocationMode,
        borrowed_environment: bool,
    ) -> Option<Self> {
        if mode == InvocationMode::Shared || !has_borrowed_inputs(parameters) {
            return None;
        }
        let inputs = parameters
            .iter()
            .map(|parameter| match parameter.value_type_ref() {
                ValueType::Reference(_) => 1,
                ValueType::MutableReference(_) => 2,
                _ => 0,
            })
            .collect::<Vec<_>>();
        Some(Self {
            inputs,
            mutable: mode == InvocationMode::Mutable,
            borrowed_environment,
        })
    }

    pub(super) fn name(&self) -> String {
        let mode = if self.mutable { "Mutable" } else { "Consuming" };
        let environment = if self.borrowed_environment {
            "Borrowed"
        } else {
            "Owned"
        };
        let authority = self
            .inputs
            .iter()
            .map(|kind| match kind {
                0 => 'V',
                1 => 'R',
                2 => 'M',
                _ => unreachable!(),
            })
            .collect::<String>();
        format!("Terrane{environment}{mode}Inputs{authority}")
    }

    pub(super) fn rust_type(
        &self,
        package: &SemanticPackage,
        parameters: &[CallableParameterType],
        output: &str,
    ) -> String {
        let arguments = parameters
            .iter()
            .map(|parameter| match parameter.value_type_ref() {
                ValueType::Reference(inner) | ValueType::MutableReference(inner) => {
                    super::helpers::rust_reference_element_type(package, inner)
                }
                _ => super::helpers::rust_callable_parameter_type(package, parameter),
            })
            .chain(std::iter::once(output.to_owned()))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{}<{}{arguments}>",
            self.name(),
            if self.borrowed_environment {
                "'_, "
            } else {
                ""
            }
        )
    }

    pub(super) fn runtime(&self) -> String {
        let types = (0..self.inputs.len())
            .map(|index| format!("A{index}"))
            .chain(std::iter::once("Output".to_owned()))
            .collect::<Vec<_>>()
            .join(", ");
        let arguments = self
            .inputs
            .iter()
            .enumerate()
            .map(|(index, kind)| {
                format!(
                    "{}A{index}",
                    match kind {
                        0 => "",
                        1 => "&",
                        2 => "&mut ",
                        _ => unreachable!(),
                    }
                )
            })
            .collect::<Vec<_>>();
        let tuple = match arguments.as_slice() {
            [argument] => format!("({argument},)"),
            _ => format!("({})", arguments.join(", ")),
        };
        let name = self.name();
        if !self.borrowed_environment && self.mutable {
            return super::mutable_callable::runtime(&name, &types, &tuple);
        }
        let lifetime = if self.borrowed_environment {
            "'env, "
        } else {
            ""
        };
        let bounds = if self.borrowed_environment {
            "+ 'env"
        } else {
            "+ Send + 'static"
        };
        let invocation = if self.mutable { "FnMut" } else { "FnOnce" };
        let receiver = if self.mutable { "&mut self" } else { "self" };
        format!(
            r"
        pub struct {name}<{lifetime}{types}> {{
            body: Box<dyn {invocation}({tuple}) -> Output {bounds}>,
        }}
        impl<{lifetime}{types}> {name}<{lifetime}{types}> {{
            fn new<Function>(function: Function) -> Self
            where Function: {invocation}({tuple}) -> Output {bounds} {{
                Self {{ body: Box::new(function) }}
            }}
            fn call({receiver}, arguments: {tuple}) -> Output {{ (self.body)(arguments) }}
        }}
        "
        )
    }
}
