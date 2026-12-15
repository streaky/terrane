//! Native loans use reaching values and backwards liveness over execution edges,
//! not source offsets. Rebinding kills the old value; aliases and closures retain
//! its origin only while a reachable use needs them. Finally blocks are routed
//! through each continuation, including loop exits.
use super::super::{
    bindings::{BindingEvent, span_key},
    prelude::*,
};
use super::{
    aggregate_loans::{
        self, AggregateLoanConflict, LenderInvalidation, LenderPlace, SourceCollector,
    },
    binding_identity_at,
    helper_loans::{self, HelperLoanInput, HelperLoanSummaries, HelperLoanWriter, HelperLoans},
};
use std::rc::Rc;

#[path = "live_sets.rs"]
mod live_sets;
use live_sets::LiveSets;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Exits {
    normal: usize,
    returned: usize,
    thrown: usize,
    broken: usize,
    continued: usize,
}

#[derive(Default)]
struct Step {
    span: Option<Span>,
    reads: BTreeSet<Span>,
    projected_read: Option<LenderPlace>,
    definition: Option<Span>,
    sources: BTreeSet<Span>,
    value_origins: BTreeSet<LenderPlace>,
    partial_writes: Vec<LenderPlace>,
    writer_transfers: Vec<WriterTransfer>,
    helper_result: bool,
    task: TaskLoans,
    next: Vec<usize>,
    previous: Vec<usize>,
    capture_region: Option<Span>,
}

type StorageAliases = BTreeMap<Span, BTreeSet<Span>>;

// Keep the lender and where it is stored separate. A whole/unknown storage
// path overlaps every read; copies and aliases don't inherit path precision.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
struct StoredLoan {
    lender: LenderPlace,
    storage: LoanStorage,
}

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
enum LoanStorage {
    Whole,
    Field(LenderPlace),
    Execution,
    TaskWrite {
        target: Rc<LenderPlace>,
        intermediate: bool,
    },
}

#[derive(Default)]
enum TaskLoans {
    #[default]
    None,
    Pending(Box<PendingInputs>),
    Await,
}

impl StoredLoan {
    fn whole(lender: LenderPlace) -> Self {
        Self {
            lender,
            storage: LoanStorage::Whole,
        }
    }

    fn reaches(&self, read: &LenderPlace) -> bool {
        match &self.storage {
            LoanStorage::Field(storage) => storage.overlaps(read),
            LoanStorage::Whole | LoanStorage::Execution | LoanStorage::TaskWrite { .. } => true,
        }
    }
}

type Lenders = BTreeMap<Span, Rc<BTreeSet<StoredLoan>>>;

#[derive(Default)]
struct LoanInputs {
    sources: BTreeSet<Span>,
    origins: BTreeSet<LenderPlace>,
}

#[derive(Default)]
struct PendingInputs {
    execution: LoanInputs,
    writes: Vec<WriterTransfer>,
}

#[derive(Default)]
struct WriterTransfer {
    // Canonical observer/backing stores; a projected write cannot replace
    // the whole owner. Keep the observer's distinct borrow of its storage.
    targets: Vec<(LenderPlace, bool, Option<Span>)>,
    inputs: LoanInputs,
    additional_stores: Option<Box<LoanInputs>>,
    replaces: bool,
}

fn reaching_lenders(
    state: &Lenders,
    sources: &BTreeSet<Span>,
    origins: &BTreeSet<LenderPlace>,
) -> Option<Rc<BTreeSet<StoredLoan>>> {
    let mut inherited = sources.iter().filter_map(|source| state.get(source));
    let mut lenders = if origins.is_empty() {
        inherited.next().cloned()
    } else {
        Some(Rc::new(
            origins.iter().cloned().map(StoredLoan::whole).collect(),
        ))
    };
    if let Some(lenders) = &mut lenders {
        for extra in inherited {
            if !Rc::ptr_eq(lenders, extra) && !extra.is_subset(lenders) {
                Rc::make_mut(lenders).extend(extra.iter().cloned());
            }
        }
    }
    // An input may be a projection or an alias: only the next destination
    // store can prove where its loans live.
    lenders.map(|lenders| {
        if lenders
            .iter()
            .any(|loan| matches!(loan.storage, LoanStorage::Field(_)))
        {
            Rc::new(
                lenders
                    .iter()
                    .map(|loan| match loan.storage {
                        LoanStorage::Field(_) => StoredLoan::whole(loan.lender.clone()),
                        _ => loan.clone(),
                    })
                    .collect(),
            )
        } else {
            lenders
        }
    })
}

fn define_lenders(state: &mut Lenders, target: Span, lenders: Option<Rc<BTreeSet<StoredLoan>>>) {
    if let Some(lenders) = lenders {
        state.insert(target, lenders);
    } else {
        state.remove(&target);
    }
}

fn extend_lenders(state: &mut Lenders, target: &LenderPlace, extra: &Rc<BTreeSet<StoredLoan>>) {
    let projected;
    let extra = if target.is_whole() {
        extra
    } else {
        projected = Rc::new(
            extra
                .iter()
                .map(|loan| StoredLoan {
                    lender: loan.lender.clone(),
                    storage: LoanStorage::Field(target.clone()),
                })
                .collect(),
        );
        &projected
    };
    if let Some(current) = state.get_mut(&target.owner) {
        if Rc::ptr_eq(current, extra) || extra.is_subset(current) {
            return;
        }
        Rc::make_mut(current).extend(extra.iter().cloned());
    } else {
        state.insert(target.owner, Rc::clone(extra));
    }
}

impl Step {
    fn live_reads(&self) -> impl Iterator<Item = LenderPlace> + '_ {
        self.projected_read.iter().cloned().chain(
            self.reads
                .iter()
                .filter(|_| self.projected_read.is_none())
                .copied()
                .map(LenderPlace::whole),
        )
    }

    fn record_call_result(
        &mut self,
        span: Span,
        call: &helper_loans::HelperCall<'_>,
        collector: &SourceCollector<'_>,
    ) {
        self.definition = Some(span);
        self.helper_result = true;
        let mut execution = LoanInputs::default();
        for argument in &call.arguments {
            if argument.lends_result {
                collector.collect_argument(argument, &mut self.sources, &mut self.value_origins);
            } else if call.is_async && !collector.symbolic {
                // Both an argument-place borrow and loans contained in a
                // by-value argument survive until this task finishes.
                collector.collect_argument(
                    argument,
                    &mut execution.sources,
                    &mut execution.origins,
                );
            }
        }
        if !execution.sources.is_empty() || !execution.origins.is_empty() {
            self.task = TaskLoans::Pending(Box::new(PendingInputs {
                execution,
                writes: Vec::new(),
            }));
        }
    }
    fn awaited_writes<'a>(
        &'a self,
        state: &'a Lenders,
    ) -> impl Iterator<Item = (&'a LenderPlace, &'a LenderPlace, bool)> + 'a {
        matches!(self.task, TaskLoans::Await)
            .then_some(&self.sources)
            .into_iter()
            .flatten()
            .filter_map(|source| state.get(source))
            .flat_map(|loans| loans.iter())
            .filter_map(|loan| match &loan.storage {
                LoanStorage::TaskWrite {
                    target,
                    intermediate,
                } => Some((target.as_ref(), &loan.lender, *intermediate)),
                _ => None,
            })
    }

    fn changes_lenders(&self) -> bool {
        self.definition.is_some()
            || !self.partial_writes.is_empty()
            || !self.writer_transfers.is_empty()
    }

    fn incoming_lenders(&self, state: &Lenders) -> Option<Rc<BTreeSet<StoredLoan>>> {
        let mut lenders = reaching_lenders(state, &self.sources, &self.value_origins);
        match &self.task {
            TaskLoans::Pending(inputs) => {
                if let Some(execution) =
                    reaching_lenders(state, &inputs.execution.sources, &inputs.execution.origins)
                {
                    let all = lenders.get_or_insert_with(Rc::default);
                    Rc::make_mut(all).extend(execution.iter().map(|loan| StoredLoan {
                        lender: loan.lender.clone(),
                        storage: LoanStorage::Execution,
                    }));
                }
                for write in &inputs.writes {
                    for (inputs, intermediate) in std::iter::once((&write.inputs, false)).chain(
                        write
                            .additional_stores
                            .as_deref()
                            .map(|inputs| (inputs, true)),
                    ) {
                        let Some(stored) =
                            reaching_lenders(state, &inputs.sources, &inputs.origins)
                        else {
                            continue;
                        };
                        let all = Rc::make_mut(lenders.get_or_insert_with(Rc::default));
                        for (target, _, _) in &write.targets {
                            let target = Rc::new(target.clone());
                            all.extend(stored.iter().map(|loan| StoredLoan {
                                lender: loan.lender.clone(),
                                storage: LoanStorage::TaskWrite {
                                    target: Rc::clone(&target),
                                    intermediate,
                                },
                            }));
                        }
                    }
                }
            }
            TaskLoans::Await => {
                if let Some(all) = &mut lenders
                    && all.iter().any(|loan| {
                        matches!(
                            loan.storage,
                            LoanStorage::Execution | LoanStorage::TaskWrite { .. }
                        )
                    })
                {
                    Rc::make_mut(all).retain(|loan| {
                        !matches!(
                            loan.storage,
                            LoanStorage::Execution | LoanStorage::TaskWrite { .. }
                        )
                    });
                    if all.is_empty() {
                        lenders = None;
                    }
                }
            }
            TaskLoans::None => {}
        }
        lenders
    }

    fn transfer(&self, state: &mut Lenders) {
        let lenders = self.incoming_lenders(state);
        // A task captures its writer arguments when constructed, but only
        // updates their backing storage on the paths where it is awaited.
        let mut awaiting = BTreeMap::<_, BTreeSet<_>>::new();
        for (target, lender, intermediate) in self.awaited_writes(state) {
            if !intermediate {
                let storage = if target.is_whole() {
                    LoanStorage::Whole
                } else {
                    LoanStorage::Field(target.clone())
                };
                awaiting
                    .entry(target.owner)
                    .or_default()
                    .insert(StoredLoan {
                        lender: lender.clone(),
                        storage,
                    });
            }
        }
        for (target, incoming) in awaiting {
            if let Some(current) = state.get_mut(&target) {
                if !incoming.is_subset(current) {
                    Rc::make_mut(current).extend(incoming);
                }
            } else {
                state.insert(target, Rc::new(incoming));
            }
        }
        let writes: Vec<_> = self
            .writer_transfers
            .iter()
            .map(|write| {
                (
                    write,
                    reaching_lenders(state, &write.inputs.sources, &write.inputs.origins),
                )
            })
            .collect();
        for (write, transferred) in writes {
            for (target, whole, retained_owner) in &write.targets {
                if write.replaces && *whole {
                    let mut transferred = transferred.clone();
                    if let Some(owner) = retained_owner {
                        let lenders = transferred.get_or_insert_with(|| Rc::new(BTreeSet::new()));
                        let owner = StoredLoan::whole(LenderPlace::whole(*owner));
                        if !lenders.contains(&owner) {
                            Rc::make_mut(lenders).insert(owner);
                        }
                    }
                    define_lenders(state, target.owner, transferred);
                } else if let Some(transferred) = &transferred {
                    extend_lenders(state, target, transferred);
                }
            }
        }
        if let Some(lenders) = &lenders {
            for target in &self.partial_writes {
                extend_lenders(state, target, lenders);
            }
        }
        if let Some(target) = self.definition {
            define_lenders(state, target, lenders);
        }
    }
}

pub(super) struct Flow {
    steps: Vec<Step>,
    entry: usize,
    live_after: LiveSets,
    aliases: Vec<Option<StorageAliases>>,
}

/// Function-wide point facts. A lexical use without a fact (such as a
/// capture or inline Rust) is not exonerated against any destination.
#[derive(Default)]
pub(crate) struct ReachingViewReads {
    reads: BTreeMap<(Span, Span), ViewRead>,
}

enum ViewRead {
    Unknown,
    Known(Rc<BTreeSet<StoredLoan>>),
}

impl ViewRead {
    fn merge(&mut self, extra: Self) {
        match (self, extra) {
            (fact, Self::Unknown) => *fact = Self::Unknown,
            (Self::Known(current), Self::Known(extra)) if !Rc::ptr_eq(current, &extra) => {
                if current.is_subset(&extra) {
                    *current = extra;
                } else if !extra.is_subset(current) {
                    Rc::make_mut(current).extend(extra.iter().cloned());
                }
            }
            _ => {}
        }
    }

    fn excludes(&self, destination: &LenderPlace) -> bool {
        let Self::Known(loans) = self else {
            return false;
        };
        let first = StoredLoan::whole(LenderPlace::whole(destination.owner));
        !loans
            .range(first..)
            .take_while(|loan| loan.lender.owner == destination.owner)
            .any(|loan| loan.lender.overlaps(destination))
    }
}

pub(crate) struct DestinationViewReads<'a> {
    unit: &'a SemanticUnit,
    reads: &'a ReachingViewReads,
    destination: LenderPlace,
}

impl ReachingViewReads {
    pub(crate) fn new(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        function: &SyntaxNode,
    ) -> Self {
        let scope = function.span;
        let views: BTreeSet<_> = unit
            .typed_bindings
            .iter()
            .filter(|binding| {
                binding.scope == Some(scope)
                    && matches!(
                        binding.value_type,
                        ValueType::Reference(_) | ValueType::MutableReference(_)
                    )
            })
            .map(|binding| Self::storage(unit, binding.span))
            .collect();
        let (steps, entry) = Flow::steps_with_mode(
            package,
            unit,
            function,
            Some(package.aggregate_helper_loans()),
        );
        let mut facts = Self::default();
        walk_lenders(&steps, entry, Lenders::new(), |_, step, state| {
            if let Some(read) = step.span {
                let key = span_key(read);
                // Call/capture steps also contain binding-level reads for
                // liveness; these are not exact lexical read occurrences.
                if unit.flow_read_bindings.contains_key(&key)
                    && let Some(&view) = unit.flow_binding_ids.get(&key)
                    && views.contains(&view)
                    && step.reads.contains(&view)
                {
                    facts.record(view, read, state.get(&view));
                }
            }
        });
        facts
    }

    fn record(&mut self, view: Span, read: Span, loans: Option<&Rc<BTreeSet<StoredLoan>>>) {
        let extra = loans.map_or(ViewRead::Unknown, |loans| ViewRead::Known(Rc::clone(loans)));
        // A later iteration or another continuation can bring a different
        // loan (or an unknown one) back to the same lexical occurrence.
        match self.reads.entry((view, read)) {
            std::collections::btree_map::Entry::Occupied(mut fact) => fact.get_mut().merge(extra),
            std::collections::btree_map::Entry::Vacant(fact) => {
                fact.insert(extra);
            }
        }
    }

    pub(crate) fn for_destination<'a>(
        &'a self,
        package: &SemanticPackage,
        unit: &'a SemanticUnit,
        place: &SyntaxNode,
    ) -> Option<DestinationViewReads<'a>> {
        Some(DestinationViewReads {
            unit,
            reads: self,
            destination: aggregate_loans::lender_place(package, unit, place)?,
        })
    }

    fn storage(unit: &SemanticUnit, declaration: Span) -> Span {
        unit.flow_binding_ids
            .get(&span_key(declaration))
            .copied()
            .unwrap_or(declaration)
    }
}

impl DestinationViewReads<'_> {
    pub(crate) fn confined(
        &self,
        package: &SemanticPackage,
        declaration: Span,
        mut accepts: impl FnMut(Span) -> bool,
    ) -> bool {
        let view = ReachingViewReads::storage(self.unit, declaration);
        package
            .binding_events
            .get(&span_key(view))
            .is_some_and(|events| {
                events.iter().all(|event| match event {
                    BindingEvent::Read { span, .. } => {
                        self.reads
                            .reads
                            .get(&(view, *span))
                            .is_some_and(|fact| fact.excludes(&self.destination))
                            || accepts(*span)
                    }
                    // Writes through a view are reads of the handle (above).
                    // Ordinary assignment retargets only this local storage.
                    BindingEvent::Write {
                        span,
                        declaration_store,
                        ..
                    } => *span == declaration || !*declaration_store,
                })
            })
    }
}

struct Builder<'a> {
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    steps: Vec<Step>,
    ordinary: bool,
    summaries: Option<&'a HelperLoanSummaries>,
    symbolic_result: Option<Span>,
    // Filled by the enclosing destination, consumed while descending into
    // each operand. Only conversions inside protected regions need edges.
    operand_checks: BTreeSet<Span>,
    // Nested finalizers can arrive here from many enclosing routes. Reuse
    // the same graph only when *all* continuations (including overrides)
    // agree. Distinct pending exits still keep their own lender histories.
    finalizers: BTreeMap<(Span, Exits), usize>,
    // Inspect only the outermost try: if it is synchronous, so are all
    // nested attempts; otherwise its async capture encloses them all.
    outer_try: Option<(usize, bool)>,
}

impl Builder<'_> {
    fn identity(&self, node: &SyntaxNode) -> Option<Span> {
        binding_identity_at(self.unit, node).or_else(|| {
            self.package
                .resolve_name_at(
                    self.unit,
                    node.span.start,
                    node_text(&self.unit.source, node),
                )
                .and_then(|symbol| symbol.declaration_span)
        })
    }

    fn reads(&self, node: &SyntaxNode, reads: &mut BTreeSet<Span>) {
        if node.kind == SyntaxKind::Name {
            reads.extend(self.identity(node));
        } else if self.ordinary
            && matches!(
                node.kind,
                SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock
            )
        {
            let identifiers =
                crate::rust_ir::rust_free_value_identifiers(node_text(&self.unit.source, node));
            reads.extend(identifiers.iter().filter_map(|identifier| {
                crate::lowering::rust_value_binding_at(self.unit, node.span.start, identifier)
                    .map(|(_, binding)| binding.span)
            }));
            return;
        }
        for (index, child) in node.children.iter().enumerate() {
            if super::super::scope_flow::is_flow_value_child(node, index, child) {
                self.reads(child, reads);
            }
        }
    }

    fn step(&mut self, step: Step) -> usize {
        let index = self.steps.len();
        self.steps.push(step);
        index
    }

    fn sequence(&mut self, nodes: &[SyntaxNode], mut exits: Exits) -> usize {
        for node in nodes.iter().rev() {
            exits.normal = self.build(node, exits);
        }
        exits.normal
    }

    fn condition(&mut self, condition: &SyntaxNode, yes: usize, no: usize, exits: Exits) -> usize {
        let next = match super::super::scope_flow::constant_boolean(self.unit, condition) {
            Some(true) => vec![yes],
            Some(false) => vec![no],
            None => vec![yes, no],
        };
        let branch = self.step(Step {
            next,
            ..Step::default()
        });
        self.build(
            condition,
            Exits {
                normal: branch,
                ..exits
            },
        )
    }

    fn if_statement(&mut self, node: &SyntaxNode, exits: Exits) -> usize {
        let Some(condition) = node.children.first() else {
            return exits.normal;
        };
        let Some(body) = node.children.get(1) else {
            return exits.normal;
        };
        let mut remaining = exits.normal;
        for clause in node.children.iter().skip(2).rev() {
            let Some(body) = clause
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Block)
            else {
                continue;
            };
            let yes = self.build(body, exits);
            remaining = if let Some(condition) = clause
                .children
                .iter()
                .find(|child| child.kind != SyntaxKind::Block)
            {
                self.condition(condition, yes, remaining, exits)
            } else {
                yes
            };
        }
        let yes = self.build(body, exits);
        self.condition(condition, yes, remaining, exits)
    }

    fn carries_loan(&self, value: &SyntaxNode) -> bool {
        if self.ordinary {
            return aggregate_loans::carries_loan(
                self.package,
                self.unit,
                value,
                self.symbolic_result.is_some(),
            );
        }
        infer_value_type(self.unit, value, &self.unit.typed_bindings)
            .ok()
            .flatten()
            .is_some_and(|ty| {
                super::field_has_native_loan(self.package, &ty)
                    || matches!(
                        ty,
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::Function(..)
                            | ValueType::AsyncFunction(..)
                    )
            })
    }
    fn loan_sources(&self, node: &SyntaxNode, sources: &mut BTreeSet<Span>) {
        if node.kind == SyntaxKind::Name && self.carries_loan(node) {
            sources.extend(self.identity(node));
        } else if self.carries_loan(node)
            && let Some((owner, _)) =
                super::super::calls::call_reference_origin(self.package, self.unit, node)
        {
            sources.insert(owner);
        }
        for (index, child) in node.children.iter().enumerate() {
            if super::super::scope_flow::is_flow_value_child(node, index, child) {
                self.loan_sources(child, sources);
            }
        }
    }
    // Reaching source values also carry closure-storage joins that are not
    // execution edges (notably a nonthrowing try body's catch aliases). Keep
    // these producer identities alongside ordinary storage liveness rather
    // than inventing a runtime path through the handler.
    fn loan_value_origins(&self, node: &SyntaxNode, origins: &mut BTreeSet<LenderPlace>) {
        if node.kind == SyntaxKind::Name
            && self.carries_loan(node)
            && let Some(reaching) =
                self.unit
                    .flow_read_bindings
                    .get(&(node.span.file, node.span.start, node.span.end))
        {
            for binding in reaching {
                if let Some(value) = super::find_binding_initializer(&self.unit.tree.root, *binding)
                {
                    origins.insert(LenderPlace::whole(value.span));
                }
            }
        }
        for (index, child) in node.children.iter().enumerate() {
            if super::super::scope_flow::is_flow_value_child(node, index, child) {
                self.loan_value_origins(child, origins);
            }
        }
    }

    fn record_loan_sources(&self, value: &SyntaxNode, event: &mut Step) {
        if self.ordinary {
            self.source_collector()
                .collect(value, &mut event.sources, &mut event.value_origins);
        } else {
            self.loan_sources(value, &mut event.sources);
            self.loan_value_origins(value, &mut event.value_origins);
        }
    }

    fn source_collector(&self) -> SourceCollector<'_> {
        SourceCollector {
            package: self.package,
            unit: self.unit,
            summaries: self
                .summaries
                .expect("ordinary loan flow has helper summaries"),
            symbolic: self.symbolic_result.is_some(),
        }
    }

    fn call_transfers(&self, node: &SyntaxNode, event: &mut Step) {
        let symbolic = self.symbolic_result.is_some();
        let Some(summaries) = self.summaries else {
            return;
        };
        let Some(call) = helper_loans::resolve(self.package, self.unit, node, summaries, symbolic)
        else {
            return;
        };
        let collector = self.source_collector();
        if (call.arguments.iter().any(|argument| argument.lends_result)
            || (call.is_async && !symbolic))
            && self.carries_loan(node)
        {
            event.record_call_result(node.span, &call, &collector);
        }
        for writes in &call.writes {
            self.call_writer_transfers(node.span, &call, writes, event);
        }
    }

    fn call_writer_transfers(
        &self,
        span: Span,
        call: &helper_loans::HelperCall<'_>,
        writes: &helper_loans::HelperWrites<'_>,
        event: &mut Step,
    ) {
        let summary = writes.summary;
        let collector = self.source_collector();
        for (&writer, stored) in &summary.writes {
            let writer_input = writer.previous_contents();
            let receiver = writer == HelperLoanWriter::Receiver;
            let additional_stores = summary
                .stored
                .get(&writer)
                .filter(|ever_stored| !ever_stored.is_subset(stored));
            if stored.iter().all(|&source| source == writer_input) && additional_stores.is_none() {
                continue;
            }
            let targets = if receiver {
                let Some(receiver) = call.receiver else {
                    continue;
                };
                aggregate_loans::write_targets(self.package, self.unit, receiver)
                    .into_iter()
                    .map(|target| (target, false, None))
                    .collect()
            } else {
                let Some(argument) = writes
                    .arguments
                    .iter()
                    .find(|argument| argument.input == writer_input)
                else {
                    continue;
                };
                aggregate_loans::writer_targets(self.package, self.unit, argument.value)
            };
            // Receiver writes already update one part of the receiver. A
            // mutable parameter can replace its entire pointee, but even that
            // leaves the caller's lifetime-bearing storage in place.
            let mut transfer = WriterTransfer {
                targets,
                ..WriterTransfer::default()
            };
            if transfer.targets.is_empty() {
                continue;
            }
            for argument in &writes.arguments {
                if argument.input != writer_input && stored.contains(&argument.input) {
                    collector.collect_argument(
                        argument,
                        &mut transfer.inputs.sources,
                        &mut transfer.inputs.origins,
                    );
                }
            }
            if let Some(ever_stored) = additional_stores {
                let mut additional = Box::<LoanInputs>::default();
                for argument in &writes.arguments {
                    let input = argument.input;
                    if input != writer_input
                        && ever_stored.contains(&input)
                        && !stored.contains(&input)
                    {
                        collector.collect_argument(
                            argument,
                            &mut additional.sources,
                            &mut additional.origins,
                        );
                    }
                }
                transfer.additional_stores = Some(additional);
            }
            if call.is_async {
                event.definition = Some(span);
                if matches!(event.task, TaskLoans::None) {
                    event.task = TaskLoans::Pending(Box::default());
                }
                if let TaskLoans::Pending(inputs) = &mut event.task {
                    inputs.writes.push(transfer);
                }
            } else {
                event.writer_transfers.push(transfer);
            }
        }
    }

    fn writer_assignment(&self, target: &SyntaxNode, value: &SyntaxNode, event: &mut Step) -> bool {
        let symbolic = self.symbolic_result.is_some();
        if !self.ordinary {
            return false;
        }
        let Ok(Some(ValueType::MutableReference(item))) =
            infer_value_type(self.unit, target, &self.unit.typed_bindings)
        else {
            return false;
        };
        if !aggregate_loans::may_contain_loan(self.package, item.value_type_ref(), symbolic) {
            return false;
        }
        let mut transfer = WriterTransfer {
            targets: aggregate_loans::writer_targets(self.package, self.unit, target),
            replaces: true,
            ..WriterTransfer::default()
        };
        self.source_collector().collect_stored(
            value,
            item.value_type_ref(),
            &mut transfer.inputs.sources,
            &mut transfer.inputs.origins,
        );
        event
            .reads
            .extend(transfer.targets.iter().map(|(target, _, _)| target.owner));
        event.writer_transfers.push(transfer);
        true
    }

    fn iteration_loan_entry(&mut self, node: &SyntaxNode, body_entry: usize) -> usize {
        if node.kind == SyntaxKind::ForStatement
            && let [target, collection, _body] = node.children.as_slice()
            && target.kind == SyntaxKind::ForTarget
        {
            let mut event = Step {
                next: vec![body_entry],
                ..Step::default()
            };
            event.reads.extend(self.identity(collection));
            if let Some(name) = target.children.first() {
                event.definition = self.identity(name);
            }
            if self.ordinary {
                self.record_loan_sources(collection, &mut event);
            } else {
                self.loan_sources(collection, &mut event.sources);
            }
            return self.step(event);
        }
        body_entry
    }

    fn loop_statement(&mut self, node: &SyntaxNode, exits: Exits) -> usize {
        if node.kind == SyntaxKind::ForStatement
            && let [initial, condition, update, body] = node.children.as_slice()
        {
            let gate = self.step(Step::default());
            let condition_entry = self.build(
                condition,
                Exits {
                    normal: gate,
                    ..exits
                },
            );
            let update_entry = self.build(
                update,
                Exits {
                    normal: condition_entry,
                    ..exits
                },
            );
            let body_entry = self.build(
                body,
                Exits {
                    normal: update_entry,
                    continued: update_entry,
                    broken: exits.normal,
                    ..exits
                },
            );
            self.steps[gate].next =
                match super::super::scope_flow::constant_boolean(self.unit, condition) {
                    Some(true) => vec![body_entry],
                    Some(false) => vec![exits.normal],
                    None => vec![body_entry, exits.normal],
                };
            return self.build(
                initial,
                Exits {
                    normal: condition_entry,
                    ..exits
                },
            );
        }
        let gate = self.step(Step::default());
        let body = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block);
        let condition = (node.kind == SyntaxKind::WhileStatement)
            .then(|| {
                node.children
                    .iter()
                    .find(|child| child.kind != SyntaxKind::Block)
            })
            .flatten();
        let condition_entry = condition.map_or(gate, |condition| {
            self.build(
                condition,
                Exits {
                    normal: gate,
                    ..exits
                },
            )
        });
        let body_entry = body.map_or(condition_entry, |body| {
            self.build(
                body,
                Exits {
                    normal: condition_entry,
                    broken: exits.normal,
                    continued: condition_entry,
                    ..exits
                },
            )
        });
        let body_entry = self.iteration_loan_entry(node, body_entry);
        self.steps[gate].next = match condition
            .and_then(|condition| super::super::scope_flow::constant_boolean(self.unit, condition))
        {
            Some(true) => vec![body_entry],
            Some(false) => vec![exits.normal],
            None => vec![body_entry, exits.normal],
        };
        if node.kind == SyntaxKind::ForStatement
            && let Some(collection) = node
                .children
                .iter()
                .rev()
                .find(|child| child.kind != SyntaxKind::Block)
        {
            return self.build(
                collection,
                Exits {
                    normal: gate,
                    ..exits
                },
            );
        }
        condition_entry
    }

    fn try_statement(&mut self, node: &SyntaxNode, exits: Exits) -> usize {
        let finally = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::FinallyClause);
        let routed = if let Some(finally) = finally {
            let mut route = |normal| {
                let exits = Exits { normal, ..exits };
                let key = (finally.span, exits);
                if let Some(&entry) = self.finalizers.get(&key) {
                    return entry;
                }
                let entry = self.build(finally, exits);
                self.finalizers.insert(key, entry);
                entry
            };
            Exits {
                normal: route(exits.normal),
                returned: route(exits.returned),
                thrown: route(exits.thrown),
                broken: route(exits.broken),
                continued: route(exits.continued),
            }
        } else {
            exits
        };
        let mut catches = Vec::new();
        let mut exhaustive = false;
        for clause in node
            .children
            .iter()
            .filter(|child| child.kind == SyntaxKind::CatchClause)
        {
            catches.push(self.build(clause, routed));
            let mut descriptors = clause
                .children
                .iter()
                .take_while(|child| child.kind == SyntaxKind::Name)
                .peekable();
            if self.ordinary
                && (descriptors.peek().is_none()
                    || descriptors.any(|descriptor| {
                        self.package
                            .resolve_name_at(
                                self.unit,
                                descriptor.span.start,
                                node_text(&self.unit.source, descriptor),
                            )
                            .is_some_and(|symbol| symbol.identity == "/core/errors::throwable")
                    }))
            {
                exhaustive = true;
                break;
            }
        }
        if !exhaustive {
            catches.push(routed.thrown);
        }
        let thrown = if catches.len() == 1 {
            catches[0]
        } else {
            self.step(Step {
                next: catches,
                ..Step::default()
            })
        };
        let body = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
            .map_or(routed.normal, |body| {
                self.build(body, Exits { thrown, ..routed })
            });
        if self.ordinary {
            // Aggregate storage reaches a handler only by executing an
            // operation that throws. A closure's capture is not a fork.
            return body;
        }
        // Native loan validation still models the captures of the generated
        // completion closure, including a statically non-throwing catch.
        let mut reads = BTreeSet::new();
        let mut capture_region = node.span;
        capture_region.end = node.span.start;
        for child in &node.children {
            if child.kind != SyntaxKind::FinallyClause {
                self.reads(child, &mut reads);
                capture_region.end = capture_region.end.max(child.span.end);
            }
        }
        self.step(Step {
            span: Some(node.span),
            reads,
            next: vec![body, thrown],
            capture_region: Some(capture_region),
            ..Step::default()
        })
    }

    fn switch_statement(&mut self, node: &SyntaxNode, exits: Exits) -> usize {
        let selector = node.switch_selector();
        let cases = node.switch_cases().collect::<Vec<_>>();
        let mut remaining = exits.normal;
        for case in cases.into_iter().rev() {
            let [header, body] = case.children.as_slice() else {
                continue;
            };
            let body = self.build(body, exits);
            if header.kind == SyntaxKind::MatchCatchAll {
                remaining = body;
            } else {
                for predicate in header.children.iter().rev() {
                    remaining = if selector.is_none() {
                        self.condition(predicate, body, remaining, exits)
                    } else {
                        let gate = self.step(Step {
                            next: vec![body, remaining],
                            ..Step::default()
                        });
                        self.build(
                            predicate,
                            Exits {
                                normal: gate,
                                ..exits
                            },
                        )
                    };
                }
            }
        }
        selector.map_or(remaining, |selector| {
            self.build(
                selector,
                Exits {
                    normal: remaining,
                    ..exits
                },
            )
        })
    }

    #[expect(
        clippy::too_many_lines,
        reason = "CFG node construction keeps syntax dispatch and value events together"
    )]
    fn build(&mut self, node: &SyntaxNode, mut exits: Exits) -> usize {
        if self.operand_checks.remove(&node.span) {
            exits.normal = self.fallible_step(exits.normal, exits.thrown);
        }
        if node.kind == SyntaxKind::BinaryExpression
            && let [left, right] = node.children.as_slice()
        {
            let operator = self.unit.source.text()[left.span.end..right.span.start].trim();
            if matches!(operator, "and" | "or") {
                let rhs = self.build(right, exits);
                let (yes, no) = if operator == "and" {
                    (rhs, exits.normal)
                } else {
                    (exits.normal, rhs)
                };
                return self.condition(left, yes, no, exits);
            }
        }
        match node.kind {
            SyntaxKind::IfStatement => return self.if_statement(node, exits),
            SyntaxKind::WhileStatement | SyntaxKind::ForStatement => {
                return self.loop_statement(node, exits);
            }
            SyntaxKind::TryStatement => {
                let outer = self.outer_try;
                if self.ordinary && outer.is_none() {
                    self.outer_try = Some((
                        node.span.start,
                        crate::syntax::contains_await(node, self.unit.source.text()),
                    ));
                }
                let entry = self.try_statement(node, exits);
                self.outer_try = outer;
                return entry;
            }
            SyntaxKind::SwitchStatement => return self.switch_statement(node, exits),
            SyntaxKind::MatchStatement | SyntaxKind::SelectStatement => {
                let mut entries = Vec::new();
                for case in &node.children {
                    if matches!(
                        case.kind,
                        SyntaxKind::MatchCase | SyntaxKind::SelectCase | SyntaxKind::ElseClause
                    ) {
                        entries.push(self.build(case, exits));
                    }
                }
                let gate = self.step(Step {
                    next: entries,
                    ..Step::default()
                });
                let selector = match node.kind {
                    SyntaxKind::MatchStatement => node.children.first(),
                    _ => None,
                };
                return if let Some(selector) = selector {
                    self.build(
                        selector,
                        Exits {
                            normal: gate,
                            ..exits
                        },
                    )
                } else {
                    gate
                };
            }
            SyntaxKind::CatchClause
            | SyntaxKind::FinallyClause
            | SyntaxKind::Block
            | SyntaxKind::ElseClause => {
                return self.sequence(&node.children, exits);
            }
            _ => {}
        }
        let destination = match node.kind {
            SyntaxKind::ReturnStatement => exits.returned,
            SyntaxKind::ThrowStatement => exits.thrown,
            SyntaxKind::BreakStatement => exits.broken,
            SyntaxKind::ContinueStatement => exits.continued,
            _ => exits.normal,
        };
        let mut event = Step {
            span: Some(node.span),
            next: vec![destination],
            ..Step::default()
        };
        if self.ordinary
            && self.symbolic_result.is_none()
            && self.outer_try.is_none()
            && node.kind == SyntaxKind::MemberExpression
            && let Some((place, _)) = self.package.plain_field_observation(self.unit, node)
        {
            // All operands are direct field projections; there is no other
            // evaluation or failure edge to build inside this observation.
            event.reads.insert(place.owner);
            event.projected_read = Some(place);
            return self.step(event);
        }
        if matches!(
            node.kind,
            SyntaxKind::Name | SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock
        ) {
            self.reads(node, &mut event.reads);
        }
        if self.ordinary
            && node.kind == SyntaxKind::UnaryExpression
            && node.unary_operator_text(self.unit.source.text()) == Some("await")
            && let Some(operand) = node.children.last()
            && self.carries_loan(operand)
        {
            // Give the completion its own value. Filtering the task binding
            // itself would also change other reaching paths and aliases.
            event.definition = Some(node.span);
            event.task = TaskLoans::Await;
            self.record_loan_sources(operand, &mut event);
        }
        if node.kind == SyntaxKind::ReturnStatement
            && let Some(result) = self.symbolic_result
            && let Some(value) = node.children.first()
        {
            event.definition = Some(result);
            self.record_loan_sources(value, &mut event);
        }
        // Borrowed inputs stay live through the call, not just their name reads.
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
        {
            if callee.kind == SyntaxKind::MemberExpression
                && let Some(receiver) = callee.children.first()
                && self.carries_loan(receiver)
            {
                self.reads(receiver, &mut event.reads);
            }
            for argument in &arguments.children {
                if self.carries_loan(argument) {
                    self.reads(argument, &mut event.reads);
                }
            }
            if callee.kind == SyntaxKind::MemberExpression
                && let Some(member) = callee.children.last()
                && let operation @ ("append" | "set" | "add") = node_text(&self.unit.source, member)
                && let Some(receiver) = callee.children.first()
                && let Ok(Some(ty)) =
                    infer_value_type(self.unit, receiver, &self.unit.typed_bindings)
                && let Some(argument) = super::super::collections::collection_mutator_value_argument(
                    operation, arguments,
                )
            {
                if self.ordinary
                    && let Some(destination) = aggregate_loans::stored_item(&ty, operation)
                    && aggregate_loans::may_contain_loan(
                        self.package,
                        destination,
                        self.symbolic_result.is_some(),
                    )
                {
                    event.partial_writes =
                        super::aggregate_loans::write_targets(self.package, self.unit, receiver);
                    self.source_collector().collect_stored(
                        argument,
                        destination,
                        &mut event.sources,
                        &mut event.value_origins,
                    );
                } else if !self.ordinary
                    && operation != "add"
                    && matches!(
                        ty,
                        ValueType::List(_) | ValueType::Map(_, _) | ValueType::UnorderedMap(_, _)
                    )
                {
                    event.definition = self.identity(receiver);
                    event.sources.extend(event.definition);
                    self.record_loan_sources(argument, &mut event);
                }
            }
            if self.ordinary {
                self.call_transfers(node, &mut event);
            }
        }
        // An assignment through a writer updates the original storage
        // instead of defining a new value for the writer itself.
        let writes_through = node.kind == SyntaxKind::Assignment
            && node
                .assignment_target()
                .zip(node.children.last())
                .is_some_and(|(target, value)| self.writer_assignment(target, value, &mut event));
        if !writes_through
            && matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
            && let Some(target) = if self.ordinary {
                node.assignment_target()
            } else {
                node.children
                    .first()
                    .filter(|target| target.kind == SyntaxKind::Name)
            }
        {
            let place = if self.ordinary {
                super::root_name(target)
            } else {
                Some(target)
            };
            event.definition = place.and_then(|place| self.identity(place)).or_else(|| {
                declared_bindings_at_node(self.unit, node)
                    .next()
                    .map(|binding| binding.span)
            });
            if self.ordinary && target.kind != SyntaxKind::Name {
                event.definition = None;
                event.partial_writes =
                    super::aggregate_loans::write_targets(self.package, self.unit, target);
                event
                    .reads
                    .extend(event.partial_writes.iter().map(|target| target.owner));
            } else if self.ordinary
                && let Some((start, true)) = self.outer_try
                && let Some(binding) = event.definition
                && binding.start < start
                && matches!(
                    self.unit.inferred_value_type(target),
                    Some(ValueType::Reference(_))
                )
            {
                // A completion closure can update a captured view, but the
                // caller cannot rely on it having released the old lifetime.
                event.sources.insert(binding);
            }
            if let Some(value) = node.children.last() {
                if self.ordinary {
                    self.source_collector().collect_assignment(
                        node,
                        target,
                        value,
                        &mut event.sources,
                        &mut event.value_origins,
                    );
                } else if self.carries_loan(value) {
                    // Reading an owned result from a native view does not
                    // transfer the view's lender into the destination.
                    self.record_loan_sources(value, &mut event);
                }
            }
        }
        if matches!(
            node.kind,
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
        ) {
            let mut captures = BTreeSet::new();
            self.reads(node, &mut captures);
            captures.retain(|span| {
                span.file != node.span.file
                    || span.start < node.span.start
                    || span.end > node.span.end
            });
            event.reads.extend(captures.iter().copied());
            event.sources = captures;
            event.definition = Some(node.span);
            return self.step(event);
        }
        if self.may_throw_here(node) {
            event.next.push(exits.thrown);
        }
        let mut next = self.step(event);
        // Build backwards. Final checks happen after all operands but
        // before committing a store; argument conversions happen between
        // operands, including inside nested contextual constructors.
        if self.ordinary
            && !self.steps[exits.thrown].next.is_empty()
            && super::super::contracts::precommit_failures(
                self.package,
                self.unit,
                node,
                &mut |span| {
                    self.operand_checks.insert(span);
                },
            )
        {
            next = self.fallible_step(next, exits.thrown);
        }
        for (index, child) in node.children.iter().enumerate().rev() {
            if super::super::scope_flow::is_flow_value_child(node, index, child) {
                next = self.build(
                    child,
                    Exits {
                        normal: next,
                        ..exits
                    },
                );
            }
        }
        if self.ordinary
            && node.kind == SyntaxKind::Assignment
            && let Some(target) = node.assignment_target()
        {
            // Evaluate the place, not the destination slot. A nested receiver
            // such as targets[i] in targets[i].value *is* a fallible read.
            let operands = match target.kind {
                SyntaxKind::IndexExpression => target.children.as_slice(),
                SyntaxKind::MemberExpression => &target.children[..1],
                _ => return next,
            };
            next = self.sequence(
                operands,
                Exits {
                    normal: next,
                    ..exits
                },
            );
        }
        next
    }

    fn fallible_step(&mut self, normal: usize, thrown: usize) -> usize {
        self.step(Step {
            next: vec![normal, thrown],
            ..Step::default()
        })
    }

    fn may_throw_here(&self, node: &SyntaxNode) -> bool {
        if !self.ordinary {
            return node.kind == SyntaxKind::CallExpression
                && node.children.first().is_some_and(|callee| {
                    function_contract_for_call(self.package, self.unit, callee).is_some_and(
                        |contract| contract.throws || self.unit.trait_call_throws(callee, contract),
                    )
                });
        }
        match node.kind {
            SyntaxKind::CallExpression => {
                let Some(callee) = node.children.first() else {
                    return false;
                };
                let contract = super::super::namespaces::function_contract_for_call_with_safety(
                    self.package,
                    self.unit,
                    callee,
                    crate::syntax::call_is_unsafe(node),
                );
                if let Some(contract) = contract {
                    if !contract.is_async
                        && (contract.throws || self.unit.trait_call_throws(callee, contract))
                    {
                        return true;
                    }
                } else if matches!(
                    self.unit.inferred_value_type(callee),
                    Some(ValueType::Function(_, _, effects)) if effects.requires_throwing_abi()
                ) {
                    return true;
                }
                // Contained panics reach local handlers even for a native
                // signature without `throws`. They are not new public effects.
                let unwind = self.package.profile.panic != crate::package::PanicProfile::Abort;
                match self.unit.checked_native_call_at(node.span) {
                    Some(CheckedNativeCall::Invocation { operation, .. }) => {
                        operation.immediate() && (unwind || operation.fallible())
                    }
                    Some(CheckedNativeCall::Scalar { .. } | CheckedNativeCall::Macro(_)) => unwind,
                    None => false,
                }
            }
            SyntaxKind::UnaryExpression
                if unary_operator_text(self.unit, node).as_deref() == Some("await") =>
            {
                self.unit
                    .checked_native_await_at(node.span)
                    .is_some_and(|plan| plan.result_error.is_some())
                    || node.children.last().is_some_and(|operand| {
                        !super::super::contracts::task_expression_throwables(
                            self.package,
                            self.unit,
                            operand,
                        )
                        .is_empty()
                    })
            }
            _ => false,
        }
    }
}

// Only joins retain a state. Straight-line events transfer it in place;
// branches initially fork by pointer, so read-only paths share their state.
fn walk_lenders(
    steps: &[Step],
    entry: usize,
    initial: Lenders,
    visit: impl FnMut(usize, &Step, &Lenders),
) {
    walk_lender_edges(steps, entry, initial, visit, |_, _, _| {});
}

fn walk_lender_edges(
    steps: &[Step],
    entry: usize,
    initial: Lenders,
    mut visit: impl FnMut(usize, &Step, &Lenders),
    mut incoming: impl FnMut(usize, usize, &Lenders),
) {
    let mut joins = BTreeMap::<usize, Rc<Lenders>>::new();
    let mut pending = vec![(entry, Rc::new(initial))];
    while let Some((mut index, mut state)) = pending.pop() {
        loop {
            let step = &steps[index];
            if step.previous.len() + usize::from(index == entry) > 1 {
                if let Some(join) = joins.get_mut(&index) {
                    if Rc::ptr_eq(join, &state) {
                        break;
                    }
                    let mut changed = false;
                    for (&binding, extra) in state.iter() {
                        if join.get(&binding).is_some_and(|current| {
                            Rc::ptr_eq(current, extra) || extra.is_subset(current)
                        }) {
                            continue;
                        }
                        let merged = Rc::make_mut(join)
                            .entry(binding)
                            .or_insert_with(|| Rc::clone(extra));
                        if !Rc::ptr_eq(merged, extra) {
                            Rc::make_mut(merged).extend(extra.iter().cloned());
                        }
                        changed = true;
                    }
                    if !changed {
                        break;
                    }
                    state = Rc::clone(join);
                } else {
                    joins.insert(index, Rc::clone(&state));
                }
            }
            visit(index, step, &state);
            if step.changes_lenders() {
                step.transfer(Rc::make_mut(&mut state));
            }
            let Some((&next, branches)) = step.next.split_first() else {
                break;
            };
            for &successor in &step.next {
                if steps[successor].previous.len() > 1 {
                    incoming(index, successor, &state);
                }
            }
            pending.extend(branches.iter().map(|&branch| (branch, Rc::clone(&state))));
            index = next;
        }
    }
}

fn function_steps(
    mut builder: Builder<'_>,
    function: &SyntaxNode,
    exits: Exits,
) -> (Vec<Step>, usize) {
    let entry = function
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Block)
        .map_or(exits.normal, |body| builder.build(body, exits));
    #[cfg(test)]
    super::super::scope_flow::FINALIZER_GRAPH_EDGES.with(|count| {
        count.set(
            count.get()
                + builder
                    .steps
                    .iter()
                    .map(|step| step.next.len())
                    .sum::<usize>(),
        );
    });
    for index in 0..builder.steps.len() {
        for offset in 0..builder.steps[index].next.len() {
            let successor = builder.steps[index].next[offset];
            builder.steps[successor].previous.push(index);
        }
    }
    (builder.steps, entry)
}

fn record_symbolic_writes(
    stored: &mut BTreeMap<HelperLoanWriter, BTreeSet<HelperLoanInput>>,
    writers: &BTreeMap<Span, HelperLoanWriter>,
    parameters: &BTreeMap<Span, HelperLoanInput>,
    targets: impl Iterator<Item = Span>,
    lenders: Option<&BTreeSet<StoredLoan>>,
) {
    if let Some(lenders) = lenders {
        for target in targets {
            if let Some(&writer) = writers.get(&target) {
                stored.entry(writer).or_default().extend(
                    lenders
                        .iter()
                        .filter_map(|source| parameters.get(&source.lender.owner))
                        .copied(),
                );
            }
        }
    }
}

/// Reachable use points in the ordinary (no capture fork) graph.
pub(super) struct CompletionReads {
    steps: Vec<Step>,
    uses: Vec<(Span, usize)>,
}

impl CompletionReads {
    pub(super) fn new(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        function: &SyntaxNode,
    ) -> Self {
        let (steps, entry) = Flow::steps_with_mode(
            package,
            unit,
            function,
            Some(package.aggregate_helper_loans()),
        );
        let mut uses = Vec::new();
        let mut pending = vec![entry];
        let mut visited = vec![false; steps.len()];
        while let Some(index) = pending.pop() {
            if std::mem::replace(&mut visited[index], true) {
                continue;
            }
            let step = &steps[index];
            if let Some(span) = step.span
                && !step.reads.is_empty()
            {
                uses.push((span, index));
            }
            pending.extend(step.next.iter().copied());
        }
        uses.sort_unstable_by_key(|&(span, _)| span);
        Self { steps, uses }
    }

    /// Follow each completion route from the actual transfer. A successful
    /// definition kills the old value; an operand or conversion failure has
    /// its own edge before that definition and still needs checking.
    pub(super) fn reads_after_transfer(&self, value: Span, binding: Span) -> Option<bool> {
        let first = self.uses.partition_point(|&(span, _)| span < value);
        let mut starts = self.uses[first..]
            .iter()
            .take_while(|&&(span, _)| span == value)
            .map(|&(_, index)| index)
            .filter(|&index| self.steps[index].reads.contains(&binding));
        let first = starts.next()?;
        let mut pending = Vec::new();
        for index in std::iter::once(first).chain(starts) {
            pending.extend(self.steps[index].next.iter().copied());
        }
        let mut visited = vec![false; self.steps.len()];
        while let Some(index) = pending.pop() {
            if std::mem::replace(&mut visited[index], true) {
                continue;
            }
            let step = &self.steps[index];
            if step.live_reads().any(|place| place.owner == binding) {
                return Some(true);
            }
            if step.definition != Some(binding) {
                pending.extend(step.next.iter().copied());
            }
        }
        Some(false)
    }
}

impl Flow {
    pub(super) fn new(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        function: &SyntaxNode,
    ) -> Self {
        Self::with_mode(package, unit, function, None)
    }

    /// Extra dependent uses introduced by calls, whose writes cannot be
    /// recovered from the reaching source-binding definitions alone.
    pub(super) fn callable_loan_uses(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        function: &SyntaxNode,
        carriers: &BTreeSet<Span>,
        uses: &mut super::CallableLoanUses,
    ) {
        let (steps, entry) = Self::steps_with_mode(
            package,
            unit,
            function,
            Some(package.aggregate_helper_loans()),
        );
        if !steps.iter().any(|step| {
            step.helper_result
                || !step.partial_writes.is_empty()
                || !step.writer_transfers.is_empty()
        }) {
            return;
        }
        let mut affected = BTreeSet::new();
        let mut latest = BTreeMap::<Span, Span>::new();
        walk_lenders(&steps, entry, Lenders::new(), |_, step, state| {
            let Some(span) = step.span else {
                return;
            };
            let mut record = |owner| {
                latest
                    .entry(owner)
                    .and_modify(|old| *old = (*old).max(span))
                    .or_insert(span);
            };
            let mut record_dependent = |owner, dependent| {
                if owner != dependent && carriers.contains(&dependent) {
                    uses.dependents.entry(owner).or_default().insert(dependent);
                }
            };
            for (&binding, owners) in step
                .reads
                .iter()
                .filter_map(|binding| state.get(binding).map(|owners| (binding, owners)))
            {
                for owner in owners
                    .iter()
                    .map(|loan| loan.lender.owner)
                    .filter(|owner| carriers.contains(owner))
                {
                    record(owner);
                    record_dependent(owner, binding);
                }
            }
            let inputs = (step.helper_result || !step.partial_writes.is_empty())
                .then_some((None, &step.sources, &step.value_origins))
                .into_iter()
                .chain(
                    step.writer_transfers
                        .iter()
                        .filter(|write| !write.targets.is_empty())
                        .map(|write| (Some(write), &write.inputs.sources, &write.inputs.origins)),
                );
            for (writer, sources, origins) in inputs {
                for owner in origins.iter().map(|place| place.owner).chain(
                    sources
                        .iter()
                        .filter_map(|source| state.get(source))
                        .flat_map(|loans| loans.iter().map(|loan| loan.lender.owner)),
                ) {
                    if carriers.contains(&owner) {
                        affected.insert(owner);
                        record(owner);
                        if let Some(writer) = writer {
                            for (target, _, _) in &writer.targets {
                                record_dependent(owner, target.owner);
                            }
                        } else {
                            for target in &step.partial_writes {
                                record_dependent(owner, target.owner);
                            }
                        }
                    }
                }
            }
            for (target, lender, intermediate) in step.awaited_writes(state) {
                if !intermediate && carriers.contains(&lender.owner) {
                    affected.insert(lender.owner);
                    record(lender.owner);
                    record_dependent(lender.owner, target.owner);
                }
            }
        });
        for owner in affected {
            let span = latest[&owner];
            uses.last
                .entry(owner)
                .and_modify(|old| *old = (*old).max(span))
                .or_insert(span);
        }
    }

    // Walk back only through the current storage and owner lifetimes.
    // A whole-binding assignment ends the path; a field write does not.
    fn storage_predecessors(
        &self,
        mut pending: Vec<usize>,
        storage: Span,
        owner: Span,
    ) -> BTreeSet<usize> {
        let mut visited = BTreeSet::new();
        while let Some(index) = pending.pop() {
            let step = &self.steps[index];
            if step.definition != Some(owner)
                && step.definition != Some(storage)
                && visited.insert(index)
            {
                pending.extend(&step.previous);
            }
        }
        visited
    }

    fn joined_consumption(
        &self,
        join: usize,
        storage: Span,
        owner: Span,
        loan_edges: Vec<usize>,
        candidates: &BTreeMap<usize, (Span, Span)>,
    ) -> Option<(Span, Span)> {
        // A move must both reach the join and share a storage lifetime
        // with an incoming loan. Walking back only from the join misses
        // replacements *before* the move on the consuming arm.
        let mut paths =
            self.storage_predecessors(self.steps[join].previous.clone(), storage, owner);
        if !candidates.keys().any(|index| paths.contains(index)) {
            return None;
        }
        let mut pending: Vec<_> = self
            .storage_predecessors(loan_edges, storage, owner)
            .into_iter()
            .filter(|&index| self.steps[index].next.len() > 1)
            .collect();
        let mut first = None;
        while let Some(index) = pending.pop() {
            if !paths.remove(&index) {
                continue;
            }
            if let Some(&(span, consumed)) = candidates.get(&index)
                && consumed == owner
                && first.is_none_or(|(old, _): (Span, Span)| span.start < old.start)
            {
                first = Some((span, owner));
            }
            pending.extend(&self.steps[index].next);
        }
        first
    }

    fn mutation_conflicts(
        &self,
        index: usize,
        state: &Lenders,
        unit: &SemanticUnit,
        place: &LenderPlace,
        actor: Option<Span>,
    ) -> bool {
        let step = &self.steps[index];
        // Inspect incoming loans, not the new contents this store introduces.
        let overlaps = |read: &LenderPlace| {
            Some(read.owner) != actor
                && state.get(&read.owner).is_some_and(|loans| {
                    loans.iter().any(|loan| {
                        loan.reaches(read)
                            && place.overlaps(&loan.lender)
                            // A mutable handle may be used again after writing
                            // through a reborrow. Its own direct loan is checked
                            // by the exclusive-loan rules, not as stored data.
                            && !unit.reference_provenance
                                .get(&(read.owner.start, read.owner.end))
                                .is_some_and(|origin| {
                                    origin.authority == ReferenceAuthority::Exclusive
                                        && origin.owner == loan.lender.owner
                                })
                    })
                })
        };
        step.live_reads().any(|read| overlaps(&read))
            || self.live_after.any(index, |read| {
                step.definition != Some(read.owner) && overlaps(read)
            })
    }

    fn incoming_storage(&self, unit: &SemanticUnit, function: &SyntaxNode) -> BTreeSet<Span> {
        let region = function.span;
        let is_in_region = |span: Span| {
            span.file == region.file && span.start >= region.start && span.end <= region.end
        };
        let mut incoming_storage = BTreeSet::new();
        if !self.steps.iter().any(|step| {
            !step.partial_writes.is_empty()
                || !step.writer_transfers.is_empty()
                || matches!(step.task, TaskLoans::Await)
                || step.definition.is_some_and(|target| !is_in_region(target))
        }) {
            return incoming_storage;
        }
        if let Some(body) = function
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        {
            incoming_storage.extend(unit.typed_bindings.iter().filter_map(|binding| {
                (is_in_region(binding.span)
                    && binding.span.end <= body.span.start
                    && matches!(
                        binding.value_type,
                        ValueType::Reference(_)
                            | ValueType::MutableReference(_)
                            | ValueType::SharedReference(_)
                    ))
                .then_some(binding.span)
            }));
        }
        if unit.functions.iter().any(|contract| {
            contract.span == region
                && contract.owner.is_some()
                && !contract.is_static
                && contract.exact_invocation_mode != crate::invocation::InvocationMode::Consuming
        }) {
            incoming_storage.insert(super::super::model::implicit_receiver_span(
                function, "this",
            ));
        }
        incoming_storage
    }

    fn escaping_lender(
        step: &Step,
        state: &Lenders,
        region: Span,
        incoming_storage: &BTreeSet<Span>,
    ) -> Option<Span> {
        let is_in_region = |span: Span| {
            span.file == region.file && span.start >= region.start && span.end <= region.end
        };
        let is_external = |span| !is_in_region(span) || incoming_storage.contains(&span);
        // An intermediate store must have a valid lender even if the
        // destination is replaced again before this function returns.
        let local_lender = |sources: &BTreeSet<Span>, origins: &BTreeSet<LenderPlace>| {
            origins
                .iter()
                .chain(
                    sources
                        .iter()
                        .filter_map(|source| state.get(source))
                        .flat_map(|loans| loans.iter().map(|loan| &loan.lender)),
                )
                .map(|loan| loan.owner)
                .find(|&owner| !is_external(owner))
        };
        let external_store = step
            .partial_writes
            .iter()
            .any(|target| is_external(target.owner))
            || step.definition.is_some_and(|target| !is_in_region(target));
        external_store
            .then(|| local_lender(&step.sources, &step.value_origins))
            .flatten()
            .or_else(|| {
                step.writer_transfers.iter().find_map(|write| {
                    if !write
                        .targets
                        .iter()
                        .any(|(target, _, _)| is_external(target.owner))
                    {
                        return None;
                    }
                    std::iter::once(&write.inputs)
                        .chain(write.additional_stores.as_deref())
                        .find_map(|inputs| local_lender(&inputs.sources, &inputs.origins))
                })
            })
            .or_else(|| {
                step.awaited_writes(state)
                    .find(|(target, lender, _)| {
                        is_external(target.owner) && !is_external(lender.owner)
                    })
                    .map(|(_, lender, _)| lender.owner)
            })
    }

    fn record_joined_loans(
        &self,
        from: usize,
        index: usize,
        state: &Lenders,
        consumed: &BTreeSet<Span>,
        joined: &mut BTreeMap<(usize, Span, Span), Vec<usize>>,
    ) {
        if consumed.is_empty() {
            return;
        }
        let step = &self.steps[index];
        let mut record = |read: &LenderPlace| {
            let binding = read.owner;
            if step.definition != Some(binding)
                && let Some(owners) = state.get(&binding)
            {
                let mut previous = None;
                for owner in owners
                    .iter()
                    .filter(|loan| loan.reaches(read))
                    .map(|loan| loan.lender.owner)
                    .filter(|owner| consumed.contains(owner))
                {
                    if previous.replace(owner) == Some(owner) {
                        continue;
                    }
                    let edges = joined.entry((index, binding, owner)).or_default();
                    if edges.last() != Some(&from) {
                        edges.push(from);
                    }
                }
            }
        };
        self.live_after.for_each(index, &mut record);
        for read in step.live_reads() {
            record(&read);
        }
    }

    pub(super) fn aggregate_loan_conflict(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        function: &SyntaxNode,
        invalidations: &BTreeMap<Span, Vec<LenderInvalidation>>,
    ) -> Option<AggregateLoanConflict> {
        let flow = Self::with_mode(
            package,
            unit,
            function,
            Some(package.aggregate_helper_loans()),
        );
        let incoming_storage = flow.incoming_storage(unit, function);
        let mut conflict = None;
        let mut candidates = BTreeMap::new();
        let mut joined = BTreeMap::<_, Vec<usize>>::new();
        let consumed: BTreeSet<_> = if flow.steps.iter().any(|step| step.previous.len() > 1) {
            invalidations
                .values()
                .flatten()
                .filter_map(|invalidation| match invalidation {
                    LenderInvalidation::Consume(owner) => Some(*owner),
                    _ => None,
                })
                .collect()
        } else {
            BTreeSet::new()
        };
        walk_lender_edges(
            &flow.steps,
            flow.entry,
            Lenders::new(),
            |index, step, state| {
                let Some(span) = step.span else {
                    return;
                };
                if conflict
                    .as_ref()
                    .is_some_and(|first: &AggregateLoanConflict| span.start >= first.span().start)
                {
                    return;
                }
                if let Some(owner) =
                    Self::escaping_lender(step, state, function.span, &incoming_storage)
                {
                    conflict = Some(AggregateLoanConflict::Escape { span, owner });
                    return;
                }
                for invalidation in invalidations.get(&span).into_iter().flatten() {
                    let owner = match invalidation {
                        LenderInvalidation::Consume(owner) | LenderInvalidation::Replace(owner) => {
                            *owner
                        }
                        LenderInvalidation::Mutate { place, actor } => {
                            if flow.mutation_conflicts(index, state, unit, place, *actor) {
                                conflict = Some(AggregateLoanConflict::Invalidation {
                                    span,
                                    owner: place.owner,
                                });
                                break;
                            }
                            continue;
                        }
                    };
                    if flow.live_after.any(index, |read| {
                        // A definition's future reads refer to the new value.
                        step.definition != Some(read.owner)
                            && state.get(&read.owner).is_some_and(|loans| {
                                loans
                                    .iter()
                                    .any(|loan| loan.lender.owner == owner && loan.reaches(read))
                            })
                    }) {
                        conflict = Some(AggregateLoanConflict::Invalidation { span, owner });
                        break;
                    } else if matches!(invalidation, LenderInvalidation::Consume(_))
                        && !consumed.is_empty()
                        && state
                            .values()
                            .any(|loans| loans.iter().any(|loan| loan.lender.owner == owner))
                    {
                        candidates.insert(index, (span, owner));
                    }
                }
            },
            |from, index, state| {
                flow.record_joined_loans(from, index, state, &consumed, &mut joined);
            },
        );
        if !candidates.is_empty() {
            for ((index, binding, owner), edges) in joined {
                if let Some((span, owner)) =
                    flow.joined_consumption(index, binding, owner, edges, &candidates)
                    && conflict
                        .as_ref()
                        .is_none_or(|first| span.start < first.span().start)
                {
                    conflict = Some(AggregateLoanConflict::Invalidation { span, owner });
                }
            }
        }
        conflict
    }

    fn helper_steps(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        function: &SyntaxNode,
        summaries: &HelperLoanSummaries,
    ) -> (Vec<Step>, usize) {
        function_steps(
            Builder {
                package,
                unit,
                steps: vec![Step::default(), Step::default()],
                ordinary: true,
                summaries: Some(summaries),
                symbolic_result: Some(function.span),
                operand_checks: BTreeSet::new(),
                finalizers: BTreeMap::new(),
                outer_try: None,
            },
            function,
            Exits {
                normal: 0,
                returned: 0,
                thrown: 1,
                broken: 0,
                continued: 0,
            },
        )
    }

    fn helper_inputs(
        package: &SemanticPackage,
        function: &SyntaxNode,
        contract: &FunctionContract,
        summaries: &HelperLoanSummaries,
    ) -> (
        BTreeMap<Span, HelperLoanWriter>,
        BTreeMap<Span, HelperLoanInput>,
        Lenders,
    ) {
        let mut writers = BTreeMap::new();
        let mut parameters = BTreeMap::new();
        for (index, parameter) in contract.parameters.iter().enumerate() {
            if parameter
                .value_type
                .as_ref()
                .is_some_and(|ty| aggregate_loans::may_contain_loan(package, ty, true))
            {
                parameters.insert(parameter.span, HelperLoanInput::Parameter(index));
            }
            let writer = HelperLoanWriter::Parameter(index);
            if summaries[&contract.span].writes.contains_key(&writer) {
                writers.insert(parameter.span, writer);
            }
        }
        let mut initial: Lenders = parameters
            .keys()
            .map(|&span| {
                (
                    span,
                    Rc::new(BTreeSet::from([StoredLoan::whole(LenderPlace::whole(
                        span,
                    ))])),
                )
            })
            .collect();
        if contract.owner.is_some() && !contract.is_static {
            let receiver = super::super::model::implicit_receiver_span(function, "this");
            // Reading a generic field retains the loans already in `this`, not
            // a borrow of `this` itself. Use the declaration span to mark that
            // symbolic input separately from the receiver's storage identity.
            parameters.insert(function.span, HelperLoanInput::ReceiverContents);
            parameters.insert(receiver, HelperLoanInput::ReceiverPlace);
            if summaries[&contract.span]
                .writes
                .contains_key(&HelperLoanWriter::Receiver)
            {
                writers.insert(receiver, HelperLoanWriter::Receiver);
            }
            initial.insert(
                receiver,
                Rc::new(BTreeSet::from([StoredLoan::whole(LenderPlace::whole(
                    function.span,
                ))])),
            );
        }
        (writers, parameters, initial)
    }

    pub(super) fn summarize_helper(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        function: &SyntaxNode,
        contract: &FunctionContract,
        summaries: &HelperLoanSummaries,
    ) -> HelperLoans {
        let (writers, parameters, initial) =
            Self::helper_inputs(package, function, contract, summaries);
        let (steps, entry) = Self::helper_steps(package, unit, function, summaries);
        let mut summary = HelperLoans {
            writes: writers
                .values()
                .map(|&writer| (writer, BTreeSet::new()))
                .collect(),
            ..HelperLoans::default()
        };
        walk_lenders(&steps, entry, initial, |index, step, state| {
            if index == 0
                && let Some(result) = state.get(&function.span)
            {
                summary.result.extend(
                    result
                        .iter()
                        .filter(|loan| {
                            !matches!(
                                loan.storage,
                                LoanStorage::Execution | LoanStorage::TaskWrite { .. }
                            )
                        })
                        .filter_map(|loan| parameters.get(&loan.lender.owner))
                        .copied(),
                );
            }
            if index < 2 {
                for &parameter in writers.keys() {
                    record_symbolic_writes(
                        &mut summary.writes,
                        &writers,
                        &parameters,
                        std::iter::once(parameter),
                        state.get(&parameter).map(Rc::as_ref),
                    );
                }
            }
            if !step.partial_writes.is_empty() {
                let lenders = reaching_lenders(state, &step.sources, &step.value_origins);
                record_symbolic_writes(
                    &mut summary.stored,
                    &writers,
                    &parameters,
                    step.partial_writes.iter().map(|target| target.owner),
                    lenders.as_deref(),
                );
            }
            for write in &step.writer_transfers {
                for inputs in
                    std::iter::once(&write.inputs).chain(write.additional_stores.as_deref())
                {
                    let lenders = reaching_lenders(state, &inputs.sources, &inputs.origins);
                    record_symbolic_writes(
                        &mut summary.stored,
                        &writers,
                        &parameters,
                        write.targets.iter().map(|(target, _, _)| target.owner),
                        lenders.as_deref(),
                    );
                }
            }
            for (target, lender, _) in step.awaited_writes(state) {
                if let (Some(&writer), Some(&source)) =
                    (writers.get(&target.owner), parameters.get(&lender.owner))
                {
                    summary.stored.entry(writer).or_default().insert(source);
                }
            }
        });
        if contract.owner_identity.is_some()
            && !contract.is_static
            && contract.name == "construct"
            && let Some(stores) = summary.stored.get(&HelperLoanWriter::Receiver)
        {
            // Construction returns the newly initialized receiver. Its ABI
            // ties store inputs to that value's field lifetime, including
            // intermediate stores that constrained the same Rust storage.
            summary.result.extend(
                stores
                    .iter()
                    .copied()
                    .filter(|input| matches!(input, HelperLoanInput::Parameter(_))),
            );
        }
        summary
    }

    fn steps_with_mode(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        function: &SyntaxNode,
        summaries: Option<&HelperLoanSummaries>,
    ) -> (Vec<Step>, usize) {
        let ordinary = summaries.is_some();
        let builder = Builder {
            package,
            unit,
            steps: vec![Step::default()],
            ordinary,
            summaries,
            symbolic_result: None,
            operand_checks: BTreeSet::new(),
            finalizers: BTreeMap::new(),
            outer_try: None,
        };
        let exits = Exits {
            normal: 0,
            returned: 0,
            thrown: 0,
            broken: 0,
            continued: 0,
        };
        function_steps(builder, function, exits)
    }

    fn with_mode(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        function: &SyntaxNode,
        summaries: Option<&HelperLoanSummaries>,
    ) -> Self {
        let (steps, entry) = Self::steps_with_mode(package, unit, function, summaries);
        let mut flow = Self {
            live_after: LiveSets::new(&steps),
            steps,
            entry,
            aliases: Vec::new(),
        };
        if summaries.is_none() {
            flow.aliases = flow.storage_aliases(package, unit);
        }
        flow
    }

    fn storage_aliases(
        &self,
        package: &SemanticPackage,
        unit: &SemanticUnit,
    ) -> Vec<Option<StorageAliases>> {
        let copied = unit
            .typed_bindings
            .iter()
            .filter(|binding| package.native_value_is_copyable(&binding.value_type))
            .map(|binding| binding.span)
            .collect::<BTreeSet<_>>();
        let mut aliases = vec![None::<StorageAliases>; self.steps.len()];
        loop {
            let mut changed = false;
            for index in (0..self.steps.len()).rev() {
                let step = &self.steps[index];
                let mut incoming = (index == self.entry).then(StorageAliases::new);
                for &previous in &step.previous {
                    if let Some(state) = &aliases[previous] {
                        let merged = incoming.get_or_insert_with(StorageAliases::new);
                        for (binding, sources) in state {
                            merged.entry(*binding).or_default().extend(sources);
                        }
                    }
                }
                let Some(mut state) = incoming else {
                    continue;
                };
                if let Some(definition) = step.definition {
                    let mut sources = step.sources.clone();
                    for source in &step.sources {
                        if let Some(inherited) = state.get(source) {
                            sources.extend(inherited);
                        }
                    }
                    // Copy views snapshot the reaching loan, not the source
                    // variable's storage region. Later assignments to that
                    // variable must not retroactively lend to the snapshot.
                    sources.retain(|source| !copied.contains(source));
                    sources.remove(&definition);
                    state.remove(&definition);
                    if !sources.is_empty() {
                        state.insert(definition, sources);
                    }
                }
                if aliases[index].as_ref() != Some(&state) {
                    aliases[index] = Some(state);
                    changed = true;
                }
            }
            if !changed {
                return aliases;
            }
        }
    }

    pub(super) fn reads_after_without_rewrite(
        &self,
        statement: &SyntaxNode,
        binding: Span,
    ) -> bool {
        let finally = statement
            .children
            .iter()
            .find(|clause| clause.kind == SyntaxKind::FinallyClause)
            .map(|clause| clause.span);
        let statement = statement.span;
        let mut pending = self
            .steps
            .iter()
            .filter(|step| {
                step.capture_region
                    .is_some_and(|region| region.start == statement.start)
            })
            .flat_map(|step| step.next.iter().map(|next| (*next, false, false)))
            .collect::<Vec<_>>();
        let mut visited = vec![[[false; 2]; 2]; self.steps.len()];
        while let Some((index, mut outside, restored)) = pending.pop() {
            let step = &self.steps[index];
            outside |= step.span.is_some_and(|span| {
                span.file == statement.file
                    && (span.start < statement.start || span.end > statement.end)
            });
            let finally_rewrite = step.definition == Some(binding)
                && finally.is_some_and(|clause| {
                    step.span.is_some_and(|span| {
                        clause.file == span.file
                            && clause.start <= span.start
                            && span.end <= clause.end
                    })
                });
            let restored = restored || finally_rewrite;
            if std::mem::replace(
                &mut visited[index][usize::from(outside)][usize::from(restored)],
                true,
            ) {
                continue;
            }
            if outside && !restored && step.reads.contains(&binding) {
                return true;
            }
            pending.extend(step.next.iter().map(|next| (*next, outside, restored)));
        }
        false
    }

    pub(super) fn completion_reads_without_rewrite(
        &self,
        statement: &SyntaxNode,
        value: Span,
        binding: Span,
    ) -> bool {
        fn handlers(node: &SyntaxNode, spans: &mut Vec<Span>) {
            if matches!(
                node.kind,
                SyntaxKind::FinallyClause | SyntaxKind::CatchClause
            ) {
                spans.push(node.span);
            }
            if !matches!(
                node.kind,
                SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
            ) {
                for child in &node.children {
                    handlers(child, spans);
                }
            }
        }
        let contains = |outer: Span, inner: Span| {
            outer.file == inner.file && outer.start <= inner.start && inner.end <= outer.end
        };
        let mut handler_spans = Vec::new();
        handlers(statement, &mut handler_spans);
        let separate_handlers = statement
            .children
            .iter()
            .filter(|clause| {
                matches!(
                    clause.kind,
                    SyntaxKind::CatchClause | SyntaxKind::FinallyClause
                ) && !contains(clause.span, value)
            })
            .map(|clause| clause.span)
            .collect::<Vec<_>>();
        // Start at the actual transfer, not the closure's synthetic capture
        // edge: an exception before that transfer has not consumed the value.
        // Nested finally continuations then prove restoration on the path to
        // an enclosing catch, including the throwing continuation.
        let mut pending = self
            .steps
            .iter()
            .filter(|step| step.capture_region.is_none() && step.span == Some(value))
            .flat_map(|step| step.next.iter().copied())
            .collect::<Vec<_>>();
        // Catch storage shares the closure even when its source operations do
        // not throw. Retain that capture obligation at the innermost boundary,
        // so enclosing handlers still pass through intervening finalizers.
        let innermost = self
            .steps
            .iter()
            .filter_map(|step| step.capture_region)
            .filter(|region| contains(*region, value))
            .min_by_key(|region| region.end - region.start);
        if let Some(region) = innermost {
            pending.extend(
                self.steps
                    .iter()
                    .filter(|step| step.capture_region == Some(region))
                    .filter_map(|step| step.next.get(1).copied()),
            );
        }
        let mut visited = vec![false; self.steps.len()];
        while let Some(index) = pending.pop() {
            if std::mem::replace(&mut visited[index], true) {
                continue;
            }
            let step = &self.steps[index];
            let outside = step
                .span
                .is_some_and(|span| !contains(statement.span, span));
            let handler = step.span.is_some_and(|span| {
                separate_handlers
                    .iter()
                    .any(|clause| contains(*clause, span))
            });
            if step.capture_region.is_none()
                && (outside || handler)
                && step.reads.contains(&binding)
            {
                return true;
            }
            // A body-only rewrite still cannot restore a separate completion
            // capture. Handler rewrites and ordinary subsequent assignments
            // can, but only on paths that actually execute the definition.
            if step.definition == Some(binding)
                && (outside
                    || step.span.is_some_and(|span| {
                        handler_spans.iter().any(|clause| contains(*clause, span))
                    }))
            {
                continue;
            }
            pending.extend(step.next.iter().copied());
        }
        false
    }

    pub(super) fn live_origins(&self, origin: Span) -> BTreeSet<Span> {
        let mut reaching = vec![None::<BTreeSet<Span>>; self.steps.len()];
        loop {
            let mut changed = false;
            for index in (0..self.steps.len()).rev() {
                let step = &self.steps[index];
                let mut values = (index == self.entry).then(BTreeSet::new);
                for &previous in &step.previous {
                    if let Some(incoming) = &reaching[previous] {
                        values
                            .get_or_insert_with(BTreeSet::new)
                            .extend(incoming.iter().copied());
                    }
                }
                let Some(mut values) = values else {
                    continue;
                };
                if let Some(definition) = step.definition {
                    let carries = step.span.is_some_and(|span| {
                        span.file == origin.file
                            && span.start <= origin.start
                            && origin.end <= span.end
                    }) || step.value_origins.contains(&LenderPlace::whole(origin))
                        || step.sources.iter().any(|source| values.contains(source));
                    values.remove(&definition);
                    if carries {
                        values.insert(definition);
                    }
                }
                // Rust storage regions join at control-flow merges even when an
                // alias and a new lender were introduced on opposite branches.
                // Use the current alias state so a dominating rewrite still
                // kills dependencies of the replaced value.
                if let Some(aliases) = &self.aliases[index] {
                    loop {
                        let mut joined = false;
                        for (alias, sources) in aliases {
                            if !sources.is_disjoint(&values) {
                                joined |= values.insert(*alias);
                            }
                        }
                        if !joined {
                            break;
                        }
                    }
                }
                if reaching[index].as_ref() != Some(&values) {
                    reaching[index] = Some(values);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut live = BTreeSet::new();
        let mut captures = Vec::new();
        // A loan produced into hoisted storage inside a try also borrows the
        // closure's captures, even though it does not reach the entry step.
        // Keep its lenders stable throughout the body/catch capture boundary.
        captures.extend(self.steps.iter().filter_map(|step| {
            step.capture_region.filter(|region| {
                region.file == origin.file
                    && region.start <= origin.start
                    && origin.end <= region.end
            })
        }));
        for (index, step) in self.steps.iter().enumerate() {
            let Some(values) = &reaching[index] else {
                continue;
            };
            if self
                .live_after
                .any(index, |read| values.contains(&read.owner))
                || !values.is_disjoint(&step.reads)
            {
                live.extend(step.span);
                captures.extend(step.capture_region);
            }
        }
        for step in &self.steps {
            if let Some(span) = step.span
                && captures.iter().any(|region| {
                    region.file == span.file && region.start <= span.start && span.end <= region.end
                })
            {
                live.insert(span);
            }
        }
        live
    }
}

#[cfg(test)]
#[test]
fn view_reads_at_joins() {
    let span = |start| Span {
        file: 0,
        start,
        end: start + 1,
    };
    let owner = span(0);
    let field = |name: &str| -> LenderPlace {
        ReferenceProvenance {
            owner,
            authority: ReferenceAuthority::ReadOnly,
            external_lender: false,
            lender_parameter: None,
            parent_observer: None,
            path: vec![ReferenceProjection::Field(name.into())],
            lifetime_end: None,
        }
        .into()
    };
    let initial = field("initial");
    let alternate = field("alternate");
    let later = field("later");
    let replacement = LenderPlace::whole(span(1));
    let view = span(2);
    let joined = span(3);
    let overwritten = span(4);
    let store = |place: &LenderPlace, next| Step {
        definition: Some(view),
        value_origins: BTreeSet::from([place.clone()]),
        next,
        ..Step::default()
    };
    let read = |span, next, previous| Step {
        span: Some(span),
        next,
        previous,
        ..Step::default()
    };
    let steps = [
        store(&initial, vec![1, 2]),
        store(&alternate, vec![3]),
        Step {
            next: vec![3],
            ..Step::default()
        },
        read(joined, vec![4], vec![1, 2, 6]),
        store(&replacement, vec![5]),
        read(overwritten, vec![6], vec![4]),
        store(&later, vec![3]),
    ];
    let mut reads = ReachingViewReads::default();
    walk_lenders(&steps, 0, Lenders::new(), |_, step, state| {
        if let Some(read) = step.span {
            reads.record(view, read, state.get(&view));
        }
    });
    let fact = &reads.reads[&(view, joined)];
    for place in [&initial, &alternate, &later, &LenderPlace::whole(owner)] {
        assert!(!fact.excludes(place));
    }
    assert!(fact.excludes(&replacement));
    assert!(fact.excludes(&field("untouched")));
    let fact = &reads.reads[&(view, overwritten)];
    assert!(fact.excludes(&LenderPlace::whole(owner)));
    assert!(!fact.excludes(&replacement));

    reads.record(view, overwritten, None);
    reads.record(
        view,
        overwritten,
        Some(&Rc::new(BTreeSet::from([StoredLoan::whole(initial)]))),
    );
    assert!(!reads.reads[&(view, overwritten)].excludes(&field("untouched")));
}
