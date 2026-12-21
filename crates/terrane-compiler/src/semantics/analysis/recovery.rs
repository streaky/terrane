//! Navigation before the ordinary checker could finish binding. Use the same
//! declaration, import and lexical rules on intact source items only. Do not
//! run consumers, fetch dependencies, infer types or change the diagnostic.

use super::{
    BTreeMap, BTreeSet, Namespace, Package, PreparedSource, SemanticPackage, Symbol, SyntaxTree,
    bootstrap_namespaces, bound_package, collect_declaration, collect_top_level_globals,
    collect_unit_item, compiler_namespace, declaration_from_syntax, declared_namespace,
    imports_from_syntax, index_enclosing_function_spans, new_unit, recover_lexical_scopes,
    resolve_imports, visible_fallback_symbol,
};
use std::sync::Arc;

/// Pruned syntax cannot contribute uses, but the names it would introduce
/// still prevent lookup from falling through to an outer declaration.
#[derive(Default)]
struct Gaps {
    names: BTreeSet<(String, String)>,
    globals: BTreeSet<String>,
    wildcards: BTreeSet<String>,
}

impl Gaps {
    fn reject(&mut self, unit: &super::SemanticUnit, node: &super::SyntaxNode) {
        if let Some(declaration) = declaration_from_syntax(unit, node) {
            if declaration.global {
                self.globals.insert(declaration.name);
            } else {
                let name = if declaration.unsafe_ {
                    format!("unsafe::{}", declaration.name)
                } else {
                    declaration.name
                };
                self.names.insert((unit.namespace.clone(), name));
            }
        } else if node.kind == super::SyntaxKind::ImportDeclaration
            && let Ok(imports) = imports_from_syntax(unit, node)
        {
            for import in imports {
                self.unresolved(&import);
            }
        } else {
            // Without a name we cannot exclude any inherited spelling.
            self.wildcards.insert(unit.namespace.clone());
        }
    }

    fn unresolved(&mut self, import: &super::Import) {
        if import.namespace_wide {
            self.wildcards.insert(import.namespace.clone());
        } else {
            self.names
                .insert((import.namespace.clone(), import.alias.clone()));
        }
    }
}

pub(crate) fn recover_source_bindings(
    package: &Package,
    projection: Option<&Arc<crate::rust_interop::projection::Projection>>,
    syntax: impl Fn(u32) -> Option<Arc<SyntaxTree>>,
    complete: impl Fn(&super::SyntaxNode) -> bool,
) -> Option<Box<SemanticPackage>> {
    let mut gaps = Gaps::default();
    let (mut namespaces, mut units) = source_units(package, syntax);
    if units.is_empty() {
        return None;
    }
    let mut globals = BTreeMap::new();
    collect_top_level_globals(&units, &mut globals, Some(&mut gaps.globals)).ok()?;
    let mut imports = Vec::new();
    for unit in &mut units {
        let mut rejected = BTreeSet::new();
        for node in &unit.tree.root.children {
            let intact = complete(node);
            let result = if intact {
                collect_unit_item(unit, node, &mut namespaces, &mut globals, &mut imports)
            } else {
                // Keep a declaration's real identity and visibility, but not
                // a navigable span. Even a wildcard import in a different
                // namespace must see that this name shadows an outer one.
                rejected.insert(node.span.start);
                if node.kind != super::SyntaxKind::ImportDeclaration
                    && declaration_from_syntax(unit, node).is_some()
                {
                    collect_declaration(unit, node, &mut namespaces, &mut globals)
                } else {
                    Ok(())
                }
            };
            if !intact || result.is_err() {
                gaps.reject(unit, node);
            }
        }
        if !rejected.is_empty() {
            Arc::make_mut(&mut unit.tree)
                .root
                .children
                .retain(|node| !rejected.contains(&node.span.start));
        }
    }
    // Mask both sides of a collision. Deleting the first symbol would instead
    // let a same-spelled ancestor or prelude object take its place.
    // Keep source spans through declaration collection, which uses them to
    // distinguish repeat writes from duplicates.
    for name in &gaps.globals {
        if let Some(symbol) = globals.get_mut(name) {
            symbol.declaration_span = None;
            symbol.binding_span = None;
        }
    }
    for (namespace, name) in &gaps.names {
        mask(&mut namespaces, &globals, namespace, name);
    }
    let prelude = BTreeMap::new();
    let enabled = BTreeSet::new();
    for import in &imports {
        if resolve_imports(
            std::slice::from_ref(import),
            &mut namespaces,
            &globals,
            &prelude,
            &enabled,
        )
        .is_err()
        {
            gaps.unresolved(import);
        }
    }
    // Imports can themselves supply a previously missing name. Do not let
    // processing order restore a spelling already known to be ambiguous.
    for (namespace, name) in gaps.names {
        mask(&mut namespaces, &globals, &namespace, &name);
    }
    let mut scope_cache = super::NamespaceScopes::default();
    for unit in &mut units {
        recover_lexical_scopes(unit, &namespaces, &globals, &prelude, &mut scope_cache);
    }
    let projection = match projection {
        Some(retained) => Arc::clone(retained),
        None => Arc::new(crate::rust_interop::projection::resolve(&package.root, &[], None).ok()?),
    };
    let mut semantic = bound_package(
        package,
        projection,
        units,
        namespaces,
        globals,
        prelude,
        Vec::new(),
    );
    semantic.unresolved_wildcards = gaps.wildcards;
    Some(Box::new(semantic))
}

fn source_units(
    package: &Package,
    syntax: impl Fn(u32) -> Option<Arc<SyntaxTree>>,
) -> (BTreeMap<String, Namespace>, Vec<super::SemanticUnit>) {
    let mut namespaces = bootstrap_namespaces();
    let mut units = Vec::with_capacity(package.units.len());
    for input in &package.units {
        let source = &input.source;
        let Some(tree) = syntax(source.id()) else {
            continue;
        };
        let implicit = input.expected_namespace.is_none() && source.text().starts_with("#!");
        let Ok(namespace) = declared_namespace(source, &tree, implicit) else {
            continue;
        };
        if compiler_namespace(&namespace)
            || input
                .expected_namespace
                .as_ref()
                .is_some_and(|expected| *expected != namespace)
        {
            continue;
        }
        let prepared = PreparedSource {
            enclosing_function_spans: index_enclosing_function_spans(&tree.root),
            unsafe_rust_spans: Vec::new(),
            namespace,
            tree,
        };
        let unit = new_unit(
            source.clone(),
            input.relative_path_text(),
            prepared,
            input.prelude,
            input.role,
            false,
        );
        namespaces.entry(unit.namespace.clone()).or_default();
        units.push(unit);
    }
    (namespaces, units)
}

fn mask(
    namespaces: &mut BTreeMap<String, Namespace>,
    globals: &BTreeMap<String, Symbol>,
    namespace: &str,
    name: &str,
) {
    if let Some(symbol) = namespaces
        .get_mut(namespace)
        .and_then(|scope| scope.symbols.get_mut(name))
    {
        symbol.declaration_span = None;
        symbol.binding_span = None;
    } else if let Some(mut symbol) = visible_fallback_symbol(
        namespace,
        name,
        namespaces,
        globals,
        &BTreeMap::new(),
        false,
    )
    .cloned()
    {
        symbol.declaration_span = None;
        symbol.binding_span = None;
        namespaces
            .get_mut(namespace)
            .unwrap()
            .symbols
            .insert(name.to_owned(), symbol);
    }
}
