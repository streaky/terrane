use std::sync::Arc;

use crate::SourceRole;
use crate::check_batch::{PreparedSource, SourceCacheClass, prepare_source};

use super::prelude::*;
use super::projected_demand::{
    ProjectedOwner, SourceResults, collect_associated_projected_member_demands,
    collect_demanded_projected_members, collect_projected_binding_owners, imported_projected_types,
};

fn has_modifier_applications(node: &SyntaxNode) -> bool {
    !node.modifier_applications.is_empty() || node.children.iter().any(has_modifier_applications)
}

fn collect_unsafe_rust_spans(node: &SyntaxNode, spans: &mut Vec<Span>) {
    if node.kind == SyntaxKind::UnsafeRustBlock {
        spans.push(node.span);
    }
    for child in &node.children {
        collect_unsafe_rust_spans(child, spans);
    }
}
fn collect_name_demand_sites(
    source: &SourceFile,
    node: &SyntaxNode,
    alias: &str,
    sites: &mut BTreeSet<String>,
) {
    if matches!(
        node.kind,
        SyntaxKind::ImportDeclaration
            | SyntaxKind::ObjectImport
            | SyntaxKind::ImportSelection
            | SyntaxKind::ImportAlias
            | SyntaxKind::NamespaceDeclaration
    ) {
        return;
    }
    if node.kind == SyntaxKind::Name && &source.text()[node.span.start..node.span.end] == alias {
        let (line, column) = source.line_column(node.span.start);
        sites.insert(format!("{}:{line}:{column}", source.path().display()));
    }
    for (index, child) in node.children.iter().enumerate() {
        if node.kind.child_field(index, child.kind) != "name" {
            collect_name_demand_sites(source, child, alias, sites);
        }
    }
}

fn first_name_demand_span(source: &SourceFile, node: &SyntaxNode, alias: &str) -> Option<Span> {
    if matches!(
        node.kind,
        SyntaxKind::ImportDeclaration
            | SyntaxKind::ObjectImport
            | SyntaxKind::ImportSelection
            | SyntaxKind::ImportAlias
            | SyntaxKind::NamespaceDeclaration
    ) {
        return None;
    }
    if node.kind == SyntaxKind::Name && &source.text()[node.span.start..node.span.end] == alias {
        return Some(node.span);
    }
    node.children
        .iter()
        .enumerate()
        .filter(|(index, child)| node.kind.child_field(*index, child.kind) != "name")
        .find_map(|(_, child)| first_name_demand_span(source, child, alias))
}

fn name_demand_span(units: &[SemanticUnit], source_id: u32, alias: &str) -> Option<Span> {
    let unit = units.iter().find(|unit| unit.source.id() == source_id)?;
    first_name_demand_span(&unit.source, &unit.tree.root, alias)
}

#[derive(Clone, Copy)]
enum ParseUnitKind {
    Authored(SourceRole),
    Dependency(SourceRole),
    Bundled,
}

fn parse_unit(
    source: &SourceFile,
    source_path: String,
    expected_namespace: Option<&str>,
    prelude: bool,
    kind: ParseUnitKind,
    syntax: Option<&Arc<SyntaxTree>>,
) -> Result<SemanticUnit, SemanticFailure> {
    let (role, bundled, cache_class) = match kind {
        ParseUnitKind::Authored(role) => (role, false, SourceCacheClass::Authored),
        ParseUnitKind::Dependency(role) => (role, false, SourceCacheClass::Dependency),
        ParseUnitKind::Bundled => (SourceRole::Bundled, true, SourceCacheClass::Bundled),
    };
    let allow_implicit_script_namespace =
        expected_namespace.is_none() && source.text().starts_with("#!");
    // Resolve a disk-backed identity once. Batch hits still need the current
    // caller's path (not the path that populated the in-memory batch).
    let source_path_on_disk = if bundled {
        None
    } else {
        crate::shared_cache::source_path(source)
    };
    let prepared = prepare_source(source, allow_implicit_script_namespace, cache_class, || {
        prepare_source_uncached(
            source,
            allow_implicit_script_namespace,
            source_path_on_disk.as_deref(),
            syntax,
        )
    })?;
    if let Some(expected) = expected_namespace
        && prepared.namespace != expected
    {
        return Err(SemanticFailure {
            source: source.clone(),
            diagnostics: vec![namespace_mismatch(
                source,
                &prepared.tree,
                &prepared.namespace,
                expected,
            )],
        });
    }
    let mut unit = new_unit(
        source.clone(),
        source_path,
        prepared,
        prelude,
        role,
        bundled,
    );
    unit.mutations.source_path = source_path_on_disk;
    Ok(unit)
}

fn new_unit(
    source: SourceFile,
    source_path: String,
    prepared: PreparedSource,
    prelude: bool,
    role: SourceRole,
    bundled: bool,
) -> SemanticUnit {
    let PreparedSource {
        tree,
        namespace,
        enclosing_function_spans,
        unsafe_rust_spans,
    } = prepared;
    SemanticUnit {
        source,
        source_path,
        tree,
        namespace,
        prelude,
        bundled,
        role,
        scopes: Vec::new(),
        declaration_metadata: Vec::new(),
        typed_bindings: Vec::new(),
        binding_index: std::sync::OnceLock::new(),
        mutations: super::mutation::MutationState::default(),
        functions: FunctionContracts::default(),
        source_enums: Vec::new(),
        source_enum_registry: std::sync::Arc::from([]),
        required_init_proofs: BTreeMap::new(),
        reference_owner_spans: BTreeSet::new(),
        reference_provenance: BTreeMap::new(),
        reference_assignment_provenance: Vec::new(),
        callable_drops_after: BTreeMap::new(),
        statement_owner_loans: BTreeMap::new(),
        reference_return_lenders: BTreeMap::new(),
        descriptors: Vec::new(),
        class_upcasts: std::sync::OnceLock::new(),
        trait_slot_effects: std::sync::Arc::default(),
        builtin_descriptors: builtin_descriptor_contracts(),
        comparable_foreign_objects: std::sync::Arc::default(),
        nonclone_foreign_objects: BTreeSet::new(),
        projected_error_objects: std::sync::Arc::default(),
        projected_interfaces_requiring_application: std::sync::Arc::default(),
        function_aliases: Arc::default(),
        function_contracts_by_span: Arc::default(),
        descriptor_aliases: BTreeMap::new(),
        projected_removals: Vec::new(),
        projected_member_inventory: std::sync::Arc::default(),
        projected_destination_functions: BTreeSet::new(),
        projected_call_specializations: BTreeMap::new(),
        checked_calls: std::sync::OnceLock::new(),
        checked_native_awaits: BTreeMap::new(),
        pending_native_awaits: false,
        checked_native_enum_arms: BTreeMap::new(),
        checked_native_enum_constructions: BTreeMap::new(),
        selected_expression_types: BTreeMap::new(),
        projected_callable_applications: BTreeMap::new(),
        flow_types: BTreeMap::new(),
        rust_storage_names: std::sync::OnceLock::new(),
        shared_reference_operands: std::sync::OnceLock::new(),
        plain_field_roots: std::sync::OnceLock::new(),
        field_observations: super::scoped_regions::FieldObservations::default(),
        flow_binding_ids: BTreeMap::new(),
        flow_binding_types: BTreeMap::new(),
        flow_replacements: BTreeMap::new(),
        flow_availability: BTreeMap::new(),
        uncertain_reads: std::sync::OnceLock::new(),
        flow_read_bindings: BTreeMap::new(),
        global_stores: super::diagnostics::GlobalStores::default(),
        async_callable_joined_reads: BTreeMap::new(),
        completion_capture_slots: BTreeSet::new(),
        invocation_scoped_function_results: BTreeMap::new(),
        enclosing_function_spans,
        unsafe_rust_spans,
        unreachable_spans: Vec::new(),
        evaluation_steps: Vec::new(),
        selections: Vec::new(),
    }
}

fn prepare_source_uncached(
    source: &SourceFile,
    allow_implicit_script_namespace: bool,
    source_path: Option<&std::path::Path>,
    syntax: Option<&Arc<SyntaxTree>>,
) -> Result<PreparedSource, SemanticFailure> {
    let tree = crate::syntax::snapshot::parse(source, source_path, syntax, || parse_syntax(source))
        .map_err(|diagnostics| SemanticFailure {
            source: source.clone(),
            diagnostics,
        })?;
    let namespace = declared_namespace(source, &tree, allow_implicit_script_namespace).map_err(
        |diagnostic| SemanticFailure {
            source: source.clone(),
            diagnostics: vec![diagnostic],
        },
    )?;
    let enclosing_function_spans = index_enclosing_function_spans(&tree.root);
    let mut unsafe_rust_spans = Vec::new();
    collect_unsafe_rust_spans(&tree.root, &mut unsafe_rust_spans);
    Ok(PreparedSource {
        tree,
        namespace,
        enclosing_function_spans,
        unsafe_rust_spans,
    })
}

fn parse_syntax(source: &SourceFile) -> Result<SyntaxTree, Vec<Diagnostic>> {
    let lexed = lexer::lex(source)?;
    let parsed = parser::parse(source, lexed);
    if parsed.diagnostics.is_empty() {
        Ok(parsed.tree)
    } else {
        Err(parsed.diagnostics)
    }
}

fn namespace_mismatch(
    source: &SourceFile,
    tree: &SyntaxTree,
    namespace: &str,
    expected: &str,
) -> Diagnostic {
    let span = tree
        .root
        .children
        .iter()
        .find(|node| node.kind == SyntaxKind::NamespaceDeclaration)
        .map_or(Span::new(source.id(), 0, source.text().len()), |node| {
            node.span
        });
    Diagnostic::error(
        "S2020",
        format!(
            "declared namespace `{namespace}` does not match `{expected}` required by its source directory"
        ),
        span,
    )
    .with_help(format!("declare `namespace {}`", expected.trim_start_matches('/')))
}

type ParsedSources<'a> = std::collections::HashMap<u32, (&'a SourceFile, &'a Arc<SyntaxTree>)>;

fn parse_authored_units(
    package: &Package,
    syntax: Option<&ParsedSources<'_>>,
) -> Result<Vec<SemanticUnit>, SemanticFailure> {
    let mut units = Vec::with_capacity(package.units.len());
    for unit in &package.units {
        let stage = crate::compilation_progress::start(
            "parsing authored source",
            unit.source.path().display(),
        );
        let kind = if package.library_source_ids.contains(&unit.source.id()) {
            ParseUnitKind::Dependency(unit.role)
        } else {
            ParseUnitKind::Authored(unit.role)
        };
        let parsed = parse_unit(
            &unit.source,
            unit.relative_path_text(),
            unit.expected_namespace.as_deref(),
            unit.prelude,
            kind,
            syntax
                .and_then(|trees| trees.get(&unit.source.id()))
                .filter(|(source, _)| {
                    source.path() == unit.source.path() && source.text() == unit.source.text()
                })
                .map(|(_, tree)| *tree),
        )?;
        stage.finish();
        units.push(parsed);
    }
    Ok(units)
}

fn persist_projection_inventory(
    package: &Package,
    projection: &crate::rust_interop::projection::Projection,
    demand_sites: &crate::rust_interop::projection::ProjectionDemandSites,
) -> Result<(), SemanticFailure> {
    let inventory = projection.documented_inventory(demand_sites);
    let path = package
        .root
        .join(crate::rust_interop::projection::GENERATED_PROJECTION_FILE);
    if std::fs::read_to_string(&path).ok().as_deref() == Some(&inventory) {
        return Ok(());
    }
    std::fs::create_dir_all(path.parent().expect("projection inventory has a parent"))
        .and_then(|()| std::fs::write(&path, inventory))
        .map_err(|error| {
            failure(
                &package.units[0].source,
                "S2028",
                format!(
                    "cannot write complete dependency projection inventory `{}`: {error}",
                    path.display()
                ),
                Span::new(package.units[0].source.id(), 0, 0),
            )
        })
}

#[derive(Default)]
struct ProjectedNames {
    symbols: BTreeMap<String, BTreeMap<String, Symbol>>,
    imports: Vec<Import>,
}

fn augment_units_with_projection(
    package: &Package,
    projection: &crate::rust_interop::projection::Projection,
    units: Vec<SemanticUnit>,
    persist_inventory: bool,
) -> Result<(Vec<SemanticUnit>, ProjectedNames), SemanticFailure> {
    let stage = crate::compilation_progress::start(
        "projecting dependency declarations and imports",
        package.root.display(),
    );
    let result = augment_units_with_projection_inner(package, projection, units, persist_inventory);
    if result.is_ok() {
        stage.finish();
    }
    result
}

#[expect(
    clippy::too_many_lines,
    reason = "unit projection applies removals and destination metadata atomically"
)]
fn augment_units_with_projection_inner(
    package: &Package,
    projection: &crate::rust_interop::projection::Projection,
    mut units: Vec<SemanticUnit>,
    persist_inventory: bool,
) -> Result<(Vec<SemanticUnit>, ProjectedNames), SemanticFailure> {
    let mut loaded = units
        .iter()
        .map(|unit| unit.namespace.clone())
        .collect::<BTreeSet<_>>();
    let mut next_source_id = package.next_source_id();
    let mut demand_sites = crate::rust_interop::projection::ProjectionDemandSites::new();
    let mut dependency_imports = BTreeMap::<String, BTreeSet<String>>::new();
    let mut imported_aliases = BTreeMap::<String, ProjectedOwner>::new();
    let source_results = SourceResults::new(&units, projection)?;
    for unit in &units {
        for import in source_results
            .imports(&unit.source)
            .iter()
            .filter(|import| import.target.starts_with("/deps/"))
        {
            if let Some(details) = projection.item_ambiguity(&import.target, &import.object) {
                return Err(failure(
                    &import.source,
                    "S2056",
                    format!(
                        "Rust dependency member `{}` in `{}` is ambiguous: {details}",
                        import.object, import.target
                    ),
                    import.span,
                ));
            }
            if let Some(owner) =
                projection.projected_owner_for_import(&import.target, &import.object)
            {
                imported_aliases.insert(import.alias.clone(), owner);
            }
            if persist_inventory {
                collect_name_demand_sites(
                    &unit.source,
                    &unit.tree.root,
                    &import.alias,
                    demand_sites
                        .entry((import.target.clone(), import.object.clone(), None))
                        .or_default(),
                );
            }
            dependency_imports
                .entry(import.target.clone())
                .or_default()
                .insert(import.object.clone());
        }
    }
    let mut imported_types = imported_projected_types(projection, &dependency_imports);
    imported_types.extend(imported_aliases);
    let mut binding_owners = BTreeMap::<String, BTreeSet<ProjectedOwner>>::new();
    for unit in &units {
        collect_projected_binding_owners(
            &unit.source,
            &unit.tree.root,
            &imported_types,
            &mut binding_owners,
            projection,
            &source_results,
        );
    }
    let mut demanded_members = BTreeMap::<ProjectedOwner, BTreeSet<String>>::new();
    for unit in &units {
        collect_demanded_projected_members(
            &unit.source,
            &unit.tree.root,
            &imported_types,
            &binding_owners,
            &mut demanded_members,
            &mut demand_sites,
            &source_results,
        );
    }
    for unit in &units {
        collect_associated_projected_member_demands(
            &unit.source,
            &unit.tree.root,
            &imported_types,
            &mut demanded_members,
            &mut demand_sites,
            projection,
            &source_results,
        );
    }
    drop(source_results);
    if persist_inventory {
        persist_projection_inventory(package, projection, &demand_sites)?;
    }
    let invalid = |message| {
        let source = &package.units[0].source;
        failure(source, "S2028", message, Span::new(source.id(), 0, 0))
    };
    let (projected, demands) = projection
        .declaration_namespaces(&dependency_imports, &demanded_members)
        .map_err(invalid)?;
    let mut names = ProjectedNames::default();
    for plan in projected {
        if !loaded.insert(plan.namespace.clone()) {
            continue;
        }
        let path = format!(
            "<terrane>/projected/{}.trn",
            plan.namespace.trim_start_matches('/')
        );
        let published =
            super::native_declarations::publish(projection, &plan, &demands, next_source_id, &path)
                .map_err(invalid)?;
        next_source_id = next_source_id.saturating_add(1);
        let namespace = plan.namespace;
        names.symbols.insert(namespace.clone(), published.symbols);
        names.imports.extend(published.imports);
        let span = Span::new(published.source.id(), 0, published.source.text().len());
        let prepared = PreparedSource {
            namespace,
            tree: Arc::new(SyntaxTree {
                lexed: terrane_lexer::tokens::LexedSource {
                    tokens: Vec::new(),
                    trivia: Vec::new(),
                    logical_lines: Vec::new(),
                },
                root: SyntaxNode::new(SyntaxKind::CompilationUnit, span, 0..0, Vec::new()),
            }),
            enclosing_function_spans: BTreeMap::new(),
            unsafe_rust_spans: Vec::new(),
        };
        let mut unit = new_unit(
            published.source,
            path,
            prepared,
            package.prelude,
            SourceRole::Bundled,
            true,
        );
        unit.functions = published.functions.into();
        unit.descriptors = published.descriptors;
        units.push(unit);
    }
    let mut index = 0;
    let mut loaded_process_signals = false;
    while index < units.len() {
        let imports = imports_in_tree(&units[index])?;
        // The always-loaded value unit provides process-signal. Let normal name
        // resolution consult the subscription unit for every other import.
        let signals = &crate::bundled::PROCESS_SIGNALS;
        let load_process_signals = !loaded_process_signals
            && imports.iter().any(|import| {
                import.target == signals.namespace
                    && (import.namespace_wide || import.object != "process-signal")
            });
        loaded_process_signals |= load_process_signals;
        let mut targets = imports
            .into_iter()
            .map(|import| import.target)
            .collect::<BTreeSet<_>>();
        if units[index].prelude && has_modifier_applications(&units[index].tree.root) {
            targets.insert("/core/modifiers".to_owned());
        }
        let bundled = targets
            .into_iter()
            .filter_map(|target| {
                let bundled = crate::bundled::source(&target)?;
                loaded.insert(target).then_some(bundled)
            })
            .chain(load_process_signals.then_some(signals));
        for bundled in bundled {
            let source = SourceFile::new(
                next_source_id,
                std::path::PathBuf::from(format!("<terrane>/{}", bundled.path)),
                bundled.text.to_owned(),
            );
            next_source_id = next_source_id.saturating_add(1);
            units.push(parse_unit(
                &source,
                bundled.path.to_owned(),
                Some(bundled.namespace),
                package.prelude,
                ParseUnitKind::Bundled,
                None,
            )?);
        }
        index += 1;
    }
    let projected_member_inventory = std::sync::Arc::new(projection.projected_member_inventory());
    for unit in &mut units {
        unit.projected_removals.clone_from(&projection.removed);
        unit.projected_member_inventory = projected_member_inventory.clone();
        unit.projected_destination_functions
            .clone_from(&projection.checked_calls.destination_functions);
    }
    Ok((units, names))
}
fn validate_projected_static_declines(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
    ) -> Result<(), SemanticFailure> {
        if node.kind == SyntaxKind::MatchCase {
            // A variant selector is a pattern, not a static operation. Enum matching
            // validates its payload availability; runtime expressions in the arm still
            // use the ordinary projected-operation admission checks.
            for child in node.children.iter().skip(1) {
                visit(package, unit, child)?;
            }
            return Ok(());
        }
        if node.kind == SyntaxKind::StaticMemberExpression
            && let [receiver, member] = node.children.as_slice()
            && let Some(owner) = package.resolve_name_at(
                unit,
                receiver.span.start,
                node_text(&unit.source, receiver),
            )
            && owner.kind == SymbolKind::Class
            && owner.namespace.starts_with("/deps/")
        {
            let member_name = node_text(&unit.source, member);
            // Other From implementations can collide in the inventory. A checked
            // conversion selects its exact implementation from the actual input.
            if let Some(reason) = package.projection.declined_method_reason(
                &owner.namespace,
                &owner.name,
                member_name,
            ) && !(member_name == "from"
                && super::bindings::projected_function_for_call(package, unit, node, false)
                    .and_then(crate::rust_interop::projection::conversions::from_destination)
                    .is_some())
            {
                return Err(failure(
                    &unit.source,
                    "T0105",
                    format!(
                        "Rust dependency static member `{member_name}` on class `{}` is not projected: {reason}",
                        node_text(&unit.source, receiver),
                    ),
                    member.span,
                ));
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

fn dependency_demands_from_units(
    units: &[SemanticUnit],
) -> Result<BTreeSet<(String, String)>, SemanticFailure> {
    Ok(units
        .iter()
        .map(imports_in_tree)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .filter(|import| import.target.starts_with("/deps/"))
        .map(|import| (import.target, import.object))
        .collect())
}

/// Parses authored package units and returns the exact dependency imports that can demand
/// generated or externally reexported projection fragments.
///
/// # Errors
/// Returns the first source-oriented lexer, parser, or import discovery failure.
pub fn dependency_projection_demands(
    package: &Package,
) -> Result<BTreeSet<(String, String)>, SemanticFailure> {
    Ok(
        dependency_demands_from_units(&parse_authored_units(package, None)?)?
            .into_iter()
            .filter(|(namespace, _)| namespace.starts_with("/deps/"))
            .collect(),
    )
}

fn native_runtime_demand(units: &[SemanticUnit]) -> Result<bool, SemanticFailure> {
    for unit in units {
        let imports = imports_in_tree(unit)?;
        if imports.iter().any(|import| {
            import.target == crate::rust_interop::projection::core_native::NAMESPACE
                && matches!(
                    import.object.as_str(),
                    "native-tcp-listener"
                        | "native-tcp-stream"
                        | "host-listener-transfer"
                        | "host-stream-transfer"
                )
        }) || contains_into_native_call(&unit.source, &unit.tree.root)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn contains_into_native_call(source: &SourceFile, node: &SyntaxNode) -> bool {
    (node.kind == SyntaxKind::CallExpression
        && node.children.first().is_some_and(|callee| {
            callee.kind == SyntaxKind::MemberExpression
                && callee.children.get(1).is_some_and(|member| {
                    &source.text()[member.span.start..member.span.end] == "into-native"
                })
        }))
        || node
            .children
            .iter()
            .any(|child| contains_into_native_call(source, child))
}

fn dependency_projection(
    package: &Package,
    runtime_demand: bool,
    observe: Option<&mut dyn FnMut(&str)>,
) -> Result<crate::rust_interop::projection::Projection, SemanticFailure> {
    crate::rust_interop::projection::resolve_observing(
        &package.root,
        &package.rust_dependencies,
        None,
        runtime_demand,
        observe,
    )
    .map_err(|error| {
        failure(
            &package.units[0].source,
            "S2028",
            error.message,
            Span::new(package.units[0].source.id(), 0, 0),
        )
    })
}

/// Builds the complete namespace tree, then resolves declarations and imports.
///
/// Semantic phases fail at the first diagnostic in deterministic package and source
/// order. Unlike independently discoverable manifest errors, later semantic errors can
/// depend on declarations or imports that an earlier error prevented from assembling.
///
/// # Errors
/// Returns the first source-oriented lexer, parser, namespace, scope, or import failure.
pub fn analyze(package: &Package) -> Result<SemanticPackage, SemanticFailure> {
    analyze_observing_projection(package, None)
}

/// Only build commands publish the package's report. Editor buffers may contain
/// unsaved imports and must not replace the inventory of the on-disk sources.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProjectionReport {
    Publish,
    Skip,
}

/// Binding evidence is only for navigation, never lowering or edit validation.
#[derive(Default)]
pub(crate) struct AnalysisRecovery {
    pub(crate) projection: Option<std::sync::Arc<crate::rust_interop::projection::Projection>>,
    pub(crate) bindings: Option<Box<SemanticPackage>>,
}

pub(crate) fn analyze_observing_projection(
    package: &Package,
    observe: Option<&mut dyn FnMut(&str)>,
) -> Result<SemanticPackage, SemanticFailure> {
    analyze_with_recovery(package, observe, None, ProjectionReport::Publish, None)
}

pub(crate) fn analyze_with_recovery(
    package: &Package,
    observe: Option<&mut dyn FnMut(&str)>,
    retain: Option<&mut AnalysisRecovery>,
    report: ProjectionReport,
    syntax: Option<&ParsedSources<'_>>,
) -> Result<SemanticPackage, SemanticFailure> {
    let units = parse_authored_units(package, syntax)?;
    let stage = crate::compilation_progress::start(
        "resolving dependency projection",
        package.root.display(),
    );
    let projection = dependency_projection(package, native_runtime_demand(&units)?, observe)?;
    stage.finish();
    analyze_parsed_with_projection(
        package,
        projection,
        units,
        report == ProjectionReport::Publish,
        false,
        retain,
    )
}

/// Prepares canonical declared signatures and metadata before generated bodies exist.
/// The completed program always passes through the full analysis afterward.
pub(crate) fn analyze_declarations(package: &Package) -> Result<SemanticPackage, SemanticFailure> {
    analyze_declarations_observing_projection(package, None, ProjectionReport::Publish)
}

pub(crate) fn analyze_declarations_observing_projection(
    package: &Package,
    observe: Option<&mut dyn FnMut(&str)>,
    report: ProjectionReport,
) -> Result<SemanticPackage, SemanticFailure> {
    let units = parse_authored_units(package, None)?;
    let projection = dependency_projection(package, native_runtime_demand(&units)?, observe)?;
    analyze_parsed_with_projection(
        package,
        projection,
        units,
        report == ProjectionReport::Publish,
        true,
        None,
    )
}

#[cfg(test)]
pub(super) fn analyze_with_projection(
    package: &Package,
    mut projection: crate::rust_interop::projection::Projection,
) -> Result<SemanticPackage, SemanticFailure> {
    use crate::rust_interop::projection::{NativeInterfaceInventory, checked_calls::Handoff};
    if projection.checked_calls.is_empty() {
        projection.checked_calls = Handoff::produce(&projection);
    }
    if projection.interface_inventory.is_empty() {
        projection.interface_inventory = NativeInterfaceInventory::produce(&projection);
    }
    let units = parse_authored_units(package, None)?;
    analyze_parsed_with_projection(package, projection, units, false, false, None)
}

#[expect(
    clippy::too_many_lines,
    reason = "semantic phase orchestration remains linear and order-sensitive"
)]
fn analyze_parsed_with_projection(
    package: &Package,
    mut projection: crate::rust_interop::projection::Projection,
    units: Vec<SemanticUnit>,
    persist_inventory: bool,
    declarations_only: bool,
    mut retain: Option<&mut AnalysisRecovery>,
) -> Result<SemanticPackage, SemanticFailure> {
    crate::rust_interop::projection::core_native::augment(&mut projection);
    let projection = std::sync::Arc::new(projection);
    if let Some(slot) = retain.as_deref_mut() {
        slot.projection = Some(std::sync::Arc::clone(&projection));
    }
    debug_assert!(
        projection.inventories_are_sorted(),
        "resolved projection inventories must be ordered by namespace and name"
    );
    let (mut units, projected_names) =
        augment_units_with_projection(package, &projection, units, persist_inventory)?;
    let declarations = crate::compilation_progress::start(
        "resolving namespaces, declarations, and imports",
        package.root.display(),
    );
    let projected_error_objects = std::sync::Arc::new(
        projection
            .error_type_identities()
            .map(|(namespace, name)| ObjectIdentity::new(namespace, name))
            .collect(),
    );
    let mut comparable = BTreeSet::new();
    let mut requiring_application = BTreeSet::new();
    for item in projection
        .dependencies
        .iter()
        .flat_map(|dependency| &dependency.items)
    {
        use crate::rust_interop::projection::ProjectedKind;
        match &item.kind {
            ProjectedKind::Enum {
                data_carrying: false,
                comparable: true,
                ..
            } => {
                comparable.insert(ObjectIdentity::new(&item.namespace, &item.name));
            }
            ProjectedKind::Interface(interface) if interface.associated_type.is_some() => {
                requiring_application.insert(ObjectIdentity::new(&item.namespace, &item.name));
            }
            _ => {}
        }
    }
    let comparable = std::sync::Arc::new(comparable);
    let requiring_application = std::sync::Arc::new(requiring_application);
    for unit in &mut units {
        unit.projected_error_objects = std::sync::Arc::clone(&projected_error_objects);
        unit.comparable_foreign_objects = std::sync::Arc::clone(&comparable);
        unit.projected_interfaces_requiring_application =
            std::sync::Arc::clone(&requiring_application);
    }
    validate_compiler_owned_names(&units)?;

    let mut namespaces = bootstrap_namespaces();
    for unit in &units {
        if !unit.bundled && compiler_namespace(&unit.namespace) {
            let span = unit
                .tree
                .root
                .children
                .iter()
                .find(|node| node.kind == SyntaxKind::NamespaceDeclaration)
                .map_or(Span::new(unit.source.id(), 0, 0), |node| node.span);
            return Err(failure(
                &unit.source,
                "S2017",
                format!(
                    "cannot declare into compiler-owned namespace `{}`",
                    unit.namespace
                ),
                span,
            ));
        }
        namespaces.entry(unit.namespace.clone()).or_default();
    }
    let production_namespaces = units
        .iter()
        .filter(|unit| unit.role == crate::SourceRole::Production)
        .map(|unit| unit.namespace.as_str())
        .collect::<BTreeSet<_>>();
    if let Some(unit) = units.iter().find(|unit| {
        unit.role == crate::SourceRole::IntegrationTest
            && production_namespaces.contains(unit.namespace.as_str())
    }) {
        let span = unit
            .tree
            .root
            .children
            .iter()
            .find(|node| node.kind == SyntaxKind::NamespaceDeclaration)
            .map_or(Span::new(unit.source.id(), 0, 0), |node| node.span);
        return Err(failure(
            &unit.source,
            "S2054",
            format!(
                "integration test cannot declare production namespace `{}`",
                unit.namespace
            ),
            span,
        ));
    }

    for (namespace, symbols) in projected_names.symbols {
        namespaces
            .get_mut(&namespace)
            .expect("native declaration namespace assembled above")
            .symbols = symbols;
    }
    let mut imports = projected_names.imports;
    let mut globals = BTreeMap::<String, Symbol>::new();
    collect_top_level_globals(&units, &mut globals, None)?;
    for unit in &units {
        collect_unit(unit, &mut namespaces, &mut globals, &mut imports)?;
    }
    let discovered_imports = units
        .iter()
        .map(imports_in_tree)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    if package.purpose == crate::PackagePurpose::Production
        && let Some(import) = discovered_imports.iter().find(|import| {
            !import.bundled
                && (import.target == "/core/testing" || import.target.starts_with("/core/testing/"))
        })
    {
        return Err(failure(
            &import.source,
            "S2053",
            format!(
                "test-only namespace `{}` is unavailable to production sources",
                import.target
            ),
            import.span,
        ));
    }
    for import in discovered_imports.iter().filter(|import| !import.bundled) {
        for capability in namespace_capabilities(&import.target) {
            if !package.profile.allows(capability) {
                return Err(failure(
                    &import.source,
                    "S2032",
                    format!(
                        "profile `{}` forbids capability `{capability}` required by `{}` imported by `{}`",
                        package.profile.name, import.target, import.namespace
                    ),
                    import.span,
                ));
            }
        }
    }
    let test_only_namespaces = units
        .iter()
        .filter(|unit| {
            matches!(
                unit.role,
                crate::SourceRole::UnitTest
                    | crate::SourceRole::IntegrationTest
                    | crate::SourceRole::EndToEndTest
            )
        })
        .map(|unit| unit.namespace.as_str())
        .filter(|namespace| !production_namespaces.contains(namespace))
        .collect::<BTreeSet<_>>();
    for import in &discovered_imports {
        let role = units
            .iter()
            .find(|unit| unit.source.id() == import.source.id())
            .map_or(crate::SourceRole::Bundled, |unit| unit.role);
        if role == crate::SourceRole::Production
            && test_only_namespaces.contains(import.target.as_str())
        {
            return Err(failure(
                &import.source,
                "S2055",
                format!(
                    "production source cannot import test-only namespace `{}`",
                    import.target
                ),
                import.span,
            ));
        }
        if role == crate::SourceRole::EndToEndTest
            && production_namespaces.contains(import.target.as_str())
        {
            return Err(failure(
                &import.source,
                "S2054",
                format!(
                    "end-to-end test must drive the application artifact instead of importing `{}`",
                    import.target
                ),
                import.span,
            ));
        }
    }
    let mut unused_unavailable_imports = BTreeSet::new();
    for import in &discovered_imports {
        let Some(dependency) = import
            .target
            .strip_prefix("/deps/")
            .and_then(|path| path.split('/').next())
        else {
            continue;
        };
        if !package
            .rust_dependencies
            .iter()
            .any(|declared| declared.name.replace('_', "-") == dependency)
        {
            return Err(failure(
                &import.source,
                "S2027",
                format!("Rust dependency `{dependency}` is not declared in `package.toml`"),
                import.span,
            ));
        }
        if projection
            .checked_calls
            .free_declaration(&import.target, &import.object)
            .is_none()
            && projection.item(&import.target, &import.object).is_none()
        {
            let Some(demand_span) = name_demand_span(&units, import.source.id(), &import.alias)
            else {
                unused_unavailable_imports.insert((
                    import.source.id(),
                    import.span.start,
                    import.target.clone(),
                    import.object.clone(),
                ));
                continue;
            };
            if let Some(details) = projection.item_ambiguity(&import.target, &import.object) {
                return Err(failure(
                    &import.source,
                    "S2056",
                    format!(
                        "Rust dependency member `{}` in `{}` is ambiguous: {details}",
                        import.object, import.target
                    ),
                    demand_span,
                ));
            }
            if let Some(removed) = projection
                .removed
                .iter()
                .find(|removed| removed.namespace == import.target && removed.name == import.object)
            {
                return Err(failure(
                    &import.source,
                    "S2031",
                    format!(
                        "Rust dependency member `{}` in `{}` was present in a previous projection at dependency version `{}`, but is absent from the current projection at version `{}`",
                        import.object,
                        import.target,
                        removed.previous_version,
                        removed.current_version
                    ),
                    demand_span,
                ));
            }
            let reason = projection.dependencies.iter().find_map(|dependency| {
                dependency.declined.iter().find_map(|declined| {
                    (crate::rust_interop::projection::namespace_for_rust_path(
                        dependency,
                        &declined.rust_path,
                    ) == import.target
                        && declined.rust_path.rsplit("::").next() == Some(import.object.as_str()))
                    .then_some(declined.reason.as_str())
                })
            });
            let message = reason.map_or_else(
                || {
                    format!(
                        "Rust dependency projection has no member `{}` in `{}`; see `{}` for the complete projection inventory and current demand",
                        import.object,
                        import.target,
                        crate::rust_interop::projection::GENERATED_PROJECTION_FILE,
                    )
                },
                |reason| {
                    format!(
                        "Rust dependency member `{}` in `{}` is not projected: {reason}; see `{}` for the complete projection inventory and current demand",
                        import.object,
                        import.target,
                        crate::rust_interop::projection::GENERATED_PROJECTION_FILE,
                    )
                },
            );
            return Err(failure(&import.source, "S2029", message, demand_span));
        }
    }
    imports.retain(|import| {
        !unused_unavailable_imports.contains(&(
            import.source.id(),
            import.span.start,
            import.target.clone(),
            import.object.clone(),
        ))
    });
    let prelude_namespaces = units
        .iter()
        .filter(|unit| unit.prelude)
        .map(|unit| unit.namespace.clone())
        .collect::<BTreeSet<_>>();
    let prelude_bindings = if prelude_namespaces.is_empty() {
        BTreeMap::new()
    } else {
        bootstrap_prelude()
    };
    materialize_projected_public_aliases(&imports, &mut namespaces, &projection)?;
    if declarations_only {
        // Generated imports have no bindings yet; no placeholder declarations are invented.
        // Every authored import is resolved again in the mandatory final analysis.
        imports.retain(|import| {
            namespaces.get(&import.target).is_some_and(|namespace| {
                import.namespace_wide || namespace.symbols.contains_key(&import.object)
            })
        });
    }
    let mut import_warnings = resolve_imports(
        &imports,
        &mut namespaces,
        &globals,
        &prelude_bindings,
        &prelude_namespaces,
    )?;
    let mut scope_cache = NamespaceScopes::default();
    for unit in &mut units {
        unit.scopes = collect_lexical_scopes(
            unit,
            &namespaces,
            &globals,
            &prelude_bindings,
            &mut scope_cache,
        )?;
        import_warnings.extend(
            unit.scopes
                .iter()
                .flat_map(|scope| scope.import_warnings.iter().cloned()),
        );
    }
    let mut semantic = bound_package(
        package,
        projection,
        units,
        namespaces,
        globals,
        prelude_bindings,
        import_warnings,
    );
    declarations.finish();
    if declarations_only {
        let declarations = crate::compilation_progress::start(
            "preparing consumer declaration metadata",
            package.root.display(),
        );
        super::objects::prepare_type_declarations(&mut semantic)?;
        super::annotations::populate_declaration_metadata(&mut semantic)?;
        declarations.finish();
    } else if let Err(failure) = check_bound_package(package, &mut semantic) {
        if let Some(slot) = retain {
            slot.bindings = Some(Box::new(semantic));
        }
        return Err(failure);
    }
    Ok(semantic)
}

fn compiler_namespace(namespace: &str) -> bool {
    matches!(namespace, "/core" | "/deps")
        || namespace.starts_with("/core/")
        || namespace.starts_with("/deps/")
        || crate::bundled::source(namespace).is_some()
}

fn bound_package(
    package: &Package,
    projection: std::sync::Arc<crate::rust_interop::projection::Projection>,
    units: Vec<SemanticUnit>,
    namespaces: BTreeMap<String, Namespace>,
    globals: BTreeMap<String, Symbol>,
    prelude_bindings: BTreeMap<String, Symbol>,
    import_warnings: Vec<Diagnostic>,
) -> SemanticPackage {
    let descriptor_constructs = bootstrap_descriptor_constructs();

    SemanticPackage {
        identity: package.identity.clone(),
        prelude: package.prelude,
        reflection: package.reflection,
        executor: package.executor,
        artifact: package.artifact,
        execution_strategy: crate::execution::ExecutionStrategy::from_profile(package.executor),
        execution_requirements: crate::execution::ExecutionRequirements::default(),
        profile: package.profile.clone(),
        root: package.root.clone(),
        namespaces,
        globals,
        prelude_bindings,
        unresolved_wildcards: BTreeSet::new(),
        descriptor_constructs,
        units,
        descriptor_index: None,
        class_dispatch: std::sync::OnceLock::new(),
        aggregate_helper_loans: std::sync::OnceLock::new(),
        projection,
        native_probe_telemetry: NativeProbeTelemetry::default(),
        native_capabilities: BTreeMap::new(),
        binding_events: BTreeMap::new(),
        metadata_constant_reads: BTreeMap::new(),
        declaration_modifiers: BTreeMap::new(),
        referenced_functions: BTreeSet::new(),
        import_warnings,
        bootstrap_version: BOOTSTRAP_VERSION,
    }
}

mod recovery;
pub(crate) use recovery::recover_source_bindings;

fn check_bound_package(
    package: &Package,
    semantic: &mut SemanticPackage,
) -> Result<(), SemanticFailure> {
    let stage = crate::compilation_progress::start("type inference", package.root.display());
    // Typed modifier identity is required before pipeline initializer inference.
    // The declaration-only evaluator reads schema declarations and constants,
    // not executable initializer effects.
    super::objects::prepare_type_declarations(semantic)?;
    if super::modifiers::has_applications(semantic) {
        super::annotations::populate_declaration_metadata(semantic)?;
        super::modifiers::resolve_declaration_modifiers(semantic)?;
        super::pipeline_syntax::normalize(semantic)?;
    }
    super::throw_construction::normalize(semantic);
    super::interpolation::normalize_keys(semantic)?;
    for unit in &mut semantic.units {
        unit.shared_reference_operands.take();
    }
    super::mutation::prepare_sites(semantic);
    validate_initializer_dependencies(semantic)?;
    validate_projected_static_declines(semantic)?;
    super::ownership::validate_reference_expression_sites(semantic)?;
    let interface_slots = analyze_types(semantic)?;
    super::mutation::record_shared_arguments(semantic);
    super::written_types::validate(semantic)?;
    validate_global_writes(semantic)?;
    stage.finish();
    super::documents::validate_package_document_codecs(semantic)?;
    let references = crate::compilation_progress::start(
        "validating references and enum matches",
        package.root.display(),
    );
    // Reaching facts resolve loop-carried locals before source-order name checks.
    validate_references(semantic)?;
    super::enums::validate_enum_matches(semantic)?;
    if semantic.execution_strategy == crate::execution::ExecutionStrategy::Local {
        for unit in &semantic.units {
            if let Some(destructor) = unit
                .functions
                .iter()
                .find(|contract| contract.name == "destruct" && contract.is_async)
            {
                return Err(failure(
                    &unit.source,
                    "T0137",
                    "awaited destructors require the threaded executor",
                    destructor.span,
                ));
            }
        }
    }
    references.finish();
    let stage = crate::compilation_progress::start(
        "ownership, provenance, and effects",
        package.root.display(),
    );
    validate_shared_ownership_cycles(semantic)?;
    validate_error_clauses(semantic)?;
    analyze_reference_provenance(semantic)?;
    super::scoped_regions::record_native_lender_owners(semantic);
    let overrides = super::objects::override_effect_edges(semantic);
    infer_throwing_effects(semantic, &overrides)?;
    interface_slots.validate_effects(semantic)?;
    stage.finish();
    record_binding_mutability(semantic);
    populate_function_aliases(semantic);
    let stage =
        crate::compilation_progress::start("final semantic validation", package.root.display());
    validate_final_semantics(semantic, super::bindings::FutureOverrides::new(&overrides))?;
    stage.finish();
    super::mutation::finalize(semantic);
    Ok(())
}

fn validate_final_semantics(
    semantic: &mut SemanticPackage,
    mut futures: super::bindings::FutureOverrides<'_>,
) -> Result<(), SemanticFailure> {
    refresh_typed_bindings_after_effect_inference(semantic)?;
    super::pipelines::validate(semantic)?;
    super::interpolation::validate(semantic)?;
    super::objects::validate_closed_interface_bindings(semantic)?;
    super::ownership::record_callable_drop_facts(semantic);
    // Refreshing inferred types rebuilds bindings; restore their mutation facts.
    record_binding_mutability(semantic);
    // Exact callable captures can make an environment noncopyable. Validate
    // transfers only after effect inference has refreshed binding types.
    if let Err(ownership) = validate_moves(semantic) {
        // A required destination's repeated write takes precedence over a moved
        // operand of that same assignment. Keep unrelated initialization errors
        // in their established phase after call and availability validation.
        if let Err(initialization) = super::initialization::validate(semantic)
            && initialization.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "T0222"
                    && diagnostic.primary.is_some_and(|target| {
                        ownership.diagnostics.iter().any(|diagnostic| {
                            diagnostic.primary.is_some_and(|operand| {
                                target.file == operand.file
                                    && target.start <= operand.start
                                    && operand.end <= target.end
                            })
                        })
                    })
            })
        {
            return Err(initialization);
        }
        return Err(ownership);
    }
    super::ownership::validate_native_captures(semantic)?;
    analyze_selections(semantic)?;
    validate_class_field_initializers(semantic)?;
    validate_constant_reassignment(semantic)?;
    validate_global_definite_assignment(semantic)?;
    super::diagnostics::index_global_stores(semantic);
    validate_definite_assignment(semantic)?;
    // Preserve source availability errors before checking backend storage support.
    super::bindings::validate_namespace_storage(semantic)?;
    record_binding_events(semantic);
    super::ownership::validate_return_preservation(semantic)?;
    // Callable values and pending tasks carry the producer's execution
    // contract. A newly local producer may change a caller on the next pass.
    while infer_task_transferability(semantic, &mut futures) {
        refresh_typed_bindings_after_effect_inference(semantic)?;
        record_binding_mutability(semantic);
        record_binding_events(semantic);
    }
    validate_projected_callback_arguments(semantic)?;
    validate_calls(semantic)?;
    super::reference_validation::validate_reference_writes(semantic)?;
    let unreachable_units = validate_control_flow(semantic)?;
    // Return checking completes the conversion inventory. Earlier native and
    // callable flow queries can have observed only a prefix of its edges.
    if semantic.class_dispatch.get().is_some()
        && semantic
            .units
            .iter()
            .any(|unit| unit.class_upcasts.get().is_some())
    {
        semantic.class_dispatch.take();
        semantic.aggregate_helper_loans.take();
        if let Some(index) = &mut semantic.descriptor_index {
            index.concrete_field_loan_classes.take();
        }
        super::ownership::record_callable_drop_facts(semantic);
    }
    // A read needs the selected parameter slot and the complete dispatch
    // inventory: an override can store an input its base implementation ignores.
    super::parallel::try_for_each_unit(
        semantic.units.iter(),
        super::parallel::source_work(&semantic.units),
        |unit| super::collections::validate_read_requirements(semantic, unit),
    )?;
    // Direct loans already have provenance. Diagnose consumption of their
    // owner before asking whether a borrow can survive suspension.
    validate_referenced_replacements(semantic)?;
    super::generic_recursion::validate(semantic)?;
    validate_discarded_temporary_mutations(semantic)?;
    super::initialization::validate(semantic)?;
    validate_suspension_ownership(semantic)?;
    validate_task_consumption(semantic)?;
    super::task_groups::validate_task_groups(semantic)?;
    validate_task_transferability(semantic)?;
    super::objects::validate_interface_storage(semantic)?;
    // Async result types and aggregate loans need the same complete dispatch
    // inventory, including argument and return upcasts.
    if super::scoped_regions::record_async_result_lenders(semantic) {
        refresh_typed_bindings_after_effect_inference(semantic)?;
        record_binding_mutability(semantic);
        record_binding_events(semantic);
        super::scoped_regions::record_async_callable_storage(semantic);
    }
    super::scoped_regions::record_completion_capture_slots(semantic)?;
    super::scoped_regions::record_field_observations(semantic);
    super::scoped_regions::record_shared_async_views(semantic)?;
    super::parallel::try_for_each_unit(
        semantic.units.iter(),
        super::parallel::source_work(&semantic.units),
        |unit| super::scoped_regions::validate_aggregate_loan_invalidations(semantic, unit),
    )?;
    for (unit, unreachable_spans) in semantic.units.iter_mut().zip(unreachable_units) {
        unit.unreachable_spans = unreachable_spans;
        unit.evaluation_steps = collect_evaluation_steps(&unit.source, &unit.tree.root);
    }
    record_function_references(semantic);
    // Refresh metadata after inferred result/field types, escaping throwables
    // and exact invocation modes settle. This is not the early schema snapshot.
    // Metadata refresh replaces constant-read facts; resolving modifiers again
    // restores the compile-time reads made by their argument payloads.
    super::annotations::populate_declaration_metadata(semantic)?;
    super::modifiers::resolve_declaration_modifiers(semantic)?;
    super::scoped_regions::validate_scoped_regions(semantic)?;
    super::statement_owners::record(semantic);
    Ok(())
}

pub(super) fn identity_implements(package: &SemanticPackage, identity: &str, target: &str) -> bool {
    let Some((namespace, name)) = target.rsplit_once("::") else {
        return false;
    };
    let (is_unsafe, name) = name
        .strip_prefix("unsafe ")
        .map_or((false, name), |name| (true, name));
    let Some((owner_namespace, owner_name)) = identity.rsplit_once("::") else {
        return false;
    };
    // Imported descriptors retain their nominal key and declaration span.
    // Safe and unsafe declarations can share a symbol identity, not a table key.
    let symbol = package.symbol(owner_namespace, owner_name);
    package
        .find_descriptor_named(owner_namespace, owner_name, |object| {
            if object.base.is_none() && object.interfaces.is_empty() {
                return false;
            }
            let origin = if object.identity.is_unsafe {
                package.symbol(owner_namespace, &format!("unsafe::{owner_name}"))
            } else {
                symbol
            };
            origin.is_some_and(|origin| {
                origin.identity == identity && origin.declaration_span == Some(object.span)
            }) && effective_object_interfaces(package, object)
                .iter()
                .any(|interface| interface.nominal_key() == (namespace, name, is_unsafe))
        })
        .is_some()
}

#[expect(
    clippy::too_many_lines,
    reason = "error validation keeps throw, catch, and finally rules in one ordered traversal"
)]
pub(super) fn validate_error_clauses(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    #[expect(
        clippy::too_many_lines,
        reason = "the recursive visitor validates the complete structured-error boundary"
    )]
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        in_catch: bool,
    ) -> Result<(), SemanticFailure> {
        if node.kind == SyntaxKind::ThrowStatement {
            if node.children.is_empty() {
                if !in_catch {
                    return Err(failure(
                        &unit.source,
                        "T0020",
                        "bare `throw` is only valid inside a catch clause",
                        node.span,
                    ));
                }
            } else {
                let thrown = &node.children[0];
                let symbol = package.resolve_name_at(
                    unit,
                    thrown.span.start,
                    node_text(&unit.source, thrown.children.first().unwrap_or(thrown)),
                );
                let value_type = infer_value_type(unit, thrown, &unit.typed_bindings)?;
                let standard = symbol.is_some_and(|symbol| symbol.kind == SymbolKind::ErrorObject)
                    || matches!(
                        &value_type,
                        Some(ValueType::Object(identity))
                            if identity == &ObjectIdentity::new("/core/errors", "throwable")
                    );
                let object_name = match &value_type {
                    Some(ValueType::Descriptor(name)) => Some(name.as_str()),
                    _ if thrown.kind == SyntaxKind::CallExpression => thrown
                        .children
                        .first()
                        .filter(|callee| callee.kind == SyntaxKind::Name)
                        .map(|callee| node_text(&unit.source, callee)),
                    _ => None,
                };
                let throwable = standard
                    || matches!(
                        &value_type,
                        Some(ValueType::Object(identity))
                            if identity_implements(
                                package,
                                &identity.qualified_base(),
                                "/core/errors::throwable",
                            )
                    )
                    || object_name
                        .and_then(|name| {
                            package.resolve_name_at(
                                unit,
                                thrown.span.start,
                                name.rsplit_once("::").map_or(name, |(_, local)| local),
                            )
                        })
                        .is_some_and(|symbol| {
                            identity_implements(
                                package,
                                &symbol.identity,
                                "/core/errors::throwable",
                            )
                        });
                if !throwable {
                    return Err(failure(
                        &unit.source,
                        "T0021",
                        "thrown values must implement `throwable`",
                        thrown.span,
                    ));
                }
            }
        }
        if node.kind == SyntaxKind::TryStatement {
            let mut caught = BTreeSet::new();
            let mut catches_all = false;
            for clause in node
                .children
                .iter()
                .filter(|child| child.kind == SyntaxKind::CatchClause)
            {
                let mut descriptors = clause
                    .children
                    .iter()
                    .take_while(|child| child.kind == SyntaxKind::Name)
                    .peekable();
                if descriptors.peek().is_none() {
                    if catches_all {
                        return Err(failure(
                            &unit.source,
                            "T0022",
                            "catch-all clause is unreachable",
                            clause.span,
                        ));
                    }
                    catches_all = true;
                    continue;
                }
                for descriptor in descriptors {
                    let name = node_text(&unit.source, descriptor);
                    let symbol = package.resolve_name_at(unit, descriptor.span.start, name);
                    let valid = symbol.is_some_and(|symbol| {
                        symbol.kind == SymbolKind::ErrorObject
                            || (symbol.kind == SymbolKind::Interface
                                && symbol.identity == "/core/errors::throwable")
                            || (matches!(symbol.kind, SymbolKind::Class | SymbolKind::Enum)
                                && unit.projected_error_objects.contains(&ObjectIdentity::new(
                                    &symbol.namespace,
                                    &symbol.name,
                                )))
                            || (matches!(
                                symbol.kind,
                                SymbolKind::Class | SymbolKind::TypeDescriptor
                            ) && identity_implements(
                                package,
                                &symbol.identity,
                                "/core/errors::throwable",
                            ))
                    });
                    if !valid {
                        return Err(failure(
                            &unit.source,
                            "T0021",
                            format!("`{name}` is not a throwable descriptor"),
                            descriptor.span,
                        ));
                    }
                    let identity = &symbol.expect("validated error symbol").identity;
                    if catches_all || !caught.insert(identity) {
                        return Err(failure(
                            &unit.source,
                            "T0022",
                            format!("catch descriptor `{name}` is unreachable"),
                            descriptor.span,
                        ));
                    }
                    catches_all = identity == "/core/errors::throwable";
                }
            }
        }
        for child in &node.children {
            let child_in_catch = in_catch || node.kind == SyntaxKind::CatchClause;
            visit(package, unit, child, child_in_catch)?;
        }
        Ok(())
    }

    super::parallel::try_for_each_unit(
        package.units.iter(),
        super::parallel::source_work(&package.units),
        |unit| visit(package, unit, &unit.tree.root, false),
    )
}

pub(super) fn populate_namespace_function_contracts(package: &mut SemanticPackage) {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for unit in &mut package.units {
        groups
            .entry(unit.namespace.as_str())
            .or_default()
            .push(&mut unit.functions);
    }
    for mut group in groups.into_values().filter(|group| group.len() > 1) {
        let mut merged = Vec::with_capacity(group.iter().map(|functions| functions.len()).sum());
        for functions in &mut group {
            merged.append(functions.edit());
        }
        let merged = FunctionContracts::from(merged);
        for functions in group {
            *functions = merged.clone();
        }
    }
}

pub(super) fn populate_object_aliases(package: &mut SemanticPackage) {
    let contracts = package
        .units
        .iter()
        .flat_map(|unit| unit.descriptors.iter())
        .map(|contract| (contract.span, contract))
        .collect::<BTreeMap<_, _>>();
    if contracts.is_empty() {
        return;
    }
    let mut aliases = Vec::new();
    for (index, unit) in package.units.iter().enumerate() {
        // Scope entries repeat a visible declaration at many use sites. Never
        // copy its field table until we know this unit needs a new alias.
        let declared = unit
            .descriptors
            .iter()
            .map(|contract| contract.name.as_str())
            .collect::<BTreeSet<_>>();
        let mut seen = BTreeSet::new();
        for (visible_name, symbol) in package
            .namespaces
            .get(&unit.namespace)
            .into_iter()
            .flat_map(|namespace| &namespace.symbols)
            .chain(
                unit.scopes
                    .iter()
                    .flat_map(|scope| scope.symbols.iter())
                    .flat_map(|(name, symbols)| symbols.iter().map(move |symbol| (name, symbol))),
            )
        {
            let Some(span) = symbol.declaration_span else {
                continue;
            };
            if matches!(
                symbol.kind,
                SymbolKind::Class | SymbolKind::Interface | SymbolKind::Trait | SymbolKind::Enum
            ) && !declared.contains(visible_name.as_str())
                && seen.insert((visible_name, span))
                && let Some(&contract) = contracts.get(&span)
            {
                let mut alias = contract.clone();
                alias.name.clone_from(visible_name);
                aliases.push((index, alias));
            }
        }
    }
    if aliases.is_empty() {
        return;
    }
    for (index, alias) in aliases {
        package.units[index].descriptors.push(alias);
    }
    if package.descriptor_index.is_some() {
        package.index_descriptors();
    }
}

pub(super) fn populate_function_aliases(package: &mut SemanticPackage) {
    // Siblings already contain one another's contracts. Preserve the final
    // occurrence for each span without deep-copying every occurrence.
    let mut contracts = BTreeMap::new();
    for contract in package.units.iter().flat_map(|unit| &unit.functions).rev() {
        contracts
            .entry(span_key(contract.span))
            .or_insert_with(|| Arc::new(contract.clone()));
    }
    let mut namespaces = BTreeMap::new();
    for unit in &mut package.units {
        let (aliases, visible) = namespaces
            .entry(unit.namespace.as_str())
            .or_insert_with(|| {
                let mut aliases = BTreeMap::new();
                let mut visible = BTreeMap::new();
                for namespace_name in namespace_chain(&unit.namespace) {
                    let Some(namespace) = package.namespaces.get(&namespace_name) else {
                        continue;
                    };
                    for (visible_name, symbol) in &namespace.symbols {
                        if symbol.kind == SymbolKind::Function
                            && visible_from(symbol, &unit.namespace)
                            && let Some(span) = symbol.declaration_span
                            && let Some(contract) = contracts.get(&span_key(span))
                        {
                            aliases.entry(visible_name.clone()).or_insert(span);
                            visible
                                .entry(span_key(span))
                                .or_insert_with(|| Arc::clone(contract));
                        }
                    }
                }
                (Arc::new(aliases), Arc::new(visible))
            });
        let mut contracts_by_span = Arc::clone(visible);
        for symbol in unit
            .scopes
            .iter()
            .flat_map(|scope| scope.symbols.local.values())
            .flatten()
            .filter(|symbol| symbol.kind == SymbolKind::Function)
        {
            let Some(span) = symbol.declaration_span else {
                continue;
            };
            let key = span_key(span);
            if !contracts_by_span.contains_key(&key)
                && let Some(contract) = contracts.get(&key)
            {
                Arc::make_mut(&mut contracts_by_span).insert(key, Arc::clone(contract));
            }
        }
        unit.function_aliases = Arc::clone(aliases);
        unit.function_contracts_by_span = contracts_by_span;
    }
}

pub(super) fn lexical_function<'a>(
    unit: &'a SemanticUnit,
    name: &str,
    offset: usize,
) -> Option<&'a Symbol> {
    lexical_scope_chain(unit, offset).find_map(|scope| {
        scope.symbols.get(name)?.iter().rev().find(|symbol| {
            symbol.kind == SymbolKind::Function
                && symbol.binding_span.is_none_or(|span| span.end <= offset)
        })
    })
}

pub(super) fn resolved_function_contract<'a>(
    unit: &'a SemanticUnit,
    name: &str,
    offset: usize,
) -> Option<&'a FunctionContract> {
    lexical_function(unit, name, offset)
        .and_then(|symbol| {
            let span = symbol.declaration_span?;
            unit.function_contracts_by_span.get(&span_key(span))
        })
        .or_else(|| {
            let span = unit.function_aliases.get(name)?;
            unit.function_contracts_by_span.get(&span_key(*span))
        })
        .map(AsRef::as_ref)
}

fn enqueue_object_identity_dependencies(
    identity: &ObjectIdentity,
    queue: &mut Vec<ObjectIdentity>,
) {
    for argument in &identity.type_arguments {
        enqueue_value_type_object_dependencies(argument, queue);
    }
    if let Some(application) = &identity.application {
        enqueue_value_type_object_dependencies(application, queue);
    }
    for argument in identity.additional_native_arguments() {
        enqueue_value_type_object_dependencies(argument, queue);
    }
    queue.push(identity.base());
}

fn enqueue_value_type_object_dependencies(value_type: &ValueType, queue: &mut Vec<ObjectIdentity>) {
    match value_type {
        ValueType::Object(identity)
        | ValueType::InvocationScopedNative {
            family: identity, ..
        } => enqueue_object_identity_dependencies(identity, queue),
        ValueType::Optional(inner) => enqueue_value_type_object_dependencies(inner, queue),
        ValueType::Union(arms) => {
            for arm in arms {
                enqueue_value_type_object_dependencies(arm, queue);
            }
        }
        ValueType::Iterator(item)
        | ValueType::IterationStep(item)
        | ValueType::AsyncIterationStep(item)
        | ValueType::ChannelPair(item)
        | ValueType::ChannelSender(item)
        | ValueType::ChannelReceiver(item)
        | ValueType::ChannelSendOutcome(item)
        | ValueType::ChannelReceiveOutcome(item)
        | ValueType::DocumentDecodeOutcome(item)
        | ValueType::List(item)
        | ValueType::Set(item)
        | ValueType::Tuple(item, _)
        | ValueType::UnorderedSet(item)
        | ValueType::Task(item, _)
        | ValueType::ScopedTask(item, _)
        | ValueType::TaskOutcome(item)
        | ValueType::TaskGroup(item)
        | ValueType::Reference(item)
        | ValueType::MutableReference(item)
        | ValueType::SharedReference(item) => {
            enqueue_value_type_object_dependencies(item.value_type_ref(), queue);
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            enqueue_value_type_object_dependencies(key.value_type_ref(), queue);
            enqueue_value_type_object_dependencies(value.value_type_ref(), queue);
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            for parameter in parameters {
                enqueue_value_type_object_dependencies(parameter.value_type_ref(), queue);
            }
            enqueue_value_type_object_dependencies(result.value_type_ref(), queue);
        }
        _ => {}
    }
}

fn enqueue_function_contract_object_dependencies(
    contract: &FunctionContract,
    queue: &mut Vec<ObjectIdentity>,
) {
    if let Some(return_type) = &contract.return_type {
        enqueue_value_type_object_dependencies(return_type, queue);
    }
    for parameter in &contract.parameters {
        if let Some(value_type) = &parameter.value_type {
            enqueue_value_type_object_dependencies(value_type, queue);
        }
    }
}

pub(super) fn populate_function_type_dependencies(package: &mut SemanticPackage) {
    let objects = package
        .units
        .iter()
        .flat_map(|unit| {
            unit.descriptors
                .iter()
                .map(move |object| (unit.namespace.as_str(), object))
        })
        .fold(
            BTreeMap::<ObjectIdentity, &DescriptorContract>::new(),
            |mut objects, (namespace, object)| {
                let canonical =
                    object.name == object.identity.name && namespace == object.identity.namespace;
                objects
                    .entry(object.identity.base())
                    .and_modify(|existing| {
                        if canonical {
                            *existing = object;
                        }
                    })
                    .or_insert(object);
                objects
            },
        )
        .into_iter()
        .map(|(identity, object)| (identity, object.clone()))
        .collect::<BTreeMap<_, _>>();
    // Namespace propagation gives every sibling the same ordered method list.
    let mut seen_namespaces = BTreeSet::new();
    let methods = package
        .units
        .iter()
        .filter(|unit| seen_namespaces.insert(unit.namespace.as_str()))
        .flat_map(|unit| unit.functions.iter())
        .filter_map(|method| {
            method
                .owner
                .as_ref()
                .map(|owner| ((method.span.file, owner.clone()), method.clone()))
        })
        .fold(
            BTreeMap::<(u32, String), Vec<FunctionContract>>::new(),
            |mut methods, (key, method)| {
                methods.entry(key).or_default().push(method);
                methods
            },
        );
    for unit in &mut package.units {
        let mut queue = Vec::new();
        // The name table points into this same inventory.
        for contract in unit.function_contracts_by_span.values() {
            enqueue_function_contract_object_dependencies(contract, &mut queue);
        }
        unit.descriptors
            .iter()
            .filter(|object| {
                object.name != object.identity.name || object.identity.namespace != unit.namespace
            })
            .for_each(|object| {
                enqueue_object_identity_dependencies(&object.identity, &mut queue);
            });
        let mut visited = BTreeSet::new();
        while let Some(key) = queue.pop() {
            if !visited.insert(key.clone()) {
                continue;
            }
            let Some(object) = objects.get(&key) else {
                continue;
            };
            if let Some(base) = &object.base {
                enqueue_object_identity_dependencies(base, &mut queue);
            }
            for used_trait in &object.traits {
                enqueue_object_identity_dependencies(used_trait, &mut queue);
            }
            for field in &object.fields {
                enqueue_value_type_object_dependencies(&field.value_type, &mut queue);
            }
            let object_methods = methods
                .get(&(object.span.file, object.name.clone()))
                .map_or(&[][..], Vec::as_slice);
            for method in object_methods {
                enqueue_function_contract_object_dependencies(method, &mut queue);
            }
            if !unit.descriptors.iter().any(|candidate| {
                candidate.name == object.name && candidate.identity == object.identity
            }) {
                unit.descriptors.push(object.clone());
            }
            for method in object_methods {
                if !unit
                    .functions
                    .iter()
                    .any(|candidate| candidate.span == method.span && candidate.name == method.name)
                {
                    unit.functions.edit().push(method.clone());
                }
            }
        }
    }
}

impl SemanticPackage {
    #[must_use]
    pub fn symbol(&self, namespace: &str, name: &str) -> Option<&Symbol> {
        self.namespaces.get(namespace)?.symbols.get(name)
    }

    #[must_use]
    pub(crate) fn function_is_referenced(&self, declaration: Span) -> bool {
        self.referenced_functions.contains(&span_key(declaration))
    }

    pub(crate) fn mark_functions_referenced(
        &mut self,
        declarations: impl IntoIterator<Item = Span>,
    ) {
        self.referenced_functions
            .extend(declarations.into_iter().map(span_key));
        super::bindings::synchronize_execution_requirements(self);
    }

    pub(super) fn resolve_name_with_prelude(
        &self,
        namespace: &str,
        name: &str,
        prelude: bool,
    ) -> Option<&Symbol> {
        for path in namespace_chain(namespace) {
            let wildcard = self.unresolved_wildcards.contains(&path);
            if let Some(symbol) = self.symbol(&path, name).filter(|symbol| {
                (!wildcard || symbol.namespace == path)
                    && visible_from(symbol, namespace)
                    && (symbol.kind != SymbolKind::Binding
                        || symbol.constant
                        || symbol.global
                        || symbol.namespace == namespace)
            }) {
                return Some(symbol);
            }
            if wildcard {
                return None;
            }
        }
        self.globals
            .get(name)
            .filter(|symbol| visible_from(symbol, namespace))
            .or_else(|| self.symbol("/core/types", name))
            .or_else(|| prelude.then(|| self.prelude_bindings.get(name)).flatten())
    }

    #[must_use]
    pub fn resolve_name(&self, namespace: &str, name: &str) -> Option<&Symbol> {
        self.resolve_name_with_prelude(namespace, name, self.prelude)
    }

    #[must_use]
    pub fn resolve_name_at<'a>(
        &'a self,
        unit: &'a SemanticUnit,
        offset: usize,
        name: &str,
    ) -> Option<&'a Symbol> {
        let reaching_identity = (unit.source.text().get(offset..offset + name.len()) == Some(name))
            .then(|| {
                unit.flow_binding_ids
                    .get(&(unit.source.id(), offset, offset + name.len()))
                    .copied()
            })
            .flatten();
        let mut scopes = lexical_scope_chain(unit, offset).peekable();
        let inside_lexical_scope = scopes.peek().is_some();
        scopes
            .find_map(|scope| {
                scope
                    .symbols
                    .get(name)?
                    .iter()
                    .rev()
                    .find(|symbol| match reaching_identity {
                        Some(identity) => symbol.declaration_span == Some(identity),
                        None => symbol.binding_span.is_none_or(|span| span.end <= offset),
                    })
            })
            .or_else(|| {
                self.resolve_name_with_prelude(&unit.namespace, name, unit.prelude)
                    .filter(|symbol| !inside_lexical_scope || symbol.available_in_function_body())
            })
    }

    #[must_use]
    pub fn lexical_replaced_binding_span(
        &self,
        unit: &SemanticUnit,
        span: Span,
        name: &str,
    ) -> Option<Span> {
        let current = unit
            .typed_bindings
            .iter()
            .find(|binding| binding.name == name && binding.span == span)?;
        let current_scope = lexical_scope_index_at(unit, current.span.start);
        lexical_scope_chain(unit, span.start).find_map(|scope| {
            let symbols = scope.symbols.get(name)?;
            symbols
                .iter()
                .filter_map(|symbol| symbol.declaration_span)
                .filter(|prior| {
                    prior.start < span.start
                        && lexical_scope_index_at(unit, prior.start) == current_scope
                })
                .max_by_key(|prior| prior.start)
        })
    }

    #[must_use]
    pub fn is_lexical_replacement(&self, unit: &SemanticUnit, span: Span, name: &str) -> bool {
        self.lexical_replaced_binding_span(unit, span, name)
            .is_some()
    }
}

#[cfg(test)]
mod check_batch_tests {
    use super::*;
    use crate::check_batch::source_hits;
    use crate::with_check_batch;

    fn unit(source: &SourceFile, namespace: Option<&str>) -> Result<SemanticUnit, SemanticFailure> {
        parse_unit(
            source,
            source.path().display().to_string(),
            namespace,
            true,
            ParseUnitKind::Authored(SourceRole::Production),
            None,
        )
    }

    #[test]
    fn disk_parse_across_roots_and_overlays() {
        use std::fmt::Write as _;
        use std::fs;
        use std::os::unix::fs::{MetadataExt as _, symlink};

        use crate::shared_cache::{self, Kind};

        if crate::private_cache::run() {
            return;
        }
        let scratch = crate::native_hydration::Scratch::create(&std::env::temp_dir()).unwrap();
        let library = scratch.path().join("library.trn");
        let mut text = String::from("namespace shared\r\n");
        for i in 0..128 {
            write!(
                text,
                "# λ\r\n@[doc; A documented function.]\r\n@[marker;]\r\nfunction read{i} int;\r\n    value = unsafe rust\r\n        42_i64\r\n    return value\r\n"
            ).unwrap();
        }
        fs::write(&library, &text).unwrap();
        let source = |root: &str, id| {
            let root = scratch.path().join(root);
            fs::create_dir(&root).unwrap();
            let link = root.join("library.trn");
            symlink(&library, &link).unwrap();
            SourceFile::new(id, link, text.clone())
        };
        let first = source("first", 3);
        let second = source("second", 41);
        let expected = unit(&second, Some("/shared")).unwrap();
        crate::with_compilation_cache(|| unit(&first, Some("/shared"))).unwrap();
        let canonical = library.canonicalize().unwrap();
        let slot = shared_cache::directory(Kind::Source, canonical.as_os_str().as_encoded_bytes())
            .unwrap()
            .join("syntax.bin");
        // Keep the original inode alive: a miss with atomic replacement is not reuse.
        let original = fs::File::open(&slot).unwrap();
        let _editor = shared_cache::preparation_scope();
        let cached = unit(&second, Some("/shared")).unwrap();
        assert_eq!(cached.source.path(), second.path());
        assert_eq!(cached.tree.lexed, expected.tree.lexed);
        assert_eq!(cached.tree.root, expected.tree.root);
        assert_eq!(
            cached.enclosing_function_spans,
            expected.enclosing_function_spans
        );
        assert_eq!(cached.unsafe_rust_spans, expected.unsafe_rust_spans);
        let edited = SourceFile::new(41, second.path().into(), text.replace("shared", "edited"));
        assert_eq!(unit(&edited, Some("/edited")).unwrap().namespace, "/edited");
        assert_eq!(
            fs::metadata(&slot).unwrap().ino(),
            original.metadata().unwrap().ino()
        );
        fs::write(&library, edited.text()).unwrap();
        let mismatch = unit(&edited, Some("/shared")).unwrap_err();
        assert_eq!(mismatch.diagnostics[0].code, "S2020");
        assert_eq!(mismatch.diagnostics[0].primary.unwrap().file, 41);
        let mut bytes = fs::read(&slot).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(&slot, &bytes).unwrap();
        assert_eq!(unit(&edited, Some("/edited")).unwrap().namespace, "/edited");
        assert_ne!(fs::read(&slot).unwrap(), bytes);
    }

    #[test]
    fn spans_rebind_and_edits_reparse() {
        let text = concat!(
            "namespace shared\n",
            "# This source can have a different file ID in each package.\n",
            "@[doc; A documented function.]\n",
            "@[marker;]\n",
            "function read int;\n",
            "    value = unsafe rust\n",
            "        42_i64\n",
            "    return value\n",
        );
        let first = SourceFile::new(3, "first/shared.trn".into(), text.to_owned());
        let second = SourceFile::new(41, "second/shared.trn".into(), text.to_owned());
        let uncached = unit(&second, Some("/shared")).unwrap();
        assert_eq!(uncached.unsafe_rust_spans.len(), 1);
        with_check_batch(|| {
            unit(&first, Some("/shared")).unwrap();
            let cached = unit(&second, Some("/shared")).unwrap();
            assert_eq!(source_hits(), Some(1));
            assert_eq!(cached.source.path(), second.path());
            assert_eq!(cached.source_path, uncached.source_path);
            assert_eq!(cached.tree.root, uncached.tree.root);
            assert_eq!(cached.tree.lexed, uncached.tree.lexed);
            assert_eq!(
                cached.enclosing_function_spans,
                uncached.enclosing_function_spans
            );
            assert_eq!(cached.unsafe_rust_spans, uncached.unsafe_rust_spans);

            let mismatch = unit(&second, Some("/different")).unwrap_err();
            assert_eq!(mismatch.source.path(), second.path());
            assert_eq!(mismatch.diagnostics[0].code, "S2020");
            assert_eq!(mismatch.diagnostics[0].primary.unwrap().file, second.id());
            assert_eq!(source_hits(), Some(2));

            let edited = SourceFile::new(
                second.id(),
                second.path().to_path_buf(),
                text.replace("namespace shared", "namespace edited"),
            );
            assert_eq!(unit(&edited, Some("/edited")).unwrap().namespace, "/edited");
            assert_eq!(source_hits(), Some(2));
        });
    }

    fn saturate_authored_cache() {
        let fixture = |index| {
            SourceFile::new(
                index,
                "fixture.trn".into(),
                format!("namespace fixture\n# Revision {index}\n"),
            )
        };
        for index in 0..256 {
            unit(&fixture(index), Some("/fixture")).unwrap();
        }
        unit(&fixture(255), Some("/fixture")).unwrap();
        assert_eq!(source_hits(), Some(0));
    }

    #[test]
    fn late_bundled_parse_after_saturation() {
        let analyze_root = |path: &str, text: &str, id| {
            let mut package = Package::implicit(path, text.to_owned());
            package.units[0].source = SourceFile::new(id, path.into(), text.to_owned());
            let projection = dependency_projection(&package, false, None).unwrap();
            analyze_with_projection(&package, projection).unwrap()
        };
        with_check_batch(|| {
            saturate_authored_cache();
            let first = analyze_root(
                "one/main.trn",
                "namespace first\nfrom /core/display import interpolatable\n",
                0,
            );
            assert_eq!(source_hits(), Some(0));
            let second = analyze_root(
                "two/main.trn",
                "namespace second\nfrom /core/display import interpolatable\n",
                18,
            );
            assert_eq!(source_hits(), Some(1));
            let bundled_span = |package: &SemanticPackage| {
                package
                    .units
                    .iter()
                    .find(|unit| unit.namespace == "/core/display")
                    .unwrap()
                    .tree
                    .root
                    .span
            };
            assert_eq!(bundled_span(&first).file, 1);
            assert_eq!(bundled_span(&second).file, 19);
        });
    }

    #[test]
    fn dependency_parse_after_saturation() {
        let parse_library = |root: &str, id| {
            let mut package =
                Package::implicit(format!("{root}/main.trn"), format!("namespace {root}\n"));
            let relative_path = std::path::PathBuf::from("dep/lib.trn");
            package.units.push(crate::SourceUnit {
                source: SourceFile::new(
                    id,
                    package.root.join(&relative_path),
                    "namespace library\n".to_owned(),
                ),
                relative_path,
                expected_namespace: Some("/library".to_owned()),
                prelude: true,
                role: SourceRole::Production,
            });
            package.library_source_ids.insert(id);
            parse_authored_units(&package, None).unwrap().pop().unwrap()
        };
        with_check_batch(|| {
            saturate_authored_cache();
            let first = parse_library("first", 3);
            assert_eq!(source_hits(), Some(0));
            let second = parse_library("second", 19);
            assert_eq!(source_hits(), Some(1));
            assert_eq!(first.tree.root.span.file, 3);
            assert_eq!(second.tree.root.span.file, 19);
        });
    }

    #[test]
    fn authored_text_budget() {
        let large = |id, namespace| {
            SourceFile::new(
                id,
                "fixture.trn".into(),
                format!("namespace {namespace}\n# {}\n", "x".repeat(40 * 1024)),
            )
        };
        let first = large(1, "first");
        let second = large(2, "second");
        with_check_batch(|| {
            unit(&first, Some("/first")).unwrap();
            unit(&second, Some("/second")).unwrap();
            assert_eq!(source_hits(), Some(0));
            unit(&second, Some("/second")).unwrap();
            assert_eq!(source_hits(), Some(0));
            unit(&first, Some("/first")).unwrap();
            assert_eq!(source_hits(), Some(1));
        });
    }

    #[test]
    fn parser_modes_stay_separate() {
        let script = SourceFile::new(
            1,
            "entry.trn".into(),
            "#!/usr/bin/env terrane\nconstant message = >hello\n".to_owned(),
        );
        let projection_only = SourceFile::new(
            2,
            "generated.trn".into(),
            "namespace example\nclass Box\n    static function from Box; value int\n        return instance Box;\n"
                .to_owned(),
        );
        with_check_batch(|| {
            unit(&script, None).unwrap();
            let failure = unit(&script, Some("/entry")).unwrap_err();
            assert_eq!(failure.diagnostics[0].code, "S2002");
            let failure = unit(&projection_only, Some("/example")).unwrap_err();
            assert!(
                failure
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == "S1038")
            );
            assert_eq!(source_hits(), Some(0));
        });
    }

    #[test]
    fn nested_scopes_unwind() {
        let source = SourceFile::new(1, "shared.trn".into(), "namespace shared\n".to_owned());
        let unwind = std::panic::catch_unwind(|| {
            with_check_batch(|| {
                unit(&source, None).unwrap();
                assert_eq!(std::thread::spawn(source_hits).join().unwrap(), None);
                with_check_batch(|| {
                    unit(&source, None).unwrap();
                    assert_eq!(source_hits(), Some(1));
                });
                assert_eq!(source_hits(), Some(1));
                panic!("unwind the batch");
            });
        })
        .expect_err("the test must exercise unwind cleanup");
        assert_eq!(unwind.downcast_ref::<&str>(), Some(&"unwind the batch"));
        assert_eq!(source_hits(), None);
        with_check_batch(|| {
            unit(&source, None).unwrap();
            assert_eq!(source_hits(), Some(0));
        });
        assert_eq!(source_hits(), None);
    }
}
