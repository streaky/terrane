pub use crate::invocation::InvocationMode;
// Compiler-owned semantic data and the ordered package analysis pipeline.
mod analysis;
mod annotations;
mod enums;
mod finite_source_types;
mod generic_recursion;
mod generics;
mod initialization;
mod matching;
mod model;
pub(crate) mod parallel;
mod projected_demand;
mod written_types;

// Namespace, import, bootstrap-surface, and lexical name resolution.
mod bootstrap;
mod namespaces;
mod scope_flow;
mod scope_validation;
mod scoped_regions;
mod scopes;
mod task_groups;

pub(crate) use ownership::argument_for_parameter;
pub(crate) use scope_flow::constant_boolean;
pub(crate) use scoped_regions::{
    HelperLoanInput, ReachingViewReads, class_has_concrete_field_loans, has_explicit_loans,
    has_invariant_loans, retains_shared_loan,
};
// Type contracts and expression-family inference.
mod calls;
mod capabilities;
mod collections;
mod contracts;
mod descriptors;
mod display;
pub(crate) mod documents;
mod expressions;
pub(crate) mod interpolatable;
mod interpolation;
mod logging;
mod macros;
pub(crate) mod modifiers;
mod pipeline_syntax;
pub(crate) mod pipelines;
pub(crate) use macros::NestedMacroInputs;
mod member_inference;
pub(crate) use member_inference::{byte_range_predicate_type, platform_result_member_type};
mod native_cache;
mod native_constructors;
pub(crate) mod native_declarations;
mod numeric;
mod throw_construction;
mod types;
pub(crate) use types::ungrouped_expression;

// Object, ownership, binding-lifetime, and diagnostic validation.
mod bindings;
mod diagnostics;
mod field_moves;
mod mutation;
mod objects;
pub(crate) use objects::collection_uses_unique_storage;
mod ownership;
pub(crate) use ownership::implicit_transfers::{
    DestinationRead, borrowed_text_parameter, clone_preserved_name, clones_shared_handle,
    destination_read_transfers, object_requires_separation, ownership_read, reusable_capture_read,
};
mod receiver_bounds;
mod reference_validation;
mod selection;
mod shared_reentry;
mod shared_storage;
mod source_associated;
pub(crate) mod source_call_interface;
mod statement_owners;
mod static_slots;
pub(crate) use namespaces::{method_contract_with_safety, namespace_capabilities};
pub(crate) use static_slots::{StaticAccess, StaticLayout, StaticSlotId};

#[cfg(test)]
mod tests;

// This prelude preserves the monolith's shared private namespace during the mechanical split.
// New cross-module dependencies should use explicit imports; narrow these globs as modules change.
mod prelude {
    pub(super) use super::generics::{bind_generic_type, substitute_value_type};
    pub(super) use std::collections::{BTreeMap, BTreeSet};

    pub(super) use num_bigint::BigInt;
    pub(super) use num_traits::{FromPrimitive, ToPrimitive};

    pub(super) use crate::syntax::{SyntaxKind, SyntaxNode, SyntaxTree};
    pub(super) use crate::{
        Diagnostic, InvocationMode, Package, ScalarType, SourceFile, Span, TypeCategory, lexer,
        parser,
    };

    pub(super) use super::analysis::*;
    pub(super) use super::bindings::*;
    pub(super) use super::bootstrap::*;
    pub(super) use super::calls::*;
    pub(super) use super::collections::*;
    pub(super) use super::contracts::*;
    pub(super) use super::descriptors::*;
    pub(super) use super::diagnostics::*;
    pub(super) use super::documents::*;
    pub(super) use super::expressions::*;
    pub(super) use super::logging::*;
    pub(super) use super::member_inference::*;
    pub(super) use super::model::*;
    pub(super) use super::namespaces::*;
    pub(super) use super::numeric::*;
    pub(super) use super::objects::*;
    pub(super) use super::ownership::*;
    pub(super) use super::scope_flow::*;
    pub(super) use super::scope_validation::*;
    pub(super) use super::scopes::*;
    pub(super) use super::selection::*;
    pub(super) use super::types::*;
}

pub(crate) use analysis::{
    AnalysisRecovery, ProjectionReport, analyze_declarations,
    analyze_declarations_observing_projection, analyze_observing_projection, analyze_with_recovery,
    recover_source_bindings,
};
pub use analysis::{analyze, dependency_projection_demands};
pub(crate) use bindings::{
    BindingStorage, ReadReuse, binding_read_value_is_reused, binding_reads_confined,
    binding_requires_mutable_storage, binding_storage_is_replaced, binding_storage_is_written_in,
    binding_store_value_is_read, binding_stores_are_independent, binding_uses_confined,
    callback_contract, descriptor_binding_is_materialized, projected_function_for_call,
};
pub(crate) use bootstrap::BUILTIN_ERROR_NAMES;
pub(crate) use calls::selected_callable_contract;
pub(crate) use capabilities::{
    protocol_transfer_capabilities, rust_value_is_copy, walk_value_type,
};
pub(crate) use collections::{collection_member_call, empty_collection_identity};
pub(crate) use collections::{field_base, implicitly_borrows_iteration, simple_read};
pub(crate) use contracts::{
    adaptive_integer_may_fail, descriptor_expression_category, descriptor_expression_type,
    direct_callable_contract, operation_may_fail_before_commit, task_completion_may_fail,
    task_transfer_source,
};
pub(crate) use descriptors::{
    descriptor_conforms_to, descriptor_contract_by_identity, materialized_descriptor,
};
pub(crate) use diagnostics::{member_invocation_mode_at, warnings};
pub(crate) use display::display_method;
pub(crate) use enums::{
    CheckedEnumArm, CheckedEnumConstruction, CheckedEnumTarget, EnumOperandConversion,
};
pub(crate) use field_moves::field_access_transfers;
pub(crate) use generics::{bind_generic_type, explicit_callable_arguments, substitute_value_type};
pub(crate) use member_inference::{object_member_type, string_call_selection};
pub use model::{
    AnnotationTarget, ArithmeticFamily, BOOTSTRAP_VERSION, BoundMethod, CallableEffects,
    CallableModes, CallableParameterType, CompileTimeValue, DeclarationInterface, DeclarationKind,
    DeclarationMetadata, DescriptorContract, ElementType, EvaluationKind, EvaluationStep,
    FlowAvailability, FunctionContract, FunctionContracts, GenericParameterContract, MemberFamily,
    MetadataSpan, Namespace, NativeProbeTelemetry, ObjectField, ObjectIdentity, ObjectKind,
    ParameterContract, ResolvedAnnotation, SelectionOperationKind, SemanticFailure,
    SemanticPackage, SemanticSelection, SemanticSelectionCase, SemanticUnit, Symbol, SymbolKind,
    TaskTransferability, TextUnit, TypedBinding, ValueType, Visibility,
};
pub(crate) use model::{
    BuiltinDescriptor, CanonicalDefault, CheckedNativeCall, CoercionPolicy, ContextualConstant,
    FloatMemberArgument, FloatMemberOperation, ProjectedCallSpecialization, SourceEnumContract,
    StringFamily, canonical_default, float_member_contract, value_type_contains_nonclone_foreign,
};
pub(crate) use mutation::{ClosureWrites, binding_span_is_mutated, binding_span_is_mutated_in};
pub(crate) use namespaces::class_designator_identity;
pub(crate) use numeric::{bound_method, contextual_constant, promoted_integer_type};
pub(crate) use objects::application_is_resource_owning;
pub(crate) use objects::projected_type_is_cloneable;
pub(crate) use objects::{
    EffectiveObjectField, bind_projected_requirement, canonicalize_native_value_type,
    close_written_native_nominal, closed_projected_value_type, destination_projected_type,
    effective_object_fields, effective_object_interfaces, effective_object_methods,
    native_alias_storage_type, projected_stored_field_type, self_construction_designator,
};
pub(crate) use objects::{value_type_is_cloneable, value_type_is_cloneable_assuming_parameters};
pub(crate) use scope_validation::statement_may_continue;
pub(crate) use selection::await_expression as select_await_expression;
pub(crate) use types::reference_target_types_equal;
pub(crate) use types::{is_numeric, narrowed_optional_type, narrowed_value_type};
