//! Navigation before the ordinary checker could finish binding. Use the same
//! declaration, import and lexical rules on intact source items only. Do not
//! run consumers, fetch dependencies, infer types or change the diagnostic.

use super::{
    BTreeMap, BTreeSet, Namespace, Package, PreparedSource, SemanticPackage, Symbol, SyntaxTree,
    bootstrap_namespaces, bound_package, collect_top_level_globals, collect_unit_item,
    compiler_namespace, declaration_from_syntax, declared_namespace,
    index_enclosing_function_spans, new_unit, recover_lexical_scopes, resolve_imports,
    visible_fallback_symbol,
};
use std::sync::Arc;

pub(crate) fn recover_source_bindings(
    package: &Package,
    projection: Option<&Arc<crate::rust_interop::projection::Projection>>,
    syntax: impl Fn(u32) -> Option<SyntaxTree>,
) -> Option<Box<SemanticPackage>> {
    let (mut namespaces, mut units) = source_units(package, syntax);
    if units.is_empty() {
        return None;
    }
    let mut globals = BTreeMap::new();
    let mut global_conflicts = BTreeSet::new();
    collect_top_level_globals(&units, &mut globals, Some(&mut global_conflicts)).ok()?;
    let mut imports = Vec::new();
    let mut conflicts = BTreeSet::new();
    for unit in &units {
        for node in &unit.tree.root.children {
            if collect_unit_item(unit, node, &mut namespaces, &mut globals, &mut imports).is_err()
                && let Some(declaration) = declaration_from_syntax(unit, node)
                && !declaration.global
            {
                let name = if declaration.unsafe_ {
                    format!("unsafe::{}", declaration.name)
                } else {
                    declaration.name
                };
                conflicts.insert((unit.namespace.clone(), name));
            }
        }
    }
    // Mask both sides of a collision. Deleting the first symbol would instead
    // let a same-spelled ancestor or prelude object take its place.
    // Keep source spans through declaration collection, which uses them to
    // distinguish repeat writes from duplicates.
    for name in global_conflicts {
        if let Some(symbol) = globals.get_mut(&name) {
            symbol.declaration_span = None;
            symbol.binding_span = None;
        }
    }
    for (namespace, name) in conflicts {
        mask(&mut namespaces, &globals, &namespace, &name);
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
            && !import.namespace_wide
        {
            mask(&mut namespaces, &globals, &import.namespace, &import.alias);
        }
    }
    for unit in &mut units {
        recover_lexical_scopes(unit, &namespaces, &globals, &prelude);
    }
    let projection = match projection {
        Some(retained) => Arc::clone(retained),
        None => Arc::new(crate::rust_interop::projection::resolve(&package.root, &[], None).ok()?),
    };
    Some(Box::new(bound_package(
        package,
        projection,
        units,
        namespaces,
        globals,
        prelude,
        Vec::new(),
    )))
}

fn source_units(
    package: &Package,
    syntax: impl Fn(u32) -> Option<SyntaxTree>,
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
    let prelude = BTreeMap::new();
    let Some(mut symbol) = namespaces[namespace]
        .symbols
        .get(name)
        .or_else(|| visible_fallback_symbol(namespace, name, namespaces, globals, &prelude, false))
        .cloned()
    else {
        return;
    };
    symbol.declaration_span = None;
    symbol.binding_span = None;
    namespaces
        .get_mut(namespace)
        .unwrap()
        .symbols
        .insert(name.to_owned(), symbol);
}
