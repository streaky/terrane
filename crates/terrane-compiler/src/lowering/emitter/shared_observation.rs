//! Prove that a shared list is read-only and retained aliases cannot escape the fork.

use std::collections::{HashMap, HashSet};

use super::Emitter;
use crate::{
    ScalarType, Span,
    checked_program::walk::find_node_by_span,
    semantics::{
        ClosureWrites, FunctionContract, ReachingViewReads, SemanticPackage, SemanticUnit,
        SymbolKind, TypedBinding, ValueType, argument_for_parameter, binding_reads_confined,
        binding_span_is_mutated, ungrouped_expression,
    },
    syntax::{SyntaxKind, SyntaxNode, call_is_unsafe},
};

// Cache the fork-specific verdict per place, and share reaching-read facts
// across all forks and places within the same callable.
#[derive(Default)]
pub(super) struct WriterObservations {
    helpers: HashMap<Span, bool>,
    destinations: HashMap<(Span, Span, Vec<Span>), bool>,
    view_reads: HashMap<Span, ReachingViewReads>,
}

pub(super) fn prefix_site(prefix: &[SyntaxNode], read: Span) -> Option<&SyntaxNode> {
    let index = prefix.partition_point(|node| node.span.end <= read.start);
    prefix.get(index).filter(|node| contains(node, read))
}

impl Emitter<'_> {
    pub(super) fn observes_shared_list(
        &self,
        contract: &FunctionContract,
        args: &SyntaxNode,
        read: Span,
        prefix: &[SyntaxNode],
        branch: &SyntaxNode,
    ) -> bool {
        let Some(source) = shared_input(contract) else {
            return false;
        };
        if !argument_for_parameter(self.unit, args, contract, source)
            .is_some_and(|value| direct_read(value, read))
        {
            return false;
        }
        let WriterObservations {
            helpers,
            destinations,
            view_reads,
        } = &mut *self.writer_observations.borrow_mut();
        let mut proof = SharedListProof {
            package: self.package,
            proven: helpers,
        };
        if !proof.proves(contract) {
            return false;
        }
        if contract.parameters.len() == 1 {
            return true;
        }
        let Some(place) =
            argument_for_parameter(self.unit, args, contract, 1 - source).map(ungrouped_expression)
        else {
            return false;
        };
        // Every intermediate owner must be plain local storage. A reference
        // boundary or destructor could expose the cell beyond the fork.
        let mut root = place;
        let mut fields = Vec::new();
        while let (SyntaxKind::MemberExpression, [base, name]) =
            (root.kind, root.children.as_slice())
        {
            root = ungrouped_expression(base);
            if !matches!(self.value_type(root), Some(ValueType::Object(identity))
                if self.plain_holder(&identity).is_some())
            {
                return false;
            }
            let Some(field) = self.instance_field(root, text(self.unit, name)) else {
                return false;
            };
            fields.push(field.span);
        }
        let Some(destination) = self.local_typed_binding(root) else {
            return false;
        };
        if root.kind != SyntaxKind::Name
            || !matches!(self.value_type(place), Some(ValueType::List(_)))
        {
            return false;
        }
        let key = (branch.span, destination.span, fields);
        if let Some(&verdict) = destinations.get(&key) {
            return verdict;
        }
        let verdict = prefix_site(prefix, destination.span)
            .is_some_and(|node| node.span == destination.span)
            && self.writer_confined(
                destination,
                (root, place),
                prefix,
                branch,
                &mut proof,
                view_reads,
            );
        destinations.insert(key, verdict);
        verdict
    }

    fn writer_confined(
        &self,
        destination: &TypedBinding,
        (root, place): (&SyntaxNode, &SyntaxNode),
        prefix: &[SyntaxNode],
        branch: &SyntaxNode,
        proof: &mut SharedListProof<'_, '_>,
        view_reads: &mut HashMap<Span, ReachingViewReads>,
    ) -> bool {
        // An independent plain field observation neither exposes the retained
        // cell nor keeps its storage live across the fork. A view still needs
        // the original confinement proof while the destination reaches it.
        let written = self.package.plain_field_place(self.unit, place);
        let scope = std::cell::OnceCell::new();
        let mut observe = |read, original: bool, views: &mut Vec<Span>| {
            if !original && self.view_lengths.contains_key(&read) {
                // Only a scalar crosses the join, not the invariant list.
                return true;
            }
            let in_branch = contains(branch, read);
            let site = if in_branch {
                Some(branch)
            } else {
                prefix_site(prefix, read)
            };
            if original
                && let Some((written, _)) = &written
                && let Some(site) = site.or_else(|| {
                    *scope.get_or_init(|| {
                        let function = find_node_by_span(&self.unit.tree.root, destination.scope?)?;
                        function
                            .children
                            .iter()
                            .find(|node| node.kind == SyntaxKind::Block)
                    })
                })
                && Self::independent_field_read(site, read, |node| {
                    let (observed, root) = self.package.plain_field_observation(self.unit, node)?;
                    (root == read).then(|| !observed.overlaps(written))
                })
            {
                return true;
            }
            let Some(site) = site else {
                return false;
            };
            // A capture whose only use is the view's own length cannot
            // expose a retained cell. Liveness still checks the capture
            // against the lender at creation and through its last use.
            if !original && self.direct_length_read(site, read) {
                return true;
            }
            let Some(target) =
                writer_place(self.unit, site, read, if original { place } else { root })
            else {
                return false;
            };
            if let Some(view) = self.local_view(site, target)
                && view.scope == destination.scope
            {
                views.push(view.span);
                return true;
            }
            proof.writer_use(self.unit, site, target, original && !in_branch)
        };
        let mut views = Vec::new();
        if !binding_reads_confined(self.package, destination.span, |read| {
            observe(read, true, &mut views)
        }) {
            return false;
        }
        if views.is_empty() {
            return true;
        }
        let Some(scope) = destination.scope else {
            return false;
        };
        let reads = match view_reads.entry(scope) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let Some(function) = find_node_by_span(&self.unit.tree.root, scope) else {
                    return false;
                };
                #[cfg(test)]
                VIEW_ANALYSES.set(VIEW_ANALYSES.get() + 1);
                entry.insert(ReachingViewReads::new(self.package, self.unit, function))
            }
        };
        let Some(reads) = reads.for_destination(self.package, self.unit, place) else {
            return false;
        };
        #[cfg(test)]
        VIEW_QUERIES.set(VIEW_QUERIES.get() + 1);
        let mut checked = HashSet::new();
        while let Some(view) = views.pop() {
            if checked.insert(view)
                && !reads.confined(self.package, view, |read| observe(read, false, &mut views))
            {
                return false;
            }
        }
        true
    }

    fn independent_field_read(
        mut site: &SyntaxNode,
        read: Span,
        observation: impl Fn(&SyntaxNode) -> Option<bool>,
    ) -> bool {
        loop {
            if matches!(
                site.kind,
                SyntaxKind::FunctionDeclaration
                    | SyntaxKind::AnonymousFunction
                    | SyntaxKind::TryStatement
            ) || site
                .assignment_target()
                .is_some_and(|target| contains(target, read))
            {
                return false;
            }
            if site.kind == SyntaxKind::MemberExpression
                && let Some(disjoint) = observation(site)
            {
                return disjoint;
            }
            let child = if matches!(site.kind, SyntaxKind::Block | SyntaxKind::ArgumentList) {
                prefix_site(&site.children, read)
            } else {
                site.children.iter().find(|child| contains(child, read))
            };
            let Some(child) = child else {
                return false;
            };
            site = child;
        }
    }

    fn local_view(&self, mut site: &SyntaxNode, target: Span) -> Option<&TypedBinding> {
        loop {
            match site.kind {
                SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction => return None,
                SyntaxKind::Binding | SyntaxKind::Assignment => {
                    let value = ungrouped_expression(site.children.last()?);
                    if !matches!(
                        value.unary_operator_text(self.source.text()),
                        Some("ref" | "mutable ref")
                    ) || ungrouped_expression(value.children.last()?).span != target
                    {
                        return None;
                    }
                    let name = site
                        .assignment_target()
                        .filter(|name| name.kind == SyntaxKind::Name)?;
                    let declared = self
                        .active_function_bindings
                        .get(&site.span)
                        .copied()
                        .or_else(|| {
                            self.unit
                                .typed_bindings
                                .iter()
                                .find(|binding| binding.span == site.span)
                        });
                    let binding = declared.or_else(|| self.local_typed_binding(name))?;
                    return match binding.value_type {
                        ValueType::Reference(_) => Some(binding),
                        // Assigning to an existing mutable reference writes
                        // through it; it does not establish a new view.
                        ValueType::MutableReference(_) if declared.is_some() => Some(binding),
                        _ => None,
                    };
                }
                SyntaxKind::Block => site = prefix_site(&site.children, target)?,
                _ => site = site.children.iter().find(|child| contains(child, target))?,
            }
        }
    }
}

fn contains(node: &SyntaxNode, span: Span) -> bool {
    node.span.file == span.file && node.span.start <= span.start && span.end <= node.span.end
}

fn shared_input(contract: &FunctionContract) -> Option<usize> {
    let params = &contract.parameters;
    if !(1..=2).contains(&params.len()) {
        return None;
    }
    let source = params
        .iter()
        .position(|p| matches!(p.value_type, Some(ValueType::SharedReference(_))))?;
    if params.len() == 2 {
        let ValueType::MutableReference(writer) = params[1 - source].value_type.as_ref()? else {
            return None;
        };
        let ValueType::List(item) = writer.value_type_ref() else {
            return None;
        };
        if Some(item.value_type_ref()) != params[source].value_type.as_ref() {
            return None;
        }
    }
    Some(source)
}

struct SharedListProof<'a, 'cache> {
    package: &'a SemanticPackage,
    proven: &'cache mut HashMap<Span, bool>,
}

impl<'a> SharedListProof<'a, '_> {
    fn proves(&mut self, contract: &FunctionContract) -> bool {
        if let Some(&proven) = self.proven.get(&contract.span) {
            return proven;
        }
        // Decline cycles rather than depending on an unfinished proof. Cache
        // both outcomes so repeated forwarding does not revisit the same body.
        self.proven.insert(contract.span, false);
        let proven = self.proves_body(contract);
        self.proven.insert(contract.span, proven);
        proven
    }

    fn proves_body(&mut self, contract: &FunctionContract) -> bool {
        let Some(source) = shared_input(contract) else {
            return false;
        };
        let parameter = &contract.parameters[source];
        if contract.owner.is_some()
            || contract.is_anonymous
            || contract.is_async
            || contract.is_unsafe
            || contract.projected_provided
            || !contract.captures.is_empty()
            || parameter.mutable
            || contract
                .parameters
                .iter()
                .any(|param| param.optional || param.variadic)
            || !matches!(contract.return_type, Some(ValueType::Scalar(_)))
        {
            return false;
        }
        let Some(ValueType::SharedReference(payload)) = &parameter.value_type else {
            return false;
        };
        let ValueType::List(element) = payload.value_type_ref() else {
            return false;
        };
        let Some(unit) = self
            .package
            .units
            .iter()
            .find(|unit| unit.source.id() == contract.span.file)
        else {
            return false;
        };
        let Some(declaration) = find_node_by_span(&unit.tree.root, contract.span)
            .filter(|node| node.kind == SyntaxKind::FunctionDeclaration)
        else {
            return false;
        };
        let Some(body) = declaration
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        else {
            return false;
        };
        let writer = (contract.parameters.len() == 2).then(|| contract.parameters[1 - source].span);
        if let Some(writer) = writer
            && !binding_reads_confined(self.package, writer, |read| {
                self.writer_use(unit, body, read, true)
            })
        {
            return false;
        }
        !binding_span_is_mutated(
            self.package,
            unit,
            parameter.span,
            true,
            ClosureWrites::Include,
        ) && binding_reads_confined(self.package, parameter.span, |read| {
            self.observes_read(unit, body, read, element.value_type_ref(), writer)
        })
    }

    // Only observe the old destination inside the fork. In particular,
    // don't mix newly reconstructed handles into it.
    fn writer_use(
        &mut self,
        unit: &SemanticUnit,
        mut node: &SyntaxNode,
        read: Span,
        allow_store: bool,
    ) -> bool {
        loop {
            match (node.kind, node.children.as_slice()) {
                (SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction, _) => {
                    return false;
                }
                (SyntaxKind::MemberExpression, [receiver, member])
                    if indexed_from(receiver, read) =>
                {
                    return text(unit, member) == "length";
                }
                (SyntaxKind::CallExpression, [callee, args]) => {
                    if callee.kind == SyntaxKind::Name
                        && !call_is_unsafe(node)
                        && !call_is_unsafe(callee)
                        && unit.checked_native_call_at(node.span).is_none()
                        && args.children.iter().any(|arg| {
                            let value = ungrouped_expression(arg.children.last().unwrap_or(arg));
                            indexed_from(value, read)
                                && unit
                                    .inferred_value_type(value)
                                    .as_ref()
                                    .and_then(scalar_element)
                                    .is_some()
                        })
                        && self
                            .package
                            .resolve_name_at(unit, callee.span.start, text(unit, callee))
                            .is_some_and(|symbol| {
                                symbol.compiler_identity() == "/core/output::print"
                            })
                    {
                        return true;
                    }
                    if let Some(receiver) = append_receiver(unit, callee, args)
                        && ungrouped_expression(receiver).span == read
                    {
                        return allow_store;
                    }
                    if let Some(contract) = self.source_helper(unit, node, callee)
                        && contract.parameters.len() == 2
                        && let Some(index) = shared_input(contract)
                        && argument_for_parameter(unit, args, contract, 1 - index)
                            .is_some_and(|arg| ungrouped_expression(arg).span == read)
                    {
                        return allow_store && self.proves(contract);
                    }
                }
                _ => {}
            }
            let Some(child) = node.children.iter().find(|child| contains(child, read)) else {
                return false;
            };
            node = child;
        }
    }

    fn observes_read(
        &mut self,
        unit: &SemanticUnit,
        mut node: &SyntaxNode,
        read: Span,
        element: &ValueType,
        writer: Option<Span>,
    ) -> bool {
        loop {
            match (node.kind, node.children.as_slice()) {
                // Even a length-only reference in a closure would capture the handle.
                (SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction, _) => {
                    return false;
                }
                (SyntaxKind::MemberExpression, [receiver, member])
                    if text(unit, member) == "length"
                        && (direct_read(receiver, read)
                            || (matches!(
                                scalar_element(element),
                                Some(ScalarType::String | ScalarType::Bytes)
                            ) && indexed_read(receiver, read))) =>
                {
                    return true;
                }
                // A scalar return cannot retain an indexed place. Other uses
                // of an element need their own proof (e.g. scalar display).
                (SyntaxKind::ReturnStatement, [value])
                    if scalar_element(element).is_some() && indexed_read(value, read) =>
                {
                    return true;
                }
                (SyntaxKind::CallExpression, [_, _]) => {
                    if let Some(proven) = self.observes_argument(unit, node, read, element, writer)
                    {
                        return proven;
                    }
                }
                _ => {}
            }
            let Some(child) = node.children.iter().find(|child| contains(child, read)) else {
                return false;
            };
            node = child;
        }
    }

    fn observes_argument(
        &mut self,
        unit: &SemanticUnit,
        call: &SyntaxNode,
        read: Span,
        element: &ValueType,
        writer: Option<Span>,
    ) -> Option<bool> {
        let [callee, arguments] = call.children.as_slice() else {
            return None;
        };
        if let Some(receiver) = append_receiver(unit, callee, arguments)
            && direct_read(arguments.children[0].children.last()?, read)
        {
            // Only a writer whose uses we checked is a permitted sink.
            return Some(self.checked_writer(unit, receiver, writer));
        }
        let callee = ungrouped_expression(callee);
        if callee.kind != SyntaxKind::Name
            || call_is_unsafe(call)
            || call_is_unsafe(callee)
            || unit.checked_native_call_at(call.span).is_some()
        {
            return None;
        }
        let symbol = self
            .package
            .resolve_name_at(unit, callee.span.start, text(unit, callee))?;
        if symbol.compiler_identity() == "/core/output::print"
            && scalar_element(element).is_some()
            && arguments
                .children
                .iter()
                .any(|argument| indexed_read(argument.children.last().unwrap_or(argument), read))
        {
            return Some(true);
        }
        let contract = self.source_helper(unit, call, callee)?;
        let source = shared_input(contract)?;
        if !direct_read(
            argument_for_parameter(unit, arguments, contract, source)?,
            read,
        ) {
            return None;
        }
        if contract.parameters.len() == 2 {
            let destination = argument_for_parameter(unit, arguments, contract, 1 - source)?;
            if !self.checked_writer(unit, destination, writer) {
                return Some(false);
            }
        }
        Some(self.proves(contract))
    }

    fn checked_writer(
        &self,
        unit: &SemanticUnit,
        receiver: &SyntaxNode,
        writer: Option<Span>,
    ) -> bool {
        let receiver = ungrouped_expression(receiver);
        receiver.kind == SyntaxKind::Name
            && self
                .package
                .resolve_name_at(unit, receiver.span.start, text(unit, receiver))
                .and_then(|symbol| symbol.declaration_span)
                .is_some_and(|span| Some(span) == writer)
    }

    fn source_helper(
        &self,
        unit: &SemanticUnit,
        call: &SyntaxNode,
        callee: &SyntaxNode,
    ) -> Option<&'a FunctionContract> {
        let callee = ungrouped_expression(callee);
        if callee.kind != SyntaxKind::Name
            || call_is_unsafe(call)
            || call_is_unsafe(callee)
            || unit.checked_native_call_at(call.span).is_some()
        {
            return None;
        }
        let symbol = self
            .package
            .resolve_name_at(unit, callee.span.start, text(unit, callee))?;
        if symbol.kind != SymbolKind::Function {
            return None;
        }
        let span = symbol.declaration_span?;
        self.package
            .units
            .iter()
            .find(|unit| unit.source.id() == span.file)?
            .local_functions()
            .find(|contract| contract.span == span)
    }
}

fn append_receiver<'a>(
    unit: &SemanticUnit,
    callee: &'a SyntaxNode,
    args: &SyntaxNode,
) -> Option<&'a SyntaxNode> {
    let [receiver, member] = callee.children.as_slice() else {
        return None;
    };
    (callee.kind == SyntaxKind::MemberExpression
        && args.children.len() == 1
        && text(unit, member) == "append")
        .then_some(receiver)
}

fn text<'a>(unit: &'a SemanticUnit, node: &'a SyntaxNode) -> &'a str {
    node.name_override
        .as_deref()
        .unwrap_or_else(|| &unit.source.text()[node.span.start..node.span.end])
}

// Match the complete path at each lexical use of the same root binding.
fn writer_place(
    unit: &SemanticUnit,
    mut node: &SyntaxNode,
    read: Span,
    path: &SyntaxNode,
) -> Option<Span> {
    if path.kind == SyntaxKind::Name {
        while !direct_read(node, read) {
            node = node.children.iter().find(|child| contains(child, read))?;
        }
        return Some(read);
    }
    loop {
        if node.kind == SyntaxKind::MemberExpression {
            let (mut actual, mut expected) = (node, path);
            while let (SyntaxKind::MemberExpression, [base, field]) =
                (expected.kind, expected.children.as_slice())
            {
                let (SyntaxKind::MemberExpression, [receiver, name]) =
                    (actual.kind, actual.children.as_slice())
                else {
                    break;
                };
                if text(unit, name) != text(unit, field) {
                    break;
                }
                actual = ungrouped_expression(receiver);
                expected = ungrouped_expression(base);
            }
            if expected.kind == SyntaxKind::Name && direct_read(actual, read) {
                return Some(node.span);
            }
        }
        node = node.children.iter().find(|child| contains(child, read))?;
    }
}

// Only traverse receivers: using the destination to compute an index is
// not evidence about what happens to it.
fn indexed_from(node: &SyntaxNode, read: Span) -> bool {
    let mut value = ungrouped_expression(node);
    while value.kind == SyntaxKind::IndexExpression {
        let Some(receiver) = value.children.first() else {
            return false;
        };
        value = ungrouped_expression(receiver);
    }
    value.span == read
}

fn direct_read(node: &SyntaxNode, read: Span) -> bool {
    let node = ungrouped_expression(node);
    node.kind == SyntaxKind::Name && node.span == read
}

fn indexed_read(node: &SyntaxNode, read: Span) -> bool {
    let node = ungrouped_expression(node);
    node.kind == SyntaxKind::IndexExpression
        && node
            .children
            .first()
            .is_some_and(|receiver| direct_read(receiver, read))
}

fn scalar_element(element: &ValueType) -> Option<ScalarType> {
    let element = match element {
        ValueType::Reference(inner) => inner.value_type_ref(),
        other => other,
    };
    match element {
        ValueType::Scalar(scalar) => Some(*scalar),
        _ => None,
    }
}

#[cfg(test)]
thread_local! {
    static VIEW_ANALYSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static VIEW_QUERIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
const VIEW_FIXTURE: &str =
    include_str!("../../../../../tests/conformance/run/aggregate-loan-view-mutable/case.trn");

#[cfg(test)]
fn view_work(source: String) -> (usize, usize) {
    VIEW_ANALYSES.set(0);
    VIEW_QUERIES.set(0);
    crate::compile("view-work.trn", source).unwrap();
    (VIEW_ANALYSES.get(), VIEW_QUERIES.get())
}

#[test]
fn repeated_keeps_share_view_flow() {
    let fixture = VIEW_FIXTURE;
    let keep = "    print; (keep; bag, stash)\n";
    let analyses = |calls| {
        let source = fixture.replace(keep, &keep.repeat(calls));
        assert_eq!(source.matches(keep).count(), calls);
        view_work(source)
    };
    let small = analyses(2);
    assert!(small.0 > 0 && small.1 > 0);
    assert_eq!(analyses(32), small);
}

#[test]
fn distinct_views_share_flow() {
    let (prefix, remainder) = VIEW_FIXTURE.split_once("    stash ").unwrap();
    let (stores, suffix) = remainder.split_once("    if flag").unwrap();
    let work = |count| {
        let mut source = prefix.to_owned();
        for index in 0..count {
            source.push_str(
                &format!("    stash {stores}")
                    .replace("stash", &format!("stash{index}"))
                    .replace("view", &format!("view{index}")),
            );
        }
        source.push_str("    if flag");
        source.push_str(suffix);
        view_work(source)
    };
    assert_eq!(work(4), (1, 4));
    assert_eq!(work(32), (1, 32));
}
