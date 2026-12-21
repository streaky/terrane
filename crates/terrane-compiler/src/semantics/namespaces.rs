use super::prelude::*;

const IMPLICIT_SCRIPT_NAMESPACE: &str = "/<implicit-script>";

pub(super) fn declared_namespace(
    source: &SourceFile,
    tree: &SyntaxTree,
    allow_implicit_script_namespace: bool,
) -> Result<String, Diagnostic> {
    let declarations = tree
        .root
        .children
        .iter()
        .filter(|node| node.kind == SyntaxKind::NamespaceDeclaration)
        .collect::<Vec<_>>();
    if declarations.is_empty() && allow_implicit_script_namespace {
        return Ok(IMPLICIT_SCRIPT_NAMESPACE.to_owned());
    }
    if declarations.is_empty() {
        return Err(Diagnostic::error(
            "S2002",
            "each source unit must declare exactly one namespace",
            Span::new(source.id(), 0, source.text().len()),
        ));
    }
    if declarations.len() > 1 {
        return Err(Diagnostic::error(
            "S0005",
            "duplicate namespace declaration",
            declarations[1].span,
        ));
    }
    let components = declarations[0]
        .children
        .iter()
        .filter(|child| child.kind == SyntaxKind::Name)
        .map(|child| {
            let component = node_text(source, child);
            validate_namespace_segment(component, child.span)?;
            Ok(component)
        })
        .collect::<Result<Vec<_>, Diagnostic>>()?;
    normalize_declared_path(&components).ok_or_else(|| {
        Diagnostic::error(
            "S2003",
            "namespace declaration requires an unanchored path",
            declarations[0].span,
        )
    })
}

pub(super) fn validate_namespace_segment(component: &str, span: Span) -> Result<(), Diagnostic> {
    fn valid(component: &str) -> bool {
        let mut bytes = component.bytes();
        let Some(first) = bytes.next() else {
            return false;
        };
        if !first.is_ascii_lowercase() {
            return false;
        }
        let mut previous_hyphen = false;
        for byte in bytes {
            if byte == b'-' {
                if previous_hyphen {
                    return false;
                }
                previous_hyphen = true;
            } else if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
                previous_hyphen = false;
            } else {
                return false;
            }
        }
        !previous_hyphen
    }

    if !valid(component) {
        let lowercase = component.to_ascii_lowercase();
        let mut diagnostic = Diagnostic::error(
            "S2018",
            format!(
                "invalid namespace segment `{component}`; segments must match `[a-z]([a-z0-9]|-[a-z0-9])*`"
            ),
            span,
        );
        if lowercase != component && valid(&lowercase) {
            diagnostic = diagnostic.with_help(format!("use `{lowercase}`"));
        }
        return Err(diagnostic);
    }
    if is_reserved_namespace_segment(component) {
        return Err(Diagnostic::error(
            "S2019",
            format!("namespace segment `{component}` is reserved"),
            span,
        )
        .with_help(format!(
            "choose a different name, such as `{component}-app`"
        )));
    }
    Ok(())
}

pub(super) fn is_reserved_namespace_segment(component: &str) -> bool {
    matches!(component, "con" | "prn" | "aux" | "nul")
        || component
            .strip_prefix("com")
            .or_else(|| component.strip_prefix("lpt"))
            .is_some_and(|suffix| suffix.len() == 1 && matches!(suffix.as_bytes()[0], b'1'..=b'9'))
}

pub(super) fn collect_top_level_globals(
    units: &[SemanticUnit],
    globals: &mut BTreeMap<String, Symbol>,
    mut conflicts: Option<&mut BTreeSet<String>>,
) -> Result<(), SemanticFailure> {
    let mut namespaces = BTreeMap::new();
    for unit in units {
        for node in &unit.tree.root.children {
            if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
                && let Some(declaration) = declaration_from_syntax(unit, node)
                && declaration.global
                && let Err(error) = collect_declaration(unit, node, &mut namespaces, globals)
            {
                let Some(conflicts) = &mut conflicts else {
                    return Err(error);
                };
                conflicts.insert(declaration.name);
            }
        }
    }
    Ok(())
}

pub(super) fn validate_global_writes(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    for unit in &package.units {
        fn visit(
            package: &SemanticPackage,
            unit: &SemanticUnit,
            node: &SyntaxNode,
        ) -> Result<(), SemanticFailure> {
            if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
                && let Some(declaration) = declaration_from_syntax(unit, node)
                && declaration.global
                && let Some(symbol) = package.globals.get(&declaration.name)
                && let Some(span) = symbol.declaration_span
                && let Some(declaration_unit) = package
                    .units
                    .iter()
                    .find(|candidate| candidate.source.id() == span.file)
                && let Some(expected) = declaration_unit
                    .typed_bindings
                    .iter()
                    .find(|binding| {
                        binding.name == declaration.name
                            && span.start <= binding.span.start
                            && binding.span.end <= span.end
                    })
                    .map(|binding| &binding.value_type)
                && let Some(value) = node.children.last().filter(|child| {
                    !matches!(
                        child.kind,
                        SyntaxKind::Visibility
                            | SyntaxKind::DeclarationQualifier
                            | SyntaxKind::TypeExpression
                    )
                })
                && let Some(actual) = infer_value_type(unit, value, &unit.typed_bindings)?
            {
                if matches!(
                    expected,
                    ValueType::Function(..) | ValueType::AsyncFunction(..)
                ) {
                    return Err(failure(
                        &unit.source,
                        "T0012",
                        "function-valued program-global storage is not supported; use a named function or a local callable",
                        node.span,
                    ));
                }
                if let Some(annotation) = node
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::TypeExpression)
                {
                    let aliases = visible_descriptor_aliases(
                        &unit.descriptor_aliases,
                        unit.source.id(),
                        annotation.span.start,
                    );
                    super::types::validate_scalar_union_declaration(unit, annotation, &aliases)?;
                    let declared = declared_value_type(unit, annotation, &aliases)?;
                    if &declared != expected {
                        return Err(failure(
                            &unit.source,
                            "T0002",
                            format!(
                                "global update `{}` declares `{declared}`, but its canonical type is `{expected}`",
                                declaration.name
                            ),
                            annotation.span,
                        ));
                    }
                }
                validate_value_destination(
                    unit,
                    &declaration.name,
                    expected,
                    &actual,
                    value,
                    "T0002",
                )?;
            }
            for child in &node.children {
                visit(package, unit, child)?;
            }
            Ok(())
        }

        for node in &unit.tree.root.children {
            visit(package, unit, node)?;
        }
    }
    Ok(())
}

pub(super) fn collect_unit(
    unit: &SemanticUnit,
    namespaces: &mut BTreeMap<String, Namespace>,
    globals: &mut BTreeMap<String, Symbol>,
    imports: &mut Vec<Import>,
) -> Result<(), SemanticFailure> {
    for node in &unit.tree.root.children {
        collect_unit_item(unit, node, namespaces, globals, imports)?;
    }
    Ok(())
}

pub(super) fn collect_unit_item(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    namespaces: &mut BTreeMap<String, Namespace>,
    globals: &mut BTreeMap<String, Symbol>,
    imports: &mut Vec<Import>,
) -> Result<(), SemanticFailure> {
    match node.kind {
        SyntaxKind::Binding
        | SyntaxKind::Assignment
        | SyntaxKind::FunctionDeclaration
        | SyntaxKind::ClassDeclaration
        | SyntaxKind::InterfaceDeclaration
        | SyntaxKind::TraitDeclaration
        | SyntaxKind::EnumDeclaration => {
            collect_declaration(unit, node, namespaces, globals)?;
        }
        SyntaxKind::ImportDeclaration => imports.extend(imports_from_syntax(unit, node)?),
        _ => {}
    }
    collect_nested_declarations(unit, node, namespaces, globals)
}

pub(super) fn collect_nested_declarations(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    namespaces: &mut BTreeMap<String, Namespace>,
    globals: &mut BTreeMap<String, Symbol>,
) -> Result<(), SemanticFailure> {
    for child in &node.children {
        if matches!(
            child.kind,
            SyntaxKind::Binding | SyntaxKind::Assignment | SyntaxKind::FunctionDeclaration
        ) && declaration_from_syntax(unit, child).is_some_and(|declaration| declaration.global)
        {
            collect_declaration(unit, child, namespaces, globals)?;
        }
        collect_nested_declarations(unit, child, namespaces, globals)?;
    }
    Ok(())
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "declaration spelling retains independent source qualifiers"
)]
#[derive(Clone, Debug)]
pub(super) struct Declaration {
    pub(super) name: String,
    pub(super) visibility: Visibility,
    pub(super) explicit_visibility: bool,
    pub(super) global: bool,
    pub(super) constant: bool,
    pub(super) kind: SymbolKind,
    pub(super) unsafe_: bool,
}

pub(super) fn declaration_from_syntax(
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Option<Declaration> {
    let name_node = if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment) {
        node.assignment_target()
            .filter(|child| child.kind == SyntaxKind::Name)
    } else {
        node.children
            .iter()
            .find(|child| child.kind == SyntaxKind::Name)
    }?;
    let name = node_text(&unit.source, name_node).to_owned();
    let visibility_node = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Visibility);
    let visibility = visibility_node
        .map(|child| node_text(&unit.source, child))
        .map_or(Visibility::Public, |visibility| match visibility {
            "private" => Visibility::Private,
            "protected" => Visibility::Protected,
            _ => Visibility::Public,
        });
    let qualifier = |expected| {
        node.children.iter().any(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && node_text(&unit.source, child) == expected
        })
    };
    let kind = match node.kind {
        SyntaxKind::FunctionDeclaration => SymbolKind::Function,
        SyntaxKind::ClassDeclaration => SymbolKind::Class,
        SyntaxKind::InterfaceDeclaration => SymbolKind::Interface,
        SyntaxKind::TraitDeclaration => SymbolKind::Trait,
        SyntaxKind::EnumDeclaration => SymbolKind::Enum,
        _ => SymbolKind::Binding,
    };
    Some(Declaration {
        name,
        visibility,
        explicit_visibility: visibility_node.is_some(),
        global: qualifier("global"),
        constant: qualifier("constant"),
        unsafe_: qualifier("unsafe"),
        kind,
    })
}

fn validate_global_declaration(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    declaration: &Declaration,
    globals: &BTreeMap<String, Symbol>,
    top_level: bool,
) -> Result<(), SemanticFailure> {
    if declaration.global
        && top_level
        && let Some(existing) = globals.get(&declaration.name)
        && existing.declaration_span != Some(node.span)
    {
        let first = existing
            .declaration_span
            .expect("global declarations retain their source span");
        return Err(failure(
            &unit.source,
            "S2005",
            format!(
                "duplicate program-global declaration `{}`; first declared in {} at source {} offset {}",
                existing.name, existing.namespace, first.file, first.start
            ),
            node.span,
        ));
    }
    Ok(())
}

pub(super) fn collect_declaration(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    namespaces: &mut BTreeMap<String, Namespace>,
    globals: &mut BTreeMap<String, Symbol>,
) -> Result<(), SemanticFailure> {
    let declaration = declaration_from_syntax(unit, node).ok_or_else(|| {
        failure(
            &unit.source,
            "S2004",
            "declaration has no resolvable name",
            node.span,
        )
    })?;
    let top_level = unit
        .tree
        .root
        .children
        .iter()
        .any(|child| child.span == node.span);
    validate_global_declaration(unit, node, &declaration, globals, top_level)?;
    if !top_level && declaration.global && globals.contains_key(&declaration.name) {
        return Ok(());
    }
    if (node.kind == SyntaxKind::Assignment || (node.kind == SyntaxKind::Binding && !top_level))
        && globals.contains_key(&declaration.name)
    {
        return Ok(());
    }
    if declaration.kind == SymbolKind::Binding
        && !declaration.constant
        && !declaration.global
        && declaration.explicit_visibility
        && declaration.visibility == Visibility::Public
    {
        return Err(failure(
            &unit.source,
            "S2025",
            format!("namespace variable `{}` cannot be public", declaration.name),
            node.span,
        ));
    }
    let symbol_key = if declaration.unsafe_
        && matches!(
            declaration.kind,
            SymbolKind::Function | SymbolKind::Interface
        ) {
        format!("unsafe::{}", declaration.name)
    } else {
        declaration.name.clone()
    };
    let identity = if declaration.global {
        format!("global::{}", declaration.name)
    } else {
        format!("{}::{}", unit.namespace, declaration.name)
    };
    let symbol = Symbol {
        identity,
        lowering_identity: None,
        name: declaration.name.clone(),
        namespace: unit.namespace.clone(),
        visibility: declaration.visibility,
        global: declaration.global,
        constant: declaration.constant,
        kind: declaration.kind,
        declaration_span: Some(node.span),
        binding_span: Some(node.span),
    };
    if declaration.global {
        globals.insert(declaration.name, symbol);
        return Ok(());
    }
    let table = &mut namespaces
        .get_mut(&unit.namespace)
        .expect("every source-unit namespace is assembled before declarations")
        .symbols;
    if node.kind == SyntaxKind::Assignment
        && table.get(&symbol_key).is_some_and(|existing| {
            existing
                .declaration_span
                .is_some_and(|span| span.file == node.span.file)
        })
    {
        return Ok(());
    }
    if table.contains_key(&symbol_key) {
        let test_identity = unit.role != crate::SourceRole::Production
            && unit.role != crate::SourceRole::Bundled
            && declaration.kind == SymbolKind::Function
            && declaration.name.starts_with("test-");
        return Err(failure(
            &unit.source,
            if test_identity { "S2052" } else { "S2005" },
            if test_identity {
                format!(
                    "duplicate test identity `{}::{}`",
                    unit.namespace, declaration.name
                )
            } else {
                format!("duplicate declaration `{}`", declaration.name)
            },
            node.span,
        ));
    }
    table.insert(symbol_key, symbol);
    Ok(())
}

pub(crate) fn namespace_capabilities(namespace: &str) -> &'static [&'static str] {
    match namespace {
        "/core/streams" | "/core/process" | "/core/testing/process" | "/core/process/child" => {
            &["process"]
        }
        "/core/filesystem" => &["filesystem"],
        "/core/build/consumer" => &["process"],
        "/core/build/consumer/cache" => &["filesystem", "process"],
        "/core/random" | "/core/random/uuid" => &["entropy"],
        "/core/networking" => &["networking"],
        "/core/logging" => &["logging"],
        "/core/logging/async" => &["logging", "threads"],
        "/core/networking/tls" => &["networking", "tls"],
        "/core/concurrency" => &["threads"],
        "/core/time" => &["clocks"],
        "/core/process-signals" => &["process-signals"],
        _ => &[],
    }
}

pub(super) fn imports_from_syntax(
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Result<Vec<Import>, SemanticFailure> {
    let path = node
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::NamespacePath)
        .ok_or_else(|| failure(&unit.source, "S2006", "malformed import", node.span))?;
    let anchored = path.children.first().is_some_and(|child| {
        child.kind == SyntaxKind::NamespaceAnchor && node_text(&unit.source, child) == "/"
    });
    let components = path
        .children
        .iter()
        .map(|child| node_text(&unit.source, child))
        .collect::<Vec<_>>();
    let target = resolve_path(&unit.namespace, anchored, &components).ok_or_else(|| {
        failure(
            &unit.source,
            "S2007",
            "namespace path escapes above root",
            path.span,
        )
    })?;
    let imports = node
        .children
        .iter()
        .filter(|child| child.kind == SyntaxKind::ObjectImport);
    let mut result = Vec::new();
    for import_node in imports {
        let imported_node = import_node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Name)
            .ok_or_else(|| {
                failure(
                    &unit.source,
                    "S2008",
                    "import has no name",
                    import_node.span,
                )
            })?;
        let imported = node_text(&unit.source, imported_node);
        let alias_node = import_node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::ImportAlias)
            .and_then(|alias| {
                alias
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::Name)
            });
        let alias = alias_node.map_or(imported, |alias| node_text(&unit.source, alias));
        if let Some(alias_node) = alias_node
            && alias == imported
        {
            return Err(SemanticFailure {
                source: unit.source.clone(),
                diagnostics: vec![
                    Diagnostic::error(
                        "S2063",
                        "an explicit import alias must differ from the imported name",
                        alias_node.span,
                    )
                    .with_help(format!(
                        "remove `as {alias}` to import `{imported}` directly"
                    )),
                ],
            });
        }
        result.push(Import {
            source: unit.source.clone(),
            bundled: unit.bundled,
            namespace: unit.namespace.clone(),
            target: target.clone(),
            namespace_wide: false,
            object: imported.to_owned(),
            alias: alias.to_owned(),
            span: import_node.span,
        });
    }
    if result.is_empty() {
        if target == "/deps" || target.starts_with("/deps/") {
            return Err(failure(
                &unit.source,
                "S2033",
                "namespace-wide dependency imports are not implemented; import dependency objects explicitly",
                node.span,
            ));
        }
        result.push(Import {
            source: unit.source.clone(),
            bundled: unit.bundled,
            namespace: unit.namespace.clone(),
            target,
            namespace_wide: true,
            object: String::new(),
            alias: String::new(),
            span: node.span,
        });
    }
    Ok(result)
}
pub(super) fn imports_in_tree(unit: &SemanticUnit) -> Result<Vec<Import>, SemanticFailure> {
    fn collect(
        unit: &SemanticUnit,
        node: &SyntaxNode,
        imports: &mut Vec<Import>,
    ) -> Result<(), SemanticFailure> {
        if node.kind == SyntaxKind::ImportDeclaration {
            imports.extend(imports_from_syntax(unit, node)?);
        }
        for child in &node.children {
            collect(unit, child, imports)?;
        }
        Ok(())
    }

    let mut imports = Vec::new();
    collect(unit, &unit.tree.root, &mut imports)?;
    Ok(imports)
}
pub(super) fn imported_objects(
    import: &Import,
    namespaces: &BTreeMap<String, Namespace>,
) -> Result<Vec<(String, Symbol)>, SemanticFailure> {
    if !import.namespace_wide {
        let namespace = namespaces.get(&import.target);
        let mut imported = Vec::new();
        if let Some(namespace) = namespace {
            for (unsafe_, key) in [
                (false, import.object.clone()),
                (true, format!("unsafe::{}", import.object)),
            ] {
                let Some(symbol) = namespace.symbols.get(&key) else {
                    continue;
                };
                if !visible_from(symbol, &import.namespace) {
                    return Err(failure(
                        &import.source,
                        "S2010",
                        format!("name `{}` is inaccessible", import.object),
                        import.span,
                    ));
                }
                if !symbol.available_in_function_body() {
                    return Err(namespace_variable_import_failure(
                        &import.source,
                        &import.object,
                        import.span,
                    ));
                }
                imported.push((
                    if unsafe_ {
                        format!("unsafe::{}", import.alias)
                    } else {
                        import.alias.clone()
                    },
                    symbol.clone(),
                ));
            }
        }
        if imported.is_empty() {
            return Err(failure(
                &import.source,
                "S2009",
                format!("unresolved name `{}` in `{}`", import.object, import.target),
                import.span,
            ));
        }
        return Ok(imported);
    }
    let namespace = namespaces.get(&import.target).ok_or_else(|| {
        failure(
            &import.source,
            "S2009",
            format!("unknown namespace `{}`", import.target),
            import.span,
        )
    })?;
    if let Some(symbol) = namespace.symbols.values().find(|symbol| {
        symbol.visibility == Visibility::Public && !symbol.available_in_function_body()
    }) {
        return Err(namespace_variable_import_failure(
            &import.source,
            &symbol.name,
            import.span,
        ));
    }
    Ok(namespace
        .symbols
        .iter()
        .filter(|(_, symbol)| {
            symbol.visibility == Visibility::Public && symbol.available_in_function_body()
        })
        .map(|(name, symbol)| (name.clone(), symbol.clone()))
        .collect())
}

pub(super) fn import_collision_failure(import: &Import, name: &str) -> SemanticFailure {
    failure(
        &import.source,
        "S2011",
        format!("object import collides on `{name}`; use an `as` alias"),
        import.span,
    )
}

pub(super) fn import_overwrite_warning(
    name: &str,
    existing: &Symbol,
    replacement: &Symbol,
    span: Span,
) -> Diagnostic {
    Diagnostic::warning(
        "W4004",
        format!(
            "namespace-wide import overwrites `{name}` from `{}` with `{}`",
            existing.identity, replacement.identity
        ),
        span,
    )
    .with_help("use selective `from ... import ... as ...` imports to retain both objects")
}

pub(super) fn import_declaration_precedence_warning(
    import: &Import,
    name: &str,
    declaration: &Symbol,
    rejected: &Symbol,
) -> Diagnostic {
    Diagnostic::warning(
        "W4004",
        format!(
            "namespace-wide import leaves declared `{name}` from `{}` in place instead of `{}`",
            declaration.identity, rejected.identity
        ),
        import.span,
    )
    .with_help("use a selective `from ... import ... as ...` import to bind the imported object")
}

pub(super) fn visible_fallback_symbol<'a>(
    namespace: &str,
    name: &str,
    namespaces: &'a BTreeMap<String, Namespace>,
    globals: &'a BTreeMap<String, Symbol>,
    prelude_bindings: &'a BTreeMap<String, Symbol>,
    prelude: bool,
) -> Option<&'a Symbol> {
    namespace_chain(namespace)
        .skip(1)
        .find_map(|path| {
            namespaces.get(&path)?.symbols.get(name).filter(|symbol| {
                visible_from(symbol, namespace)
                    && (symbol.kind != SymbolKind::Binding
                        || symbol.constant
                        || symbol.global
                        || symbol.namespace == namespace)
            })
        })
        .or_else(|| {
            globals
                .get(name)
                .filter(|symbol| visible_from(symbol, namespace))
        })
        .or_else(|| namespaces.get("/core/types")?.symbols.get(name))
        .or_else(|| prelude.then(|| prelude_bindings.get(name)).flatten())
}

/// Materialize only advertised native public aliases before authored import lookup.
/// Generated signature imports and ordinary Terrane imports are not public exports.
pub(super) fn materialize_projected_public_aliases(
    imports: &[Import],
    namespaces: &mut BTreeMap<String, Namespace>,
    projection: &crate::rust_interop::projection::Projection,
) -> Result<(), SemanticFailure> {
    let aliases = imports
        .iter()
        .filter(|import| import.bundled && !import.namespace_wide)
        .filter(|import| {
            let Some(public) = projection.item(&import.namespace, &import.alias) else {
                return false;
            };
            let Some(target) = projection.item(&import.target, &import.object) else {
                return false;
            };
            projection.canonical_native_type(&public.rust_path)
                == projection.canonical_native_type(&target.rust_path)
        })
        .collect::<Vec<_>>();
    loop {
        let mut changed = false;
        for import in &aliases {
            if !namespaces.get(&import.target).is_some_and(|namespace| {
                namespace.symbols.contains_key(&import.object)
                    || namespace
                        .symbols
                        .contains_key(&format!("unsafe::{}", import.object))
            }) {
                continue;
            }
            for (name, mut symbol) in imported_objects(import, namespaces)? {
                let destination = namespaces
                    .get_mut(&import.namespace)
                    .expect("projected alias namespace is assembled");
                if destination.symbols.contains_key(&name) {
                    continue;
                }
                symbol.binding_span = Some(import.span);
                destination.symbols.insert(name, symbol);
                changed = true;
            }
        }
        if !changed {
            return Ok(());
        }
    }
}

pub(super) fn resolve_imports(
    imports: &[Import],
    namespaces: &mut BTreeMap<String, Namespace>,
    globals: &BTreeMap<String, Symbol>,
    prelude_bindings: &BTreeMap<String, Symbol>,
    prelude_namespaces: &BTreeSet<String>,
) -> Result<Vec<Diagnostic>, SemanticFailure> {
    let mut warnings = Vec::new();
    for import in imports {
        let exports = imported_objects(import, namespaces)?;
        for (name, mut export) in exports {
            let existing = namespaces
                .get(&import.namespace)
                .and_then(|destination| destination.symbols.get(&name))
                .cloned();
            if let Some(existing) = existing {
                if existing.identity == export.identity {
                    continue;
                }
                if !import.namespace_wide {
                    return Err(import_collision_failure(import, &name));
                }
                if existing.namespace == import.namespace {
                    warnings.push(import_declaration_precedence_warning(
                        import, &name, &existing, &export,
                    ));
                    continue;
                }
                warnings.push(import_overwrite_warning(
                    &name,
                    &existing,
                    &export,
                    existing.binding_span.unwrap_or(import.span),
                ));
            } else if import.namespace_wide
                && let Some(existing) = visible_fallback_symbol(
                    &import.namespace,
                    &name,
                    namespaces,
                    globals,
                    prelude_bindings,
                    prelude_namespaces.contains(&import.namespace),
                )
                && existing.identity != export.identity
            {
                warnings.push(import_overwrite_warning(
                    &name,
                    existing,
                    &export,
                    import.span,
                ));
            }
            export.binding_span = Some(import.span);
            namespaces
                .get_mut(&import.namespace)
                .expect("every import destination is a preassembled source-unit namespace")
                .symbols
                .insert(name, export);
        }
    }
    Ok(warnings)
}

pub(super) fn resolved_object_span(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> Option<Span> {
    package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .find(|object| object.identity == *identity)
        .map(|object| object.span)
}

pub(super) fn is_implicit_object_receiver(unit: &SemanticUnit, offset: usize, name: &str) -> bool {
    let Some(function_span) = unit
        .enclosing_function_spans
        .get(&offset)
        .copied()
        .flatten()
    else {
        return false;
    };
    if object_name_containing(unit, function_span).is_none() {
        return false;
    }
    if name == "self" {
        return true;
    }
    if name != "this" {
        return false;
    }
    find_node_by_span(&unit.tree.root, function_span).is_some_and(|function| {
        !function.children.iter().any(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && node_text(&unit.source, child) == "static"
        })
    })
}

pub(crate) fn class_designator_identity(
    unit: &SemanticUnit,
    designator: &SyntaxNode,
) -> Option<ObjectIdentity> {
    if matches!(
        designator.kind,
        SyntaxKind::GroupExpression | SyntaxKind::TypeExpression
    ) {
        return class_designator_identity(unit, designator.children.first()?);
    }
    if designator.kind == SyntaxKind::AppliedType {
        let aliases = visible_descriptor_aliases(
            &unit.descriptor_aliases,
            designator.span.file,
            designator.span.start,
        );
        let ValueType::Object(identity) = declared_value_type(unit, designator, &aliases).ok()?
        else {
            return None;
        };
        return Some(identity);
    }
    if designator.kind != SyntaxKind::Name {
        return None;
    }
    let name = node_text(&unit.source, designator);
    if name != "self"
        && unit.typed_bindings.iter().rev().any(|binding| {
            binding.name == name && binding.is_visible_at(unit.source.id(), designator.span.start)
        })
    {
        return None;
    }
    if name == "self" {
        let owner = object_name_containing(unit, designator.span)?;
        return unit
            .descriptors
            .iter()
            .find(|object| object.name == owner && object.kind == ObjectKind::Class)
            .map(|object| object.identity.clone());
    }
    unit.descriptors
        .iter()
        .find(|object| {
            object.name == name && matches!(object.kind, ObjectKind::Class | ObjectKind::Enum)
        })
        .map(|object| object.identity.clone())
        .or_else(|| {
            let aliases = visible_descriptor_aliases(
                &unit.descriptor_aliases,
                designator.span.file,
                designator.span.start,
            );
            match declared_value_type(unit, designator, &aliases).ok()? {
                ValueType::Object(identity) => Some(identity),
                _ => None,
            }
        })
}

pub(super) fn method_contract<'a>(
    package: &'a SemanticPackage,
    object_identity: &ObjectIdentity,
    method_name: &str,
    is_static: bool,
) -> Option<&'a FunctionContract> {
    method_contract_with_safety(package, object_identity, method_name, is_static, false)
}

pub(crate) fn method_contract_with_safety<'a>(
    package: &'a SemanticPackage,
    object_identity: &ObjectIdentity,
    method_name: &str,
    is_static: bool,
    is_unsafe: bool,
) -> Option<&'a FunctionContract> {
    let object = package.find_nominal_descriptor(object_identity, |object| {
        object.identity == *object_identity
            || !object_identity.type_arguments.is_empty()
            || (object_identity.native_projection.is_some()
                && package
                    .projection
                    .native_method_slot(
                        &object_identity.namespace,
                        &object_identity.name,
                        object_identity.native_projection.as_deref(),
                        method_name,
                        is_static,
                        is_unsafe,
                    )
                    .is_some())
    })?;
    package
        .units
        .iter()
        .find(|candidate| candidate.source.id() == object.span.file)
        .and_then(|candidate| {
            object_method_contract_with_safety(
                candidate,
                &object.identity,
                method_name,
                is_static,
                is_unsafe,
            )
        })
}

fn callee_is_unsafe(callee: &SyntaxNode) -> bool {
    crate::syntax::call_is_unsafe(callee)
}

pub(super) fn construction_contract<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    callee: &SyntaxNode,
) -> Option<&'a FunctionContract> {
    let class = callee
        .children
        .first()
        .filter(|_| callee.kind == SyntaxKind::ConstructionExpression)?;
    let identity = class_designator_identity(unit, class)?;
    method_contract(package, &identity, "construct", false)
}

pub(super) fn function_contract_for_call<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    callee: &SyntaxNode,
) -> Option<&'a FunctionContract> {
    function_contract_for_call_with_safety(package, unit, callee, callee_is_unsafe(callee))
}

pub(super) fn instance_call_identity(
    unit: &SemanticUnit,
    receiver: &SyntaxNode,
) -> Option<ObjectIdentity> {
    // Native callable applications are prepared before every receiver has
    // an expression-cache entry; use the shared current binding inference.
    let receiver_type = unit.inferred_value_type(receiver).or_else(|| {
        infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
            .ok()
            .flatten()
    })?;
    let receiver_type = match receiver_type {
        ValueType::Reference(item)
        | ValueType::MutableReference(item)
        | ValueType::SharedReference(item) => item.value_type(),
        ty => ty,
    };
    match receiver_type {
        ValueType::Object(identity) => Some(identity),
        ValueType::InvocationScopedNative { mut family, .. } => {
            family.native_projection = None;
            Some(family)
        }
        ValueType::TypeParameter(parameter) => {
            super::generics::type_parameter_bound_at(unit, receiver.span.start, &parameter).cloned()
        }
        _ => None,
    }
}

/// A callable local takes the call slot. A non-callable local can share a
/// spelling with a function: `print; wrapped` and `wrapped; x` differ.
pub(super) fn named_function<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    name: &SyntaxNode,
    is_unsafe: bool,
) -> Option<&'a Symbol> {
    let text = node_text(&unit.source, name);
    let lookup = if is_unsafe {
        std::borrow::Cow::Owned(format!("unsafe::{text}"))
    } else {
        std::borrow::Cow::Borrowed(text)
    };
    let symbol = package.resolve_name_at(unit, name.span.start, &lookup)?;
    match symbol.kind {
        SymbolKind::Function => Some(symbol),
        SymbolKind::Binding
            if symbol
                .declaration_span
                .and_then(|span| unit.binding_by_span(span))
                .is_some_and(|binding| !binding.is_callable()) =>
        {
            super::analysis::lexical_function(unit, &lookup, name.span.start)
                .or_else(|| {
                    package.resolve_name_with_prelude(&unit.namespace, &lookup, unit.prelude)
                })
                .filter(|symbol| symbol.kind == SymbolKind::Function)
        }
        _ => None,
    }
}

pub(super) fn function_contract_for_call_with_safety<'a>(
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    callee: &SyntaxNode,
    is_unsafe: bool,
) -> Option<&'a FunctionContract> {
    if matches!(
        callee.kind,
        SyntaxKind::GroupExpression | SyntaxKind::TypeExpression | SyntaxKind::AppliedType
    ) {
        return function_contract_for_call_with_safety(
            package,
            unit,
            callee.children.first()?,
            is_unsafe,
        );
    }
    if matches!(
        callee.kind,
        SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression
    ) {
        let [receiver, member] = callee.children.as_slice() else {
            return None;
        };
        let object_identity = if callee.kind == SyntaxKind::StaticMemberExpression {
            class_designator_identity(unit, receiver)?
        } else {
            instance_call_identity(unit, receiver)?
        };
        return method_contract_with_safety(
            package,
            &object_identity,
            node_text(&unit.source, member),
            callee.kind == SyntaxKind::StaticMemberExpression,
            is_unsafe,
        );
    }
    if callee.kind == SyntaxKind::ConstructionExpression {
        return construction_contract(package, unit, callee);
    }
    if callee.kind != SyntaxKind::Name {
        return None;
    }
    if is_unsafe {
        let name = format!("unsafe::{}", node_text(&unit.source, callee));
        super::analysis::resolved_function_contract(unit, &name, callee.span.start)
    } else {
        super::analysis::resolved_function_contract(
            unit,
            node_text(&unit.source, callee),
            callee.span.start,
        )
    }
}
