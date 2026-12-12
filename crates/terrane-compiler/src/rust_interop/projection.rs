//! Shared projection metadata and public query APIs.
//!
//! Extend the owning module rather than adding admission or resolution policy here.
//! Implementation modules live under `projection/`:
//! - `aliases.rs`: same-owner callable aliases and Rust-path aliases.
//! - `artifacts.rs`: cached and remote projection artifact handling.
//! - `borrowed_graph.rs`: borrowed-operation owners and optional boundary conversions.
//! - `cache_identity.rs`: projection identity, effective target, and cache paths.
//! - `callable.rs`: generic callable selection, bound matching, and blanket trait recipes.
//! - `cargo_workspace.rs`: Cargo workspace execution and dependency lock metadata.
//! - `data.rs`: fields, constants, and projected-item normalization.
//! - `dependency_owners.rs`: dependency reachability, owner binding, and Rust-root rewrites.
//! - `enum_payload.rs`: enum payload projection and boundary conversion.
//! - `foreign_impls.rs`: implementation discovery and probes across dependency crates.
//! - `functions.rs`: complete function-signature admission.
//! - `history.rs`: generated projection-cache provenance and replay history.
//! - `interfaces.rs`: projected interfaces, associated types, and trait operations.
//! - `items.rs`: Rustdoc item admission and nominal generic parameters.
//! - `macros.rs`: macro-generated public reexports.
//! - `methods.rs`: impl methods, chain owners, and output aliases.
//! - `namespace_overlays.rs`: Cargo metadata namespace overlays.
//! - `partial.rs`: unavailable-item partial contracts.
//! - `reexports.rs`: supplemental Rustdoc discovery for reexports.
//! - `resolution.rs`: the resolution transaction and impl-witness/bound admission policy.
//! - `rustdoc_support.rs`: Rustdoc path resolution, type inspection, and boundary capabilities.
//! - `source_rendering.rs`: Terrane declaration rendering and import closure.
//! - `type_rendering.rs`: Rust type spelling and instantiated nominal names.
//! - `associated_types.rs`: canonical associated-result normalization and equality obligations.
//! - `types.rs`: value-type admission.
//!
//! Shared public-metadata fixtures for owner-local tests live in test-only `test_support.rs`.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::Command;

use quote::ToTokens as _;
use rustdoc_types::{
    Crate as RustdocCrate, Function, GenericArg, GenericArgs, GenericBound, GenericParamDef,
    GenericParamDefKind, Generics, Id, Item, ItemEnum, ItemSummary, Path as RustdocPath, Struct,
    Type, Visibility,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use terrane_interface_ir::native::ResolvedBuildId;
use terrane_interface_ir::native::requirements::{
    CallableCandidate, IntoFutureCandidate, NativeType,
};

use crate::{InvocationMode, RustDependency};

mod aliases;
mod artifacts;
mod associated_types;
mod binding_signature;
mod borrowed_graph;
mod cache_identity;
mod call_bindings;
mod callable;
mod callback_inputs;
mod cargo_workspace;
pub(crate) mod checked_calls;
pub(crate) mod conversions;
pub(crate) mod core_native;
mod data;
mod dependency_owners;
mod enum_payload;
mod foreign_impls;
mod functions;
mod future_probes;
mod history;
mod interface_inventory;
mod interfaces;
pub use interface_inventory::{NativeInterfaceInventory, NativeInterfaceItem};
#[cfg(test)]
#[path = "projection/interfaces_tests.rs"]
mod interfaces_tests;
mod items;
mod macros;
mod methods;
mod namespace_overlays;
pub(crate) mod native_binding;
pub(crate) mod native_nominals;
mod output_aliases;
mod owning_callbacks;
mod package_identities;
mod partial;
mod reexports;
mod resolution;
mod resolution_batch;
mod rustdoc_support;
mod scoped_await;
mod source_rendering;
#[cfg(test)]
mod test_support;
mod type_rendering;
mod types;
#[cfg(test)]
pub(crate) mod work;

pub use super::generated_projection::{GeneratedProjectionUnit, generated_projection_units};
pub use crate::RUSTDOC_TOOLCHAIN;
pub(crate) use call_bindings::{BoundOperation, bound_operation};
pub use resolution::resolve;
pub(crate) use resolution::resolve_observing;
pub(crate) use resolution_batch::ProjectionBatch;
pub(crate) use scoped_await::ProjectedScopedAwait;

use artifacts::{
    ProjectionCacheIdentity, PublishedProjection, fetch_remote_projection, projection_content_hash,
    remove_legacy_projection_cache, write_cache_atomically, write_if_changed,
};
use cache_identity::{
    binding_build_identity, native_input_identity, projection_cache_identity, proof_graph_identity,
};
use callable::{
    GenericMonomorphisations, generic_bounds, generic_monomorphisations,
    project_callable_adapter_bounds, render_generic_bound, render_generic_bounds,
    resolved_path_type_arguments, rust_bound_roots, rust_lifetimes,
};
#[path = "projection/deref.rs"]
mod deref;
#[path = "projection/descriptor_owners.rs"]
mod descriptor_owners;

use cargo_workspace::{
    CargoExecution, CargoToolchain, containment, persist_dependency_lock,
    resolved_dependency_metadata, run_cargo, seed_dependency_lock, write_workspace,
    write_workspace_with_bound_dependencies,
};
use data::{
    SourceConstantCache, default_generic_instantiation, extern_rust_path,
    normalize_projected_items, project_rust_constant_expression, project_struct_fields,
    source_constant_expression,
};
use dependency_owners::{
    canonicalize_projected_type_names, decline_unnameable_bound_owners,
    decline_unrepresentable_error_types, enforce_transitive_reachability,
    projected_bound_dependencies, recursive_owner_dependencies,
    resolve_cross_dependency_boundary_conversions, rewrite_projected_function_root,
    rewrite_projected_owner_root, rewrite_projected_rust_root, rewrite_rust_bound_root,
};
use enum_payload::{project_enum_payload, project_multi_enum_payload};
#[cfg(test)]
use functions::project_function;
use functions::{project_function_with_generics, promote_async_endpoint_methods};
use interfaces::{
    ProjectedTraitOperation, merge_projected_trait_operations, owner_trait_namespace,
    project_external_provided_trait_methods, projected_interface_impl_question,
    trait_fallback_namespace, trait_operation_docs,
};
use items::{project_rustdoc, projected_nominal_generic_parameters};
use methods::{
    alias_type_substitutions, expand_output_alias, project_chain_owner, project_methods,
    resolved_nominal_id,
};
pub(crate) use methods::{
    bound_lifetime_occurrences, instantiate_receiver_lifetimes,
    instantiate_receiver_result_lifetimes, lifetime_occurrences, source_storage_rust_type,
};
use namespace_overlays::{apply_namespace_overlays, namespace_overlays_from_metadata};
use partial::{partial_projection, partial_projection_references};
use reexports::{
    ReexportRustdoc, external_reexport_rustdocs, prefer_alias, provider_fragment_public_paths,
};
use rustdoc_support::{
    descriptive_rust_identity, implementation_trait_path, implements_trait,
    project_boundary_capabilities, receiver_kind, resolved_path_name,
};
#[cfg(test)]
use source_rendering::collect_source_foreign;
pub(crate) use source_rendering::{
    BindingNominals, ProjectedNamespace, binding_namespace, binding_nominal_namespace,
    projected_member_is_demanded,
};
use source_rendering::{
    append_required_nominal_units, collect_foreign_function, foreign_aliases,
    inventory_member_syntax_gap, projected_item_for_foreign, projected_item_functions,
    propagate_partial_contract_requirements, render_demand_sites, render_foreign_declaration,
    render_required_projected_declarations, render_unavailable_projection, unavailable_member_map,
    write_inventory_comment,
};
pub(crate) use type_rendering::instantiate_projected_container;
use type_rendering::{
    canonicalize_rust_path, instantiated_nominal_name, instantiated_type_name, nominal_generics,
    render_resolved_path, render_rust_type,
};
use types::{
    immediate_generic_input, project_associated_binding, project_borrowed_graph_type,
    project_dyn_interface, project_invocation_scoped_type, project_type,
    projectable_interface_bound,
};

const PROJECTION_SCHEMA: &str = "414";
pub type ProjectedMemberDemands = BTreeMap<(String, String), BTreeSet<String>>;
pub type ProjectionDemandSites = BTreeMap<(String, String, Option<String>), BTreeSet<String>>;
pub(crate) type ProjectedInstanceMembers = BTreeMap<String, BTreeMap<String, BTreeSet<String>>>;
pub const GENERATED_PROJECTION_FILE: &str = ".trn/terrane-projection.generated.trn";

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Projection {
    pub cache_identity: String,
    pub(crate) native_build_identity: ResolvedBuildId,
    /// Final native inputs captured under the resolution lock, not projection artifact data.
    #[serde(skip)]
    pub(crate) dependency_snapshot:
        Option<std::sync::Arc<crate::native_snapshot::DependencySnapshot>>,
    #[serde(default, skip_serializing_if = "checked_calls::Handoff::is_empty")]
    pub(crate) checked_calls: checked_calls::Handoff,
    #[serde(default, skip_serializing_if = "NativeInterfaceInventory::is_empty")]
    pub(crate) interface_inventory: NativeInterfaceInventory,
    #[serde(default)]
    pub content_hash: String,
    pub dependencies: Vec<ProjectedDependency>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub native_owner_aliases: BTreeMap<String, String>,
    pub containment: Containment,
    #[serde(default)]
    pub bound_dependencies: Vec<ProjectedBoundDependency>,
    #[serde(default)]
    pub source: ProjectionSource,
    #[serde(default)]
    pub probes: Vec<crate::rust_interop::ProbeEvidence>,
    #[serde(default)]
    pub probe_wall_time_ms: u128,
    #[serde(default)]
    pub resolution: ProjectionResolution,
    #[serde(default)]
    pub removed: Vec<RemovedItem>,
}

impl Projection {
    /// The resolved native build of this artifact, independent of projection demand and schema.
    #[must_use]
    pub fn native_build_identity(&self) -> &str {
        self.resolved_build_id().as_str()
    }

    pub(crate) fn resolved_build_id(&self) -> &ResolvedBuildId {
        &self.native_build_identity
    }

    pub(crate) fn native_artifact_identity(&self) -> &str {
        self.dependency_snapshot.as_deref().map_or_else(
            || self.native_build_identity(),
            |snapshot| snapshot.build_identity.as_str(),
        )
    }

    pub(crate) fn bind_macro(
        &self,
        item: &ProjectedItem,
    ) -> Result<terrane_interface_ir::BoundMacro<'_>, terrane_interface_ir::native::BindingError>
    {
        let ProjectedKind::Macro(signature) = item.kind else {
            return Err(terrane_interface_ir::native::BindingError::DeclarationMismatch);
        };
        self.checked_calls.bind_macro(
            self.resolved_build_id(),
            &item.namespace,
            &item.name,
            signature,
        )
    }

    pub(crate) fn native_proof_identity(&self) -> String {
        // The runtime can add Cargo edges after projection. Those edges and
        // the probe toolchain affect caller proof, not the stored declaration.
        proof_graph_identity(
            self.native_artifact_identity(),
            self.containment,
            &self.bound_dependencies,
        )
    }

    #[must_use]
    pub(crate) fn dependency_for_namespace(&self, namespace: &str) -> Option<&ProjectedDependency> {
        let remainder = namespace.strip_prefix("/deps/")?;
        let alias = remainder.split('/').next()?;
        self.dependencies
            .iter()
            .find(|dependency| dependency.name == alias)
    }

    pub(crate) fn package_for_rust_crate(&self, rust_crate: &str) -> Option<&str> {
        let matches_alias = |alias: &str| {
            alias
                .bytes()
                .map(|byte| if byte == b'-' { b'_' } else { byte })
                .eq(rust_crate.bytes())
        };
        self.dependencies
            .iter()
            .find(|dependency| matches_alias(&dependency.name))
            .map(|dependency| dependency.package.as_str())
            .or_else(|| {
                self.bound_dependencies
                    .iter()
                    .find(|dependency| matches_alias(&dependency.name))
                    .map(|dependency| dependency.package.as_str())
            })
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedNativeAlias {
    pub native_type: ProjectedType,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_parameters: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_defaults: Vec<Option<ProjectedType>>,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedBoundDependency {
    pub name: String,
    pub package: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<String>,
}

pub use terrane_rust_analysis::Containment;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum ProjectionSource {
    Remote,
    #[default]
    Local,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum ResolutionOutcome {
    NoDependencies,
    ExactCache,
    PublishedArtifact,
    #[default]
    LocalRustdoc,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ResolutionSource {
    ExactCache,
    BundledArtifact,
    PublishedArtifact,
    LocalRustdoc,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ResolutionStatus {
    Hit,
    Miss,
    Rejected,
    Skipped,
    Generated,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ResolutionEvent {
    pub source: ResolutionSource,
    pub status: ResolutionStatus,
    pub reason: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectionResolution {
    pub outcome: ResolutionOutcome,
    pub events: Vec<ResolutionEvent>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedDependency {
    pub name: String,
    pub package: String,
    pub version: String,
    /// Ordered by namespace and name in a resolved projection.
    pub items: Vec<ProjectedItem>,
    pub declined: Vec<DeclinedItem>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub native_alias_identities: BTreeMap<String, ProjectedNativeAlias>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub associated_implementations: Vec<ProjectedAssociatedImplementation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) partial_declines: Vec<PartialProjectionRecord>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct PartialProjectionRecord {
    rust_path: String,
    reason: String,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    references: BTreeSet<String>,
    projection: PartialProjection,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum PartialProjection {
    Function {
        signature: String,
        generic_constraints: Vec<String>,
        callback_shapes: Vec<PartialCallbackShape>,
    },
    NominalType {
        declaration: String,
        native_kind: String,
        generic_parameters: Vec<String>,
    },
    Namespace,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct PartialCallbackShape {
    parameter: String,
    contract: String,
    methods: Vec<String>,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RemovedItem {
    pub namespace: String,
    pub name: String,
    pub previous_version: String,
    pub current_version: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedItem {
    pub namespace: String,
    pub name: String,
    pub rust_path: String,
    pub docs: Option<String>,
    pub kind: ProjectedKind,
}

#[expect(
    clippy::large_enum_variant,
    reason = "Inline projection metadata avoids allocating every foreign owner or callable solely to equalize enum variant sizes"
)]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ProjectedKind {
    Function(ProjectedFunction),
    Macro(terrane_interface_ir::MacroSignature),
    ForeignType {
        methods: Vec<ProjectedFunction>,
        #[serde(default)]
        static_methods: Vec<ProjectedFunction>,
        #[serde(default)]
        constants: Vec<ProjectedConstant>,
        #[serde(default)]
        boundary: ProjectedBoundaryCapabilities,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fields: Vec<ProjectedField>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        constructor: Option<ProjectedFunction>,
        #[serde(default)]
        borrowed_view: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        native_view_type: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        enum_payload: Option<ProjectedEnumPayload>,
        #[serde(default)]
        displayable: bool,
        #[serde(default)]
        cloneable: bool,
        #[serde(default)]
        copyable: bool,
        #[serde(default)]
        send: bool,
        #[serde(default)]
        sync: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        generic_parameters: Vec<ProjectedGenericParameter>,
    },
    Interface(ProjectedInterface),
    Enum {
        #[serde(default)]
        methods: Vec<ProjectedFunction>,
        #[serde(default)]
        static_methods: Vec<ProjectedFunction>,
        #[serde(default)]
        constants: Vec<ProjectedConstant>,
        #[serde(default)]
        displayable: bool,
        #[serde(default)]
        copyable: bool,
        #[serde(default)]
        send: bool,
        #[serde(default)]
        sync: bool,
        data_carrying: bool,
        comparable: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        variants: Vec<ProjectedEnumVariant>,
        #[serde(default)]
        exhaustive: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        generic_parameters: Vec<ProjectedGenericParameter>,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedConstant {
    pub name: String,
    pub rust_name: String,
    pub rust_path: String,
    pub ty: ProjectedType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_expression: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terrane_value: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedField {
    pub name: String,
    pub rust_name: String,
    pub ty: ProjectedType,
    pub rust_type: String,
    pub conversion: ProjectedFieldConversion,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectedFieldConversion {
    Identity,
    OwnedNative {
        cloneable: bool,
        copyable: bool,
    },
    OptionalOwned,
    StringBorrow,
    SliceBorrow,
    Optional(Box<ProjectedFieldConversion>),
    Tuple(Vec<ProjectedFieldConversion>),
    Sequence(Box<ProjectedFieldConversion>),
    Mapping {
        key: Box<ProjectedFieldConversion>,
        value: Box<ProjectedFieldConversion>,
    },
    OsStrBorrow,
}

impl ProjectedFieldConversion {
    pub(crate) fn has_borrowed_leaves(&self) -> bool {
        match self {
            Self::Identity | Self::OptionalOwned | Self::OwnedNative { .. } => false,
            Self::Optional(inner) | Self::Sequence(inner) => inner.has_borrowed_leaves(),
            Self::Tuple(items) => items.iter().any(Self::has_borrowed_leaves),
            Self::Mapping { key, value } => {
                key.has_borrowed_leaves() || value.has_borrowed_leaves()
            }
            _ => true,
        }
    }

    pub(crate) fn supports_shared_view(&self) -> bool {
        match self {
            Self::OwnedNative {
                cloneable,
                copyable,
            } => *cloneable || *copyable,
            Self::Optional(inner) | Self::Sequence(inner) => inner.supports_shared_view(),
            Self::Tuple(items) => items.iter().all(Self::supports_shared_view),
            Self::Mapping { key, value } => {
                key.supports_shared_view() && value.supports_shared_view()
            }
            _ => true,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedAssociatedType {
    pub name: String,
    pub rust_path: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bounds: Vec<String>,
    pub docs: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedSupertrait {
    pub namespace: String,
    pub name: String,
    pub rust_path: String,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "interface safety, auto traits, and drop behavior are independent Rust facts"
)]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedInterface {
    #[serde(default)]
    pub is_unsafe: bool,
    pub methods: Vec<ProjectedInterfaceMethod>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub associated_type: Option<ProjectedAssociatedType>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supertraits: Vec<ProjectedSupertrait>,
    pub send: bool,
    pub sync: bool,
    #[serde(default)]
    pub requires_drop: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub declined_methods: Vec<DeclinedItem>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedInterfaceMethod {
    pub function: ProjectedFunction,
    pub provided: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_rust_path: Option<String>,
    pub docs: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ChainRole {
    Root,
    Continue,
    Terminal,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedEnumPayload {
    pub owner_rust_path: String,
    pub variant: String,
    pub style: ProjectedEnumPayloadStyle,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ProjectedEnumPayloadStyle {
    Tuple,
    Struct,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ProjectedEnumVariantStyle {
    Unit,
    Tuple,
    Struct,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedEnumVariant {
    pub name: String,
    pub style: ProjectedEnumVariantStyle,
    pub fields: Vec<ProjectedField>,
    pub constructible: bool,
    pub unavailable_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedEnumPayloadOperation {
    pub style: ProjectedEnumPayloadStyle,
    pub fields: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedBorrowedVariant {
    name: String,
    path: String,
    slice: ProjectedType,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ProjectedEnumOperation {
    Construct {
        variant: String,
        unit: bool,
        conversion: ProjectedEnumPayloadConversion,
        payload_rust_type: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        payload: Option<ProjectedEnumPayloadOperation>,
    },
    VariantName {
        variants: Vec<String>,
        exhaustive: bool,
    },
    Extract {
        variant: String,
        conversion: ProjectedEnumPayloadConversion,
        payload_rust_type: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        payload: Option<ProjectedEnumPayloadOperation>,
    },
    SelectOptionalVariant {
        path: String,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ProjectedEnumPayloadConversion {
    Identity,
    Into,
    AsRefString,
    AsRefBytes,
    DerefString,
    DerefBytes,
}
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedBoundaryCapabilities {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    string_constructor: Option<ProjectedEnumPayloadConversion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bytes_constructor: Option<ProjectedEnumPayloadConversion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    string_extraction: Option<ProjectedEnumPayloadConversion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bytes_extraction: Option<ProjectedEnumPayloadConversion>,
}
// Admission, source safety, async syntax, and IntoFuture conversion are
// independent facts; a combined state enum would invent invalid dependencies.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedFunction {
    /// Admitted from a direct Rustdoc declaration to the checked-call handoff.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) checked_native: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_path: Option<String>,
    pub name: String,
    pub parameters: Vec<ProjectedParameter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_parameters: Vec<ProjectedGenericParameter>,
    /// Predicates on the concrete receiver that constrain caller-selected inputs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub receiver_bounds: Vec<String>,
    /// Inherent impl bounds, keyed by the selected nominal owner's generic slots.
    /// These do not introduce method-owned generic arguments.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub operation_owner_generics: Vec<ProjectedGenericParameter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rust_generic_arguments: Vec<ProjectedType>,
    pub result: ProjectedType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_result: Option<ProjectedDestinationResult>,
    pub error: Option<String>,
    pub is_async: bool,
    #[serde(default)]
    pub is_unsafe: bool,
    #[serde(default)]
    pub into_future: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) conditional_factory: Option<std::sync::Arc<ProjectedConditionalFactory>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) scoped_await: Option<std::sync::Arc<ProjectedScopedAwait>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_requirements: Option<ProjectedExecutionRequirements>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enum_operation: Option<ProjectedEnumOperation>,
    #[serde(default)]
    pub error_optional_depth: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain_role: Option<ChainRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver_lifetime: Option<String>,
    pub receiver: Option<Receiver>,
}

/// A synchronous factory selected against its native declaration, with independent
/// candidates for consuming await on the constructed value.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct ProjectedConditionalFactory {
    pub(crate) construction: CallableCandidate,
    pub(crate) awaitability: Vec<ProjectedAwaitCandidate>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct ProjectedAwaitCandidate {
    pub(crate) candidate: IntoFutureCandidate,
    /// The exact native completion type in the factory call's binder scope.
    pub(crate) exact_output: NativeType,
    pub(crate) result: ProjectedType,
    pub(crate) error: Option<String>,
    pub(crate) error_optional_depth: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedGenericParameter {
    #[serde(default)]
    pub input_selected: bool,
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rust_bounds: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<ProjectedType>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedDestinationResult {
    pub parameters: Vec<ProjectedDestinationParameter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bound_roots: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedDestinationParameter {
    pub name: String,
    pub rust_bounds: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedExecutionRequirements {
    pub runtime_context: RequirementKnowledge,
    pub wake_support: RequirementKnowledge,
    pub transfer: RequirementKnowledge,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum RequirementKnowledge {
    Required,
    NotRequired,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedParameter {
    pub name: String,
    pub ty: ProjectedType,
    /// The outer Rust borrow lifetime; `'_` represents an elided lifetime.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub borrow_lifetime: Option<String>,
    pub borrowed: bool,
    pub mutable_borrow: bool,
    /// The native operand is a string slice, not a reference to an owned String.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub borrowed_str: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generic_parameter: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generic_bounds: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generic_interface: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub associated_type: Option<ProjectedAssociatedBinding>,
}

impl ProjectedParameter {
    pub(crate) fn requires_static_text_literal(&self) -> bool {
        self.borrowed_str && self.borrow_lifetime.as_deref() == Some("'static")
    }

    pub(crate) fn borrows_argument(&self) -> bool {
        self.borrowed || matches!(self.ty, ProjectedType::Reference { .. })
    }

    pub(crate) fn requires_mutable_reference(&self) -> bool {
        self.mutable_borrow
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Receiver {
    Borrow,
    MutableBorrow,
    Move,
    BoxedMove,
    /// A proven owned dereference path; borrowing Deref alone cannot grant this.
    DerefMove(usize),
}

impl Receiver {
    #[must_use]
    pub const fn consumes(self) -> bool {
        matches!(self, Self::Move | Self::BoxedMove | Self::DerefMove(_))
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedAssociatedBinding {
    pub name: String,
    pub ty: Box<ProjectedType>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedAssociatedTypeRef {
    /// Generic owner binder (`Self`, `T`, etc.) or canonical owner Rust path.
    pub owner: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_type: Option<Box<ProjectedType>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owner_arguments: Vec<ProjectedType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trait_rust_path: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trait_arguments: Vec<ProjectedType>,
    pub member: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedAssociatedImplementation {
    pub owner_rust_path: String,
    pub owner_pattern: ProjectedType,
    pub trait_rust_path: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trait_arguments: Vec<ProjectedType>,
    pub member: String,
    pub ty: ProjectedType,
    /// Conditional impls must have their complete equation selected by rustc;
    /// structural owner matching alone does not establish applicability.
    #[serde(default)]
    pub requires_native_selection: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectedAssociatedEqualityObligation {
    pub owner: ProjectedType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_parameter: Option<String>,
    pub trait_rust_path: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trait_arguments: Vec<ProjectedType>,
    pub member: String,
    pub result: ProjectedType,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AssociatedNormalizationError {
    Unknown,
    Ambiguous,
    Unsupported,
}

/// Native ownership around an adapted interface or callback, independent of
/// invocation authority. In particular, an `Arc` never manufactures `FnMut` access.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum OwningCarrier {
    Box,
    Arc,
}

impl OwningCarrier {
    pub(crate) const fn rust_constructor(self) -> &'static str {
        match self {
            Self::Box => "std::boxed::Box",
            Self::Arc => "std::sync::Arc",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ProjectedType {
    None,
    Associated(ProjectedAssociatedTypeRef),
    Generic(String),
    Opaque {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        bounds: Vec<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        anonymous_chain: bool,
    },
    Bool,
    Int,
    FixedInt(String),
    RustInt(String),
    Float,
    Float32,
    Char,
    String,
    BorrowedString,
    BorrowedBytes,
    Bytes,
    Sequence {
        rust_path: String,
        item: Box<ProjectedType>,
    },
    Mapping {
        rust_path: String,
        key: Box<ProjectedType>,
        value: Box<ProjectedType>,
        ordered: bool,
    },
    Set {
        rust_path: String,
        item: Box<ProjectedType>,
        ordered: bool,
    },
    Tuple(Vec<ProjectedType>),
    Reference {
        inner: Box<ProjectedType>,
        mutable: bool,
        lifetime: Option<String>,
    },
    AsyncIterationStep(Box<ProjectedType>),
    AsyncSinkOutcome,
    Foreign {
        rust_path: String,
        name: String,
        #[serde(default)]
        base_rust_path: String,
        #[serde(default)]
        arguments: Vec<ProjectedType>,
    },
    InvocationScoped {
        rust_type: String,
        name: String,
        lifetimes: Vec<String>,
        #[serde(default)]
        expression_scoped: bool,
        owned: Box<ProjectedType>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        variants: Vec<ProjectedBorrowedVariant>,
    },
    OwnedInterface {
        carrier: OwningCarrier,
        rust_path: String,
        trait_path: String,
        name: String,
        #[serde(default)]
        auto_traits: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        associated_type: Option<ProjectedAssociatedBinding>,
    },
    Callback {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        carrier: Option<OwningCarrier>,
        rust_name: String,
        parameters: Vec<ProjectedType>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        native_bound: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        native_method: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        native_result: Option<String>,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        native_substitutions: BTreeMap<String, ProjectedType>,
        #[serde(default)]
        parameter_rust_types: Vec<String>,
        #[serde(default)]
        parameter_borrows: Vec<bool>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        admitted_shapes: Vec<Vec<ProjectedType>>,
        #[serde(default)]
        parameters_destination_selected: bool,
        result: Box<ProjectedType>,
        invocation_mode: InvocationMode,
        is_async: bool,
        retained: bool,
        send: bool,
        sync: bool,
    },
    Optional(Box<ProjectedType>),
}
pub use associated_types::normalize_associated_result;

impl ProjectedType {
    fn is_terrane_scalar(&self) -> bool {
        matches!(
            self,
            Self::None
                | Self::Generic(_)
                | Self::Bool
                | Self::Int
                | Self::FixedInt(_)
                | Self::RustInt(_)
                | Self::Float
                | Self::Float32
                | Self::Char
                | Self::String
                | Self::Bytes
        )
    }

    pub(crate) fn is_concrete_terrane_numeric(&self) -> bool {
        matches!(
            self,
            Self::Int | Self::FixedInt(_) | Self::RustInt(_) | Self::Float | Self::Float32
        )
    }

    pub(crate) fn rust_type(&self) -> String {
        match self {
            Self::None => "()".to_owned(),
            Self::Bool | Self::AsyncSinkOutcome => "bool".to_owned(),
            Self::Int => "i64".to_owned(),
            Self::Generic(name) | Self::FixedInt(name) | Self::RustInt(name) => name.clone(),
            Self::Associated(associated) => associated.trait_rust_path.as_ref().map_or_else(
                || format!("{}::{}", associated.owner, associated.member),
                |trait_path| {
                    let trait_path = if associated.trait_arguments.is_empty() {
                        trait_path.clone()
                    } else {
                        format!(
                            "{}<{}>",
                            trait_path,
                            associated
                                .trait_arguments
                                .iter()
                                .map(Self::rust_type)
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    };
                    format!(
                        "<{} as {trait_path}>::{}",
                        associated.owner_type.as_ref().map_or_else(
                            || if associated.owner_arguments.is_empty() {
                                associated.owner.clone()
                            } else {
                                instantiate_projected_container(
                                    &associated.owner,
                                    &associated
                                        .owner_arguments
                                        .iter()
                                        .map(Self::rust_type)
                                        .collect::<Vec<_>>(),
                                )
                            },
                            |owner| owner.rust_type(),
                        ),
                        associated.member
                    )
                },
            ),
            Self::Opaque { .. } => "_".to_owned(),
            Self::Float => "f64".to_owned(),
            Self::Float32 => "f32".to_owned(),
            Self::Char => "char".to_owned(),
            Self::String => "String".to_owned(),
            Self::BorrowedString => "&str".to_owned(),
            Self::BorrowedBytes => "&[u8]".to_owned(),
            Self::Bytes => "Vec<u8>".to_owned(),
            Self::Reference {
                inner,
                mutable,
                lifetime,
            } => format!(
                "&{}{}{}",
                lifetime
                    .as_ref()
                    .map_or_else(String::new, |name| format!("{name} ")),
                if *mutable { "mut " } else { "" },
                inner.rust_type()
            ),
            Self::Sequence { rust_path, .. }
            | Self::Mapping { rust_path, .. }
            | Self::Set { rust_path, .. }
            | Self::Foreign { rust_path, .. }
            | Self::OwnedInterface { rust_path, .. } => rust_path.clone(),
            Self::InvocationScoped { rust_type, .. } => rust_type.clone(),
            Self::AsyncIterationStep(item) => {
                format!("Option<{}>", item.rust_type())
            }
            Self::Callback { rust_name, .. } => rust_name.clone(),
            Self::Tuple(items) => format!(
                "({},)",
                items
                    .iter()
                    .map(Self::rust_type)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Optional(inner) => format!("Option<{}>", inner.rust_type()),
        }
    }
    pub(crate) fn bind_associated(
        &mut self,
        reference: &ProjectedAssociatedTypeRef,
        replacement: &Self,
    ) {
        match self {
            Self::Associated(candidate) if candidate == reference => *self = replacement.clone(),
            Self::Sequence { item, .. }
            | Self::Set { item, .. }
            | Self::AsyncIterationStep(item)
            | Self::Optional(item)
            | Self::Reference { inner: item, .. } => item.bind_associated(reference, replacement),
            Self::Mapping { key, value, .. } => {
                key.bind_associated(reference, replacement);
                value.bind_associated(reference, replacement);
            }
            Self::Tuple(items) => {
                for item in items {
                    item.bind_associated(reference, replacement);
                }
            }
            Self::Foreign { arguments, .. } => {
                for argument in arguments {
                    argument.bind_associated(reference, replacement);
                }
            }
            Self::InvocationScoped { owned, .. } => owned.bind_associated(reference, replacement),
            Self::OwnedInterface {
                associated_type: Some(associated),
                ..
            } => associated.ty.bind_associated(reference, replacement),
            _ => {}
        }
    }
    pub(crate) fn contains_opaque(&self) -> bool {
        match self {
            Self::Opaque { .. } => true,
            Self::Sequence { item, .. }
            | Self::Set { item, .. }
            | Self::AsyncIterationStep(item)
            | Self::Optional(item)
            | Self::Reference { inner: item, .. } => item.contains_opaque(),
            Self::Mapping { key, value, .. } => key.contains_opaque() || value.contains_opaque(),
            Self::Tuple(items) => items.iter().any(Self::contains_opaque),
            Self::Foreign { arguments, .. } => arguments.iter().any(Self::contains_opaque),
            Self::InvocationScoped { owned, .. } => owned.contains_opaque(),
            Self::OwnedInterface {
                associated_type, ..
            } => associated_type
                .as_ref()
                .is_some_and(|binding| binding.ty.contains_opaque()),
            Self::Callback {
                parameters,
                admitted_shapes,
                result,
                ..
            } => {
                parameters.iter().any(Self::contains_opaque)
                    || admitted_shapes.iter().flatten().any(Self::contains_opaque)
                    || result.contains_opaque()
            }
            _ => false,
        }
    }
    fn contains_generic(&self, generic: &str) -> bool {
        match self {
            Self::Generic(name) => name == generic,
            Self::Sequence { item, .. }
            | Self::Set { item, .. }
            | Self::AsyncIterationStep(item)
            | Self::Optional(item)
            | Self::Reference { inner: item, .. } => item.contains_generic(generic),
            Self::Mapping { key, value, .. } => {
                key.contains_generic(generic) || value.contains_generic(generic)
            }
            Self::Tuple(items) => items.iter().any(|item| item.contains_generic(generic)),
            Self::Foreign { arguments, .. } => arguments
                .iter()
                .any(|argument| argument.contains_generic(generic)),
            Self::InvocationScoped { owned, .. } => owned.contains_generic(generic),
            Self::OwnedInterface {
                associated_type, ..
            } => associated_type
                .as_ref()
                .is_some_and(|binding| binding.ty.contains_generic(generic)),
            Self::Callback {
                parameters,
                admitted_shapes,
                result,
                ..
            } => {
                parameters
                    .iter()
                    .any(|parameter| parameter.contains_generic(generic))
                    || admitted_shapes
                        .iter()
                        .flatten()
                        .any(|parameter| parameter.contains_generic(generic))
                    || result.contains_generic(generic)
            }
            _ => false,
        }
    }
    pub(crate) fn contains_open_generic(&self) -> bool {
        match self {
            Self::Generic(_) | Self::Associated(_) => true,
            Self::Sequence { item, .. }
            | Self::Set { item, .. }
            | Self::AsyncIterationStep(item)
            | Self::Optional(item)
            | Self::Reference { inner: item, .. } => item.contains_open_generic(),
            Self::Mapping { key, value, .. } => {
                key.contains_open_generic() || value.contains_open_generic()
            }
            Self::Tuple(items) => items.iter().any(Self::contains_open_generic),
            Self::Foreign { arguments, .. } => arguments.iter().any(Self::contains_open_generic),
            Self::InvocationScoped { owned, .. } => owned.contains_open_generic(),
            Self::OwnedInterface {
                associated_type, ..
            } => associated_type
                .as_ref()
                .is_some_and(|binding| binding.ty.contains_open_generic()),
            Self::Callback {
                parameters,
                admitted_shapes,
                result,
                ..
            } => {
                parameters.iter().any(Self::contains_open_generic)
                    || admitted_shapes
                        .iter()
                        .flatten()
                        .any(Self::contains_open_generic)
                    || result.contains_open_generic()
            }
            _ => false,
        }
    }
}

impl ProjectedType {
    #[must_use]
    pub fn terrane_name(&self) -> String {
        match self {
            Self::Reference { inner, .. } => inner.terrane_name(),
            Self::Associated(_) => "host-projected-associated".to_owned(),
            Self::Generic(name) => format!("host-projected-generic-{name}"),
            Self::Opaque { .. } => "host-projected-opaque".to_owned(),
            Self::None => "none".to_owned(),
            Self::Bool => "bool".to_owned(),
            Self::Int | Self::RustInt(_) => "int".to_owned(),
            Self::FixedInt(name) => terrane_ir_interop::scalar::Primitive::classify(name)
                .and_then(terrane_ir_interop::scalar::Primitive::fixed_integer_spelling)
                .unwrap_or(name)
                .to_owned(),
            Self::Float => "float64".to_owned(),
            Self::Float32 => "float32".to_owned(),
            Self::Char | Self::String | Self::BorrowedString => "string".to_owned(),
            Self::Bytes | Self::BorrowedBytes => "bytes".to_owned(),
            Self::OwnedInterface { name, .. }
            | Self::Foreign { name, .. }
            | Self::InvocationScoped { name, .. } => name.clone(),
            Self::Sequence { item, .. } => format!("list of {}", item.terrane_name()),
            Self::Mapping {
                key,
                value,
                ordered,
                ..
            } => format!(
                "{}map of {}, {}",
                if *ordered { "" } else { "unordered-" },
                key.terrane_name(),
                value.terrane_name()
            ),
            Self::Set { item, ordered, .. } => format!(
                "{}set of {}",
                if *ordered { "" } else { "unordered-" },
                item.terrane_name()
            ),
            Self::Tuple(items) if items.windows(2).all(|pair| pair[0] == pair[1]) => {
                format!("tuple of {}", items[0].terrane_name())
            }
            Self::Tuple(_) => "heterogeneous tuple".to_owned(),
            Self::Callback {
                parameters,
                result,
                is_async,
                ..
            } => {
                let mut name = if *is_async {
                    "async function".to_owned()
                } else {
                    "function".to_owned()
                };
                if !parameters.is_empty() {
                    write!(
                        name,
                        " from {}",
                        parameters
                            .iter()
                            .map(Self::terrane_name)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                    .expect("writing to a string cannot fail");
                }
                write!(name, " to {}", result.terrane_name())
                    .expect("writing to a string cannot fail");
                name
            }
            Self::AsyncIterationStep(inner) => {
                format!("async-iteration-step of {}", inner.terrane_name())
            }
            Self::AsyncSinkOutcome => "async-sink-outcome".to_owned(),
            Self::Optional(inner) => format!("({})|none", inner.terrane_name()),
        }
    }

    pub(crate) fn has_identity_representation(&self) -> bool {
        match self {
            Self::Optional(inner) => inner.has_identity_representation(),
            Self::None
            | Self::Bool
            | Self::FixedInt(_)
            | Self::Float
            | Self::Float32
            | Self::String
            | Self::Bytes
            | Self::InvocationScoped { .. }
            | Self::Reference { .. }
            | Self::Foreign { .. } => true,
            _ => false,
        }
    }

    pub(crate) fn has_identity_callback_borrow(&self, reference: &syn::TypeReference) -> bool {
        // `str` and slices project to owned source containers, unlike borrows of
        // String/Vec themselves. They need a bounded read snapshot, not aliasing.
        match self {
            Self::String | Self::Bytes => {
                let syn::Type::Path(path) = reference.elem.as_ref() else {
                    return false;
                };
                path.path.segments.last().is_some_and(|segment| {
                    segment.ident
                        == if matches!(self, Self::String) {
                            "String"
                        } else {
                            "Vec"
                        }
                })
            }
            Self::Generic { .. } => true,
            _ => self.has_identity_representation(),
        }
    }

    pub(crate) fn has_unsupported_mutable_callback_borrow(&self) -> bool {
        let Self::Callback {
            parameters,
            parameter_rust_types,
            parameter_borrows,
            ..
        } = self
        else {
            return false;
        };
        parameters.iter().zip(parameter_rust_types).enumerate().any(|(index, (parameter, native))| {
            parameter_borrows.get(index) == Some(&true)
                && matches!(syn::parse_str::<syn::Type>(native), Ok(syn::Type::Reference(reference))
                    if reference.mutability.is_some() && !parameter.has_identity_callback_borrow(&reference))
        })
    }

    pub(crate) fn needs_borrowed_leaf_conversion(&self) -> bool {
        match self {
            Self::BorrowedString | Self::BorrowedBytes => true,
            Self::Optional(inner) => inner.needs_borrowed_leaf_conversion(),
            _ => false,
        }
    }

    pub(crate) fn contains_borrowed_result(&self) -> bool {
        match self {
            Self::BorrowedString
            | Self::BorrowedBytes
            | Self::Reference { .. }
            | Self::InvocationScoped {
                expression_scoped: true,
                ..
            } => true,
            Self::Optional(inner)
            | Self::Sequence { item: inner, .. }
            | Self::Set { item: inner, .. }
            | Self::AsyncIterationStep(inner) => inner.contains_borrowed_result(),
            Self::Tuple(items)
            | Self::Foreign {
                arguments: items, ..
            } => items.iter().any(Self::contains_borrowed_result),
            Self::Mapping { key, value, .. } => {
                key.contains_borrowed_result() || value.contains_borrowed_result()
            }
            _ => false,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DeclinedItem {
    pub rust_path: String,
    pub reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnavailableProjection {
    pub rust_path: String,
    pub namespace: String,
    pub name: String,
    pub member: Option<String>,
    pub reason: String,
    pub required_by: BTreeSet<String>,
    required_by_contracts: BTreeSet<String>,
    references: BTreeSet<String>,
    partial: Option<PartialProjection>,
}

type UnavailableMemberMap<'a> = BTreeMap<(&'a str, &'a str), Vec<&'a UnavailableProjection>>;
impl UnavailableProjection {
    fn is_required(&self) -> bool {
        !self.required_by.is_empty() || !self.required_by_contracts.is_empty()
    }
}

fn collect_nested_projected_types(
    ty: &ProjectedType,
    name: &str,
    candidates: &mut Vec<ProjectedType>,
) {
    if matches!(
        ty,
        ProjectedType::Foreign {
            name: candidate,
            ..
        } | ProjectedType::OwnedInterface {
            name: candidate,
            ..
        } if candidate == name
    ) {
        candidates.push(ty.clone());
    }
    match ty {
        ProjectedType::Sequence { item, .. }
        | ProjectedType::Set { item, .. }
        | ProjectedType::AsyncIterationStep(item)
        | ProjectedType::Optional(item)
        | ProjectedType::Reference { inner: item, .. } => {
            collect_nested_projected_types(item, name, candidates);
        }
        ProjectedType::Mapping { key, value, .. } => {
            collect_nested_projected_types(key, name, candidates);
            collect_nested_projected_types(value, name, candidates);
        }
        ProjectedType::Tuple(items) => {
            for item in items {
                collect_nested_projected_types(item, name, candidates);
            }
        }
        ProjectedType::Foreign { arguments, .. } => {
            for item in arguments {
                collect_nested_projected_types(item, name, candidates);
            }
        }
        ProjectedType::InvocationScoped { owned, .. } => {
            collect_nested_projected_types(owned, name, candidates);
        }
        ProjectedType::OwnedInterface {
            associated_type: Some(associated),
            ..
        } => collect_nested_projected_types(&associated.ty, name, candidates),
        ProjectedType::Callback {
            parameters, result, ..
        } => {
            for parameter in parameters {
                collect_nested_projected_types(parameter, name, candidates);
            }
            collect_nested_projected_types(result, name, candidates);
        }
        _ => {}
    }
}

fn collect_function_projected_types(
    function: &ProjectedFunction,
    name: &str,
    candidates: &mut Vec<ProjectedType>,
) {
    for parameter in &function.parameters {
        collect_nested_projected_types(&parameter.ty, name, candidates);
    }
    collect_nested_projected_types(&function.result, name, candidates);
}

fn projected_type_owner(ty: &ProjectedType) -> Option<&str> {
    match ty {
        ProjectedType::InvocationScoped { owned, .. } => projected_type_owner(owned),
        ProjectedType::Reference { inner, .. } => projected_type_owner(inner),
        ProjectedType::Foreign { base_rust_path, .. } => Some(
            base_rust_path
                .split_once('<')
                .map_or(base_rust_path, |(constructor, _)| constructor),
        ),
        ProjectedType::OwnedInterface { trait_path, .. } => Some(
            trait_path
                .split_once('<')
                .map_or(trait_path, |(constructor, _)| constructor),
        ),
        _ => None,
    }
}

fn projected_owner_path_matches(candidate: &str, owner: &str) -> bool {
    candidate == owner
        || candidate
            .strip_prefix(owner)
            .is_some_and(|suffix| suffix.starts_with('<'))
}

fn projected_item_for_native_owner<'a>(
    items: impl Iterator<Item = &'a ProjectedItem>,
    name: &str,
    owner_path: &str,
) -> Option<&'a ProjectedItem> {
    let owner_path = owner_path
        .split_once('<')
        .map_or(owner_path, |(base, _)| base);
    let mut matching = items.filter(|item| {
        item.name == name && projected_owner_path_matches(&item.rust_path, owner_path)
    });
    let item = matching.next()?;
    matching.next().is_none().then_some(item)
}

impl Projection {
    /// Resolves associated outputs from retained, canonical per-dependency impl recipes.
    ///
    /// # Errors
    ///
    /// Returns [`AssociatedNormalizationError::Unknown`] when no implementation matches,
    /// [`AssociatedNormalizationError::Ambiguous`] when multiple results match, or
    /// [`AssociatedNormalizationError::Unsupported`] for unresolved substitutions, cycles,
    /// or unsupported associated references.
    pub fn normalize_associated_result(
        &self,
        operation: &ProjectedFunction,
        substitutions: &BTreeMap<String, ProjectedType>,
        oracle: Option<&crate::rust_interop::ProjectionOracle<'_>>,
    ) -> Result<ProjectedType, AssociatedNormalizationError> {
        normalize_associated_result(
            operation,
            substitutions,
            self.dependencies
                .iter()
                .flat_map(|dependency| dependency.associated_implementations.iter()),
            oracle,
        )
    }
    /// Builds exact native equality proofs for each associated leaf in an operation result.
    ///
    /// # Errors
    ///
    /// Returns an associated-normalization error when a leaf is unknown, ambiguous,
    /// cyclic, or otherwise unsupported.
    pub fn associated_equality_obligations(
        &self,
        operation: &ProjectedFunction,
        substitutions: &BTreeMap<String, ProjectedType>,
        oracle: Option<&crate::rust_interop::ProjectionOracle<'_>>,
    ) -> Result<Vec<ProjectedAssociatedEqualityObligation>, AssociatedNormalizationError> {
        associated_types::associated_equality_obligations(self, operation, substitutions, oracle)
    }

    pub(crate) fn declaration_namespaces(
        &self,
        imports: &BTreeMap<String, BTreeSet<String>>,
        demands: &ProjectedMemberDemands,
    ) -> Result<(Vec<ProjectedNamespace<'_>>, ProjectedMemberDemands), String> {
        let (units, demands) = source_rendering::projected_namespaces(self, imports, demands)?;
        let nodes = units
            .into_iter()
            .map(|unit| {
                let dependencies = unit
                    .nominals
                    .iter()
                    .filter_map(|(_, item)| *item)
                    .chain(unit.reexports.iter().map(|(_, item)| *item))
                    .filter(|item| item.namespace != unit.namespace)
                    .map(|item| item.namespace.clone())
                    .collect();
                (unit.namespace.clone(), unit, dependencies)
            })
            .collect();
        let ordered = Self::order_projected_sources(nodes)
            .into_iter()
            .map(|(_, unit)| unit)
            .collect();
        Ok((ordered, demands))
    }

    /// Renders diagnostic inventory units with requested members.
    ///
    /// # Errors
    ///
    /// Returns an error when an imported projected name is ambiguous.
    pub fn source_for_imports_with_members(
        &self,
        imports: &BTreeMap<String, BTreeSet<String>>,
        demanded_members: &ProjectedMemberDemands,
    ) -> Result<Vec<(String, String)>, String> {
        self.source_for_imports_with_members_impl(imports, demanded_members, false, None)
    }

    fn source_for_imports_with_members_impl(
        &self,
        imports: &BTreeMap<String, BTreeSet<String>>,
        demanded_members: &ProjectedMemberDemands,
        allow_namespace_cycles: bool,
        unavailable_members: Option<&UnavailableMemberMap<'_>>,
    ) -> Result<Vec<(String, String)>, String> {
        let (units, demands) =
            source_rendering::projected_namespaces(self, imports, demanded_members)?;
        let sources = units
            .into_iter()
            .map(|unit| {
                let mut text = format!("namespace {}\n\n", unit.namespace.trim_start_matches('/'));
                let mut dependencies = BTreeSet::new();
                let types = source_rendering::SourceTypes {
                    projection: self,
                    aliases: &unit.aliases,
                };
                for (name, item) in unit.nominals {
                    if let Some(item) = item.filter(|item| item.namespace != unit.namespace) {
                        dependencies.insert(item.namespace.clone());
                    }
                    render_foreign_declaration(
                        &mut text,
                        &unit.namespace,
                        &name,
                        item,
                        &types,
                        &demands,
                        unavailable_members,
                    );
                }
                for (name, canonical) in unit.reexports {
                    if canonical.namespace != unit.namespace {
                        dependencies.insert(canonical.namespace.clone());
                    }
                    source_rendering::render_foreign_import(
                        &mut text,
                        &canonical.namespace,
                        &canonical.name,
                        name,
                    );
                }
                for item in unit.callables {
                    source_rendering::render_callable_declaration(&mut text, item, &types);
                }
                (unit.namespace, text, dependencies)
            })
            .collect();
        Ok(Self::finalize_projected_sources(
            sources,
            allow_namespace_cycles,
        ))
    }

    fn finalize_projected_sources(
        sources: Vec<(String, String, BTreeSet<String>)>,
        allow_namespace_cycles: bool,
    ) -> Vec<(String, String)> {
        if allow_namespace_cycles {
            sources
                .into_iter()
                .map(|(namespace, source, _)| (namespace, source))
                .collect()
        } else {
            Self::order_projected_sources(sources)
        }
    }
    /// Renders complete projected dependency sources for callers without importing-package syntax.
    ///
    /// # Errors
    ///
    /// Returns an error when an imported projected name is ambiguous.
    pub fn source_for_imports(
        &self,
        imports: &BTreeMap<String, BTreeSet<String>>,
    ) -> Result<Vec<(String, String)>, String> {
        let demanded_members = self.all_projected_member_demands();
        self.source_for_imports_with_members(imports, &demanded_members)
    }

    fn all_projected_member_demands(&self) -> ProjectedMemberDemands {
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .filter_map(|item| match &item.kind {
                ProjectedKind::ForeignType {
                    methods,
                    static_methods,
                    ..
                }
                | ProjectedKind::Enum {
                    methods,
                    static_methods,
                    ..
                } => Some((
                    (item.namespace.clone(), item.name.clone()),
                    methods
                        .iter()
                        .chain(static_methods)
                        .map(|function| function.name.clone())
                        .collect(),
                )),
                _ => None,
            })
            .collect()
    }

    fn simple_projected_member_demands(&self) -> ProjectedMemberDemands {
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .filter_map(|item| match &item.kind {
                ProjectedKind::ForeignType {
                    methods,
                    static_methods,
                    ..
                }
                | ProjectedKind::Enum {
                    methods,
                    static_methods,
                    ..
                } => Some((
                    (item.namespace.clone(), item.name.clone()),
                    methods
                        .iter()
                        .chain(static_methods)
                        .filter(|function| {
                            crate::rust_interop::projection::conversions::from_destination(function)
                                .is_none()
                                && inventory_member_syntax_gap(function).is_none()
                        })
                        .map(|function| function.name.clone())
                        .collect(),
                )),
                _ => None,
            })
            .collect()
    }

    fn documented_sources(
        &self,
        imports: &BTreeMap<String, BTreeSet<String>>,
        unavailable: &[UnavailableProjection],
    ) -> (Vec<(String, String)>, Option<String>) {
        let unavailable_members = unavailable_member_map(unavailable);
        let demanded_members = self.simple_projected_member_demands();
        let (mut sources, gap) = self
            .source_for_imports_with_members_impl(
                imports,
                &demanded_members,
                true,
                Some(&unavailable_members),
            )
            .map_or_else(|error| (Vec::new(), Some(error)), |sources| (sources, None));
        append_required_nominal_units(&mut sources, self, unavailable);
        (sources, gap)
    }

    #[must_use]
    pub fn unavailable_inventory(
        &self,
        demand_sites: &ProjectionDemandSites,
    ) -> Vec<UnavailableProjection> {
        let mut declines = self
            .dependencies
            .iter()
            .flat_map(|dependency| {
                dependency
                    .declined
                    .iter()
                    .map(move |declined| (dependency, None, declined))
                    .chain(dependency.items.iter().flat_map(move |item| {
                        let ProjectedKind::Interface(interface) = &item.kind else {
                            return Vec::new().into_iter();
                        };
                        interface
                            .declined_methods
                            .iter()
                            .map(|declined| (dependency, Some(item), declined))
                            .collect::<Vec<_>>()
                            .into_iter()
                    }))
            })
            .collect::<Vec<_>>();
        declines.sort_by(|left, right| {
            left.2
                .rust_path
                .cmp(&right.2.rust_path)
                .then_with(|| left.2.reason.cmp(&right.2.reason))
        });
        let mut unavailable = declines
            .into_iter()
            .map(|(dependency, interface_owner, declined)| {
                let (namespace, name, member) = interface_owner.map_or_else(
                    || {
                        let member_owner = dependency.items.iter().find(|item| {
                            declined
                                .rust_path
                                .strip_prefix(&item.rust_path)
                                .is_some_and(|suffix| suffix.starts_with("::"))
                        });
                        member_owner.map_or_else(
                            || {
                                (
                                    namespace_for_rust_path(dependency, &declined.rust_path),
                                    declined
                                        .rust_path
                                        .rsplit("::")
                                        .next()
                                        .unwrap_or(&declined.rust_path)
                                        .replace('_', "-"),
                                    None,
                                )
                            },
                            |owner| {
                                (
                                    owner.namespace.clone(),
                                    owner.name.clone(),
                                    source_rendering::unavailable_member_name(
                                        owner,
                                        declined,
                                        demand_sites,
                                    ),
                                )
                            },
                        )
                    },
                    |owner| {
                        (
                            owner.namespace.clone(),
                            owner.name.clone(),
                            declined
                                .rust_path
                                .rsplit("::")
                                .next()
                                .map(|member| member.replace('_', "-")),
                        )
                    },
                );
                let required_by = demand_sites
                    .get(&(namespace.clone(), name.clone(), member.clone()))
                    .cloned()
                    .unwrap_or_default();
                let partial = dependency.partial_declines.iter().find(|partial| {
                    partial.rust_path == declined.rust_path && partial.reason == declined.reason
                });
                UnavailableProjection {
                    rust_path: declined.rust_path.clone(),
                    namespace,
                    name,
                    member,
                    reason: declined.reason.clone(),
                    required_by,
                    required_by_contracts: BTreeSet::new(),
                    references: partial.map_or_default(|partial| partial.references.clone()),
                    partial: partial.map(|partial| partial.projection.clone()),
                }
            })
            .collect::<Vec<_>>();
        propagate_partial_contract_requirements(&mut unavailable);
        unavailable
    }

    /// Renders a complete human-readable inventory plus compiler-owned Terrane source units.
    ///
    /// Report metadata and residual obligations remain comments. Every `Generated source unit`
    /// marker introduces an ordinary one-namespace Terrane unit. Candidate member renderings
    /// are syntax-screened for active source; package analysis does not reparse the assembled
    /// report, and semantic checking consumes published typed declarations instead.
    /// Admitted nominal declarations are active source. A demanded unavailable struct, enum,
    /// alias, or trait also receives an active class/interface skeleton when its nominal shape
    /// is recoverable, but remains unregistered for lowering until its documented residual
    /// obligations are satisfied.
    ///
    /// Namespace cycles are valid between these separate generated units and therefore do not
    /// suppress unrelated nominal declarations.
    #[must_use]
    pub fn documented_inventory(&self, demand_sites: &ProjectionDemandSites) -> String {
        self.documented_inventory_with_units(demand_sites).0
    }

    fn inventory_header(&self) -> String {
        let mut output = String::from(
            "# Generated by Terrane. Do not edit.\n\
             # Complete native dependency projection inventory.\n",
        );
        writeln!(output, "# Projection schema: {PROJECTION_SCHEMA}")
            .expect("writing to a string cannot fail");
        write_inventory_comment(&mut output, "", &["Cache identity: ", &self.cache_identity]);
        write_inventory_comment(&mut output, "", &["Content hash: ", &self.content_hash]);
        output.push('\n');
        output
    }

    pub(crate) fn documented_inventory_with_units(
        &self,
        demand_sites: &ProjectionDemandSites,
    ) -> (String, Range<usize>) {
        let mut output = self.inventory_header();

        let mut counts = BTreeMap::<(String, String), usize>::new();
        for item in self
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .filter(|item| {
                !matches!(
                    item.kind,
                    ProjectedKind::Function(_) | ProjectedKind::Macro(_)
                )
            })
        {
            *counts
                .entry((item.namespace.clone(), item.name.clone()))
                .or_default() += 1;
        }
        let imports = counts.iter().filter(|(_, count)| **count == 1).fold(
            BTreeMap::<String, BTreeSet<String>>::new(),
            |mut imports, ((namespace, name), _)| {
                imports
                    .entry(namespace.clone())
                    .or_default()
                    .insert(name.clone());
                imports
            },
        );
        let unavailable = self.unavailable_inventory(demand_sites);
        let (sources, source_rendering_gap) = self.documented_sources(&imports, &unavailable);
        let (required, unused): (Vec<_>, Vec<_>) = unavailable
            .iter()
            .partition(|unavailable| unavailable.is_required());
        output.push_str("# Required unavailable projected declarations\n");
        if required.is_empty() {
            output.push_str("# None\n");
        } else {
            for unavailable in required {
                render_unavailable_projection(&mut output, unavailable);
            }
        }
        render_required_projected_declarations(&mut output, self, &unavailable);
        output.push_str(
            "#\n# -----------------------------------------------------------------------------\n\
             # Projected Terrane declarations\n",
        );
        if let Some(error) = source_rendering_gap {
            write_inventory_comment(
                &mut output,
                "",
                &["Projected source rendering gap: ", &error],
            );
        }

        // Only this section is Terrane source. Keep the surrounding report
        // comment-only by routing its dynamic text through the comment writer.
        let source_start = output.len();
        for (namespace, source) in sources {
            super::generated_projection::write_source_unit(&mut output, &namespace, &source);
        }
        let source_units = source_start..output.len();

        output.push_str(
            "#\n# -----------------------------------------------------------------------------\n\
             # Unused unavailable projected declarations\n",
        );
        if unused.is_empty() {
            output.push_str("# None\n");
        } else {
            for unavailable in unused {
                render_unavailable_projection(&mut output, unavailable);
            }
        }

        let ambiguous = counts
            .iter()
            .filter(|(_, count)| **count > 1)
            .collect::<Vec<_>>();
        if !ambiguous.is_empty() {
            output.push_str("#\n# Ambiguous projected declarations\n");
            for ((namespace, name), count) in ambiguous {
                write_inventory_comment(
                    &mut output,
                    "",
                    &[
                        "- ",
                        namespace,
                        " ",
                        name,
                        ": ",
                        &count.to_string(),
                        " native declarations project to this name",
                    ],
                );
                render_demand_sites(
                    &mut output,
                    demand_sites.get(&(namespace.clone(), name.clone(), None)),
                );
            }
        }

        (output, source_units)
    }

    fn order_projected_sources<T>(
        mut sources: Vec<(String, T, BTreeSet<String>)>,
    ) -> Vec<(String, T)> {
        let mut ordered = Vec::with_capacity(sources.len());
        while !sources.is_empty() {
            let remaining_names = sources
                .iter()
                .map(|(namespace, _, _)| namespace)
                .collect::<BTreeSet<_>>();
            let Some(index) = sources.iter().position(|(_, _, dependencies)| {
                dependencies
                    .iter()
                    .all(|dependency| !remaining_names.contains(dependency))
            }) else {
                // Generated declarations are staged together, including mutually
                // referring namespaces. Authored source cycles are checked separately.
                ordered.extend(
                    sources
                        .into_iter()
                        .map(|(namespace, text, _)| (namespace, text)),
                );
                return ordered;
            };
            let (namespace, text, _) = sources.remove(index);
            ordered.push((namespace, text));
        }
        ordered
    }

    #[must_use]
    pub fn foreign_imports(&self, namespace: &str) -> BTreeMap<String, String> {
        let all_items = self
            .dependencies
            .iter()
            .flat_map(|dependency| dependency.items.iter())
            .collect::<Vec<_>>();
        let mut foreign = BTreeMap::new();
        for item in all_items
            .iter()
            .copied()
            .filter(|item| item.namespace == namespace)
        {
            if let ProjectedKind::Function(function) = &item.kind {
                collect_foreign_function(function, &mut foreign);
            }
        }
        foreign.retain(|rust_path, name| {
            projected_item_for_foreign(&all_items, rust_path, name).is_none()
        });
        foreign_aliases(&foreign)
            .into_iter()
            .map(|(rust_path, name)| (name, rust_path))
            .collect()
    }

    pub(crate) fn inventories_are_sorted(&self) -> bool {
        self.dependencies.iter().all(|dependency| {
            dependency.items.is_sorted_by(|left, right| {
                (&left.namespace, &left.name) <= (&right.namespace, &right.name)
            })
        })
    }

    /// Returns the uniquely named projected item in `namespace`.
    ///
    /// A duplicate name is ambiguous even when dependency iteration would otherwise provide a
    /// stable first match, so both missing and ambiguous lookups return `None`.
    /// Resolved dependency inventories are ordered by namespace and name.
    #[must_use]
    pub fn item(&self, namespace: &str, name: &str) -> Option<&ProjectedItem> {
        let key = (namespace, name);
        let matches = |item: &ProjectedItem| (item.namespace.as_str(), item.name.as_str()) == key;
        let mut found = None;
        for dependency in &self.dependencies {
            let items = &dependency.items;
            let start =
                items.partition_point(|item| (item.namespace.as_str(), item.name.as_str()) < key);
            if let Some(item) = items.get(start).filter(|item| matches(item)) {
                if found.is_some() || items.get(start + 1).is_some_and(matches) {
                    return None;
                }
                found = Some(item);
            }
        }
        found
    }
    /// Returns canonical admitted instance members, without static operations or declined members.
    #[must_use]
    pub(crate) fn projected_member_inventory(&self) -> ProjectedInstanceMembers {
        let mut members = ProjectedInstanceMembers::new();
        for item in self
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
        {
            let (methods, fields) = match &item.kind {
                ProjectedKind::ForeignType {
                    methods, fields, ..
                } => (methods, fields.as_slice()),
                ProjectedKind::Enum { methods, .. } => (methods, &[][..]),
                _ => continue,
            };
            if methods.is_empty() && fields.is_empty() {
                continue;
            }
            let names = members
                .entry(item.namespace.clone())
                .or_default()
                .entry(item.name.clone())
                .or_default();
            names.extend(methods.iter().map(|method| method.name.clone()));
            names.extend(fields.iter().map(|field| field.name.clone()));
        }
        members
    }

    #[must_use]
    pub(crate) fn item_named(&self, name: &str) -> Option<&ProjectedItem> {
        let mut matching = self
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .filter(|item| item.name == name);
        let item = matching.next()?;
        matching.next().is_none().then_some(item)
    }
    #[must_use]
    pub(crate) fn native_type_copyable(&self, namespace: &str, name: &str) -> bool {
        let Some(item) = self.item(namespace, name) else {
            return false;
        };
        matches!(
            &item.kind,
            ProjectedKind::ForeignType { copyable: true, .. }
                | ProjectedKind::Enum { copyable: true, .. }
        )
    }

    #[must_use]
    pub(crate) fn borrowed_struct_view(
        &self,
        rust_path: &str,
    ) -> Option<(&str, &[ProjectedField])> {
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .find_map(|item| match &item.kind {
                ProjectedKind::ForeignType {
                    fields,
                    borrowed_view: true,
                    native_view_type: Some(native_view_type),
                    ..
                } if projected_owner_path_matches(&item.rust_path, rust_path) => {
                    Some((native_view_type.as_str(), fields.as_slice()))
                }
                _ => None,
            })
    }
    #[must_use]
    pub(crate) fn enum_payload(
        &self,
        rust_path: &str,
    ) -> Option<(&ProjectedEnumPayload, &[ProjectedField])> {
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .find_map(|item| match &item.kind {
                ProjectedKind::ForeignType {
                    fields,
                    enum_payload: Some(payload),
                    ..
                } if projected_owner_path_matches(&item.rust_path, rust_path) => {
                    Some((payload, fields.as_slice()))
                }
                _ => None,
            })
    }

    #[must_use]
    pub(crate) fn projected_constructor(
        &self,
        namespace: &str,
        name: &str,
    ) -> Option<&ProjectedFunction> {
        match &self.item(namespace, name)?.kind {
            ProjectedKind::ForeignType { constructor, .. } => constructor.as_ref(),
            _ => None,
        }
    }

    pub(crate) fn projected_payload_selector<'a>(
        &'a self,
        namespace: &str,
        owner: &str,
        member: &str,
    ) -> Option<&'a str> {
        let ProjectedKind::ForeignType {
            fields,
            methods,
            static_methods,
            ..
        } = &self.item(namespace, owner)?.kind
        else {
            return None;
        };
        let ty = fields
            .iter()
            .find(|field| field.name == member)
            .map(|field| &field.ty)
            .or_else(|| {
                methods
                    .iter()
                    .chain(static_methods)
                    .find(|method| method.name == member)
                    .map(|method| &method.result)
            })?;
        Self::payload_selector(ty)
    }

    pub(crate) fn payload_selector(ty: &ProjectedType) -> Option<&str> {
        match ty {
            ProjectedType::Generic(name) => Some(name),
            ProjectedType::Optional(inner)
            | ProjectedType::InvocationScoped { owned: inner, .. } => Self::payload_selector(inner),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn projected_owner_for_import(
        &self,
        namespace: &str,
        name: &str,
    ) -> Option<(String, String)> {
        let item = self.item(namespace, name)?;
        let (owner_path, owner_name) = match &item.kind {
            ProjectedKind::ForeignType { .. } | ProjectedKind::Enum { .. } => {
                return Some((item.namespace.clone(), item.name.clone()));
            }
            ProjectedKind::Function(function) => match &function.result {
                ProjectedType::InvocationScoped { owned, .. } => {
                    return self.borrowed_scope_owner(owned);
                }
                ProjectedType::Foreign {
                    rust_path,
                    base_rust_path,
                    name,
                    ..
                } => (
                    if base_rust_path.is_empty() {
                        rust_path
                    } else {
                        base_rust_path
                    },
                    name,
                ),
                _ => return None,
            },
            ProjectedKind::Interface(_) | ProjectedKind::Macro(_) => return None,
        };
        projected_item_for_native_owner(
            self.dependencies
                .iter()
                .flat_map(|dependency| &dependency.items),
            owner_name,
            owner_path,
        )
        .map(|candidate| (candidate.namespace.clone(), candidate.name.clone()))
    }

    pub(crate) fn projected_member_result_owner(
        &self,
        namespace: &str,
        owner: &str,
        member: &str,
    ) -> Option<(String, String)> {
        let item = self.item(namespace, owner)?;
        let result = match &item.kind {
            ProjectedKind::ForeignType {
                methods,
                static_methods,
                constants,
                ..
            }
            | ProjectedKind::Enum {
                methods,
                static_methods,
                constants,
                ..
            } => {
                if let Some(constant) = constants.iter().find(|constant| constant.name == member) {
                    &constant.ty
                } else {
                    &methods
                        .iter()
                        .chain(static_methods)
                        .find(|function| function.name == member)?
                        .result
                }
            }
            _ => return None,
        };
        let result = match result {
            ProjectedType::InvocationScoped { owned, .. } => {
                if matches!(owned.as_ref(), ProjectedType::Optional(_)) {
                    return self.borrowed_scope_owner(owned);
                }
                owned.as_ref()
            }
            result => result,
        };
        let ProjectedType::Foreign {
            rust_path,
            base_rust_path,
            name,
            ..
        } = result
        else {
            return None;
        };
        let owner_path = if base_rust_path.is_empty() {
            rust_path
        } else {
            base_rust_path
        };
        let items = self
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items);
        if item.name == *name && projected_owner_path_matches(&item.rust_path, owner_path) {
            return Some((item.namespace.clone(), item.name.clone()));
        }
        projected_item_for_native_owner(items, name, owner_path)
            .map(|candidate| (candidate.namespace.clone(), candidate.name.clone()))
    }

    pub(crate) fn projected_member_scoped_family_owner(
        &self,
        namespace: &str,
        owner: &str,
        member: &str,
    ) -> Option<(String, String)> {
        let item = self.item(namespace, owner)?;
        let result = match &item.kind {
            ProjectedKind::ForeignType {
                methods,
                static_methods,
                ..
            }
            | ProjectedKind::Enum {
                methods,
                static_methods,
                ..
            } => {
                &methods
                    .iter()
                    .chain(static_methods)
                    .find(|function| function.name == member)?
                    .result
            }
            _ => return None,
        };
        let ProjectedType::InvocationScoped { owned, .. } = result else {
            return None;
        };
        self.borrowed_scope_owner(owned)
    }

    pub(crate) fn item_ambiguity(&self, namespace: &str, name: &str) -> Option<String> {
        let mut paths = self
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .filter(|item| item.namespace == namespace && item.name == name)
            .map(|item| item.rust_path.as_str())
            .collect::<Vec<_>>();
        if paths.len() < 2 {
            return None;
        }
        paths.sort_unstable();
        paths.dedup();
        Some(if paths.len() == 1 {
            format!("multiple projected items for Rust type `{}`", paths[0])
        } else {
            format!("projected Rust types `{}`", paths.join("`, `"))
        })
    }

    #[must_use]
    pub(crate) fn projected_type(&self, namespace: &str, name: &str) -> Option<ProjectedType> {
        let mut candidates = Vec::new();
        let mut declaration = None;
        for item in self
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .filter(|item| item.namespace == namespace)
        {
            match &item.kind {
                ProjectedKind::Function(projected) => {
                    collect_function_projected_types(projected, name, &mut candidates);
                }
                ProjectedKind::Macro(_) => {}
                ProjectedKind::ForeignType {
                    methods,
                    static_methods,
                    ..
                }
                | ProjectedKind::Enum {
                    methods,
                    static_methods,
                    ..
                } => {
                    if item.name == name {
                        if declaration.is_some() {
                            return None;
                        }
                        declaration = Some(
                            if let ProjectedKind::ForeignType {
                                constructor: Some(constructor),
                                ..
                            } = &item.kind
                            {
                                constructor.result.clone()
                            } else {
                                ProjectedType::Foreign {
                                    rust_path: item.rust_path.clone(),
                                    name: item.name.clone(),
                                    base_rust_path: item.rust_path.clone(),
                                    arguments: Vec::new(),
                                }
                            },
                        );
                    }
                    for method in methods.iter().chain(static_methods) {
                        collect_function_projected_types(method, name, &mut candidates);
                    }
                }
                ProjectedKind::Interface(interface) => {
                    for method in &interface.methods {
                        collect_function_projected_types(&method.function, name, &mut candidates);
                    }
                }
            }
        }
        // A signature can use the same source spelling for an unrelated Rust
        // owner. Only an exact path or a proven nominal re-export identifies
        // the same owner; a type alias can change the generic arguments.
        let matches_owner = |owner: &str, ty: &ProjectedType| {
            projected_type_owner(ty).is_some_and(|path| {
                path == owner
                    || self.canonical_native_type(path) == self.canonical_native_type(owner)
            })
        };
        if let Some(declared) = &declaration {
            let owner = projected_type_owner(declared)?;
            candidates.retain(|ty| matches_owner(owner, ty));
        } else {
            let owner = projected_type_owner(candidates.first()?)?;
            if !candidates.iter().all(|ty| matches_owner(owner, ty)) {
                return None;
            }
        }
        let mut instantiated = declaration.iter().chain(&candidates).filter(
            |ty| matches!(ty, ProjectedType::Foreign { arguments, .. } if !arguments.is_empty()),
        );
        if let Some(first) = instantiated.next()
            && instantiated.all(|ty| ty == first)
        {
            return Some(first.clone());
        }
        declaration.or_else(|| candidates.into_iter().next())
    }

    #[must_use]
    pub(crate) fn projected_type_is_send(&self, namespace: &str, name: &str) -> bool {
        let direct = self.item(namespace, name);
        let instantiated = self.projected_type(namespace, name).and_then(|projected| {
            let base = match projected {
                ProjectedType::Foreign { base_rust_path, .. } => base_rust_path,
                ProjectedType::OwnedInterface { trait_path, .. } => trait_path,
                _ => return None,
            };
            self.dependencies
                .iter()
                .flat_map(|dependency| &dependency.items)
                .find(|item| item.rust_path == base)
        });
        match direct.or(instantiated).map(|item| &item.kind) {
            Some(ProjectedKind::ForeignType { send, .. } | ProjectedKind::Enum { send, .. }) => {
                *send
            }
            Some(ProjectedKind::Interface(interface)) => interface.send,
            _ => false,
        }
    }
    pub(crate) fn canonical_native_type<'a>(&'a self, rust: &'a str) -> std::borrow::Cow<'a, str> {
        crate::rust_ir::rewrite_type_paths(rust, &self.native_owner_aliases)
    }

    pub(crate) fn owner_for_projected_type(
        &self,
        projected: &ProjectedType,
    ) -> Option<(String, String)> {
        let owner = projected_type_owner(projected)?;
        let preferred_name = match projected {
            ProjectedType::Foreign { name, .. } => Some(name.as_str()),
            _ => None,
        };
        let items = || {
            self.dependencies
                .iter()
                .flat_map(|dependency| &dependency.items)
        };
        let name_rank =
            |item: &&ProjectedItem| preferred_name.is_some_and(|name| item.name != name);
        // An advertised source slot always wins over a canonical equivalent.
        // Do not parse and rewrite every other Rust path when it exists.
        items()
            .filter(|item| projected_owner_path_matches(&item.rust_path, owner))
            .min_by_key(name_rank)
            .or_else(|| {
                let canonical_owner = self.canonical_native_type(owner);
                items()
                    .filter(|item| {
                        projected_owner_path_matches(
                            &self.canonical_native_type(&item.rust_path),
                            &canonical_owner,
                        )
                    })
                    .min_by_key(name_rank)
            })
            .map(|item| (item.namespace.clone(), item.name.clone()))
    }

    pub(crate) fn borrowed_scope_owner(&self, owned: &ProjectedType) -> Option<(String, String)> {
        if !matches!(owned, ProjectedType::Optional(_)) {
            return self.owner_for_projected_type(owned);
        }
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .find(|item| item.name == "borrowed-option" && item.rust_path == "std::option::Option")
            .map(|item| (item.namespace.clone(), item.name.clone()))
    }

    #[must_use]
    pub fn foreign_rust_path(&self, namespace: &str, name: &str) -> Option<&str> {
        self.item(namespace, name)
            .filter(|item| {
                matches!(
                    item.kind,
                    ProjectedKind::ForeignType { .. }
                        | ProjectedKind::Interface(_)
                        | ProjectedKind::Enum { .. }
                )
            })
            .map(|item| item.rust_path.as_str())
    }

    #[must_use]
    pub fn method(
        &self,
        namespace: &str,
        type_name: &str,
        method_name: &str,
        is_static: bool,
    ) -> Option<&ProjectedFunction> {
        self.method_for_native(namespace, type_name, None, method_name, is_static, false)
    }

    pub(crate) fn method_for_native(
        &self,
        namespace: &str,
        type_name: &str,
        native_projection: Option<&str>,
        method_name: &str,
        is_static: bool,
        is_unsafe: bool,
    ) -> Option<&ProjectedFunction> {
        self.native_method_slot(
            namespace,
            type_name,
            native_projection,
            method_name,
            is_static,
            is_unsafe,
        )
        .map(|(function, _)| function)
    }

    // Select the caller-visible declaration slot, not its executable ABI.
    // Protocol slots also identify whether Rust supplies the default body.
    fn native_method_slot(
        &self,
        namespace: &str,
        type_name: &str,
        native_projection: Option<&str>,
        method_name: &str,
        is_static: bool,
        is_unsafe: bool,
    ) -> Option<(&ProjectedFunction, Option<bool>)> {
        let rust_path =
            native_projection.or_else(|| self.foreign_rust_path(namespace, type_name))?;
        let base_rust_path = rust_path
            .split_once('<')
            .map_or(rust_path, |(base, _)| base);
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .find(|item| {
                item.namespace == namespace
                    && item.name == type_name
                    && (item
                        .rust_path
                        .split_once('<')
                        .map_or(item.rust_path.as_str(), |(base, _)| base)
                        == base_rust_path
                        || Self::unqualified_rust_type(&item.rust_path)
                            == Self::unqualified_rust_type(rust_path)
                        || projected_owner_path_matches(
                            &self.canonical_native_type(&item.rust_path),
                            &self.canonical_native_type(base_rust_path),
                        )
                        || self.native_alias_constructor_matches(&item.rust_path, rust_path))
            })
            .and_then(|item| match &item.kind {
                ProjectedKind::ForeignType {
                    methods,
                    static_methods,
                    ..
                }
                | ProjectedKind::Enum {
                    methods,
                    static_methods,
                    ..
                } => {
                    let candidates = if is_static { static_methods } else { methods };
                    candidates
                        .iter()
                        .find(|method| {
                            method.name == method_name
                                && method.is_unsafe == is_unsafe
                                && native_projection.is_none_or(|owner| {
                                    method.native_owner.as_deref().is_none_or(|native| {
                                        let native =
                                            native.split_once('<').map_or(native, |(base, _)| base);
                                        let owner =
                                            owner.split_once('<').map_or(owner, |(base, _)| base);
                                        Self::unqualified_rust_type(native)
                                        == Self::unqualified_rust_type(owner)
                                        || crate::rust_ir::rust_type_constructors_match(
                                            &self.canonical_native_type(native),
                                            &self.canonical_native_type(owner),
                                        )
                                        || self.native_alias_constructor_matches(native, owner)
                                        // A fixed native path can target a different
                                        // constructor after proven receiver forwarding.
                                        // Same-constructor specializations still need
                                        // the owner match above.
                                        || (method.native_path.is_some()
                                            && !crate::rust_ir::rust_type_constructors_match(
                                                &self.canonical_native_type(native),
                                                &self.canonical_native_type(&item.rust_path),
                                            ))
                                    })
                                })
                        })
                        .map(|method| (method, None))
                }
                ProjectedKind::Interface(interface) if !is_static => interface
                    .methods
                    .iter()
                    .find(|method| {
                        method.function.name == method_name
                            && method.function.is_unsafe == is_unsafe
                    })
                    .map(|method| (&method.function, Some(method.provided))),
                _ => None,
            })
    }

    pub(crate) fn constant_for_native(
        &self,
        namespace: &str,
        type_name: &str,
        native_projection: Option<&str>,
        constant_name: &str,
    ) -> Option<&ProjectedConstant> {
        let rust_path =
            native_projection.or_else(|| self.foreign_rust_path(namespace, type_name))?;
        let base_rust_path = rust_path
            .split_once('<')
            .map_or(rust_path, |(base, _)| base);
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .find(|item| {
                item.namespace == namespace
                    && item.name == type_name
                    && (Self::unqualified_rust_type(&item.rust_path)
                        == Self::unqualified_rust_type(rust_path)
                        || projected_owner_path_matches(&item.rust_path, base_rust_path))
            })
            .and_then(|item| match &item.kind {
                ProjectedKind::ForeignType { constants, .. }
                | ProjectedKind::Enum { constants, .. } => constants
                    .iter()
                    .find(|constant| constant.name == constant_name),
                _ => None,
            })
    }

    fn unqualified_rust_type(rust_type: &str) -> String {
        let mut normalized = String::with_capacity(rust_type.len());
        let mut token_start = 0;
        for (index, character) in rust_type.char_indices() {
            if character.is_alphanumeric() || matches!(character, '_' | ':') {
                continue;
            }
            if token_start < index {
                normalized.push_str(rust_type[token_start..index].rsplit("::").next().unwrap());
            }
            normalized.push(character);
            token_start = index + character.len_utf8();
        }
        if token_start < rust_type.len() {
            normalized.push_str(rust_type[token_start..].rsplit("::").next().unwrap());
        }
        normalized
    }

    #[must_use]
    pub(crate) fn projected_error_identity(&self, rust_path: &str) -> Option<(&str, &str)> {
        if rust_path == terrane_ir_interop::errors::OPAQUE_ERROR {
            return None;
        }
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .find(|item| {
                item.rust_path == rust_path && self.item(&item.namespace, &item.name).is_some()
            })
            .map(|item| (item.namespace.as_str(), item.name.as_str()))
    }

    /// Native error identities are effect/catch descriptors, not value conformance.
    pub(crate) fn error_type_identities(&self) -> impl Iterator<Item = (&str, &str)> {
        let paths = self
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .flat_map(projected_item_functions)
            .flat_map(|function| {
                function.error.as_deref().into_iter().chain(
                    function
                        .conditional_factory
                        .iter()
                        .flat_map(|factory| &factory.awaitability)
                        .filter_map(|candidate| candidate.error.as_deref()),
                )
            })
            .collect::<BTreeSet<_>>();
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .filter(move |item| paths.contains(item.rust_path.as_str()))
            .map(|item| (item.namespace.as_str(), item.name.as_str()))
    }
    #[must_use]
    pub(crate) fn interface_method(
        &self,
        namespace: &str,
        type_name: &str,
        method_name: &str,
    ) -> Option<&ProjectedInterfaceMethod> {
        let item = self.item(namespace, type_name)?;
        let ProjectedKind::Interface(interface) = &item.kind else {
            return None;
        };
        interface
            .methods
            .iter()
            .find(|method| method.function.name == method_name)
    }

    #[must_use]
    pub(crate) fn foreign_owns_resource(&self, namespace: &str, name: &str) -> bool {
        if core_native::rust_type(namespace, name).is_some() {
            return name != "native-socket-address";
        }
        self.item(namespace, name).is_some_and(|item| {
            matches!(
                &item.kind,
                ProjectedKind::ForeignType {
                    methods, cloneable, ..
                } if !cloneable
                    && methods.iter().any(|method| {
                        method.is_async
                            || (method.receiver.is_some_and(Receiver::consumes)
                                && method.native_path.is_none())
                    })
            )
        })
    }

    #[must_use]
    pub(crate) fn foreign_is_cloneable(&self, namespace: &str, name: &str) -> Option<bool> {
        self.item(namespace, name)
            .and_then(|item| match &item.kind {
                ProjectedKind::ForeignType { cloneable, .. } => Some(*cloneable),
                _ => None,
            })
    }

    #[must_use]
    pub(crate) fn foreign_auto_traits(&self, namespace: &str, name: &str) -> Option<(bool, bool)> {
        self.item(namespace, name)
            .and_then(|item| match &item.kind {
                ProjectedKind::ForeignType { send, sync, .. } => Some((*send, *sync)),
                ProjectedKind::Interface(interface) => Some((interface.send, interface.sync)),
                ProjectedKind::Enum { .. } => Some((true, true)),
                ProjectedKind::Function(_) | ProjectedKind::Macro(_) => None,
            })
    }

    #[must_use]
    pub(crate) fn declined_method_reason(
        &self,
        namespace: &str,
        type_name: &str,

        method_name: &str,
    ) -> Option<&str> {
        let declined_path = self
            .foreign_rust_path(namespace, type_name)
            .map(|path| format!("{path}::{method_name}"));
        let suffix = format!("::{method_name}");
        Self::unique_declined_reason(&self.dependencies, declined_path.as_deref(), &suffix)
    }

    fn unique_declined_reason<'a>(
        dependencies: &'a [ProjectedDependency],
        exact_path: Option<&str>,
        suffix: &str,
    ) -> Option<&'a str> {
        let qualified_prefix = exact_path
            .and_then(|path| path.strip_suffix(suffix))
            .map(|owner| format!("<{owner} as "));
        let mut matches = dependencies
            .iter()
            .flat_map(|dependency| &dependency.declined)
            .filter(|item| match exact_path {
                Some(path) => {
                    item.rust_path == path
                        || qualified_prefix.as_ref().is_some_and(|prefix| {
                            item.rust_path.starts_with(prefix) && item.rust_path.ends_with(suffix)
                        })
                }
                None => item.rust_path.ends_with(suffix),
            })
            .map(|item| item.reason.as_str());
        let reason = matches.next()?;
        matches
            .all(|candidate| candidate == reason)
            .then_some(reason)
    }

    #[must_use]
    pub(crate) fn has_borrowed_async_method_named(&self, name: &str) -> bool {
        self.dependencies.iter().any(|dependency| {
            dependency.items.iter().any(|item| {
                matches!(&item.kind, ProjectedKind::ForeignType { methods, .. } if methods.iter().any(|method| {
                    method.name == name
                        && method.is_async
                        && matches!(
                            method.receiver,
                            Some(Receiver::Borrow | Receiver::MutableBorrow)
                        )
                }))
            })
        })
    }

    #[must_use]
    pub(crate) fn is_unit_variant(&self, item: &ProjectedItem) -> bool {
        self.dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .any(|candidate| {
                matches!(
                    candidate.kind,
                    ProjectedKind::Enum {
                        data_carrying: false,
                        ..
                    }
                ) && item
                    .rust_path
                    .starts_with(&format!("{}::", candidate.rust_path))
            })
    }
}

#[derive(Debug)]
pub struct ProjectionError {
    pub message: String,
}

impl std::fmt::Display for ProjectionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ProjectionError {}

impl From<terrane_rust_analysis::AnalysisError> for ProjectionError {
    fn from(error: terrane_rust_analysis::AnalysisError) -> Self {
        Self {
            message: error.message,
        }
    }
}

fn rustdoc_public_paths(document: &RustdocCrate) -> BTreeMap<Id, String> {
    terrane_rust_analysis::public_paths(document)
}

fn dependency_namespace(dependency: &RustDependency, path: &[String]) -> String {
    let modules = path
        .iter()
        .skip(1)
        .map(|segment| segment.to_lowercase().replace('_', "-"))
        .collect::<Vec<_>>();
    if modules.is_empty() {
        format!("/deps/{}", dependency.name.replace('_', "-"))
    } else {
        format!(
            "/deps/{}/{}",
            dependency.name.replace('_', "-"),
            modules.join("/")
        )
    }
}

#[must_use]
pub fn namespace_for_rust_path(dependency: &ProjectedDependency, rust_path: &str) -> String {
    let modules = rust_path.split("::").skip(1).collect::<Vec<_>>();
    let modules = &modules[..modules.len().saturating_sub(1)];
    if modules.is_empty() {
        format!("/deps/{}", dependency.name.replace('_', "-"))
    } else {
        format!(
            "/deps/{}/{}",
            dependency.name.replace('_', "-"),
            modules
                .iter()
                .map(|segment| segment.to_lowercase().replace('_', "-"))
                .collect::<Vec<_>>()
                .join("/")
        )
    }
}

fn io_error(context: &'static str) -> impl FnOnce(std::io::Error) -> ProjectionError {
    move |error| ProjectionError {
        message: format!("{context}: {error}"),
    }
}

#[cfg(test)]
#[path = "projection_tests.rs"]
mod tests;
