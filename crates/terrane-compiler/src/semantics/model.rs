use super::prelude::*;

pub const BOOTSTRAP_VERSION: &str = "2";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Visibility {
    Public,
    Protected,
    Private,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SymbolKind {
    Binding,
    Function,
    Macro,
    TypeDescriptor,
    Interface,
    Class,
    Trait,
    Enum,
    ErrorObject,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Symbol {
    pub identity: String,
    pub(crate) lowering_identity: Option<String>,
    pub name: String,
    pub namespace: String,
    pub visibility: Visibility,
    pub constant: bool,
    pub kind: SymbolKind,
    pub declaration_span: Option<Span>,
    pub binding_span: Option<Span>,
}

impl Symbol {
    #[must_use]
    pub(crate) fn compiler_identity(&self) -> &str {
        self.lowering_identity.as_deref().unwrap_or(&self.identity)
    }

    /// Returns this symbol's canonical descriptor identity when it denotes a descriptor.
    #[must_use]
    pub fn descriptor_identity(&self) -> Option<&str> {
        (self.kind == SymbolKind::TypeDescriptor).then_some(self.identity.as_str())
    }

    #[must_use]
    pub fn available_in_function_body(&self) -> bool {
        self.kind != SymbolKind::Binding || self.constant
    }
}

#[derive(Clone, Debug, Default)]
pub struct Namespace {
    pub symbols: BTreeMap<String, Symbol>,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "native trait proofs are independent capabilities, not mutually exclusive states"
)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct NativeTypeCapabilities {
    pub cloneable: bool,
    pub copyable: bool,
    pub send: bool,
    pub sync: bool,
}

type DescriptorPositions = BTreeMap<String, BTreeMap<String, Vec<(usize, usize)>>>;

#[derive(Clone, Debug)]
pub(super) struct DescriptorIndex {
    positions: DescriptorPositions,
    rust_names: std::sync::OnceLock<crate::lowering::helpers::ObjectNames>,
    pub(super) concrete_field_loan_classes: std::sync::OnceLock<std::sync::Arc<BTreeSet<Span>>>,
}

/// Observations from instantiating projected calls and checking native nominal bounds.
#[derive(Clone, Debug, Default)]
pub struct NativeProbeTelemetry {
    pub bound_evidence: Vec<crate::rust_interop::ProbeEvidence>,
    pub compiled_probe_count: usize,
    pub wall_time_ms: u128,
}

impl NativeProbeTelemetry {
    pub(super) fn record_bounds(&mut self, report: crate::rust_interop::ProbeReport) {
        self.record_execution(report.compiled_probe_count, report.wall_time_ms);
        self.bound_evidence.extend(report.evidence);
    }

    pub(super) fn record_execution(&mut self, compiled_probe_count: usize, wall_time_ms: u128) {
        self.compiled_probe_count = self
            .compiled_probe_count
            .saturating_add(compiled_probe_count);
        self.wall_time_ms = self.wall_time_ms.saturating_add(wall_time_ms);
    }
}

#[derive(Clone, Debug)]
pub struct SemanticPackage {
    pub identity: String,
    pub prelude: bool,
    pub reflection: crate::package::ReflectionProfile,
    pub executor: crate::package::ExecutorProfile,
    pub artifact: crate::package::ArtifactKind,
    pub(crate) execution_strategy: crate::execution::ExecutionStrategy,
    pub(crate) execution_requirements: crate::execution::ExecutionRequirements,
    pub profile: crate::package::CapabilityProfile,
    pub(crate) root: std::path::PathBuf,
    pub projection: std::sync::Arc<crate::rust_interop::projection::Projection>,
    pub native_probe_telemetry: NativeProbeTelemetry,
    pub(super) native_capabilities: BTreeMap<String, NativeTypeCapabilities>,
    pub namespaces: BTreeMap<String, Namespace>,
    /// Only partial source navigation can encounter unavailable wildcard exports.
    pub(super) unresolved_wildcards: BTreeSet<String>,
    pub prelude_bindings: BTreeMap<String, Symbol>,
    pub descriptor_constructs: BTreeMap<String, Symbol>,
    pub units: Vec<SemanticUnit>,
    // Keep the late-built indexes off the stack when moving semantic packages.
    pub(super) descriptor_index: Option<Box<DescriptorIndex>>,
    pub(crate) static_slots: std::sync::Arc<super::static_slots::StaticSlots>,
    pub(super) class_dispatch: std::sync::OnceLock<std::sync::Arc<super::objects::ClassDispatch>>,
    pub(super) aggregate_helper_loans:
        std::sync::OnceLock<std::sync::Arc<super::scoped_regions::HelperLoanSummaries>>,
    pub(super) binding_events: BTreeMap<(u32, usize, usize), Vec<BindingEvent>>,
    pub(super) metadata_constant_reads: BTreeMap<(u32, usize, usize), Span>,
    /// Ordered, typed modifier applications selected before region lowering.
    pub(crate) declaration_modifiers: BTreeMap<Span, Vec<super::modifiers::ResolvedModifier>>,
    pub(super) referenced_functions: BTreeSet<(u32, usize, usize)>,
    pub(super) import_warnings: Vec<Diagnostic>,
    pub bootstrap_version: &'static str,
}

impl SemanticPackage {
    pub(super) fn index_descriptors(&mut self) {
        let mut positions = DescriptorPositions::new();
        for (unit, source) in self.units.iter().enumerate() {
            for (index, descriptor) in source.descriptors.iter().enumerate() {
                let names = positions
                    .entry(descriptor.identity.namespace.clone())
                    .or_default();
                names
                    .entry(descriptor.identity.name.clone())
                    .or_default()
                    .push((unit, index));
            }
        }
        if let Some(index) = &mut self.descriptor_index {
            index.positions = positions;
            index.rust_names.take();
            index.concrete_field_loan_classes.take();
        } else {
            self.descriptor_index = Some(Box::new(DescriptorIndex {
                positions,
                rust_names: std::sync::OnceLock::new(),
                concrete_field_loan_classes: std::sync::OnceLock::new(),
            }));
        }
    }

    pub(crate) fn rust_object_names(&self) -> Option<&crate::lowering::helpers::ObjectNames> {
        let index = self.descriptor_index.as_ref()?;
        Some(
            index
                .rust_names
                .get_or_init(|| crate::lowering::helpers::ObjectNames::new(self)),
        )
    }

    pub(crate) fn find_nominal_descriptor(
        &self,
        identity: &ObjectIdentity,
        mut matches: impl FnMut(&DescriptorContract) -> bool,
    ) -> Option<&DescriptorContract> {
        self.find_descriptor_named(&identity.namespace, &identity.name, |descriptor| {
            descriptor.identity.is_unsafe == identity.is_unsafe && matches(descriptor)
        })
    }

    pub(super) fn find_descriptor_named(
        &self,
        namespace: &str,
        name: &str,
        mut matches: impl FnMut(&DescriptorContract) -> bool,
    ) -> Option<&DescriptorContract> {
        let matches = |descriptor: &&DescriptorContract| {
            descriptor.identity.namespace == namespace
                && descriptor.identity.name == name
                && matches(descriptor)
        };
        if let Some(index) = &self.descriptor_index {
            index
                .positions
                .get(namespace)?
                .get(name)?
                .iter()
                .map(|&(unit, index)| &self.units[unit].descriptors[index])
                .find(matches)
        } else {
            // Declaration preparation itself occasionally queries a partial inventory.
            self.units
                .iter()
                .flat_map(|unit| &unit.descriptors)
                .find(matches)
        }
    }

    /// Canonical authored declarations, ordered by source unit and declaration span.
    pub fn declarations(&self) -> impl Iterator<Item = &DeclarationMetadata> {
        self.units
            .iter()
            .flat_map(|unit| unit.declaration_metadata.iter())
    }

    /// Finds metadata by either the declaration's full span or its declared-name span.
    #[must_use]
    pub fn declaration_at(&self, span: Span) -> Option<&DeclarationMetadata> {
        self.declarations().find(|declaration| {
            (declaration.origin.file == span.file
                && declaration.origin.start == span.start
                && declaration.origin.end == span.end)
                || (declaration.span.file == span.file
                    && declaration.span.start == span.start
                    && declaration.span.end == span.end)
        })
    }

    pub(crate) fn into_consumer_declarations(
        self,
        library_files: &BTreeSet<u32>,
    ) -> Vec<DeclarationMetadata> {
        let mut declarations: Vec<_> = self
            .units
            .into_iter()
            .flat_map(|unit| unit.declaration_metadata)
            .collect();
        if !library_files.is_empty() {
            let visibility = InheritanceVisibility::new(
                &self.namespaces,
                declarations
                    .iter()
                    .filter(|record| library_files.contains(&record.span.file)),
            );
            for record in &mut declarations {
                visibility.narrow(record, |file| library_files.contains(&file));
            }
        }
        declarations
    }

    /// Builds the public source-independent declaration interface.
    #[must_use]
    pub fn declaration_interface(&self) -> DeclarationInterface {
        let authored_files = self
            .units
            .iter()
            .filter(|unit| !unit.bundled)
            .map(|unit| unit.source.id())
            .collect::<BTreeSet<_>>();
        let private_declarations = self
            .declarations()
            .filter(|declaration| declaration.visibility != "public")
            .map(|declaration| declaration.identity.as_str())
            .collect::<BTreeSet<_>>();
        let public_roots = self
            .namespaces
            .values()
            .flat_map(|namespace| namespace.symbols.values())
            .filter(|symbol| {
                symbol.visibility == Visibility::Public
                    && symbol
                        .declaration_span
                        .is_some_and(|span| authored_files.contains(&span.file))
            })
            .map(|symbol| symbol.identity.as_str())
            .collect::<BTreeSet<_>>();
        let mut declarations = self
            .declarations()
            .filter(|declaration| {
                let mut scope = declaration.identity.as_str();
                let mut published = false;
                loop {
                    if private_declarations.contains(scope) {
                        return false;
                    }
                    published |= public_roots.contains(scope);
                    let Some((parent, _)) = scope.rsplit_once("::") else {
                        break;
                    };
                    scope = parent;
                }
                published
            })
            .cloned()
            .collect::<Vec<_>>();
        declarations.sort_by(|left, right| {
            (&left.span.path, left.span.start, left.span.end).cmp(&(
                &right.span.path,
                right.span.start,
                right.span.end,
            ))
        });
        let visibility = InheritanceVisibility::new(
            &self.namespaces,
            self.declarations()
                .filter(|record| authored_files.contains(&record.span.file)),
        );
        for declaration in &mut declarations {
            declaration.narrow_exported_fields();
            visibility.narrow(declaration, |_| true);
        }
        let mut sources = BTreeMap::new();
        for declaration in &declarations {
            let mut include = |span: &MetadataSpan| {
                if let Some(unit) = self.units.iter().find(|unit| unit.source.id() == span.file) {
                    sources.insert(span.file, unit.source_path.clone());
                }
            };
            include(&declaration.span);
            include(&declaration.origin);
            for annotation in &declaration.annotations {
                include(&annotation.span);
            }
            if let Some(signature) = &declaration.signature {
                for origin in signature["parameters"].as_array().into_iter().flatten() {
                    if let Ok(origin) =
                        serde_json::from_value::<MetadataSpan>(origin["origin"].clone())
                    {
                        include(&origin);
                    }
                }
            }
            for field in &declaration.fields {
                if let Ok(origin) = serde_json::from_value::<MetadataSpan>(field["origin"].clone())
                {
                    include(&origin);
                }
            }
        }
        DeclarationInterface::new(self.identity.clone(), declarations, sources)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ElementType(Box<ValueType>);

impl ElementType {
    pub(crate) fn new(value_type: ValueType) -> Self {
        Self(Box::new(value_type))
    }

    pub(crate) fn value_type(&self) -> ValueType {
        self.0.as_ref().clone()
    }

    pub(crate) fn value_type_ref(&self) -> &ValueType {
        self.0.as_ref()
    }

    pub(super) fn value_type_mut(&mut self) -> &mut ValueType {
        self.0.as_mut()
    }

    pub(super) fn scalar(&self) -> Option<ScalarType> {
        match self.0.as_ref() {
            ValueType::Scalar(scalar) => Some(*scalar),
            _ => None,
        }
    }
}

impl std::fmt::Display for ElementType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ReferenceProjection {
    Field(String),
    Element,
    CallResult,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReferenceAuthority {
    ReadOnly,
    Exclusive,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReferenceProvenance {
    pub owner: Span,
    pub authority: ReferenceAuthority,
    pub external_lender: bool,
    pub lender_parameter: Option<Span>,
    pub parent_observer: Option<Span>,
    pub path: Vec<ReferenceProjection>,
    pub lifetime_end: Option<Span>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ReferenceAssignmentProvenance {
    pub assignment: Span,
    pub provenance: ReferenceProvenance,
}

// This consumes unit-classified identity facts; the package-level objects helper
// derives its facts from projection capabilities. Keep those policies distinct
// while preserving the same shared-handle recursion boundary in both.
pub(crate) fn value_type_contains_nonclone_foreign(
    unit: &SemanticUnit,
    value_type: &ValueType,
) -> bool {
    match value_type {
        ValueType::Object(identity) => {
            unit.nonclone_foreign_objects.contains(identity)
                || unit
                    .nonclone_foreign_objects
                    .range::<ObjectIdentity, _>((
                        std::ops::Bound::Unbounded,
                        std::ops::Bound::Included(identity),
                    ))
                    .next_back()
                    .is_some_and(|base| {
                        base.namespace == identity.namespace
                            && base.name == identity.name
                            && base.application_key == identity.application_key
                            && base.native_projection.is_none()
                    })
        }
        ValueType::Optional(inner) => value_type_contains_nonclone_foreign(unit, inner),
        ValueType::Union(arms) => arms
            .iter()
            .any(|arm| value_type_contains_nonclone_foreign(unit, arm)),
        ValueType::Iterator(item)
        | ValueType::IterationStep(item)
        | ValueType::List(item)
        | ValueType::Set(item)
        | ValueType::Tuple(item, _)
        | ValueType::UnorderedSet(item)
        | ValueType::Task(item, _)
        | ValueType::ScopedTask(item, _)
        | ValueType::TaskOutcome(item)
        | ValueType::TaskGroup(item)
        | ValueType::ChannelReceiveOutcome(item)
        | ValueType::ChannelSendOutcome(item)
        | ValueType::Reference(item) => {
            value_type_contains_nonclone_foreign(unit, item.value_type_ref())
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            value_type_contains_nonclone_foreign(unit, key.value_type_ref())
                || value_type_contains_nonclone_foreign(unit, value.value_type_ref())
        }
        // A shared reference copies its owner handle, not the native referent.
        _ => false,
    }
}

pub(super) fn iterable_item_type(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value_type: ValueType,
) -> Result<ValueType, (&'static str, &'static str, Option<Span>)> {
    if super::collections::implicitly_borrows_iteration(package, &value_type) {
        return iterable_item_type_in_mode(unit, value_type, true)
            .map(|item| ValueType::Reference(ElementType::new(item)));
    }
    iterable_item_type_in_mode(unit, value_type, false)
}

#[expect(
    clippy::too_many_lines,
    reason = "One closed iterable inventory maps source types to item types and diagnostics"
)]
fn iterable_item_type_in_mode(
    unit: &SemanticUnit,
    value_type: ValueType,
    borrowed_items: bool,
) -> Result<ValueType, (&'static str, &'static str, Option<Span>)> {
    if !matches!(
        value_type,
        ValueType::Object(_)
            | ValueType::Reference(_)
            | ValueType::MutableReference(_)
            | ValueType::Union(_)
    ) && !descriptor_has_member(unit, &value_type, "iterator")
    {
        return Err((
            "T0016",
            "collection iteration requires an iterable value",
            None,
        ));
    }
    match value_type {
        ValueType::Union(arms) => {
            let mut items = arms
                .into_iter()
                .map(|arm| iterable_item_type_in_mode(unit, arm, borrowed_items))
                .collect::<Result<Vec<_>, _>>()?;
            items.sort_by_key(|item| format!("{item:?}"));
            items.dedup();
            Ok(if items.len() == 1 {
                items.pop().expect("one iteration item")
            } else {
                ValueType::Union(items)
            })
        }
        ValueType::Scalar(ScalarType::String)
        | ValueType::StringList
        | ValueType::StringView(TextUnit::Scalars | TextUnit::Graphemes) => {
            Ok(ValueType::Scalar(ScalarType::String))
        }
        ValueType::TextRangeList => Ok(ValueType::TextRange),
        ValueType::Scalar(ScalarType::Bytes) | ValueType::StringView(TextUnit::Bytes) => {
            Ok(ValueType::Scalar(ScalarType::Uint8))
        }
        ValueType::List(item)
            if !borrowed_items
                && value_type_contains_nonclone_foreign(unit, item.value_type_ref()) =>
        {
            Err((
                "T0135",
                "persistent list iteration cannot consume an item containing a non-Clone projected foreign value (`collections/consume-non-clone-foreign-items`)",
                None,
            ))
        }
        ValueType::Iterator(item)
        | ValueType::List(item)
        | ValueType::Set(item)
        | ValueType::UnorderedSet(item)
        | ValueType::Tuple(item, _) => Ok(item.value_type()),
        ValueType::Map(key, value) | ValueType::UnorderedMap(key, value) => {
            Ok(ValueType::Entry(key, value))
        }
        ValueType::Range => Ok(ValueType::Scalar(ScalarType::Int)),
        ValueType::Reference(item) | ValueType::MutableReference(item) => {
            iterable_item_type_in_mode(unit, item.value_type(), true)
                .map(|item| ValueType::Reference(ElementType::new(item)))
        }
        ValueType::Object(identity) => {
            let iterator =
                super::member_inference::descriptor_protocol_method(unit, &identity, "iterator")
                    .ok_or((
                        "T0016",
                        "source iterable must define a non-static `iterator` method",
                        None,
                    ))?;
            if iterator.is_async
                || iterator.throws
                || iterator.written_invocation_mode != InvocationMode::Shared
                || !iterator.parameters.is_empty()
            {
                return Err((
                    "T0016",
                    "source iterable `iterator` must be synchronous, non-throwing, non-mutating, and parameterless",
                    Some(iterator.span),
                ));
            }
            match iterator.return_type.as_ref() {
                Some(ValueType::Iterator(item)) => Ok(item.value_type()),
                Some(ValueType::Object(iterator_identity)) => {
                    let next = super::member_inference::descriptor_protocol_method(
                        unit,
                        iterator_identity,
                        "next",
                    )
                    .ok_or((
                        "T0016",
                        "source iterator must define a non-static `next` method",
                        Some(iterator.span),
                    ))?;
                    if next.is_async || next.throws || !next.parameters.is_empty() {
                        return Err((
                            "T0016",
                            "source iterator `next` must be synchronous, non-throwing, and parameterless",
                            Some(next.span),
                        ));
                    }
                    match next.return_type.as_ref() {
                        Some(ValueType::IterationStep(item)) => Ok(item.value_type()),
                        _ => Err((
                            "T0016",
                            "source iterator `next` must return `iteration-step of T`",
                            Some(next.span),
                        )),
                    }
                }
                _ => Err((
                    "T0016",
                    "source iterable `iterator` must return a built-in iterator or source iterator object",
                    Some(iterator.span),
                )),
            }
        }
        _ => Err((
            "T0016",
            "collection iteration requires an iterable value",
            None,
        )),
    }
}

pub(super) fn iteration_target_bindings(
    unit: &SemanticUnit,
    target: &SyntaxNode,
    visible_from: usize,
    scope: Span,
    item_type: ValueType,
) -> Result<Vec<TypedBinding>, SemanticFailure> {
    let binding = |name: &SyntaxNode, value_type| TypedBinding {
        name: node_text(&unit.source, name).to_owned(),
        span: name.span,
        visible_from,
        scope: Some(scope),
        value_type,
        destination_arms: Vec::new(),
        storage_type: None,
        mutable: false,
    };
    match (target.children.as_slice(), item_type) {
        ([name], item_type) => Ok(vec![binding(name, item_type)]),
        ([key_name, value_name], ValueType::Entry(key, value)) => Ok(vec![
            binding(key_name, key.value_type()),
            binding(value_name, value.value_type()),
        ]),
        ([_, _], other) => Err(failure(
            &unit.source,
            "T0016",
            format!(
                "`key, value` iteration destructuring requires an `entry` item, found `{other}`"
            ),
            target.span,
        )),
        (names, ValueType::Entry(_, _)) => Err(failure(
            &unit.source,
            "T0016",
            format!(
                "entry iteration requires one target or exactly two destructuring targets, found {}",
                names.len()
            ),
            target.span,
        )),
        (names, other) => Err(failure(
            &unit.source,
            "T0016",
            format!(
                "iteration item of type `{other}` does not support {}-target destructuring",
                names.len()
            ),
            target.span,
        )),
    }
}

mod object_identity;
pub(crate) use object_identity::shares_value_payload;
pub use object_identity::{ObjectIdentity, ObjectIdentityData};

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct CallableModes {
    pub written: InvocationMode,
    pub exact: InvocationMode,
}

impl CallableModes {
    pub(crate) fn shared() -> Self {
        Self {
            written: InvocationMode::Shared,
            exact: InvocationMode::Shared,
        }
    }

    pub(crate) fn from_contract(contract: &FunctionContract) -> Self {
        Self {
            written: contract.written_invocation_mode,
            exact: contract.exact_invocation_mode,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct CallableEffects {
    pub modes: CallableModes,
    pub upper_bound: Option<Box<ValueType>>,
    pub escaping: BTreeSet<String>,
    /// This callable's environment contains a lexically borrowed reference.
    pub borrowed_environment: bool,
    /// Source analysis only. An absent summary must not change the serialized
    /// native projection (including the hash of already cached projections).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) async_result_lenders: Option<Vec<usize>>,
    /// (Writer, lender) input pairs retained in the callable's Rust ABI.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) async_writer_lenders: Vec<(usize, usize)>,
}

impl CallableEffects {
    pub(crate) fn infallible() -> Self {
        Self {
            modes: CallableModes::shared(),
            upper_bound: None,
            escaping: BTreeSet::new(),
            borrowed_environment: false,
            async_result_lenders: None,
            async_writer_lenders: Vec::new(),
        }
    }
    pub(crate) fn requires_throwing_abi(&self) -> bool {
        self.upper_bound.is_some() || !self.escaping.is_empty()
    }

    pub(crate) fn accepts_carrier(&self, mode: InvocationMode, throws: bool) -> bool {
        self.modes.written == mode && (!self.requires_throwing_abi() || throws)
    }

    /// Named carriers passed without a mode or throwing-ABI adapter.
    pub(crate) fn clones_named_carrier(&self) -> bool {
        self.modes.written != InvocationMode::Consuming && !self.borrowed_environment
    }

    pub(crate) fn clones_adapter_capture(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        mode: InvocationMode,
        actual: Option<&ValueType>,
    ) -> bool {
        mode != InvocationMode::Consuming
            && actual.is_none_or(|ty| value_type_is_cloneable(package, unit, ty))
    }

    /// A signature without a producer summary may lend from any loan-bearing
    /// input. This is also the ABI of an explicitly written callable type.
    pub(crate) fn invocation_result_lenders<'a>(
        &'a self,
        parameters: &[CallableParameterType],
        result: &ValueType,
        has_loans: impl Fn(&ValueType) -> bool,
    ) -> std::borrow::Cow<'a, [usize]> {
        if let Some(lenders) = &self.async_result_lenders {
            std::borrow::Cow::Borrowed(lenders)
        } else if has_loans(result) {
            std::borrow::Cow::Owned(
                parameters
                    .iter()
                    .enumerate()
                    .filter(|(_, parameter)| has_loans(parameter.value_type_ref()))
                    .map(|(index, _)| index)
                    .collect(),
            )
        } else {
            std::borrow::Cow::Borrowed(&[])
        }
    }

    pub(crate) fn possible_throwables(&self) -> BTreeSet<String> {
        match self.upper_bound.as_deref() {
            Some(ValueType::Object(identity)) => BTreeSet::from([identity.qualified_base()]),
            Some(ValueType::TypeParameter(_)) => {
                BTreeSet::from(["/core/errors::throwable".to_owned()])
            }
            Some(_) => unreachable!("callable throwable upper bound must be an object"),
            None => self.escaping.clone(),
        }
    }

    pub(crate) fn from_contract(contract: &FunctionContract) -> Self {
        let upper_bound = match contract.thrown_types.as_slice() {
            [] => None,
            [bound] => Some(Box::new(bound.clone())),
            _ => unreachable!("function declarations admit at most one throwable upper bound"),
        };
        Self {
            modes: CallableModes::from_contract(contract),
            upper_bound,
            escaping: contract.escaping_throwables.clone(),
            borrowed_environment: false,
            async_result_lenders: contract.async_result_lenders.clone(),
            async_writer_lenders: contract.async_writer_lenders.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum TaskTransferability {
    Local,
    /// The projected Rust future is required to be `Send`; generated Rust compilation proves it.
    RustProven,
    Transferable,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct CallableParameterType {
    value_type: ElementType,
    variadic: bool,
    pub(super) requires_mutable_reference: bool,
}

impl CallableParameterType {
    pub(crate) fn fixed(value_type: ElementType) -> Self {
        Self {
            value_type,
            variadic: false,
            requires_mutable_reference: false,
        }
    }

    pub(crate) fn variadic(value_type: ElementType) -> Self {
        Self {
            value_type,
            variadic: true,
            requires_mutable_reference: false,
        }
    }

    pub(crate) fn value_type(&self) -> ValueType {
        self.value_type.value_type()
    }

    pub(crate) fn value_type_ref(&self) -> &ValueType {
        self.value_type.value_type_ref()
    }

    pub(super) fn value_type_mut(&mut self) -> &mut ValueType {
        self.value_type.value_type_mut()
    }

    pub(crate) fn element_type(&self) -> ElementType {
        self.value_type.clone()
    }

    pub(crate) fn with_element_type(&self, value_type: ElementType) -> Self {
        Self {
            value_type,
            variadic: self.variadic,
            requires_mutable_reference: self.requires_mutable_reference,
        }
    }

    pub(crate) fn is_variadic(&self) -> bool {
        self.variadic
    }

    pub(crate) fn requires_mutable_reference(&self) -> bool {
        self.requires_mutable_reference
            || matches!(
                self.value_type.value_type_ref(),
                ValueType::MutableReference(_)
            )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum ValueType {
    Scalar(ScalarType),
    /// Canonically ordered alternatives produced by control-flow joins.
    Union(Vec<ValueType>),
    Optional(Box<ValueType>),
    OverflowResult(ScalarType),
    DivRemResult(ScalarType),
    FloatDecomposition(ScalarType),
    StringView(TextUnit),
    StringList,
    TextRange,
    TextRangeView(TextUnit),
    TextRangeList,
    Iterator(ElementType),
    IterationStep(ElementType),
    IterationEnd,
    AsyncIterationStep(ElementType),
    AsyncSinkOutcome,
    ProjectedGeneric(String),
    /// A lexically bound authored source type parameter; distinct from projected Rust generics.
    TypeParameter(String),
    InlineRust,
    InvocationScopedNative {
        rust_type: String,
        concrete: bool,
        family: ObjectIdentity,
        lifetimes: Vec<String>,
        expression_scoped: bool,
        region: Option<(u32, usize, usize)>,
    },
    ChannelPair(ElementType),
    ChannelSender(ElementType),
    ChannelReceiver(ElementType),
    ChannelSendOutcome(ElementType),
    ChannelReceiveOutcome(ElementType),
    ChannelOverflowPolicy,
    DocumentDecodeOutcome(ElementType),
    DocumentDiagnostic,
    List(ElementType),
    Map(ElementType, ElementType),
    Set(ElementType),
    Tuple(ElementType, Option<usize>),
    Range,
    Entry(ElementType, ElementType),
    UnorderedMap(ElementType, ElementType),
    UnorderedSet(ElementType),
    Encoding,
    Function(Vec<CallableParameterType>, ElementType, CallableEffects),
    AsyncFunction(
        Vec<CallableParameterType>,
        ElementType,
        TaskTransferability,
        CallableEffects,
    ),
    Descriptor(String),
    Task(ElementType, TaskTransferability),
    ScopedTask(ElementType, TaskTransferability),
    TaskGroup(ElementType),
    TaskScope,
    TaskOutcome(ElementType),
    FilesystemAuthority,
    PlatformFilesystemResult,
    PlatformStreamHandle,
    PlatformOpenResult,
    PlatformReadResult,
    PlatformWriteResult,
    PlatformUnitResult,
    PlatformDataResult,
    PlatformUrlResult,
    ProjectedAssociated,
    PlatformCapability,
    PlatformResourceHandle,
    PlatformResult,
    PlatformTemporaryPath,
    RegexPattern,
    RegexOutcome(ElementType),
    RegexCaptures,
    Object(ObjectIdentity),
    Reference(ElementType),
    MutableReference(ElementType),
    SharedReference(ElementType),
}

impl ValueType {
    /// Classifies the native ABI from canonical semantic identity, not an import alias.
    /// `/deps/` is compiler-owned (authored declarations are rejected with S2017);
    /// closed native applications can instead carry their explicit projection identity.
    /// Keep this usable during inference, before a complete package is available.
    pub(crate) fn is_mutable_native_reference_target(&self) -> bool {
        match self {
            Self::Object(identity) => {
                identity.native_projection.is_some() || identity.namespace.starts_with("/deps/")
            }
            Self::Optional(inner) => inner.is_mutable_native_reference_target(),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CanonicalDefault {
    BoolFalse,
    AdaptiveIntegerZero,
    FixedIntegerZero,
    Float32Zero,
    Float64Zero,
    EmptyString,
    EmptyBytes,
    AbsentOptional,
    EmptyList,
    EmptyMap,
    EmptySet,
    EmptyUnorderedMap,
    EmptyUnorderedSet,
}

impl ValueType {
    pub(super) fn reference_authority(&self) -> Option<ReferenceAuthority> {
        match self {
            Self::Reference(_) => Some(ReferenceAuthority::ReadOnly),
            Self::MutableReference(_) => Some(ReferenceAuthority::Exclusive),
            _ => None,
        }
    }

    pub(crate) fn is_ordinary_reference(&self) -> bool {
        self.reference_authority().is_some()
    }

    pub(super) fn is_reference(&self) -> bool {
        self.is_ordinary_reference() || matches!(self, Self::SharedReference(_))
    }
}

pub(crate) fn canonical_default(value_type: &ValueType) -> Option<CanonicalDefault> {
    match value_type {
        ValueType::Scalar(scalar) => match scalar {
            ScalarType::Bool => Some(CanonicalDefault::BoolFalse),
            ScalarType::Int => Some(CanonicalDefault::AdaptiveIntegerZero),
            ScalarType::Int8
            | ScalarType::Int16
            | ScalarType::Int32
            | ScalarType::Int64
            | ScalarType::Int128
            | ScalarType::Uint8
            | ScalarType::Uint16
            | ScalarType::Uint32
            | ScalarType::Uint64
            | ScalarType::Uint128 => Some(CanonicalDefault::FixedIntegerZero),
            ScalarType::Float32 => Some(CanonicalDefault::Float32Zero),
            ScalarType::Float64 => Some(CanonicalDefault::Float64Zero),
            ScalarType::String => Some(CanonicalDefault::EmptyString),
            ScalarType::Bytes => Some(CanonicalDefault::EmptyBytes),
            ScalarType::None => None,
        },
        ValueType::Optional(_) => Some(CanonicalDefault::AbsentOptional),
        ValueType::List(_) => Some(CanonicalDefault::EmptyList),
        ValueType::Map(_, _) => Some(CanonicalDefault::EmptyMap),
        ValueType::Set(_) => Some(CanonicalDefault::EmptySet),
        ValueType::UnorderedMap(_, _) => Some(CanonicalDefault::EmptyUnorderedMap),
        ValueType::UnorderedSet(_) => Some(CanonicalDefault::EmptyUnorderedSet),
        ValueType::Union(_)
        | ValueType::OverflowResult(_)
        | ValueType::DivRemResult(_)
        | ValueType::FloatDecomposition(_)
        | ValueType::StringView(_)
        | ValueType::StringList
        | ValueType::TextRange
        | ValueType::TextRangeView(_)
        | ValueType::TextRangeList
        | ValueType::Iterator(_)
        | ValueType::IterationStep(_)
        | ValueType::IterationEnd
        | ValueType::AsyncIterationStep(_)
        | ValueType::AsyncSinkOutcome
        | ValueType::ChannelPair(_)
        | ValueType::ChannelSender(_)
        | ValueType::ChannelReceiver(_)
        | ValueType::ChannelSendOutcome(_)
        | ValueType::ChannelReceiveOutcome(_)
        | ValueType::ChannelOverflowPolicy
        | ValueType::DocumentDecodeOutcome(_)
        | ValueType::DocumentDiagnostic
        | ValueType::Tuple(_, _)
        | ValueType::Range
        | ValueType::Entry(_, _)
        | ValueType::Encoding
        | ValueType::Function(..)
        | ValueType::AsyncFunction(..)
        | ValueType::Descriptor(_)
        | ValueType::Task(_, _)
        | ValueType::ScopedTask(_, _)
        | ValueType::TaskGroup(_)
        | ValueType::TaskScope
        | ValueType::TaskOutcome(_)
        | ValueType::FilesystemAuthority
        | ValueType::PlatformFilesystemResult
        | ValueType::PlatformStreamHandle
        | ValueType::PlatformOpenResult
        | ValueType::PlatformReadResult
        | ValueType::PlatformWriteResult
        | ValueType::PlatformUnitResult
        | ValueType::PlatformDataResult
        | ValueType::PlatformUrlResult
        | ValueType::ProjectedAssociated
        | ValueType::ProjectedGeneric(_)
        | ValueType::TypeParameter(_)
        | ValueType::InvocationScopedNative { .. }
        | ValueType::InlineRust
        | ValueType::PlatformCapability
        | ValueType::PlatformResourceHandle
        | ValueType::PlatformResult
        | ValueType::PlatformTemporaryPath
        | ValueType::RegexPattern
        | ValueType::RegexOutcome(_)
        | ValueType::RegexCaptures
        | ValueType::Object(_)
        | ValueType::Reference(_)
        | ValueType::MutableReference(_)
        | ValueType::SharedReference(_) => None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum TextUnit {
    Bytes,
    Scalars,
    Graphemes,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StringFamily {
    Trim,
    Contains,
    Find,
    Upper,
    Lower,
    Normalise,
    CaseFold,
    Split,
    Replace,
    Encode,
    Decode,
}

impl StringFamily {
    pub(crate) const fn source_name(self) -> &'static str {
        match self {
            Self::Trim => "trim",
            Self::Contains => "contains",
            Self::Find => "find",
            Self::Upper => "upper",
            Self::Lower => "lower",
            Self::Normalise => "normalise",
            Self::CaseFold => "case-fold",
            Self::Split => "split",
            Self::Replace => "replace",
            Self::Encode => "encode",
            Self::Decode => "decode",
        }
    }

    pub(super) const fn has_children(self) -> bool {
        matches!(
            self,
            Self::Trim | Self::Contains | Self::Find | Self::Normalise | Self::Upper | Self::Lower
        )
    }

    pub(super) fn from_source_name(name: &str) -> Option<Self> {
        match name {
            "trim" => Some(Self::Trim),
            "contains" => Some(Self::Contains),
            "find" => Some(Self::Find),
            "upper" => Some(Self::Upper),
            "lower" => Some(Self::Lower),
            "normalise" => Some(Self::Normalise),
            "case-fold" => Some(Self::CaseFold),
            "split" => Some(Self::Split),
            "replace" => Some(Self::Replace),
            "encode" => Some(Self::Encode),
            "decode" => Some(Self::Decode),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StringCallSelection {
    pub receiver: Span,
    pub family: StringFamily,
    pub child: String,
}

impl std::fmt::Display for ValueType {
    #[expect(
        clippy::too_many_lines,
        reason = "the closed semantic value-type enum has one exhaustive source-name mapping"
    )]
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Scalar(ty) => ty.fmt(formatter),
            Self::TypeParameter(name) => formatter.write_str(name),
            Self::Optional(inner) => write!(formatter, "{inner}|none"),
            Self::Union(arms) => {
                for (index, arm) in arms.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str("|")?;
                    }
                    arm.fmt(formatter)?;
                }
                Ok(())
            }
            Self::OverflowResult(ty) => write!(formatter, "overflow-result of {ty}"),
            Self::DivRemResult(ty) => write!(formatter, "div-rem-result of {ty}"),
            Self::FloatDecomposition(ty) => {
                write!(formatter, "float-decomposition of {ty}")
            }
            Self::StringView(TextUnit::Bytes) => formatter.write_str("string.bytes"),
            Self::StringView(TextUnit::Scalars) => formatter.write_str("string.scalars"),
            Self::StringView(TextUnit::Graphemes) => formatter.write_str("string.graphemes"),
            Self::StringList => formatter.write_str("list of string"),
            Self::TextRange => formatter.write_str("text-range"),
            Self::TextRangeView(TextUnit::Bytes) => formatter.write_str("text-range.bytes"),
            Self::TextRangeView(TextUnit::Scalars) => formatter.write_str("text-range.scalars"),
            Self::TextRangeView(TextUnit::Graphemes) => formatter.write_str("text-range.graphemes"),
            Self::TextRangeList => formatter.write_str("list of text-range"),
            Self::Iterator(item) => write!(formatter, "iterator of {}", item.value_type()),
            Self::IterationStep(item) => {
                write!(formatter, "iteration-step of {}", item.value_type())
            }
            Self::IterationEnd => formatter.write_str("iteration-step.end"),
            Self::AsyncIterationStep(item) => {
                write!(formatter, "async-iteration-step of {}", item.value_type())
            }
            Self::AsyncSinkOutcome => formatter.write_str("async-sink-outcome"),
            Self::ChannelPair(item) => write!(formatter, "channel-pair of {}", item.value_type()),
            Self::ChannelSender(item) => {
                write!(formatter, "channel-sender of {}", item.value_type())
            }
            Self::ChannelReceiver(item) => {
                write!(formatter, "channel-receiver of {}", item.value_type())
            }
            Self::ChannelSendOutcome(item) => {
                write!(formatter, "channel-send-outcome of {}", item.value_type())
            }
            Self::ChannelReceiveOutcome(item) => {
                write!(
                    formatter,
                    "channel-receive-outcome of {}",
                    item.value_type()
                )
            }
            Self::InvocationScopedNative { family, .. } => family.fmt(formatter),
            Self::ProjectedAssociated => formatter.write_str("host-projected-associated"),
            Self::InlineRust => formatter.write_str("inline Rust value"),
            Self::ProjectedGeneric(name) => write!(formatter, "projected generic `{name}`"),
            Self::ChannelOverflowPolicy => formatter.write_str("channel-overflow-policy"),
            Self::List(item) => write!(formatter, "list of {}", item.value_type()),
            Self::Map(key, value) => write!(formatter, "map of {key}, {value}"),
            Self::Set(item) => write!(formatter, "set of {item}"),
            Self::Tuple(item, _) => write!(formatter, "tuple of {}", item.value_type()),
            Self::Range => formatter.write_str("range"),
            Self::Entry(key, value) => write!(formatter, "entry of {key}, {value}"),
            Self::UnorderedMap(key, value) => {
                write!(formatter, "unordered-map of {key}, {value}")
            }
            Self::UnorderedSet(item) => write!(formatter, "unordered-set of {item}"),
            Self::Encoding => formatter.write_str("encoding"),
            Self::Function(parameters, result, effects) => {
                formatter.write_str("function")?;
                if !parameters.is_empty() {
                    formatter.write_str(" from ")?;
                    for (index, parameter) in parameters.iter().enumerate() {
                        if index != 0 {
                            formatter.write_str(", ")?;
                        }
                        parameter.value_type.fmt(formatter)?;
                        if parameter.variadic {
                            formatter.write_str(" ...")?;
                        }
                    }
                }
                write!(formatter, " to {result}")?;
                if let Some(bound) = &effects.upper_bound {
                    write!(formatter, " throws {bound}")?;
                }
                Ok(())
            }
            Self::AsyncFunction(parameters, result, _, effects) => {
                formatter.write_str("async function")?;
                if !parameters.is_empty() {
                    formatter.write_str(" from ")?;
                    for (index, parameter) in parameters.iter().enumerate() {
                        if index != 0 {
                            formatter.write_str(", ")?;
                        }
                        parameter.value_type.fmt(formatter)?;
                        if parameter.variadic {
                            formatter.write_str(" ...")?;
                        }
                    }
                }
                write!(formatter, " to {result}")?;
                if let Some(bound) = &effects.upper_bound {
                    write!(formatter, " throws {bound}")?;
                }
                Ok(())
            }
            Self::Task(result, _) => write!(formatter, "task of {result}"),
            Self::Descriptor(_) => formatter.write_str("descriptor"),
            Self::Object(identity) => identity.fmt(formatter),
            Self::ScopedTask(result, _) => write!(formatter, "scoped task of {result}"),
            Self::TaskGroup(result) => write!(formatter, "task-group of {result}"),
            Self::TaskScope => formatter.write_str("task-scope"),
            Self::TaskOutcome(result) => write!(formatter, "task-outcome of {result}"),
            Self::DocumentDecodeOutcome(value) => {
                write!(formatter, "document-decode-outcome of {value}")
            }
            Self::DocumentDiagnostic => formatter.write_str("document-diagnostic"),
            Self::FilesystemAuthority => formatter.write_str("filesystem-authority"),
            Self::PlatformFilesystemResult => formatter.write_str("platform-filesystem-result"),
            Self::PlatformStreamHandle => formatter.write_str("platform-stream-handle"),
            Self::PlatformOpenResult => formatter.write_str("platform-open-result"),
            Self::PlatformReadResult => formatter.write_str("platform-read-result"),
            Self::PlatformWriteResult => formatter.write_str("platform-write-result"),
            Self::PlatformUnitResult => formatter.write_str("platform-unit-result"),
            Self::PlatformDataResult => formatter.write_str("platform-data-result"),
            Self::PlatformUrlResult => formatter.write_str("platform-url-result"),
            Self::PlatformCapability => formatter.write_str("platform-capability"),
            Self::PlatformResourceHandle => formatter.write_str("platform-resource-handle"),
            Self::PlatformResult => formatter.write_str("platform-result"),
            Self::PlatformTemporaryPath => formatter.write_str("platform-temporary-path"),
            Self::RegexPattern => formatter.write_str("host-regex-pattern"),
            Self::RegexOutcome(value) => {
                write!(formatter, "host-regex-outcome of {}", value.value_type())
            }
            Self::RegexCaptures => formatter.write_str("host-regex-captures"),
            Self::Reference(item) => write!(formatter, "ref {}", item.value_type()),
            Self::MutableReference(item) => write!(formatter, "mutable ref {}", item.value_type()),
            Self::SharedReference(item) => write!(formatter, "shared ref {}", item.value_type()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArithmeticFamily {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    DivRem,
    Negate,
    ShiftLeft,
    ShiftRight,
}

impl ArithmeticFamily {
    pub(crate) const fn source_name(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Subtract => "subtract",
            Self::Multiply => "multiply",
            Self::Divide => "divide",
            Self::Remainder => "remainder",
            Self::DivRem => "div-rem",
            Self::Negate => "negate",
            Self::ShiftLeft => "shift-left",
            Self::ShiftRight => "shift-right",
        }
    }

    pub(crate) fn fixed_helper_can_fail(self, policy: &str) -> bool {
        policy == "default"
            || matches!(
                self,
                Self::Divide | Self::Remainder | Self::DivRem | Self::ShiftLeft | Self::ShiftRight
            )
    }

    pub(super) fn from_source_name(name: &str) -> Option<Self> {
        match name {
            "add" => Some(Self::Add),
            "subtract" => Some(Self::Subtract),
            "multiply" => Some(Self::Multiply),
            "divide" => Some(Self::Divide),
            "remainder" => Some(Self::Remainder),
            "div-rem" => Some(Self::DivRem),
            "negate" => Some(Self::Negate),
            "shift-left" => Some(Self::ShiftLeft),
            "shift-right" => Some(Self::ShiftRight),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemberFamily {
    Coerce,
    Parse,
    Radix,
    Arithmetic(ArithmeticFamily),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FloatMemberOperation {
    Finite,
    Infinite,
    NotANumber,
    NegativeSign,
    Zero,
    Normal,
    Subnormal,
    SquareRoot,
    CubeRoot,
    Hypotenuse,
    Power,
    IntegerPower,
    Sine,
    Cosine,
    SineCosine,
    Tangent,
    ArcSine,
    ArcCosine,
    ArcTangent,
    ArcTangentTwo,
    NaturalLog,
    Exponential,
    BinaryExponential,
    ExponentialMinusOne,
    NaturalLogOnePlus,
    BinaryLog,
    DecimalLog,
    Logarithm,
    Absolute,
    CopySign,
    Clamp,
    FractionalPart,
    NextUp,
    NextDown,
    Decompose,
    ScaleBinary,
    Round,
    Floor,
    Ceiling,
    Truncate,
    Minimum,
    Maximum,
    MultiplyAdd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FloatMemberArgument {
    Receiver,
    Int32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FloatMemberResult {
    Receiver,
    Integer,
    Boolean,
    ReceiverPair,
    Decomposition,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FloatMemberContract {
    pub operation: FloatMemberOperation,
    pub parameters: Option<&'static [FloatMemberArgument]>,
    pub result: FloatMemberResult,
}

pub(crate) fn float_member_contract(name: &str) -> Option<FloatMemberContract> {
    use FloatMemberArgument::{Int32, Receiver};
    use FloatMemberOperation as Operation;
    use FloatMemberResult as Result;

    let operation = match name {
        "finite" => Operation::Finite,
        "infinite" => Operation::Infinite,
        "not-a-number" => Operation::NotANumber,
        "negative-sign" => Operation::NegativeSign,
        "zero" => Operation::Zero,
        "normal" => Operation::Normal,
        "subnormal" => Operation::Subnormal,
        "square-root" => Operation::SquareRoot,
        "cube-root" => Operation::CubeRoot,
        "hypotenuse" => Operation::Hypotenuse,
        "power" => Operation::Power,
        "integer-power" => Operation::IntegerPower,
        "sine" => Operation::Sine,
        "cosine" => Operation::Cosine,
        "sine-cosine" => Operation::SineCosine,
        "tangent" => Operation::Tangent,
        "arc-sine" => Operation::ArcSine,
        "arc-cosine" => Operation::ArcCosine,
        "arc-tangent" => Operation::ArcTangent,
        "arc-tangent-two" => Operation::ArcTangentTwo,
        "natural-log" => Operation::NaturalLog,
        "exponential" => Operation::Exponential,
        "binary-exponential" => Operation::BinaryExponential,
        "exponential-minus-one" => Operation::ExponentialMinusOne,
        "natural-log-one-plus" => Operation::NaturalLogOnePlus,
        "binary-log" => Operation::BinaryLog,
        "decimal-log" => Operation::DecimalLog,
        "logarithm" => Operation::Logarithm,
        "absolute" => Operation::Absolute,
        "copy-sign" => Operation::CopySign,
        "clamp" => Operation::Clamp,
        "fractional-part" => Operation::FractionalPart,
        "next-up" => Operation::NextUp,
        "next-down" => Operation::NextDown,
        "decompose" => Operation::Decompose,
        "scale-binary" => Operation::ScaleBinary,
        "round" => Operation::Round,
        "floor" => Operation::Floor,
        "ceiling" => Operation::Ceiling,
        "truncate" => Operation::Truncate,
        "minimum" => Operation::Minimum,
        "maximum" => Operation::Maximum,
        "multiply-add" => Operation::MultiplyAdd,
        _ => return None,
    };
    let (parameters, result): (Option<&'static [_]>, _) = match operation {
        Operation::Finite
        | Operation::Infinite
        | Operation::NotANumber
        | Operation::NegativeSign
        | Operation::Zero
        | Operation::Normal
        | Operation::Subnormal => (None, Result::Boolean),
        Operation::SineCosine => (Some(&[]), Result::ReceiverPair),
        Operation::Decompose => (Some(&[]), Result::Decomposition),
        Operation::Round | Operation::Floor | Operation::Ceiling | Operation::Truncate => {
            (Some(&[]), Result::Integer)
        }
        Operation::Hypotenuse
        | Operation::Power
        | Operation::ArcTangentTwo
        | Operation::Logarithm
        | Operation::CopySign
        | Operation::Minimum
        | Operation::Maximum => (Some(&[Receiver]), Result::Receiver),
        Operation::Clamp | Operation::MultiplyAdd => {
            (Some(&[Receiver, Receiver]), Result::Receiver)
        }
        Operation::IntegerPower | Operation::ScaleBinary => (Some(&[Int32]), Result::Receiver),
        Operation::SquareRoot
        | Operation::CubeRoot
        | Operation::Sine
        | Operation::Cosine
        | Operation::Tangent
        | Operation::ArcSine
        | Operation::ArcCosine
        | Operation::ArcTangent
        | Operation::NaturalLog
        | Operation::Exponential
        | Operation::BinaryExponential
        | Operation::ExponentialMinusOne
        | Operation::NaturalLogOnePlus
        | Operation::BinaryLog
        | Operation::DecimalLog
        | Operation::Absolute
        | Operation::FractionalPart
        | Operation::NextUp
        | Operation::NextDown => (Some(&[]), Result::Receiver),
    };
    Some(FloatMemberContract {
        operation,
        parameters,
        result,
    })
}

impl FloatMemberContract {
    pub(super) fn result_type(self, receiver: ScalarType) -> ValueType {
        match self.result {
            FloatMemberResult::Receiver => ValueType::Scalar(receiver),
            FloatMemberResult::Integer => ValueType::Scalar(ScalarType::Int),
            FloatMemberResult::Boolean => ValueType::Scalar(ScalarType::Bool),
            FloatMemberResult::ReceiverPair => {
                ValueType::Tuple(ElementType::new(ValueType::Scalar(receiver)), Some(2))
            }
            FloatMemberResult::Decomposition => ValueType::FloatDecomposition(receiver),
        }
    }

    pub(super) fn member_type(self, receiver: ScalarType) -> ValueType {
        let result = self.result_type(receiver);
        self.parameters.map_or(result.clone(), |parameters| {
            ValueType::Function(
                parameters
                    .iter()
                    .map(|parameter| {
                        CallableParameterType::fixed(ElementType::new(ValueType::Scalar(
                            match parameter {
                                FloatMemberArgument::Receiver => receiver,
                                FloatMemberArgument::Int32 => ScalarType::Int32,
                            },
                        )))
                    })
                    .collect(),
                ElementType::new(result),
                CallableEffects::infallible(),
            )
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BoundMethod {
    pub receiver: Span,
    pub family: MemberFamily,
    pub child: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CoercionPolicy {
    Default,
    Checked,
    Lossy,
    Wrap,
    Saturate,
}

impl CoercionPolicy {
    pub(crate) fn from_member(member: &str) -> Option<Self> {
        match member {
            "checked" => Some(Self::Checked),
            "lossy" => Some(Self::Lossy),
            "wrap" => Some(Self::Wrap),
            "saturate" => Some(Self::Saturate),
            _ => None,
        }
    }

    pub(super) fn source_name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Checked => "checked",
            Self::Lossy => "lossy",
            Self::Wrap => "wrap",
            Self::Saturate => "saturate",
        }
    }

    pub(super) fn invocation_name(self) -> &'static str {
        match self {
            Self::Default => ".coerce",
            Self::Checked => ".coerce.checked",
            Self::Lossy => ".coerce.lossy",
            Self::Wrap => ".coerce.wrap",
            Self::Saturate => ".coerce.saturate",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FlowAvailability {
    DefinitelyAssigned,
    MayBeUnassigned,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypedBinding {
    pub name: String,
    pub span: Span,
    pub visible_from: usize,
    pub scope: Option<Span>,
    pub value_type: ValueType,
    pub destination_arms: Vec<ScalarType>,
    pub storage_type: Option<ScalarType>,
    pub mutable: bool,
}

impl TypedBinding {
    pub(super) fn is_callable(&self) -> bool {
        matches!(
            match &self.value_type {
                ValueType::Optional(inner) => inner.as_ref(),
                ty => ty,
            },
            ValueType::Function(..) | ValueType::AsyncFunction(..)
        )
    }

    pub(crate) fn is_visible_at(&self, file: u32, position: usize) -> bool {
        self.name != "_"
            && self.span.file == file
            && self.visible_from <= position
            // A dedent can share its offset with the next statement.
            && self.scope.is_none_or(|scope| position < scope.end)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct DescriptorAlias {
    pub(super) visible_from: usize,
    pub(super) scope: Option<Span>,
    pub(super) identity: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectKind {
    Class,
    Interface,
    Trait,
    Type,
    Enum,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BuiltinDescriptor {
    Value,
    StringView,
    Scalar(ScalarType),
    Category(TypeCategory),
    Encoding,
    OverflowResult,
    DivRemResult,
    FloatDecomposition,
    Iterator,
    IterationStep,
    List,
    ReadonlyList,
    Map,
    Set,
    Tuple,
    Range,
    Entry,
    UnorderedMap,
    UnorderedSet,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjectFieldMetadata {
    pub external_name: String,
    pub defaulted: bool,
    pub optional: bool,
    pub secret: bool,
    pub visibility: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjectField {
    pub name: String,
    pub span: Span,
    pub value_type: ValueType,
    pub initializer_span: Option<Span>,
    pub is_static: bool,
    pub required: bool,
    pub metadata: ObjectFieldMetadata,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequiredInitProof {
    pub constructor: Span,
    pub initialized_fields: BTreeSet<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceEnumField {
    pub name: String,
    pub span: Span,
    pub value_type: ValueType,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceEnumVariant {
    pub name: String,
    pub span: Span,
    pub payload: Vec<SourceEnumField>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceEnumContract {
    pub identity: ObjectIdentity,
    pub span: Span,
    pub variants: Vec<SourceEnumVariant>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct GenericParameterContract {
    pub name: String,
    pub span: Span,
    pub bound: Option<ObjectIdentity>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssociatedTypeContract {
    pub name: String,
    pub span: Span,
    pub value_type: Option<ValueType>,
    pub owner: ObjectIdentity,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DescriptorContract {
    /// Name visible in this unit; imported contracts carry their local alias here.
    pub name: String,
    /// Stable declaration identity used for semantic equality and cross-unit lookup.
    pub identity: ObjectIdentity,
    pub span: Span,
    pub kind: ObjectKind,
    pub generic_parameters: Vec<GenericParameterContract>,
    /// Implementing this interface asserts invariants outside Terrane's static model.
    pub is_unsafe: bool,
    pub resource_owning: bool,
    pub(crate) builtin: Option<BuiltinDescriptor>,
    pub(crate) categories: Vec<TypeCategory>,
    pub(crate) operations: BTreeMap<String, String>,
    pub(crate) members: BTreeSet<String>,
    pub(crate) methods: BTreeSet<String>,
    pub(crate) invocation_only_methods: BTreeSet<String>,
    pub(crate) static_members: BTreeSet<String>,
    pub(crate) static_methods: BTreeSet<String>,
    pub base: Option<ObjectIdentity>,
    pub interfaces: Vec<ObjectIdentity>,
    pub traits: Vec<ObjectIdentity>,
    pub fields: Vec<ObjectField>,
    pub associated_types: Vec<AssociatedTypeContract>,
}

impl DescriptorContract {
    /// Projected bases contribute fields and constants, but a concrete Rust
    /// value cannot carry a source subclass or dispatch its inherited methods.
    pub(crate) fn source_base(&self) -> Option<&ObjectIdentity> {
        self.base
            .as_ref()
            .filter(|base| !base.namespace.starts_with("/deps/"))
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) enum StaticClassResult {
    #[default]
    Declared,
    Effective,
    Mixed,
}

impl StaticClassResult {
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "Serde passes a field reference to skip_serializing_if"
    )]
    fn is_declared(&self) -> bool {
        *self == Self::Declared
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "callable contracts retain independent semantic properties"
)]
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct FunctionContract {
    pub name: String,
    pub span: Span,
    pub owner: Option<String>,
    /// Canonical owner identity for methods; aliases never rewrite it.
    pub(crate) owner_identity: Option<ObjectIdentity>,
    pub(crate) is_anonymous: bool,
    pub(crate) projected_provided: bool,
    pub captures: Vec<String>,
    pub generic_parameters: Vec<GenericParameterContract>,
    pub parameters: Vec<ParameterContract>,
    pub return_type: Option<ValueType>,
    pub exported: bool,
    pub thrown_types: Vec<ValueType>,
    pub escaping_throwables: BTreeSet<String>,
    pub throws: bool,
    pub is_async: bool,
    /// Calling this operation accepts invariants outside Terrane's static model.
    pub is_unsafe: bool,
    pub task_transferability: TaskTransferability,
    /// Exact parameter lenders of a source async result, when its body was analyzed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) async_result_lenders: Option<Vec<usize>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) async_writer_lenders: Vec<(usize, usize)>,
    pub is_static: bool,
    #[serde(default, skip_serializing_if = "StaticClassResult::is_declared")]
    pub(crate) static_class_result: StaticClassResult,
    pub written_invocation_mode: InvocationMode,
    pub exact_invocation_mode: InvocationMode,
    pub(crate) execution_requirements: crate::execution::ExecutionRequirements,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ParameterContract {
    pub name: String,
    pub span: Span,
    pub value_type: Option<ValueType>,
    pub optional: bool,
    pub mutable: bool,
    pub variadic: bool,
}

impl ParameterContract {
    pub(crate) fn element_value_type(&self) -> Option<ValueType> {
        self.element_value_type_ref().cloned()
    }

    pub(crate) fn element_value_type_ref(&self) -> Option<&ValueType> {
        static VARIADIC_INT: ValueType = ValueType::Scalar(ScalarType::Int);
        self.value_type
            .as_ref()
            .or_else(|| self.variadic.then_some(&VARIADIC_INT))
    }

    pub(crate) fn binding_value_type(&self) -> Option<ValueType> {
        self.element_value_type().map(|value_type| {
            if self.variadic {
                ValueType::List(ElementType::new(value_type))
            } else {
                value_type
            }
        })
    }

    pub(crate) fn requires_mutable_reference(&self) -> bool {
        matches!(self.value_type, Some(ValueType::MutableReference(_)))
    }

    pub(crate) fn requires_mutable_native_reference(&self) -> bool {
        matches!(
            &self.value_type,
            Some(ValueType::MutableReference(inner))
                if inner.value_type_ref().is_mutable_native_reference_target()
        )
    }

    pub(crate) fn callable_type(&self) -> Option<CallableParameterType> {
        self.value_type.clone().map(|value_type| {
            let requires_mutable_reference = self.requires_mutable_reference();
            let element = ElementType::new(value_type);
            let mut parameter = if self.variadic {
                CallableParameterType::variadic(element)
            } else {
                CallableParameterType::fixed(element)
            };
            parameter.requires_mutable_reference = requires_mutable_reference;
            parameter
        })
    }
}

/// Evaluation effects and conditional boundaries used by semantic lowering proofs.
/// `Call` includes invocation, construction and initialization, not just authored
/// function calls. These classifications do not establish callee purity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvaluationKind {
    /// Invocation, construction or initialization may execute user-defined behavior.
    Call,
    ShortCircuitRhs,
    PostfixUpdate,
    /// A place is replaced, rather than merely observed.
    Write,
    /// A value may transfer ownership out of the current evaluation.
    Transfer,
    Capture,
    Suspension,
    Native,
    /// A projected/member access may execute representation-specific code.
    Access,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EvaluationStep {
    pub kind: EvaluationKind,
    pub span: Span,
    pub conditional: bool,
}

/// A statement-local loan of a stable owning handle, not a loan of its payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct StatementOwnerLoan {
    pub binding_index: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionOperationKind {
    Task,
    Channel,
    Projected,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticSelectionCase {
    pub span: Span,
    pub await_span: Span,
    pub binding: Option<Span>,
    pub body: Span,
    pub result_type: ValueType,
    pub transferability: TaskTransferability,
    pub throwable_types: BTreeSet<String>,
    pub operation: SelectionOperationKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticSelection {
    pub span: Span,
    pub cases: Vec<SemanticSelectionCase>,
}

#[derive(Clone, Debug)]
pub struct SemanticFailure {
    pub source: SourceFile,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ContextualConstant {
    Integer(BigInt),
    Float32(f32),
    Float64(f64),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ProjectedCallSpecialization {
    pub substitutions: BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
    pub generic_arguments: Vec<crate::rust_interop::projection::ProjectedType>,
    pub projected_parameters: Vec<crate::rust_interop::projection::ProjectedParameter>,
    pub projected_receiver: Option<crate::rust_interop::projection::Receiver>,
    pub nested_macro_inputs: Option<Box<super::macros::NestedMacroInputs>>,
    pub projected_receiver_lifetime: Option<String>,
    pub native_target: Option<String>,
    pub direct_projected_call: bool,
    /// Transferability of the concrete, immediately awaited native future.
    pub scoped_await_transferable: Option<bool>,
    pub value_parameters: Vec<Option<ValueType>>,
    pub projected_result: crate::rust_interop::projection::ProjectedType,
    pub value_type: ValueType,
}

/// A conditional native carrier proven to complete at this unary await.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CheckedNativeAwait {
    pub projected_result: crate::rust_interop::projection::ProjectedType,
    pub result_error: Option<String>,
    pub error_optional_depth: usize,
    pub rust_path: String,
    pub value_type: ValueType,
    pub transferable: bool,
    /// The concrete `IntoFuture::IntoFuture` already has pinned box storage.
    pub future_is_pinned_box: bool,
}

/// Immutable compile-time data admitted as declaration annotation payload.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum CompileTimeValue {
    None,
    Boolean(bool),
    Integer(String),
    Float(String),
    String(String),
    Bytes(Vec<u8>),
    Tuple(Vec<Self>),
    List(Vec<Self>),
    Map(Vec<(Self, Self)>),
    Set(Vec<Self>),
    Descriptor(String),
    Kind(AnnotationTarget),
}

#[derive(
    Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AnnotationTarget {
    Class,
    Callable,
    Parameter,
    Field,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetadataSpan {
    pub file: u32,
    pub path: String,
    pub start: usize,
    pub end: usize,
}

impl From<Span> for MetadataSpan {
    fn from(span: Span) -> Self {
        Self {
            file: span.file,
            path: String::new(),
            start: span.start,
            end: span.end,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ResolvedAnnotation {
    pub identity: String,
    pub span: MetadataSpan,
    pub payload: CompileTimeValue,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclarationKind {
    Class,
    Callable,
    Parameter,
    Field,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DeclarationMetadata {
    pub identity: String,
    pub span: MetadataSpan,
    pub origin: MetadataSpan,
    pub visibility: String,
    pub kind: DeclarationKind,
    pub documentation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub documentation_span: Option<MetadataSpan>,
    pub annotations: Vec<ResolvedAnnotation>,
    pub signature: Option<serde_json::Value>,
    pub fields: Vec<serde_json::Value>,
    pub contracts: serde_json::Value,
}

impl DeclarationMetadata {
    pub(crate) fn member_origin(member: &serde_json::Value) -> Option<(u32, usize, usize)> {
        let origin = &member["origin"];
        Some((
            u32::try_from(origin["file"].as_u64()?).ok()?,
            usize::try_from(origin["start"].as_u64()?).ok()?,
            usize::try_from(origin["end"].as_u64()?).ok()?,
        ))
    }

    pub(crate) fn narrow_exported_fields(&mut self) {
        self.fields.retain_mut(Self::narrow_exported_field);
    }

    pub(crate) fn narrow_exported_field(field: &mut serde_json::Value) -> bool {
        if !Self::is_public_field(field) {
            return false;
        }
        if field.get("secret").and_then(serde_json::Value::as_bool) == Some(true)
            && let Some(object) = field.as_object_mut()
        {
            object.insert("default".to_owned(), serde_json::Value::Null);
            object.insert("default_value".to_owned(), serde_json::Value::Null);
        }
        true
    }

    pub(crate) fn is_public_field(field: &serde_json::Value) -> bool {
        field
            .get("visibility")
            .and_then(serde_json::Value::as_str)
            .is_none_or(|visibility| visibility == "public")
    }
}

// An effective public method can be callable even when its declaring class or
// trait is private. Such a method is not a selectable declaration. Retain only
// the marker identities needed to check the receiving class against a policy.
struct InheritanceVisibility<'a> {
    private_owners: BTreeSet<&'a str>,
    methods: BTreeMap<(u32, usize, usize), MethodExposure>,
}

enum MethodExposure {
    Declaration,
    Markers(Vec<String>),
}

impl<'a> InheritanceVisibility<'a> {
    fn new<'b>(
        namespaces: &'a BTreeMap<String, Namespace>,
        records: impl Iterator<Item = &'b DeclarationMetadata>,
    ) -> Self {
        let private_owners: BTreeSet<_> = namespaces
            .values()
            .flat_map(|namespace| namespace.symbols.values())
            .filter(|symbol| {
                matches!(symbol.kind, SymbolKind::Class | SymbolKind::Trait)
                    && symbol.visibility != Visibility::Public
            })
            .map(|symbol| symbol.identity.as_str())
            .collect();
        let methods = records
            .filter(|record| {
                record.kind == DeclarationKind::Callable
                    && record.visibility == "public"
                    && !record.annotations.is_empty()
            })
            .map(|record| {
                let span = &record.span;
                let exposure = if record
                    .identity
                    .rsplit_once("::")
                    .is_some_and(|(owner, _)| private_owners.contains(owner))
                {
                    MethodExposure::Markers(
                        record
                            .annotations
                            .iter()
                            .map(|annotation| annotation.identity.clone())
                            .collect(),
                    )
                } else {
                    MethodExposure::Declaration
                };
                ((span.file, span.start, span.end), exposure)
            })
            .collect();
        Self {
            private_owners,
            methods,
        }
    }

    fn narrow(&self, record: &mut DeclarationMetadata, external: impl Fn(u32) -> bool) {
        if record.kind != DeclarationKind::Class {
            return;
        }
        if external(record.span.file)
            && record.contracts["base"]
                .as_str()
                .is_some_and(|base| self.private_owners.contains(base))
        {
            // Keep the derived-class distinction for consumers requiring a plain model.
            record.contracts["base"] = serde_json::Value::from("<private>");
        }
        if let Some(links) = record.contracts["inherited_methods"].as_array_mut() {
            links.retain_mut(|link| {
                let Some(origin) = DeclarationMetadata::member_origin(link) else {
                    return false;
                };
                if !external(origin.0) {
                    return true;
                }
                match self.methods.get(&origin) {
                    Some(MethodExposure::Markers(markers)) => {
                        *link = serde_json::json!({"annotation_identities": markers});
                    }
                    Some(MethodExposure::Declaration) => {}
                    None => return false,
                }
                true
            });
        }
    }
}

/// Versioned, source-independent exported declaration metadata.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DeclarationInterface {
    pub format: u32,
    pub package: String,
    pub fingerprint: String,
    pub sources: BTreeMap<u32, String>,
    pub declarations: Vec<DeclarationMetadata>,
}

impl DeclarationInterface {
    pub const FORMAT: u32 = 1;

    fn calculated_fingerprint(&self) -> String {
        use sha2::Digest as _;
        #[derive(serde::Serialize)]
        struct Canonical<'a> {
            format: u32,
            package: &'a str,
            fingerprint: &'a str,
            sources: &'a BTreeMap<u32, String>,
            declarations: &'a [DeclarationMetadata],
        }
        let canonical = Canonical {
            format: self.format,
            package: &self.package,
            fingerprint: "",
            sources: &self.sources,
            declarations: &self.declarations,
        };
        let serialized =
            serde_json::to_vec(&canonical).expect("canonical declaration metadata is serializable");
        format!("{:x}", sha2::Sha256::digest(serialized))
    }

    fn new(
        package: String,
        declarations: Vec<DeclarationMetadata>,
        sources: BTreeMap<u32, String>,
    ) -> Self {
        let mut interface = Self {
            format: Self::FORMAT,
            package,
            fingerprint: String::new(),
            sources,
            declarations,
        };
        interface.fingerprint = interface.calculated_fingerprint();
        interface
    }

    /// Serializes this interface after validating its fingerprint and source spans.
    ///
    /// # Errors
    /// Returns an error if the interface is invalid or JSON serialization fails.
    pub fn to_json(&self) -> Result<String, String> {
        self.validate()?;
        serde_json::to_string(self).map_err(|error| error.to_string())
    }

    /// Parses and validates a serialized declaration interface.
    ///
    /// # Errors
    /// Returns an error if parsing or interface validation fails.
    pub fn from_json(source: &str) -> Result<Self, String> {
        let interface: Self = serde_json::from_str(source).map_err(|error| error.to_string())?;
        interface.validate()?;
        Ok(interface)
    }

    /// Validates the interface format, origin paths, and canonical fingerprint.
    ///
    /// # Errors
    /// Returns an error for an unsupported format, inconsistent source map, or stale fingerprint.
    pub fn validate(&self) -> Result<(), String> {
        if self.format != Self::FORMAT {
            return Err(format!(
                "unsupported declaration interface format {}",
                self.format
            ));
        }
        for declaration in &self.declarations {
            for span in [&declaration.span, &declaration.origin]
                .into_iter()
                .chain(&declaration.documentation_span)
            {
                if span.start > span.end || self.sources.get(&span.file) != Some(&span.path) {
                    return Err(format!(
                        "declaration source path mismatch for file {}",
                        span.file
                    ));
                }
            }
        }
        if self.fingerprint != self.calculated_fingerprint() {
            return Err("declaration interface fingerprint mismatch".to_owned());
        }
        Ok(())
    }
}

type CallableApplications = BTreeMap<(u32, usize, usize), BTreeMap<(u32, usize, usize), ValueType>>;

#[derive(Clone, Debug)]
pub(crate) enum CheckedNativeCall {
    /// Primitive operands in evaluation order, with their destination slots.
    /// The binding needs neither a projected function nor a cloned contract.
    Scalar {
        binding: std::sync::Arc<terrane_interface_ir::native::NativeBinding>,
        operands: Box<[(usize, ScalarType)]>,
    },
    /// The verified expansion path. Macro arguments remain unevaluated tokens.
    Macro(Box<str>),
    /// A projected interface slot uses the Terrane protocol ABI. Its native
    /// signature still describes operands, but there is no caller-side catcher.
    Protocol(std::sync::Arc<crate::rust_interop::projection::NativeInvocation>),
    Invocation(std::sync::Arc<crate::rust_interop::projection::NativeInvocation>),
}

impl CheckedNativeCall {
    pub(crate) fn invocation(&self) -> Option<&crate::rust_interop::projection::NativeInvocation> {
        match self {
            Self::Scalar { .. } | Self::Macro(_) => None,
            Self::Invocation(operation) | Self::Protocol(operation) => Some(operation),
        }
    }
}

/// Namespace siblings read the same ordered contracts. Only file-specific
/// imports or inference that actually differs need a private table.
#[derive(Clone, Debug, Default)]
pub struct FunctionContracts(std::sync::Arc<Vec<FunctionContract>>);

impl From<Vec<FunctionContract>> for FunctionContracts {
    fn from(contracts: Vec<FunctionContract>) -> Self {
        Self(contracts.into())
    }
}

impl std::ops::Deref for FunctionContracts {
    type Target = [FunctionContract];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> IntoIterator for &'a FunctionContracts {
    type Item = &'a FunctionContract;
    type IntoIter = std::slice::Iter<'a, FunctionContract>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl FunctionContracts {
    pub(super) fn edit(&mut self) -> &mut Vec<FunctionContract> {
        std::sync::Arc::make_mut(&mut self.0)
    }
}

impl SemanticPackage {
    /// Apply a span-based inference result once per distinct table.
    pub(super) fn update_functions(&mut self, mut update: impl FnMut(&mut FunctionContract)) {
        self.update_tables(
            |unit| &mut unit.functions.0,
            |functions| {
                functions.iter_mut().for_each(&mut update);
            },
        );
    }

    pub(super) fn update_function_indices(&mut self, update: impl FnMut(&mut FunctionIndex)) {
        self.update_tables(|unit| &mut unit.function_contracts_by_span, update);
    }

    // Release sibling references temporarily so package-wide passes can
    // mutate in place. Other snapshots still get normal copy-on-write.
    fn update_tables<T: Default + Clone>(
        &mut self,
        select: impl Fn(&mut SemanticUnit) -> &mut std::sync::Arc<T>,
        mut update: impl FnMut(&mut T),
    ) {
        use std::sync::Arc;

        let mut shared = std::collections::HashMap::<_, Vec<_>>::new();
        for unit in &mut self.units {
            let table = select(unit);
            if let Some(unique) = Arc::get_mut(table) {
                update(unique);
            } else {
                shared.entry(Arc::as_ptr(table)).or_default().push(table);
            }
        }
        if shared.is_empty() {
            return;
        }
        let empty = Arc::<T>::default();
        for mut group in shared.into_values() {
            let table = group.pop().expect("a shared function table");
            for sibling in &mut group {
                **sibling = empty.clone();
            }
            update(Arc::make_mut(table));
            for sibling in group {
                *sibling = table.clone();
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct SemanticUnit {
    pub source: SourceFile,
    pub source_path: String,
    pub tree: std::sync::Arc<SyntaxTree>,
    pub namespace: String,
    pub(super) prelude: bool,
    pub role: crate::SourceRole,
    pub(crate) bundled: bool,
    pub declaration_metadata: Vec<DeclarationMetadata>,

    pub scopes: Vec<LexicalScope>,
    pub typed_bindings: Vec<TypedBinding>,
    pub(super) binding_index: std::sync::OnceLock<super::bindings::BindingIndex>,
    pub(super) mutations: super::mutation::MutationState,
    /// Lazily rendered backend identifiers; invalidated when flow storage is rebuilt.
    pub(crate) rust_storage_names: std::sync::OnceLock<crate::lowering::StorageNames>,
    pub(super) shared_reference_operands: std::sync::OnceLock<Vec<Span>>,
    pub(super) plain_field_roots: std::sync::OnceLock<BTreeSet<Span>>,
    pub(crate) field_observations: super::scoped_regions::FieldObservations,
    pub(super) static_accesses: std::collections::HashMap<Span, super::StaticAccess>,
    pub(super) class_upcasts: std::sync::OnceLock<std::sync::Arc<super::objects::ClassUpcasts>>,
    pub(super) trait_slot_effects: std::sync::Arc<super::objects::TraitSlotEffects>,
    pub flow_types: BTreeMap<(u32, usize, usize), ValueType>,
    pub flow_binding_ids: BTreeMap<(u32, usize, usize), Span>,
    pub flow_binding_types: BTreeMap<Span, ValueType>,
    pub(crate) flow_replacements: BTreeMap<Span, Span>,
    pub flow_availability: BTreeMap<(u32, usize, usize), FlowAvailability>,
    /// Canonical slots with uncertain reads, excluding the declaration itself.
    pub(super) uncertain_reads: std::sync::OnceLock<std::collections::HashSet<Span>>,
    pub(crate) flow_read_bindings: BTreeMap<(u32, usize, usize), BTreeSet<Span>>,
    /// Reachable arms of a physically heterogeneous async callable at a joined read.
    pub(crate) async_callable_joined_reads: BTreeMap<Span, BTreeSet<usize>>,
    /// Owned values whose completion closures must transfer the payload without moving its storage.
    pub(crate) completion_capture_slots: BTreeSet<Span>,
    /// Owner bindings used by declaration-directed implicit source-reference arguments.
    pub reference_owner_spans: BTreeSet<(usize, usize)>,
    pub reference_provenance: BTreeMap<(usize, usize), ReferenceProvenance>,
    /// Provenance versions established by scalar reference assignments.
    pub(super) reference_assignment_provenance: Vec<ReferenceAssignmentProvenance>,
    /// Borrowed callable carriers keyed by their last-use statement's cleanup boundary.
    pub callable_drops_after: BTreeMap<(u32, usize, usize), Vec<Span>>,
    pub(crate) statement_owner_loans: BTreeMap<(u32, usize, usize), StatementOwnerLoan>,
    pub reference_return_lenders: BTreeMap<(u32, usize, usize), usize>,
    /// Function contracts declared by every source unit in this unit's namespace.
    pub functions: FunctionContracts,
    pub source_enums: Vec<std::sync::Arc<SourceEnumContract>>,
    /// Canonical source enum contracts from all package units, retaining local ownership above.
    pub(crate) source_enum_registry: std::sync::Arc<[std::sync::Arc<SourceEnumContract>]>,
    pub(crate) required_init_proofs: BTreeMap<(u32, usize, usize), RequiredInitProof>,
    pub descriptors: Vec<DescriptorContract>,
    pub(crate) builtin_descriptors: std::sync::Arc<[DescriptorContract]>,
    pub(super) comparable_foreign_objects: std::sync::Arc<BTreeSet<ObjectIdentity>>,
    pub(super) nonclone_foreign_objects: BTreeSet<ObjectIdentity>,
    /// Shared native effect/catch identities; raw values do not implement throwable.
    pub(super) projected_error_objects: std::sync::Arc<BTreeSet<ObjectIdentity>>,
    pub(super) projected_interfaces_requiring_application: std::sync::Arc<BTreeSet<ObjectIdentity>>,
    pub(super) function_aliases: std::sync::Arc<BTreeMap<String, Span>>,
    pub(super) function_contracts_by_span: std::sync::Arc<FunctionIndex>,
    pub(crate) enclosing_function_spans: BTreeMap<usize, Option<Span>>,
    pub(super) descriptor_aliases: BTreeMap<String, Vec<DescriptorAlias>>,
    pub(super) projected_removals: Vec<crate::rust_interop::projection::RemovedItem>,
    pub(super) projected_member_inventory:
        std::sync::Arc<crate::rust_interop::projection::ProjectedInstanceMembers>,
    pub(super) projected_destination_functions: BTreeSet<String>,
    pub(crate) projected_call_specializations:
        BTreeMap<(u32, usize, usize), ProjectedCallSpecialization>,
    /// Published once by call validation, keyed by the original call expression.
    pub(super) checked_calls: std::sync::OnceLock<super::calls::CheckedCalls>,
    pub(crate) checked_native_awaits: BTreeMap<Span, CheckedNativeAwait>,
    pub(super) pending_native_awaits: bool,
    pub(crate) checked_native_enum_arms: BTreeMap<Span, super::enums::CheckedEnumArm>,
    pub(crate) checked_native_enum_constructions:
        BTreeMap<Span, super::enums::CheckedEnumConstruction>,
    pub(crate) selected_expression_types: BTreeMap<(u32, usize, usize), ValueType>,
    /// Selected physical callable shapes, indexed by application and exact declaration.
    pub(super) projected_callable_applications: CallableApplications,
    pub(crate) invocation_scoped_function_results: BTreeMap<(u32, usize, usize), ValueType>,
    pub unreachable_spans: Vec<Span>,
    pub evaluation_steps: Vec<EvaluationStep>,
    /// Explicit source spans that cross into unsafe Rust.
    pub unsafe_rust_spans: Vec<Span>,
    pub selections: Vec<SemanticSelection>,
}

impl SemanticUnit {
    pub(crate) fn checked_native_call_at(&self, span: Span) -> Option<&CheckedNativeCall> {
        self.checked_calls.get()?.native.get(&span)
    }

    pub(crate) fn checked_invocation_at(
        &self,
        span: Span,
    ) -> Option<&crate::rust_interop::projection::NativeInvocation> {
        self.checked_native_call_at(span)?.invocation()
    }

    pub(crate) fn checked_native_await_at(&self, span: Span) -> Option<&CheckedNativeAwait> {
        self.checked_native_awaits.get(&span)
    }

    /// Contracts whose bodies belong to this source unit, not its namespace siblings.
    pub(crate) fn local_functions(&self) -> impl Iterator<Item = &FunctionContract> {
        self.functions
            .iter()
            .filter(|function| function.span.file == self.source.id())
    }

    /// Namespace-visible contracts that contain the complete file-qualified source span.
    pub(crate) fn functions_containing(
        &self,
        span: Span,
    ) -> impl Iterator<Item = &FunctionContract> {
        self.functions.iter().filter(move |function| {
            function.span.file == span.file
                && function.span.start <= span.start
                && span.end <= function.span.end
        })
    }

    /// The innermost callable containing this span, never a sibling file's contract.
    pub(crate) fn containing_function(&self, span: Span) -> Option<&FunctionContract> {
        self.functions_containing(span)
            .min_by_key(|function| function.span.end - function.span.start)
    }

    /// A closed native result context, not an uninstantiated callback marker.
    pub(crate) fn invocation_scoped_result_at(&self, span: Span) -> Option<&ValueType> {
        let function = self.containing_function(span)?;
        let result = self.invocation_scoped_function_results.get(&(
            function.span.file,
            function.span.start,
            function.span.end,
        ))?;
        matches!(
            result,
            ValueType::InvocationScopedNative { concrete: true, .. }
        )
        .then_some(result)
    }

    pub(crate) fn type_parameter_at(
        &self,
        position: usize,
        name: &str,
    ) -> Option<&GenericParameterContract> {
        self.functions
            .iter()
            .map(|function| (function.span, &function.generic_parameters))
            .chain(
                self.descriptors
                    .iter()
                    .map(|descriptor| (descriptor.span, &descriptor.generic_parameters)),
            )
            .filter(|(span, _)| {
                span.file == self.source.id() && span.start <= position && position < span.end
            })
            .filter_map(|(span, parameters)| {
                parameters
                    .iter()
                    .find(|parameter| parameter.name == name)
                    .map(|parameter| (span.end - span.start, parameter))
            })
            .min_by_key(|(length, _)| *length)
            .map(|(_, parameter)| parameter)
    }
    pub(crate) fn associated_type_at(
        &self,
        position: usize,
        name: &str,
    ) -> Option<&AssociatedTypeContract> {
        self.descriptors
            .iter()
            .filter(|descriptor| {
                descriptor.span.file == self.source.id()
                    && descriptor.span.start <= position
                    && position < descriptor.span.end
            })
            .find_map(|descriptor| {
                descriptor
                    .associated_types
                    .iter()
                    .find(|slot| slot.name == name)
            })
    }

    /// Returns the compiler-resolved value type for an expression when it is statically known.
    #[must_use]
    pub fn inferred_value_type(&self, node: &SyntaxNode) -> Option<ValueType> {
        infer_value_type(self, node, &self.typed_bindings)
            .ok()
            .flatten()
    }

    pub(crate) fn function_contract_at(&self, node: &SyntaxNode) -> Option<&FunctionContract> {
        self.function_contracts_by_span
            .get(&(node.span.file, node.span.start, node.span.end))
            .map(AsRef::as_ref)
    }

    pub(super) fn descriptor_alias_identity(&self, name: &str, position: usize) -> Option<&str> {
        self.descriptor_aliases.get(name).and_then(|history| {
            history
                .iter()
                .rev()
                .find(|alias| alias.is_visible_at(self.source.id(), position))
                .map(|alias| alias.identity.as_str())
        })
    }

    pub(super) fn descriptor_alias_at(&self, name: &str, position: usize) -> Option<ScalarType> {
        self.descriptor_alias_identity(name, position)?
            .strip_prefix("/core/types::")
            .and_then(ScalarType::from_source_name)
    }
    pub(super) fn removed_projected_member(
        &self,
        identity: &ObjectIdentity,
        member: &str,
        is_static: bool,
    ) -> Option<&crate::rust_interop::projection::RemovedItem> {
        let separator = if is_static { "::" } else { "." };
        let name = format!("{}{separator}{member}", identity.name);
        self.projected_removals
            .iter()
            .find(|removed| removed.namespace == identity.namespace && removed.name == name)
    }
}

impl DescriptorAlias {
    pub(super) fn is_visible_at(&self, file: u32, position: usize) -> bool {
        self.visible_from <= position
            && self.scope.is_none_or(|scope| {
                scope.file == file && scope.start <= position && position <= scope.end
            })
    }
}

pub(super) fn visible_scalar_alias(
    history: &[DescriptorAlias],
    file: u32,
    position: usize,
) -> Option<ScalarType> {
    history
        .iter()
        .rev()
        .find(|alias| alias.is_visible_at(file, position))?
        .identity
        .strip_prefix("/core/types::")
        .and_then(ScalarType::from_source_name)
}

pub(super) fn visible_descriptor_aliases(
    aliases: &BTreeMap<String, Vec<DescriptorAlias>>,
    file: u32,
    position: usize,
) -> BTreeMap<String, ScalarType> {
    aliases
        .iter()
        .filter_map(|(name, history)| {
            let scalar = visible_scalar_alias(history, file, position)?;
            Some((name.clone(), scalar))
        })
        .collect()
}

pub(super) type FunctionIndex = BTreeMap<(u32, usize, usize), std::sync::Arc<FunctionContract>>;
pub(super) type SymbolTable = BTreeMap<String, Vec<Symbol>>;

/// A function sees the surrounding namespace and its own declarations. Share
/// the former across functions and source files. Nested scopes continue to
/// reach it through their parent, never ahead of the parent's locals.
#[derive(Clone, Debug, Default)]
pub struct LexicalSymbols {
    pub(super) inherited: Option<std::sync::Arc<SymbolTable>>,
    pub(crate) local: SymbolTable,
}

impl LexicalSymbols {
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&[Symbol]> {
        self.local
            .get(name)
            .or_else(|| self.inherited.as_ref()?.get(name))
            .map(Vec::as_slice)
    }

    #[must_use]
    pub fn contains_key(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    pub(super) fn history(&mut self, name: String) -> &mut Vec<Symbol> {
        // A replacement must still resolve the previous symbol at earlier
        // offsets. A wildcard import, in contrast, replaces the whole entry.
        self.local.entry(name).or_insert_with_key(|name| {
            self.inherited
                .as_ref()
                .and_then(|table| table.get(name))
                .cloned()
                .unwrap_or_default()
        })
    }

    pub fn values(&self) -> impl Iterator<Item = &[Symbol]> {
        self.iter().map(|(_, symbols)| symbols)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &[Symbol])> {
        // Preserve ordered map traversal, preferring private history on ties.
        let mut inherited = self
            .inherited
            .iter()
            .flat_map(|table| table.iter())
            .peekable();
        let mut local = self.local.iter().peekable();
        std::iter::from_fn(move || {
            let (name, symbols) = match (inherited.peek(), local.peek()) {
                (Some((a, _)), Some((b, _))) if a < b => inherited.next(),
                (Some((a, _)), Some((b, _))) if a == b => {
                    inherited.next();
                    local.next()
                }
                (_, Some(_)) => local.next(),
                _ => inherited.next(),
            }?;
            Some((name, symbols.as_slice()))
        })
    }
}

#[derive(Clone, Debug)]
pub struct LexicalScope {
    pub span: Span,
    pub parent: Option<usize>,
    pub symbols: LexicalSymbols,
    pub(super) import_warnings: Vec<Diagnostic>,
}

#[derive(Clone)]
pub(super) struct Import {
    pub(super) source: SourceFile,
    pub(super) bundled: bool,
    pub(super) namespace: String,
    pub(super) target: String,
    pub(super) namespace_wide: bool,
    pub(super) object: String,
    pub(super) alias: String,
    pub(super) span: Span,
}

pub(super) fn is_function_node(node: &SyntaxNode) -> bool {
    matches!(
        node.kind,
        SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
    )
}

pub(super) fn object_name_containing(unit: &SemanticUnit, span: Span) -> Option<String> {
    unit.tree.root.children.iter().find_map(|object| {
        matches!(
            object.kind,
            SyntaxKind::ClassDeclaration
                | SyntaxKind::InterfaceDeclaration
                | SyntaxKind::TraitDeclaration
                | SyntaxKind::EnumDeclaration
        )
        .then_some(object)
        .filter(|object| object.span.start <= span.start && span.end <= object.span.end)
        .and_then(|object| declaration_name(object, &unit.source))
    })
}

pub(super) fn implicit_receiver_span(node: &SyntaxNode, name: &str) -> Span {
    let offset = node.span.start + usize::from(name == "this");
    Span {
        file: node.span.file,
        start: offset,
        end: offset,
    }
}

pub(super) fn index_enclosing_function_spans(root: &SyntaxNode) -> BTreeMap<usize, Option<Span>> {
    fn visit(
        node: &SyntaxNode,
        enclosing_function: Option<Span>,
        spans: &mut BTreeMap<usize, Option<Span>>,
    ) {
        let enclosing_function = is_function_node(node)
            .then_some(node.span)
            .or(enclosing_function);
        spans.insert(node.span.start, enclosing_function);
        for child in &node.children {
            visit(child, enclosing_function, spans);
        }
    }

    let mut spans = BTreeMap::new();
    visit(root, None, &mut spans);
    spans
}

#[cfg(test)]
mod identity_tests {
    use super::{ObjectIdentity, ValueType};
    use crate::ScalarType;
    use std::collections::BTreeSet;

    #[test]
    fn native_parameter_order_is_irrelevant() {
        let identity = ObjectIdentity::new("/deps/witness", "Boxed")
            .with_type_arguments(vec![ValueType::Scalar(ScalarType::Int)]);
        let annotated = identity
            .clone()
            .with_native_parameters(vec!["T".to_owned()]);
        assert_eq!(identity, annotated);
        assert_eq!(identity.cmp(&annotated), std::cmp::Ordering::Equal);
        let wrappers: [fn(ValueType) -> ObjectIdentity; 3] = [
            |value| ObjectIdentity::new("/witness", "Outer").with_type_arguments(vec![value]),
            |value| ObjectIdentity::new("/witness", "Outer").with_application(value),
            |value| {
                ObjectIdentity::new("/witness", "Outer").with_native_arguments(
                    std::collections::BTreeMap::from([("T".to_owned(), value)]),
                )
            },
        ];
        for wrap in wrappers {
            let left = wrap(ValueType::Object(identity.clone()));
            let right = wrap(ValueType::Object(annotated.clone()));
            assert_eq!(left, right);
            assert_eq!(left.cmp(&right), std::cmp::Ordering::Equal);
        }
        let identities = BTreeSet::from([identity.clone(), annotated]);
        assert!(identities.contains(&identity));
        assert_eq!(identities.len(), 1);
        let different = ObjectIdentity::new("/deps/witness", "Boxed")
            .with_type_arguments(vec![ValueType::Scalar(ScalarType::String)]);
        assert_ne!(identity, different);
        assert_ne!(identity.cmp(&different), std::cmp::Ordering::Equal);
    }
}
