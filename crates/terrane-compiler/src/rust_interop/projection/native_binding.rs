//! Compiler-native operations for an already selected projection. Direction matters:
//! an adaptive integer narrows on input and widens on output, and borrowing a
//! source value is distinct from adapting the representation of its pointee.
use terrane_interface_ir::native::operations::{self, NativeFailure};
pub(crate) use terrane_interface_ir::native::operations::{NativeExecution, OperandStorage};

use super::{ProjectedField, ProjectedFunction, ProjectedParameter, ProjectedType};

pub(crate) type InputConversion<'a> =
    operations::InputConversion<'a, ProjectedType, super::OwningCarrier>;
pub(crate) type OutputConversion<'a> = operations::OutputConversion<'a, ProjectedType>;
impl ProjectedType {
    pub(crate) fn native_input(&self) -> InputConversion<'_> {
        match self {
            Self::Int => InputConversion::CheckedInteger("i64"),
            Self::RustInt(integer) => InputConversion::CheckedInteger(integer),
            Self::Char => InputConversion::UnicodeScalar,
            Self::OwnedInterface { carrier, .. } => InputConversion::OwnedInterface(*carrier),
            Self::Callback { carrier, .. } => InputConversion::Callback {
                signature: self,
                carrier: *carrier,
            },
            Self::Optional(inner) if !inner.has_identity_representation() => {
                InputConversion::Optional(inner)
            }
            Self::Sequence { rust_path, item } => InputConversion::Sequence {
                destination: rust_path,
                item,
                vector: is_native_vector(rust_path),
            },
            Self::Set {
                rust_path, item, ..
            } => InputConversion::Set {
                destination: rust_path,
                item,
            },
            Self::Mapping {
                rust_path,
                key,
                value,
                ..
            } => InputConversion::Map {
                destination: rust_path,
                key,
                value,
            },
            Self::Tuple(items) => InputConversion::Tuple(items),
            _ => InputConversion::Pass,
        }
    }

    /// A list can lend its vector only when no element conversion is needed,
    /// including on a write or a failing call.
    pub(crate) fn compatible_vector_item(&self) -> Option<&Self> {
        match self.native_input() {
            InputConversion::Sequence {
                item, vector: true, ..
            } if item.has_identity_representation() => Some(item),
            _ => None,
        }
    }

    pub(crate) fn native_output(&self) -> OutputConversion<'_> {
        match self {
            Self::Int => OutputConversion::WidenI64,
            Self::RustInt(integer) if integer.starts_with('u') => OutputConversion::WidenUnsigned,
            Self::RustInt(_) => OutputConversion::WidenSigned,
            Self::BorrowedString | Self::BorrowedBytes => OutputConversion::CopyBorrowedLeaf,
            Self::Char => OutputConversion::UnicodeText,
            Self::Optional(inner) if !inner.has_identity_representation() => {
                OutputConversion::Optional(inner)
            }
            Self::Sequence { item, .. } => OutputConversion::Sequence(item),
            Self::Set { item, ordered, .. } => OutputConversion::Set {
                item,
                ordered: *ordered,
            },
            Self::Mapping {
                key,
                value,
                ordered,
                ..
            } => OutputConversion::Map {
                key,
                value,
                ordered: *ordered,
            },
            Self::Tuple(items) => OutputConversion::Tuple(items),
            Self::AsyncIterationStep(item) => OutputConversion::IterationStep(item),
            Self::AsyncSinkOutcome => OutputConversion::SinkOutcome,
            _ => OutputConversion::Pass,
        }
    }
}

fn is_native_vector(path: &str) -> bool {
    path.starts_with("alloc::vec::Vec<") || path.starts_with("std::vec::Vec<")
}

impl ProjectedParameter {
    pub(crate) fn native_operand_storage(&self, borrowed_abi: bool) -> OperandStorage {
        if borrowed_abi && self.preserves_borrowed_storage() && !self.mutable_borrow {
            OperandStorage::SharedStorage {
                string_slice: self.borrowed_str && matches!(self.ty, ProjectedType::String),
                native_owner: matches!(self.ty, ProjectedType::Foreign { .. }),
            }
        } else if self.mutable_borrow {
            OperandStorage::MutableLoan
        } else if self.generic_parameter.is_some()
            || self.borrowed && matches!(self.ty, ProjectedType::Foreign { .. })
            || matches!(
                self.ty,
                ProjectedType::OwnedInterface { .. } | ProjectedType::Reference { .. }
            )
        {
            if self.borrows_argument() {
                if matches!(self.ty, ProjectedType::String | ProjectedType::Bytes) {
                    OperandStorage::ForwardReference
                } else {
                    OperandStorage::SharedLoan
                }
            } else {
                OperandStorage::NativeValue
            }
        } else {
            OperandStorage::SourceValue
        }
    }

    pub(crate) fn borrows_sequence(&self) -> bool {
        self.borrowed
            && (matches!(self.ty, ProjectedType::Bytes)
                || self.ty.compatible_vector_item().is_some())
    }

    pub(crate) fn preserves_borrowed_storage(&self) -> bool {
        self.borrows_sequence()
            || self.borrowed
                && matches!(
                    self.ty,
                    ProjectedType::String | ProjectedType::Foreign { .. }
                )
    }
}

pub(crate) fn native_failure<T>(
    error: Option<T>,
    optional_depth: usize,
) -> NativeFailure<Option<T>> {
    if optional_depth == 1 {
        NativeFailure::OptionalResult(error)
    } else if error.is_some() {
        NativeFailure::Result(error)
    } else {
        NativeFailure::Infallible
    }
}

impl ProjectedFunction {
    pub(crate) const fn native_execution(&self) -> NativeExecution {
        if self.into_future {
            NativeExecution::IntoFuture {
                deferred: self.is_async,
            }
        } else if self.is_async {
            NativeExecution::Future
        } else {
            NativeExecution::Immediate
        }
    }
}

/// Bind the native field slot and its input conversion together. The caller
/// still chooses the concrete record application and orders source expressions.
pub(crate) struct FieldInput<'a> {
    pub(crate) source_name: &'a str,
    pub(crate) rust_name: &'a str,
    pub(crate) ty: &'a ProjectedType,
}

impl ProjectedField {
    pub(crate) fn native_field_input(&self) -> FieldInput<'_> {
        FieldInput {
            source_name: &self.name,
            rust_name: &self.rust_name,
            ty: &self.ty,
        }
    }
}
