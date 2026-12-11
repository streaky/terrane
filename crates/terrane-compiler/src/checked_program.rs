//! Executable Terrane, after checking and before selection of a Rust representation.
//! Operation views borrow source operands and the checker’s proofs. Building a second
//! owned tree would duplicate the bodies and invalidate span-keyed semantic evidence.
pub(crate) mod expr;
pub(crate) mod function;
pub(crate) mod stmt;
pub(crate) mod walk;

pub(crate) use expr::CheckedExpr;
pub(crate) use function::CheckedFunction;
pub(crate) use stmt::{CheckedBlock, CheckedStmt};

use crate::{
    ScalarType, Span,
    semantics::{DescriptorContract, SemanticPackage, SemanticUnit, SourceEnumContract, ValueType},
    syntax::{SyntaxKind, SyntaxNode},
};
use std::collections::HashMap;

pub(crate) struct CheckedProgram<'p> {
    pub(crate) package: &'p SemanticPackage,
    pub(crate) requirements: walk::RuntimeRequirements,
}

impl<'p> CheckedProgram<'p> {
    pub(crate) fn new(package: &'p SemanticPackage) -> Self {
        Self {
            package,
            requirements: walk::RuntimeRequirements::for_package(package),
        }
    }

    pub(crate) fn units(&self) -> impl Iterator<Item = CheckedUnit<'p>> {
        self.package.units.iter().map(|semantic| CheckedUnit {
            semantic,
            package: self.package,
        })
    }
}

pub(crate) struct CheckedUnit<'p> {
    pub(crate) semantic: &'p SemanticUnit,
    package: &'p SemanticPackage,
}

pub(crate) enum CheckedItem<'p> {
    NamespaceValue {
        name: &'p str,
        scalar: ScalarType,
        declaration: Span,
        initializers: Vec<&'p SyntaxNode>,
    },
    Function(CheckedFunction<'p>),
    Object(&'p DescriptorContract),
    Enum(&'p SourceEnumContract, Option<&'p DescriptorContract>),
}

impl<'p> CheckedUnit<'p> {
    pub(crate) fn items(&self) -> impl Iterator<Item = (Span, CheckedItem<'p>)> + '_ {
        let unit = self.semantic;
        let roots = &unit.tree.root.children;
        // Namespace assignments form one ordered initializer. Group once rather than
        // rewalking the whole unit and cloning each operand at every assignment.
        let mut values: HashMap<&str, Vec<&SyntaxNode>> = HashMap::new();
        for node in roots {
            if let Some((name, index)) = namespace_name(unit, node)
                && let Some(value) = stmt::binding_initializer(node, index)
            {
                values.entry(name).or_default().push(value);
            }
        }
        roots.iter().filter_map(move |node| {
            let item = match node.kind {
                SyntaxKind::Binding | SyntaxKind::Assignment => {
                    let (name, index) = namespace_name(unit, node)?;
                    let first = *values.get(name)?.first()?;
                    if !node.children.iter().any(|child| child.span == first.span) {
                        return None;
                    }
                    let symbol = self.package.resolve_name_at(
                        unit,
                        node.children[index].span.start,
                        name,
                    )?;
                    let declaration = symbol.declaration_span?;
                    if symbol.global
                        || !roots.iter().any(|root| {
                            root.span == declaration
                                && matches!(root.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
                        })
                    {
                        return None;
                    }
                    let binding = unit.typed_bindings.iter().find(|b| b.span == declaration)?;
                    let ValueType::Scalar(scalar) = binding.value_type else {
                        return None;
                    };
                    CheckedItem::NamespaceValue {
                        name,
                        scalar,
                        declaration,
                        initializers: values.remove(name)?,
                    }
                }
                SyntaxKind::FunctionDeclaration => {
                    CheckedItem::Function(CheckedFunction::new(node, unit))
                }
                SyntaxKind::ClassDeclaration
                | SyntaxKind::TraitDeclaration
                | SyntaxKind::InterfaceDeclaration => CheckedItem::Object(
                    unit.descriptors
                        .iter()
                        .find(|d| d.span == node.span)
                        .expect("checked object has a declaration"),
                ),
                SyntaxKind::EnumDeclaration => {
                    let enumeration = unit.source_enums.iter().find(|e| e.span == node.span)?;
                    let descriptor = unit.descriptors.iter().find(|d| {
                        d.identity.namespace == enumeration.identity.namespace
                            && d.identity.name == enumeration.identity.name
                    });
                    CheckedItem::Enum(enumeration, descriptor)
                }
                // Namespace/import directives, type aliases and other checker-only items
                // have no independent executable item.
                _ => return None,
            };
            Some((node.span, item))
        })
    }
}

fn namespace_name<'p>(unit: &'p SemanticUnit, node: &SyntaxNode) -> Option<(&'p str, usize)> {
    if !matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment)
        || node.children.iter().any(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && &unit.source.text()[child.span.start..child.span.end] == "global"
        })
    {
        return None;
    }
    let (index, name) = if node.kind == SyntaxKind::Assignment {
        (0, node.assignment_target()?)
    } else {
        node.children
            .iter()
            .enumerate()
            .find(|(_, child)| child.kind == SyntaxKind::Name)?
    };
    (name.kind == SyntaxKind::Name)
        .then(|| (&unit.source.text()[name.span.start..name.span.end], index))
}
