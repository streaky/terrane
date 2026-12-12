use terrane_ir_interop::public_bindings::ExpressionMacro;

use super::{
    BTreeSet, Id, Item, ItemEnum, ProjectedItem, ProjectedKind, RustDependency, RustdocCrate,
    Visibility, dependency_namespace, extern_rust_path,
};

pub(super) fn macro_reexports(
    dependency: &RustDependency,
    document: &RustdocCrate,
) -> Vec<ProjectedItem> {
    fn visit(
        dependency: &RustDependency,
        document: &RustdocCrate,
        id: Id,
        path: &mut Vec<String>,
        visited: &mut BTreeSet<Id>,
        items: &mut Vec<ProjectedItem>,
    ) {
        if !visited.insert(id) {
            return;
        }
        let Some(Item {
            inner: ItemEnum::Module(module),
            ..
        }) = document.index.get(&id)
        else {
            return;
        };
        for id in &module.items {
            let Some(item) = document
                .index
                .get(id)
                .filter(|item| item.visibility == Visibility::Public)
            else {
                continue;
            };
            match &item.inner {
                ItemEnum::Module(_) => {
                    if let Some(name) = &item.name {
                        path.push(name.clone());
                        visit(dependency, document, *id, path, visited, items);
                        path.pop();
                    }
                }
                ItemEnum::Use(import) => {
                    let Some(macro_) = ExpressionMacro::reexport(document, import) else {
                        continue;
                    };
                    let mut export = path.clone();
                    export.push(import.name.clone());
                    items.push(ProjectedItem {
                        namespace: macro_.namespace(&dependency_namespace(dependency, path)),
                        name: import.name.clone(),
                        rust_path: extern_rust_path(dependency, &export.join("::")),
                        docs: item.docs.clone(),
                        kind: ProjectedKind::Macro(
                            terrane_interface_ir::MacroSignature::expression(),
                        ),
                    });
                }
                _ => {}
            }
        }
    }
    let mut items = Vec::new();
    let root_name = document
        .index
        .get(&document.root)
        .and_then(|item| item.name.clone())
        .unwrap_or_else(|| dependency.package.replace('-', "_"));
    visit(
        dependency,
        document,
        document.root,
        &mut vec![root_name],
        &mut BTreeSet::new(),
        &mut items,
    );
    items
}
