//! Direction-specific operations for an already selected native projection.
//! Nested ABI shapes are borrowed from the producer's type inventory; checking
//! chooses caller storage, lifetimes and concrete substitutions separately.

use serde::{Deserialize, Serialize};

/// Conversion of a Terrane operand to its native representation.
pub enum InputConversion<'a, Abi, Carrier> {
    Pass,
    CheckedInteger(&'a str),
    UnicodeScalar,
    OwnedInterface(Carrier),
    Callback {
        signature: &'a Abi,
        carrier: Option<Carrier>,
    },
    Optional(&'a Abi),
    Sequence {
        destination: &'a str,
        item: &'a Abi,
        vector: bool,
    },
    Set {
        destination: &'a str,
        item: &'a Abi,
    },
    Map {
        destination: &'a str,
        key: &'a Abi,
        value: &'a Abi,
    },
    Tuple(&'a [Abi]),
}

impl<Abi, Carrier: Copy> Copy for InputConversion<'_, Abi, Carrier> {}

impl<Abi, Carrier: Copy> Clone for InputConversion<'_, Abi, Carrier> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Conversion of a native completion value to its Terrane representation.
pub enum OutputConversion<'a, Abi> {
    Pass,
    WidenI64,
    WidenSigned,
    WidenUnsigned,
    CopyBorrowedLeaf,
    UnicodeText,
    Optional(&'a Abi),
    Sequence(&'a Abi),
    Set {
        item: &'a Abi,
        ordered: bool,
    },
    Map {
        key: &'a Abi,
        value: &'a Abi,
        ordered: bool,
    },
    Tuple(&'a [Abi]),
    IterationStep(&'a Abi),
    SinkOutcome,
}

impl<Abi> Copy for OutputConversion<'_, Abi> {}

impl<Abi> Clone for OutputConversion<'_, Abi> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Storage required by a native operand, independent of its conversion.
/// Snapshot versus live loan still depends on the actual source expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum OperandStorage {
    SourceValue,
    NativeValue,
    MutableLoan,
    SharedLoan,
    SharedStorage {
        string_slice: bool,
        native_owner: bool,
    },
    ForwardReference,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NativeExecution {
    #[default]
    Immediate,
    Future,
    IntoFuture {
        deferred: bool,
    },
}

/// Placement of the native failure channel and its nameable error, if any.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NativeFailure<Error> {
    #[default]
    Infallible,
    Result(Error),
    OptionalResult(Error),
}

impl<'a> NativeFailure<Option<&'a str>> {
    #[must_use]
    pub const fn error_type(self) -> Option<&'a str> {
        match self {
            Self::Infallible => None,
            Self::Result(error) | Self::OptionalResult(error) => error,
        }
    }
}
