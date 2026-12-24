use super::prelude::*;

pub(super) fn collect_loop_target_spans(
    node: &SyntaxNode,
    loop_targets: &mut BTreeSet<(u32, usize, usize)>,
) {
    if node.kind == SyntaxKind::ForTarget {
        loop_targets.extend(node.children.iter().map(|name| span_key(name.span)));
    }
    for child in &node.children {
        collect_loop_target_spans(child, loop_targets);
    }
}

pub(super) fn invalid_name_style_declarations(unit: &SemanticUnit) -> Vec<(&str, Span)> {
    let mut declarations = unit
        .typed_bindings
        .iter()
        .filter(|binding| binding.span.file == unit.source.id() && !binding.name.starts_with('_'))
        .map(|binding| (binding.name.as_str(), binding.span))
        .chain(
            unit.functions
                .iter()
                .filter(|function| function.span.file == unit.source.id() && !function.is_anonymous)
                .map(|function| (function.name.as_str(), function.span)),
        )
        .chain(
            unit.descriptors
                .iter()
                .filter(|object| object.span.file == unit.source.id())
                .map(|object| (object.name.as_str(), object.span)),
        )
        .collect::<Vec<_>>();
    declarations.sort_by_key(|(_, span)| (span.start, span.end));
    declarations.dedup_by_key(|(_, span)| (span.start, span.end));
    declarations.retain(|(text, _)| {
        !text.bytes().enumerate().all(|(index, byte)| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || (index > 0 && byte == b'-')
        })
    });
    declarations
}

pub(super) fn validate_compiler_owned_names(units: &[SemanticUnit]) -> Result<(), SemanticFailure> {
    for unit in units
        .iter()
        .filter(|unit| unit.bundled && !unit.namespace.starts_with("/deps/"))
    {
        if let Some((text, span)) = invalid_name_style_declarations(unit).into_iter().next() {
            return Err(failure(
                &unit.source,
                "S2018",
                format!("compiler-owned declaration `{text}` is not kebab-case"),
                span,
            ));
        }
    }
    Ok(())
}

pub(super) fn collect_name_style_warnings(unit: &SemanticUnit, warnings: &mut Vec<Diagnostic>) {
    for (text, span) in invalid_name_style_declarations(unit) {
        warnings.push(
            Diagnostic::warning(
                "S2018",
                format!("declared name `{text}` is not kebab-case"),
                span,
            )
            .with_help(
                "use kebab-case for Terrane-owned declarations; projected dependency names remain verbatim",
            ),
        );
    }
}

pub(super) fn union_arm_identity(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    text: &str,
    position: usize,
) -> String {
    if let Some(scalar) = unit.descriptor_alias_at(text, position) {
        return format!("scalar:{}", scalar.source_name());
    }
    package
        .resolve_name_at(unit, position, text)
        .filter(|symbol| {
            matches!(
                symbol.kind,
                SymbolKind::Class
                    | SymbolKind::Interface
                    | SymbolKind::Trait
                    | SymbolKind::Enum
                    | SymbolKind::ErrorObject
            )
        })
        .map_or_else(
            || format!("unresolved:{text}"),
            |symbol| format!("object:{}", symbol.identity),
        )
}

pub(super) fn collect_duplicate_union_arm_warnings(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    warnings: &mut Vec<Diagnostic>,
) {
    fn collect(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        warnings: &mut Vec<Diagnostic>,
    ) {
        if node.kind == SyntaxKind::UnionType {
            let mut seen = BTreeSet::new();
            for arm in &node.children {
                let text = node_text(&unit.source, arm).trim();
                let identity = union_arm_identity(package, unit, text, arm.span.start);
                if !seen.insert(identity) {
                    warnings.push(
                        Diagnostic::warning(
                            "W4003",
                            format!("union arm `{text}` duplicates an earlier arm"),
                            arm.span,
                        )
                        .with_help(
                            "remove the repeated arm; union arms are normalized by semantic identity",
                        ),
                    );
                }
            }
        }
        for child in &node.children {
            collect(package, unit, child, warnings);
        }
    }

    collect(package, unit, &unit.tree.root, warnings);
}

pub(super) fn record_function_references(package: &mut SemanticPackage) {
    fn collect(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        references: &mut BTreeSet<(u32, usize, usize)>,
    ) {
        if node.kind == SyntaxKind::Name
            && let Some(symbol) =
                package.resolve_name_at(unit, node.span.start, node_text(&unit.source, node))
            && symbol.kind == SymbolKind::Function
            && let Some(declaration) = symbol.declaration_span
        {
            references.insert(span_key(declaration));
        }
        for child in &node.children {
            if node.kind == SyntaxKind::FunctionDeclaration && child.kind == SyntaxKind::Name {
                continue;
            }
            collect(package, unit, child, references);
        }
    }

    let references = package
        .units
        .iter()
        .fold(BTreeSet::new(), |mut references, unit| {
            collect(package, unit, &unit.tree.root, &mut references);
            references
        });
    package.referenced_functions = references;
}

fn collect_unused_top_level_function_warnings(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    warnings: &mut Vec<Diagnostic>,
) {
    if unit.bundled || unit.namespace.starts_with("/deps/") {
        return;
    }
    for function in &unit.functions {
        if function.owner.is_some() || function.name == "main" {
            continue;
        }
        let Some(declaration) = unit.tree.root.children.iter().find(|node| {
            node.kind == SyntaxKind::FunctionDeclaration && node.span == function.span
        }) else {
            continue;
        };
        let Some(name) = declaration
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Name)
        else {
            continue;
        };
        if !package.function_is_referenced(function.span) {
            warnings.push(
                Diagnostic::warning(
                    "W4005",
                    format!("function `{}` is never referenced", function.name),
                    name.span,
                )
                .with_help("remove the function or call, pass, or otherwise reference it"),
            );
        }
    }
}

fn collect_intentionally_unused_read_warning(
    package: &SemanticPackage,
    binding: &TypedBinding,
    events: &[BindingEvent],
    warnings: &mut Vec<Diagnostic>,
) {
    if binding.name.starts_with('_')
        && binding.name != "_"
        && let Some(span) = events
            .iter()
            .find_map(|event| {
                if let BindingEvent::Read { span, .. } = event {
                    Some(span)
                } else {
                    None
                }
            })
            .or_else(|| package.metadata_constant_reads.get(&span_key(binding.span)))
    {
        let suggested = binding.name.trim_start_matches('_');
        let help = if suggested.is_empty() {
            "rename the binding without a leading underscore".to_owned()
        } else {
            format!("rename the binding to `{suggested}`")
        };
        warnings.push(
            Diagnostic::warning(
                "W4006",
                format!(
                    "binding `{}` is marked intentionally unused but is read",
                    binding.name
                ),
                *span,
            )
            .with_help(help),
        );
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct GlobalStores {
    // A `global` update has its own typed binding, but not its own storage.
    pub(super) declarations: BTreeMap<Span, Span>,
    pub(super) exposed: BTreeSet<Span>,
}

pub(super) fn index_global_stores(package: &mut SemanticPackage) {
    fn collect(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        stores: &mut GlobalStores,
    ) {
        let symbol = match node.kind {
            SyntaxKind::Binding | SyntaxKind::Assignment
                if node.children.iter().any(|child| {
                    child.kind == SyntaxKind::DeclarationQualifier
                        && node_text(&unit.source, child) == "global"
                }) =>
            {
                node.assignment_target()
                    .and_then(|target| package.globals.get(node_text(&unit.source, target)))
            }
            SyntaxKind::PostfixExpression => node
                .children
                .first()
                .map(super::types::ungrouped_expression)
                .filter(|target| target.kind == SyntaxKind::Name)
                .and_then(|target| {
                    package.resolve_name_at(
                        unit,
                        target.span.start,
                        node_text(&unit.source, target),
                    )
                })
                .filter(|symbol| symbol.global),
            _ => None,
        };
        if let Some(declaration) = symbol.and_then(|symbol| symbol.binding_span) {
            stores.declarations.insert(node.span, declaration);
        }
        for child in &node.children {
            collect(package, unit, child, stores);
        }
    }

    if !package.globals.is_empty() {
        for index in 0..package.units.len() {
            let unit = &package.units[index];
            let mut stores = GlobalStores::default();
            collect(package, unit, &unit.tree.root, &mut stores);
            package.units[index].global_stores = stores;
        }
    }
}

#[derive(Default)]
struct GlobalUses<'a> {
    units: BTreeMap<u32, &'a SemanticUnit>,
    readers: BTreeMap<Span, BTreeSet<Option<Span>>>,
    exported: BTreeSet<Span>,
}

impl<'a> GlobalUses<'a> {
    fn collect(package: &'a SemanticPackage) -> Self {
        let mut uses = Self::default();
        if package.globals.is_empty() {
            return uses;
        }
        uses.units
            .extend(package.units.iter().map(|unit| (unit.source.id(), unit)));
        for symbol in package.globals.values() {
            if package.artifact == crate::ArtifactKind::Library
                && symbol.visibility == Visibility::Public
                && let Some(declaration) = symbol.binding_span
                && uses.units[&declaration.file].role == crate::SourceRole::Production
            {
                uses.exported.insert(declaration);
            }
        }
        for unit in &package.units {
            for (&site, &declaration) in &unit.global_stores.declarations {
                if let Some(events) = package.binding_events.get(&span_key(site)) {
                    for event in events {
                        if let BindingEvent::Read { span, .. } = event {
                            let owner =
                                uses.units[&span.file].enclosing_function_spans[&span.start];
                            uses.readers.entry(declaration).or_default().insert(owner);
                        }
                    }
                }
            }
        }
        uses
    }

    fn observable(&self, declaration: Span, store: Span) -> bool {
        let unit = self.units[&store.file];
        if store != declaration && !unit.global_stores.exposed.contains(&store) {
            return false;
        }
        // The read in `counter++` uses the incoming value. It does not make
        // the result observable to another function on its own.
        self.exported.contains(&declaration)
            || self.readers.get(&declaration).is_some_and(|readers| {
                let owner = unit.enclosing_function_spans[&store.start];
                readers.iter().any(|reader| *reader != owner)
            })
    }
}

fn is_exported_constant(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    binding: &TypedBinding,
) -> bool {
    package.artifact == crate::ArtifactKind::Library
        && unit.role == crate::SourceRole::Production
        && package
            .symbol(&unit.namespace, &binding.name)
            .is_some_and(|symbol| {
                symbol.declaration_span == Some(binding.span)
                    && symbol.visibility == Visibility::Public
                    && symbol.constant
            })
}

#[expect(
    clippy::too_many_lines,
    reason = "Warning selection combines program-global reads with per-binding events and lint policy"
)]
pub(crate) fn warnings(
    package: &SemanticPackage,
    lint_name_style: bool,
    lint_unused_functions: bool,
) -> Vec<Diagnostic> {
    let mut warnings = Vec::new();
    let globals = GlobalUses::collect(package);
    warnings.extend(package.import_warnings.iter().cloned());

    for unit in &package.units {
        if lint_name_style && !unit.bundled && !unit.namespace.starts_with("/deps/") {
            collect_name_style_warnings(unit, &mut warnings);
        }
        collect_duplicate_union_arm_warnings(package, unit, &mut warnings);
        if lint_unused_functions {
            collect_unused_top_level_function_warnings(package, unit, &mut warnings);
        }
        let mut loop_targets = BTreeSet::new();
        collect_loop_target_spans(&unit.tree.root, &mut loop_targets);
        for binding in &unit.typed_bindings {
            let parameter = unit.functions.iter().any(|contract| {
                contract
                    .parameters
                    .iter()
                    .any(|parameter| parameter.span == binding.span)
            });
            let loop_target = loop_targets.contains(&span_key(binding.span));
            let Some(events) = package.binding_events.get(&span_key(binding.span)) else {
                continue;
            };
            collect_intentionally_unused_read_warning(package, binding, events, &mut warnings);
            if binding.name == "_" {
                continue;
            }
            let global = unit.global_stores.declarations.get(&binding.span);
            for (index, event) in events.iter().enumerate() {
                let BindingEvent::Write {
                    span: store_span, ..
                } = event
                else {
                    continue;
                };
                if binding_store_value_is_read(package, binding.span, *store_span)
                    || (*store_span == binding.span
                        && package
                            .metadata_constant_reads
                            .contains_key(&span_key(binding.span)))
                {
                    continue;
                }
                // A fresh iteration target is allowed to be unused. Sharing
                // storage with another loop must not turn that into a dead
                // store, but an explicit overwrite still warrants W4002.
                if loop_targets.contains(&span_key(*store_span))
                    && !events[index + 1..]
                        .iter()
                        .take_while(|event| {
                            !matches!(event, BindingEvent::Write { span, .. }
                                if loop_targets.contains(&span_key(*span)))
                        })
                        .any(|event| matches!(event, BindingEvent::Write { .. }))
                {
                    continue;
                }
                let later_store = events[index + 1..]
                    .iter()
                    .any(|event| matches!(event, BindingEvent::Write { .. }));
                let initial_store = *store_span == binding.span;
                if global.is_some_and(|declaration| {
                    globals.observable(*declaration, *store_span)
                        || (initial_store
                            && !later_store
                            && (globals.exported.contains(declaration)
                                || globals.readers.contains_key(declaration)))
                }) {
                    continue;
                }
                let (code, message) = if initial_store && !later_store {
                    if parameter || loop_target || binding.name.starts_with('_') {
                        continue;
                    }
                    // Namespace initialization follows dependencies, not the order
                    // in which we visited declarations and their consumers.
                    if binding.scope.is_none()
                        && (events[..index]
                            .iter()
                            .any(|event| matches!(event, BindingEvent::Read { .. }))
                            || is_exported_constant(package, unit, binding))
                    {
                        continue;
                    }
                    ("W4001", format!("binding `{}` is never read", binding.name))
                } else if initial_store {
                    (
                        "W4002",
                        format!("initial value assigned to `{}` is never read", binding.name),
                    )
                } else {
                    (
                        "W4002",
                        format!("value assigned to `{}` is never read", binding.name),
                    )
                };
                warnings.push(Diagnostic::warning(code, message, *store_span));
            }
        }
    }
    warnings.sort_by_key(|diagnostic| {
        diagnostic
            .primary
            .map_or((u32::MAX, usize::MAX), |span| (span.file, span.start))
    });
    warnings
}

pub(super) fn object_method_mutates(
    package: &SemanticPackage,
    object_identity: &ObjectIdentity,
    method_name: &str,
) -> bool {
    if method_contract(package, object_identity, method_name, false)
        .is_some_and(|method| method.written_invocation_mode == InvocationMode::Mutable)
    {
        return true;
    }

    crate::rust_interop::projection::bound_operation(package.projection.bind_native_method(
        &object_identity.namespace,
        &object_identity.name,
        object_identity.native_projection.as_deref(),
        method_name,
        false,
        false,
    ))
    .is_some_and(|method| {
        matches!(
            method.receiver,
            Some(crate::rust_interop::projection::Receiver::MutableBorrow)
        )
    })
}

pub(super) fn validate_discarded_temporary_mutations(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    fn retained_receiver(unit: &SemanticUnit, receiver: &SyntaxNode) -> bool {
        if receiver.kind == SyntaxKind::Name {
            return true;
        }
        let [base, _field] = receiver.children.as_slice() else {
            return false;
        };
        receiver.kind == SyntaxKind::MemberExpression
            && retained_receiver(unit, base)
            && matches!(
                infer_receiver_value_type(unit, base, &unit.typed_bindings),
                Ok(Some(ValueType::Object(_)))
            )
    }

    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
    ) -> Result<(), SemanticFailure> {
        if node.kind == SyntaxKind::Block {
            for statement in &node.children {
                if statement.kind == SyntaxKind::CallExpression
                    && let Some(callee) = statement.children.first()
                    && let Some((receiver, receiver_type, member)) = typed_member_call(unit, callee)
                    && descriptor_is_collection(unit, &receiver_type)
                    && !retained_receiver(unit, receiver)
                {
                    let family = member
                        .split_once('.')
                        .map_or(member.as_str(), |(family, _)| family);
                    if member_invocation_mode_at(package, unit, receiver, &receiver_type, family)
                        == InvocationMode::Mutable
                    {
                        return Err(SemanticFailure {
                            source: unit.source.clone(),
                            diagnostics: vec![
                                Diagnostic::error(
                                    "T0128",
                                    format!(
                                        "mutating collection method `.{member}` cannot discard a temporary receiver"
                                    ),
                                    receiver.span,
                                )
                                .with_help(
                                    "bind the returned collection and explicitly store it back into the containing collection",
                                ),
                            ],
                        });
                    }
                }
            }
        }
        for child in &node.children {
            visit(package, unit, child)?;
        }
        Ok(())
    }

    for unit in &package.units {
        visit(package, unit, &unit.tree.root)?;
    }
    Ok(())
}

pub(crate) fn typed_member_call<'a>(
    unit: &SemanticUnit,
    callee: &'a SyntaxNode,
) -> Option<(&'a SyntaxNode, ValueType, String)> {
    let mut callee = callee;
    while matches!(
        callee.kind,
        SyntaxKind::GroupExpression | SyntaxKind::TypeExpression | SyntaxKind::AppliedType
    ) {
        callee = callee.children.first()?;
    }
    if let Ok(Some(call)) = collection_member_call(unit, callee, &unit.typed_bindings) {
        return Some(call);
    }
    let [receiver, member] = callee.children.as_slice() else {
        return None;
    };
    if callee.kind != SyntaxKind::MemberExpression {
        return None;
    }
    infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
        .ok()
        .flatten()
        .map(|receiver_type| {
            (
                receiver,
                receiver_type,
                node_text(&unit.source, member).to_owned(),
            )
        })
}

pub(crate) fn member_invocation_mode(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    receiver_type: &ValueType,
    member_name: &str,
) -> InvocationMode {
    if let ValueType::Reference(item)
    | ValueType::MutableReference(item)
    | ValueType::SharedReference(item) = receiver_type
    {
        return member_invocation_mode(package, unit, item.value_type_ref(), member_name);
    }
    if let ValueType::Object(identity)
    | ValueType::InvocationScopedNative {
        family: identity, ..
    } = receiver_type
    {
        if let Some(
            ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects),
        ) = object_field_type(unit, identity, member_name, false)
        {
            return effects.modes.written;
        }
        if method_contract(package, identity, member_name, false)
            .is_some_and(|method| method.written_invocation_mode == InvocationMode::Consuming)
            || crate::rust_interop::projection::bound_operation(
                package.projection.bind_native_method(
                    &identity.namespace,
                    &identity.name,
                    identity.native_projection.as_deref(),
                    member_name,
                    false,
                    false,
                ),
            )
            .is_some_and(|method| {
                method
                    .receiver
                    .is_some_and(crate::rust_interop::projection::Receiver::consumes)
            })
        {
            return if package.native_value_is_copyable(receiver_type) {
                InvocationMode::Shared
            } else {
                InvocationMode::Consuming
            };
        }
        if object_method_mutates(package, identity, member_name) {
            return InvocationMode::Mutable;
        }
        return InvocationMode::Shared;
    }
    match descriptor_operation(unit, receiver_type, member_name) {
        Some(
            "collection.add" | "collection.append" | "collection.clear" | "collection.extend"
            | "collection.insert" | "collection.next" | "collection.pop" | "collection.remove"
            | "collection.reverse" | "collection.set" | "collection.sort",
        ) => InvocationMode::Mutable,
        _ => InvocationMode::Shared,
    }
}
pub(crate) fn member_invocation_mode_at(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    receiver: &SyntaxNode,
    receiver_type: &ValueType,
    member_name: &str,
) -> InvocationMode {
    let parameter = match receiver_type {
        ValueType::TypeParameter(parameter) => Some(parameter.as_str()),
        ValueType::Reference(item)
        | ValueType::MutableReference(item)
        | ValueType::SharedReference(item) => match item.value_type_ref() {
            ValueType::TypeParameter(parameter) => Some(parameter.as_str()),
            _ => None,
        },
        _ => None,
    };
    if let Some(parameter) = parameter
        && let Some(bound) =
            super::generics::type_parameter_bound_at(unit, receiver.span.start, parameter)
    {
        return method_contract(package, bound, member_name, false)
            .map_or(InvocationMode::Shared, |method| {
                method.written_invocation_mode
            });
    }
    member_invocation_mode(package, unit, receiver_type, member_name)
}

pub(super) fn add_private_host_bindings<'a>(
    namespaces: &mut BTreeMap<String, Namespace>,
    path: &str,
    group: &str,
    bindings: impl IntoIterator<Item = &'a str>,
) {
    let namespace = namespaces.entry(path.to_owned()).or_default();
    for intrinsic in bindings {
        let local_name = format!("host-{intrinsic}");
        let previous = namespace.symbols.insert(
            local_name.clone(),
            Symbol {
                identity: format!("{path}::{local_name}"),
                lowering_identity: Some(format!("intrinsic:{group}::{intrinsic}")),
                name: local_name.clone(),
                namespace: path.to_owned(),
                visibility: Visibility::Private,
                global: false,
                constant: false,
                kind: SymbolKind::Function,
                declaration_span: None,

                binding_span: None,
            },
        );
        assert!(
            previous.is_none(),
            "duplicate private host binding `{path}::{local_name}`"
        );
    }
}

pub(super) fn namespace_with_objects<'a>(
    path: &str,
    names: impl IntoIterator<Item = &'a str>,
    kind: SymbolKind,
) -> Namespace {
    let symbols = names
        .into_iter()
        .map(|name| (name.to_owned(), compiler_owned_object(path, name, kind)))
        .collect();
    Namespace { symbols }
}

pub(super) fn compiler_owned_object(path: &str, name: &str, kind: SymbolKind) -> Symbol {
    Symbol {
        identity: format!("{path}::{name}"),
        lowering_identity: None,
        name: name.to_owned(),
        namespace: path.to_owned(),
        visibility: Visibility::Public,
        global: false,
        constant: false,
        kind,
        declaration_span: None,

        binding_span: None,
    }
}

pub(super) fn normalize_declared_path(components: &[&str]) -> Option<String> {
    if components.is_empty()
        || components
            .iter()
            .any(|component| matches!(*component, "/" | "..") || component.is_empty())
    {
        return None;
    }
    Some(format!("/{}", components.join("/")))
}

pub(super) fn resolve_path(current: &str, anchored: bool, path: &[&str]) -> Option<String> {
    let mut components = if anchored {
        Vec::new()
    } else {
        current
            .trim_start_matches('/')
            .split('/')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
    };
    for component in path {
        if *component == "/" {
            continue;
        }
        if *component == ".." {
            components.pop()?;
        } else {
            components.push(component);
        }
    }
    Some(format!("/{}", components.join("/")))
}

pub(super) fn declaration_name(node: &SyntaxNode, source: &SourceFile) -> Option<String> {
    (if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment) {
        node.assignment_target()
            .filter(|child| child.kind == SyntaxKind::Name)
    } else {
        node.children
            .iter()
            .find(|child| child.kind == SyntaxKind::Name)
    })
    .map(|child| node_text(source, child).to_owned())
}

pub(super) fn unary_operator_text(unit: &SemanticUnit, node: &SyntaxNode) -> Option<String> {
    node.unary_operator_text(unit.source.text())
        .map(str::to_owned)
}

pub(super) fn transparent_value_type(value_type: Option<ValueType>) -> Option<ValueType> {
    value_type.map(|value_type| match value_type {
        ValueType::Reference(item)
        | ValueType::MutableReference(item)
        | ValueType::SharedReference(item) => item.value_type(),
        value_type => value_type,
    })
}
pub(super) fn node_text<'a>(source: &'a SourceFile, node: &'a SyntaxNode) -> &'a str {
    node.name_override
        .as_deref()
        .unwrap_or_else(|| &source.text()[node.span.start..node.span.end])
}

pub(super) fn failure(
    source: &SourceFile,
    code: &'static str,
    message: impl Into<String>,
    span: Span,
) -> SemanticFailure {
    debug_assert_eq!(
        source.id(),
        span.file,
        "diagnostic {code} span belongs to a different source file"
    );
    SemanticFailure {
        source: source.clone(),
        diagnostics: vec![Diagnostic::error(code, message, span)],
    }
}
