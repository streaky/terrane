//! Header-only application matching: retain each actual type argument through
//! aliases, declared fields, and factory returns without forwarding outer owners.
use super::super::prelude::*;
use super::{ProjectedOwner, SourceResults, find_preceding_binding};

#[derive(Clone)]
struct HeaderType {
    name: String,
    owner: Option<ProjectedOwner>,
    arguments: Vec<HeaderType>,
}

fn projected_field_header(
    projection: &crate::rust_interop::projection::Projection,
    ty: &crate::rust_interop::projection::ProjectedType,
    substitutions: &BTreeMap<String, HeaderType>,
) -> HeaderType {
    use crate::rust_interop::projection::ProjectedType;
    match ty {
        ProjectedType::Generic(name) if substitutions.contains_key(name) => {
            substitutions[name].clone()
        }
        ProjectedType::Foreign {
            name, arguments, ..
        } => HeaderType {
            name: name.clone(),
            owner: projection.owner_for_projected_type(ty),
            arguments: arguments
                .iter()
                .map(|argument| projected_field_header(projection, argument, substitutions))
                .collect(),
        },
        ProjectedType::Reference { inner, .. }
        | ProjectedType::InvocationScoped { owned: inner, .. } => {
            projected_field_header(projection, inner, substitutions)
        }
        _ => HeaderType {
            name: ty.terrane_name(),
            owner: None,
            arguments: Vec::new(),
        },
    }
}

impl SourceResults<'_> {
    fn header_type(
        &self,
        source: &SourceFile,
        node: &SyntaxNode,
        parameters: &BTreeMap<String, HeaderType>,
        imported: &BTreeMap<String, ProjectedOwner>,
    ) -> Option<HeaderType> {
        if node.kind == SyntaxKind::Name {
            let name = node_text(source, node);
            return parameters.get(name).cloned().or_else(|| {
                Some(HeaderType {
                    name: name.to_owned(),
                    owner: self.owner_for_name(source, name, imported, self.projection),
                    arguments: Vec::new(),
                })
            });
        }
        if node.kind == SyntaxKind::AppliedType {
            let mut head =
                self.header_type(source, node.children.first()?, parameters, imported)?;
            head.arguments = node
                .children
                .iter()
                .skip(1)
                .map(|argument| self.header_type(source, argument, parameters, imported))
                .collect::<Option<_>>()?;
            return Some(head);
        }
        if node.children.len() == 1 {
            return self.header_type(source, &node.children[0], parameters, imported);
        }
        None
    }

    pub(super) fn index_result_owner(
        &self,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        imported: &BTreeMap<String, ProjectedOwner>,
    ) -> Option<ProjectedOwner> {
        if node.kind != SyntaxKind::IndexExpression {
            return None;
        }
        self.expression_header(unit, node, imported, &mut BTreeSet::new())?
            .owner
    }

    fn expression_header(
        &self,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        imported: &BTreeMap<String, ProjectedOwner>,
        visited: &mut BTreeSet<Span>,
    ) -> Option<HeaderType> {
        let mut node = node;
        while matches!(
            node.kind,
            SyntaxKind::Argument | SyntaxKind::GroupExpression | SyntaxKind::UnaryExpression
        ) {
            node = node.children.last()?;
        }
        if !visited.insert(node.span) {
            return None;
        }
        let result = self.expression_header_inner(unit, node, imported, visited);
        visited.remove(&node.span);
        result
    }
    pub(super) fn index_result_owner_for_source(
        &self,
        source: &SourceFile,
        node: &SyntaxNode,
        imported: &BTreeMap<String, ProjectedOwner>,
    ) -> Option<ProjectedOwner> {
        let unit = &self.units[*self.unit_indices.get(&source.id())?];
        self.index_result_owner(unit, node, imported)
    }

    pub(super) fn member_result_owner_for_source(
        &self,
        source: &SourceFile,
        node: &SyntaxNode,
        imported: &BTreeMap<String, ProjectedOwner>,
    ) -> Option<ProjectedOwner> {
        let unit = &self.units[*self.unit_indices.get(&source.id())?];
        self.expression_header(unit, node, imported, &mut BTreeSet::new())?
            .owner
    }

    pub(super) fn iteration_owners(
        &self,
        source: &SourceFile,
        collection: &SyntaxNode,
        imported: &BTreeMap<String, ProjectedOwner>,
    ) -> Vec<Option<ProjectedOwner>> {
        let Some(unit) = self
            .unit_indices
            .get(&source.id())
            .map(|index| &self.units[*index])
        else {
            return Vec::new();
        };
        let Some(header) = self.expression_header(unit, collection, imported, &mut BTreeSet::new())
        else {
            return Vec::new();
        };
        match header.name.as_str() {
            "list" | "tuple" | "set" | "unordered-set" | "map" | "unordered-map" => header
                .arguments
                .into_iter()
                .map(|item| item.owner)
                .collect(),
            _ => Vec::new(),
        }
    }
    fn loop_binding_header(
        &self,
        unit: &SemanticUnit,
        name_node: &SyntaxNode,
        name: &str,
        imported: &BTreeMap<String, ProjectedOwner>,
        visited: &mut BTreeSet<Span>,
    ) -> Option<HeaderType> {
        fn find_loop<'a>(
            source: &SourceFile,
            node: &'a SyntaxNode,
            name: &str,
            position: usize,
            result: &mut Option<&'a SyntaxNode>,
        ) {
            if node.kind == SyntaxKind::ForStatement
                && let [target, _collection, body] = node.children.as_slice()
                && body.span.start <= position
                && position <= body.span.end
                && target.children.iter().any(|binder| {
                    binder.kind == SyntaxKind::Name
                        && &source.text()[binder.span.start..binder.span.end] == name
                })
            {
                *result = Some(node);
            }
            for child in &node.children {
                find_loop(source, child, name, position, result);
            }
        }
        let mut selected = None;
        find_loop(
            &unit.source,
            &unit.tree.root,
            name,
            name_node.span.start,
            &mut selected,
        );
        let statement = selected?;
        let [target, collection, _] = statement.children.as_slice() else {
            return None;
        };
        let index = target.children.iter().position(|binder| {
            binder.kind == SyntaxKind::Name
                && &unit.source.text()[binder.span.start..binder.span.end] == name
        })?;
        let collection = self.expression_header(unit, collection, imported, visited)?;
        match collection.name.as_str() {
            "list" | "tuple" | "set" | "unordered-set" | "map" | "unordered-map" => {
                collection.arguments.into_iter().nth(index)
            }
            _ => None,
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "header-only inference keeps binding, field and callable substitutions in one syntax dispatch"
    )]
    fn expression_header_inner(
        &self,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        imported: &BTreeMap<String, ProjectedOwner>,
        visited: &mut BTreeSet<Span>,
    ) -> Option<HeaderType> {
        if matches!(
            node.kind,
            SyntaxKind::Argument | SyntaxKind::GroupExpression | SyntaxKind::UnaryExpression
        ) {
            return self.expression_header(unit, node.children.last()?, imported, visited);
        }
        if node.kind == SyntaxKind::Name {
            let name = node_text(&unit.source, node);
            if name == "this" {
                let owner = self.implicit_receiver_owner(&unit.source, node)?;
                return Some(HeaderType {
                    name: owner.1.clone(),
                    owner: Some(owner),
                    arguments: Vec::new(),
                });
            }
            if let Some(header) = self.loop_binding_header(unit, node, name, imported, visited) {
                return Some(header);
            }
            let mut declaration = None;
            find_preceding_binding(
                &unit.source,
                &unit.tree.root,
                name,
                node.span.start,
                &mut declaration,
            );
            let declaration = declaration?;
            if let Some(ty) = declaration
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::TypeExpression)
            {
                return self.header_type(&unit.source, ty, &BTreeMap::new(), imported);
            }
            return self.expression_header(unit, declaration.children.last()?, imported, visited);
        }
        if node.kind == SyntaxKind::IndexExpression {
            let [receiver, _] = node.children.as_slice() else {
                return None;
            };
            let collection = self.expression_header(unit, receiver, imported, visited)?;
            let element = match collection.name.as_str() {
                "list" | "tuple" => 0,
                "map" | "unordered-map" => 1,
                _ => return None,
            };
            return collection.arguments.into_iter().nth(element);
        }
        if node.kind == SyntaxKind::MemberExpression {
            let [receiver, member] = node.children.as_slice() else {
                return None;
            };
            let receiver = self.expression_header(unit, receiver, imported, visited)?;
            let owner = receiver.owner.as_ref()?;
            if let Some(record) = self.projection.native_record(&owner.0, &owner.1)
                && let Some(field) = record.field(node_text(&unit.source, member))
                    .filter(|field| {
                        record.storage == crate::rust_interop::projection::native_nominals::RecordStorage::Native
                            || !field.conversion.has_borrowed_leaves()
                    })
            {
                let substitutions = self
                    .projection
                    .item(&owner.0, &owner.1)
                    .and_then(|item| match &item.kind {
                        crate::rust_interop::projection::ProjectedKind::ForeignType {
                            generic_parameters,
                            ..
                        } => Some(
                            generic_parameters
                                .iter()
                                .zip(receiver.arguments.iter())
                                .map(|(parameter, argument)| {
                                    (parameter.name.clone(), argument.clone())
                                })
                                .collect::<BTreeMap<_, _>>(),
                        ),
                        _ => None,
                    })
                    .unwrap_or_default();
                return Some(projected_field_header(
                    self.projection,
                    &field.ty,
                    &substitutions,
                ));
            }
            for declaring_unit in self.units.iter().filter(|unit| unit.namespace == owner.0) {
                let Some(class) = declaring_unit.tree.root.children.iter().find(|class| {
                    matches!(
                        class.kind,
                        SyntaxKind::ClassDeclaration | SyntaxKind::TraitDeclaration
                    ) && declaration_name(class, &declaring_unit.source).as_deref()
                        == Some(owner.1.as_str())
                }) else {
                    continue;
                };
                let parameters = class
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::TypeParameterList)
                    .into_iter()
                    .flat_map(|list| &list.children)
                    .filter_map(|parameter| {
                        parameter
                            .children
                            .iter()
                            .find(|child| child.kind == SyntaxKind::Name)
                    })
                    .map(|name| node_text(&declaring_unit.source, name).to_owned())
                    .zip(receiver.arguments.iter().cloned())
                    .collect();
                let field = class
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::Block)?
                    .children
                    .iter()
                    .find(|field| {
                        field.kind == SyntaxKind::Binding
                            && declaration_name(field, &declaring_unit.source).as_deref()
                                == Some(node_text(&unit.source, member))
                    })?;
                let ty = field
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::TypeExpression)?;
                return self.header_type(&declaring_unit.source, ty, &parameters, imported);
            }
            return None;
        }
        if node.kind == SyntaxKind::CallExpression {
            let [callee, arguments] = node.children.as_slice() else {
                return None;
            };
            if callee.kind == SyntaxKind::ConstructionExpression {
                return self.header_type(
                    &unit.source,
                    callee.children.first()?,
                    &BTreeMap::new(),
                    imported,
                );
            }
            let mut base = callee;
            while matches!(
                base.kind,
                SyntaxKind::GroupExpression | SyntaxKind::TypeExpression | SyntaxKind::AppliedType
            ) {
                base = base.children.first()?;
            }
            if base.kind == SyntaxKind::Name
                && let Some(import) = self.imports(&unit.source).iter().find(|import| {
                    import.alias == node_text(&unit.source, base)
                        && import.target == "/core/collections"
                        && matches!(import.object.as_str(), "list" | "tuple")
                })
            {
                let element = arguments
                    .children
                    .first()
                    .and_then(|argument| self.expression_header(unit, argument, imported, visited));
                return Some(HeaderType {
                    name: import.object.clone(),
                    owner: None,
                    arguments: element.into_iter().collect(),
                });
            }
            let callable = if base.kind == SyntaxKind::Name {
                let name = node_text(&unit.source, base);
                let import = self
                    .imports(&unit.source)
                    .iter()
                    .find(|import| import.alias == name);
                let (namespace, name) = import.map_or((unit.namespace.as_str(), name), |import| {
                    (import.target.as_str(), import.object.as_str())
                });
                self.callable(namespace, None, name, node.span)?
            } else if matches!(
                base.kind,
                SyntaxKind::StaticMemberExpression | SyntaxKind::MemberExpression
            ) {
                let [receiver, member] = base.children.as_slice() else {
                    return None;
                };
                let owner = if base.kind == SyntaxKind::StaticMemberExpression {
                    self.owner_for_name(
                        &unit.source,
                        node_text(&unit.source, receiver),
                        imported,
                        self.projection,
                    )?
                } else {
                    self.expression_header(unit, receiver, imported, visited)?
                        .owner?
                };
                if let Some(result_owner) = self
                    .projection
                    .projected_member_scoped_family_owner(
                        &owner.0,
                        &owner.1,
                        node_text(&unit.source, member),
                    )
                    .or_else(|| {
                        self.projection.projected_member_result_owner(
                            &owner.0,
                            &owner.1,
                            node_text(&unit.source, member),
                        )
                    })
                {
                    return Some(HeaderType {
                        name: result_owner.1.clone(),
                        owner: Some(result_owner),
                        arguments: Vec::new(),
                    });
                }
                let Some(callable) = self.callable(
                    &owner.0,
                    Some(&owner.1),
                    node_text(&unit.source, member),
                    node.span,
                ) else {
                    let function = crate::rust_interop::projection::bound_operation(
                        self.projection.bind_native_method(
                            &owner.0,
                            &owner.1,
                            None,
                            node_text(&unit.source, member),
                            base.kind == SyntaxKind::StaticMemberExpression,
                            false,
                        ),
                    )?;
                    let crate::rust_interop::projection::ProjectedType::Foreign { name, .. } =
                        &function.result
                    else {
                        return None;
                    };
                    let result_owner =
                        self.projection.projected_owner_for_import(&owner.0, name)?;
                    return Some(HeaderType {
                        name: result_owner.1.clone(),
                        owner: Some(result_owner),
                        arguments: Vec::new(),
                    });
                };
                callable
            } else {
                return None;
            };
            let mut substitutions = BTreeMap::new();
            if let SyntaxKind::MemberExpression = base.kind
                && let [receiver, _] = base.children.as_slice()
                && let Some(receiver) = self.expression_header(unit, receiver, imported, visited)
                && let Some(receiver_owner) = receiver.owner.as_ref()
                && let Some(owner_class) = callable.unit.tree.root.children.iter().find(|class| {
                    matches!(
                        class.kind,
                        SyntaxKind::ClassDeclaration | SyntaxKind::TraitDeclaration
                    ) && declaration_name(class, &callable.unit.source).as_deref()
                        == Some(receiver_owner.1.as_str())
                        && callable.unit.namespace == receiver_owner.0
                })
                && let Some(parameters) = owner_class
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::TypeParameterList)
            {
                for (parameter, argument) in
                    parameters.children.iter().zip(receiver.arguments.iter())
                {
                    if let Some(name) = parameter
                        .children
                        .iter()
                        .find(|child| child.kind == SyntaxKind::Name)
                    {
                        substitutions.insert(
                            node_text(&callable.unit.source, name).to_owned(),
                            argument.clone(),
                        );
                    }
                }
            }
            let generic_names = callable
                .node
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::TypeParameterList)
                .into_iter()
                .flat_map(|parameters| &parameters.children)
                .filter_map(|parameter| {
                    parameter
                        .children
                        .iter()
                        .find(|child| child.kind == SyntaxKind::Name)
                })
                .map(|name| node_text(&callable.unit.source, name).to_owned())
                .collect::<BTreeSet<_>>();
            if let Some(parameters) = callable
                .node
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::ParameterList)
            {
                for (index, parameter) in parameters.children.iter().enumerate() {
                    let Some(name) = parameter
                        .children
                        .iter()
                        .find(|child| child.kind == SyntaxKind::Name)
                    else {
                        continue;
                    };
                    let Some(formal) = parameter
                        .children
                        .iter()
                        .find(|child| child.kind == SyntaxKind::TypeExpression)
                    else {
                        continue;
                    };
                    let Some(argument) = super::super::ownership::argument_for_parameter_name(
                        unit,
                        arguments,
                        node_text(&callable.unit.source, name),
                        index,
                    ) else {
                        continue;
                    };
                    if let Some(actual) = self.expression_header(unit, argument, imported, visited)
                    {
                        bind_header(
                            &callable.unit.source,
                            formal,
                            &actual,
                            &generic_names,
                            &mut substitutions,
                        );
                    }
                }
            }
            let result = callable
                .node
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::TypeExpression)?;
            return self.header_type(&callable.unit.source, result, &substitutions, imported);
        }
        if node.kind == SyntaxKind::ConstructionExpression {
            return self.header_type(
                &unit.source,
                node.children.first()?,
                &BTreeMap::new(),
                imported,
            );
        }
        None
    }
    pub(super) fn substituted_call_owner(
        &self,
        source: &SourceFile,
        call: &SyntaxNode,
        imported: &BTreeMap<String, ProjectedOwner>,
    ) -> Option<ProjectedOwner> {
        let unit = &self.units[*self.unit_indices.get(&source.id())?];
        self.expression_header(unit, call, imported, &mut BTreeSet::new())?
            .owner
    }

    pub(super) fn substituted_application_owner(
        &self,
        caller: &SemanticUnit,
        argument: &SyntaxNode,
        formal_source: &SourceFile,
        formal: &SyntaxNode,
        generic: &str,
        imported: &BTreeMap<String, ProjectedOwner>,
    ) -> Option<ProjectedOwner> {
        let actual = self.expression_header(caller, argument, imported, &mut BTreeSet::new())?;
        let expected = self.header_type(
            formal_source,
            formal.children.first()?,
            &BTreeMap::new(),
            imported,
        )?;
        if actual.owner != expected.owner
            || (actual.owner.is_none() && actual.name != expected.name)
        {
            return None;
        }
        let mut substitutions = BTreeMap::new();
        bind_header(
            formal_source,
            formal,
            &actual,
            &BTreeSet::from([generic.to_owned()]),
            &mut substitutions,
        );
        substitutions.remove(generic)?.owner
    }
}

fn bind_header(
    source: &SourceFile,
    formal: &SyntaxNode,
    actual: &HeaderType,
    generics: &BTreeSet<String>,
    substitutions: &mut BTreeMap<String, HeaderType>,
) {
    if formal.kind == SyntaxKind::Name && generics.contains(node_text(source, formal)) {
        substitutions.insert(node_text(source, formal).to_owned(), actual.clone());
    } else if formal.kind == SyntaxKind::AppliedType {
        for (formal, actual) in formal.children.iter().skip(1).zip(&actual.arguments) {
            bind_header(source, formal, actual, generics, substitutions);
        }
    } else if formal.children.len() == 1 {
        bind_header(source, &formal.children[0], actual, generics, substitutions);
    }
}
