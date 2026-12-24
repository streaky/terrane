mod enums;

mod async_callables;
mod branch_storage;
mod call_support;
mod calls;
mod context;
mod display;
mod expressions;
mod guarded_arithmetic;
mod interpolation;
mod items;
mod members;
mod native_arguments;
mod native_bridge;
mod native_callable;
mod native_region;
pub(super) mod pipeline;
mod pipelines;
mod read_access;
mod shared_observation;
mod statements;
mod static_storage;
mod task_storage;
mod view_lengths;

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet, HashMap},
};

use num_bigint::BigInt;

use crate::{
    SourceFile,
    lowering::LoweringFailure,
    semantics::{
        CallableParameterType, InvocationMode, ObjectIdentity, SemanticPackage, SemanticUnit,
        TypedBinding, ValueType,
    },
};

// Bound speculative eager allocation; larger lists continue through ordinary geometric growth.
const LIST_PREALLOCATION_LIMIT_BYTES: usize = 256 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct LoweringSite {
    pub(super) function: u32,
    pub(super) file: u32,
    pub(super) line: u32,
    pub(super) column: u32,
    pub(super) end_line: u32,
    pub(super) end_column: u32,
}

type CallbackParameterKey = ((u32, usize, usize), usize);

#[derive(Default)]
pub(super) struct LoweringRegistry {
    /// Declaration identities named by emitted calls and first-class callable values.
    native_wrappers: RefCell<BTreeSet<crate::Span>>,
    pub(super) native_callback_interfaces: RefCell<BTreeSet<ObjectIdentity>>,
    pub(super) simple_standard_streams: bool,
    pub(super) typed_documents: crate::checked_program::walk::TypedDocumentOperations,
    pub(super) files: RefCell<Vec<String>>,
    pub(super) functions: RefCell<Vec<String>>,
    pub(super) sites: RefCell<Vec<LoweringSite>>,
    pub(super) descriptors: RefCell<Vec<(String, String)>>,
    pub(super) descriptor_ids: RefCell<BTreeMap<String, u32>>,
    static_symbols: Vec<String>,
    uses_shared_storage: Cell<bool>,
    native_cancellation: bool,
    projected_async_entry: bool,
    pub(super) uses_float_coercion_error: Cell<bool>,
    pub(super) uses_macro_operand_errors: Cell<bool>,
    pub(super) uses_mutable_callable: Cell<bool>,
    pub(super) uses_async_invocation_gate: Cell<bool>,
    pub(super) uses_async_mutable_state: Cell<bool>,
    pub(super) uses_consuming_callable: Cell<bool>,
    pub(super) uses_borrowed_mutable_callable: Cell<bool>,
    pub(super) uses_borrowed_consuming_callable: Cell<bool>,
    pub(super) mutable_native_callback_parameters: RefCell<BTreeSet<CallbackParameterKey>>,
    pub(super) borrowed_input_callables: RefCell<BTreeSet<super::borrowed_input_callable::Shape>>,
}

impl LoweringRegistry {
    fn ordinary_callable_constructor(&self, mode: InvocationMode, borrowed: bool) -> &'static str {
        match (mode, borrowed) {
            (InvocationMode::Shared, false) => "std::sync::Arc::new",
            (InvocationMode::Shared, true) => "std::boxed::Box::new",
            (InvocationMode::Mutable, false) => {
                self.uses_mutable_callable.set(true);
                "TerraneMutableCallable::new"
            }
            (InvocationMode::Mutable, true) => {
                self.uses_borrowed_mutable_callable.set(true);
                "TerraneBorrowedMutableCallable::new"
            }
            (InvocationMode::Consuming, false) => {
                self.uses_consuming_callable.set(true);
                "TerraneConsumingCallable::new"
            }
            (InvocationMode::Consuming, true) => {
                self.uses_borrowed_consuming_callable.set(true);
                "TerraneBorrowedConsumingCallable::new"
            }
        }
    }

    fn callable_constructor(
        &self,
        mode: InvocationMode,
        borrowed: bool,
        sync_parameters: Option<&[CallableParameterType]>,
    ) -> std::borrow::Cow<'static, str> {
        if let Some(shape) = sync_parameters.and_then(|parameters| {
            super::borrowed_input_callable::Shape::new(parameters, mode, borrowed)
        }) {
            let constructor = format!("{}::new", shape.name());
            self.borrowed_input_callables.borrow_mut().insert(shape);
            return std::borrow::Cow::Owned(constructor);
        }
        std::borrow::Cow::Borrowed(self.ordinary_callable_constructor(mode, borrowed))
    }

    // An annotation or emitted native signature can require a carrier even
    // when no local expression constructs it.
    pub(crate) fn require_type_support(&self, ty: &ValueType) {
        crate::semantics::walk_value_type(ty, &mut |ty| {
            let effects = match ty {
                ValueType::SharedReference(_) => {
                    self.uses_shared_storage.set(true);
                    return;
                }
                ValueType::Function(parameters, _, effects) => {
                    if let Some(shape) = super::borrowed_input_callable::Shape::new(
                        parameters,
                        effects.modes.written,
                        effects.borrowed_environment,
                    ) {
                        self.borrowed_input_callables.borrow_mut().insert(shape);
                        return;
                    }
                    effects
                }
                ValueType::AsyncFunction(_, _, _, effects) => effects,
                _ => return,
            };
            self.ordinary_callable_constructor(effects.modes.written, effects.borrowed_environment);
        });
    }

    pub(super) fn intern(values: &RefCell<Vec<String>>, value: &str) -> u32 {
        let mut values = values.borrow_mut();
        if let Some(index) = values.iter().position(|candidate| candidate == value) {
            return u32::try_from(index).expect("lowering registry index must fit u32");
        }
        let index = u32::try_from(values.len()).expect("lowering registry index must fit u32");
        values.push(value.to_owned());
        index
    }

    pub(super) fn register_site(
        &self,
        source_path: &str,
        function: &str,
        source: &SourceFile,
        span: crate::Span,
    ) -> u32 {
        let file = Self::intern(&self.files, source_path);
        let function = Self::intern(&self.functions, function);
        let (line, column) = source.line_column(span.start);
        let (end_line, end_column) = source.line_column(span.end);
        let candidate = LoweringSite {
            function,
            file,
            line: u32::try_from(line).expect("source line must fit u32"),
            column: u32::try_from(column).expect("source column must fit u32"),
            end_line: u32::try_from(end_line).expect("source line must fit u32"),
            end_column: u32::try_from(end_column).expect("source column must fit u32"),
        };
        let mut sites = self.sites.borrow_mut();
        if let Some(site) = sites.iter().position(|existing| existing == &candidate) {
            return u32::try_from(site).expect("lowering site index must fit u32");
        }
        let site = u32::try_from(sites.len()).expect("lowering site index must fit u32");
        assert_ne!(
            site,
            u32::MAX,
            "u32::MAX is reserved for an unattributed site"
        );
        sites.push(candidate);
        site
    }

    pub(super) fn register_descriptor(&self, identity: &str, source_name: &str) -> u32 {
        if let Some(id) = self.descriptor_ids.borrow().get(identity).copied() {
            return id;
        }
        let mut descriptors = self.descriptors.borrow_mut();
        let id = u32::try_from(descriptors.len()).expect("descriptor index must fit u32");
        descriptors.push((identity.to_owned(), source_name.to_owned()));
        self.descriptor_ids
            .borrow_mut()
            .insert(identity.to_owned(), id);
        id
    }
}

#[derive(Clone, Debug)]
pub(super) struct BoundedIntegerRange {
    pub(super) binding: crate::Span,
    pub(super) lower: BigInt,
    pub(super) upper: BigInt,
}

#[derive(Clone, Debug)]
pub(super) struct ListAppendBorrow {
    pub(super) binding: crate::Span,
    pub(super) vector: String,
}

#[derive(Clone, Debug)]
pub(super) struct IteratorListBuilder<'a> {
    pub(super) binding: crate::Span,
    pub(super) index: String,
    pub(super) index_read: String,
    pub(super) index_optional: bool,
    pub(super) end: String,
    pub(super) prefix: &'a [crate::syntax::SyntaxNode],
    pub(super) append: &'a crate::syntax::SyntaxNode,
    pub(super) value: &'a crate::syntax::SyntaxNode,
}

struct InlineCompletion {
    index: usize,
    split_routes: bool,
    routes: Cell<u8>,
}

// An inherited body is emitted for the descendant, but its syntax and
// reaching-flow facts belong to the declaring unit. Index each unit once.
#[derive(Default)]
struct UnitIndexes<'a> {
    binding_storage: std::cell::OnceCell<crate::semantics::BindingStorage<'a>>,
    task_writes: std::cell::OnceCell<task_storage::TaskWrites<'a>>,
    member_moves: std::cell::OnceCell<HashMap<crate::Span, Option<&'a crate::syntax::SyntaxNode>>>,
    inline_storage_extents: std::cell::OnceCell<HashMap<crate::Span, crate::Span>>,
    inline_routes: std::cell::OnceCell<statements::InlineRoutes>,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "these independent lexical control contexts are saved and restored separately"
)]
pub(super) struct Emitter<'a> {
    registry: &'a LoweringRegistry,
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    source: &'a SourceFile,
    output: String,
    failure: Option<LoweringFailure>,
    indent: usize,
    continue_label: Option<String>,
    break_label: Option<String>,
    loop_counter: usize,
    list_append_counter: usize,
    return_type: Option<ValueType>,
    parameter_types: Vec<(String, ValueType)>,
    borrowed_interpolation_key: Option<crate::Span>,
    namespace_initializer: Option<(String, String)>,
    propagate_errors: bool,
    discarded_call: Option<crate::Span>,
    function_errors: bool,
    try_counter: usize,
    current_error: Option<String>,
    current_function: Option<String>,
    current_object: Option<static_storage::ClassContext<'a>>,
    self_initializers: Vec<(crate::Span, ObjectIdentity)>,
    shared_async_receiver: bool,
    try_completion: bool,
    completion_label: Option<InlineCompletion>,
    duplicated_cleanup: bool,
    catch_label: Option<usize>,
    in_loop: bool,
    closure_depth: usize,
    assignment_target: bool,
    async_mutable_captures: BTreeMap<String, Option<crate::Span>>,
    bounded_integer_ranges: Vec<BoundedIntegerRange>,
    list_append_borrows: Vec<ListAppendBorrow>,
    borrowed_receiver_overrides: Vec<(crate::Span, String)>,
    native_regions: Vec<native_region::NativeRegion>,
    borrowed_native_leaf_exit: Option<crate::Span>,
    read_place_counter: usize,
    direct_await_operand: Option<(crate::Span, String)>,
    fresh_empty_lists: Vec<crate::Span>,
    active_function_bindings: HashMap<crate::Span, &'a TypedBinding>,
    branch_initializers: Vec<branch_storage::BranchInitializer>,
    view_lengths: BTreeMap<crate::Span, crate::Span>,
    writer_observations: RefCell<shared_observation::WriterObservations>,
    indexes: UnitIndexes<'a>,
    inactive_indexes: HashMap<u32, UnitIndexes<'a>>,
    active_local_functions: std::collections::BTreeSet<crate::Span>,
    debug_information: bool,
}

impl<'a> Emitter<'a> {
    pub(in crate::lowering) fn new(
        registry: &'a LoweringRegistry,
        package: &'a SemanticPackage,
        unit: &'a SemanticUnit,
        debug_information: bool,
    ) -> Self {
        Self {
            registry,
            package,
            unit,
            source: &unit.source,
            output: String::new(),
            failure: None,
            indent: 0,
            continue_label: None,
            break_label: None,
            loop_counter: 0,
            list_append_counter: 0,
            return_type: None,
            parameter_types: Vec::new(),
            borrowed_interpolation_key: None,
            namespace_initializer: None,
            propagate_errors: false,
            discarded_call: None,
            function_errors: false,
            try_counter: 0,
            current_error: None,
            current_function: None,
            current_object: None,
            self_initializers: Vec::new(),
            shared_async_receiver: false,
            try_completion: false,
            completion_label: None,
            duplicated_cleanup: false,
            catch_label: None,
            in_loop: false,
            closure_depth: 0,
            assignment_target: false,
            async_mutable_captures: BTreeMap::new(),
            bounded_integer_ranges: Vec::new(),
            list_append_borrows: Vec::new(),
            borrowed_receiver_overrides: Vec::new(),
            native_regions: Vec::new(),
            borrowed_native_leaf_exit: None,
            read_place_counter: 0,
            direct_await_operand: None,
            fresh_empty_lists: Vec::new(),
            active_function_bindings: HashMap::new(),
            branch_initializers: Vec::new(),
            view_lengths: BTreeMap::new(),
            writer_observations: RefCell::default(),
            indexes: UnitIndexes::default(),
            inactive_indexes: HashMap::new(),
            active_local_functions: std::collections::BTreeSet::new(),
            debug_information,
        }
    }

    fn with_source_unit<R>(
        &mut self,
        unit: &'a SemanticUnit,
        emit: impl FnOnce(&mut Self) -> R,
    ) -> R {
        if self.unit.source.id() == unit.source.id() {
            return emit(self);
        }
        let previous = self.unit;
        self.select_source_unit(unit);
        let result = emit(self);
        self.select_source_unit(previous);
        result
    }

    fn select_source_unit(&mut self, unit: &'a SemanticUnit) {
        let indexes = self
            .inactive_indexes
            .remove(&unit.source.id())
            .unwrap_or_default();
        self.inactive_indexes.insert(
            self.unit.source.id(),
            std::mem::replace(&mut self.indexes, indexes),
        );
        self.unit = unit;
        self.source = &unit.source;
    }
}
