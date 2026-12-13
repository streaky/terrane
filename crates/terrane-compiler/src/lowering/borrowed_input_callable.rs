//! Stateful callable erasure must bind borrowed inputs at each invocation, not
//! in a stored Arguments tuple. Shapes are authority-only; payload/result types
//! remain generic, so this also works inside generic source functions.
use crate::semantics::{
    CallableEffects, CallableParameterType, ElementType, InvocationMode, SemanticPackage,
    TaskTransferability, ValueType, class_has_concrete_field_loans, has_explicit_loans,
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
    lenders: &'a [usize],
    split: bool,
}

impl<'a> AsyncLoanAbi<'a> {
    pub(super) fn new(
        package: &SemanticPackage,
        parameters: &[CallableParameterType],
        effects: &'a CallableEffects,
    ) -> Option<Self> {
        if effects.modes.written != InvocationMode::Shared || effects.borrowed_environment {
            return None;
        }
        let lenders = effects.async_result_lenders.as_deref()?;
        let mut borrowed = parameters.iter().enumerate().filter(|(_, parameter)| {
            has_explicit_loans(parameter.value_type_ref(), &|identity| {
                class_has_concrete_field_loans(package, identity)
            })
        });
        let first = borrowed.next()?;
        let split = !lenders.is_empty()
            && std::iter::once(first)
                .chain(borrowed)
                .any(|(index, _)| !lenders.contains(&index));
        Some(Self { lenders, split })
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
            let lifetime = if self.split && !self.lenders.contains(&index) {
                "'run"
            } else {
                "'loan"
            };
            let ty = if parameter.is_variadic() {
                ValueType::List(parameter.element_type())
            } else {
                parameter.element_type().value_type()
            };
            inputs.push(super::helpers::rust_value_type_named_loans(
                package, ty, lifetime,
            ));
        }
        if self.split {
            // This zero-storage argument encodes the implied 'loan: 'run
            // bound even in an erased higher-ranked Fn signature.
            inputs.push("Option<&'run &'loan ()>".to_owned());
        }
        let result_lifetime = if self.lenders.is_empty() {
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
        let send = if transferability == TaskTransferability::Local {
            ""
        } else {
            " + Send"
        };
        let (binder, future_lifetime) = if self.split {
            ("'run, 'loan", "'run")
        } else {
            ("'loan", "'loan")
        };
        format!(
            "std::sync::Arc<dyn for<{binder}> Fn({}) -> std::pin::Pin<Box<dyn Future<Output = {output}>{send} + {future_lifetime}>> + Send + Sync>",
            inputs.join(", "),
        )
    }

    pub(super) fn closure(
        &self,
        rust_type: &str,
        parameters: impl Iterator<Item = String>,
        body: &str,
    ) -> String {
        self.closure_with_witness(rust_type, parameters, "_", body)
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
        // The short execution lifetime and the result lender lifetime must
        // reach the original carrier together. If the destination has one
        // lifetime, the original's witness can specialize both to that one.
        let witness = if source.split && self.split {
            "__terrane_loan"
        } else {
            "_"
        };
        let arguments = parameters()
            .chain(
                source
                    .split
                    .then(|| if self.split { witness } else { "None" }.to_owned()),
            )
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
        self.closure_with_witness(rust_type, parameters(), witness, &body)
    }

    pub(super) fn adapt_future(
        &self,
        invocation: String,
        source: &Self,
        widen_throws: bool,
        destination_throws: bool,
        render_payload: impl FnOnce() -> String,
    ) -> String {
        let shorten = source.lenders.is_empty() && !self.lenders.is_empty();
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

    fn closure_with_witness(
        &self,
        rust_type: &str,
        parameters: impl Iterator<Item = String>,
        witness: &str,
        body: &str,
    ) -> String {
        let parameters = parameters
            .chain(self.split.then(|| witness.to_owned()))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{{ let __terrane_callable: {rust_type} = std::sync::Arc::new(move |{parameters}| {{ {body} }}); __terrane_callable }}"
        )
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
