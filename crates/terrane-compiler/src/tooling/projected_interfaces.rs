use super::{ParsedDocument, ProtocolError, Snapshot, ToolingEngine, node_text};
use crate::rust_interop::projection::{NativeInterfaceInventory, NativeInterfaceItem};
use crate::semantics::ValueType;
use crate::syntax::{SyntaxKind, SyntaxNode};
use crate::{Package, SourceFile};
use std::fs;
use terrane_lexer::tokens::TokenKind;

/// The declaration or recorded omission at a dependency import or use.
#[derive(Debug)]
pub enum ProjectedSymbol<'a> {
    Item(&'a NativeInterfaceItem),
    Declined { origin: &'a str, reason: &'a str },
}

const WORKSPACE: &str = ".trn/dependencies";

pub(super) fn current_inputs(package: &Package) -> Option<String> {
    let workspace = package.root.join(WORKSPACE);
    if !workspace.join("Cargo.lock").is_file() {
        return None;
    }
    let local = crate::cache_identity::local_rust_sources(&workspace).ok()?;
    projection_inputs(package, &local)
}

pub(super) fn projection_inputs(package: &Package, local: &str) -> Option<String> {
    let workspace = package.root.join(WORKSPACE);
    let resolved_lock = fs::read(workspace.join("Cargo.lock")).ok()?;
    // Completion does not recreate a missing durable lock. The existing resolved
    // lock still identifies the retained graph until a new lock is supplied.
    match fs::read(
        package
            .root
            .join(crate::native_hydration::DEPENDENCY_LOCK_FILE),
    ) {
        Ok(lock) if lock != resolved_lock => return None,
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return None,
        _ => {}
    }
    let manifest = fs::read(workspace.join("Cargo.toml")).ok()?;
    let mut hash = crate::cache_io::HashWriter::new();
    for input in [
        package.root.as_os_str().as_encoded_bytes(),
        format!("{:?}", package.rust_dependencies).as_bytes(),
        &manifest,
        &resolved_lock,
        local.as_bytes(),
        terrane_rust_analysis::cargo_target_override()
            .as_deref()
            .unwrap_or("")
            .as_bytes(),
    ] {
        hash.part(input);
    }
    // Stream the artifact last. Its embedded digest can outlive edited bindings;
    // only identical bytes can reuse a checked snapshot without revalidation.
    let mut artifact = fs::File::open(workspace.join("projection.json")).ok()?;
    std::io::copy(&mut artifact, &mut hash).ok()?;
    Some(hash.finish_hex())
}

fn inventory(snapshot: &Snapshot) -> Option<&NativeInterfaceInventory> {
    Some(&snapshot.projection.as_ref()?.interface_inventory)
}

fn dependency_namespace<'a>(source: &'a SourceFile, import: &SyntaxNode) -> Option<&'a str> {
    let path = import
        .children
        .first()
        .filter(|node| node.kind == SyntaxKind::NamespacePath)?;
    let path = node_text(source, path);
    path.starts_with("/deps/").then_some(path)
}

fn import_at<'a>(node: &'a SyntaxNode, text: &str, offset: usize) -> Option<&'a SyntaxNode> {
    if node.span.start > offset {
        return None;
    }
    if node.kind == SyntaxKind::ImportDeclaration {
        let at_tail = text
            .get(node.span.end..offset)
            .is_some_and(|tail| tail.bytes().all(|byte| matches!(byte, b' ' | b'\t')));
        return (node.span.start <= offset && (offset <= node.span.end || at_tail)).then_some(node);
    }
    (offset <= node.span.end || node.kind == SyntaxKind::CompilationUnit)
        .then(|| {
            node.children
                .iter()
                .find_map(|child| import_at(child, text, offset))
        })
        .flatten()
}

fn import_names<'a>(source: &'a SourceFile, entry: &SyntaxNode) -> Option<(&'a str, &'a str)> {
    if entry.kind != SyntaxKind::ObjectImport {
        return None;
    }
    let exported = entry
        .children
        .first()
        .filter(|node| node.kind == SyntaxKind::Name)?;
    let local = if let Some(alias) = entry.children.get(1) {
        alias
            .children
            .first()
            .filter(|node| node.kind == SyntaxKind::Name)?
    } else {
        exported
    };
    Some((node_text(source, exported), node_text(source, local)))
}

// Only Ok(None) leaves the spelling available for source recovery. A
// conflicting or non-native import must not silently become a local function.
pub(super) fn import_binding<'a>(
    document: &'a ParsedDocument,
    name: &str,
    offset: usize,
) -> Result<Option<(&'a str, &'a str)>, ()> {
    fn visit<'a>(
        source: &'a SourceFile,
        node: &SyntaxNode,
        name: &str,
        offset: usize,
        found: &mut Option<(Option<&'a str>, &'a str)>,
    ) -> Option<()> {
        if node.kind == SyntaxKind::ImportDeclaration {
            let namespace = dependency_namespace(source, node);
            for (exported, local) in node
                .children
                .iter()
                .filter_map(|entry| import_names(source, entry))
            {
                if local == name {
                    let candidate = (namespace, exported);
                    if found.is_some_and(|selected| selected != candidate || namespace.is_none()) {
                        return None;
                    }
                    *found = Some(candidate);
                }
            }
        } else if node.span.start <= offset && offset <= node.span.end {
            for child in &node.children {
                if child.span.start <= offset
                    || (node.kind == SyntaxKind::CompilationUnit
                        && child.kind == SyntaxKind::ImportDeclaration)
                {
                    visit(source, child, name, offset, found)?;
                }
            }
        }
        Some(())
    }

    let mut found = None;
    visit(
        &document.source,
        &document.tree.root,
        name,
        offset,
        &mut found,
    )
    .ok_or(())?;
    found
        .map(|(namespace, exported)| Ok((namespace.ok_or(())?, exported)))
        .transpose()
}

pub(super) fn callable<'a>(
    snapshot: &'a Snapshot,
    document: &ParsedDocument,
    callee: &SyntaxNode,
) -> Option<&'a NativeInterfaceItem> {
    let inventory = inventory(snapshot)?;
    match callee.kind {
        SyntaxKind::Name => {
            imported_symbol(inventory, document, callee).and_then(|symbol| match symbol {
                ProjectedSymbol::Item(item) => Some(item),
                ProjectedSymbol::Declined { .. } => None,
            })
        }
        SyntaxKind::StaticMemberExpression | SyntaxKind::MemberExpression => {
            let [receiver, member] = callee.children.as_slice() else {
                return None;
            };
            let is_static = callee.kind == SyntaxKind::StaticMemberExpression;
            let owner = member_owner(snapshot, document, inventory, receiver, is_static)?;
            owner.member(node_text(&document.source, member), is_static)
        }
        _ => None,
    }
}

fn member_owner<'a>(
    snapshot: &'a Snapshot,
    document: &ParsedDocument,
    inventory: &'a NativeInterfaceInventory,
    receiver: &SyntaxNode,
    is_static: bool,
) -> Option<&'a NativeInterfaceItem> {
    if is_static || snapshot.semantic.is_none() {
        let designator = if is_static {
            receiver
        } else {
            // A recovered receiver name can have an explicit nominal annotation.
            // Do not infer an owner from initializers or same-named methods.
            if receiver.kind != SyntaxKind::Name {
                return None;
            }
            let binding = super::call_arguments::local_binding(
                &document.tree.root,
                receiver.span.start,
                node_text(&document.source, receiver),
                document.source.text(),
            )?;
            binding
                .children
                .iter()
                .find(|node| node.kind == SyntaxKind::TypeExpression)?
        };
        return match imported_symbol(inventory, document, designator.type_designator_head()?)? {
            ProjectedSymbol::Item(owner) => Some(owner),
            ProjectedSymbol::Declined { .. } => None,
        };
    }
    let unit = snapshot
        .semantic
        .as_ref()?
        .units
        .iter()
        .find(|unit| unit.source.id() == document.source.id())?;
    let value = unit.inferred_value_type(receiver)?;
    let mut value = &value;
    while let ValueType::Reference(inner) | ValueType::MutableReference(inner) = value {
        value = inner.value_type_ref();
    }
    let ValueType::Object(identity) = value else {
        return None;
    };
    inventory.item(Some(&identity.namespace), &identity.name)
}

fn receiver_at(document: &ParsedDocument, offset: usize) -> Option<(&SyntaxNode, bool)> {
    let root = &document.tree.root;
    if let Some((node, _, _)) = super::smallest_node_at(root, offset, 0)
        && let Some(parent) = super::parent_node(root, node)
        && super::is_member_selector(parent, node)
    {
        return Some((
            parent.children.first()?,
            parent.kind == SyntaxKind::StaticMemberExpression,
        ));
    }
    // The recovered tree omits a selector with no name yet. The retained lexer
    // still identifies the exact operator and an adjacent, bare receiver.
    let tokens = &document.tree.lexed.tokens;
    // A synthetic newline, dedents and EOF can all end at the cursor.
    let after = tokens.partition_point(|token| token.span.start < offset);
    let selector = tokens.get(after.checked_sub(1)?)?;
    if selector.span.end != offset {
        return None;
    }
    let is_static = match selector.kind {
        TokenKind::Dot => false,
        TokenKind::DoubleColon => true,
        _ => return None,
    };
    let name = tokens.get(after.checked_sub(2)?)?;
    if name.kind != TokenKind::Identifier || name.span.end != selector.span.start {
        return None;
    }
    let (node, _, _) = super::smallest_node_at(root, name.span.start, 0)?;
    if node.kind != SyntaxKind::Name
        || super::parent_node(root, node)
            .is_some_and(|parent| super::is_member_selector(parent, node))
    {
        return None;
    }
    Some((node, is_static))
}

fn inventory_symbol<'a>(
    inventory: &'a NativeInterfaceInventory,
    namespace: &str,
    exported: &str,
) -> Option<ProjectedSymbol<'a>> {
    if let Some(item) = inventory.item(Some(namespace), exported) {
        return Some(ProjectedSymbol::Item(item));
    }
    let item = inventory.decline(Some(namespace), exported)?;
    Some(ProjectedSymbol::Declined {
        origin: &item.origin,
        reason: &item.reason,
    })
}

fn imported_symbol<'a>(
    inventory: &'a NativeInterfaceInventory,
    document: &ParsedDocument,
    node: &SyntaxNode,
) -> Option<ProjectedSymbol<'a>> {
    if node.kind != SyntaxKind::Name {
        return None;
    }
    let name = node_text(&document.source, node);
    if super::call_arguments::shadowed(
        &document.tree.root,
        node.span.start,
        name,
        document.source.text(),
    ) {
        return None;
    }
    let (namespace, exported) = import_binding(document, name, node.span.start).ok()??;
    inventory_symbol(inventory, namespace, exported)
}

impl ToolingEngine {
    /// The published inventory and dependency namespace under an import cursor.
    ///
    /// # Errors
    /// Returns a protocol error for stale snapshots, unknown sources, or invalid positions.
    pub fn projected_import_at(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Option<(&NativeInterfaceInventory, &str)>, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        validate_position(document, offset)?;
        if document.is_documentation(offset) {
            return Ok(None);
        }
        let Some(import) = import_at(&document.tree.root, document.source.text(), offset) else {
            return Ok(None);
        };
        let Some(path) = import.children.first() else {
            return Ok(None);
        };
        if offset <= path.span.end {
            return Ok(None);
        }
        Ok(inventory(snapshot).zip(dependency_namespace(&document.source, import)))
    }

    /// Published members for the known receiver, without guessing its type.
    ///
    /// # Errors
    /// Returns a protocol error for stale snapshots, unknown sources, or invalid positions.
    pub fn projected_members_at<'a>(
        &'a self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Option<impl Iterator<Item = &'a NativeInterfaceItem> + use<'a>>, ProtocolError>
    {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        validate_position(document, offset)?;
        if document.is_documentation(offset) {
            return Ok(None);
        }
        Ok(inventory(snapshot).and_then(|inventory| {
            let (receiver, is_static) = receiver_at(document, offset)?;
            let owner = member_owner(snapshot, document, inventory, receiver, is_static)?;
            Some(owner.members(is_static))
        }))
    }

    /// The unambiguous dependency declaration or omission at a source position.
    ///
    /// # Errors
    /// Returns a protocol error for stale snapshots, unknown sources, or invalid positions.
    pub fn projected_symbol_at(
        &self,
        snapshot_id: &str,
        uri: &str,
        offset: usize,
    ) -> Result<Option<ProjectedSymbol<'_>>, ProtocolError> {
        let snapshot = self.snapshot(snapshot_id)?;
        let document = snapshot.document(uri)?;
        validate_position(document, offset)?;
        if document.is_documentation(offset) {
            return Ok(None);
        }
        let Some(inventory) = inventory(snapshot) else {
            return Ok(None);
        };
        if let Some(import) = import_at(&document.tree.root, document.source.text(), offset) {
            return Ok(
                dependency_namespace(&document.source, import).and_then(|namespace| {
                    let entry = import
                        .children
                        .iter()
                        .find(|node| node.span.start <= offset && offset <= node.span.end)?;
                    let (exported, _) = import_names(&document.source, entry)?;
                    inventory_symbol(inventory, namespace, exported)
                }),
            );
        }
        let Some((name, _, _)) = super::smallest_node_at(&document.tree.root, offset, 0) else {
            return Ok(None);
        };
        if let Some(parent) = super::parent_node(&document.tree.root, name)
            && super::is_member_selector(parent, name)
        {
            return Ok(callable(snapshot, document, parent).map(ProjectedSymbol::Item));
        }
        Ok(imported_symbol(inventory, document, name))
    }
}

pub(super) fn validate_position(
    document: &ParsedDocument,
    offset: usize,
) -> Result<(), ProtocolError> {
    if document.source.text().is_char_boundary(offset) {
        Ok(())
    } else {
        Err(ProtocolError::new(
            "invalid-position",
            "position must be a UTF-8 byte boundary within the source",
        ))
    }
}
