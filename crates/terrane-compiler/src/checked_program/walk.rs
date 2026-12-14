use std::collections::BTreeSet;

use super::stmt::{CheckedBinding, binding_initializer};
use crate::{
    Span,
    rust_interop::projection::ProjectedKind,
    semantics::{
        ObjectIdentity, SemanticPackage, SemanticUnit, StringFamily, Symbol, ValueType,
        descriptor_binding_is_materialized, string_call_selection,
    },
    syntax::{SyntaxKind, SyntaxNode, call_is_unsafe, try_needs_cancellation_aware_finally},
};

#[derive(Clone, Copy, Default)]
pub(crate) struct TypedDocumentOperations {
    pub(crate) decode: bool,
    pub(crate) encode: bool,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag requests independent generated runtime support"
)]
#[derive(Default)]
pub(crate) struct RuntimeRequirements {
    pub(crate) process_signals: bool,
    pub(crate) simple_standard_streams: bool,
    pub(crate) structured_errors: bool,
    pub(crate) builtin_error_types: bool,
    pub(crate) task_scope: bool,
    pub(crate) typed_documents: TypedDocumentOperations,
    pub(crate) log_error: bool,
    pub(crate) descriptor_runtime: bool,
    pub(crate) async_finally: bool,
}

impl RuntimeRequirements {
    pub(super) fn for_package(package: &SemanticPackage) -> Self {
        let subscription_file = package
            .units
            .iter()
            .find(|unit| is_process_subscription_unit(unit))
            .map(|unit| unit.source.id());
        let has_streams = package
            .units
            .iter()
            .any(|unit| unit.namespace == "/core/streams");
        let mut needs_advanced_streams = false;
        let mut requirements = Self {
            structured_errors: projection_uses_structured_errors(package),
            ..Self::default()
        };
        for unit in &package.units {
            let file = unit.source.id();
            if !requirements.structured_errors {
                requirements.structured_errors = contracts_use_structured_errors(unit);
            }
            // Bundled units contribute only their dependencies on the omitted IO/time
            // declarations; their own host types and intrinsics don't request async streams.
            let scan_advanced_names = has_streams && !needs_advanced_streams && !unit.bundled;
            if scan_advanced_names {
                needs_advanced_streams = contracts_use_advanced_streams(unit);
            } else if has_streams
                && !needs_advanced_streams
                && unit.bundled
                && !is_process_subscription_unit(unit)
            {
                needs_advanced_streams = bundled_unit_uses_advanced_streams(unit);
            }
            let async_functions = if requirements.async_finally {
                BTreeSet::new()
            } else {
                unit.local_functions()
                    .filter(|function| function.is_async)
                    .map(|function| function.span)
                    .collect()
            };
            let mut walk = DemandWalk {
                package,
                unit,
                requirements: &mut requirements,
                needs_advanced_streams: &mut needs_advanced_streams,
                scan_advanced_names,
                subscription_file: subscription_file.filter(|id| *id != file),
                async_functions,
            };
            walk.visit(
                &unit.tree.root,
                DemandPosition::Other,
                walk.subscription_file.is_some(),
                false,
            );
        }
        if !requirements.descriptor_runtime {
            requirements.descriptor_runtime = package.units.iter().any(|unit| {
                unit.typed_bindings.iter().any(|binding| {
                    matches!(binding.value_type, ValueType::Descriptor(_))
                        && descriptor_binding_is_materialized(package, unit, binding.span)
                })
            });
        }
        if has_streams && !needs_advanced_streams && requirements.process_signals {
            needs_advanced_streams = package
                .units
                .iter()
                .filter(|unit| is_process_subscription_unit(unit))
                .any(bundled_unit_uses_advanced_streams);
        }
        requirements.simple_standard_streams = has_streams && !needs_advanced_streams;
        requirements
    }
}

pub(crate) fn is_process_subscription_unit(unit: &SemanticUnit) -> bool {
    unit.bundled && unit.source_path == crate::bundled::PROCESS_SIGNALS.path
}

struct DemandWalk<'a> {
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    requirements: &'a mut RuntimeRequirements,
    needs_advanced_streams: &'a mut bool,
    scan_advanced_names: bool,
    subscription_file: Option<u32>,
    async_functions: BTreeSet<Span>,
}

#[derive(Clone, Copy)]
enum DemandPosition {
    Other,
    DirectCallee,
    ValueType,
}

impl DemandWalk<'_> {
    fn visit(
        &mut self,
        node: &SyntaxNode,
        position: DemandPosition,
        process_reference: bool,
        in_async_function: bool,
    ) {
        // Subscription imports alone do not require emitting its types and close-on-drop code.
        let process_reference = process_reference
            && !matches!(
                node.kind,
                SyntaxKind::ImportDeclaration | SyntaxKind::NamespaceDeclaration
            );
        let in_async_function = in_async_function || self.async_functions.contains(&node.span);
        if !self.requirements.async_finally
            && in_async_function
            && try_needs_cancellation_aware_finally(node, self.unit.source.text())
        {
            self.requirements.async_finally = true;
            self.async_functions.clear();
        }
        if !self.requirements.descriptor_runtime
            && node.kind == SyntaxKind::MemberExpression
            && let [receiver, member] = node.children.as_slice()
        {
            self.requirements.descriptor_runtime = self.text(member) == "type"
                || matches!(
                    self.unit.inferred_value_type(receiver),
                    Some(ValueType::Descriptor(_))
                );
        }
        if !self.requirements.structured_errors {
            self.requirements.structured_errors =
                matches!(
                    node.kind,
                    SyntaxKind::ThrowStatement
                        | SyntaxKind::TryStatement
                        | SyntaxKind::IndexExpression
                        | SyntaxKind::FunctionType
                        | SyntaxKind::AnonymousFunction
                ) || string_call_selection(&self.unit.source, node)
                    .is_some_and(|selection| selection.family == StringFamily::Decode)
                    || self.indirect_call_uses_structured_errors(node);
        }
        if node.kind == SyntaxKind::Name {
            if matches!(position, DemandPosition::ValueType)
                && !self.requirements.builtin_error_types
            {
                self.requirements.builtin_error_types = crate::semantics::BUILTIN_ERROR_NAMES
                    .contains(&self.text(node))
                    || resolve(self.package, self.unit, node).is_some_and(|symbol| {
                        symbol.kind == crate::semantics::SymbolKind::ErrorObject
                    });
            }
            self.visit_name(
                node,
                matches!(position, DemandPosition::DirectCallee),
                process_reference,
            );
        }
        for (index, child) in node.children.iter().enumerate() {
            let child_position = if node.kind == SyntaxKind::CallExpression && index == 0 {
                DemandPosition::DirectCallee
            } else if !self.requirements.builtin_error_types
                && node.kind != SyntaxKind::EffectClause
                && (matches!(position, DemandPosition::ValueType)
                    || child.kind == SyntaxKind::TypeExpression)
            {
                DemandPosition::ValueType
            } else {
                DemandPosition::Other
            };
            self.visit(child, child_position, process_reference, in_async_function);
        }
    }

    fn visit_name(&mut self, node: &SyntaxNode, direct_callee: bool, process_reference: bool) {
        let process_file = self
            .subscription_file
            .filter(|_| process_reference && !self.requirements.process_signals);
        let check_advanced_streams = self.scan_advanced_names && !*self.needs_advanced_streams;
        let check_call = direct_callee
            && !(self.requirements.task_scope
                && self.requirements.structured_errors
                && self.requirements.log_error
                && self.requirements.typed_documents.decode
                && self.requirements.typed_documents.encode);
        if !(process_file.is_some() || check_advanced_streams || check_call) {
            return;
        }
        // Process, stream and direct-call demand all share this lexical resolution.
        let Some(symbol) = resolve(self.package, self.unit, node) else {
            return;
        };
        if let Some(file) = process_file {
            self.requirements.process_signals = symbol
                .declaration_span
                .is_some_and(|span| span.file == file);
        }
        if check_advanced_streams {
            *self.needs_advanced_streams = is_advanced_symbol(symbol.compiler_identity());
        }
        if check_call {
            match symbol.identity.as_str() {
                "/core/async::task-scope" | "/core/async::task-group" => {
                    self.requirements.task_scope = true;
                }
                "/core/collections::range" => self.requirements.structured_errors = true,
                "/core/logging::log-error" => self.requirements.log_error = true,
                "/core/documents/json::decode-typed-json"
                | "/core/documents/yaml::decode-typed-yaml" => {
                    self.requirements.typed_documents.decode = true;
                }
                "/core/documents/json::encode-typed-json"
                | "/core/documents/yaml::encode-typed-yaml" => {
                    self.requirements.typed_documents.encode = true;
                }
                _ => {}
            }
        }
    }

    fn indirect_call_uses_structured_errors(&self, node: &SyntaxNode) -> bool {
        if node.kind != SyntaxKind::CallExpression {
            return false;
        }
        let Some(callee) = node.children.first() else {
            return false;
        };
        let range = match callee.kind {
            SyntaxKind::Name => return false, // Accounted for with other resolved names.
            SyntaxKind::MemberExpression => {
                if callee
                    .children
                    .get(1)
                    .is_some_and(|member| self.text(member) == "set")
                {
                    return true;
                }
                callee.children.first()
            }
            _ => Some(callee),
        };
        range
            .and_then(|receiver| resolve(self.package, self.unit, receiver))
            .is_some_and(|symbol| symbol.identity == "/core/collections::range")
    }

    fn text(&self, node: &SyntaxNode) -> &str {
        &self.unit.source.text()[node.span.start..node.span.end]
    }
}

fn resolve<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    node: &SyntaxNode,
) -> Option<&'a Symbol> {
    package.resolve_name_at(
        unit,
        node.span.start,
        &unit.source.text()[node.span.start..node.span.end],
    )
}

fn projection_uses_structured_errors(package: &SemanticPackage) -> bool {
    package.projection.dependencies.iter().any(|dependency| {
        dependency.items.iter().any(|item| match &item.kind {
            ProjectedKind::Function(_) | ProjectedKind::Macro(_) => true,
            ProjectedKind::ForeignType {
                methods,
                static_methods,
                ..
            } => !methods.is_empty() || !static_methods.is_empty(),
            ProjectedKind::Interface(interface) => !interface.methods.is_empty(),
            ProjectedKind::Enum { .. } => false,
        })
    })
}

fn contracts_use_structured_errors(unit: &SemanticUnit) -> bool {
    unit.typed_bindings
        .iter()
        .any(|binding| value_type_contains_throwable(&binding.value_type))
        || unit.functions.iter().any(|function| {
            function.throws
                || function.parameters.iter().any(|parameter| {
                    parameter
                        .value_type
                        .as_ref()
                        .is_some_and(value_type_contains_throwable)
                })
                || function
                    .return_type
                    .as_ref()
                    .is_some_and(value_type_contains_throwable)
        })
}

fn value_type_contains_throwable(value_type: &ValueType) -> bool {
    match value_type {
        ValueType::Object(identity) => {
            identity.namespace == "/core/errors" && identity.name == "throwable"
        }
        ValueType::Optional(inner) => value_type_contains_throwable(inner),
        ValueType::Union(arms) => arms.iter().any(value_type_contains_throwable),
        ValueType::Iterator(inner)
        | ValueType::IterationStep(inner)
        | ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::UnorderedSet(inner)
        | ValueType::Tuple(inner, _)
        | ValueType::Task(inner, _)
        | ValueType::ScopedTask(inner, _)
        | ValueType::TaskOutcome(inner)
        | ValueType::TaskGroup(inner)
        | ValueType::Reference(inner)
        | ValueType::MutableReference(inner)
        | ValueType::SharedReference(inner) => {
            value_type_contains_throwable(inner.value_type_ref())
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            value_type_contains_throwable(key.value_type_ref())
                || value_type_contains_throwable(value.value_type_ref())
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            parameters
                .iter()
                .any(|parameter| value_type_contains_throwable(parameter.value_type_ref()))
                || value_type_contains_throwable(result.value_type_ref())
        }
        _ => false,
    }
}

fn bundled_unit_uses_advanced_streams(unit: &SemanticUnit) -> bool {
    !matches!(
        unit.namespace.as_str(),
        "/core/streams" | "/core/io" | "/core/time"
    ) && unit
        .scopes
        .iter()
        .flat_map(|scope| scope.symbols.values().flatten())
        .any(|symbol| {
            let identity = symbol.compiler_identity();
            matches!(identity, "/core/io" | "/core/time")
                || identity.starts_with("/core/io::")
                || identity.starts_with("/core/time::")
        })
}

fn contracts_use_advanced_streams(unit: &SemanticUnit) -> bool {
    let file = unit.source.id();
    unit.local_functions().any(|function| {
        function.is_async
            || function
                .parameters
                .iter()
                .any(|parameter| parameter.value_type.as_ref().is_some_and(advanced_type))
            || function.return_type.as_ref().is_some_and(advanced_type)
            || function.thrown_types.iter().any(advanced_type)
    }) || unit
        .descriptors
        .iter()
        .filter(|descriptor| descriptor.span.file == file)
        .any(|descriptor| {
            descriptor
                .fields
                .iter()
                .any(|field| advanced_type(&field.value_type))
                || descriptor.interfaces.iter().any(advanced_identity)
                || descriptor.base.as_ref().is_some_and(advanced_identity)
        })
}

fn is_advanced_symbol(identity: &str) -> bool {
    identity.starts_with("/core/io::")
        || identity.starts_with("/core/time::")
        || identity.starts_with("/core/networking")
        || identity.starts_with("intrinsic:capabilities::")
        || identity
            .strip_prefix("/core/streams::")
            .is_some_and(|name| matches!(name, "make-read-buffer") || is_advanced_stream_type(name))
}

fn is_advanced_stream_type(name: &str) -> bool {
    matches!(
        name,
        "async-byte-reader"
            | "async-byte-writer"
            | "owned-read-buffer"
            | "read-buffer-result"
            | "buffered-read-result"
            | "buffer-bytes-result"
            | "buffer-text-result"
            | "exact-read-progress"
            | "write-progress"
    )
}

fn advanced_identity(identity: &ObjectIdentity) -> bool {
    identity.namespace == "/core/io"
        || identity.namespace == "/core/time"
        || identity.namespace.starts_with("/core/networking")
        || identity.namespace == "/core/streams" && is_advanced_stream_type(&identity.name)
        || identity.native_projection.is_some()
}

fn advanced_type(value_type: &ValueType) -> bool {
    match value_type {
        ValueType::AsyncFunction(..)
        | ValueType::AsyncIterationStep(..)
        | ValueType::AsyncSinkOutcome
        | ValueType::Task(..)
        | ValueType::ScopedTask(..)
        | ValueType::TaskGroup(..)
        | ValueType::TaskScope
        | ValueType::TaskOutcome(..)
        | ValueType::PlatformStreamHandle
        | ValueType::PlatformOpenResult
        | ValueType::PlatformReadResult
        | ValueType::PlatformWriteResult
        | ValueType::PlatformUnitResult
        | ValueType::PlatformCapability
        | ValueType::PlatformResourceHandle => true,
        ValueType::Object(identity)
        | ValueType::InvocationScopedNative {
            family: identity, ..
        } => advanced_identity(identity),
        ValueType::Union(values) => values.iter().any(advanced_type),
        ValueType::Optional(value) => advanced_type(value),
        ValueType::Iterator(value)
        | ValueType::IterationStep(value)
        | ValueType::ChannelPair(value)
        | ValueType::ChannelSender(value)
        | ValueType::ChannelReceiver(value)
        | ValueType::ChannelSendOutcome(value)
        | ValueType::ChannelReceiveOutcome(value)
        | ValueType::DocumentDecodeOutcome(value)
        | ValueType::List(value)
        | ValueType::Set(value)
        | ValueType::Tuple(value, _)
        | ValueType::UnorderedSet(value)
        | ValueType::Reference(value)
        | ValueType::MutableReference(value)
        | ValueType::SharedReference(value) => advanced_type(value.value_type_ref()),
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            advanced_type(key.value_type_ref()) || advanced_type(value.value_type_ref())
        }
        ValueType::Function(parameters, result, _) => {
            parameters
                .iter()
                .any(|parameter| advanced_type(parameter.value_type_ref()))
                || advanced_type(result.value_type_ref())
        }
        _ => false,
    }
}

pub(crate) fn find_node_by_span(node: &SyntaxNode, span: Span) -> Option<&SyntaxNode> {
    (node.span == span).then_some(node).or_else(|| {
        node.span_candidates(span)
            .iter()
            .find_map(|child| find_node_by_span(child, span))
    })
}

pub(crate) fn global_binding(unit: &SemanticUnit, span: Span) -> Option<CheckedBinding<'_>> {
    let syntax = find_node_by_span(&unit.tree.root, span)?;
    let (name_index, name) = syntax
        .children
        .iter()
        .enumerate()
        .find(|(_, child)| child.kind == SyntaxKind::Name)?;
    Some(CheckedBinding {
        syntax,
        name,
        declared_global: true,
        initializer: binding_initializer(syntax, name_index),
    })
}

pub(crate) struct CheckedCallSite<'a>(&'a SyntaxNode);

impl<'a> CheckedCallSite<'a> {
    pub(crate) fn span(&self) -> Span {
        self.0.span
    }

    pub(crate) fn is_unsafe(&self) -> bool {
        call_is_unsafe(self.0)
    }

    pub(crate) fn callee(&self) -> Option<&'a SyntaxNode> {
        self.0.children.first()
    }

    /// Keep argument slots aligned with projected parameters, including non-name operands.
    pub(crate) fn named_arguments(&self) -> impl Iterator<Item = Option<&'a SyntaxNode>> {
        self.0
            .children
            .iter()
            .filter(|child| child.kind == SyntaxKind::ArgumentList)
            .flat_map(|arguments| &arguments.children)
            .map(|argument| argument.children.last().unwrap_or(argument))
            .map(|argument| (argument.kind == SyntaxKind::Name).then_some(argument))
    }
}

pub(crate) fn calls(unit: &SemanticUnit) -> impl Iterator<Item = CheckedCallSite<'_>> {
    let mut nodes = vec![&unit.tree.root];
    std::iter::from_fn(move || {
        while let Some(node) = nodes.pop() {
            nodes.extend(&node.children);
            if node.kind == SyntaxKind::CallExpression {
                return Some(CheckedCallSite(node));
            }
        }
        None
    })
}
