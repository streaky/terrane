//! Public callable shapes that can be represented without erasing a projected
//! ABI fact into generated source text. The native half retains the complete
//! operation, including generic obligations that are instantiated at use sites.
use sha2::{Digest, Sha256};
use terrane_interface_ir::{
    CallableMode, CallableType, Generic, Param, Receiver as PublicReceiver, Type,
    native::CallableSignature,
};

use crate::semantics::{FunctionContract, ValueType};

use super::{ProjectedFunction, ProjectedType, Receiver};

/// Fingerprint the existing checker declaration, excluding its synthetic spans.
/// This is used only where the portable signature cannot carry the same shape.
pub(super) fn compiler_fingerprint(contract: &FunctionContract) -> String {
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
    ))
    .expect("typed native declarations serialize");
    format!("{:x}", Sha256::digest(bytes))
}

pub(super) fn slot_fingerprint(operation: &ProjectedFunction) -> String {
    let encoded = serde_json::to_vec(operation).expect("projected operation serializes");
    format!("{:x}", Sha256::digest(encoded))
}

/// Preserve visible native error identity independently of local import aliases.
/// The core fallback retains its existing portable spelling.
pub(super) fn typed_error(contract: &FunctionContract) -> Option<String> {
    let [ValueType::Object(error)] = contract.thrown_types.as_slice() else {
        return None;
    };
    (error.namespace != "/core/errors" || error.name != "dependency-error")
        .then(|| format!("{}/{}", error.namespace, error.name))
}

pub(super) fn signature(
    operation: &ProjectedFunction,
    associated: bool,
    typed_error: Option<&str>,
) -> Option<CallableSignature> {
    let receiver = match operation.receiver {
        Some(Receiver::Borrow) => PublicReceiver::Shared,
        Some(Receiver::MutableBorrow) => PublicReceiver::Mutable,
        Some(Receiver::Move | Receiver::BoxedMove | Receiver::DerefMove(_)) => {
            PublicReceiver::Consuming
        }
        None if associated => PublicReceiver::Static,
        None => PublicReceiver::Free,
    };
    let generics = operation
        .generic_parameters
        .iter()
        .map(|parameter| {
            // Do not erase a public bound or a visible default from the pairing.
            (parameter.rust_bounds.is_empty() && parameter.default.is_none()).then(|| Generic {
                name: parameter.name.clone(),
                bounds: Vec::new(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let params = operation
        .parameters
        .iter()
        .map(|parameter| {
            let ty = public_type(&parameter.ty)?;
            let ty = if parameter.mutable_borrow {
                Type::MutRef(Box::new(ty))
            } else if parameter.borrowed {
                Type::Ref(Box::new(ty))
            } else {
                ty
            };
            Some(Param {
                name: parameter.name.clone(),
                ty,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(CallableSignature {
        receiver,
        generics,
        params,
        result: public_result(&operation.result).ok()?,
        throws: operation
            .error
            .as_ref()
            .map(|_| Type::Named(typed_error.unwrap_or("dependency-error").to_owned())),
        is_async: operation.is_async,
    })
}

fn public_result(ty: &ProjectedType) -> Result<Option<Type>, ()> {
    if matches!(ty, ProjectedType::None) {
        Ok(None)
    } else {
        public_type(ty).map(Some).ok_or(())
    }
}

fn public_type(ty: &ProjectedType) -> Option<Type> {
    let named = |name: &str| Type::Named(name.to_owned());
    Some(match ty {
        ProjectedType::None => named("none"),
        ProjectedType::Bool => named("bool"),
        ProjectedType::Int | ProjectedType::RustInt(_) => named("int"),
        ProjectedType::FixedInt(integer) => named(
            terrane_ir_interop::scalar::Primitive::classify(integer)?.fixed_integer_spelling()?,
        ),
        ProjectedType::Float => named("float64"),
        ProjectedType::Float32 => named("float32"),
        // Direct native loans of string or bytes materialize as source values;
        // the selected ABI still retains the live lender when a raw loan escapes.
        ProjectedType::Char | ProjectedType::String | ProjectedType::BorrowedString => {
            named("string")
        }
        ProjectedType::Bytes | ProjectedType::BorrowedBytes => named("bytes"),
        ProjectedType::Generic(name)
        | ProjectedType::OwnedInterface {
            name,
            associated_type: None,
            ..
        } => named(name),
        ProjectedType::Foreign {
            name, arguments, ..
        } => {
            if arguments.is_empty() {
                named(name)
            } else {
                Type::Apply(
                    name.clone(),
                    arguments.iter().map(public_type).collect::<Option<_>>()?,
                )
            }
        }
        ProjectedType::Associated(associated)
            if associated.owner_arguments.is_empty()
                && associated.owner_type.is_none()
                && associated.trait_arguments.is_empty()
                && !associated.owner.contains("::") =>
        {
            Type::Associated(
                Box::new(named(&associated.owner)),
                associated.member.clone(),
            )
        }
        ProjectedType::Reference { inner, mutable, .. } => {
            let inner = Box::new(public_type(inner)?);
            if *mutable {
                Type::MutRef(inner)
            } else {
                Type::Ref(inner)
            }
        }
        ProjectedType::Optional(inner) => Type::Optional(Box::new(public_type(inner)?)),
        ProjectedType::Sequence { item, .. } => Type::List(Box::new(public_type(item)?)),
        ProjectedType::Mapping {
            key,
            value,
            ordered,
            ..
        } => Type::Apply(
            if *ordered { "map" } else { "unordered-map" }.to_owned(),
            vec![public_type(key)?, public_type(value)?],
        ),
        ProjectedType::Set { item, ordered, .. } => Type::Apply(
            if *ordered { "set" } else { "unordered-set" }.to_owned(),
            vec![public_type(item)?],
        ),
        ProjectedType::Tuple(items) => Type::Apply(
            "tuple".to_owned(),
            items.iter().map(public_type).collect::<Option<_>>()?,
        ),
        ProjectedType::AsyncIterationStep(item) => {
            Type::Apply("async-iteration-step".to_owned(), vec![public_type(item)?])
        }
        ProjectedType::AsyncSinkOutcome => named("async-sink-outcome"),
        ProjectedType::Callback {
            parameters,
            parameter_borrows,
            parameter_rust_types,
            result,
            invocation_mode,
            is_async,
            parameters_destination_selected: false,
            ..
        } => public_callback(
            parameters,
            parameter_borrows,
            parameter_rust_types,
            result,
            *invocation_mode,
            *is_async,
        )?,
        _ => return None,
    })
}

fn public_callback(
    parameters: &[ProjectedType],
    parameter_borrows: &[bool],
    parameter_rust_types: &[String],
    result: &ProjectedType,
    invocation_mode: crate::InvocationMode,
    is_async: bool,
) -> Option<Type> {
    let parameters = parameters
        .iter()
        .enumerate()
        .map(|(index, parameter)| {
            let parameter = public_type(parameter)?;
            if parameter_borrows.get(index) != Some(&true)
                || matches!(parameter, Type::Ref(_) | Type::MutRef(_))
            {
                return Some(parameter);
            }
            let mutable = parameter_rust_types.get(index).is_some_and(|rust| {
                matches!(
                    syn::parse_str::<syn::Type>(rust),
                    Ok(syn::Type::Reference(reference)) if reference.mutability.is_some()
                )
            });
            let inner = Box::new(parameter);
            Some(if mutable {
                Type::MutRef(inner)
            } else {
                Type::Ref(inner)
            })
        })
        .collect::<Option<_>>()?;
    Some(Type::Callable(Box::new(CallableType {
        parameters,
        result: public_result(result).ok()?,
        throws: None,
        mode: match invocation_mode {
            crate::InvocationMode::Shared => CallableMode::Shared,
            crate::InvocationMode::Mutable => CallableMode::Mutable,
            crate::InvocationMode::Consuming => CallableMode::Once,
        },
        is_async,
    })))
}
