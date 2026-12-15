//! Public callable shapes that can be represented without erasing a projected
//! ABI fact into generated source text. The native half retains the complete
//! operation, including generic obligations that are instantiated at use sites.
use sha2::{Digest, Sha256};
use terrane_interface_ir::{
    CallableMode, CallableType, Generic, Param, Receiver as PublicReceiver, Type,
    native::CallableSignature,
};

use crate::semantics::{CallableEffects, CallableParameterType, FunctionContract, ValueType};
use crate::{InvocationMode, ScalarType};

use super::{
    ProjectedConditionalFactory, ProjectedGenericParameter, ProjectedScopedAwait,
    checked_calls::NativeOperation,
};

/// Fingerprint the full checker declaration, excluding its synthetic spans.
pub(super) fn compiler_fingerprint(
    contract: &FunctionContract,
    conditional_factory: Option<&ProjectedConditionalFactory>,
    scoped_await: Option<&ProjectedScopedAwait>,
) -> String {
    let generics = contract
        .generic_parameters
        .iter()
        .map(|parameter| (&parameter.name, &parameter.bound))
        .collect::<Vec<_>>();
    let params = contract
        .parameters
        .iter()
        .map(|parameter| {
            (
                &parameter.name,
                &parameter.value_type,
                parameter.optional,
                parameter.mutable,
                parameter.variadic,
            )
        })
        .collect::<Vec<_>>();
    let effects = (
        contract.written_invocation_mode,
        contract.exact_invocation_mode,
        contract.is_async,
        contract.is_static,
        contract.static_class_result,
        contract.is_unsafe,
        contract.projected_provided,
        contract.throws,
        contract.task_transferability,
        &contract.thrown_types,
        contract.execution_requirements,
    );
    let bytes = serde_json::to_vec(&(
        &contract.name,
        &contract.owner_identity,
        generics,
        params,
        &contract.return_type,
        effects,
        conditional_factory,
        scoped_await,
    ))
    .expect("typed native declarations serialize");
    format!("{:x}", Sha256::digest(bytes))
}

pub(super) fn slot_fingerprint(operation: &NativeOperation) -> String {
    let encoded = serde_json::to_vec(operation).expect("native operation serializes");
    format!("{:x}", Sha256::digest(encoded))
}

pub(super) fn signature(
    source: &FunctionContract,
    projected_generics: &[ProjectedGenericParameter],
    constructor: bool,
) -> Option<CallableSignature> {
    let receiver = if source.owner_identity.is_none() {
        PublicReceiver::Free
    } else if source.is_static || constructor {
        PublicReceiver::Static
    } else {
        match source.written_invocation_mode {
            InvocationMode::Shared => PublicReceiver::Shared,
            InvocationMode::Mutable => PublicReceiver::Mutable,
            InvocationMode::Consuming => PublicReceiver::Consuming,
        }
    };
    // Native binders are carried separately from the checker contract. Do not
    // erase an obligation or visible default to put it in the portable model.
    let generics = projected_generics
        .iter()
        .map(|parameter| {
            (parameter.rust_bounds.is_empty() && parameter.default.is_none()).then(|| Generic {
                name: parameter.name.clone(),
                bounds: Vec::new(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let params = source
        .parameters
        .iter()
        .map(|parameter| {
            if parameter.optional || parameter.mutable || parameter.variadic {
                return None;
            }
            Some(Param {
                name: parameter.name.clone(),
                ty: public_type(parameter.value_type.as_ref()?)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let throws = match source.thrown_types.as_slice() {
        [] if !source.throws => None,
        [bound] if source.throws => Some(public_error(bound)?),
        _ => return None,
    };
    Some(CallableSignature {
        receiver,
        generics,
        params,
        result: public_result(source.return_type.as_ref()).ok()?,
        throws,
        is_async: source.is_async,
    })
}

fn public_error(bound: &ValueType) -> Option<Type> {
    if let ValueType::Object(error) = bound
        && error.namespace == "/core/errors"
        && error.name == "dependency-error"
    {
        Some(Type::Named(error.name.clone()))
    } else {
        public_type(bound)
    }
}

fn public_result(ty: Option<&ValueType>) -> Result<Option<Type>, ()> {
    match ty {
        None | Some(ValueType::Scalar(ScalarType::None)) => Ok(None),
        Some(ty) => public_type(ty).map(Some).ok_or(()),
    }
}

fn public_type(ty: &ValueType) -> Option<Type> {
    let named = |name: &str| Type::Named(name.to_owned());
    Some(match ty {
        ValueType::Scalar(scalar) => named(scalar.source_name()),
        ValueType::ProjectedGeneric(name) => named(name),
        ValueType::Object(identity) if identity.application.is_none() => {
            let name = format!(
                "{}/{}",
                identity.namespace.trim_end_matches('/'),
                identity.name,
            );
            if identity.type_arguments.is_empty() {
                Type::Named(name)
            } else {
                Type::Apply(
                    name,
                    identity
                        .type_arguments
                        .iter()
                        .map(public_type)
                        .collect::<Option<_>>()?,
                )
            }
        }
        ValueType::Reference(inner) => Type::Ref(Box::new(public_type(inner.value_type_ref())?)),
        ValueType::MutableReference(inner) => {
            Type::MutRef(Box::new(public_type(inner.value_type_ref())?))
        }
        ValueType::Optional(inner) => Type::Optional(Box::new(public_type(inner)?)),
        ValueType::List(inner) => Type::List(Box::new(public_type(inner.value_type_ref())?)),
        ValueType::Map(key, value) | ValueType::UnorderedMap(key, value) => Type::Apply(
            if matches!(ty, ValueType::Map(..)) {
                "map"
            } else {
                "unordered-map"
            }
            .to_owned(),
            vec![
                public_type(key.value_type_ref())?,
                public_type(value.value_type_ref())?,
            ],
        ),
        ValueType::Set(item) | ValueType::UnorderedSet(item) => Type::Apply(
            if matches!(ty, ValueType::Set(_)) {
                "set"
            } else {
                "unordered-set"
            }
            .to_owned(),
            vec![public_type(item.value_type_ref())?],
        ),
        ValueType::AsyncIterationStep(item) => Type::Apply(
            "async-iteration-step".to_owned(),
            vec![public_type(item.value_type_ref())?],
        ),
        ValueType::AsyncSinkOutcome => named("async-sink-outcome"),
        ValueType::Function(params, result, effects)
        | ValueType::AsyncFunction(params, result, _, effects) => public_callback(
            params,
            result.value_type_ref(),
            effects,
            matches!(ty, ValueType::AsyncFunction(..)),
        )?,
        _ => return None,
    })
}

fn public_callback(
    parameters: &[CallableParameterType],
    result: &ValueType,
    effects: &CallableEffects,
    is_async: bool,
) -> Option<Type> {
    let parameters = parameters
        .iter()
        .map(|parameter| {
            if parameter.is_variadic() {
                return None;
            }
            public_type(parameter.value_type_ref())
        })
        .collect::<Option<_>>()?;
    Some(Type::Callable(Box::new(CallableType {
        parameters,
        result: public_result(Some(result)).ok()?,
        throws: match effects.upper_bound.as_deref() {
            Some(bound) => Some(public_error(bound)?),
            None => None,
        },
        mode: match effects.modes.written {
            InvocationMode::Shared => CallableMode::Shared,
            InvocationMode::Mutable => CallableMode::Mutable,
            InvocationMode::Consuming => CallableMode::Once,
        },
        is_async,
    })))
}
