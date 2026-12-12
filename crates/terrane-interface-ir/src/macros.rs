use serde::{Deserialize, Serialize};

use crate::native::{BindingError, DeclarationId, ResolvedBuildId};
use terrane_ir_interop::public_bindings::ExpressionMacro;

/// How native expression operands are presented to an expansion. A Rust
/// matcher can restrict which operand forms are accepted in each position.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MacroOperand {
    Expression,
    Literal,
    SharedPlace,
    MutablePlace,
    NestedExpansion,
    ScopedProducer,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MacroEvaluation {
    /// The expansion owns arity, evaluation order, and evaluation count. The
    /// caller must not evaluate these expression tokens as eager arguments.
    NativeExpansion,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MacroResult {
    /// A caller supplies a destination; a scoped native graph can also select
    /// an intermediate result jointly, without making it a storable value.
    DestinationOrScoped,
}

/// An invocation-only macro surface, not a function or an overload set.
/// Whether particular tokens match and produce the selected result is a
/// use-site proof against the resolved native build.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MacroSignature {
    pub evaluation: MacroEvaluation,
    /// Available operand forms; this is not an arity or a list of input slots.
    pub operands: [MacroOperand; 6],
    pub result: MacroResult,
}

impl MacroSignature {
    #[must_use]
    pub const fn expression() -> Self {
        Self {
            evaluation: MacroEvaluation::NativeExpansion,
            operands: [
                MacroOperand::Expression,
                MacroOperand::Literal,
                MacroOperand::SharedPlace,
                MacroOperand::MutablePlace,
                MacroOperand::NestedExpansion,
                MacroOperand::ScopedProducer,
            ],
            result: MacroResult::DestinationOrScoped,
        }
    }
}

/// Macro identity and interface fingerprint; documentation never participates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicMacro {
    pub id: DeclarationId,
    pub signature: MacroSignature,
}

impl PublicMacro {
    pub fn new(
        namespace: impl Into<String>,
        name: impl Into<String>,
        signature: MacroSignature,
    ) -> Self {
        Self {
            id: DeclarationId::function(namespace, name),
            signature,
        }
    }

    /// # Errors
    /// Rejects missing or stale bindings and unsupported expansion plans.
    pub fn bind<'a>(
        &self,
        build: &ResolvedBuildId,
        binding: Option<&'a NativeMacroBinding>,
    ) -> Result<BoundMacro<'a>, BindingError> {
        let binding = binding.ok_or(BindingError::Missing)?;
        if binding.declaration.id != self.id {
            return Err(BindingError::DeclarationMismatch);
        }
        if binding.declaration.signature != self.signature {
            return Err(BindingError::SignatureMismatch);
        }
        if &binding.build != build {
            return Err(BindingError::BuildMismatch);
        }
        if self.signature != MacroSignature::expression() || binding.path.is_empty() {
            return Err(BindingError::Unsupported);
        }
        Ok(BoundMacro(binding))
    }
}

/// The resolved Rust expansion target and its token-preserving calling convention.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeMacroBinding {
    declaration: PublicMacro,
    build: ResolvedBuildId,
    path: String,
}

impl NativeMacroBinding {
    pub fn expression(
        namespace: impl Into<String>,
        name: impl Into<String>,
        build: ResolvedBuildId,
        path: impl Into<String>,
    ) -> Self {
        Self {
            declaration: PublicMacro::new(namespace, name, MacroSignature::expression()),
            build,
            path: path.into(),
        }
    }
}

/// A native macro binding validated against its public declaration and build.
#[derive(Debug, Copy, Clone)]
pub struct BoundMacro<'a>(&'a NativeMacroBinding);

impl<'a> BoundMacro<'a> {
    #[must_use]
    pub fn path(self) -> &'a str {
        &self.0.path
    }

    #[must_use]
    pub fn admits(self, operand: MacroOperand) -> bool {
        self.0.declaration.signature.operands.contains(&operand)
    }

    /// Splice the operands into the macro, without evaluating them first.
    #[must_use]
    pub fn invoke<'tokens>(
        &'tokens self,
        operands: &'tokens [String],
    ) -> impl std::fmt::Display + 'tokens {
        ExpressionMacro.invoke(self.path(), operands)
    }
}
