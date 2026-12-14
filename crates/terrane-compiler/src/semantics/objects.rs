use super::prelude::*;
use crate::rust_interop::projection::{ChainRole, instantiate_projected_container};

mod class_dispatch;
mod native_associated;
mod native_factories;
mod native_scoped_await;
pub(super) use class_dispatch::{
    ClassDispatch, ClassUpcasts, OverrideEffectEdges, TraitSlot, TraitSlotEffects,
    override_effect_edges, record_class_upcast, trait_slot,
};

impl FunctionContract {
    pub(crate) fn substitute_source_signature(
        &mut self,
        substitutions: &BTreeMap<String, ValueType>,
    ) {
        if substitutions.is_empty() {
            return;
        }
        for value_type in self
            .parameters
            .iter_mut()
            .filter_map(|parameter| parameter.value_type.as_mut())
            .chain(self.return_type.iter_mut())
            .chain(self.thrown_types.iter_mut())
        {
            *value_type = substitute_value_type(value_type, substitutions);
        }
    }

    pub(crate) fn effective_static_result(&self, receiver: &ObjectIdentity) -> Option<ValueType> {
        (self.static_class_result == StaticClassResult::Effective)
            .then(|| ValueType::Object(receiver.clone()))
    }
}

pub(crate) fn self_construction_designator<'a>(
    unit: &SemanticUnit,
    value: &'a SyntaxNode,
) -> Option<&'a SyntaxNode> {
    let value = super::types::ungrouped_expression(value);
    let value = if value.kind == SyntaxKind::InitializationExpression {
        value.children.first()?.children.last()?
    } else {
        value
    };
    let callee = value.children.first()?;
    if value.kind != SyntaxKind::CallExpression || callee.kind != SyntaxKind::ConstructionExpression
    {
        return None;
    }
    let designator = callee.children.first()?;
    let head = designator.type_designator_head()?;
    (head.kind == SyntaxKind::Name && node_text(&unit.source, head) == "self").then_some(designator)
}

pub(super) fn class_factory_result(
    unit: &SemanticUnit,
    function: &SyntaxNode,
) -> StaticClassResult {
    fn visit(unit: &SemanticUnit, node: &SyntaxNode, has_self: &mut bool, has_other: &mut bool) {
        match node.kind {
            SyntaxKind::ReturnStatement => {
                let constructs_self = node
                    .children
                    .first()
                    .is_some_and(|value| self_construction_designator(unit, value).is_some());
                if constructs_self {
                    *has_self = true;
                } else {
                    *has_other = true;
                }
            }
            SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction => {}
            _ => {
                for child in &node.children {
                    visit(unit, child, has_self, has_other);
                    if *has_self && *has_other {
                        break;
                    }
                }
            }
        }
    }

    let mut has_self = false;
    let mut has_other = false;
    if let Some(body) = function
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Block)
    {
        visit(unit, body, &mut has_self, &mut has_other);
    }
    match (has_self, has_other) {
        (true, true) => StaticClassResult::Mixed,
        (true, false) => StaticClassResult::Effective,
        (false, _) => StaticClassResult::Declared,
    }
}

/// Inherited bodies keep their lexical destination types. Conversions from
/// effective `self` into these destinations are not visible in lexical checking.
fn static_factory_carriers(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    method: &FunctionContract,
    body: &SyntaxNode,
) -> BTreeSet<ObjectIdentity> {
    fn visit(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        method: &FunctionContract,
        node: &SyntaxNode,
        direct_result: bool,
        carriers: &mut BTreeSet<ObjectIdentity>,
    ) {
        if node.kind == SyntaxKind::FunctionDeclaration {
            return;
        }
        if node.kind == SyntaxKind::StaticMemberExpression
            && let [receiver, member] = node.children.as_slice()
            && receiver.type_designator_head().is_some_and(|head| {
                head.kind == SyntaxKind::Name && node_text(&unit.source, head) == "self"
            })
            && let Some(owner) = &method.owner_identity
            && let Some(factory) = super::namespaces::method_contract_with_safety(
                package,
                owner,
                node_text(&unit.source, member),
                true,
                crate::syntax::call_is_unsafe(node),
            )
            && let Some(ValueType::Object(result)) = &factory.return_type
            && factory.owner_identity.as_ref() == Some(result)
        {
            let carrier = if factory.static_class_result == StaticClassResult::Effective {
                owner
            } else {
                result
            };
            carriers.insert(carrier.clone());
        }
        if matches!(
            node.kind,
            SyntaxKind::CallExpression | SyntaxKind::InitializationExpression
        ) && self_construction_designator(unit, node).is_some()
        {
            if !direct_result && let Some(owner) = &method.owner_identity {
                carriers.insert(owner.clone());
            }
            if node.kind == SyntaxKind::InitializationExpression
                && let [binding, block, _] = node.children.as_slice()
            {
                if let Some(construction) = binding.children.last() {
                    visit(package, unit, method, construction, true, carriers);
                }
                visit(package, unit, method, block, false, carriers);
                return;
            }
        }
        for child in &node.children {
            let direct_result = match node.kind {
                SyntaxKind::ReturnStatement => {
                    method.static_class_result == StaticClassResult::Effective
                }
                SyntaxKind::GroupExpression => direct_result,
                _ => false,
            };
            visit(package, unit, method, child, direct_result, carriers);
        }
    }

    let mut carriers = BTreeSet::new();
    visit(package, unit, method, body, false, &mut carriers);
    carriers
}

pub(crate) fn effective_object_methods<'a>(
    unit: &'a SemanticUnit,
    object: &DescriptorContract,
) -> Vec<&'a FunctionContract> {
    fn collect<'a>(
        unit: &'a SemanticUnit,
        object: &DescriptorContract,
        visited: &mut BTreeSet<ObjectIdentity>,
        methods: &mut Vec<&'a FunctionContract>,
        positions: &mut BTreeMap<(&'a str, bool, bool), usize>,
    ) {
        // Selection is last-wins, so revisit a shared ancestor in each trait's
        // own resolution when necessary, but never follow a cycle.
        if !visited.insert(object.identity.clone()) {
            return;
        }
        for parent in object.base.iter().chain(&object.traits) {
            if let Some(parent) = unit
                .descriptors
                .iter()
                .find(|object| object.identity == *parent)
            {
                collect(unit, parent, visited, methods, positions);
            }
        }
        for method in unit
            .functions
            .iter()
            .filter(|method| method.owner_identity.as_ref() == Some(&object.identity))
        {
            let key = (method.name.as_str(), method.is_static, method.is_unsafe);
            let index = *positions.entry(key).or_insert(methods.len());
            if index == methods.len() {
                methods.push(method);
            } else {
                methods[index] = method;
            }
        }
        visited.remove(&object.identity);
    }
    let mut methods = Vec::new();
    collect(
        unit,
        object,
        &mut BTreeSet::new(),
        &mut methods,
        &mut BTreeMap::new(),
    );
    methods
}

#[derive(Clone, Copy)]
pub(crate) struct EffectiveObjectField<'a> {
    pub(crate) unit: &'a SemanticUnit,
    pub(crate) owner: &'a DescriptorContract,
    pub(crate) field: &'a ObjectField,
}

impl std::ops::Deref for EffectiveObjectField<'_> {
    type Target = ObjectField;

    fn deref(&self) -> &Self::Target {
        self.field
    }
}

fn descriptor_declaration<'a>(
    package: &'a SemanticPackage,
    identity: &ObjectIdentity,
) -> Option<(&'a SemanticUnit, &'a DescriptorContract)> {
    package.units.iter().find_map(|unit| {
        unit.descriptors
            .iter()
            .find(|candidate| {
                candidate.identity == *identity && candidate.span.file == unit.source.id()
            })
            .map(|object| (unit, object))
    })
}

pub(crate) fn effective_object_fields<'a>(
    package: &'a SemanticPackage,
    object: &'a DescriptorContract,
) -> Vec<EffectiveObjectField<'a>> {
    fn collect<'a>(
        package: &'a SemanticPackage,
        unit: &'a SemanticUnit,
        object: &'a DescriptorContract,
        fields: &mut Vec<EffectiveObjectField<'a>>,
    ) {
        if let Some((base_unit, base)) = object
            .base
            .as_ref()
            .and_then(|identity| descriptor_declaration(package, identity))
        {
            collect(package, base_unit, base, fields);
        }
        for reused in &object.traits {
            if let Some((trait_unit, reused)) = descriptor_declaration(package, reused) {
                collect(package, trait_unit, reused, fields);
            }
        }
        for field in &object.fields {
            let effective = EffectiveObjectField {
                unit,
                owner: object,
                field,
            };
            if let Some(index) = fields.iter().position(|existing| {
                existing.field.name == field.name && existing.field.is_static == field.is_static
            }) {
                fields[index] = effective;
            } else {
                fields.push(effective);
            }
        }
    }

    let unit = package
        .units
        .iter()
        .find(|unit| unit.source.id() == object.span.file)
        .expect("object declaration source must belong to the semantic package");
    let mut fields = Vec::new();
    collect(package, unit, object, &mut fields);
    fields
}
pub(crate) fn effective_object_interfaces(
    package: &SemanticPackage,
    object: &DescriptorContract,
) -> Vec<ObjectIdentity> {
    fn collect(
        package: &SemanticPackage,
        object: &DescriptorContract,
        identity: &ObjectIdentity,
        interfaces: &mut Vec<ObjectIdentity>,
        visited: &mut BTreeSet<ObjectIdentity>,
    ) {
        if !visited.insert(identity.clone()) {
            return;
        }
        let substitutions = object
            .generic_parameters
            .iter()
            .zip(&identity.type_arguments)
            .map(|(parameter, argument)| (parameter.name.clone(), argument.clone()))
            .collect();
        for (relation, is_interface) in object
            .base
            .iter()
            .map(|base| (base, false))
            .chain(object.interfaces.iter().map(|interface| (interface, true)))
        {
            let ValueType::Object(applied) =
                substitute_value_type(&ValueType::Object(relation.clone()), &substitutions)
            else {
                unreachable!("nominal substitution retains nominal identity")
            };
            if is_interface && !interfaces.contains(&applied) {
                interfaces.push(applied.clone());
            }
            if let Some(parent) = package
                .units
                .iter()
                .flat_map(|unit| &unit.descriptors)
                .find(|candidate| candidate.identity.base() == applied.base())
            {
                collect(package, parent, &applied, interfaces, visited);
            }
        }
    }
    let mut interfaces = Vec::new();
    collect(
        package,
        object,
        &object.identity,
        &mut interfaces,
        &mut BTreeSet::new(),
    );
    interfaces
}

fn validate_inheritance_cycles(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    fn visit(
        identity: &ObjectIdentity,
        edges: &BTreeMap<ObjectIdentity, Vec<(ObjectIdentity, Span)>>,
        active: &mut BTreeSet<ObjectIdentity>,
        complete: &mut BTreeSet<ObjectIdentity>,
    ) -> Option<Span> {
        let key = identity.base();
        if active.contains(&key) {
            return None;
        }
        if !complete.insert(key.clone()) {
            return None;
        }
        active.insert(key.clone());
        for (target, span) in edges.get(&key).into_iter().flatten() {
            if active.contains(target) {
                return Some(*span);
            }
            if let Some(span) = visit(target, edges, active, complete) {
                return Some(span);
            }
        }
        active.remove(&key);
        None
    }

    let mut edges = BTreeMap::<ObjectIdentity, Vec<(ObjectIdentity, Span)>>::new();
    for unit in &package.units {
        for descriptor in &unit.descriptors {
            let relations = descriptor.base.iter().chain(&descriptor.interfaces);
            edges
                .entry(descriptor.identity.base())
                .or_default()
                .extend(relations.map(|relation| (relation.base(), descriptor.span)));
        }
    }
    let mut complete = BTreeSet::new();
    for identity in edges.keys() {
        if let Some(span) = visit(identity, &edges, &mut BTreeSet::new(), &mut complete) {
            let source = package
                .units
                .iter()
                .find(|unit| unit.source.id() == span.file)
                .expect("inheritance declaration belongs to a semantic unit");
            return Err(failure(
                &source.source,
                "T0054",
                "cyclic class or interface inheritance is not supported",
                span,
            ));
        }
    }
    Ok(())
}

fn validate_implemented_interfaces(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    let interfaces = package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .filter(|descriptor| descriptor.kind == ObjectKind::Interface)
        .map(|descriptor| (descriptor.identity.nominal_key(), descriptor))
        .collect::<BTreeMap<_, _>>();
    for unit in &package.units {
        for implementor in unit
            .descriptors
            .iter()
            .filter(|d| d.span.file == unit.source.id())
        {
            for relation in &implementor.interfaces {
                let Some(interface) = interfaces.get(&relation.nominal_key()) else {
                    continue;
                };
                let argument_count =
                    relation.type_arguments.len() + usize::from(relation.application.is_some());
                // Source associated slots are closed separately, using the class's named
                // bindings. Projected interfaces likewise have their own application rules.
                if interface.associated_types.is_empty()
                    && package
                        .projection
                        .item(&relation.namespace, &relation.name)
                        .is_none()
                    && argument_count != interface.generic_parameters.len()
                {
                    return Err(failure(
                        &unit.source,
                        "T0001",
                        format!(
                            "`{}` requires {} type arguments, found {}",
                            interface.name,
                            interface.generic_parameters.len(),
                            argument_count,
                        ),
                        implementor.span,
                    ));
                }
                let substitutions = interface
                    .generic_parameters
                    .iter()
                    .zip(&relation.type_arguments)
                    .map(|(parameter, argument)| (parameter.name.clone(), argument.clone()))
                    .collect::<BTreeMap<_, _>>();
                if !super::generics::generic_bounds_satisfied(
                    unit,
                    &interface.generic_parameters,
                    &substitutions,
                    implementor.span.start,
                ) {
                    return Err(failure(
                        &unit.source,
                        "T0012",
                        format!(
                            "implemented interface `{}` has unsatisfied generic bounds",
                            interface.name
                        ),
                        implementor.span,
                    ));
                }
            }
        }
    }
    Ok(())
}

fn field_metadata(
    unit: &SemanticUnit,
    field: &SyntaxNode,
    field_name: &str,
    value_type: &ValueType,
    defaulted: bool,
    is_static: bool,
) -> Result<ObjectFieldMetadata, SemanticFailure> {
    let visibility = field
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::Visibility)
        .map_or_else(
            || "public".to_owned(),
            |child| node_text(&unit.source, child).to_owned(),
        );
    let Some(metadata) = field
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::FieldMetadata)
    else {
        return Ok(ObjectFieldMetadata {
            external_name: field_name.to_owned(),
            defaulted,
            optional: matches!(value_type, ValueType::Optional(_)),
            secret: false,
            visibility,
        });
    };
    if is_static {
        return Err(failure(
            &unit.source,
            "T0113",
            "field metadata is only valid on instance fields",
            metadata.span,
        ));
    }
    let mut external_name = field_name.to_owned();
    let mut secret = false;
    let mut seen = BTreeSet::new();
    for entry in &metadata.children {
        let text = node_text(&unit.source, entry);
        let Some((name, value)) = text.split_once('=') else {
            continue;
        };
        let name = name.trim();
        let value = value.trim();
        if !seen.insert(name) {
            return Err(failure(
                &unit.source,
                "T0113",
                format!("field metadata `{name}` is declared more than once"),
                entry.span,
            ));
        }
        match name {
            "external-name" => {
                if value.len() < 2
                    || !matches!(
                        (value.as_bytes().first(), value.as_bytes().last()),
                        (Some(b'\''), Some(b'\'')) | (Some(b'"'), Some(b'"'))
                    )
                {
                    return Err(failure(
                        &unit.source,
                        "T0113",
                        "`external-name` metadata requires a string",
                        entry.span,
                    ));
                }
                external_name = terrane_lexer::string_literal_value(value);
            }
            "secret" => match value {
                "true" => secret = true,
                "false" => secret = false,
                _ => {
                    return Err(failure(
                        &unit.source,
                        "T0113",
                        "`secret` metadata requires a boolean",
                        entry.span,
                    ));
                }
            },
            _ => {
                return Err(failure(
                    &unit.source,
                    "T0113",
                    format!("unknown field metadata `{name}`"),
                    entry.span,
                ));
            }
        }
    }
    Ok(ObjectFieldMetadata {
        external_name,
        defaulted,
        optional: matches!(value_type, ValueType::Optional(_)),
        secret,
        visibility,
    })
}

#[expect(
    clippy::too_many_lines,
    reason = "descriptor analysis assembles one complete source declaration contract"
)]
pub(super) fn analyze_descriptor_contracts(
    unit: &SemanticUnit,
    aliases: &BTreeMap<String, Vec<DescriptorAlias>>,
    visible_objects: &BTreeMap<String, ObjectIdentity>,
    source_interfaces: &BTreeMap<ObjectIdentity, usize>,
) -> Result<Vec<DescriptorContract>, SemanticFailure> {
    let visible = visible_descriptor_aliases(aliases, unit.source.id(), 0);
    let mut descriptors = Vec::new();
    for node in &unit.tree.root.children {
        let kind = match node.kind {
            SyntaxKind::ClassDeclaration => ObjectKind::Class,
            SyntaxKind::InterfaceDeclaration => ObjectKind::Interface,
            SyntaxKind::TraitDeclaration => ObjectKind::Trait,
            _ => continue,
        };
        let name = declaration_name(node, &unit.source).ok_or_else(|| {
            failure(
                &unit.source,
                "T0053",
                "object declaration requires a name",
                node.span,
            )
        })?;
        let mut generic_parameters =
            super::generics::generic_parameters(unit, node, &visible, visible_objects)?;
        let associated_types = super::source_associated::declarations(
            unit,
            node,
            kind,
            &visible,
            visible_objects,
            &mut generic_parameters,
        )?;
        let clause_identities = |clause_kind| -> Result<Vec<ObjectIdentity>, SemanticFailure> {
            let Some(clause) = node.children.iter().find(|child| child.kind == clause_kind) else {
                return Ok(Vec::new());
            };
            let is_unsafe = matches!(
                clause_kind,
                SyntaxKind::ImplementsClause | SyntaxKind::ExtendsClause
            ) && clause.children.iter().any(|child| {
                child.kind == SyntaxKind::DeclarationQualifier
                    && node_text(&unit.source, child) == "unsafe"
            });
            clause
                .children
                .iter()
                .filter(|type_node| type_node.kind != SyntaxKind::DeclarationQualifier)
                .map(|type_node| {
                    let mut type_node = type_node;
                    while matches!(
                        type_node.kind,
                        SyntaxKind::TypeExpression | SyntaxKind::GroupExpression
                    ) && type_node.children.len() == 1
                    {
                        type_node = &type_node.children[0];
                    }
                    if type_node.kind == SyntaxKind::AppliedType {
                        let ValueType::Object(identity) =
                            super::types::declared_value_type_with_source_interfaces(
                                unit,
                                type_node,
                                &visible,
                                visible_objects,
                                source_interfaces,
                            )?
                        else {
                            return Err(failure(
                                &unit.source,
                                "T0054",
                                "relationship requires a nominal object type",
                                type_node.span,
                            ));
                        };
                        return Ok(identity.with_safety(is_unsafe));
                    }
                    let name = node_text(&unit.source, type_node);
                    let lookup_name = if is_unsafe {
                        format!("unsafe::{name}")
                    } else {
                        name.to_owned()
                    };
                    Ok(visible_objects
                        .get(&lookup_name)
                        .cloned()
                        .unwrap_or_else(|| {
                            if name == "throwable" {
                                ObjectIdentity::new("/core/errors", name)
                            } else {
                                ObjectIdentity::new(&unit.namespace, name).with_safety(is_unsafe)
                            }
                        }))
                })
                .collect()
        };
        let base = clause_identities(SyntaxKind::ExtendsClause)?
            .into_iter()
            .next();
        let interfaces = clause_identities(SyntaxKind::ImplementsClause)?;
        let traits = clause_identities(SyntaxKind::UsesClause)?;
        let mut fields = Vec::new();
        if let Some(block) = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        {
            for field in block
                .children
                .iter()
                .filter(|child| child.kind == SyntaxKind::Binding)
            {
                let Some(field_name) = field
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::Name)
                else {
                    continue;
                };
                let initializer = field.children.iter().rev().find(|child| {
                    child.span != field_name.span
                        && !matches!(
                            child.kind,
                            SyntaxKind::Visibility
                                | SyntaxKind::DeclarationQualifier
                                | SyntaxKind::TypeExpression
                                | SyntaxKind::FieldMetadata
                        )
                });
                let value_type = if let Some(type_node) = field
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::TypeExpression)
                {
                    super::types::validate_scalar_union_declaration(unit, type_node, &visible)?;
                    super::types::declared_value_type_with_source_interfaces(
                        unit,
                        type_node,
                        &visible,
                        visible_objects,
                        source_interfaces,
                    )?
                } else if let Some(initializer) = initializer {
                    infer_value_type(unit, initializer, &[])?.ok_or_else(|| {
                        failure(
                            &unit.source,
                            "T0065",
                            "object field type cannot be inferred",
                            field.span,
                        )
                    })?
                } else {
                    return Err(failure(
                        &unit.source,
                        "T0066",
                        "object fields require a type or initializer",
                        field.span,
                    ));
                };
                let uses_canonical_default = matches!(kind, ObjectKind::Class | ObjectKind::Trait)
                    && initializer.is_none()
                    && canonical_default(&value_type).is_some();
                let field_name = node_text(&unit.source, field_name).to_owned();
                let is_static = field.children.iter().any(|child| {
                    child.kind == SyntaxKind::DeclarationQualifier
                        && matches!(node_text(&unit.source, child), "static" | "constant")
                });
                let metadata = field_metadata(
                    unit,
                    field,
                    &field_name,
                    &value_type,
                    initializer.is_some() || uses_canonical_default,
                    is_static,
                )?;
                fields.push(ObjectField {
                    name: field_name,
                    span: field.span,
                    value_type,
                    initializer_span: initializer.map(|initializer| initializer.span),
                    is_static,
                    required: !is_static && initializer.is_none() && !uses_canonical_default,
                    metadata,
                });
            }
        }
        let mut external_names = BTreeSet::new();
        for field in fields.iter().filter(|field| !field.is_static) {
            if !external_names.insert(field.metadata.external_name.clone()) {
                return Err(failure(
                    &unit.source,
                    "T0113",
                    format!(
                        "external field name `{}` is used by more than one field",
                        field.metadata.external_name
                    ),
                    field.span,
                ));
            }
        }
        let resource_owning = match kind {
            ObjectKind::Class => fields.iter().any(|field| {
                matches!(
                    field.value_type,
                    ValueType::PlatformStreamHandle
                        | ValueType::PlatformResourceHandle
                        | ValueType::PlatformTemporaryPath
                )
            }),
            ObjectKind::Interface => node.children.iter().any(|child| {
                child.kind == SyntaxKind::DeclarationQualifier
                    && node_text(&unit.source, child) == "owning"
            }),
            _ => false,
        };
        let methods = unit
            .functions
            .iter()
            .filter(|function| {
                function.owner.as_deref() == Some(name.as_str()) && !function.is_static
            })
            .map(|function| function.name.clone())
            .collect::<BTreeSet<_>>();
        let static_methods = unit
            .functions
            .iter()
            .filter(|function| {
                function.owner.as_deref() == Some(name.as_str()) && function.is_static
            })
            .map(|function| function.name.clone())
            .collect::<BTreeSet<_>>();
        let mut members = fields
            .iter()
            .filter(|field| !field.is_static)
            .map(|field| field.name.clone())
            .collect::<BTreeSet<_>>();
        members.extend(methods.iter().cloned());
        members.insert("type".to_owned());
        let mut static_members = fields
            .iter()
            .filter(|field| field.is_static)
            .map(|field| field.name.clone())
            .collect::<BTreeSet<_>>();
        static_members.extend(static_methods.iter().cloned());
        let is_unsafe = kind == ObjectKind::Interface
            && node.children.iter().any(|child| {
                child.kind == SyntaxKind::DeclarationQualifier
                    && node_text(&unit.source, child) == "unsafe"
            });
        descriptors.push(DescriptorContract {
            identity: ObjectIdentity::new(&unit.namespace, &name).with_safety(is_unsafe),
            name,
            span: node.span,
            generic_parameters,
            kind,
            is_unsafe,
            resource_owning,
            builtin: None,
            categories: vec![TypeCategory::Value, TypeCategory::Object],
            operations: BTreeMap::new(),
            members,
            methods,
            invocation_only_methods: BTreeSet::new(),
            static_members,
            static_methods,
            base,
            interfaces,
            traits,
            fields,
            associated_types,
        });
    }
    for object in &descriptors {
        let require_kind = |identity: &ObjectIdentity, expected: ObjectKind, role: &str| {
            let base_identity = identity.base();
            let local = descriptors
                .iter()
                .find(|candidate| candidate.identity == base_identity);
            let valid = (expected == ObjectKind::Interface
                && identity == &ObjectIdentity::new("/core/errors", "throwable"))
                || local.is_some_and(|candidate| candidate.kind == expected)
                || local.is_none()
                    && visible_objects
                        .values()
                        .any(|visible| visible == &base_identity);
            if valid {
                return Ok(());
            }
            let opposite_exists = expected == ObjectKind::Interface
                && (descriptors.iter().any(|candidate| {
                    candidate.identity.namespace == base_identity.namespace
                        && candidate.identity.name == base_identity.name
                        && candidate.identity.is_unsafe != base_identity.is_unsafe
                        && candidate.kind == ObjectKind::Interface
                }) || visible_objects.values().any(|visible| {
                    visible.namespace == base_identity.namespace
                        && visible.name == base_identity.name
                        && visible.is_unsafe != base_identity.is_unsafe
                }));
            Err(failure(
                &unit.source,
                if opposite_exists { "T0131" } else { "T0054" },
                if opposite_exists {
                    format!(
                        "interface `{}` has the opposite safety contract",
                        base_identity.name
                    )
                } else {
                    format!(
                        "`{}` does not resolve to a {role}",
                        diagnostic_object_identity(&descriptors, identity)
                    )
                },
                object.span,
            ))
        };
        if let Some(base) = &object.base {
            require_kind(base, ObjectKind::Class, "class")?;
        }
        for interface in &object.interfaces {
            require_kind(interface, ObjectKind::Interface, "interface")?;
        }
        for used_trait in &object.traits {
            require_kind(used_trait, ObjectKind::Trait, "trait")?;
        }
    }
    Ok(descriptors)
}

pub(super) fn value_type_owns_resource(
    value_type: &ValueType,
    resource_identities: &BTreeSet<String>,
) -> bool {
    match value_type {
        ValueType::PlatformStreamHandle
        | ValueType::PlatformResourceHandle
        | ValueType::PlatformTemporaryPath
        | ValueType::ChannelPair(_)
        | ValueType::ChannelSender(_)
        | ValueType::ChannelReceiver(_) => true,
        ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
            effects.modes.written == InvocationMode::Consuming
        }
        ValueType::Object(identity) => resource_identities.contains(&identity.qualified_base()),
        ValueType::Optional(inner) => value_type_owns_resource(inner, resource_identities),
        ValueType::Union(arms) => arms
            .iter()
            .any(|arm| value_type_owns_resource(arm, resource_identities)),
        ValueType::Iterator(item)
        | ValueType::IterationStep(item)
        | ValueType::List(item)
        | ValueType::Set(item)
        | ValueType::Tuple(item, _)
        | ValueType::UnorderedSet(item)
        | ValueType::Task(item, _)
        | ValueType::ScopedTask(item, _)
        | ValueType::TaskOutcome(item)
        | ValueType::TaskGroup(item)
        | ValueType::ChannelReceiveOutcome(item)
        | ValueType::ChannelSendOutcome(item)
        | ValueType::Reference(item) => {
            value_type_owns_resource(&item.value_type(), resource_identities)
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            value_type_owns_resource(&key.value_type(), resource_identities)
                || value_type_owns_resource(&value.value_type(), resource_identities)
        }
        // SharedReference copies its owning handle, never its referent.
        _ => false,
    }
}
pub(super) fn refresh_source_descriptor_members(units: &mut [SemanticUnit]) {
    for unit in units {
        for descriptor in unit
            .descriptors
            .iter_mut()
            .filter(|descriptor| descriptor.builtin.is_none())
        {
            descriptor.methods = unit
                .functions
                .iter()
                .filter(|function| {
                    function.owner_identity.as_ref() == Some(&descriptor.identity)
                        && !function.is_static
                })
                .map(|function| function.name.clone())
                .collect();
            descriptor.static_methods = unit
                .functions
                .iter()
                .filter(|function| {
                    function.owner_identity.as_ref() == Some(&descriptor.identity)
                        && function.is_static
                })
                .map(|function| function.name.clone())
                .collect();
            descriptor.members = descriptor
                .fields
                .iter()
                .filter(|field| !field.is_static)
                .map(|field| field.name.clone())
                .chain(descriptor.methods.iter().cloned())
                .chain(std::iter::once("type".to_owned()))
                .collect();
            descriptor.operations = descriptor
                .members
                .iter()
                .map(|member| {
                    (
                        member.clone(),
                        format!("source.{}.{}", descriptor.identity.qualified(), member),
                    )
                })
                .collect();
            descriptor.static_members = descriptor
                .fields
                .iter()
                .filter(|field| field.is_static)
                .map(|field| field.name.clone())
                .chain(descriptor.static_methods.iter().cloned())
                .collect();
        }
    }
}

fn value_type_contains_nonclone_foreign(package: &SemanticPackage, value_type: &ValueType) -> bool {
    match value_type {
        ValueType::Object(identity) => package.native_capability(identity).map_or_else(
            || {
                package
                    .projection
                    .foreign_is_cloneable(&identity.namespace, &identity.name)
                    .is_some_and(|cloneable| !cloneable)
            },
            |capability| !capability.cloneable,
        ),
        ValueType::Optional(inner) => value_type_contains_nonclone_foreign(package, inner),
        ValueType::Iterator(item)
        | ValueType::IterationStep(item)
        | ValueType::List(item)
        | ValueType::Set(item)
        | ValueType::Tuple(item, _)
        | ValueType::UnorderedSet(item)
        | ValueType::Task(item, _)
        | ValueType::ScopedTask(item, _)
        | ValueType::TaskOutcome(item)
        | ValueType::TaskGroup(item)
        | ValueType::ChannelReceiveOutcome(item)
        | ValueType::ChannelSendOutcome(item)
        | ValueType::Reference(item) => {
            value_type_contains_nonclone_foreign(package, item.value_type_ref())
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            value_type_contains_nonclone_foreign(package, key.value_type_ref())
                || value_type_contains_nonclone_foreign(package, value.value_type_ref())
        }
        // Shared native owners do not require the referent to implement Clone.
        _ => false,
    }
}

fn value_type_is_unsupported_resource_container(
    value_type: &ValueType,
    resource_identities: &BTreeSet<String>,
) -> bool {
    matches!(
        value_type,
        ValueType::Set(_) | ValueType::Tuple(_, _) | ValueType::UnorderedSet(_)
    ) && value_type_owns_resource(value_type, resource_identities)
}

/// Selects noncopying storage operations for lists and maps known to own a resource.
/// An unconstrained parameter alone is not proof: the generic body must remain valid
/// for copyable instantiations that can have shared COW storage.
pub(crate) fn collection_uses_unique_storage(package: &SemanticPackage, ty: &ValueType) -> bool {
    let item = match ty {
        ValueType::List(item) | ValueType::Map(_, item) | ValueType::UnorderedMap(_, item) => {
            item.value_type_ref()
        }
        _ => return false,
    };
    if matches!(
        item,
        ValueType::Scalar(_)
            | ValueType::Reference(_)
            | ValueType::MutableReference(_)
            | ValueType::SharedReference(_)
    ) {
        return false;
    }
    application_resource_ownership(package, item, ResourceParameters::AllCopyable)
}
fn value_type_has_nonclone_scoped_map_storage(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value_type: &ValueType,
) -> bool {
    let unsupported_element = |element: &ValueType| {
        let mut scoped = false;
        super::capabilities::walk_value_type(element, &mut |ty| {
            scoped |= matches!(ty, ValueType::InvocationScopedNative { .. });
        });
        scoped && !value_type_is_cloneable(package, unit, element)
    };
    let mut unsupported = false;
    super::capabilities::walk_value_type(value_type, &mut |ty| {
        if unsupported {
            return;
        }
        unsupported = match ty {
            ValueType::Map(key, value) | ValueType::UnorderedMap(key, value) => {
                unsupported_element(key.value_type_ref())
                    || unsupported_element(value.value_type_ref())
            }
            ValueType::Set(element) | ValueType::UnorderedSet(element) => {
                unsupported_element(element.value_type_ref())
            }
            _ => false,
        };
    });
    unsupported
}

fn resource_identities(package: &SemanticPackage) -> BTreeSet<String> {
    package
        .units
        .iter()
        .flat_map(|unit| {
            unit.descriptors
                .iter()
                .filter(|object| object.resource_owning)
                .filter_map(|object| {
                    package
                        .resolve_name_at(unit, object.span.start, &object.name)
                        .map(|symbol| symbol.identity.clone())
                })
        })
        .collect()
}

pub(crate) fn application_is_resource_owning(
    package: &SemanticPackage,
    value_type: &ValueType,
) -> bool {
    application_resource_ownership(
        package,
        value_type,
        ResourceParameters::AssumedCopyable(&BTreeSet::new()),
    )
}

#[derive(Clone, Copy)]
enum ResourceParameters<'a> {
    AllCopyable,
    AssumedCopyable(&'a BTreeSet<String>),
    Applied(&'a BTreeMap<String, bool>),
}

impl ResourceParameters<'_> {
    fn owns(self, name: &str) -> bool {
        match self {
            Self::AllCopyable => false,
            Self::AssumedCopyable(names) => !names.contains(name),
            Self::Applied(parameters) => parameters.get(name).copied().unwrap_or(true),
        }
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Recursive resource classification mirrors semantic value shapes and preserves generic-parameter ownership profiles"
)]
fn application_resource_ownership(
    package: &SemanticPackage,
    value_type: &ValueType,
    parameters: ResourceParameters<'_>,
) -> bool {
    #[expect(
        clippy::too_many_lines,
        reason = "Resource traversal preserves recursive value shapes and selected generic ownership profiles"
    )]
    fn owns(
        package: &SemanticPackage,
        value_type: &ValueType,
        resources: &std::cell::OnceCell<BTreeSet<String>>,
        parameters: ResourceParameters<'_>,
        visiting: &mut BTreeSet<(ObjectIdentity, Vec<bool>)>,
    ) -> bool {
        match value_type {
            ValueType::Reference(_)
            | ValueType::MutableReference(_)
            | ValueType::SharedReference(_) => return false,
            ValueType::TypeParameter(name) => return parameters.owns(name),
            _ => {}
        }
        match value_type {
            ValueType::Object(identity) => {
                // A closed native proof takes precedence over its open nominal declaration.
                if let Some(capability) = package.native_capability(identity) {
                    return !capability.cloneable;
                }
                // Only nominal fallback needs the package-wide inventory. Primitive,
                // structural and already-proven native queries never build it.
                if resources
                    .get_or_init(|| resource_identities(package))
                    .contains(&identity.qualified_base())
                    || value_type_contains_nonclone_foreign(package, value_type)
                {
                    return true;
                }
                let same_base = |candidate: &ObjectIdentity| {
                    candidate.namespace == identity.namespace
                        && candidate.name == identity.name
                        && candidate.is_unsafe == identity.is_unsafe
                };
                let Some(descriptor) = package
                    .units
                    .iter()
                    .flat_map(|unit| &unit.descriptors)
                    .find(|descriptor| same_base(&descriptor.identity))
                else {
                    return false;
                };
                let arguments = identity
                    .type_arguments
                    .iter()
                    .chain(
                        identity
                            .application
                            .iter()
                            .map(Box::as_ref)
                            .take(usize::from(identity.type_arguments.is_empty())),
                    )
                    .map(|argument| owns(package, argument, resources, parameters, visiting))
                    .collect::<Vec<_>>();
                let key = (identity.base(), arguments.clone());
                if !visiting.insert(key.clone()) {
                    return false;
                }
                let parameters = descriptor
                    .generic_parameters
                    .iter()
                    .enumerate()
                    .map(|(index, parameter)| {
                        (
                            parameter.name.clone(),
                            arguments.get(index).copied().unwrap_or(true),
                        )
                    })
                    .collect::<BTreeMap<_, _>>();
                let parameters = ResourceParameters::Applied(&parameters);
                let result = if descriptor.kind == ObjectKind::Enum {
                    if let Some(enumeration) = package
                        .units
                        .iter()
                        .flat_map(|unit| &unit.source_enums)
                        .find(|enumeration| same_base(&enumeration.identity))
                    {
                        enumeration
                            .variants
                            .iter()
                            .flat_map(|variant| &variant.payload)
                            .any(|field| {
                                owns(package, &field.value_type, resources, parameters, visiting)
                            })
                    } else {
                        package
                            .projection
                            .item(&identity.namespace, &identity.name)
                            .and_then(|item| {
                                let crate::rust_interop::projection::ProjectedKind::Enum {
                                    variants,
                                    ..
                                } = &item.kind
                                else {
                                    return None;
                                };
                                Some(variants.iter().flat_map(|variant| &variant.fields).any(
                                    |field| {
                                        let Some(field_type) =
                                            super::enums::projected_enum_payload_type(
                                                package, &field.ty,
                                            )
                                        else {
                                            return true;
                                        };
                                        let field_type = super::generics::substitute_value_type(
                                            &field_type,
                                            &identity.native_arguments,
                                        );
                                        owns(package, &field_type, resources, parameters, visiting)
                                    },
                                ))
                            })
                            .unwrap_or(false)
                    }
                } else {
                    effective_object_fields(package, descriptor)
                        .iter()
                        .filter(|field| !field.is_static)
                        .any(|field| {
                            owns(package, &field.value_type, resources, parameters, visiting)
                        })
                };
                visiting.remove(&key);
                result
            }
            ValueType::Union(arms) => arms
                .iter()
                .any(|arm| owns(package, arm, resources, parameters, visiting)),
            ValueType::Optional(inner) => owns(package, inner, resources, parameters, visiting),
            ValueType::List(inner)
            | ValueType::Set(inner)
            | ValueType::Tuple(inner, _)
            | ValueType::Iterator(inner)
            | ValueType::IterationStep(inner)
            | ValueType::UnorderedSet(inner)
            | ValueType::Task(inner, _)
            | ValueType::ScopedTask(inner, _)
            | ValueType::ChannelReceiveOutcome(inner)
            | ValueType::ChannelSendOutcome(inner)
            | ValueType::TaskOutcome(inner) => owns(
                package,
                inner.value_type_ref(),
                resources,
                parameters,
                visiting,
            ),
            ValueType::Map(key, value)
            | ValueType::Entry(key, value)
            | ValueType::UnorderedMap(key, value) => {
                owns(
                    package,
                    key.value_type_ref(),
                    resources,
                    parameters,
                    visiting,
                ) || owns(
                    package,
                    value.value_type_ref(),
                    resources,
                    parameters,
                    visiting,
                )
            }
            ValueType::PlatformStreamHandle
            | ValueType::TaskGroup(_)
            | ValueType::PlatformResourceHandle
            | ValueType::PlatformTemporaryPath
            | ValueType::ChannelPair(_)
            | ValueType::ChannelSender(_)
            | ValueType::ChannelReceiver(_) => true,
            ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
                effects.modes.written == InvocationMode::Consuming
            }
            _ => false,
        }
    }
    owns(
        package,
        value_type,
        &std::cell::OnceCell::new(),
        parameters,
        &mut BTreeSet::new(),
    )
}

fn cloneable_object(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
    value_type: &ValueType,
    visiting: &mut BTreeSet<ObjectIdentity>,
    assumed_clone_parameters: &BTreeSet<String>,
) -> bool {
    if let Some(capability) = package.native_capability(identity) {
        return capability.cloneable;
    }
    if let Some(cloneable) = package
        .projection
        .foreign_is_cloneable(&identity.namespace, &identity.name)
    {
        return cloneable;
    }
    let Some(descriptor) = package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .find(|descriptor| descriptor.identity.base() == identity.base())
    else {
        return false;
    };
    let selected_arguments = identity.type_arguments.iter().chain(
        identity
            .application
            .iter()
            .map(Box::as_ref)
            .take(usize::from(identity.type_arguments.is_empty())),
    );
    if !selected_arguments.clone().all(|argument| {
        cloneable_value_type_assuming_parameters(
            package,
            argument,
            visiting,
            assumed_clone_parameters,
        )
    }) {
        return false;
    }
    if application_resource_ownership(
        package,
        value_type,
        ResourceParameters::AssumedCopyable(assumed_clone_parameters),
    ) {
        return false;
    }
    if visiting
        .iter()
        .any(|active| active.base() == identity.base())
    {
        return true;
    }
    if !visiting.insert(identity.clone()) {
        return true;
    }
    let substitutions = descriptor
        .generic_parameters
        .iter()
        .zip(selected_arguments)
        .map(|(parameter, argument)| (parameter.name.clone(), argument.clone()))
        .collect::<BTreeMap<_, _>>();
    let fields_cloneable = if descriptor.kind == ObjectKind::Enum {
        package
            .units
            .iter()
            .flat_map(|unit| &unit.source_enums)
            .find(|enumeration| enumeration.identity.base() == identity.base())
            .is_some_and(|enumeration| {
                enumeration
                    .variants
                    .iter()
                    .flat_map(|variant| &variant.payload)
                    .all(|field| {
                        let field_type = super::generics::substitute_value_type(
                            &field.value_type,
                            &substitutions,
                        );
                        cloneable_value_type_assuming_parameters(
                            package,
                            &field_type,
                            visiting,
                            assumed_clone_parameters,
                        )
                    })
            })
    } else {
        effective_object_fields(package, descriptor)
            .into_iter()
            .filter(|field| !field.field.is_static)
            .all(|field| {
                let field_type =
                    super::generics::substitute_value_type(&field.field.value_type, &substitutions);
                cloneable_value_type_assuming_parameters(
                    package,
                    &field_type,
                    visiting,
                    assumed_clone_parameters,
                )
            })
    };
    visiting.remove(identity);
    fields_cloneable
}

fn cloneable_value_type(
    package: &SemanticPackage,
    value_type: &ValueType,
    visiting: &mut BTreeSet<ObjectIdentity>,
) -> bool {
    cloneable_value_type_assuming_parameters(package, value_type, visiting, &BTreeSet::new())
}

fn cloneable_value_type_assuming_parameters(
    package: &SemanticPackage,
    value_type: &ValueType,
    visiting: &mut BTreeSet<ObjectIdentity>,
    assumed_clone_parameters: &BTreeSet<String>,
) -> bool {
    match value_type {
        ValueType::TypeParameter(name) => assumed_clone_parameters.contains(name),
        ValueType::InvocationScopedNative { .. } => package.native_value_is_copyable(value_type),
        ValueType::MutableReference(_)
        | ValueType::Task(_, _)
        | ValueType::ScopedTask(_, _)
        | ValueType::TaskGroup(_)
        | ValueType::Iterator(_)
        | ValueType::PlatformStreamHandle
        | ValueType::PlatformResourceHandle
        | ValueType::PlatformTemporaryPath
        | ValueType::ChannelPair(_)
        | ValueType::ChannelSender(_)
        | ValueType::ChannelReceiver(_) => false,
        ValueType::Union(arms) => arms.iter().all(|arm| {
            cloneable_value_type_assuming_parameters(
                package,
                arm,
                visiting,
                assumed_clone_parameters,
            )
        }),
        ValueType::Optional(inner) => cloneable_value_type_assuming_parameters(
            package,
            inner,
            visiting,
            assumed_clone_parameters,
        ),
        ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
            !effects.borrowed_environment && effects.modes.written != InvocationMode::Consuming
        }
        ValueType::Object(identity) => cloneable_object(
            package,
            identity,
            value_type,
            visiting,
            assumed_clone_parameters,
        ),
        ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::Tuple(inner, _)
        | ValueType::UnorderedSet(inner)
        | ValueType::IterationStep(inner)
        | ValueType::AsyncIterationStep(inner)
        | ValueType::ChannelSendOutcome(inner)
        | ValueType::ChannelReceiveOutcome(inner)
        | ValueType::DocumentDecodeOutcome(inner) => cloneable_value_type_assuming_parameters(
            package,
            inner.value_type_ref(),
            visiting,
            assumed_clone_parameters,
        ),
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            cloneable_value_type_assuming_parameters(
                package,
                key.value_type_ref(),
                visiting,
                assumed_clone_parameters,
            ) && cloneable_value_type_assuming_parameters(
                package,
                value.value_type_ref(),
                visiting,
                assumed_clone_parameters,
            )
        }
        _ => true,
    }
}
pub(crate) fn value_type_is_cloneable_assuming_parameters(
    package: &SemanticPackage,
    value_type: &ValueType,
    parameters: &[GenericParameterContract],
) -> bool {
    let assumed_clone_parameters = parameters
        .iter()
        .map(|parameter| parameter.name.clone())
        .collect::<BTreeSet<_>>();
    cloneable_value_type_assuming_parameters(
        package,
        value_type,
        &mut BTreeSet::new(),
        &assumed_clone_parameters,
    )
}

pub(crate) fn value_type_is_cloneable(
    package: &SemanticPackage,
    _unit: &SemanticUnit,
    value_type: &ValueType,
) -> bool {
    cloneable_value_type(package, value_type, &mut BTreeSet::new())
}
pub(crate) fn projected_type_is_cloneable(
    package: &SemanticPackage,
    ty: &crate::rust_interop::projection::ProjectedType,
) -> Option<bool> {
    let value_type = closed_projected_value_type(package, ty)?;
    Some(cloneable_value_type(
        package,
        &value_type,
        &mut BTreeSet::new(),
    ))
}

pub(super) fn propagate_resource_ownership(
    package: &mut SemanticPackage,
) -> Result<(), SemanticFailure> {
    loop {
        let resource_identities = resource_identities(package);
        let mut newly_resource_owning = Vec::new();
        for (unit_index, unit) in package.units.iter().enumerate() {
            for (object_index, object) in unit.descriptors.iter().enumerate() {
                if object.kind != ObjectKind::Class || object.resource_owning {
                    continue;
                }
                let owns_field_resource = object.fields.iter().any(|field| {
                    value_type_owns_resource(&field.value_type, &resource_identities)
                        || value_type_contains_nonclone_foreign(package, &field.value_type)
                });
                let owns_base_resource = object
                    .base
                    .as_ref()
                    .is_some_and(|base| resource_identities.contains(&base.qualified_base()));
                if owns_field_resource || owns_base_resource {
                    newly_resource_owning.push((unit_index, object_index));
                }
            }
        }
        if newly_resource_owning.is_empty() {
            break;
        }
        for (unit_index, object_index) in newly_resource_owning {
            package.units[unit_index].descriptors[object_index].resource_owning = true;
        }
    }

    let resource_identities = resource_identities(package);

    for unit in &package.units {
        for object in &unit.descriptors {
            let has_copyable_object_contract = object.base.is_some()
                || !object.traits.is_empty()
                || object.interfaces.iter().any(|interface| {
                    if resource_identities.contains(&interface.qualified_base()) {
                        return false;
                    }
                    !package
                        .projection
                        .item(&interface.namespace, &interface.name)
                        .is_some_and(|item| {
                            matches!(
                                item.kind,
                                crate::rust_interop::projection::ProjectedKind::Interface(_)
                            )
                        })
                });
            if object.resource_owning && has_copyable_object_contract {
                let source = package
                    .units
                    .iter()
                    .find(|owner| owner.source.id() == object.span.file)
                    .map_or(&unit.source, |owner| &owner.source);
                return Err(failure(
                    source,
                    "T0098",
                    format!(
                        "resource-owning class `{}` cannot extend or use a copyable object contract",
                        object.name
                    ),
                    object.span,
                ));
            }
            if let Some(field) = object.fields.iter().find(|field| {
                value_type_is_unsupported_resource_container(
                    &field.value_type,
                    &resource_identities,
                ) || value_type_has_nonclone_scoped_map_storage(package, unit, &field.value_type)
            }) {
                return Err(failure(
                    &unit.source,
                    "T0101",
                    "resource-owning values in collections are not supported yet",
                    field.span,
                ));
            }
        }
    }
    Ok(())
}
pub(super) fn validate_resource_collection_types(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    let resource_identities = package
        .units
        .iter()
        .flat_map(|unit| {
            unit.descriptors
                .iter()
                .filter(|object| object.resource_owning)
                .filter_map(|object| {
                    package
                        .resolve_name_at(unit, object.span.start, &object.name)
                        .map(|symbol| symbol.identity.clone())
                })
        })
        .collect::<BTreeSet<_>>();
    for unit in &package.units {
        if let Some(binding) = unit.typed_bindings.iter().find(|binding| {
            value_type_is_unsupported_resource_container(&binding.value_type, &resource_identities)
                || value_type_has_nonclone_scoped_map_storage(package, unit, &binding.value_type)
        }) {
            return Err(failure(
                &unit.source,
                "T0101",
                "resource-owning values in collections are not supported yet",
                binding.span,
            ));
        }
        for function in &unit.functions {
            if let Some(parameter) = function.parameters.iter().find(|parameter| {
                parameter.value_type.as_ref().is_some_and(|value_type| {
                    value_type_is_unsupported_resource_container(value_type, &resource_identities)
                        || value_type_has_nonclone_scoped_map_storage(package, unit, value_type)
                })
            }) {
                return Err(failure(
                    &unit.source,
                    "T0101",
                    "resource-owning values in collections are not supported yet",
                    parameter.span,
                ));
            }
            if function.return_type.as_ref().is_some_and(|value_type| {
                value_type_is_unsupported_resource_container(value_type, &resource_identities)
                    || value_type_has_nonclone_scoped_map_storage(package, unit, value_type)
            }) {
                return Err(failure(
                    &unit.source,
                    "T0101",
                    "resource-owning values in collections are not supported yet",
                    function.span,
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn bind_projected_associated_type(
    value: &ValueType,
    application: &ValueType,
) -> ValueType {
    let element = |value: &ElementType| {
        ElementType::new(bind_projected_associated_type(
            value.value_type_ref(),
            application,
        ))
    };
    match value {
        ValueType::ProjectedAssociated => application.clone(),
        ValueType::Optional(inner) => {
            ValueType::Optional(Box::new(bind_projected_associated_type(inner, application)))
        }
        ValueType::Iterator(item) => ValueType::Iterator(element(item)),
        ValueType::IterationStep(item) => ValueType::IterationStep(element(item)),
        ValueType::AsyncIterationStep(item) => ValueType::AsyncIterationStep(element(item)),
        ValueType::ChannelPair(item) => ValueType::ChannelPair(element(item)),
        ValueType::ChannelSender(item) => ValueType::ChannelSender(element(item)),
        ValueType::ChannelReceiver(item) => ValueType::ChannelReceiver(element(item)),
        ValueType::ChannelSendOutcome(item) => ValueType::ChannelSendOutcome(element(item)),
        ValueType::ChannelReceiveOutcome(item) => ValueType::ChannelReceiveOutcome(element(item)),
        ValueType::DocumentDecodeOutcome(item) => ValueType::DocumentDecodeOutcome(element(item)),
        ValueType::List(item) => ValueType::List(element(item)),
        ValueType::Map(key, item) => ValueType::Map(element(key), element(item)),
        ValueType::Set(item) => ValueType::Set(element(item)),
        ValueType::Tuple(item, length) => ValueType::Tuple(element(item), *length),
        ValueType::Entry(key, item) => ValueType::Entry(element(key), element(item)),
        ValueType::UnorderedMap(key, item) => ValueType::UnorderedMap(element(key), element(item)),
        ValueType::UnorderedSet(item) => ValueType::UnorderedSet(element(item)),
        ValueType::Function(parameters, result, effects) => ValueType::Function(
            parameters
                .iter()
                .map(|parameter| parameter.with_element_type(element(&parameter.element_type())))
                .collect(),
            element(result),
            effects.clone(),
        ),
        ValueType::AsyncFunction(parameters, result, transferability, effects) => {
            ValueType::AsyncFunction(
                parameters
                    .iter()
                    .map(|parameter| {
                        parameter.with_element_type(element(&parameter.element_type()))
                    })
                    .collect(),
                element(result),
                *transferability,
                effects.clone(),
            )
        }
        ValueType::Task(item, transferability) => ValueType::Task(element(item), *transferability),
        ValueType::ScopedTask(item, transferability) => {
            ValueType::ScopedTask(element(item), *transferability)
        }
        ValueType::TaskOutcome(item) => ValueType::TaskOutcome(element(item)),
        ValueType::TaskGroup(item) => ValueType::TaskGroup(element(item)),
        ValueType::Reference(item) => ValueType::Reference(element(item)),
        ValueType::SharedReference(item) => ValueType::SharedReference(element(item)),
        _ => value.clone(),
    }
}

pub(crate) fn bind_projected_requirement(
    requirement: &FunctionContract,
    application: Option<&ValueType>,
) -> FunctionContract {
    let Some(application) = application else {
        return requirement.clone();
    };
    let mut bound = requirement.clone();
    for parameter in &mut bound.parameters {
        if let Some(value_type) = &mut parameter.value_type {
            *value_type = bind_projected_associated_type(value_type, application);
        }
    }
    if let Some(value_type) = &mut bound.return_type {
        *value_type = bind_projected_associated_type(value_type, application);
    }
    for value_type in &mut bound.thrown_types {
        *value_type = bind_projected_associated_type(value_type, application);
    }
    bound
}

fn validate_effective_field_method_collisions(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    fn method_in_hierarchy<'a>(
        package: &'a SemanticPackage,
        object: &DescriptorContract,
        field: &ObjectField,
    ) -> Option<&'a FunctionContract> {
        package
            .units
            .iter()
            .flat_map(|unit| &unit.functions)
            .find(|method| {
                method.owner_identity.as_ref() == Some(&object.identity)
                    && method.name == field.name
                    && method.is_static == field.is_static
                    && method.span.file == object.span.file
                    && object.span.start <= method.span.start
                    && method.span.end <= object.span.end
                    && package.units.iter().any(|unit| {
                        unit.source.id() == method.span.file
                            && find_node_by_span(&unit.tree.root, method.span)
                                .is_some_and(|node| node.kind == SyntaxKind::FunctionDeclaration)
                    })
            })
            .or_else(|| {
                object
                    .base
                    .iter()
                    .chain(&object.traits)
                    .filter_map(|identity| descriptor_declaration(package, identity))
                    .find_map(|(_, ancestor)| method_in_hierarchy(package, ancestor, field))
            })
    }
    for unit in &package.units {
        for object in unit.descriptors.iter().filter(|object| {
            object.span.file == unit.source.id()
                && matches!(object.kind, ObjectKind::Class | ObjectKind::Trait)
        }) {
            for field in effective_object_fields(package, object) {
                if method_in_hierarchy(package, object, &field).is_some() {
                    return Err(failure(
                        &unit.source,
                        "T0063",
                        format!(
                            "field `{}` conflicts with a method in the effective members of `{}`",
                            field.name, object.name
                        ),
                        object.span,
                    ));
                }
            }
        }
    }
    Ok(())
}

pub(super) fn validate_interface_storage(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    for unit in &package.units {
        for object in unit.descriptors.iter().filter(|object| {
            object.kind == ObjectKind::Class
                && object.span.file == unit.source.id()
                && (!object.interfaces.is_empty() || object.base.is_some())
        }) {
            let interfaces = effective_object_interfaces(package, object);
            if interfaces.is_empty()
                || !super::scoped_regions::class_has_concrete_field_loans(package, &object.identity)
            {
                continue;
            }
            // Throwable and owning native Rust implementations do not create
            // an erased Terrane interface box. Other protocols erase Self
            // behind a 'static trait object.
            if let Some(interface) = interfaces.iter().find(|interface| {
                !(interface.namespace == "/core/errors" && interface.name == "throwable"
                    || object.resource_owning
                        && package
                            .projection
                            .item(&interface.namespace, &interface.name)
                            .is_some_and(|item| {
                                matches!(
                                    item.kind,
                                    crate::rust_interop::projection::ProjectedKind::Interface(_)
                                )
                            }))
            }) {
                return Err(failure(
                    &unit.source,
                    "T0122",
                    format!(
                        "class `{}` cannot implement `{}` because its storage has field loans that cannot be erased into an owned interface",
                        object.name, interface.name
                    ),
                    object.span,
                ));
            }
        }
    }
    Ok(())
}

fn interface_implementation_failure(
    package: &SemanticPackage,
    span: Span,
    message: String,
) -> SemanticFailure {
    let unit = package
        .units
        .iter()
        .find(|unit| unit.source.id() == span.file)
        .expect("interface implementation source must belong to the semantic package");
    failure(&unit.source, "T0067", message, span)
}

// Ordinary methods share declaration effects. A trait implementation can have
// additional effects only in particular class slots implementing the bound.
type InterfaceBounds = BTreeMap<(Option<Span>, Option<String>), (String, String)>;

#[derive(Default)]
pub(super) struct InterfaceEffectSlots(BTreeMap<Span, InterfaceBounds>);

impl InterfaceEffectSlots {
    fn record(
        &mut self,
        actual: &FunctionContract,
        required: &FunctionContract,
        object: &DescriptorContract,
        unit: &SemanticUnit,
        interface: &str,
    ) {
        let bound = match required.thrown_types.first() {
            Some(ValueType::Object(bound)) => {
                let identity = bound.qualified_base();
                if identity == "/core/errors::throwable" {
                    return;
                }
                Some(identity)
            }
            _ if !required.throws => None,
            _ => return,
        };
        let trait_slot = actual
            .owner_identity
            .as_ref()
            .and_then(|owner| super::member_inference::descriptor_contract(unit, owner))
            .filter(|owner| owner.kind == ObjectKind::Trait && !actual.is_static)
            .map(|_| object.span);
        self.0
            .entry(actual.span)
            .or_default()
            .entry((trait_slot, bound))
            .or_insert_with(|| (object.name.clone(), interface.to_owned()));
    }

    pub(super) fn validate_effects(self, package: &SemanticPackage) -> Result<(), SemanticFailure> {
        if self.0.is_empty() {
            return Ok(());
        }
        for unit in &package.units {
            for actual in unit.local_functions() {
                let Some(bounds) = self.0.get(&actual.span) else {
                    continue;
                };
                for ((class, bound), (object, interface)) in bounds {
                    let slot_errors =
                        class.and_then(|class| unit.trait_slot_effects.get(&(class, actual.span)));
                    if !actual.throws && slot_errors.is_none() {
                        continue;
                    }
                    let mismatch = if let Some(bound) = bound {
                        let Some(error) = actual
                            .escaping_throwables
                            .iter()
                            .chain(slot_errors.into_iter().flatten())
                            .find(|error| !throwable_fits_bound(package, error, bound))
                        else {
                            continue;
                        };
                        format!("`{error}` does not satisfy `throws {bound}`")
                    } else {
                        "implementation may throw but the interface does not".to_owned()
                    };
                    return Err(failure(
                        &unit.source,
                        "T0067",
                        format!(
                            "class `{object}` implements `{interface}.{}` with an incompatible signature: {mismatch}",
                            actual.name
                        ),
                        actual.span,
                    ));
                }
            }
        }
        Ok(())
    }
}

// Resolve members once, then check their inferred effects after the fixed point.
#[expect(
    clippy::too_many_lines,
    reason = "object conformance checks inheritance, interfaces, and trait conflicts together"
)]
fn validate_object_conformance(
    package: &SemanticPackage,
) -> Result<InterfaceEffectSlots, SemanticFailure> {
    fn canonical_type(
        package: &SemanticPackage,
        value_type: Option<&ValueType>,
    ) -> Option<ValueType> {
        value_type.map(|value_type| {
            let mut canonical = value_type.clone();
            canonicalize_native_value_type(package, &mut canonical);
            canonical
        })
    }

    fn implementation_mismatch(
        package: &SemanticPackage,
        requirement: &FunctionContract,
        implementation: &FunctionContract,
    ) -> Option<String> {
        if requirement.parameters.len() != implementation.parameters.len() {
            return Some(format!(
                "expected {} parameters, found {}",
                requirement.parameters.len(),
                implementation.parameters.len()
            ));
        }
        for (index, (required, actual)) in requirement
            .parameters
            .iter()
            .zip(&implementation.parameters)
            .enumerate()
        {
            let required_type = canonical_type(package, required.value_type.as_ref());
            let actual_type = canonical_type(package, actual.value_type.as_ref());
            if required_type != actual_type {
                let actual_name = actual_type
                    .as_ref()
                    .map_or_else(|| "unknown".to_owned(), ToString::to_string);
                let required_name = required_type
                    .as_ref()
                    .map_or_else(|| "unknown".to_owned(), ToString::to_string);
                let detail = if actual_name == required_name {
                    format!(
                        "parameter {} has an incompatible canonical identity for `{actual_name}`",
                        index + 1
                    )
                } else {
                    format!(
                        "parameter {} type is `{actual_name}`, expected `{required_name}`",
                        index + 1
                    )
                };
                return Some(detail);
            }
            if required.variadic != actual.variadic {
                return Some(format!(
                    "parameter {} has a different variadic contract",
                    index + 1
                ));
            }
        }
        let required_result = canonical_type(package, requirement.return_type.as_ref());
        let actual_result = canonical_type(package, implementation.return_type.as_ref());
        if required_result != actual_result {
            return Some(format!(
                "result type is `{}`, expected `{}`",
                actual_result
                    .as_ref()
                    .map_or_else(|| "unit".to_owned(), ToString::to_string),
                required_result
                    .as_ref()
                    .map_or_else(|| "unit".to_owned(), ToString::to_string),
            ));
        }
        if implementation.throws && !requirement.throws {
            return Some("implementation may throw but the interface does not".to_owned());
        }
        if requirement.is_async != implementation.is_async {
            return Some("async contract differs".to_owned());
        }
        if !requirement
            .written_invocation_mode
            .accepts(implementation.written_invocation_mode)
        {
            return Some("invocation mode differs".to_owned());
        }
        None
    }

    for unit in &package.units {
        let mut generic_methods = BTreeMap::new();
        for method in &unit.functions {
            if !method.generic_parameters.is_empty()
                && let Some(owner) = &method.owner_identity
            {
                generic_methods.entry(owner).or_insert(method);
            }
        }
        if generic_methods.is_empty() {
            continue;
        }
        for interface in unit
            .descriptors
            .iter()
            .filter(|descriptor| descriptor.kind == ObjectKind::Interface)
        {
            if let Some(method) = generic_methods.get(&interface.identity) {
                return Err(failure(
                    &unit.source,
                    "T0012",
                    "generic methods on source interfaces cannot be represented by the generated dynamically dispatched protocol",
                    method.span,
                ));
            }
        }
    }

    let mut interface_slots = InterfaceEffectSlots::default();
    let mut checked_classes = BTreeSet::new();
    for unit in &package.units {
        for object in unit
            .descriptors
            .iter()
            .filter(|object| object.kind == ObjectKind::Class)
        {
            // Imported descriptors resolve to the same declaration below.
            // Validate once at the first occurrence to preserve diagnostic order.
            if !checked_classes.insert((object.span.file, &object.identity)) {
                continue;
            }
            let declaration_unit = package
                .units
                .iter()
                .find(|candidate| candidate.source.id() == object.span.file)
                .expect("object declaration source must belong to the semantic package");
            let object = declaration_unit
                .descriptors
                .iter()
                .find(|candidate| candidate.identity == object.identity)
                .expect("object identity must resolve in its declaration unit");
            let mut methods = None;
            for interface_identity in &effective_object_interfaces(package, object) {
                let methods = methods
                    .get_or_insert_with(|| effective_object_methods(declaration_unit, object));
                let implementation = |name: &str, is_static, is_unsafe| {
                    methods.iter().copied().find(|method| {
                        method.name == name
                            && method.is_static == is_static
                            && method.is_unsafe == is_unsafe
                    })
                };
                let lookup_name = if interface_identity.is_unsafe {
                    format!("unsafe::{}", interface_identity.name)
                } else {
                    interface_identity.name.clone()
                };
                let Some(resolved_interface) =
                    package.resolve_name(&interface_identity.namespace, &lookup_name)
                else {
                    let opposite_name = if interface_identity.is_unsafe {
                        interface_identity.name.clone()
                    } else {
                        format!("unsafe::{}", interface_identity.name)
                    };
                    if package
                        .resolve_name(&interface_identity.namespace, &opposite_name)
                        .is_some()
                    {
                        let relation = if interface_identity.is_unsafe {
                            format!(
                                "remove `unsafe` after `implements` before `{}`",
                                interface_identity.name
                            )
                        } else {
                            format!("write `implements unsafe {}`", interface_identity.name)
                        };
                        return Err(SemanticFailure {
                            source: declaration_unit.source.clone(),
                            diagnostics: vec![
                                Diagnostic::error(
                                    "T0131",
                                    format!(
                                        "interface `{}` has the opposite safety contract",
                                        interface_identity.name
                                    ),
                                    object.span,
                                )
                                .with_help(relation),
                            ],
                        });
                    }
                    return Err(failure(
                        &declaration_unit.source,
                        "T0001",
                        format!(
                            "interface `{}` implemented by `{}` does not resolve",
                            diagnostic_object_identity(
                                &declaration_unit.descriptors,
                                interface_identity
                            ),
                            object.name
                        ),
                        object.span,
                    ));
                };
                if package
                    .projection
                    .item(&interface_identity.namespace, &interface_identity.name)
                    .is_none()
                {
                    for (obligation, requirement) in [
                        (AutoTraitObligation::Send, "`Send`"),
                        (AutoTraitObligation::Sync, "`Sync`"),
                    ] {
                        if let Some(field) = effective_object_fields(package, object)
                            .into_iter()
                            .find(|field| {
                                !field.is_static
                                    && !value_type_satisfies_auto_trait(
                                        package,
                                        &field.value_type,
                                        obligation,
                                    )
                            })
                        {
                            return Err(failure(
                                &field.unit.source,
                                "T0122",
                                format!(
                                    "class `{}` cannot implement authored interface `{}` because field `{}` does not satisfy the {requirement} transfer obligation",
                                    object.name, resolved_interface.name, field.name
                                ),
                                field.span,
                            ));
                        }
                    }
                }
                if let Some(crate::rust_interop::projection::ProjectedKind::Interface(projected)) =
                    package
                        .projection
                        .item(&interface_identity.namespace, &interface_identity.name)
                        .map(|item| &item.kind)
                {
                    match (
                        projected.associated_type.as_ref(),
                        interface_identity.application.as_deref(),
                    ) {
                        (Some(_), None) => {
                            return Err(failure(
                                &declaration_unit.source,
                                "T0127",
                                format!(
                                    "projected interface `{}` requires all associated types to be closed",
                                    resolved_interface.name
                                ),
                                object.span,
                            ));
                        }
                        (None, Some(_)) => {
                            return Err(failure(
                                &declaration_unit.source,
                                "T0127",
                                format!(
                                    "interface `{}` does not declare a projectable associated type",
                                    resolved_interface.name
                                ),
                                object.span,
                            ));
                        }
                        (Some(associated), Some(application)) => {
                            destination_projected_type(package, application).map_err(|reason| {
                                failure(
                                    &declaration_unit.source,
                                    "T0127",
                                    format!(
                                        "associated type `{application}` for projected interface `{}` is not representable: {reason}",
                                        resolved_interface.name
                                    ),
                                    object.span,
                                )
                            })?;
                            for bound in &associated.bounds {
                                let satisfied = if bound.ends_with("::Send") {
                                    value_type_satisfies_auto_trait(
                                        package,
                                        application,
                                        AutoTraitObligation::Send,
                                    )
                                } else if bound.ends_with("::Sync") {
                                    value_type_satisfies_auto_trait(
                                        package,
                                        application,
                                        AutoTraitObligation::Sync,
                                    )
                                } else if bound.ends_with("::Clone") {
                                    let resources = package
                                        .units
                                        .iter()
                                        .flat_map(|unit| &unit.descriptors)
                                        .filter(|descriptor| descriptor.resource_owning)
                                        .map(|descriptor| descriptor.identity.qualified())
                                        .collect::<BTreeSet<_>>();
                                    !value_type_contains_nonclone_foreign(package, application)
                                        && !value_type_owns_resource(application, &resources)
                                } else if bound == "'static" {
                                    true
                                } else {
                                    let required = package.projection.dependencies.iter().find_map(
                                        |dependency| {
                                            dependency.items.iter().find(|item| {
                                                item.rust_path == *bound
                                                    && matches!(
                                                        &item.kind,
                                                        crate::rust_interop::projection::ProjectedKind::Interface(
                                                            interface
                                                        ) if interface.associated_type.is_none()
                                                    )
                                            })
                                        },
                                    );
                                    match (required, application) {
                                        (Some(required), ValueType::Object(actual)) => {
                                            let objects = package
                                                .units
                                                .iter()
                                                .flat_map(|unit| unit.descriptors.iter().cloned())
                                                .collect::<Vec<_>>();
                                            super::types::object_types_compatible(
                                                &objects,
                                                &ObjectIdentity::new(
                                                    &required.namespace,
                                                    &required.name,
                                                ),
                                                actual,
                                            )
                                        }
                                        _ => false,
                                    }
                                };
                                if !satisfied {
                                    return Err(failure(
                                        &declaration_unit.source,
                                        "T0127",
                                        format!(
                                            "associated type `{application}` does not satisfy projected bound `{bound}`"
                                        ),
                                        object.span,
                                    ));
                                }
                            }
                        }
                        (None, None) => {}
                    }
                    for (required, obligation, requirement) in [
                        (projected.send, AutoTraitObligation::Send, "`Send`"),
                        (projected.sync, AutoTraitObligation::Sync, "`Sync`"),
                    ] {
                        if required
                            && let Some(field) = effective_object_fields(package, object)
                                .into_iter()
                                .find(|field| {
                                    !field.is_static
                                        && !value_type_satisfies_auto_trait(
                                            package,
                                            &field.value_type,
                                            obligation,
                                        )
                                })
                        {
                            return Err(failure(
                                &field.unit.source,
                                "T0122",
                                format!(
                                    "class `{}` cannot implement `{}` because field `{}` does not satisfy the projected {requirement} obligation",
                                    object.name, resolved_interface.name, field.name
                                ),
                                field.span,
                            ));
                        }
                    }
                }
                if package
                    .projection
                    .item(&resolved_interface.namespace, &resolved_interface.name)
                    .and_then(|item| match &item.kind {
                        crate::rust_interop::projection::ProjectedKind::Interface(projected) => {
                            Some(projected.requires_drop)
                        }
                        _ => None,
                    })
                    == Some(true)
                    && implementation("destruct", false, false).is_none()
                {
                    return Err(failure(
                        &declaration_unit.source,
                        "T0123",
                        format!(
                            "class `{}` must declare `consuming destruct` to implement projected interface `{}` because it requires canonical Rust `Drop`",
                            object.name, resolved_interface.name
                        ),
                        object.span,
                    ));
                }
                if object.resource_owning
                    && package
                        .projection
                        .item(&resolved_interface.namespace, &resolved_interface.name)
                        .and_then(|item| match &item.kind {
                            crate::rust_interop::projection::ProjectedKind::Interface(
                                projected,
                            ) => projected.methods.iter().find(|method| {
                                method.function.is_async
                                    && !method.function.receiver.is_some_and(
                                        crate::rust_interop::projection::Receiver::consumes,
                                    )
                            }),
                            _ => None,
                        })
                        .is_some()
                {
                    return Err(failure(
                        &declaration_unit.source,
                        "T0124",
                        format!(
                            "resource-owning class `{}` cannot implement projected asynchronous borrowed receiver `{}` because cancellation cleanup cannot be separated from the ended Rust borrow",
                            object.name, resolved_interface.name
                        ),
                        object.span,
                    ));
                }
                let projected_async = package
                    .projection
                    .item(&resolved_interface.namespace, &resolved_interface.name)
                    .is_some_and(|item| {
                        matches!(
                            &item.kind,
                            crate::rust_interop::projection::ProjectedKind::Interface(projected)
                                if projected.methods.iter().any(|method| method.function.is_async)
                        )
                    });
                let has_async_entry = package
                    .units
                    .iter()
                    .flat_map(|unit| &unit.functions)
                    .any(|function| function.name == "main" && function.is_async);
                if projected_async && !has_async_entry {
                    return Err(failure(
                        &declaration_unit.source,
                        "T0125",
                        format!(
                            "class `{}` cannot implement projected asynchronous interface `{}` without an asynchronous `main` runtime context",
                            object.name, resolved_interface.name
                        ),
                        object.span,
                    ));
                }
                if resolved_interface.identity == "/core/errors::throwable" {
                    let has_message =
                        effective_object_fields(package, object)
                            .into_iter()
                            .any(|field| {
                                !field.is_static
                                    && field.name == "message"
                                    && field.value_type == ValueType::Scalar(ScalarType::String)
                            });
                    if !has_message {
                        return Err(failure(
                            &declaration_unit.source,
                            "T0062",
                            format!(
                                "class `{}` must provide a `message string` field to implement `throwable`",
                                object.name
                            ),
                            object.span,
                        ));
                    }
                    let Some(render) = implementation("render", false, false) else {
                        return Err(failure(
                            &declaration_unit.source,
                            "T0062",
                            format!(
                                "class `{}` does not implement interface member `throwable.render`",
                                object.name
                            ),
                            object.span,
                        ));
                    };
                    let required_render = FunctionContract {
                        name: "render".to_owned(),
                        generic_parameters: Vec::new(),
                        span: object.span,
                        owner: Some("/core/errors::throwable".to_owned()),
                        owner_identity: Some(ObjectIdentity::new("/core/errors", "throwable")),
                        is_anonymous: false,
                        projected_provided: false,
                        captures: Vec::new(),
                        parameters: Vec::new(),
                        is_static: false,
                        static_class_result: StaticClassResult::Declared,
                        return_type: Some(ValueType::Scalar(ScalarType::String)),
                        exported: true,
                        thrown_types: Vec::new(),
                        escaping_throwables: BTreeSet::new(),
                        task_transferability: TaskTransferability::Transferable,
                        async_result_lenders: None,
                        async_writer_lenders: Vec::new(),
                        execution_requirements: crate::execution::ExecutionRequirements::default(),
                        throws: false,
                        is_async: false,
                        is_unsafe: false,
                        written_invocation_mode: InvocationMode::Shared,
                        exact_invocation_mode: InvocationMode::Shared,
                    };
                    if let Some(mismatch) =
                        implementation_mismatch(package, &required_render, render)
                    {
                        return Err(interface_implementation_failure(
                            package,
                            render.span,
                            format!(
                                "class `{}` implements `throwable.render` with an incompatible signature: {mismatch}",
                                object.name
                            ),
                        ));
                    }
                    interface_slots.record(
                        render,
                        &required_render,
                        object,
                        declaration_unit,
                        "throwable",
                    );
                    continue;
                }
                let interface_unit = package
                    .units
                    .iter()
                    .find(|candidate| {
                        candidate.namespace == resolved_interface.namespace
                            && candidate.descriptors.iter().any(|candidate| {
                                candidate.identity.base() == interface_identity.base()
                                    && candidate.kind == ObjectKind::Interface
                            })
                    })
                    .expect("resolved interface must have a semantic declaration");
                let interface = interface_unit
                    .descriptors
                    .iter()
                    .find(|candidate| candidate.identity.base() == interface_identity.base())
                    .expect("resolved interface must have an object contract");
                let mut pending = vec![interface_identity.clone()];
                let mut visited = BTreeSet::new();
                let mut requirements = Vec::new();
                while let Some(identity) = pending.pop() {
                    if !visited.insert(identity.clone()) {
                        continue;
                    }
                    let Some(owner_unit) = package.units.iter().find(|candidate| {
                        candidate.namespace == identity.namespace
                            && candidate.descriptors.iter().any(|descriptor| {
                                descriptor.kind == ObjectKind::Interface
                                    && descriptor.identity.base() == identity.base()
                            })
                    }) else {
                        continue;
                    };
                    let Some(owner) = owner_unit.descriptors.iter().find(|descriptor| {
                        descriptor.kind == ObjectKind::Interface
                            && descriptor.identity.base() == identity.base()
                    }) else {
                        continue;
                    };
                    let substitutions = owner
                        .generic_parameters
                        .iter()
                        .zip(&identity.type_arguments)
                        .map(|(parameter, argument)| (parameter.name.clone(), argument.clone()))
                        .collect::<BTreeMap<_, _>>();
                    for method in owner_unit
                        .functions
                        .iter()
                        .filter(|method| method.owner_identity.as_ref() == Some(&owner.identity))
                    {
                        let mut requirement =
                            bind_projected_requirement(method, identity.application.as_deref());
                        requirement.substitute_source_signature(&substitutions);
                        requirements.push(requirement);
                    }
                    pending.extend(owner.interfaces.iter().map(|inherited| {
                        let mut inherited = inherited.clone();
                        for argument in &mut inherited.type_arguments {
                            *argument = substitute_value_type(argument, &substitutions);
                        }
                        inherited
                    }));
                }
                for required in &requirements {
                    let Some(actual) =
                        implementation(&required.name, required.is_static, required.is_unsafe)
                    else {
                        if implementation(&required.name, required.is_static, !required.is_unsafe)
                            .is_some()
                        {
                            return Err(failure(
                                &declaration_unit.source,
                                "T0131",
                                format!(
                                    "class `{}` implements `{}.{}` with the opposite safety contract",
                                    object.name, interface.name, required.name
                                ),
                                object.span,
                            ));
                        }
                        if required.projected_provided
                            || package
                                .projection
                                .interface_method(
                                    &interface.identity.namespace,
                                    &interface.identity.name,
                                    &required.name,
                                )
                                .is_some_and(|method| method.provided)
                        {
                            continue;
                        }
                        return Err(failure(
                            &declaration_unit.source,
                            "T0062",
                            format!(
                                "class `{}` does not implement interface member `{}.{}`",
                                object.name, interface.name, required.name
                            ),
                            object.span,
                        ));
                    };
                    if required.projected_provided
                        && let Some(reason) = crate::rust_interop::projection::bound_operation(
                            package.projection.bind_native_method(
                                &interface.identity.namespace,
                                &interface.identity.name,
                                None,
                                &required.name,
                                required.is_static,
                                required.is_unsafe,
                            ),
                        )
                        .and_then(|method| {
                            if method.parameters.iter().any(|parameter| parameter.borrowed) {
                                Some("borrowed parameters are deferred")
                            } else if method.error.is_some() {
                                Some("Result-returning methods are deferred")
                            } else if method.result.contains_borrowed_result() {
                                Some("borrowed results require native default implementation")
                            } else {
                                None
                            }
                        })
                    {
                        return Err(interface_implementation_failure(
                            package,
                            actual.span,
                            format!(
                                "provided member `{}.{}` cannot be overridden: {reason}",
                                interface.name, required.name
                            ),
                        ));
                    }
                    if let Some(mismatch) = implementation_mismatch(package, required, actual) {
                        return Err(interface_implementation_failure(
                            package,
                            actual.span,
                            format!(
                                "class `{}` implements `{}.{}` with an incompatible signature: {mismatch}",
                                object.name, interface.name, required.name
                            ),
                        ));
                    }
                    interface_slots.record(
                        actual,
                        required,
                        object,
                        declaration_unit,
                        &interface.name,
                    );
                }
            }

            if object.traits.is_empty() {
                continue;
            }
            let own_methods = declaration_unit
                .functions
                .iter()
                .filter(|method| method.owner_identity.as_ref() == Some(&object.identity))
                .map(|method| method.name.as_str())
                .collect::<BTreeSet<_>>();
            let own_fields = object
                .fields
                .iter()
                .map(|field| field.name.as_str())
                .collect::<BTreeSet<_>>();
            let mut providers = BTreeMap::<&str, Vec<&str>>::new();
            for trait_name in &object.traits {
                let used_trait = declaration_unit
                    .descriptors
                    .iter()
                    .find(|candidate| candidate.identity == *trait_name)
                    .expect("object-kind validation must resolve used traits");
                for method in declaration_unit
                    .functions
                    .iter()
                    .filter(|method| method.owner.as_deref() == Some(&used_trait.name))
                {
                    providers
                        .entry(method.name.as_str())
                        .or_default()
                        .push(used_trait.name.as_str());
                }
                for field in &used_trait.fields {
                    providers
                        .entry(field.name.as_str())
                        .or_default()
                        .push(used_trait.name.as_str());
                }
            }
            if let Some((member, traits)) = providers.iter().find(|(member, traits)| {
                traits.len() > 1
                    && !own_methods.contains(**member)
                    && !own_fields.contains(**member)
            }) {
                return Err(failure(
                    &declaration_unit.source,
                    "T0063",
                    format!(
                        "class `{}` inherits conflicting member `{member}` from traits {}",
                        object.name,
                        traits.join(", ")
                    ),
                    object.span,
                ));
            }
        }
    }
    Ok(interface_slots)
}

fn validate_none_field_default(
    unit: &SemanticUnit,
    field: &ObjectField,
    initializer: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    let mut literal = initializer;
    while literal.kind == SyntaxKind::GroupExpression
        && let [inner] = literal.children.as_slice()
    {
        literal = inner;
    }
    if matches!(literal.kind, SyntaxKind::Name | SyntaxKind::Literal)
        && infer_value_type(unit, literal, &unit.typed_bindings)?
            == Some(ValueType::Scalar(ScalarType::None))
        && !matches!(
            field.value_type,
            ValueType::Optional(_) | ValueType::Scalar(ScalarType::None)
        )
    {
        return Err(failure(
            &unit.source,
            "T0012",
            "a `none` default requires an optional field type",
            initializer.span,
        ));
    }
    Ok(())
}

fn validate_field_default(
    unit: &SemanticUnit,
    field: &ObjectField,
    initializer: &SyntaxNode,
) -> Result<(), SemanticFailure> {
    validate_none_field_default(unit, field, initializer)?;
    let context = format!("class field {}", field.name);
    if contextual_collection_constructor_matches(
        unit,
        initializer,
        &field.value_type,
        &unit.typed_bindings,
    ) {
        return validate_collection_constructor_value(
            unit,
            initializer,
            &field.value_type,
            &context,
            &unit.typed_bindings,
        );
    }
    let actual = infer_value_type(unit, initializer, &unit.typed_bindings)?.ok_or_else(|| {
        failure(
            &unit.source,
            "T0060",
            format!("{context} initializer type cannot be inferred"),
            initializer.span,
        )
    })?;
    if actual == ValueType::Scalar(ScalarType::None)
        && field.value_type == ValueType::Scalar(ScalarType::None)
    {
        return Ok(());
    }
    validate_value_destination(
        unit,
        &context,
        &field.value_type,
        &actual,
        initializer,
        "T0060",
    )
}

pub(super) fn validate_class_field_initializers(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    for object in package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .filter(|object| object.kind == ObjectKind::Class)
    {
        if object.identity.native_projection.is_some()
            || package
                .projection
                .native_record(&object.identity.namespace, &object.identity.name)
                .is_some()
        {
            continue;
        }
        for effective in effective_object_fields(package, object) {
            let field = effective.field;
            if effective.unit.bundled
                && effective.unit.namespace.starts_with("/deps/")
                && field.is_static
            {
                // Native associated constants are initialized by the producer's
                // storage; there is no Terrane initializer expression to validate.
                continue;
            }
            if let Some(initializer_span) = field.initializer_span {
                let initializer = find_node_by_span(&effective.unit.tree.root, initializer_span)
                    .ok_or_else(|| {
                        failure(
                            &effective.unit.source,
                            "T0060",
                            "class field initializer is unavailable",
                            field.span,
                        )
                    })?;
                validate_field_default(effective.unit, field, initializer)?;
                continue;
            }
            if super::bindings::declaration_is_constant(package, field.span)
                && package
                    .projection
                    .constant_for_native(
                        &object.identity.namespace,
                        &object.identity.name,
                        object.identity.native_projection.as_deref(),
                        &field.name,
                    )
                    .is_some()
            {
                continue;
            }
            if canonical_default(&field.value_type).is_some()
                || matches!(
                    field.value_type,
                    ValueType::PlatformStreamHandle
                        | ValueType::PlatformResourceHandle
                        | ValueType::FilesystemAuthority
                )
            {
                continue;
            }
            if field.required {
                continue;
            }
            return Err(failure(
                &effective.unit.source,
                "T0061",
                format!(
                    "class field `{}` contributed to `{}` has no canonical default and requires an initializer",
                    field.name, object.name
                ),
                field.span,
            ));
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "receiver-consumption inference keeps its source-ownership helpers scoped to one fixed-point pass"
)]
pub(super) fn infer_receiver_consumption(package: &mut SemanticPackage) {
    fn owns_resource(package: &SemanticPackage, value_type: &ValueType) -> bool {
        match value_type {
            ValueType::PlatformStreamHandle
            | ValueType::PlatformResourceHandle
            | ValueType::PlatformTemporaryPath => true,
            ValueType::Object(name) => resolved_object_span(package, name)
                .and_then(|span| {
                    package
                        .units
                        .iter()
                        .flat_map(|candidate| &candidate.descriptors)
                        .find(|object| object.span == span)
                })
                .is_some_and(|object| object.resource_owning),
            _ => false,
        }
    }
    fn receiver_resource_expression(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        contract: &FunctionContract,
        expression: &SyntaxNode,
    ) -> bool {
        if expression.kind == SyntaxKind::Name && node_text(&unit.source, expression) == "this" {
            return contract.owner.as_deref().is_some_and(|owner| {
                unit.descriptors
                    .iter()
                    .find(|object| object.name == owner)
                    .is_some_and(|object| object.resource_owning)
            });
        }
        let [receiver, member] = expression.children.as_slice() else {
            return expression
                .children
                .iter()
                .any(|child| receiver_resource_expression(package, unit, contract, child));
        };
        if expression.kind != SyntaxKind::MemberExpression
            || receiver.kind != SyntaxKind::Name
            || node_text(&unit.source, receiver) != "this"
        {
            return false;
        }
        contract.owner.as_deref().is_some_and(|owner| {
            unit.descriptors
                .iter()
                .find(|object| object.name == owner)
                .and_then(|object| {
                    object
                        .fields
                        .iter()
                        .find(|field| field.name == node_text(&unit.source, member))
                })
                .is_some_and(|field| owns_resource(package, &field.value_type))
        })
    }

    fn callable_parameters<'a>(
        package: &'a SemanticPackage,
        unit: &'a SemanticUnit,
        call: &SyntaxNode,
    ) -> Option<&'a [ParameterContract]> {
        let callee = call.children.first()?;
        if callee.kind != SyntaxKind::Name {
            return None;
        }
        let symbol =
            package.resolve_name_at(unit, callee.span.start, node_text(&unit.source, callee))?;
        let declaration = symbol.declaration_span?;
        if symbol.kind == SymbolKind::Class {
            let object = package
                .units
                .iter()
                .flat_map(|candidate| &candidate.descriptors)
                .find(|object| object.span == declaration)?;
            return package
                .units
                .iter()
                .flat_map(|candidate| &candidate.functions)
                .find(|function| {
                    function.owner_identity.as_ref() == Some(&object.identity)
                        && function.name == "construct"
                })
                .map(|function| function.parameters.as_slice());
        }
        package
            .units
            .iter()
            .flat_map(|candidate| &candidate.functions)
            .find(|function| function.span == declaration)
            .map(|function| function.parameters.as_slice())
    }

    fn node_consumes_receiver(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        contract: &FunctionContract,
        node: &SyntaxNode,
    ) -> bool {
        if node.kind == SyntaxKind::CallExpression {
            let Some(callee) = node.children.first() else {
                return false;
            };
            let arguments = node
                .children
                .get(1)
                .map_or(&[][..], |arguments| arguments.children.as_slice());
            if callee.kind == SyntaxKind::Name {
                let identity = package
                    .resolve_name_at(unit, callee.span.start, node_text(&unit.source, callee))
                    .map(Symbol::compiler_identity);
                if matches!(
                    identity,
                    Some("intrinsic:streams::close" | "intrinsic:streams::release")
                ) && arguments
                    .first()
                    .and_then(|argument| argument.children.last())
                    .is_some_and(|argument| {
                        receiver_resource_expression(package, unit, contract, argument)
                    })
                {
                    return true;
                }
                if let Some(parameters) = callable_parameters(package, unit, node)
                    && arguments
                        .iter()
                        .zip(parameters)
                        .any(|(argument, parameter)| {
                            argument.children.last().is_some_and(|argument| {
                                parameter
                                    .value_type
                                    .as_ref()
                                    .is_some_and(|value_type| owns_resource(package, value_type))
                                    && receiver_resource_expression(
                                        package, unit, contract, argument,
                                    )
                            })
                        })
                {
                    return true;
                }
            } else if callee.kind == SyntaxKind::MemberExpression
                && let [receiver, member] = callee.children.as_slice()
                && let Ok(Some(receiver_type)) =
                    infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
                && super::diagnostics::member_invocation_mode_at(
                    package,
                    unit,
                    receiver,
                    &receiver_type,
                    node_text(&unit.source, member),
                ) == InvocationMode::Consuming
                && receiver_resource_expression(package, unit, contract, receiver)
            {
                return true;
            }
        }
        node.children
            .iter()
            .any(|child| node_consumes_receiver(package, unit, contract, child))
    }

    loop {
        let mut newly_consuming = BTreeSet::new();
        for unit in &package.units {
            for contract in &unit.functions {
                if contract.exact_invocation_mode != InvocationMode::Consuming
                    && contract.owner.is_some()
                    && find_node_by_span(&unit.tree.root, contract.span)
                        .is_some_and(|node| node_consumes_receiver(package, unit, contract, node))
                {
                    newly_consuming.insert((
                        contract.span.file,
                        contract.span.start,
                        contract.span.end,
                    ));
                }
            }
        }
        if newly_consuming.is_empty() {
            break;
        }
        for unit in &mut package.units {
            for contract in &mut unit.functions {
                if newly_consuming.contains(&(
                    contract.span.file,
                    contract.span.start,
                    contract.span.end,
                )) {
                    contract.exact_invocation_mode = InvocationMode::Consuming;
                }
            }
        }
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "invocation-mode inference and conformance validation form one fixed-point pass"
)]
pub(super) fn infer_and_validate_invocation_modes(
    package: &mut SemanticPackage,
) -> Result<(), SemanticFailure> {
    fn root_name(node: &SyntaxNode) -> Option<&SyntaxNode> {
        match node.kind {
            SyntaxKind::Name => Some(node),
            SyntaxKind::MemberExpression
            | SyntaxKind::IndexExpression
            | SyntaxKind::GroupExpression => node.children.first().and_then(root_name),
            _ => None,
        }
    }

    fn tracked_receiver(
        unit: &SemanticUnit,
        contract: &FunctionContract,
        node: &SyntaxNode,
    ) -> bool {
        root_name(node).is_some_and(|root| {
            let name = node_text(&unit.source, root);
            let tracked = name == "this" || contract.captures.iter().any(|capture| capture == name);
            // Mutating a checked shared payload does not replace the captured
            // ownership handle. Only a write to the handle itself needs FnMut.
            tracked
                && !(node.kind != SyntaxKind::Name
                    && matches!(
                        infer_value_type(unit, root, &unit.typed_bindings),
                        Ok(Some(ValueType::SharedReference(_)))
                    ))
        })
    }

    fn call_mode(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        contract: &FunctionContract,
        call: &SyntaxNode,
    ) -> InvocationMode {
        let Some(callee) = call.children.first() else {
            return InvocationMode::Shared;
        };
        if callee.kind == SyntaxKind::Name
            && tracked_receiver(unit, contract, callee)
            && let Ok(Some(
                ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects),
            )) = infer_value_type(unit, callee, &unit.typed_bindings)
        {
            return effects.modes.written;
        }
        let Some((receiver, receiver_type, member_name)) =
            super::diagnostics::typed_member_call(unit, callee)
        else {
            return InvocationMode::Shared;
        };
        if !tracked_receiver(unit, contract, receiver) {
            return InvocationMode::Shared;
        }
        if root_name(receiver).is_some_and(|root| {
            matches!(
                infer_value_type(unit, root, &unit.typed_bindings),
                Ok(Some(ValueType::SharedReference(_)))
            )
        }) {
            return InvocationMode::Shared;
        }
        super::diagnostics::member_invocation_mode_at(
            package,
            unit,
            receiver,
            &receiver_type,
            &member_name,
        )
    }

    fn required_mode(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        contract: &FunctionContract,
        node: &SyntaxNode,
    ) -> InvocationMode {
        if node.span != contract.span
            && matches!(
                node.kind,
                SyntaxKind::FunctionDeclaration | SyntaxKind::AnonymousFunction
            )
        {
            return InvocationMode::Shared;
        }
        let local = match node.kind {
            SyntaxKind::Assignment | SyntaxKind::PostfixExpression
                if node
                    .children
                    .first()
                    .is_some_and(|target| tracked_receiver(unit, contract, target)) =>
            {
                InvocationMode::Mutable
            }
            SyntaxKind::UnaryExpression
                if unary_operator_text(unit, node).as_deref() == Some("move")
                    && node
                        .children
                        .last()
                        .is_some_and(|target| tracked_receiver(unit, contract, target)) =>
            {
                // Moving an optional receiver field is a `mem::take` operation:
                // it leaves `none` behind, so an ordinary mutable close/reset
                // method need not consume the enclosing object.
                if node
                    .children
                    .last()
                    .and_then(|target| infer_value_type(unit, target, &unit.typed_bindings).ok())
                    .is_some_and(|value_type| matches!(value_type, Some(ValueType::Optional(_))))
                {
                    InvocationMode::Mutable
                } else {
                    InvocationMode::Consuming
                }
            }
            SyntaxKind::CallExpression => call_mode(package, unit, contract, node),
            _ => InvocationMode::Shared,
        };
        node.children.iter().fold(local, |mode, child| {
            mode.max(required_mode(package, unit, contract, child))
        })
    }

    let inferred = package
        .units
        .iter()
        .flat_map(|unit| {
            unit.functions.iter().filter_map(|contract| {
                find_node_by_span(&unit.tree.root, contract.span).map(|node| {
                    (
                        span_key(contract.span),
                        contract
                            .exact_invocation_mode
                            .max(required_mode(package, unit, contract, node)),
                    )
                })
            })
        })
        .collect::<BTreeMap<_, _>>();

    let mut invalid_contract = None;
    'contracts: for unit in &mut package.units {
        for contract in &mut unit.functions {
            if let Some(mode) = inferred.get(&span_key(contract.span)) {
                contract.exact_invocation_mode = *mode;
            }
            if !contract
                .written_invocation_mode
                .accepts(contract.exact_invocation_mode)
            {
                let required = contract.exact_invocation_mode.reflection_name();
                invalid_contract = Some((
                    contract.span,
                    format!(
                        "callable `{}` requires {required} invocation because its body uses {required} access; declare `{}function`",
                        contract.name,
                        contract.exact_invocation_mode.source_prefix()
                    ),
                ));
                break 'contracts;
            }
        }
    }
    if let Some((span, message)) = invalid_contract {
        let source = &package
            .units
            .iter()
            .find(|unit| unit.source.id() == span.file)
            .expect("callable declaration has an owning source")
            .source;
        return Err(failure(source, "T0120", message, span));
    }
    let binding_modes = package
        .units
        .iter()
        .enumerate()
        .flat_map(|(unit_index, unit)| {
            unit.typed_bindings
                .iter()
                .enumerate()
                .filter_map(move |(binding_index, binding)| {
                    let node = find_node_by_span(&unit.tree.root, binding.span)?;
                    let value = node.children.last()?;
                    let actual = infer_value_type(unit, value, &unit.typed_bindings).ok()??;
                    match actual {
                        ValueType::Function(_, _, effects)
                        | ValueType::AsyncFunction(_, _, _, effects) => {
                            Some((unit_index, binding_index, effects.modes.exact))
                        }
                        _ => None,
                    }
                })
        })
        .collect::<Vec<_>>();
    for (unit_index, binding_index, exact) in binding_modes {
        match &mut package.units[unit_index].typed_bindings[binding_index].value_type {
            ValueType::Function(_, _, effects) | ValueType::AsyncFunction(_, _, _, effects) => {
                effects.modes.exact = exact;
            }
            _ => {}
        }
    }
    Ok(())
}

fn open_interface_name(package: &SemanticPackage, value_type: &ValueType) -> Option<String> {
    match value_type {
        ValueType::Object(identity) => {
            if identity.application.is_none()
                && let Some(item) = package.projection.item(&identity.namespace, &identity.name)
                && matches!(
                    &item.kind,
                    crate::rust_interop::projection::ProjectedKind::Interface(interface)
                        if interface.associated_type.is_some()
                )
            {
                return Some(format!("projected interface `{}`", item.name));
            }
            let open = package
                .find_nominal_descriptor(identity, |descriptor| {
                    descriptor.kind == ObjectKind::Interface
                        && !descriptor.associated_types.is_empty()
                        && identity.type_arguments.len()
                            + usize::from(
                                identity.type_arguments.is_empty()
                                    && identity.application.is_some(),
                            )
                            < descriptor.generic_parameters.len()
                })
                .map(|descriptor| format!("interface `{}`", descriptor.name));
            open.or_else(|| {
                identity
                    .type_arguments
                    .iter()
                    .chain(identity.application.as_deref())
                    .chain(identity.additional_native_arguments())
                    .find_map(|argument| open_interface_name(package, argument))
            })
        }
        ValueType::Union(arms) => arms
            .iter()
            .find_map(|arm| open_interface_name(package, arm)),
        ValueType::Optional(inner) => open_interface_name(package, inner),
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
        | ValueType::SharedReference(item) => open_interface_name(package, item.value_type_ref()),
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => open_interface_name(package, key.value_type_ref())
            .or_else(|| open_interface_name(package, value.value_type_ref())),
        ValueType::Function(parameters, result, effects)
        | ValueType::AsyncFunction(parameters, result, _, effects) => parameters
            .iter()
            .find_map(|parameter| open_interface_name(package, parameter.value_type_ref()))
            .or_else(|| open_interface_name(package, result.value_type_ref()))
            .or_else(|| {
                effects
                    .upper_bound
                    .as_deref()
                    .and_then(|bound| open_interface_name(package, bound))
            }),
        _ => None,
    }
}

fn validate_closed_projected_types(package: &SemanticPackage) -> Result<(), SemanticFailure> {
    for unit in package
        .units
        .iter()
        .filter(|unit| !unit.namespace.starts_with("/deps/"))
    {
        for parameter in unit
            .local_functions()
            .flat_map(|function| &function.generic_parameters)
            .chain(
                unit.descriptors
                    .iter()
                    .flat_map(|descriptor| &descriptor.generic_parameters),
            )
            .filter(|parameter| parameter.span.file == unit.source.id())
        {
            if let Some(name) = parameter
                .bound
                .as_ref()
                .and_then(|bound| open_interface_name(package, &ValueType::Object(bound.clone())))
            {
                return Err(failure(
                    &unit.source,
                    "T0127",
                    format!(
                        "{name} in a type parameter bound requires all associated types to be closed"
                    ),
                    parameter.span,
                ));
            }
        }
        for field in unit
            .descriptors
            .iter()
            .flat_map(|object| &object.fields)
            .filter(|field| field.span.file == unit.source.id())
        {
            if let Some(name) = open_interface_name(package, &field.value_type) {
                return Err(failure(
                    &unit.source,
                    "T0127",
                    format!("{name} requires all associated types to be closed"),
                    field.span,
                ));
            }
        }
        for function in unit.local_functions() {
            let open = function
                .parameters
                .iter()
                .filter_map(|parameter| parameter.value_type.as_ref())
                .chain(function.return_type.as_ref())
                .chain(&function.thrown_types)
                .find_map(|value_type| open_interface_name(package, value_type));
            if let Some(name) = open {
                return Err(failure(
                    &unit.source,
                    "T0127",
                    format!("{name} requires all associated types to be closed"),
                    function.span,
                ));
            }
        }
    }
    Ok(())
}
pub(super) fn validate_closed_interface_bindings(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    for unit in package
        .units
        .iter()
        .filter(|unit| !unit.namespace.starts_with("/deps/"))
    {
        for binding in &unit.typed_bindings {
            if let Some(name) = open_interface_name(package, &binding.value_type) {
                return Err(failure(
                    &unit.source,
                    "T0127",
                    format!("{name} requires all associated types to be closed"),
                    binding.span,
                ));
            }
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "application materialization expands inherited identities and bound contracts atomically"
)]
fn materialize_projected_interface_applications(package: &mut SemanticPackage) {
    let projected_methods = package
        .units
        .iter()
        .flat_map(|unit| &unit.functions)
        .filter_map(|function| {
            function
                .owner_identity
                .as_ref()
                .filter(|owner| owner.namespace.starts_with("/deps/"))
                .map(|owner| (owner.clone(), function.clone()))
        })
        .fold(
            BTreeMap::<ObjectIdentity, Vec<FunctionContract>>::new(),
            |mut methods, (owner, function)| {
                methods.entry(owner).or_default().push(function);
                methods
            },
        );
    for unit in &mut package.units {
        for object in &mut unit.descriptors {
            let mut interface_index = 0;
            while interface_index < object.interfaces.len() {
                let interface_identity = object.interfaces[interface_index].clone();
                let supertraits = package
                    .projection
                    .item(&interface_identity.namespace, &interface_identity.name)
                    .and_then(|item| match &item.kind {
                        crate::rust_interop::projection::ProjectedKind::Interface(interface) => {
                            Some(interface.supertraits.clone())
                        }
                        _ => None,
                    })
                    .unwrap_or_default();
                for supertrait in supertraits {
                    let Some(item) = package
                        .projection
                        .dependencies
                        .iter()
                        .flat_map(|dependency| &dependency.items)
                        .find(|item| item.rust_path == supertrait.rust_path)
                    else {
                        continue;
                    };
                    let inherited = super::model::ObjectIdentityData {
                        namespace: item.namespace.clone(),
                        name: item.name.clone(),
                        is_unsafe: matches!(
                            &item.kind,
                            crate::rust_interop::projection::ProjectedKind::Interface(interface) if interface.is_unsafe
                        ),
                        type_arguments: interface_identity.type_arguments.clone(),
                        type_arguments_key: interface_identity.type_arguments_key.clone(),
                        application: interface_identity.application.clone(),
                        application_key: interface_identity.application_key.clone(),
                        native_projection: interface_identity.native_projection.clone(),
                        native_arguments: interface_identity.native_arguments.clone(),
                        native_parameters: interface_identity.native_parameters.clone(),
                        native_arguments_key: interface_identity.native_arguments_key.clone(),
                    }.into();
                    if !object.interfaces.contains(&inherited) {
                        object.interfaces.push(inherited);
                    }
                }
                interface_index += 1;
            }
        }
    }
    let applications = package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .flat_map(|object| &object.interfaces)
        .filter(|identity| identity.application.is_some())
        .cloned()
        .collect::<BTreeSet<_>>();
    for identity in applications {
        let Some(application) = identity.application.as_deref() else {
            continue;
        };
        let inherited_interfaces = package
            .projection
            .item(&identity.namespace, &identity.name)
            .and_then(|item| match &item.kind {
                crate::rust_interop::projection::ProjectedKind::Interface(interface) => {
                    Some(interface)
                }
                _ => None,
            })
            .into_iter()
            .flat_map(|interface| &interface.supertraits)
            .map(|supertrait| super::model::ObjectIdentityData {
                namespace: supertrait.namespace.clone(),
                name: supertrait.name.clone(),
                is_unsafe: package
                    .projection
                    .item(&supertrait.namespace, &supertrait.name)
                    .is_some_and(|item| {
                        matches!(
                            &item.kind,
                            crate::rust_interop::projection::ProjectedKind::Interface(interface) if interface.is_unsafe
                        )
                    }),
                application: identity.application.clone(),
                application_key: identity.application_key.clone(),
                native_projection: identity.native_projection.clone(),
                native_arguments: identity.native_arguments.clone(),
                native_parameters: identity.native_parameters.clone(),
                native_arguments_key: identity.native_arguments_key.clone(),
                type_arguments: Vec::new(),
                type_arguments_key: None,
            }.into())
            .collect::<Vec<_>>();
        let projectable = package
            .projection
            .item(&identity.namespace, &identity.name)
            .is_some_and(|item| {
                matches!(
                    &item.kind,
                    crate::rust_interop::projection::ProjectedKind::Interface(interface)
                        if interface.associated_type.is_some()
                )
            });
        if !projectable {
            continue;
        }
        for unit in &mut package.units {
            if unit
                .descriptors
                .iter()
                .any(|candidate| candidate.identity == identity)
            {
                continue;
            }
            let base = identity.base();
            let Some(interface) = unit
                .descriptors
                .iter()
                .find(|candidate| {
                    candidate.identity == base && candidate.kind == ObjectKind::Interface
                })
                .cloned()
            else {
                continue;
            };
            let mut bound_interface = interface;
            bound_interface.identity = identity.clone();
            bound_interface.name = identity.to_string();
            for inherited in &inherited_interfaces {
                if !bound_interface.interfaces.contains(inherited) {
                    bound_interface.interfaces.push(inherited.clone());
                }
            }
            let methods = projected_methods
                .get(&base)
                .into_iter()
                .flatten()
                .map(|method| {
                    let mut method = bind_projected_requirement(method, Some(application));
                    method.owner = Some(identity.qualified());
                    method.owner_identity = Some(identity.clone());
                    method
                })
                .collect::<Vec<_>>();
            unit.descriptors.push(bound_interface);
            unit.functions.extend(methods);
        }
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Enum declarations publish their variants and nominal descriptor atomically"
)]
fn analyze_source_enums(
    unit: &SemanticUnit,
    aliases: &BTreeMap<String, ScalarType>,
) -> Result<(Vec<SourceEnumContract>, Vec<DescriptorContract>), SemanticFailure> {
    let mut result = Vec::new();
    let mut descriptors = Vec::new();
    for node in unit
        .tree
        .root
        .children
        .iter()
        .filter(|node| node.kind == SyntaxKind::EnumDeclaration)
    {
        let name_node = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Name)
            .ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0053",
                    "enum declaration requires a name",
                    node.span,
                )
            })?;
        let name = node_text(&unit.source, name_node).to_owned();
        let generic_parameters =
            super::generics::generic_parameters(unit, node, aliases, &BTreeMap::new())?;
        let mut variants = Vec::new();
        if let Some(block) = node
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
        {
            for variant in &block.children {
                let Some(variant_name) = variant
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::Name)
                else {
                    continue;
                };
                let mut payload = Vec::new();
                if let Some(list) = variant
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::ParameterList)
                {
                    for field in &list.children {
                        let Some(field_name) = field
                            .children
                            .iter()
                            .find(|child| child.kind == SyntaxKind::Name)
                        else {
                            continue;
                        };
                        let field_type = field
                            .children
                            .iter()
                            .find(|child| child.kind == SyntaxKind::TypeExpression)
                            .ok_or_else(|| {
                                failure(
                                    &unit.source,
                                    "T0001",
                                    "enum payload fields require a type",
                                    field.span,
                                )
                            })?;
                        super::types::validate_scalar_union_declaration(unit, field_type, aliases)?;
                        payload.push(SourceEnumField {
                            name: node_text(&unit.source, field_name).to_owned(),
                            span: field.span,
                            value_type: declared_value_type(unit, field_type, aliases)?,
                        });
                    }
                }
                variants.push(SourceEnumVariant {
                    name: node_text(&unit.source, variant_name).to_owned(),
                    span: variant.span,
                    payload,
                });
            }
        }
        descriptors.push(DescriptorContract {
            name: name.clone(),
            identity: ObjectIdentity::new(&unit.namespace, &name),
            span: node.span,
            kind: ObjectKind::Enum,
            generic_parameters,
            is_unsafe: false,
            resource_owning: false,
            builtin: None,
            categories: vec![TypeCategory::Value, TypeCategory::Object],
            operations: BTreeMap::new(),
            members: BTreeSet::new(),
            methods: BTreeSet::new(),
            invocation_only_methods: BTreeSet::new(),
            static_members: BTreeSet::new(),
            static_methods: BTreeSet::new(),
            base: None,
            interfaces: Vec::new(),
            traits: Vec::new(),
            fields: Vec::new(),
            associated_types: Vec::new(),
        });
        result.push(SourceEnumContract {
            identity: ObjectIdentity::new(&unit.namespace, &name),
            span: node.span,
            variants,
        });
    }
    Ok((result, descriptors))
}

fn prepare_source_enums(package: &mut SemanticPackage) -> Result<(), SemanticFailure> {
    for index in 0..package.units.len() {
        let (source_enums, enum_descriptors) = {
            let unit = &package.units[index];
            let alias_history = descriptor_construct_alias_history(package, unit);
            let aliases = visible_descriptor_aliases(&alias_history, unit.source.id(), 0);
            analyze_source_enums(unit, &aliases)?
        };
        package.units[index].descriptors.extend(enum_descriptors);
        package.units[index].source_enums =
            source_enums.into_iter().map(std::sync::Arc::new).collect();
    }
    let source_enum_registry = std::sync::Arc::<[std::sync::Arc<SourceEnumContract>]>::from(
        package
            .units
            .iter()
            .flat_map(|unit| unit.source_enums.iter().cloned())
            .collect::<Vec<_>>(),
    );
    for unit in &mut package.units {
        unit.source_enum_registry = source_enum_registry.clone();
    }
    Ok(())
}

fn materialize_imported_ancestor_contracts(package: &mut SemanticPackage) {
    let descriptors = package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .cloned()
        .collect::<Vec<_>>();
    let functions = package
        .units
        .iter()
        .flat_map(|unit| &unit.functions)
        .cloned()
        .collect::<Vec<_>>();
    for unit in &mut package.units {
        let mut pending = unit
            .descriptors
            .iter()
            .filter(|descriptor| descriptor.identity.namespace != unit.namespace)
            .flat_map(|descriptor| {
                descriptor
                    .base
                    .iter()
                    .chain(&descriptor.interfaces)
                    .chain(&descriptor.traits)
                    .cloned()
            })
            .collect::<Vec<_>>();
        let mut visited = unit
            .descriptors
            .iter()
            .map(|descriptor| descriptor.identity.base())
            .collect::<BTreeSet<_>>();
        let mut ancestors = Vec::new();
        while let Some(identity) = pending.pop() {
            let key = identity.base();
            if !visited.insert(key.clone()) {
                continue;
            }
            let Some(parent) = descriptors
                .iter()
                .find(|descriptor| descriptor.identity.base() == key)
            else {
                continue;
            };
            pending.extend(
                parent
                    .base
                    .iter()
                    .chain(&parent.interfaces)
                    .chain(&parent.traits)
                    .cloned(),
            );
            ancestors.push(parent.clone());
        }
        let ancestor_ids = ancestors
            .iter()
            .map(|descriptor| descriptor.identity.base())
            .collect::<BTreeSet<_>>();
        for method in functions.iter().filter(|method| {
            method
                .owner_identity
                .as_ref()
                .is_some_and(|owner| ancestor_ids.contains(&owner.base()))
        }) {
            if !unit.functions.iter().any(|existing| {
                existing.owner_identity == method.owner_identity && existing.span == method.span
            }) {
                unit.functions.push(method.clone());
            }
        }
        unit.descriptors.extend(ancestors);
    }
}

fn visible_descriptor_names(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> BTreeMap<String, ObjectIdentity> {
    package
        .namespaces
        .get(&unit.namespace)
        .into_iter()
        .flat_map(|namespace| &namespace.symbols)
        .filter(|(_, symbol)| {
            matches!(
                symbol.kind,
                SymbolKind::Class
                    | SymbolKind::Enum
                    | SymbolKind::Interface
                    | SymbolKind::Trait
                    | SymbolKind::ErrorObject
            )
        })
        .map(|(name, symbol)| {
            (
                name.clone(),
                ObjectIdentity::new(&symbol.namespace, &symbol.name)
                    .with_safety(name.starts_with("unsafe::")),
            )
        })
        .collect()
}

fn source_interface_arities(package: &SemanticPackage) -> BTreeMap<ObjectIdentity, usize> {
    // Imports are resolved, but a relation can precede the declaration it names
    // in package order. Index the written binders before constructing descriptors.
    package
        .units
        .iter()
        .filter(|unit| !unit.bundled || !unit.namespace.starts_with("/deps/"))
        .flat_map(|unit| {
            unit.tree.root.children.iter().filter_map(|node| {
                if node.kind != SyntaxKind::InterfaceDeclaration {
                    return None;
                }
                let parameters = node
                    .children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::TypeParameterList)?;
                if node.children.iter().any(|child| {
                    child.kind == SyntaxKind::Block
                        && child
                            .children
                            .iter()
                            .any(|member| member.kind == SyntaxKind::AssociatedTypeDeclaration)
                }) {
                    return None;
                }
                let name = declaration_name(node, &unit.source)?;
                let is_unsafe = node.children.iter().any(|child| {
                    child.kind == SyntaxKind::DeclarationQualifier
                        && node_text(&unit.source, child) == "unsafe"
                });
                Some((
                    ObjectIdentity::new(&unit.namespace, name).with_safety(is_unsafe),
                    parameters.children.len(),
                ))
            })
        })
        .collect()
}

pub(super) fn prepare_type_declarations(
    package: &mut SemanticPackage,
) -> Result<(), SemanticFailure> {
    let source_interfaces = source_interface_arities(package);
    for index in 0..package.units.len() {
        let descriptors = {
            let unit = &package.units[index];
            if unit.bundled && unit.namespace.starts_with("/deps/") {
                continue;
            }
            let alias_history = descriptor_construct_alias_history(package, unit);
            let visible_objects = visible_descriptor_names(package, unit);
            analyze_descriptor_contracts(
                unit,
                &alias_history,
                &visible_objects,
                &source_interfaces,
            )?
        };
        package.units[index].descriptors = descriptors;
    }
    validate_inheritance_cycles(package)?;
    super::source_associated::close_class_interfaces(package)?;
    prepare_source_enums(package)?;
    populate_object_aliases(package);
    for unit in &mut package.units {
        for object in &mut unit.descriptors {
            if package
                .projection
                .foreign_owns_resource(&object.identity.namespace, &object.identity.name)
            {
                object.resource_owning = true;
            }
        }
    }
    super::generic_recursion::validate_class_applications(package)?;
    super::finite_source_types::validate(package)?;
    for index in 0..package.units.len() {
        let unit = &package.units[index];
        if unit.bundled && unit.namespace.starts_with("/deps/") {
            continue;
        }
        let mut alias_history = descriptor_construct_alias_history(package, unit);
        let mut functions = Vec::new();
        collect_type_declarations(&package.identity, unit, &mut alias_history, &mut functions)?;
        for function in &mut functions {
            if function.owner.is_none() {
                continue;
            }
            if let Some(identity) = unit
                .descriptors
                .iter()
                .filter(|descriptor| {
                    descriptor.span.file == function.span.file
                        && descriptor.span.start <= function.span.start
                        && descriptor.span.end >= function.span.end
                })
                .min_by_key(|descriptor| descriptor.span.end - descriptor.span.start)
                .map(|descriptor| descriptor.identity.clone())
            {
                function.owner_identity = Some(identity);
            }
        }
        package.units[index].descriptor_aliases = alias_history;
        package.units[index].functions = functions;
    }
    super::generics::infer_error_bounds(package)?;
    validate_implemented_interfaces(package)?;
    materialize_imported_ancestor_contracts(package);
    validate_effective_field_method_collisions(package)?;
    for unit in &mut package.units {
        for descriptor in &mut unit.descriptors {
            if descriptor.kind == ObjectKind::Interface {
                descriptor.resource_owning |= unit.functions.iter().any(|method| {
                    method.owner_identity.as_ref() == Some(&descriptor.identity)
                        && method.written_invocation_mode == InvocationMode::Consuming
                });
            }
        }
    }
    propagate_resource_ownership(package)?;
    super::native_constructors::normalize_contracts(package)?;
    materialize_projected_interface_applications(package);
    populate_namespace_function_contracts(package);
    populate_function_aliases(package);
    populate_function_type_dependencies(package);
    refresh_source_descriptor_members(&mut package.units);
    package.index_descriptors();
    Ok(())
}

pub(super) fn analyze_types(
    package: &mut SemanticPackage,
) -> Result<InterfaceEffectSlots, SemanticFailure> {
    let target = crate::compilation_progress::owned_target(package.root.display());
    let stage = crate::compilation_progress::start("preparing type declarations", &target);
    validate_closed_projected_types(package)?;
    validate_descriptor_value_uses(package)?;
    stage.finish();

    let stage = crate::compilation_progress::start("inferring source types", &target);
    let pending_native_awaits = native_factories::has_candidates(package);
    if pending_native_awaits {
        for unit in &mut package.units {
            unit.pending_native_awaits = true;
        }
    }
    let bindings = crate::compilation_progress::start("inferring initial bindings", &target);
    link_imported_constants(package)?;
    collect_initial_typed_bindings(package)?;
    bindings.finish();
    let projected = crate::compilation_progress::start("inferring projected call results", &target);
    super::enums::validate_enum_constructions(package)?;
    populate_projected_call_result_types(package)?;
    projected.finish();
    let bindings = crate::compilation_progress::start("refreshing inferred bindings", &target);
    collect_initial_typed_bindings(package)?;
    bindings.finish();
    let native = crate::compilation_progress::start("normalizing native type contracts", &target);
    super::native_constructors::normalize_contracts(package)?;
    native.finish();
    let specialization =
        crate::compilation_progress::start("specializing projected results", &target);
    specialize_projected_results(package)?;
    if pending_native_awaits {
        for unit in &mut package.units {
            unit.pending_native_awaits = false;
        }
        rebuild_typed_bindings(package)?;
    }
    specialization.finish();
    let validation =
        crate::compilation_progress::start("validating source type contracts", &target);
    for unit in &package.units {
        validate_invocation_only_members(unit)?;
    }
    validate_resource_collection_types(package)?;
    infer_receiver_consumption(package);
    populate_closure_captures(package);
    infer_and_validate_invocation_modes(package)?;
    let interface_slots = validate_object_conformance(package)?;
    validation.finish();
    stage.finish();
    Ok(interface_slots)
}
pub(super) fn collect_initial_typed_bindings(
    package: &mut SemanticPackage,
) -> Result<(), SemanticFailure> {
    rebuild_typed_bindings(package)
}

pub(super) fn refresh_typed_bindings_after_effect_inference(
    package: &mut SemanticPackage,
) -> Result<(), SemanticFailure> {
    rebuild_typed_bindings(package)
}

fn rebuild_typed_bindings(package: &mut SemanticPackage) -> Result<(), SemanticFailure> {
    let enums = super::enums::resolve_enums(package);
    // Discard provisional projected results once. Subsequent passes consume only
    // the newly computed canonical reaching facts, not the previous analysis.
    for unit in &mut package.units {
        unit.flow_types.clear();
        unit.rust_storage_names.take();
    }
    let work = super::parallel::source_work(&package.units);
    let mut first_pass = true;
    loop {
        let mut changed = false;
        let results = super::parallel::map_ordered(package.units.iter(), work, |unit| {
            let matches = super::enums::MatchContext::new(package, unit, &enums);
            let mut bindings = Vec::new();
            let mut visible_bindings = Vec::new();
            collect_typed_bindings(
                unit,
                &matches,
                &unit.tree.root,
                &mut visible_bindings,
                &mut bindings,
                None,
            )
            .map(|()| bindings)
        });
        for (index, result) in results.into_iter().enumerate() {
            let bindings = result?;
            if bindings != package.units[index].typed_bindings {
                package.units[index].rust_storage_names.take();
                package.units[index].binding_index.take();
                package.units[index].typed_bindings = bindings;
                changed = true;
            }
        }
        if !changed && !first_pass {
            return Ok(());
        }
        // A loop-carried RHS may discover an earlier inferred declaration.
        // Declaration identities are source-owned; their finite reaching-type
        // alternatives grow through the same joins as the loop fixed point.
        link_program_global_types(package);
        super::scope_flow::validate_definite_assignment(package)?;
        first_pass = false;
    }
}

fn external_constant_reads(package: &SemanticPackage) -> BTreeMap<Span, Vec<Span>> {
    fn reads(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        node: &SyntaxNode,
        imports: &mut BTreeMap<Span, Vec<Span>>,
    ) {
        if matches!(
            node.kind,
            SyntaxKind::NamespaceDeclaration
                | SyntaxKind::ImportDeclaration
                | SyntaxKind::TypeExpression
        ) {
            return;
        }
        if node.kind == SyntaxKind::Name
            && let Some(symbol) =
                package.resolve_name_at(unit, node.span.start, node_text(&unit.source, node))
            && symbol.kind == SymbolKind::Binding
            && symbol.constant
            && !symbol.global
            && let Some(span) = symbol.declaration_span
            && span.file != unit.source.id()
        {
            imports.entry(span).or_default().push(node.span);
        }
        for (index, child) in node.children.iter().enumerate() {
            // Binding names and initializers may both be bare Name nodes.
            if node.kind == SyntaxKind::Binding && index + 1 == node.children.len()
                || !matches!(node.kind.child_field(index, child.kind), "name" | "member")
            {
                reads(package, unit, child, imports);
            }
        }
    }

    let mut imports = BTreeMap::new();
    if package.units.len() < 2
        || !package.namespaces.values().any(|namespace| {
            namespace.symbols.values().any(|symbol| {
                symbol.kind == SymbolKind::Binding
                    && symbol.constant
                    && symbol.declaration_span.is_some()
            })
        })
    {
        return imports;
    }
    for unit in &package.units {
        let imported = |symbol: &Symbol| {
            symbol.kind == SymbolKind::Binding
                && symbol.constant
                && symbol
                    .declaration_span
                    .is_some_and(|span| span.file != unit.source.id())
        };
        if package
            .namespaces
            .get(&unit.namespace)
            .is_some_and(|namespace| namespace.symbols.values().any(imported))
            || unit
                .scopes
                .iter()
                .any(|scope| scope.symbols.values().flatten().any(imported))
        {
            reads(package, unit, &unit.tree.root, &mut imports);
        }
    }
    imports
}

// A consumer's first binding can already call a method with a constant from
// another unit. Resolve those reads before worker-local inference, using the
// declaring unit's types, not the importer spelling or a same-named local.
fn link_imported_constants(package: &mut SemanticPackage) -> Result<(), SemanticFailure> {
    let imports = external_constant_reads(package);
    if imports.is_empty() {
        return Ok(());
    }
    let mut types = BTreeMap::<_, Vec<_>>::new();
    for unit in &package.units {
        let nodes = &unit.tree.root.children;
        let Some(last) = nodes
            .iter()
            .rposition(|node| imports.contains_key(&node.span))
        else {
            continue;
        };
        let mut bindings = Vec::new();
        for node in &nodes[..=last] {
            if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment) {
                analyze_binding_node(unit, node, &mut bindings, None)?;
            }
        }
        for binding in bindings {
            if let ValueType::Scalar(scalar) = binding.value_type
                && let Some(uses) = imports.get(&binding.span)
            {
                for &site in uses {
                    types
                        .entry(site.file)
                        .or_default()
                        .push((span_key(site), ValueType::Scalar(scalar)));
                }
            }
        }
    }
    for unit in &mut package.units {
        if let Some(additions) = types.remove(&unit.source.id()) {
            unit.selected_expression_types.extend(additions);
        }
    }
    Ok(())
}

fn link_program_global_types(package: &mut SemanticPackage) -> bool {
    if package.globals.is_empty() {
        return false;
    }
    let declarations = package
        .globals
        .values()
        .filter_map(|symbol| {
            let span = symbol.declaration_span?;
            let declaration_unit = package
                .units
                .iter()
                .find(|unit| unit.source.id() == span.file)?;
            let value_type = declaration_unit
                .typed_bindings
                .iter()
                .find(|binding| {
                    binding.name == symbol.name
                        && span.start <= binding.span.start
                        && binding.span.end <= span.end
                })?
                .value_type
                .clone();
            Some((symbol.name.clone(), value_type))
        })
        .collect::<Vec<_>>();
    let mut additions = Vec::new();
    for unit in &package.units {
        fn visit(
            package: &SemanticPackage,
            unit: &SemanticUnit,
            node: &SyntaxNode,
            declarations: &[(String, ValueType)],
            additions: &mut Vec<((u32, usize, usize), ValueType)>,
        ) {
            if node.kind == SyntaxKind::Name {
                let name = node_text(&unit.source, node);
                if package
                    .resolve_name_at(unit, node.span.start, name)
                    .is_some_and(|symbol| symbol.global)
                    && let Some((_, value_type)) =
                        declarations.iter().find(|(global, _)| global == name)
                {
                    additions.push((
                        (node.span.file, node.span.start, node.span.end),
                        value_type.clone(),
                    ));
                }
            }
            for child in &node.children {
                visit(package, unit, child, declarations, additions);
            }
        }
        visit(
            package,
            unit,
            &unit.tree.root,
            &declarations,
            &mut additions,
        );
    }
    let mut changed = false;
    for unit in &mut package.units {
        for (key, value_type) in additions
            .iter()
            .filter(|((file, _, _), _)| *file == unit.source.id())
        {
            if unit.selected_expression_types.get(key) != Some(value_type) {
                unit.selected_expression_types
                    .insert(*key, value_type.clone());
                changed = true;
            }
        }
    }
    changed
}
fn populate_projected_call_result_types(
    package: &mut SemanticPackage,
) -> Result<(), SemanticFailure> {
    let mut defer_unresolved_lenders = true;
    loop {
        let mut additions = Vec::new();
        let mut pending_lenders = false;
        for (unit_index, unit) in package.units.iter().enumerate() {
            collect_projected_call_result_types(
                package,
                unit,
                &unit.tree.root,
                unit_index,
                &mut additions,
                defer_unresolved_lenders,
                &mut pending_lenders,
            )?;
        }
        let mut changed = false;
        for (unit_index, key, value_type) in additions {
            let results = &mut package.units[unit_index].selected_expression_types;
            if results.get(&key) != Some(&value_type) {
                results.insert(key, value_type);
                changed = true;
            }
        }
        if !changed {
            if pending_lenders {
                // Stored receivers can depend on another call's result. Settle
                // those producer facts before diagnosing unresolved contracts.
                defer_unresolved_lenders = false;
                continue;
            }
            return Ok(());
        }
        rebuild_typed_bindings(package)?;
    }
}

fn projected_constructor_result(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    constructor: &crate::rust_interop::projection::ProjectedFunction,
) -> Result<Option<ValueType>, SemanticFailure> {
    let Some(arguments) = node.children.get(1) else {
        return Ok(None);
    };
    let mut substitutions = BTreeMap::new();
    let mut positional = 0;
    for argument in &arguments.children {
        let named = argument
            .children
            .first()
            .filter(|child| child.kind == SyntaxKind::Name && argument.children.len() > 1);
        let parameter = if let Some(name) = named {
            constructor
                .parameters
                .iter()
                .find(|parameter| parameter.name == node_text(&unit.source, name))
        } else {
            let parameter = constructor.parameters.get(positional);
            positional += 1;
            parameter
        };
        let Some(parameter) = parameter else {
            return Ok(None);
        };
        let value = argument.children.last().unwrap_or(argument);
        let Some(actual) = infer_value_type(unit, value, &unit.typed_bindings)? else {
            return Ok(None);
        };
        if actual == ValueType::Scalar(ScalarType::None) {
            continue;
        }
        let actual = destination_projected_type(package, &actual).map_err(|error| {
            failure(
                &unit.source,
                "T0129",
                format!("constructor payload cannot select a native representation: {error}"),
                value.span,
            )
        })?;
        bind_projected_native_generics(&parameter.ty, &actual, &mut substitutions).map_err(
            |reason| {
                failure(
                    &unit.source,
                    "T0129",
                    format!(
                        "constructor payloads select incompatible native representations: {reason}"
                    ),
                    value.span,
                )
            },
        )?;
    }
    if constructor
        .generic_parameters
        .iter()
        .any(|parameter| !substitutions.contains_key(&parameter.name))
    {
        return Ok(None);
    }
    let result = substitutions
        .iter()
        .fold(constructor.result.clone(), |result, (name, selected)| {
            substitute_projected_generic(&result, name, selected)
        });
    Ok(closed_projected_value_type(package, &result))
}

fn enclosing_scoped_acquisition_region(root: &SyntaxNode, span: Span) -> Option<Span> {
    if root.kind == SyntaxKind::WithRegion {
        let [acquisition, body] = root.children.as_slice() else {
            return None;
        };
        if acquisition.span.file == span.file
            && acquisition.span.start <= span.start
            && span.end <= acquisition.span.end
        {
            return Some(root.span);
        }
        if body.span.file == span.file && body.span.start <= span.start && span.end <= body.span.end
        {
            return enclosing_scoped_acquisition_region(body, span);
        }
        return None;
    }
    root.children.iter().find_map(|child| {
        (child.span.file == span.file
            && child.span.start <= span.start
            && span.end <= child.span.end)
            .then(|| enclosing_scoped_acquisition_region(child, span))
            .flatten()
    })
}

fn projected_lifetime_set(rust_type: &str) -> BTreeSet<String> {
    crate::rust_interop::projection::lifetime_occurrences(rust_type)
        .unwrap_or_default()
        .into_iter()
        .collect()
}

fn scoped_receiver_result(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    callee: &SyntaxNode,
    function: &crate::rust_interop::projection::ProjectedFunction,
    mut projected: crate::rust_interop::projection::ProjectedType,
) -> crate::rust_interop::projection::ProjectedType {
    use crate::rust_interop::projection::{ChainRole, ProjectedType};
    let Some(receiver) = callee.children.first() else {
        return projected;
    };
    let Some(receiver_type) = infer_value_type(unit, receiver, &unit.typed_bindings)
        .ok()
        .flatten()
    else {
        return projected;
    };
    if let Some(owner) = &function.native_owner
        && let Ok(receiver) = destination_projected_type(package, &receiver_type)
    {
        let arguments = projected_call_owner_substitutions(package, unit, callee)
            .unwrap_or_default()
            .into_iter()
            .map(|(name, ty)| (name, ty.rust_type()))
            .collect();
        if crate::rust_interop::projection::instantiate_receiver_result_lifetimes(
            &mut projected,
            owner,
            &receiver.rust_type(),
            &arguments,
        )
        .is_err()
        {
            // Provisional result lookup may precede final receiver selection.
            // The final call plan reports an unresolved or contradictory lender.
            return projected;
        }
    }
    if let ProjectedType::InvocationScoped {
        expression_scoped, ..
    } = &mut projected
    {
        // The actual producer, not the nominal family's discovery order,
        // determines whether the loan can leave the expression.
        *expression_scoped |=
            matches!(
                super::bindings::projected_receiver_chain_role(package, unit, receiver),
                Some(ChainRole::Root | ChainRole::Continue)
            ) || super::bindings::guard_lends_native_result(unit, receiver, function);
        return projected;
    }
    let ProjectedType::Foreign {
        rust_path,
        base_rust_path,
        arguments,
        ..
    } = &projected
    else {
        return projected;
    };
    let ValueType::InvocationScopedNative {
        family,
        expression_scoped,
        ..
    } = &receiver_type
    else {
        return projected;
    };
    let Some(family_path) = family.native_projection.as_deref() else {
        return projected;
    };
    let result_path = if base_rust_path.is_empty() {
        rust_path
            .split_once('<')
            .map_or(rust_path.as_str(), |(path, _)| path)
    } else {
        base_rust_path
    };
    if result_path != family_path {
        return projected;
    }
    let lifetimes = projected_lifetime_set(rust_path);
    if !lifetimes.iter().any(|lifetime| lifetime != "'static")
        || arguments.len() != family.native_parameters.len()
    {
        return projected;
    }
    for (parameter, argument) in family.native_parameters.iter().zip(arguments) {
        let Some(value) = family.native_arguments.get(parameter) else {
            return projected;
        };
        let Ok(expected) = destination_projected_type(package, value) else {
            return projected;
        };
        if !projected_types_share_concrete_rust_representation(&expected, argument) {
            return projected;
        }
    }
    let Ok(ProjectedType::InvocationScoped { owned, .. }) =
        destination_projected_type(package, &receiver_type)
    else {
        return projected;
    };
    ProjectedType::InvocationScoped {
        rust_type: rust_path.clone(),
        name: family.name.clone(),
        lifetimes: lifetimes.into_iter().collect(),
        expression_scoped: *expression_scoped,
        owned,
        variants: Vec::new(),
    }
}

fn projected_lifetimes(
    value_type: &crate::rust_interop::projection::ProjectedType,
    lifetimes: &mut Vec<String>,
) {
    use crate::rust_interop::projection::ProjectedType;
    match value_type {
        ProjectedType::Reference {
            inner, lifetime, ..
        } => {
            if let Some(lifetime) = lifetime {
                lifetimes.push(lifetime.clone());
            }
            projected_lifetimes(inner, lifetimes);
        }
        ProjectedType::Sequence { item, .. }
        | ProjectedType::Set { item, .. }
        | ProjectedType::AsyncIterationStep(item) => projected_lifetimes(item, lifetimes),
        ProjectedType::Mapping { key, value, .. } => {
            projected_lifetimes(key, lifetimes);
            projected_lifetimes(value, lifetimes);
        }
        ProjectedType::Tuple(items) => {
            for item in items {
                projected_lifetimes(item, lifetimes);
            }
        }
        ProjectedType::InvocationScoped {
            lifetimes: nested, ..
        } => lifetimes.extend(nested.iter().cloned()),
        _ => {}
    }
}

fn invocation_scoped_bound_regions(
    value_type: &ValueType,
    lifetimes: &[String],
    regions: &mut Vec<(u32, usize, usize)>,
) {
    match value_type {
        ValueType::InvocationScopedNative {
            expression_scoped: false,
            lifetimes: bound_lifetimes,
            region: Some(region),
            ..
        } if bound_lifetimes
            .iter()
            .any(|lifetime| lifetimes.contains(lifetime)) =>
        {
            regions.push(*region);
        }
        ValueType::Optional(inner) => invocation_scoped_bound_regions(inner, lifetimes, regions),
        ValueType::Union(items) => {
            for item in items {
                invocation_scoped_bound_regions(item, lifetimes, regions);
            }
        }
        ValueType::Reference(inner)
        | ValueType::MutableReference(inner)
        | ValueType::SharedReference(inner)
        | ValueType::Iterator(inner)
        | ValueType::IterationStep(inner)
        | ValueType::AsyncIterationStep(inner)
        | ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::UnorderedSet(inner)
        | ValueType::Task(inner, _)
        | ValueType::ScopedTask(inner, _)
        | ValueType::TaskOutcome(inner)
        | ValueType::TaskGroup(inner)
        | ValueType::ChannelPair(inner)
        | ValueType::ChannelSender(inner)
        | ValueType::ChannelReceiver(inner)
        | ValueType::ChannelSendOutcome(inner)
        | ValueType::ChannelReceiveOutcome(inner)
        | ValueType::DocumentDecodeOutcome(inner) => {
            invocation_scoped_bound_regions(inner.value_type_ref(), lifetimes, regions);
        }
        ValueType::Map(key, value)
        | ValueType::Entry(key, value)
        | ValueType::UnorderedMap(key, value) => {
            invocation_scoped_bound_regions(key.value_type_ref(), lifetimes, regions);
            invocation_scoped_bound_regions(value.value_type_ref(), lifetimes, regions);
        }
        ValueType::Tuple(item, _) => {
            invocation_scoped_bound_regions(item.value_type_ref(), lifetimes, regions);
        }
        _ => {}
    }
}

fn collect_projected_call_result_types(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    unit_index: usize,
    additions: &mut Vec<(usize, (u32, usize, usize), ValueType)>,
    defer_unresolved_lenders: bool,
    pending_lenders: &mut bool,
) -> Result<(), SemanticFailure> {
    for child in &node.children {
        collect_projected_call_result_types(
            package,
            unit,
            child,
            unit_index,
            additions,
            defer_unresolved_lenders,
            pending_lenders,
        )?;
    }
    refine_projected_call_result(
        package,
        unit,
        node,
        unit_index,
        additions,
        defer_unresolved_lenders,
        pending_lenders,
    )
}

fn unit_can_refresh_callable_result(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    call: &SyntaxNode,
    is_async: bool,
    result: &ValueType,
) -> bool {
    let mut needs_projection = false;
    let mut carries_callable = false;
    super::capabilities::walk_value_type(result, &mut |value| {
        carries_callable |= matches!(
            value,
            ValueType::Function(..) | ValueType::AsyncFunction(..)
        );
        needs_projection |= match value {
            ValueType::Object(identity) => {
                identity.native_projection.is_some()
                    || package
                        .projection
                        .item(&identity.namespace, &identity.name)
                        .is_some()
            }
            ValueType::InvocationScopedNative { .. } => true,
            _ => false,
        };
    });
    carries_callable
        && !needs_projection
        && infer_value_type(unit, call, &unit.typed_bindings).is_ok_and(|inferred| {
            match (is_async, inferred) {
                (true, Some(ValueType::Task(item, _))) => item.value_type_ref() == result,
                (false, Some(inferred)) => &inferred == result,
                _ => false,
            }
        })
}

#[inline(never)]
#[expect(
    clippy::too_many_lines,
    reason = "one node keeps projected call-result correlation atomic"
)]
fn refine_projected_call_result(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    unit_index: usize,
    additions: &mut Vec<(usize, (u32, usize, usize), ValueType)>,
    defer_unresolved_lenders: bool,
    pending_lenders: &mut bool,
) -> Result<(), SemanticFailure> {
    if node.kind != SyntaxKind::CallExpression
        || unit.selected_expression_types.contains_key(&(
            node.span.file,
            node.span.start,
            node.span.end,
        ))
    {
        return Ok(());
    }
    let Some(callee) = node.children.first() else {
        return Ok(());
    };
    let designator = if callee.kind == SyntaxKind::AppliedType {
        callee.children.first().unwrap_or(callee)
    } else {
        callee
    };
    let projected_function =
        projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(node));
    if super::namespaces::function_contract_for_call_with_safety(
        package,
        unit,
        designator,
        crate::syntax::call_is_unsafe(node),
    )
    .is_some_and(|contract| !contract.generic_parameters.is_empty())
        && !projected_function.as_ref().is_some_and(|function| {
            function.chain_role.is_some()
                || matches!(
                    function.result,
                    crate::rust_interop::projection::ProjectedType::InvocationScoped { .. }
                )
        })
        && let Some(contract) = super::calls::selected_callable_contract(
            package,
            unit,
            node,
            crate::syntax::call_is_unsafe(node),
        )
        && let Some(value_type) = contract.return_type
    {
        let mut value_type = match value_type {
            ValueType::Object(identity) => ValueType::Object(
                close_written_native_nominal(package, &identity).unwrap_or(identity),
            ),
            value_type => value_type,
        };
        canonicalize_native_value_type(package, &mut value_type);
        // Source inference must be free to refresh closure capture and effect
        // facts. Only publish a package-level selection if it adds information.
        if projected_function.is_none()
            && unit_can_refresh_callable_result(package, unit, node, contract.is_async, &value_type)
        {
            return Ok(());
        }
        additions.push((
            unit_index,
            (node.span.file, node.span.start, node.span.end),
            value_type,
        ));
        return Ok(());
    }
    let Some(function) = projected_function else {
        return Ok(());
    };
    if callee.kind == SyntaxKind::ConstructionExpression {
        if let Some(value_type) = projected_constructor_result(package, unit, node, function)? {
            additions.push((
                unit_index,
                (node.span.file, node.span.start, node.span.end),
                value_type,
            ));
        }
        return Ok(());
    }
    let receiver_type = designator.children.first().and_then(|receiver| {
        infer_value_type(unit, receiver, &unit.typed_bindings)
            .ok()
            .flatten()
    });
    if defer_unresolved_lenders
        && designator.kind == SyntaxKind::MemberExpression
        && matches!(
            receiver_type.as_ref(),
            Some(ValueType::InvocationScopedNative {
                concrete: false,
                expression_scoped: false,
                ..
            })
        )
    {
        // A nominal result template resolves members before its producer is
        // selected. Do not freeze that template's open owner/lifetimes into a
        // stored continuation while child refinements are still pending.
        *pending_lenders = true;
        return Ok(());
    }
    let owner_substitutions = projected_call_owner_substitutions(package, unit, designator)
        .map_err(|reason| failure(&unit.source, "T0118", reason, node.span))?;
    let receiver = receiver_type
        .as_ref()
        .and_then(|ty| destination_projected_type(package, ty).ok());
    let instantiated = receiver
        .as_ref()
        .map_or_else(
            || Ok(std::borrow::Cow::Borrowed(function)),
            |receiver| {
                let arguments = owner_substitutions
                    .iter()
                    .map(|(name, ty)| (name.clone(), ty.rust_type()))
                    .collect();
                crate::rust_interop::projection::instantiate_receiver_lifetimes(
                    function,
                    &receiver.rust_type(),
                    &arguments,
                )
            },
        )
        .map_err(|reason| failure(&unit.source, "T0119", reason, node.span))?;
    let function = instantiated.as_ref();
    if function.chain_role == Some(crate::rust_interop::projection::ChainRole::Continue)
        && let Some(receiver) = callee.children.first()
        && let Some(ValueType::InvocationScopedNative {
            rust_type,
            concrete: true,
            family,
            lifetimes,
            expression_scoped,
            region,
        }) = infer_value_type(unit, receiver, &unit.typed_bindings)
            .ok()
            .flatten()
    {
        let replacements = node.children.get(1).map_or_default(|arguments| {
            function
                .parameters
                .iter()
                .zip(&arguments.children)
                .filter_map(|(parameter, argument)| {
                    let crate::rust_interop::projection::ProjectedType::Generic(name) =
                        &parameter.ty
                    else {
                        return None;
                    };
                    let value = argument.children.last().unwrap_or(argument);
                    let value_type = infer_value_type(unit, value, &unit.typed_bindings)
                        .ok()
                        .flatten()?;
                    let projected = destination_projected_type(package, &value_type).ok()?;
                    Some((name.clone(), projected.rust_type()))
                })
                .collect::<BTreeMap<_, _>>()
        });
        additions.push((
            unit_index,
            (node.span.file, node.span.start, node.span.end),
            ValueType::InvocationScopedNative {
                rust_type: crate::rust_ir::instantiate_rust_generics(&rust_type, &replacements),
                concrete: true,
                family,
                lifetimes,
                expression_scoped,
                region,
            },
        ));
        return Ok(());
    }

    let projected_result = owner_substitutions
        .iter()
        .fold(function.result.clone(), |result, (name, projected)| {
            substitute_projected_generic(&result, name, projected)
        });
    let projected_result =
        scoped_receiver_result(package, unit, callee, function, projected_result);
    if matches!(
        projected_result,
        crate::rust_interop::projection::ProjectedType::BorrowedString
    ) && function.receiver_lifetime.is_some()
        && let Some(receiver) = callee.children.first()
    {
        super::bindings::validate_native_expression_lender(package, unit, receiver)?;
    }
    match &projected_result {
        crate::rust_interop::projection::ProjectedType::InvocationScoped {
            rust_type,
            name,
            lifetimes,
            expression_scoped,
            owned,
            ..
        } => {
            let mut lender_regions = Vec::new();
            let mut matched_lifetimes = BTreeSet::new();
            if let Some(receiver_lifetime) = &function.receiver_lifetime {
                matched_lifetimes.extend(
                    lifetimes
                        .iter()
                        .filter(|lifetime| {
                            lifetime.as_str() != "'static" && *lifetime == receiver_lifetime
                        })
                        .cloned(),
                );
            }
            let receiver_type = callee
                .children
                .first()
                .and_then(|receiver| infer_value_type(unit, receiver, &unit.typed_bindings).ok())
                .flatten();
            if function
                .receiver_lifetime
                .as_ref()
                .is_some_and(|receiver_lifetime| {
                    lifetimes
                        .iter()
                        .any(|lifetime| lifetime != "'static" && lifetime == receiver_lifetime)
                })
                && let Some(receiver) = callee.children.first()
                && !(*expression_scoped
                    && (matches!(receiver_type, Some(ValueType::SharedReference(_)))
                        || super::bindings::projected_receiver_chain_role(package, unit, receiver)
                            .is_some_and(|role| {
                                matches!(role, ChainRole::Root | ChainRole::Continue)
                            })))
            {
                super::bindings::validate_native_expression_lender(package, unit, receiver)?;
            }
            if let Some(ValueType::InvocationScopedNative {
                region,
                lifetimes: receiver_lifetimes,
                ..
            }) = receiver_type.as_ref()
            {
                for lifetime in lifetimes.iter().filter(|lifetime| {
                    lifetime.as_str() != "'static" && receiver_lifetimes.contains(lifetime)
                }) {
                    matched_lifetimes.insert(lifetime.clone());
                }
                if let Some(region) = region {
                    lender_regions.push(*region);
                }
            }
            if let Some(arguments) = node.children.get(1) {
                for (index, parameter) in function.parameters.iter().enumerate() {
                    let Some(argument) = super::bindings::projected_argument_for_parameter(
                        unit,
                        &function.parameters,
                        arguments,
                        index,
                    ) else {
                        continue;
                    };
                    let mut input_lifetimes = Vec::new();
                    projected_lifetimes(&parameter.ty, &mut input_lifetimes);
                    if let Some(lifetime) = &parameter.borrow_lifetime {
                        input_lifetimes.push(lifetime.clone());
                    }
                    let matching = lifetimes
                        .iter()
                        .filter(|lifetime| {
                            lifetime.as_str() != "'static" && input_lifetimes.contains(lifetime)
                        })
                        .cloned()
                        .collect::<Vec<_>>();
                    if matching.is_empty() {
                        continue;
                    }
                    matched_lifetimes.extend(matching.iter().cloned());
                    super::bindings::validate_native_expression_lender(package, unit, argument)?;
                    if let Some(value_type) = infer_value_type(unit, argument, &unit.typed_bindings)
                        .ok()
                        .flatten()
                    {
                        invocation_scoped_bound_regions(
                            &value_type,
                            &matching,
                            &mut lender_regions,
                        );
                    }
                }
            }
            let callback_scoped = unit.functions.iter().any(|contract| {
                contract.span.start <= node.span.start
                    && node.span.end <= contract.span.end
                    && matches!(
                        contract.return_type,
                        Some(ValueType::InvocationScopedNative { .. })
                    )
            });
            if !expression_scoped
                && !callback_scoped
                && lifetimes
                    .iter()
                    .any(|lifetime| lifetime != "'static" && !matched_lifetimes.contains(lifetime))
            {
                if defer_unresolved_lenders {
                    *pending_lenders = true;
                    return Ok(());
                }
                return Err(failure(
                    &unit.source,
                    "T0119",
                    "invocation-scoped native result has an unresolved lender lifetime",
                    node.span,
                ));
            }
            lender_regions
                .sort_unstable_by_key(|region| (region.0, region.2.saturating_sub(region.1)));
            lender_regions.dedup();
            let region = lender_regions
                .iter()
                .find(|(file, start, end)| {
                    *file == node.span.file && *start <= node.span.start && node.span.end <= *end
                })
                .copied()
                .or_else(|| {
                    enclosing_scoped_acquisition_region(&unit.tree.root, node.span)
                        .map(|span| (span.file, span.start, span.end))
                })
                .or_else(|| {
                    package.units[unit_index]
                        .enclosing_function_spans
                        .get(&node.span.start)
                        .copied()
                        .flatten()
                        .map(|span| (span.file, span.start, span.end))
                });
            let region = (!expression_scoped).then_some(region).flatten();
            let (family_namespace, family_name) = package
                .projection
                .borrowed_scope_owner(owned)
                .unwrap_or_else(|| {
                    let namespace = callee
                        .children
                        .first()
                        .and_then(|receiver| {
                            infer_value_type(unit, receiver, &unit.typed_bindings)
                                .ok()
                                .flatten()
                        })
                        .and_then(|value| match value {
                            ValueType::Object(identity)
                            | ValueType::InvocationScopedNative {
                                family: identity, ..
                            } => Some(identity.into_namespace()),
                            _ => None,
                        })
                        .unwrap_or_else(|| package.units[unit_index].namespace.clone());
                    (namespace, name.clone())
                });
            let mut family = closed_projected_value_type(package, owned)
                .and_then(|value_type| match value_type {
                    ValueType::Object(identity)
                        if identity.namespace == family_namespace
                            && identity.name == family_name =>
                    {
                        Some(identity)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| ObjectIdentity::new(family_namespace, family_name));
            if family.native_projection.is_none() {
                family.native_projection = Some(
                    if matches!(
                        owned.as_ref(),
                        crate::rust_interop::projection::ProjectedType::Optional(_)
                    ) {
                        "std::option::Option".to_owned()
                    } else {
                        owned.rust_type()
                    },
                );
            }
            additions.push((
                unit_index,
                (node.span.file, node.span.start, node.span.end),
                ValueType::InvocationScopedNative {
                    rust_type: rust_type.clone(),
                    concrete: true,
                    family,
                    lifetimes: lifetimes.clone(),
                    expression_scoped: *expression_scoped && region.is_none(),
                    region,
                },
            ));
        }
        _ => {
            if !projected_result.contains_open_generic()
                && let Some(value_type) = closed_projected_value_type(package, &projected_result)
            {
                additions.push((
                    unit_index,
                    (node.span.file, node.span.start, node.span.end),
                    value_type,
                ));
            }
        }
    }
    Ok(())
}

fn collect_projected_generic_names(
    projected: &crate::rust_interop::projection::ProjectedType,
    names: &mut BTreeSet<String>,
) {
    use crate::rust_interop::projection::ProjectedType;
    match projected {
        ProjectedType::Generic(name) => {
            names.insert(name.clone());
        }
        ProjectedType::Sequence { item, .. }
        | ProjectedType::Set { item, .. }
        | ProjectedType::AsyncIterationStep(item)
        | ProjectedType::Optional(item)
        | ProjectedType::Reference { inner: item, .. } => {
            collect_projected_generic_names(item, names);
        }
        ProjectedType::Mapping { key, value, .. } => {
            collect_projected_generic_names(key, names);
            collect_projected_generic_names(value, names);
        }
        ProjectedType::Tuple(items)
        | ProjectedType::Foreign {
            arguments: items, ..
        } => {
            for item in items {
                collect_projected_generic_names(item, names);
            }
        }
        ProjectedType::InvocationScoped { owned, .. } => {
            collect_projected_generic_names(owned, names);
        }
        ProjectedType::OwnedInterface {
            associated_type: Some(binding),
            ..
        } => collect_projected_generic_names(&binding.ty, names),
        ProjectedType::Callback {
            parameters, result, ..
        } => {
            for parameter in parameters {
                collect_projected_generic_names(parameter, names);
            }
            collect_projected_generic_names(result, names);
        }
        ProjectedType::None
        | ProjectedType::Associated(_)
        | ProjectedType::Opaque { .. }
        | ProjectedType::Bool
        | ProjectedType::Int
        | ProjectedType::FixedInt(_)
        | ProjectedType::RustInt(_)
        | ProjectedType::Float
        | ProjectedType::Float32
        | ProjectedType::Char
        | ProjectedType::String
        | ProjectedType::BorrowedString
        | ProjectedType::BorrowedBytes
        | ProjectedType::Bytes
        | ProjectedType::AsyncSinkOutcome
        | ProjectedType::OwnedInterface {
            associated_type: None,
            ..
        } => {}
    }
}

fn checked_pointer_integer_candidate(
    function: &crate::rust_interop::projection::ProjectedFunction,
    explicit: &BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
    bindings: &BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
    bounds: &[PendingProjectedBound],
) -> Option<String> {
    use crate::rust_interop::projection::{ProjectedType, Receiver};

    struct GenericUse<'a>(&'a str, bool);
    impl<'ast> syn::visit::Visit<'ast> for GenericUse<'_> {
        fn visit_type_path(&mut self, path: &'ast syn::TypePath) {
            if path.qself.is_none()
                && path.path.leading_colon.is_none()
                && path
                    .path
                    .segments
                    .first()
                    .is_some_and(|segment| segment.ident == self.0)
            {
                self.1 = true;
            }
            syn::visit::visit_type_path(self, path);
        }
    }

    // Adapt an input-only scalar, never a binder that can alter another ABI.
    let [parameter] = function.parameters.as_slice() else {
        return None;
    };
    let ProjectedType::Generic(name) = &parameter.ty else {
        return None;
    };
    if parameter.borrowed
        || function.receiver != Some(Receiver::Borrow)
        || function.is_async
        || function.into_future
        || function.destination_result.is_some()
        || !function.receiver_bounds.is_empty()
        || !function.operation_owner_generics.is_empty()
        || function.generic_parameters.len() != 1
        || !matches!(function.rust_generic_arguments.as_slice(), [ProjectedType::Generic(argument)] if argument == name)
        || explicit.contains_key(name)
        || bindings.get(name) != Some(&ProjectedType::Int)
        || bounds.is_empty()
        || bounds.iter().any(|bound| {
            bound.generic.as_ref() != Some(name)
                || bound.receiver_call.is_some()
                || !bound.inferred_parameters.is_empty()
        })
        || matches!(
            function.result,
            ProjectedType::Associated(_) | ProjectedType::Opaque { .. }
        )
    {
        return None;
    }
    let type_uses_input = |rust: &str| {
        let Ok(ty) = syn::parse_str::<syn::Type>(rust) else {
            return true;
        };
        let mut usage = GenericUse(name, false);
        syn::visit::Visit::visit_type(&mut usage, &ty);
        usage.1
    };
    let bound_uses_input = |rust: &str| {
        let Ok(bound) = syn::parse_str::<syn::TypeParamBound>(rust) else {
            return true;
        };
        let mut usage = GenericUse(name, false);
        syn::visit::Visit::visit_type_param_bound(&mut usage, &bound);
        usage.1
    };
    let mut result_generics = BTreeSet::new();
    collect_projected_generic_names(&function.result, &mut result_generics);
    // Some leaves (such as scoped carrier types) retain native ABI syntax
    // that the projected value-type walk cannot inspect.
    if result_generics.contains(name) || type_uses_input(&function.result.rust_type()) {
        return None;
    }
    (!function.error.as_deref().is_some_and(type_uses_input)
        && !function.generic_parameters[0]
            .rust_bounds
            .iter()
            .any(|bound| bound_uses_input(bound)))
    .then(|| name.clone())
}

fn select_checked_pointer_integer(
    bounds: &[&PendingProjectedBound],
    answers: &BTreeMap<crate::rust_interop::BoundQuestion, crate::rust_interop::ProbeAnswer>,
    normalize: &impl Fn(&str) -> String,
) -> Option<&'static str> {
    use crate::rust_interop::{BoundQuestion, ProbeAnswer};
    let answer = |bound: &PendingProjectedBound, rust_type: &str| {
        answers.get(&BoundQuestion {
            rust_type: normalize(rust_type),
            rust_bound: normalize(&bound.rust_bound),
            inferred_parameters: Vec::new(),
        })
    };
    // Unknown is not a disproven direct ABI or an eliminated alternative.
    if !bounds
        .iter()
        .any(|bound| answer(bound, &bound.direct_rust_type) == Some(&ProbeAnswer::No))
    {
        return None;
    }
    for (candidate, other) in [("isize", "usize"), ("usize", "isize")] {
        if bounds
            .iter()
            .all(|bound| answer(bound, candidate) == Some(&ProbeAnswer::Yes))
            && bounds
                .iter()
                .any(|bound| answer(bound, other) == Some(&ProbeAnswer::No))
        {
            return Some(candidate);
        }
    }
    None
}

#[derive(Clone, Copy)]
enum NativeBorrowMode {
    ByValue,
    Shared,
    Mutable,
}
#[derive(Clone)]
struct PendingProjectedBound {
    generic: Option<String>,
    receiver_call: Option<crate::rust_interop::CallQuestion>,
    direct_rust_type: String,
    borrowed_rust_type: Option<String>,
    mutable_borrowed_rust_type: Option<String>,
    borrowed_mutable: bool,
    rust_bound: String,
    inferred_parameters: Vec<String>,
}

fn is_deferred_outlives_bound(bound: &str) -> bool {
    let lifetime = bound.trim();
    let Some(name) = lifetime.strip_prefix('\'') else {
        return false;
    };
    let mut characters = name.chars();
    characters
        .next()
        .is_some_and(|character| character.is_alphabetic() || character == '_')
        && characters.all(|character| character.is_alphanumeric() || character == '_')
}

#[derive(Clone)]
struct PendingProjectedSpecialization {
    unit: usize,
    span: Span,
    operation_name: String,
    substitutions: BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
    generic_arguments: Vec<crate::rust_interop::projection::ProjectedType>,
    projected_result: crate::rust_interop::projection::ProjectedType,
    projected_parameters: Vec<crate::rust_interop::projection::ProjectedParameter>,
    nested_macro_inputs: Option<Box<super::macros::NestedMacroInputs>>,
    projected_receiver: Option<crate::rust_interop::projection::Receiver>,
    projected_receiver_lifetime: Option<String>,
    native_target: Option<String>,
    direct_projected_call: bool,
    value_parameters: Vec<Option<ValueType>>,
    value_type: ValueType,
    bounds: Vec<PendingProjectedBound>,
    checked_pointer_integer: Option<String>,
    native_construction: Option<crate::rust_interop::CallQuestion>,
    scoped_await: Option<native_scoped_await::Questions>,
}

fn receiver_input_bounds(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    callee: &SyntaxNode,
    function: &crate::rust_interop::projection::ProjectedFunction,
    replacements: &BTreeMap<String, String>,
    bindings: &BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
    callable_lifetimes: &BTreeSet<String>,
) -> Vec<PendingProjectedBound> {
    if function.receiver_bounds.is_empty() {
        return Vec::new();
    }
    let Some(receiver) = projected_call_owner_identity(package, unit, callee)
        .and_then(|owner| destination_projected_type(package, &ValueType::Object(owner)).ok())
    else {
        // A graph-only source/native owner has no honest isolated Rust type.
        return Vec::new();
    };
    if receiver.contains_open_generic()
        || receiver.contains_opaque()
        || function.generic_parameters.iter().any(|generic| {
            generic.input_selected
                && function.receiver_bounds.iter().any(|bound| {
                    bound
                        .split(|character: char| {
                            !character.is_ascii_alphanumeric() && character != '_'
                        })
                        .any(|token| token == generic.name)
                })
                && bindings.get(&generic.name).is_none_or(|ty| {
                    ty.contains_open_generic()
                        || ty.contains_opaque()
                        || matches!(
                            ty,
                            crate::rust_interop::projection::ProjectedType::InvocationScoped { .. }
                        )
                })
        })
    {
        // Symbolic/scoped input selections remain obligations of the connected graph.
        return Vec::new();
    }
    let lifetime = "'__terrane_receiver_loan";
    let mut names_loan = false;
    let replacements = replacements
        .iter()
        .map(|(name, ty)| {
            let (ty, named) =
                crate::rust_ir::name_anonymous_reference_lifetimes(ty.clone(), lifetime);
            names_loan |= named;
            (name.clone(), ty)
        })
        .collect();
    let original_bounds = function.receiver_bounds.join(" + ");
    let generic = function
        .generic_parameters
        .iter()
        .find(|parameter| {
            parameter.input_selected
                && original_bounds
                    .split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
                    .any(|token| token == parameter.name)
        })
        .map(|parameter| parameter.name.clone());
    let rust_bound = crate::rust_ir::instantiate_rust_generics(&original_bounds, &replacements);
    let (rust_bound, mut inferred_parameters) =
        crate::rust_ir::scope_callable_bound_lifetimes(rust_bound, callable_lifetimes);
    for lifetime in crate::rust_interop::projection::bound_lifetime_occurrences(&rust_bound)
        .expect("projected receiver bounds have valid Rust syntax")
    {
        if !matches!(lifetime.as_str(), "'_" | "'static")
            && !inferred_parameters.contains(&lifetime)
        {
            inferred_parameters.push(lifetime);
        }
    }
    if names_loan {
        inferred_parameters.push(lifetime.to_owned());
    }
    let receiver_call = super::receiver_bounds::native_receiver_call(
        function,
        &receiver,
        &replacements,
        callable_lifetimes,
        names_loan.then_some(lifetime),
    );
    vec![PendingProjectedBound {
        generic,
        receiver_call: Some(receiver_call),
        direct_rust_type: receiver.rust_type(),
        borrowed_rust_type: None,
        mutable_borrowed_rust_type: None,
        borrowed_mutable: false,
        rust_bound,
        inferred_parameters,
    }]
}

fn projected_associated_binding_label(left: &str, right: &str) -> bool {
    if !(right.starts_with('=') || right.starts_with(':') && !right.starts_with("::"))
        || !(left.ends_with('<') || left.ends_with(','))
    {
        return false;
    }
    let mut closed = 0;
    for (index, byte) in left.bytes().enumerate().rev() {
        match byte {
            b'>' if index == 0 || left.as_bytes()[index - 1] != b'-' => closed += 1,
            b'<' if closed == 0 => return true,
            b'<' => closed -= 1,
            _ => {}
        }
    }
    false
}

pub(super) fn qualify_projected_rust_names(
    rust: &str,
    projected_names: &BTreeMap<String, String>,
) -> String {
    projected_names
        .iter()
        .fold(rust.to_owned(), |rust, (name, native)| {
            let mut qualified = String::with_capacity(rust.len());
            let mut consumed = 0;
            for (start, matched) in rust.match_indices(name) {
                let end = start + matched.len();
                let left = rust[..start].trim_end();
                let right = rust[end..].trim_start();
                if left.ends_with("::")
                    || right.starts_with("::")
                    || projected_associated_binding_label(left, right)
                    || left
                        .chars()
                        .next_back()
                        .is_some_and(|character| character.is_alphanumeric() || character == '_')
                    || right
                        .chars()
                        .next()
                        .is_some_and(|character| character.is_alphanumeric() || character == '_')
                {
                    continue;
                }
                qualified.push_str(&rust[consumed..start]);
                qualified.push_str(native);
                consumed = end;
            }
            qualified.push_str(&rust[consumed..]);
            qualified
        })
}

fn specialize_projected_results(package: &mut SemanticPackage) -> Result<(), SemanticFailure> {
    loop {
        let before = projected_specialization_count(package);
        let batch = specialize_projected_result_batch(package)?;
        let mut selected_await = false;
        while native_factories::select_awaits(package)? {
            super::capabilities::populate_native_capabilities(package)?;
            rebuild_typed_bindings(package)?;
            selected_await = true;
        }
        let Some((unit_index, span)) = batch else {
            if selected_await {
                continue;
            }
            return Ok(());
        };
        if projected_specialization_count(package) == before {
            return Err(failure(
                &package.units[unit_index].source,
                "T0119",
                "internal compiler error: projected result specialization made no progress",
                span,
            ));
        }
    }
}

fn projected_specialization_count(package: &SemanticPackage) -> usize {
    package
        .units
        .iter()
        .map(|unit| unit.projected_call_specializations.len())
        .sum()
}

#[expect(
    clippy::too_many_lines,
    reason = "oracle proof and specialization installation remain one atomic semantic step"
)]
fn specialize_projected_result_batch(
    package: &mut SemanticPackage,
) -> Result<Option<(usize, Span)>, SemanticFailure> {
    for unit_index in 0..package.units.len() {
        let plans = {
            let unit = &package.units[unit_index];
            resolve_callback_function_results(package, unit)
                .into_iter()
                .map(|(span, result)| ((span.file, span.start, span.end), result.value_type))
                .collect::<Vec<_>>()
        };
        package.units[unit_index]
            .invocation_scoped_function_results
            .extend(plans);
    }
    let mut pending = Vec::new();
    for (unit_index, unit) in package.units.iter().enumerate() {
        if let Err(error) = collect_projected_destinations(
            package,
            unit,
            &unit.tree.root,
            ProjectedDestinationContext::default(),
            None,
            unit_index,
            &mut pending,
        ) {
            if !pending.is_empty()
                && error
                    .diagnostics
                    .iter()
                    .all(|diagnostic| diagnostic.code.as_ref() == "T0129")
            {
                // Prove producers first, then retry their consumers with the
                // closed binding identities. With no progress, retain the error.
                break;
            }
            return Err(error);
        }
    }
    // Region predicates require the complete emitted borrow graph. They remain
    // in native signatures, but are not type proofs or evidence for an ABI.
    for specialization in &mut pending {
        specialization
            .bounds
            .retain(|bound| !is_deferred_outlives_bound(&bound.rust_bound));
    }
    let Some(first_pending) = pending.first() else {
        return Ok(None);
    };
    let first_pending_site = (first_pending.unit, first_pending.span);
    let projected_rust_names = pending
        .iter()
        .flat_map(|specialization| &specialization.bounds)
        .flat_map(|bound| {
            std::iter::once(&bound.direct_rust_type)
                .chain(bound.borrowed_rust_type.as_ref())
                .chain(bound.mutable_borrowed_rust_type.as_ref())
                .chain(std::iter::once(&bound.rust_bound))
        })
        .flat_map(|rust| {
            rust.split(|character: char| !character.is_alphanumeric() && character != '_')
        })
        .filter(|name| name.chars().next().is_some_and(char::is_uppercase))
        .filter_map(|name| {
            package
                .projection
                .item_named(name)
                .map(|item| (name.to_owned(), item.rust_path.clone()))
        })
        .collect::<BTreeMap<_, _>>();
    let normalize_projected_rust_names =
        |rust: &str| qualify_projected_rust_names(rust, &projected_rust_names);
    let questions = pending
        .iter()
        .flat_map(|specialization| {
            specialization
                .bounds
                .iter()
                .filter(|bound| bound.receiver_call.is_none())
                .flat_map(|bound| {
                    let pointer_types = specialization
                        .checked_pointer_integer
                        .as_ref()
                        .is_some_and(|generic| bound.generic.as_ref() == Some(generic))
                        .then_some(["isize", "usize"])
                        .into_iter()
                        .flatten();
                    std::iter::once(bound.direct_rust_type.as_str())
                        .chain(bound.borrowed_rust_type.as_deref())
                        .chain(bound.mutable_borrowed_rust_type.as_deref())
                        .chain(pointer_types)
                        .map(|rust_type| crate::rust_interop::BoundQuestion {
                            rust_type: normalize_projected_rust_names(rust_type),
                            rust_bound: normalize_projected_rust_names(&bound.rust_bound),
                            inferred_parameters: bound.inferred_parameters.clone(),
                        })
                })
        })
        .collect::<Vec<_>>();
    let workspace = package.root.join(".trn/dependencies");
    let proof_identity = package.projection.native_proof_identity();
    native_factories::prove_constructions(
        package,
        pending.iter().filter_map(|specialization| {
            Some((
                specialization.unit,
                specialization.span,
                specialization.native_construction.as_ref()?,
            ))
        }),
    )?;
    let scoped_await_answers = native_scoped_await::prove(
        package,
        pending
            .iter()
            .filter_map(|site| Some((site.unit, site.span, site.scoped_await.as_ref()?))),
    )?;
    let report = crate::rust_interop::ProjectionOracle::for_program(
        &workspace,
        &proof_identity,
        package.projection.containment,
    )
    .prove_bounds(&questions)
    .map_err(|error| {
        let first = pending
            .first()
            .expect("an oracle failure requires at least one destination-bound question");
        failure(
            &package.units[first.unit].source,
            "T0119",
            format!(
                "projected result proof could not run: {}",
                oracle_diagnostic_summary(&error.message)
            ),
            first.span,
        )
    })?;
    let mut answers = report
        .evidence
        .iter()
        .map(|evidence| (evidence.question.clone(), evidence.answer.clone()))
        .collect::<BTreeMap<_, _>>();
    package.native_probe_telemetry.record_bounds(report);
    let receiver_questions = pending
        .iter()
        .flat_map(|specialization| &specialization.bounds)
        .filter_map(|bound| bound.receiver_call.clone())
        .collect::<Vec<_>>();
    if !receiver_questions.is_empty() {
        let report = crate::rust_interop::ProjectionOracle::for_program(
            &workspace,
            &proof_identity,
            package.projection.containment,
        )
        .prove_calls(&receiver_questions)
        .map_err(|error| {
            failure(
                &package.units[first_pending_site.0].source,
                "T0119",
                format!(
                    "native receiver call proof could not run: {}",
                    oracle_diagnostic_summary(&error.message)
                ),
                first_pending_site.1,
            )
        })?;
        package
            .native_probe_telemetry
            .record_execution(report.compiled_probe_count, report.wall_time_ms);
        let receiver_answers = report
            .evidence
            .iter()
            .map(|evidence| (&evidence.question, &evidence.answer))
            .collect::<BTreeMap<_, _>>();
        for bound in pending
            .iter()
            .flat_map(|specialization| &specialization.bounds)
        {
            if let Some(call) = &bound.receiver_call
                && let Some(answer) = receiver_answers.get(call)
            {
                answers.insert(
                    crate::rust_interop::BoundQuestion {
                        rust_type: normalize_projected_rust_names(&bound.direct_rust_type),
                        rust_bound: normalize_projected_rust_names(&bound.rust_bound),
                        inferred_parameters: bound.inferred_parameters.clone(),
                    },
                    (*answer).clone(),
                );
            }
        }
    }
    let mut macro_questions = Vec::new();
    let mut macro_expansions = Vec::new();
    let mut macro_sites = Vec::new();
    for specialization in &pending {
        let unit = &package.units[specialization.unit];
        if let Some(node) = find_node_by_span(&unit.tree.root, specialization.span)
            && let Some(callee) = node.children.first()
            && projected_macro_for_call(package, unit, callee).is_some()
            && !matches!(
                specialization.value_type,
                ValueType::InvocationScopedNative { .. }
            )
            && unit.invocation_scoped_result_at(node.span).is_none()
        {
            let (expansion, result) = super::macros::macro_probe(
                package,
                unit,
                node,
                &specialization.projected_result,
                &specialization.projected_parameters,
                specialization.nested_macro_inputs.as_deref(),
            )?;
            macro_expansions.push(expansion);
            macro_questions.push(result);
            macro_sites.push((
                specialization.unit,
                specialization.span,
                node_text(&unit.source, node).to_owned(),
            ));
        }
    }
    if !macro_questions.is_empty() {
        let oracle = crate::rust_interop::ProjectionOracle::for_program(
            &workspace,
            &proof_identity,
            package.projection.containment,
        );
        let report = oracle.prove_calls(&macro_questions).map_err(|error| {
            failure(
                &package.units[macro_sites[0].0].source,
                "T0119",
                format!("native macro proof could not run: {}", error.message),
                macro_sites[0].1,
            )
        })?;
        package
            .native_probe_telemetry
            .record_execution(report.compiled_probe_count, report.wall_time_ms);
        let result_answers = report
            .evidence
            .iter()
            .map(|e| (&e.question, &e.answer))
            .collect::<BTreeMap<_, _>>();
        let rejected = macro_questions
            .iter()
            .enumerate()
            .filter_map(|(i, question)| {
                (result_answers.get(question) != Some(&&crate::rust_interop::ProbeAnswer::Yes))
                    .then_some(i)
            })
            .collect::<Vec<_>>();
        let expansion_questions = rejected
            .iter()
            .map(|&i| macro_expansions[i].clone())
            .collect::<Vec<_>>();
        let expansion_answers = if expansion_questions.is_empty() {
            BTreeMap::new()
        } else {
            let report = oracle.prove_calls(&expansion_questions).map_err(|error| {
                failure(
                    &package.units[macro_sites[rejected[0]].0].source,
                    "T0119",
                    format!("native macro proof could not run: {}", error.message),
                    macro_sites[rejected[0]].1,
                )
            })?;
            package
                .native_probe_telemetry
                .record_execution(report.compiled_probe_count, report.wall_time_ms);
            report
                .evidence
                .iter()
                .map(|e| (e.question.clone(), e.answer.clone()))
                .collect::<BTreeMap<_, _>>()
        };
        if let Some(i) = rejected.into_iter().next() {
            let (unit_index, span, invocation) = &macro_sites[i];
            let result = result_answers.get(&macro_questions[i]);
            let expansion = expansion_answers.get(&macro_expansions[i]);
            let reason = match (expansion, result) {
                (Some(crate::rust_interop::ProbeAnswer::No), _) =>
                    format!("the native macro expansion rejects the supplied argument(s) in `{invocation}`; check their types and the macro's accepted arguments"),
                (Some(crate::rust_interop::ProbeAnswer::Yes), Some(crate::rust_interop::ProbeAnswer::No)) =>
                    "the macro expansion does not produce a value compatible with the destination type".to_owned(),
                (Some(crate::rust_interop::ProbeAnswer::Unknown { reason }), _)
                    if reason.contains("no rules expected") || reason.contains("unexpected end of macro invocation") =>
                    format!("supplied argument(s) in `{invocation}` do not match the native macro's accepted token pattern"),
                (Some(crate::rust_interop::ProbeAnswer::Unknown { .. }), _) =>
                    format!("the supplied argument(s) in `{invocation}` could not be checked against the native macro"),
                (_, Some(crate::rust_interop::ProbeAnswer::Unknown { .. })) =>
                    "the macro expansion could not be checked against the destination type".to_owned(),
                _ => "native macro proof returned no answer".to_owned(),
            };
            let mut diagnostic = Diagnostic::error(
                "T0119",
                format!(
                    "native macro invocation does not satisfy its concrete expression contract: {reason}"
                ),
                *span,
            );
            if matches!(
                expansion,
                Some(
                    crate::rust_interop::ProbeAnswer::No
                        | crate::rust_interop::ProbeAnswer::Unknown { .. }
                )
            ) {
                diagnostic = diagnostic.with_help(
                    "native macros have no universal borrowing signature; if a reference input is intended, bind `borrowed = ref value` first and pass `borrowed`; for mutable native input, use a source helper declaring a `ref` parameter",
                );
            }
            return Err(SemanticFailure {
                source: package.units[*unit_index].source.clone(),
                diagnostics: vec![diagnostic],
            });
        }
    }

    for mut specialization in pending {
        let mut generic_groups = Vec::new();
        for bound in &specialization.bounds {
            if !generic_groups.contains(&bound.generic) {
                generic_groups.push(bound.generic.clone());
            }
        }
        for generic in generic_groups {
            let bounds = specialization
                .bounds
                .iter()
                .filter(|bound| bound.generic == generic)
                .collect::<Vec<_>>();
            let candidate_works = |borrow_mode: NativeBorrowMode| {
                bounds.iter().all(|bound| {
                    let rust_type = match borrow_mode {
                        NativeBorrowMode::ByValue => Some(&bound.direct_rust_type),
                        NativeBorrowMode::Shared => bound.borrowed_rust_type.as_ref(),
                        NativeBorrowMode::Mutable => bound.mutable_borrowed_rust_type.as_ref(),
                    };
                    let Some(rust_type) = rust_type else {
                        return false;
                    };
                    answers.get(&crate::rust_interop::BoundQuestion {
                        rust_type: normalize_projected_rust_names(rust_type),
                        rust_bound: normalize_projected_rust_names(&bound.rust_bound),
                        inferred_parameters: bound.inferred_parameters.clone(),
                    }) == Some(&crate::rust_interop::ProbeAnswer::Yes)
                })
            };
            if candidate_works(NativeBorrowMode::ByValue) {
                // Only a successful native bound proves this candidate's ABI;
                // a syntactic source `ref` alone is not evidence of mutation.
                if let Some(generic) = &generic {
                    for parameter in &mut specialization.projected_parameters {
                        if !parameter.borrowed
                            && parameter.generic_parameter.as_ref() == Some(generic)
                            && matches!(
                                parameter.ty,
                                crate::rust_interop::projection::ProjectedType::Reference {
                                    mutable: true,
                                    ..
                                }
                            )
                        {
                            parameter.mutable_borrow = true;
                        }
                    }
                }
                continue;
            }
            if generic.is_some() && candidate_works(NativeBorrowMode::Shared) {
                for parameter in &mut specialization.projected_parameters {
                    if parameter.generic_parameter.as_ref() == generic.as_ref() {
                        parameter.borrowed_str = !parameter.borrowed
                            && bounds
                                .iter()
                                .all(|bound| bound.borrowed_rust_type.as_deref() == Some("&str"));
                        parameter.borrowed = true;
                        parameter.mutable_borrow =
                            bounds.iter().any(|bound| bound.borrowed_mutable);
                    }
                }
                continue;
            }
            if generic.is_some() && candidate_works(NativeBorrowMode::Mutable) {
                for parameter in &mut specialization.projected_parameters {
                    if parameter.generic_parameter.as_ref() == generic.as_ref() {
                        parameter.borrowed = true;
                        parameter.mutable_borrow = true;
                    }
                }
                continue;
            }
            if let Some(generic) = generic.as_ref()
                && specialization.checked_pointer_integer.as_ref() == Some(generic)
                && let Some(native) = select_checked_pointer_integer(
                    &bounds,
                    &answers,
                    &normalize_projected_rust_names,
                )
            {
                let selected =
                    crate::rust_interop::projection::ProjectedType::RustInt(native.to_owned());
                specialization.projected_parameters[0].ty = selected.clone();
                specialization
                    .substitutions
                    .insert(generic.clone(), selected.clone());
                if let [argument] = specialization.generic_arguments.as_mut_slice() {
                    *argument = selected;
                }
                continue;
            }
            let bound = bounds
                .iter()
                .find(|bound| {
                    answers.get(&crate::rust_interop::BoundQuestion {
                        rust_type: normalize_projected_rust_names(&bound.direct_rust_type),
                        rust_bound: normalize_projected_rust_names(&bound.rust_bound),
                        inferred_parameters: bound.inferred_parameters.clone(),
                    }) != Some(&crate::rust_interop::ProbeAnswer::Yes)
                })
                .copied()
                .expect("a failed direct candidate has a failed bound");
            let question = crate::rust_interop::BoundQuestion {
                rust_type: normalize_projected_rust_names(&bound.direct_rust_type),
                rust_bound: normalize_projected_rust_names(&bound.rust_bound),
                inferred_parameters: bound.inferred_parameters.clone(),
            };
            let unit = &package.units[specialization.unit];
            let call_name = &specialization.operation_name;
            let native_name = crate::rust_ir::rust_type_constructor(&bound.direct_rust_type)
                .and_then(|path| path.rsplit("::").next().map(str::to_owned))
                .unwrap_or_else(|| bound.direct_rust_type.clone());
            let subject = if bound.receiver_call.is_some() {
                format!("native receiver of projected operation `{call_name}`")
            } else {
                generic.as_ref().map_or_else(
                    || format!("projected result destination `{}`", specialization.value_type),
                    |_| format!("input to projected operation `{call_name}` with native type `{native_name}`"),
                )
            };
            let displayed_bound = crate::rust_ir::format_rust_bound(&bound.rust_bound);
            let message = match answers.get(&question) {
                Some(crate::rust_interop::ProbeAnswer::Unknown { reason }) => format!(
                    "{subject} could not be proven against `{displayed_bound}`: {}",
                    oracle_diagnostic_summary(reason)
                ),
                Some(
                    crate::rust_interop::ProbeAnswer::No | crate::rust_interop::ProbeAnswer::Yes,
                ) => format!("{subject} does not satisfy `{displayed_bound}`"),
                Some(crate::rust_interop::ProbeAnswer::Unnameable) | None => format!(
                    "projection oracle returned no answer for {subject} against `{displayed_bound}`"
                ),
            };
            let mut diagnostic = Diagnostic::error("T0119", message, specialization.span);
            if bound.receiver_call.is_some() {
                diagnostic = diagnostic.with_help(
                    "a native by-value generic does not declare borrowing; if a reference implementation is intended, bind `borrowed = ref value` first and pass `borrowed`",
                );
            }
            return Err(SemanticFailure {
                source: unit.source.clone(),
                diagnostics: vec![diagnostic],
            });
        }
        for parameter in &mut specialization.projected_parameters {
            if !parameter.borrowed && !parameter.mutable_borrow {
                parameter.generic_parameter = None;
            }
        }
        canonicalize_native_value_type(package, &mut specialization.value_type);
        let key = (
            specialization.span.file,
            specialization.span.start,
            specialization.span.end,
        );
        package.units[specialization.unit]
            .projected_call_specializations
            .insert(
                key,
                ProjectedCallSpecialization {
                    substitutions: specialization.substitutions,
                    generic_arguments: specialization.generic_arguments,
                    projected_result: specialization.projected_result,
                    value_type: specialization.value_type,
                    projected_parameters: specialization.projected_parameters,
                    nested_macro_inputs: specialization.nested_macro_inputs,
                    projected_receiver: specialization.projected_receiver,
                    projected_receiver_lifetime: specialization.projected_receiver_lifetime,
                    native_target: specialization.native_target,
                    direct_projected_call: specialization.direct_projected_call,
                    scoped_await_transferable: scoped_await_answers
                        .get(&(specialization.unit, specialization.span))
                        .copied(),
                    value_parameters: specialization.value_parameters,
                },
            );
    }
    super::capabilities::populate_native_capabilities(package)?;
    rebuild_typed_bindings(package)?;
    Ok(Some(first_pending_site))
}
fn oracle_diagnostic_summary(message: &str) -> String {
    const LIMIT: usize = 240;
    let summary = message
        .lines()
        .find(|line| line.trim_start().starts_with("error"))
        .or_else(|| message.lines().find(|line| !line.trim().is_empty()))
        .unwrap_or("projection proof failed")
        .trim();
    let mut characters = summary.chars();
    let concise = characters.by_ref().take(LIMIT).collect::<String>();
    if characters.next().is_some() {
        format!("{concise}…")
    } else {
        concise
    }
}

fn merge_projected_callback_shape(
    template: &crate::rust_interop::projection::ProjectedType,
    actual: &crate::rust_interop::projection::ProjectedType,
) -> crate::rust_interop::projection::ProjectedType {
    use crate::rust_interop::projection::ProjectedType;
    let (
        ProjectedType::Callback {
            carrier,
            rust_name,
            native_bound,
            native_method,
            native_result,
            native_substitutions,
            parameters: template_parameters,
            admitted_shapes: template_admitted_shapes,
            result: template_result,
            parameters_destination_selected,
            parameter_rust_types,
            retained,
            send,
            sync,
            ..
        },
        ProjectedType::Callback {
            parameters,
            parameter_borrows,
            result,
            is_async,
            invocation_mode,
            ..
        },
    ) = (template, actual)
    else {
        return actual.clone();
    };
    let mut parameter_replacements = template_parameters
        .iter()
        .zip(parameters)
        .filter_map(|(template, actual)| {
            let ProjectedType::Generic(name) = template else {
                return None;
            };
            Some((name.clone(), actual.rust_type()))
        })
        .collect::<BTreeMap<_, _>>();
    for (native, actual) in parameter_rust_types.iter().zip(parameters) {
        let mut generic = native.trim();
        if let Some(rest) = generic.strip_prefix('&') {
            generic = rest.trim_start();
            if generic.starts_with('\'') {
                generic = generic
                    .split_once(char::is_whitespace)
                    .map_or(generic, |(_, rest)| rest.trim_start());
            }
            generic = generic.strip_prefix("mut ").unwrap_or(generic);
        }
        if generic
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
            && generic.chars().next().is_some_and(char::is_uppercase)
        {
            parameter_replacements
                .entry(generic.to_owned())
                .or_insert_with(|| actual.rust_type());
        }
    }
    ProjectedType::Callback {
        carrier: *carrier,
        rust_name: rust_name.clone(),
        native_bound: native_bound
            .as_ref()
            .map(|bound| crate::rust_ir::instantiate_rust_generics(bound, &parameter_replacements)),
        native_method: native_method.clone(),
        native_result: native_result.as_ref().map(|result| {
            crate::rust_ir::instantiate_rust_generics(result, &parameter_replacements)
        }),
        native_substitutions: native_substitutions.clone(),
        admitted_shapes: template_admitted_shapes.clone(),
        parameters_destination_selected: *parameters_destination_selected,
        parameters: parameters.clone(),
        parameter_borrows: parameter_borrows.clone(),
        parameter_rust_types: parameter_rust_types
            .iter()
            .map(|rust_type| {
                crate::rust_ir::instantiate_rust_generics(rust_type, &parameter_replacements)
            })
            .collect(),
        result: if matches!(
            template_result.as_ref(),
            ProjectedType::InvocationScoped { .. }
        ) {
            template_result.clone()
        } else {
            result.clone()
        },
        invocation_mode: *invocation_mode,
        is_async: *is_async,
        retained: *retained,
        send: *send,
        sync: *sync,
    }
}

fn merge_projected_callback_value_shape(
    expected: &ValueType,
    actual: &ValueType,
    projected_result: Option<&crate::rust_interop::projection::ProjectedType>,
    namespace: &str,
    region: Option<(u32, usize, usize)>,
) -> ValueType {
    let result = match projected_result {
        Some(crate::rust_interop::projection::ProjectedType::InvocationScoped {
            rust_type,
            name,
            lifetimes,
            expression_scoped,
            ..
        }) => Some(ElementType::new(ValueType::InvocationScopedNative {
            rust_type: rust_type.clone(),
            concrete: true,
            family: ObjectIdentity::new(namespace.to_owned(), name.clone()),
            lifetimes: lifetimes.clone(),
            expression_scoped: *expression_scoped,
            region,
        })),
        _ => None,
    };
    match (expected, actual) {
        (
            ValueType::Function(_, _, expected_effects),
            ValueType::Function(actual_parameters, actual_result, _),
        ) => ValueType::Function(
            actual_parameters.clone(),
            result.unwrap_or_else(|| actual_result.clone()),
            expected_effects.clone(),
        ),
        (
            ValueType::AsyncFunction(_, _, expected_transferability, expected_effects),
            ValueType::AsyncFunction(actual_parameters, actual_result, _, _),
        ) => ValueType::AsyncFunction(
            actual_parameters.clone(),
            result.unwrap_or_else(|| actual_result.clone()),
            *expected_transferability,
            expected_effects.clone(),
        ),
        _ => actual.clone(),
    }
}

/// The default projected signature widens native integers to `int`. At a
/// specialized callback input, keep the physical width when the source already
/// declares that precise integer. References and result types have separate
/// authority and conversion rules.
fn select_exact_callback_integer_inputs(
    projected: &mut crate::rust_interop::projection::ProjectedType,
    actual: &ValueType,
) {
    use crate::rust_interop::projection::ProjectedType;
    let ProjectedType::Callback {
        parameters,
        parameter_rust_types,
        parameter_borrows,
        admitted_shapes,
        ..
    } = projected
    else {
        return;
    };
    let (ValueType::Function(actual, ..) | ValueType::AsyncFunction(actual, ..)) = actual else {
        return;
    };
    if !admitted_shapes.is_empty() {
        return;
    }
    for (((parameter, native), borrowed), source) in parameters
        .iter_mut()
        .zip(parameter_rust_types)
        .zip(parameter_borrows)
        .zip(actual)
    {
        let ValueType::Scalar(scalar) = source.value_type_ref() else {
            continue;
        };
        if !*borrowed
            && matches!(parameter, ProjectedType::Int | ProjectedType::RustInt(_))
            && scalar.rust_type() == Some(native.trim())
        {
            *parameter = ProjectedType::FixedInt(native.trim().to_owned());
        }
    }
}

fn select_exact_callback_source_inputs(
    source: &mut ValueType,
    projected: &crate::rust_interop::projection::ProjectedType,
    actual: &ValueType,
) {
    use crate::rust_interop::projection::ProjectedType;
    let ProjectedType::Callback { parameters, .. } = projected else {
        return;
    };
    let (ValueType::Function(source, ..) | ValueType::AsyncFunction(source, ..)) = source else {
        return;
    };
    let (ValueType::Function(actual, ..) | ValueType::AsyncFunction(actual, ..)) = actual else {
        return;
    };
    for ((source, projected), actual) in source.iter_mut().zip(parameters).zip(actual) {
        if let (
            ValueType::Scalar(ScalarType::Int),
            ProjectedType::FixedInt(native),
            ValueType::Scalar(actual),
        ) = (source.value_type_ref(), projected, actual.value_type_ref())
            && actual.rust_type() == Some(native.as_str())
        {
            *source.value_type_mut() = ValueType::Scalar(*actual);
        }
    }
}

fn validate_projected_callback_source_shape(
    package: &SemanticPackage,
    projected: &crate::rust_interop::projection::ProjectedType,
    actual: &ValueType,
) -> Result<(), String> {
    use crate::rust_interop::projection::ProjectedType;
    let ProjectedType::Callback {
        parameters,
        admitted_shapes,
        is_async,
        ..
    } = projected
    else {
        return Ok(());
    };
    let (actual_parameters, actual_async) = match actual {
        ValueType::Function(parameters, ..) => (parameters, false),
        ValueType::AsyncFunction(parameters, ..) => (parameters, true),
        _ => return Err(format!("expected a callback, actual `{actual}`")),
    };
    let shapes = if admitted_shapes.is_empty() {
        std::slice::from_ref(parameters)
    } else {
        admitted_shapes.as_slice()
    };
    let accepted = actual_async == *is_async
        && shapes.iter().any(|shape| {
            if shape.len() != actual_parameters.len() {
                return false;
            }
            let mut bindings = BTreeMap::new();
            shape
                .iter()
                .zip(actual_parameters)
                .all(|(expected, actual)| {
                    let Some(expected) = closed_projected_value_type(package, expected) else {
                        return false;
                    };
                    let expected = &expected;
                    let actual = actual.value_type_ref();
                    // Borrow authority and exact native producer types are checked
                    // by the selected callback ABI; match payload shapes here.
                    let actual = match actual {
                        ValueType::Reference(inner)
                        | ValueType::MutableReference(inner)
                        | ValueType::SharedReference(inner) => inner.value_type_ref(),
                        _ => actual,
                    };
                    value_types_compatible(&[], expected, actual)
                        && super::calls::bind_projected_generics(expected, actual, &mut bindings)
                            .is_ok()
                })
        });
    if accepted {
        return Ok(());
    }
    let shapes = shapes
        .iter()
        .map(|shape| {
            let parameters = shape
                .iter()
                .map(ProjectedType::terrane_name)
                .collect::<Vec<_>>()
                .join(", ");
            format!("({parameters})")
        })
        .collect::<Vec<_>>()
        .join(" or ");
    let expected_async = if *is_async { "async " } else { "" };
    Err(format!(
        "expected {expected_async}callback with parameters {shapes}, actual `{actual}`"
    ))
}

fn bind_projected_callback_generics(
    package: &SemanticPackage,
    expected: &ValueType,
    actual: &ValueType,
    actual_projected_result: Option<&crate::rust_interop::projection::ProjectedType>,
    bindings: &mut BTreeMap<String, ValueType>,
    projected_bindings: &mut BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
    allow_destination_selected_parameters: bool,
) -> Result<(), String> {
    let (
        ValueType::Function(expected_parameters, expected_result, _)
        | ValueType::AsyncFunction(expected_parameters, expected_result, _, _),
        ValueType::Function(actual_parameters, actual_result, _)
        | ValueType::AsyncFunction(actual_parameters, actual_result, _, _),
    ) = (expected, actual)
    else {
        return super::calls::bind_projected_generics(expected, actual, bindings);
    };
    if expected_parameters.len() == actual_parameters.len() {
        for (expected, actual) in expected_parameters.iter().zip(actual_parameters) {
            let expected = expected.value_type_ref();
            let actual = actual.value_type_ref();
            let actual = match (expected, actual) {
                (
                    ValueType::ProjectedGeneric(_),
                    ValueType::Reference(inner) | ValueType::SharedReference(inner),
                ) => inner.value_type_ref(),
                _ => actual,
            };
            super::calls::bind_projected_generics(expected, actual, bindings)?;
        }
    } else if !allow_destination_selected_parameters {
        return super::calls::bind_projected_generics(expected, actual, bindings);
    }
    if let Some(actual_projected_result) = actual_projected_result {
        let expected_projected_result =
            destination_projected_type(package, expected_result.value_type_ref())?;
        return bind_projected_native_generics(
            &expected_projected_result,
            actual_projected_result,
            projected_bindings,
        );
    }
    super::calls::bind_projected_generics(
        expected_result.value_type_ref(),
        actual_result.value_type_ref(),
        bindings,
    )
}

fn contextual_scoped_replacements(
    unit: &SemanticUnit,
    node: &SyntaxNode,
    template: &str,
) -> BTreeMap<String, String> {
    fn collect(
        unit: &SemanticUnit,
        node: &SyntaxNode,
        template_arguments: &[String],
        replacements: &mut BTreeMap<String, String>,
    ) {
        if let Some(ValueType::InvocationScopedNative { rust_type, .. }) =
            infer_value_type(unit, node, &unit.typed_bindings)
                .ok()
                .flatten()
        {
            let actual_arguments = crate::rust_ir::rust_type_arguments(&rust_type);
            if actual_arguments.len() == template_arguments.len() {
                for (template, actual) in template_arguments.iter().zip(actual_arguments) {
                    if template
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                        && template != &actual
                    {
                        replacements.entry(template.clone()).or_insert(actual);
                    }
                }
            }
        }
        for child in &node.children {
            collect(unit, child, template_arguments, replacements);
        }
    }
    let template_arguments = crate::rust_ir::rust_type_arguments(template);
    let mut replacements = BTreeMap::new();
    for child in &node.children {
        collect(unit, child, &template_arguments, &mut replacements);
    }
    replacements
}
fn projected_call_result<'a>(
    package: &SemanticPackage,
    unit: &'a SemanticUnit,
    mut node: &'a SyntaxNode,
) -> Option<crate::rust_interop::projection::ProjectedType> {
    let mut visited = BTreeSet::new();
    loop {
        if node.kind == SyntaxKind::GroupExpression {
            node = node.children.first()?;
        } else if node.kind == SyntaxKind::Name {
            if let Some(value_type) = infer_value_type(unit, node, &unit.typed_bindings)
                .ok()
                .flatten()
                && let Ok(projected) = destination_projected_type(package, &value_type)
            {
                return Some(projected);
            }
            let binding = unit.typed_bindings.iter().rev().find(|binding| {
                binding.name == node_text(&unit.source, node)
                    && binding.is_visible_at(unit.source.id(), node.span.start)
            })?;
            if !visited.insert((binding.span.file, binding.span.start, binding.span.end)) {
                return None;
            }
            node = find_binding_initializer(&unit.tree.root, binding.span)?;
        } else {
            break;
        }
    }
    if let Some(value_type @ ValueType::InvocationScopedNative { .. }) = unit
        .selected_expression_types
        .get(&(node.span.file, node.span.start, node.span.end))
        && let Ok(mut projected) = destination_projected_type(package, value_type)
    {
        if let crate::rust_interop::projection::ProjectedType::InvocationScoped {
            rust_type, ..
        } = &mut projected
        {
            let replacements = contextual_scoped_replacements(unit, node, rust_type);
            *rust_type = crate::rust_ir::instantiate_rust_generics(rust_type, &replacements);
        }
        return Some(projected);
    }
    if let Some(specialization) =
        unit.projected_call_specializations
            .get(&(node.span.file, node.span.start, node.span.end))
    {
        return Some(specialization.projected_result.clone());
    }
    let [callee, _] = node.children.as_slice() else {
        return None;
    };
    projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(node)).map(
        |function| scoped_receiver_result(package, unit, callee, function, function.result.clone()),
    )
}

#[derive(Clone)]
struct CallbackFunctionResult {
    projected: crate::rust_interop::projection::ProjectedType,
    value_type: ValueType,
}

fn callback_expression_result(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Option<CallbackFunctionResult> {
    let mut node = node;
    while node.kind == SyntaxKind::GroupExpression {
        node = node.children.first()?;
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first()
        && callee.kind == SyntaxKind::Name
        && unit.functions.iter().any(|contract| {
            contract.name == node_text(&unit.source, callee)
                && matches!(
                    contract.return_type,
                    Some(ValueType::InvocationScopedNative {
                        concrete: false,
                        ..
                    })
                )
        })
    {
        // A call within the same unresolved scoped-function graph contributes no new concrete
        // producer. Concrete return sites in that graph establish the converged result.
        return None;
    }
    let value_type = unit
        .selected_expression_types
        .get(&(node.span.file, node.span.start, node.span.end))
        .cloned()
        .or_else(|| {
            infer_value_type(unit, node, &unit.typed_bindings)
                .ok()
                .flatten()
        })?;
    let projected = projected_call_result(package, unit, node)
        .or_else(|| destination_projected_type(package, &value_type).ok())?;
    Some(CallbackFunctionResult {
        projected,
        value_type,
    })
}

fn forwarded_callback_function_span(
    unit: &SemanticUnit,
    value: &SyntaxNode,
    visited_bindings: &mut BTreeSet<(u32, usize, usize)>,
) -> Option<Span> {
    let mut value = value;
    while value.kind == SyntaxKind::GroupExpression {
        value = value.children.first()?;
    }
    if value.kind == SyntaxKind::CallExpression
        && let Some(callee) = value.children.first()
        && callee.kind == SyntaxKind::Name
        && let Some(contract) =
            resolved_function_contract(unit, node_text(&unit.source, callee), callee.span.start)
        && matches!(
            contract.return_type,
            Some(ValueType::InvocationScopedNative {
                concrete: false,
                ..
            })
        )
        && find_node_by_span(&unit.tree.root, contract.span)
            .is_some_and(|node| node.kind == SyntaxKind::FunctionDeclaration)
    {
        return Some(contract.span);
    }
    if value.kind != SyntaxKind::Name {
        return None;
    }
    let binding = unit
        .typed_bindings
        .iter()
        .filter(|binding| {
            binding.name == node_text(&unit.source, value)
                && binding.is_visible_at(unit.source.id(), value.span.start)
        })
        .max_by_key(|binding| binding.visible_from)?;
    let key = (binding.span.file, binding.span.start, binding.span.end);
    if !visited_bindings.insert(key) {
        return None;
    }
    let declaration = find_node_by_span(&unit.tree.root, binding.span)?;
    let initializer = declaration.children.last()?;
    forwarded_callback_function_span(unit, initializer, visited_bindings)
}

#[derive(Clone)]
struct CallbackFunctionFacts {
    span: Span,
    direct_results: Vec<CallbackFunctionResult>,
    forwarded_returns: Vec<Span>,
}

fn collect_callback_function_facts(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    facts: &mut CallbackFunctionFacts,
) {
    if node.kind == SyntaxKind::ReturnStatement
        && let Some(value) = node.children.first()
    {
        if let Some(span) = forwarded_callback_function_span(unit, value, &mut BTreeSet::new()) {
            facts.forwarded_returns.push(span);
        } else if let Some(result) = callback_expression_result(package, unit, value) {
            facts.direct_results.push(result);
        }
        return;
    }
    for child in &node.children {
        collect_callback_function_facts(package, unit, child, facts);
    }
}

fn anonymous_callback_node<'a>(
    unit: &'a SemanticUnit,
    value: &'a SyntaxNode,
) -> Option<&'a SyntaxNode> {
    if value.kind == SyntaxKind::AnonymousFunction {
        return Some(value);
    }
    if value.kind != SyntaxKind::Name {
        return None;
    }
    let name = node_text(&unit.source, value);
    let binding = unit
        .typed_bindings
        .iter()
        .filter(|binding| {
            binding.name == name && binding.is_visible_at(unit.source.id(), value.span.start)
        })
        .max_by_key(|binding| binding.visible_from)?;
    let binding = find_node_by_span(&unit.tree.root, binding.span)?;
    binding
        .children
        .iter()
        .find(|child| child.kind == SyntaxKind::AnonymousFunction)
}

pub(super) fn same_projected_native_family(
    left: &crate::rust_interop::projection::ProjectedType,
    right: &crate::rust_interop::projection::ProjectedType,
) -> bool {
    match (left, right) {
        (
            crate::rust_interop::projection::ProjectedType::InvocationScoped {
                name: left_name,
                rust_type: left_rust,
                ..
            },
            crate::rust_interop::projection::ProjectedType::InvocationScoped {
                name: right_name,
                rust_type: right_rust,
                ..
            },
        ) => {
            left_name == right_name
                && crate::rust_ir::rust_type_constructors_match(left_rust, right_rust)
        }
        _ => left == right,
    }
}

fn contextual_results(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    results: &mut BTreeMap<(u32, usize, usize), Vec<CallbackFunctionResult>>,
) {
    use crate::rust_interop::projection::ProjectedType;
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && let Some(function) =
            projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(node))
    {
        for (parameter, argument) in function.parameters.iter().zip(&arguments.children) {
            let ProjectedType::Callback {
                result,
                native_result,
                ..
            } = &parameter.ty
            else {
                continue;
            };
            let ProjectedType::InvocationScoped {
                name,
                owned,
                lifetimes,
                rust_type,
                ..
            } = result.as_ref()
            else {
                continue;
            };
            if native_result.as_ref().is_some_and(|native| {
                !crate::rust_ir::rust_type_constructors_match(native, rust_type)
            }) {
                // A trait adapter's terminal result is not necessarily its
                // callback producer contract; retain that producer's identity.
                continue;
            }
            let native = native_result.as_ref().unwrap_or(rust_type);
            let value = argument.children.last().unwrap_or(argument);
            if value.kind != SyntaxKind::Name {
                continue;
            }
            let Some(contract) =
                resolved_function_contract(unit, node_text(&unit.source, value), value.span.start)
            else {
                continue;
            };
            let base = owned.rust_type();
            let value_type = ValueType::InvocationScopedNative {
                rust_type: native.clone(),
                concrete: true,
                family: ObjectIdentity::new(unit.namespace.clone(), name.clone())
                    .with_native_projection(
                        base.split_once('<')
                            .map_or(base.clone(), |(base, _)| base.to_owned()),
                    ),
                lifetimes: lifetimes.clone(),
                expression_scoped: false,
                region: None,
            };
            let mut projected = result.as_ref().clone();
            if let ProjectedType::InvocationScoped { rust_type, .. } = &mut projected {
                rust_type.clone_from(native);
            }
            results
                .entry((contract.span.file, contract.span.start, contract.span.end))
                .or_default()
                .push(CallbackFunctionResult {
                    projected,
                    value_type,
                });
        }
    }
    for child in &node.children {
        contextual_results(package, unit, child, results);
    }
}
fn resolve_callback_function_results(
    package: &SemanticPackage,
    unit: &SemanticUnit,
) -> Vec<(Span, CallbackFunctionResult)> {
    let mut contexts = BTreeMap::new();
    contextual_results(package, unit, &unit.tree.root, &mut contexts);
    let mut facts = unit
        .functions
        .iter()
        .filter(|contract| {
            matches!(
                contract.return_type,
                Some(ValueType::InvocationScopedNative {
                    concrete: false,
                    ..
                })
            )
        })
        .filter_map(|contract| {
            let function = find_node_by_span(&unit.tree.root, contract.span)?;
            let mut facts = CallbackFunctionFacts {
                span: contract.span,
                direct_results: Vec::new(),
                forwarded_returns: Vec::new(),
            };
            collect_callback_function_facts(package, unit, function, &mut facts);
            // A scoped function's consumer selects its result, even when the
            // producer is a different native builder closed through Into.
            if let Some(context) =
                contexts.get(&(contract.span.file, contract.span.start, contract.span.end))
            {
                facts.direct_results.clone_from(context);
            }
            for result in &mut facts.direct_results {
                contextualize_callback_value_type(unit, &mut result.value_type, &[contract.span]);
            }
            Some(facts)
        })
        .collect::<Vec<_>>();
    facts.sort_by_key(|facts| (facts.span.file, facts.span.start, facts.span.end));
    let mut candidates = facts
        .iter()
        .map(|facts| {
            facts.direct_results.iter().fold(
                Vec::<CallbackFunctionResult>::new(),
                |mut results, result| {
                    if !results.iter().any(|candidate| {
                        same_projected_native_family(&candidate.projected, &result.projected)
                    }) {
                        results.push(result.clone());
                    }
                    results
                },
            )
        })
        .collect::<Vec<_>>();
    loop {
        let previous = candidates.clone();
        for (index, function) in facts.iter().enumerate() {
            for forwarded in &function.forwarded_returns {
                let Some(callee) = facts.iter().position(|facts| facts.span == *forwarded) else {
                    continue;
                };
                for result in &previous[callee] {
                    if !candidates[index].iter().any(|candidate| {
                        same_projected_native_family(&candidate.projected, &result.projected)
                    }) {
                        candidates[index].push(result.clone());
                    }
                }
            }
        }
        if candidates
            .iter()
            .zip(&previous)
            .all(|(current, previous)| current.len() == previous.len())
        {
            break;
        }
    }
    facts
        .into_iter()
        .zip(candidates)
        .filter_map(|(facts, mut candidates)| {
            (candidates.len() == 1).then(|| (facts.span, candidates.remove(0)))
        })
        .collect()
}

fn projected_callback_function_result(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    value: &SyntaxNode,
) -> Option<CallbackFunctionResult> {
    let name = node_text(&unit.source, value);
    let span = resolved_function_contract(unit, name, value.span.start)?.span;
    let value_type = unit
        .invocation_scoped_function_results
        .get(&(span.file, span.start, span.end))?
        .clone();
    let projected = destination_projected_type(package, &value_type).ok()?;
    Some(CallbackFunctionResult {
        projected,
        value_type,
    })
}

fn contextualize_callback_value_type(
    unit: &SemanticUnit,
    value_type: &mut ValueType,
    callback_spans: &[Span],
) {
    fn collect(
        unit: &SemanticUnit,
        node: &SyntaxNode,
        template_arguments: &[String],
        replacements: &mut BTreeMap<String, String>,
    ) {
        if let Ok(Some(ValueType::InvocationScopedNative {
            rust_type: actual, ..
        })) = infer_value_type(unit, node, &unit.typed_bindings)
        {
            let actual_arguments = crate::rust_ir::rust_type_arguments(&actual);
            if actual_arguments.len() == template_arguments.len() {
                for (template, actual) in template_arguments.iter().zip(actual_arguments) {
                    if template
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                        && template != &actual
                    {
                        replacements.entry(template.clone()).or_insert(actual);
                    }
                }
            }
        }
        for child in &node.children {
            collect(unit, child, template_arguments, replacements);
        }
    }

    let ValueType::InvocationScopedNative { rust_type, .. } = value_type else {
        return;
    };
    let template_arguments = crate::rust_ir::rust_type_arguments(rust_type);
    let mut replacements = BTreeMap::new();
    for span in callback_spans {
        if let Some(function) = find_node_by_span(&unit.tree.root, *span) {
            collect(unit, function, &template_arguments, &mut replacements);
        }
    }
    *rust_type = crate::rust_ir::instantiate_rust_generics(rust_type, &replacements);
}

fn substitute_native_type_parameters(
    value_type: &mut ValueType,
    bindings: &BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
) {
    let ValueType::InvocationScopedNative { rust_type, .. } = value_type else {
        return;
    };
    let replacements = bindings
        .iter()
        .map(|(name, projected)| (name.clone(), projected.rust_type()))
        .collect();
    *rust_type = crate::rust_ir::instantiate_rust_generics(rust_type, &replacements);
}

fn native_generic_argument(
    projected: &crate::rust_interop::projection::ProjectedType,
    formal_borrowed: bool,
) -> crate::rust_interop::projection::ProjectedType {
    if formal_borrowed
        && let crate::rust_interop::projection::ProjectedType::Reference { inner, .. } = projected
    {
        return inner.as_ref().clone();
    }
    projected.clone()
}

fn bind_projected_native_generics(
    expected: &crate::rust_interop::projection::ProjectedType,
    actual: &crate::rust_interop::projection::ProjectedType,
    bindings: &mut BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
) -> Result<(), String> {
    use crate::rust_interop::projection::ProjectedType;
    if let ProjectedType::Generic(name) = expected {
        if let Some(previous) = bindings.get(name) {
            return projected_types_share_concrete_rust_representation(previous, actual)
                .then_some(())
                .ok_or_else(|| name.clone());
        }
        bindings.insert(name.clone(), actual.clone());
        return Ok(());
    }
    match (expected, actual) {
        (
            ProjectedType::Reference {
                inner: expected,
                mutable: expected_mutable,
                ..
            },
            ProjectedType::Reference {
                inner: actual,
                mutable: actual_mutable,
                ..
            },
        ) if expected_mutable == actual_mutable => {
            bind_projected_native_generics(expected, actual, bindings)
        }
        (
            ProjectedType::Foreign {
                base_rust_path: expected_path,
                arguments: expected_arguments,
                ..
            },
            ProjectedType::Foreign {
                base_rust_path: actual_path,
                arguments: actual_arguments,
                ..
            },
        ) if expected_path == actual_path && expected_arguments.len() == actual_arguments.len() => {
            for (expected, actual) in expected_arguments.iter().zip(actual_arguments) {
                bind_projected_native_generics(expected, actual, bindings)?;
            }
            Ok(())
        }
        (
            ProjectedType::InvocationScoped {
                name: expected_name,
                owned: expected_owned,
                ..
            },
            ProjectedType::InvocationScoped {
                name: actual_name,
                owned: actual_owned,
                ..
            },
        ) if expected_name == actual_name => {
            bind_projected_native_generics(expected_owned, actual_owned, bindings)
        }
        (ProjectedType::Optional(expected), ProjectedType::Optional(actual))
        | (
            ProjectedType::Sequence { item: expected, .. },
            ProjectedType::Sequence { item: actual, .. },
        )
        | (ProjectedType::Set { item: expected, .. }, ProjectedType::Set { item: actual, .. })
        | (
            ProjectedType::AsyncIterationStep(expected),
            ProjectedType::AsyncIterationStep(actual),
        ) => bind_projected_native_generics(expected, actual, bindings),
        (ProjectedType::Optional(expected), actual) if actual != &ProjectedType::None => {
            bind_projected_native_generics(expected, actual, bindings)
        }
        (ProjectedType::Tuple(expected), ProjectedType::Tuple(actual))
            if expected.len() == actual.len() =>
        {
            for (expected, actual) in expected.iter().zip(actual) {
                bind_projected_native_generics(expected, actual, bindings)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn rust_type_text_equal(left: &str, right: &str) -> bool {
    left.chars()
        .filter(|character| !character.is_whitespace())
        .eq(right.chars().filter(|character| !character.is_whitespace()))
}

fn projected_destination_parameter_index(
    unit: &SemanticUnit,
    parameters: &[crate::rust_interop::projection::ProjectedParameter],
    arguments: &SyntaxNode,
    value: &SyntaxNode,
) -> Option<usize> {
    (0..parameters.len()).find(|&index| {
        super::bindings::projected_argument_for_parameter(unit, parameters, arguments, index)
            .is_some_and(|argument| argument.span == value.span)
    })
}

#[derive(Clone, Copy, Default)]
struct ProjectedDestinationContext<'a> {
    value_type: Option<&'a ValueType>,
    projected_type: Option<&'a crate::rust_interop::projection::ProjectedType>,
}

impl<'a> ProjectedDestinationContext<'a> {
    fn source(value_type: Option<&'a ValueType>) -> Self {
        Self {
            value_type,
            projected_type: None,
        }
    }

    fn project(
        self,
        package: &SemanticPackage,
    ) -> Result<
        Option<std::borrow::Cow<'a, crate::rust_interop::projection::ProjectedType>>,
        DestinationProjectionError,
    > {
        if let Some(projected) = self.projected_type
            && !projected.contains_open_generic()
        {
            Ok(Some(std::borrow::Cow::Borrowed(projected)))
        } else {
            self.value_type
                .map(|value_type| {
                    destination_projected_type(package, value_type).map(std::borrow::Cow::Owned)
                })
                .transpose()
        }
    }
}

fn collect_projected_destinations(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    expected: ProjectedDestinationContext<'_>,
    function_return: Option<&ValueType>,
    unit_index: usize,
    pending: &mut Vec<PendingProjectedSpecialization>,
) -> Result<(), SemanticFailure> {
    if collect_projected_destination_node(
        package,
        unit,
        node,
        expected,
        function_return,
        unit_index,
        pending,
    )? {
        return Ok(());
    }
    let transparent_destination = matches!(node.kind, SyntaxKind::GroupExpression)
        || (node.kind == SyntaxKind::UnaryExpression
            && node_text(&unit.source, node)
                .trim_start()
                .starts_with("await "));
    for child in &node.children {
        collect_projected_destinations(
            package,
            unit,
            child,
            if transparent_destination {
                expected
            } else {
                ProjectedDestinationContext::default()
            },
            function_return,
            unit_index,
            pending,
        )?;
    }
    Ok(())
}

fn is_native_from_callee(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> bool {
    node.type_designator_head().is_some_and(|head| {
        head.kind == SyntaxKind::StaticMemberExpression
            && head
                .children
                .get(1)
                .is_some_and(|member| node_text(&unit.source, member) == "from")
            && projected_function_for_call(package, unit, node, false)
                .and_then(crate::rust_interop::projection::conversions::from_destination)
                .is_some()
    })
}

#[inline(never)]
#[expect(
    clippy::too_many_lines,
    reason = "destination contexts preserve specialization and diagnostic order"
)]
fn collect_projected_destination_node(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    expected: ProjectedDestinationContext<'_>,
    function_return: Option<&ValueType>,
    unit_index: usize,
    pending: &mut Vec<PendingProjectedSpecialization>,
) -> Result<bool, SemanticFailure> {
    fn collect_inputs(
        package: &SemanticPackage,
        unit: &SemanticUnit,
        value: &SyntaxNode,
        function_result: Option<&ValueType>,
        unit_index: usize,
        pending: &mut Vec<PendingProjectedSpecialization>,
    ) -> Result<(), SemanticFailure> {
        if value.kind == SyntaxKind::CallExpression
            && let Some(callee) = value.children.first()
            && super::bindings::projected_macro_for_call(package, unit, callee).is_some()
        {
            for argument in value
                .children
                .get(1)
                .into_iter()
                .flat_map(|arguments| &arguments.children)
            {
                collect_inputs(
                    package,
                    unit,
                    argument.children.last().unwrap_or(argument),
                    function_result,
                    unit_index,
                    pending,
                )?;
            }
            return Ok(());
        }
        if value.kind == SyntaxKind::GroupExpression {
            for child in &value.children {
                collect_inputs(package, unit, child, function_result, unit_index, pending)?;
            }
            return Ok(());
        }
        collect_projected_destinations(
            package,
            unit,
            value,
            ProjectedDestinationContext::default(),
            function_result,
            unit_index,
            pending,
        )
    }
    if node.kind == SyntaxKind::StaticMemberExpression && is_native_from_callee(package, unit, node)
    {
        return Err(failure(
            &unit.source,
            "T0119",
            "native From requires a direct call with a concrete input",
            node.span,
        ));
    }
    if let Some(specialization) =
        unit.projected_call_specializations
            .get(&(node.span.file, node.span.start, node.span.end))
    {
        if node.kind == SyntaxKind::CallExpression
            && let [callee, arguments] = node.children.as_slice()
        {
            if projected_macro_for_call(package, unit, callee).is_some() {
                for argument in &arguments.children {
                    collect_inputs(
                        package,
                        unit,
                        argument.children.last().unwrap_or(argument),
                        function_return,
                        unit_index,
                        pending,
                    )?;
                }
            } else {
                for argument in &arguments.children {
                    let value = argument.children.last().unwrap_or(argument);
                    let parameter_index = projected_destination_parameter_index(
                        unit,
                        &specialization.projected_parameters,
                        arguments,
                        value,
                    );
                    collect_projected_destinations(
                        package,
                        unit,
                        value,
                        ProjectedDestinationContext {
                            value_type: parameter_index
                                .and_then(|index| specialization.value_parameters.get(index))
                                .and_then(Option::as_ref),
                            projected_type: parameter_index
                                .and_then(|index| specialization.projected_parameters.get(index))
                                .map(|parameter| &parameter.ty),
                        },
                        function_return,
                        unit_index,
                        pending,
                    )?;
                }
            }
            return Ok(true);
        }
        for child in &node.children {
            collect_projected_destinations(
                package,
                unit,
                child,
                ProjectedDestinationContext::default(),
                function_return,
                unit_index,
                pending,
            )?;
        }
        return Ok(true);
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && let Some(item) = projected_macro_for_call(package, unit, callee)
    {
        let binding = super::macros::macro_binding(package, unit, item, node.span)?;
        let destination = expected.value_type.ok_or_else(|| {
            failure(
                &unit.source,
                "T0119",
                "native macro invocation requires a concrete result destination",
                node.span,
            )
        })?;
        let projected_result =
            destination_projected_type(package, destination).map_err(|error| {
                failure(
                    &unit.source,
                    "T0119",
                    format!("native macro result cannot be projected: {error}"),
                    node.span,
                )
            })?;
        let joint_graph = matches!(
            destination,
            ValueType::InvocationScopedNative { concrete: true, .. }
        ) || matches!(
            function_return,
            Some(ValueType::InvocationScopedNative { concrete: true, .. })
        );
        let (projected_parameters, nested_macro_inputs) =
            super::macros::macro_parameters(package, unit, arguments, binding, joint_graph)?;
        pending.push(PendingProjectedSpecialization {
            unit: unit_index,
            span: node.span,
            operation_name: item.name.clone(),
            substitutions: BTreeMap::new(),
            generic_arguments: Vec::new(),
            projected_result,
            value_type: destination.clone(),
            value_parameters: vec![None; projected_parameters.len()],
            projected_parameters,
            nested_macro_inputs,
            projected_receiver: None,
            projected_receiver_lifetime: None,
            native_target: None,
            direct_projected_call: true,
            bounds: Vec::new(),
            checked_pointer_integer: None,
            native_construction: None,
            scoped_await: None,
        });
        let input_start = pending.len();
        for argument in &arguments.children {
            collect_inputs(
                package,
                unit,
                argument.children.last().unwrap_or(argument),
                function_return,
                unit_index,
                pending,
            )?;
        }
        if matches!(
            destination,
            ValueType::InvocationScopedNative { concrete: true, .. }
        ) || matches!(
            function_return,
            Some(ValueType::InvocationScopedNative { concrete: true, .. })
        ) {
            // The native callback closes producer lifetimes jointly with the macro.
            // A detached higher-ranked assertion would demand an unrelated lifetime.
            for producer in &mut pending[input_start..] {
                producer.bounds.clear();
                if producer.generic_arguments.iter().any(|argument| {
                    matches!(
                        argument,
                        crate::rust_interop::projection::ProjectedType::Generic(_)
                    )
                }) {
                    producer.generic_arguments.clear();
                }
            }
        }
        return Ok(true);
    }
    specialize_projected_destination(package, unit, node, expected, unit_index, pending)?;

    if is_function_node(node) {
        let return_type = unit
            .invocation_scoped_function_results
            .get(&(node.span.file, node.span.start, node.span.end))
            .cloned()
            .or_else(|| {
                unit.functions
                    .iter()
                    .find(|contract| contract.span == node.span)
                    .and_then(|contract| contract.return_type.clone())
            });
        let graph_start = pending.len();
        for child in &node.children {
            collect_projected_destinations(
                package,
                unit,
                child,
                ProjectedDestinationContext::default(),
                return_type.as_ref(),
                unit_index,
                pending,
            )?;
        }
        if matches!(
            return_type,
            Some(ValueType::InvocationScopedNative { concrete: true, .. })
        ) {
            // The complete callback, including ordinary builders around macros,
            // closes its native loans in the final backend check.
            for producer in &mut pending[graph_start..] {
                producer.bounds.clear();
            }
        }
        return Ok(true);
    }
    if node.kind == SyntaxKind::ReturnStatement {
        for child in &node.children {
            collect_projected_destinations(
                package,
                unit,
                child,
                ProjectedDestinationContext::source(function_return),
                function_return,
                unit_index,
                pending,
            )?;
        }
        return Ok(true);
    }
    if matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment) {
        // The parser appends an initializer as the final binding/assignment child.
        // Declaration metadata is otherwise final, so exclude those non-value kinds explicitly.
        let initializer = node.children.last().filter(|child| {
            !matches!(
                child.kind,
                SyntaxKind::Name
                    | SyntaxKind::Visibility
                    | SyntaxKind::DeclarationQualifier
                    | SyntaxKind::TypeExpression
                    | SyntaxKind::FieldMetadata
            )
        });
        let written_destination = node
            .children
            .iter()
            .any(|child| child.kind == SyntaxKind::TypeExpression)
            .then(|| {
                unit.typed_bindings
                    .iter()
                    .rev()
                    .find(|binding| binding.span == node.span)
                    .map(|binding| binding.value_type.clone())
            })
            .flatten()
            .or_else(|| {
                (node.kind == SyntaxKind::Assignment)
                    .then(|| node.children.first())
                    .flatten()
                    .filter(|target| target.kind == SyntaxKind::MemberExpression)
                    .and_then(|target| {
                        infer_member_value_type(unit, target, &unit.typed_bindings)
                            .ok()
                            .flatten()
                    })
            });
        for child in &node.children {
            collect_projected_destinations(
                package,
                unit,
                child,
                ProjectedDestinationContext::source(if Some(child) == initializer {
                    written_destination.as_ref()
                } else {
                    None
                }),
                function_return,
                unit_index,
                pending,
            )?;
        }
        return Ok(true);
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
    {
        if let Some(receiver) = callee.children.first()
            && let Some(selected) = pending
                .iter()
                .rev()
                .find(|selected| selected.span == node.span)
            && let Some(destination) =
                borrowed_receiver_destination(package, unit, receiver, &selected.substitutions)
        {
            collect_projected_destinations(
                package,
                unit,
                receiver,
                ProjectedDestinationContext::source(Some(&destination)),
                function_return,
                unit_index,
                pending,
            )?;
        } else if !is_native_from_callee(package, unit, callee) {
            collect_projected_destinations(
                package,
                unit,
                callee,
                ProjectedDestinationContext::default(),
                function_return,
                unit_index,
                pending,
            )?;
        }
        let parameter_types = match infer_value_type(unit, callee, &unit.typed_bindings) {
            Ok(Some(
                ValueType::Function(parameters, _, _)
                | ValueType::AsyncFunction(parameters, _, _, _),
            )) => parameters,
            Ok(_) | Err(_) => Vec::new(),
        };
        let projected_function = if arguments.children.is_empty() {
            None
        } else {
            projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(node))
        };
        let owner_substitutions = projected_function
            .as_ref()
            .map(|_| projected_call_owner_substitutions(package, unit, callee))
            .transpose()
            .map_err(|reason| failure(&unit.source, "T0129", reason, callee.span))?
            .unwrap_or_default();
        for (index, argument) in arguments.children.iter().enumerate() {
            let value = argument.children.last().unwrap_or(argument);
            let parameter_index = projected_function.as_ref().and_then(|function| {
                projected_destination_parameter_index(unit, &function.parameters, arguments, value)
            });
            let projected_destination = projected_function
                .as_ref()
                .and_then(|function| {
                    parameter_index.and_then(|index| function.parameters.get(index))
                })
                .map(|parameter| {
                    owner_substitutions.iter().fold(
                        std::borrow::Cow::Borrowed(&parameter.ty),
                        |ty, (name, selected)| {
                            std::borrow::Cow::Owned(substitute_projected_generic(
                                &ty, name, selected,
                            ))
                        },
                    )
                });
            collect_projected_destinations(
                package,
                unit,
                value,
                ProjectedDestinationContext {
                    value_type: parameter_types
                        .get(parameter_index.unwrap_or(index))
                        .or_else(|| {
                            parameter_types
                                .last()
                                .filter(|parameter| parameter.is_variadic())
                        })
                        .map(CallableParameterType::value_type_ref),
                    projected_type: projected_destination.as_deref(),
                },
                function_return,
                unit_index,
                pending,
            )?;
        }
        return Ok(true);
    }
    Ok(false)
}

// Keep non-recursive specialization temporaries out of the recursive syntax walk.
// In debug builds their combined frame otherwise exhausts a worker stack on
// ordinary nested expressions, even when no native call is being specialized.
#[inline(never)]
#[expect(
    clippy::too_many_lines,
    reason = "input- and destination-selected specialization share native bindings"
)]
fn specialize_projected_destination(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    expected: ProjectedDestinationContext<'_>,
    unit_index: usize,
    pending: &mut Vec<PendingProjectedSpecialization>,
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && arguments.children.is_empty()
        && is_native_from_callee(package, unit, callee)
    {
        return Err(failure(
            &unit.source,
            "T0012",
            "too few arguments for function `from`",
            node.span,
        ));
    }
    if node.kind == SyntaxKind::CallExpression
        && let [callee, arguments] = node.children.as_slice()
        && let Ok(Some(binding)) = super::bindings::projected_function_binding_for_call(
            package,
            unit,
            callee,
            crate::syntax::call_is_unsafe(node),
        )
        && let Some(function) = binding.projected()
        && (function.conditional_factory.is_some()
            || function.scoped_await.is_some()
            || function
                .generic_parameters
                .iter()
                .any(|generic| generic.input_selected)
            || matches!(
                function.result,
                crate::rust_interop::projection::ProjectedType::InvocationScoped {
                    expression_scoped: false,
                    ..
                }
            )
            || callee.children.first().is_some_and(|receiver| {
                infer_value_type(unit, receiver, &unit.typed_bindings)
                    .ok()
                    .flatten()
                    .is_some_and(|receiver| {
                        matches!(
                            receiver,
                            ValueType::InvocationScopedNative {
                                expression_scoped: false,
                                ..
                            }
                        )
                    })
            })
            || function.parameters.iter().any(|parameter| {
                matches!(
                    parameter.ty,
                    crate::rust_interop::projection::ProjectedType::Callback {
                        native_result: Some(_),
                        ..
                    }
                )
            }))
        && let Some(contract) = super::namespaces::function_contract_for_call_with_safety(
            package,
            unit,
            callee,
            crate::syntax::call_is_unsafe(node),
        )
        && (function.chain_role.is_none()
            || matches!(
                function.result,
                crate::rust_interop::projection::ProjectedType::InvocationScoped {
                    expression_scoped: false,
                    ..
                }
            )
            || function.parameters.iter().any(|parameter| {
                parameter.generic_parameter.is_some()
                    && matches!(
                        parameter.ty,
                        crate::rust_interop::projection::ProjectedType::Callback { .. }
                    )
            })
            || function
                .parameters
                .iter()
                .enumerate()
                .any(|(index, parameter)| {
                    let generic_proof = parameter.generic_parameter.as_ref().is_some_and(|name| {
                        !function.receiver_bounds.is_empty()
                            || function.generic_parameters.iter().any(|generic| {
                                generic.name == *name
                                    && generic
                                        .rust_bounds
                                        .iter()
                                        .any(|bound| !is_deferred_outlives_bound(bound))
                            })
                    });
                    if !parameter.borrows_argument() && !generic_proof {
                        return false;
                    }
                    let Some(argument) =
                        super::ownership::argument_for_parameter(unit, arguments, contract, index)
                    else {
                        return false;
                    };
                    infer_value_type(unit, argument, &unit.typed_bindings)
                        .ok()
                        .flatten()
                        .is_some_and(|actual| match actual {
                            ValueType::Reference(inner) => {
                                inner.value_type_ref().is_mutable_native_reference_target()
                            }
                            actual => actual.is_mutable_native_reference_target(),
                        })
                }))
    {
        let owner_substitutions = projected_call_owner_substitutions(package, unit, callee)
            .map_err(|reason| failure(&unit.source, "T0129", reason, callee.span))?;
        let specialize_owner = |template: &crate::rust_interop::projection::ProjectedType| {
            owner_substitutions.iter().fold(
                template.clone(),
                |specialized, (generic, projected)| {
                    substitute_projected_generic(&specialized, generic, projected)
                },
            )
        };
        let owner_rust_replacements = owner_substitutions
            .iter()
            .map(|(name, projected)| (name.clone(), projected.rust_type()))
            .collect::<BTreeMap<_, _>>();
        let designator = if callee.kind == SyntaxKind::AppliedType {
            callee.children.first().unwrap_or(callee)
        } else {
            callee
        };
        let receiver = designator
            .children
            .first()
            .and_then(|receiver| {
                infer_value_type(unit, receiver, &unit.typed_bindings)
                    .ok()
                    .flatten()
            })
            .and_then(|ty| destination_projected_type(package, &ty).ok());
        let mut function = if let Some(receiver) = receiver {
            crate::rust_interop::projection::instantiate_receiver_lifetimes(
                function,
                &receiver.rust_type(),
                &owner_rust_replacements,
            )
            .map_err(|reason| failure(&unit.source, "T0119", reason, node.span))?
            .into_owned()
        } else {
            function.clone()
        };
        function.result = specialize_owner(&function.result);
        function.rust_generic_arguments = function
            .rust_generic_arguments
            .iter()
            .map(&specialize_owner)
            .collect();
        for parameter in &mut function.parameters {
            parameter.ty = specialize_owner(&parameter.ty);
            parameter.generic_bounds = parameter
                .generic_bounds
                .iter()
                .map(|bound| {
                    crate::rust_ir::instantiate_rust_generics(bound, &owner_rust_replacements)
                })
                .collect();
            if let Some(associated_type) = &mut parameter.associated_type {
                *associated_type.ty = specialize_owner(&associated_type.ty);
            }
        }
        for generic in &mut function.generic_parameters {
            generic.rust_bounds = generic
                .rust_bounds
                .iter()
                .map(|bound| {
                    crate::rust_ir::instantiate_rust_generics(bound, &owner_rust_replacements)
                })
                .collect();
            generic.default = generic.default.as_ref().map(specialize_owner);
        }
        if let Some(destination_result) = &mut function.destination_result {
            destination_result.bound_roots = destination_result
                .bound_roots
                .iter()
                .map(|bound| {
                    crate::rust_ir::instantiate_rust_generics(bound, &owner_rust_replacements)
                })
                .collect();
            for parameter in &mut destination_result.parameters {
                parameter.rust_bounds = parameter
                    .rust_bounds
                    .iter()
                    .map(|bound| {
                        crate::rust_ir::instantiate_rust_generics(bound, &owner_rust_replacements)
                    })
                    .collect();
            }
        }
        let mut value_bindings = BTreeMap::new();
        let mut callback_bindings = BTreeMap::new();
        let mut callback_value_bindings = BTreeMap::new();
        let mut native_bindings = BTreeMap::new();
        let mut native_value_bindings = BTreeMap::new();
        let mut native_projected_parameters = BTreeMap::new();
        for (parameter_index, (parameter, projected_parameter)) in contract
            .parameters
            .iter()
            .zip(&mut function.parameters)
            .enumerate()
        {
            let argument = arguments
                .children
                .iter()
                .find(|argument| {
                    argument.children.first().is_some_and(|name| {
                        name.kind == SyntaxKind::Name
                            && argument.children.len() > 1
                            && node_text(&unit.source, name) == parameter.name
                    })
                })
                .or_else(|| {
                    arguments
                        .children
                        .iter()
                        .filter(|argument| {
                            !argument.children.first().is_some_and(|name| {
                                name.kind == SyntaxKind::Name && argument.children.len() > 1
                            })
                        })
                        .nth(parameter_index)
                });
            let Some(argument) = argument else {
                continue;
            };
            let value = argument.children.last().unwrap_or(argument);
            let actual_projected =
                projected_call_result(package, unit, value).filter(|projected| {
                    // A symbolic native result is not proof of an input ABI. Prefer
                    // the source binding's closed type when selecting a generic loan;
                    // the connected native graph still checks deferred owner constraints.
                    function.chain_role.is_none()
                        || projected_parameter.generic_parameter.is_none()
                        || !projected.contains_open_generic()
                });
            if let Some(actual_projected) = actual_projected.as_ref() {
                let binding_actual =
                    native_generic_argument(actual_projected, projected_parameter.borrowed);
                bind_projected_native_generics(
                    &projected_parameter.ty,
                    &binding_actual,
                    &mut native_bindings,
                )
                .map_err(|generic| {
                    failure(
                        &unit.source,
                        "T0129",
                        format!(
                            "projected generic `{generic}` is inferred as incompatible native argument types"
                        ),
                        value.span,
                    )
                })?;
                native_projected_parameters.insert(parameter_index, actual_projected.clone());
            }
            let Some(actual) = infer_value_type(unit, value, &unit.typed_bindings)? else {
                continue;
            };
            if actual_projected.is_some() {
                native_value_bindings.insert(parameter_index, actual.clone());
            }
            let Some(expected) = parameter.element_value_type() else {
                continue;
            };
            let actual_invocation_scoped_callback = match &actual {
                ValueType::Function(_, result, _) | ValueType::AsyncFunction(_, result, _, _) => {
                    matches!(
                        result.value_type_ref(),
                        ValueType::InvocationScopedNative { .. }
                    )
                }
                _ => false,
            };
            if matches!(
                actual,
                ValueType::Function(..) | ValueType::AsyncFunction(..)
            ) && matches!(
                &projected_parameter.ty,
                crate::rust_interop::projection::ProjectedType::Callback { .. }
            ) {
                select_exact_callback_integer_inputs(&mut projected_parameter.ty, &actual);
                validate_projected_callback_source_shape(package, &projected_parameter.ty, &actual)
                    .map_err(|reason| failure(&unit.source, "T0129", reason, value.span))?;
            }
            if let (
                crate::rust_interop::projection::ProjectedType::Callback {
                    parameters_destination_selected,
                    native_result: Some(_),
                    native_substitutions: callback_native_substitutions,
                    result: projected_callback_result,
                    ..
                },
                _,
                ValueType::Function(..) | ValueType::AsyncFunction(..),
            ) = (
                &projected_parameter.ty,
                projected_parameter.generic_parameter.as_ref(),
                &actual,
            ) && actual_invocation_scoped_callback
            {
                if anonymous_callback_node(unit, value).is_some() {
                    return Err(failure(
                        &unit.source,
                        "T0129",
                        "anonymous callbacks are not yet supported for exact invocation-scoped results",
                        value.span,
                    ));
                }
                let destination_selected_parameters = *parameters_destination_selected;
                let Some(actual_callback_result) =
                    projected_callback_function_result(package, unit, value)
                else {
                    return Err(failure(
                        &unit.source,
                        "T0129",
                        "projected callback returns do not converge on one native type",
                        value.span,
                    ));
                };
                let actual_projected_result = Some(actual_callback_result.projected.clone());
                let mut callback_value_type = actual_callback_result.value_type;
                substitute_native_type_parameters(
                    &mut callback_value_type,
                    callback_native_substitutions,
                );
                if let (
                    crate::rust_interop::projection::ProjectedType::InvocationScoped {
                        name: expected_name,
                        ..
                    },
                    Some(crate::rust_interop::projection::ProjectedType::InvocationScoped {
                        name: actual_name,
                        ..
                    }),
                ) = (
                    projected_callback_result.as_ref(),
                    actual_projected_result.as_ref(),
                ) && expected_name != actual_name
                {
                    return Err(failure(
                        &unit.source,
                        "T0129",
                        format!(
                            "projected callback has an incompatible native producer type: expected `{expected_name}`, actual `{actual_name}`"
                        ),
                        value.span,
                    ));
                }
                bind_projected_native_generics(
                    projected_callback_result,
                    actual_projected_result
                        .as_ref()
                        .expect("callback convergence was checked above"),
                    &mut native_bindings,
                )
                .map_err(|reason| {
                    failure(
                        &unit.source,
                        "T0129",
                        format!(
                            "projected callback has an incompatible native producer type: {reason}"
                        ),
                        value.span,
                    )
                })?;
                bind_projected_callback_generics(
                    package,
                    &expected,
                    &actual,
                    None,
                    &mut value_bindings,
                    &mut native_bindings,
                    destination_selected_parameters,
                )
                .map_err(|generic| {
                    failure(
                        &unit.source,
                        "T0129",
                        format!(
                            "projected generic `{generic}` is inferred as incompatible callback types: expected `{expected}`, actual `{actual}`"
                        ),
                        value.span,
                    )
                })?;
                let mut callback = match &actual {
                    ValueType::Function(parameters, result, _) => destination_projected_callback(
                        package,
                        parameters,
                        result,
                        false,
                        true,
                        actual_projected_result.clone(),
                    ),
                    ValueType::AsyncFunction(parameters, result, transferability, _) => {
                        destination_projected_callback(
                            package,
                            parameters,
                            result,
                            true,
                            *transferability != TaskTransferability::Local,
                            actual_projected_result.clone(),
                        )
                    }
                    _ => unreachable!("callback pattern checked above"),
                }
                .map_err(|reason| {
                    failure(
                        &unit.source,
                        "T0129",
                        format!("projected callback cannot use `{actual}`: {reason}"),
                        value.span,
                    )
                })?;
                if let (
                    crate::rust_interop::projection::ProjectedType::Callback {
                        native_bound: template_bound,
                        native_method: template_method,
                        native_result: template_result,
                        native_substitutions: template_substitutions,
                        ..
                    },
                    crate::rust_interop::projection::ProjectedType::Callback {
                        native_bound,
                        native_method,
                        native_result,
                        native_substitutions,
                        ..
                    },
                ) = (&projected_parameter.ty, &mut callback)
                {
                    native_bound.clone_from(template_bound);
                    native_method.clone_from(template_method);
                    native_result.clone_from(template_result);
                    native_substitutions.clone_from(template_substitutions);
                }
                callback_bindings.insert(parameter_index, callback);
                let callback_region = unit
                    .functions
                    .iter()
                    .find(|contract| contract.name == node_text(&unit.source, value))
                    .map(|contract| (contract.span.file, contract.span.start, contract.span.end));
                callback_value_bindings.insert(
                    parameter_index,
                    merge_projected_callback_value_shape(
                        &expected,
                        &actual,
                        actual_projected_result.as_ref(),
                        &unit.namespace,
                        callback_region,
                    ),
                );
                continue;
            }
            let destination_selected_parameters = matches!(
                &projected_parameter.ty,
                crate::rust_interop::projection::ProjectedType::Callback {
                    parameters_destination_selected: true,
                    ..
                }
            );
            if destination_selected_parameters {
                bind_projected_callback_generics(
                    package,
                    &expected,
                    &actual,
                    None,
                    &mut value_bindings,
                    &mut native_bindings,
                    true,
                )
            } else {
                super::calls::bind_projected_generics(&expected, &actual, &mut value_bindings)
            }
            .map_err(|generic| {
                failure(
                    &unit.source,
                    "T0129",
                    format!(
                        "projected generic `{generic}` is inferred as incompatible argument types: expected `{expected}`, actual `{actual}`"
                    ),
                    value.span,
                )
            })?;
            if destination_selected_parameters {
                let callback = actual_projected
                    .filter(|projected| {
                        matches!(
                            projected,
                            crate::rust_interop::projection::ProjectedType::Callback { .. }
                        ) && !projected.contains_open_generic()
                    })
                    .map_or_else(|| destination_projected_type(package, &actual), Ok)
                    .map_err(|reason| {
                        failure(
                            &unit.source,
                            "T0129",
                            format!("projected callback cannot use `{actual}`: {reason}"),
                            value.span,
                        )
                    })?;
                callback_bindings.insert(parameter_index, callback);
                callback_value_bindings.insert(
                    parameter_index,
                    merge_projected_callback_value_shape(
                        &expected,
                        &actual,
                        None,
                        &unit.namespace,
                        None,
                    ),
                );
            }
        }
        let explicit_projected = explicit_projected_callable_arguments(callee)
            .map(|types| {
                let result_names = function
                    .destination_result
                    .as_ref()
                    .into_iter()
                    .flat_map(|result| &result.parameters)
                    .map(|parameter| parameter.name.as_str())
                    .collect::<BTreeSet<_>>();
                let binders = function
                    .generic_parameters
                    .iter()
                    .filter(|generic| generic.input_selected || result_names.contains(generic.name.as_str()))
                    .collect::<Vec<_>>();
                if types.len() != binders.len() {
                    return Err(failure(
                        &unit.source,
                        "T0129",
                        "explicit native type arguments must select every input- or result-selected generic parameter",
                        callee.span,
                    ));
                }
                binders
                    .into_iter()
                    .zip(types)
                    .map(|(generic, ty)| {
                        let value_type = super::types::declared_value_type(
                            unit,
                            ty,
                            &visible_descriptor_aliases(
                                &unit.descriptor_aliases,
                                ty.span.file,
                                ty.span.start,
                            ),
                        )
                        .map_err(|_| {
                            failure(
                                &unit.source,
                                "T0129",
                                format!("explicit type for projected generic `{}` is not available", generic.name),
                                ty.span,
                            )
                        })?;
                        let projected = destination_projected_type(package, &value_type).map_err(|reason| {
                            failure(
                                &unit.source,
                                "T0129",
                                format!("explicit type for projected generic `{}` cannot be projected: {reason}", generic.name),
                                ty.span,
                            )
                        })?;
                        Ok((generic.name.clone(), projected))
                    })
                    .collect::<Result<BTreeMap<_, _>, SemanticFailure>>()
            })
            .transpose()?
            .unwrap_or_default();
        let mut projected_bindings = BTreeMap::new();
        for generic in function
            .generic_parameters
            .iter()
            .filter(|generic| generic.input_selected)
        {
            // A source class (or erased source interface) selects the existing
            // interface adapter, not a native Rust type in the dependency graph.
            // Its implementation, associated types, and auto traits are checked
            // by validate_projected_generic_arguments. Leave the Rust binder for
            // argument inference instead of probing a bare trait as a type.
            let source_adapter = function.parameters.iter().any(|parameter| {
                parameter.generic_parameter.as_deref() == Some(generic.name.as_str())
                    && parameter.generic_interface.is_some()
            }) && value_bindings.get(&generic.name).is_some_and(|actual| {
                let actual = match actual {
                    ValueType::Reference(inner)
                    | ValueType::MutableReference(inner)
                    | ValueType::SharedReference(inner) => inner.value_type_ref(),
                    actual => actual,
                };
                let ValueType::Object(identity) = actual else {
                    return false;
                };
                !package
                    .projection
                    .item(&identity.namespace, &identity.name)
                    .is_some_and(|item| {
                        matches!(
                            item.kind,
                            crate::rust_interop::projection::ProjectedKind::ForeignType { .. }
                                | crate::rust_interop::projection::ProjectedKind::Enum { .. }
                        )
                    })
            });
            if source_adapter && !explicit_projected.contains_key(&generic.name) {
                continue;
            }
            let mut native_generic_parameters = function.parameters.iter().filter(|parameter| {
                parameter.generic_parameter.as_deref() == Some(generic.name.as_str())
            });
            let generic_is_native_borrowed =
                native_generic_parameters.next().is_some_and(|first| {
                    first.borrowed && native_generic_parameters.all(|parameter| parameter.borrowed)
                });
            let inferred = native_bindings.get(&generic.name).cloned().or_else(|| {
                value_bindings.get(&generic.name).and_then(|actual| {
                    let (actual_projection, reference) = match actual {
                        ValueType::Reference(inner) | ValueType::SharedReference(inner) => {
                            (inner.value_type_ref(), Some(false))
                        }
                        ValueType::MutableReference(inner) => (inner.value_type_ref(), Some(true)),
                        actual => (actual, None),
                    };
                    destination_projected_type(package, actual_projection)
                        .ok()
                        .map(|projected| {
                            if generic_is_native_borrowed {
                                projected
                            } else {
                                match reference {
                                    Some(mutable) => projected_reference_type(projected, mutable),
                                    None => projected,
                                }
                            }
                        })
                })
            });
            let projected = if let Some(explicit) = explicit_projected.get(&generic.name) {
                if let Some(inferred) = inferred
                    && !projected_types_share_concrete_rust_representation(&inferred, explicit)
                {
                    return Err(failure(
                        &unit.source,
                        "T0129",
                        format!(
                            "explicit native type `{}` for `{}` conflicts with the selected input type `{}`",
                            explicit.terrane_name(),
                            generic.name,
                            inferred.terrane_name()
                        ),
                        node.span,
                    ));
                }
                explicit.clone()
            } else if let Some(inferred) = inferred {
                inferred
            } else if matches!(
                &function.result,
                crate::rust_interop::projection::ProjectedType::InvocationScoped { rust_type, .. }
                    if rust_type.split(|character: char| !character.is_ascii_alphanumeric() && character != '_').any(|token| token == generic.name)
            ) && function.parameters.iter().any(|parameter| matches!(
                &parameter.ty,
                crate::rust_interop::projection::ProjectedType::Sequence { item, .. }
                    if matches!(item.as_ref(), crate::rust_interop::projection::ProjectedType::InvocationScoped { .. })
            )) {
                continue;
            } else {
                return Err(failure(
                    &unit.source,
                    "T0129",
                    if crate::rust_interop::projection::conversions::from_destination(&function)
                        .is_some()
                    {
                        "native From requires a concrete owned value or a native-compatible reference"
                            .to_owned()
                    } else {
                        format!(
                            "projected generic `{}` cannot be inferred from this call",
                            generic.name
                        )
                    },
                    node.span,
                ));
            };
            projected_bindings.insert(generic.name.clone(), projected);
        }
        for (name, projected) in &explicit_projected {
            projected_bindings
                .entry(name.clone())
                .or_insert_with(|| projected.clone());
        }
        if let Some(factory) = &function.conditional_factory {
            native_factories::close_arguments(factory, &mut projected_bindings);
        }
        let specialize = |template: &crate::rust_interop::projection::ProjectedType| {
            projected_bindings
                .iter()
                .fold(template.clone(), |specialized, (generic, projected)| {
                    substitute_projected_generic(&specialized, generic, projected)
                })
        };
        let mut projected_parameters: Vec<crate::rust_interop::projection::ProjectedParameter> =
            function
                .parameters
                .iter()
                .cloned()
                .enumerate()
                .map(|(index, mut parameter)| {
                    if let crate::rust_interop::projection::ProjectedType::Generic(name) =
                        &parameter.ty
                    {
                        parameter.generic_parameter = Some(name.clone());
                    }
                    parameter.ty = if let Some(actual) = callback_bindings.get(&index) {
                        specialize(&merge_projected_callback_shape(&parameter.ty, actual))
                    } else if let Some(actual) = native_projected_parameters.get(&index) {
                        if matches!(
                            parameter.ty,
                            crate::rust_interop::projection::ProjectedType::Sequence { .. }
                        ) {
                            specialize(&parameter.ty)
                        } else if matches!(
                            parameter.ty,
                            crate::rust_interop::projection::ProjectedType::Callback { .. }
                        ) {
                            specialize(&merge_projected_callback_shape(&parameter.ty, actual))
                        } else {
                            actual.clone()
                        }
                    } else {
                        specialize(&parameter.ty)
                    };
                    parameter.generic_bounds.clear();
                    parameter
                })
                .collect();
        if function.native_owner.as_deref() == Some("std::option::Option")
            && let Some(receiver) = callee.children.first()
            && let Some(rust_type) = {
                let mut receiver = receiver;
                while receiver.kind == SyntaxKind::GroupExpression
                    && let [inner] = receiver.children.as_slice()
                {
                    receiver = inner;
                }
                projected_function_for_call(
                    package,
                    unit,
                    receiver,
                    crate::syntax::call_is_unsafe(receiver),
                )
                .map(|function| function.result.rust_type())
                .or_else(|| {
                    match infer_value_type(unit, receiver, &unit.typed_bindings)
                        .ok()
                        .flatten()
                    {
                        Some(ValueType::InvocationScopedNative { rust_type, .. }) => {
                            Some(rust_type)
                        }
                        _ => None,
                    }
                })
            }
            && let Ok(syn::Type::Path(receiver_type)) = syn::parse_str::<syn::Type>(&rust_type)
            && let Some(segment) = receiver_type.path.segments.last()
            && let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments
            && let Some(syn::GenericArgument::Type(syn::Type::Reference(referent))) =
                arguments.args.first()
            && referent.mutability.is_some()
        {
            for parameter in &mut projected_parameters {
                if let crate::rust_interop::projection::ProjectedType::Callback {
                    parameters,
                    parameter_rust_types,
                    native_bound,
                    result,
                    ..
                } = &mut parameter.ty
                {
                    *parameter_rust_types = parameters
                        .iter()
                        .map(|parameter| {
                            projected_reference_type(parameter.clone(), true).rust_type()
                        })
                        .collect();
                    *native_bound = Some(format!(
                        "FnOnce({}) -> {}",
                        parameter_rust_types.join(", "),
                        result.rust_type(),
                    ));
                }
            }
        }
        let value_parameters = contract
            .parameters
            .iter()
            .enumerate()
            .map(|(index, parameter)| {
                callback_value_bindings
                    .get(&index)
                    .cloned()
                    .or_else(|| native_value_bindings.get(&index).cloned())
                    .or_else(|| {
                        let crate::rust_interop::projection::ProjectedType::Sequence {
                            item, ..
                        } = &projected_parameters[index].ty
                        else {
                            return None;
                        };
                        let crate::rust_interop::projection::ProjectedType::InvocationScoped {
                            name,
                            lifetimes,
                            ..
                        } = item.as_ref()
                        else {
                            return None;
                        };
                        Some(ValueType::List(ElementType::new(
                            ValueType::InvocationScopedNative {
                                rust_type: "host-invocation-scoped-native".to_owned(),
                                concrete: false,
                                family: ObjectIdentity::new("/deps", name.clone()),
                                lifetimes: lifetimes.clone(),
                                expression_scoped: false,
                                region: None,
                            },
                        )))
                    })
                    .or_else(|| {
                        parameter.element_value_type().map(|value_type| {
                            super::calls::substitute_projected_value_generics(
                                &value_type,
                                &value_bindings,
                            )
                        })
                    })
                    .map(|mut selected| {
                        if matches!(
                            projected_parameters[index].ty,
                            crate::rust_interop::projection::ProjectedType::Callback { .. }
                        ) && let Some(argument) =
                            super::bindings::projected_argument_for_parameter(
                                unit,
                                &projected_parameters,
                                arguments,
                                index,
                            )
                            && let Some(actual) =
                                infer_value_type(unit, argument, &unit.typed_bindings)
                                    .ok()
                                    .flatten()
                        {
                            super::calls::refine_native_callback_access(
                                &mut selected,
                                &projected_parameters[index].ty,
                                &actual,
                            );
                            select_exact_callback_source_inputs(
                                &mut selected,
                                &projected_parameters[index].ty,
                                &actual,
                            );
                        }
                        selected
                    })
            })
            .collect();
        if function.conditional_factory.is_some() {
            let native_path = binding
                .target_path()
                .expect("checked native factory has a Rust call target");
            let projected_result = specialize(&function.result);
            let question = native_factories::construction_question(
                unit,
                node.span,
                native_path,
                &projected_parameters,
                &projected_result,
            )?;
            let value_type =
                closed_projected_value_type(package, &projected_result).ok_or_else(|| {
                    native_factories::construction_failure(
                        unit,
                        node.span,
                        "the selected carrier cannot be represented as a source value",
                    )
                })?;
            pending.push(PendingProjectedSpecialization {
                unit: unit_index,
                span: node.span,
                operation_name: function.name.clone(),
                generic_arguments: Vec::new(),
                substitutions: projected_bindings,
                projected_result,
                projected_parameters,
                nested_macro_inputs: None,
                projected_receiver: function.receiver,
                projected_receiver_lifetime: function.receiver_lifetime.clone(),
                native_target: None,
                direct_projected_call: true,
                value_parameters,
                value_type,
                bounds: Vec::new(),
                checked_pointer_integer: None,
                native_construction: Some(question),
                scoped_await: None,
            });
            return Ok(());
        }
        if function.scoped_await.is_some() {
            let projected_result = specialize(&function.result);
            let value_type =
                closed_projected_value_type(package, &projected_result).ok_or_else(|| {
                    native_scoped_await::proof_failure(
                        unit,
                        node.span,
                        "the completion cannot be represented as a concrete source value",
                    )
                })?;
            let (questions, native_target) = native_scoped_await::questions(
                package,
                unit,
                node,
                callee,
                &projected_parameters,
                &owner_substitutions
                    .into_iter()
                    .chain(
                        projected_bindings
                            .iter()
                            .map(|(name, ty)| (name.clone(), ty.clone())),
                    )
                    .collect(),
                &function,
            )?;
            pending.push(PendingProjectedSpecialization {
                unit: unit_index,
                span: node.span,
                operation_name: function.name.clone(),
                generic_arguments: Vec::new(),
                substitutions: projected_bindings,
                projected_result,
                projected_parameters,
                nested_macro_inputs: None,
                projected_receiver: function.receiver,
                projected_receiver_lifetime: function.receiver_lifetime.clone(),
                native_target: Some(native_target),
                direct_projected_call: true,
                value_parameters,
                value_type,
                bounds: Vec::new(),
                checked_pointer_integer: None,
                native_construction: None,
                scoped_await: Some(questions),
            });
            return Ok(());
        }
        let native_workspace = package.root.join(".trn/dependencies");
        let proof_identity = package.projection.native_proof_identity();
        let native_oracle = crate::rust_interop::ProjectionOracle::for_program(
            &native_workspace,
            &proof_identity,
            package.projection.containment,
        );
        let joint_result = function.chain_role
            == Some(crate::rust_interop::projection::ChainRole::Terminal)
            || native_associated::requires_joint_selection(&function, &projected_bindings);
        let selected = unit
            .selected_expression_types
            .get(&span_key(node.span))
            .map(|selected| match selected {
                ValueType::Task(result, _) | ValueType::ScopedTask(result, _) => {
                    result.value_type_ref()
                }
                selected => selected,
            })
            .filter(|selected| {
                matches!(
                    selected,
                    ValueType::InvocationScopedNative { concrete: true, .. }
                )
            });
        // An invocation-scoped terminal specialization already carries the
        // concrete result selected for this expression graph. Its associated
        // output is intentionally inferred jointly by Rust, not by a detached
        // per-call recipe lookup.
        let mut projected_result = if let Some(selected) = selected.as_ref() {
            destination_projected_type(package, selected)
                .map_err(|reason| failure(&unit.source, "T0119", reason, node.span))?
        } else if joint_result {
            // The receiver graph and executor jointly select this output.
            // Its existing native call question proves the complete graph;
            // an isolated associated-owner query cannot infer its binders.
            specialize(&function.result)
        } else {
            package
                .projection
                .normalize_associated_result(&function, &projected_bindings, Some(&native_oracle))
                .map_err(|reason| {
                    native_associated::normalization_failure(unit, node.span, reason)
                })?
        };
        let result = if let Some(selected) = selected {
            // Binding/result inference has already retained the lender region.
            selected.clone()
        } else if callee.kind == SyntaxKind::ConstructionExpression {
            closed_projected_value_type(package, &projected_result).ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0129",
                    "constructor payloads do not determine a concrete native representation",
                    node.span,
                )
            })?
        } else if let crate::rust_interop::projection::ProjectedType::Generic(name) =
            &function.result
            && let Some(bound) = value_bindings.get(name)
        {
            bound.clone()
        } else if let Some(result) = closed_projected_value_type(package, &projected_result) {
            result
        } else {
            super::calls::substitute_projected_value_generics(
                contract
                    .return_type
                    .as_ref()
                    .unwrap_or(&ValueType::Scalar(ScalarType::None)),
                &value_bindings,
            )
        };
        // Specializations cache the completed payload; expression inference adds
        // the async task wrapper using the selected callable's transferability.
        let mut value_type = result;
        let mut rust_replacements = projected_bindings
            .iter()
            .map(|(name, projected)| (name.clone(), projected.rust_type()))
            .collect::<BTreeMap<_, _>>();
        let mut specialization_substitutions = projected_bindings.clone();
        if let Some(destination_result) = &function.destination_result
            && let Ok(Some(expected_projected)) = expected.project(package)
        {
            let all_parameters = destination_result
                .parameters
                .iter()
                .map(|parameter| parameter.name.clone())
                .collect::<BTreeSet<_>>();
            if let Ok(Some(destination_choices)) = select_projected_generic_destinations(
                &projected_result,
                &all_parameters,
                &expected_projected,
            ) && destination_choices.iter().any(|(name, selected)| {
                projected_bindings.get(name).is_some_and(|explicit| {
                    !projected_types_share_concrete_rust_representation(explicit, selected)
                })
            }) {
                return Err(failure(
                    &unit.source,
                    "T0129",
                    "explicit native type arguments conflict with the written result destination",
                    node.span,
                ));
            }
            let parameters = destination_result
                .parameters
                .iter()
                .filter(|parameter| !projected_bindings.contains_key(&parameter.name))
                .map(|parameter| parameter.name.clone())
                .collect::<BTreeSet<_>>();
            if !parameters.is_empty()
                && let Ok(Some(substitutions)) = select_projected_generic_destinations(
                    &projected_result,
                    &parameters,
                    &expected_projected,
                )
            {
                for (name, projected) in &substitutions {
                    rust_replacements.insert(name.clone(), projected.rust_type());
                    for parameter in &mut projected_parameters {
                        parameter.ty = substitute_projected_generic(&parameter.ty, name, projected);
                    }
                }
                projected_result = align_projected_result_representation(
                    &substitutions
                        .iter()
                        .fold(projected_result, |result, (name, projected)| {
                            substitute_projected_generic(&result, name, projected)
                        }),
                    &expected_projected,
                );
                specialization_substitutions.extend(substitutions);
                if let Some(destination) = expected.value_type {
                    value_type = destination.clone();
                }
            }
        }
        let callable_lifetimes = function
            .generic_parameters
            .iter()
            .filter(|parameter| parameter.name.starts_with('\''))
            .map(|parameter| parameter.name.clone())
            .collect();
        let mut bounds = function
            .generic_parameters
            .iter()
            .filter(|generic| generic.input_selected)
            .filter(|generic| projected_bindings.contains_key(&generic.name))
            .filter(|generic| !function.parameters.iter().enumerate().any(|(index, parameter)| {
                parameter.generic_parameter.as_ref() == Some(&generic.name)
                    && native_projected_parameters.get(&index).is_some_and(crate::rust_interop::projection::ProjectedType::contains_open_generic)
            }))
            .flat_map(|generic| {
                let projected = &projected_bindings[&generic.name];
                if matches!(projected, crate::rust_interop::projection::ProjectedType::InvocationScoped { .. }) {
                    return Vec::new();
                }
                let rust_type = projected.rust_type();
                let actual_projected = function
                    .parameters
                    .iter()
                    .enumerate()
                    .filter(|(_, parameter)| {
                        parameter.generic_parameter.as_ref() == Some(&generic.name)
                    })
                    .find_map(
                        |(index, _)| match native_projected_parameters.get(&index)? {
                            crate::rust_interop::projection::ProjectedType::Reference {
                                inner,
                                mutable,
                                ..
                            } if inner.rust_type() == rust_type => Some((
                                format!(
                                    "&{}{}",
                                    if *mutable { "mut " } else { "" },
                                    inner.rust_type()
                                ),
                                *mutable,
                            )),
                            _ => None,
                        },
                    );
                let has_actual_reference = actual_projected.is_some();
                let (borrowed_rust_type, borrowed_mutable) =
                    actual_projected.map_or_else(|| {
                        let borrowed = match projected {
                            crate::rust_interop::projection::ProjectedType::String => {
                                Some("&str".to_owned())
                            }
                            crate::rust_interop::projection::ProjectedType::Bytes => {
                                Some("&[u8]".to_owned())
                            }
                            crate::rust_interop::projection::ProjectedType::Foreign { .. } => {
                                Some(format!("&{rust_type}"))
                            }
                            crate::rust_interop::projection::ProjectedType::Reference { inner, mutable, .. } => {
                                Some(format!("&{}{}", if *mutable { "mut " } else { "" }, inner.rust_type()))
                            }
                            _ => None,
                        };
                        (borrowed, false)
                    }, |(borrowed, mutable)| (Some(borrowed), mutable));
                generic
                    .rust_bounds
                    .iter()
                    .filter_map(|bound| {
                        let rust_bound =
                            crate::rust_ir::instantiate_rust_generics(bound, &rust_replacements);
                        let (rust_bound, invocation_lifetimes) =
                            crate::rust_ir::scope_callable_bound_lifetimes(rust_bound, &callable_lifetimes);
                        if let crate::rust_interop::projection::ProjectedType::Opaque {
                            bounds, ..
                        } = projected
                            && bounds
                                .iter()
                                .any(|bound| rust_type_text_equal(bound, &rust_bound))
                        {
                            return None;
                        }
                        let mut inferred_parameters = function
                            .generic_parameters
                            .iter()
                            .chain(&function.operation_owner_generics)
                            .filter(|candidate| !rust_replacements.contains_key(&candidate.name))
                            .filter(|candidate| {
                                rust_bound
                                    .split(|character: char| {
                                        !character.is_ascii_alphanumeric() && character != '_'
                                    })
                                    .any(|token| token == candidate.name)
                            })
                            .map(|candidate| candidate.name.clone())
                            .collect::<BTreeSet<_>>();
                        collect_projected_generic_names(projected, &mut inferred_parameters);
                        inferred_parameters.extend(invocation_lifetimes);
                        // Tokenized identifiers omit the apostrophe in lifetime
                        // parameters. Collect free lifetimes structurally, without
                        // lifting genuine higher-ranked binders into this question.
                        inferred_parameters.extend(
                            crate::rust_interop::projection::bound_lifetime_occurrences(&rust_bound)
                                .expect("projected bounds have valid Rust syntax")
                                .into_iter()
                                .chain(crate::rust_interop::projection::lifetime_occurrences(&rust_type)
                                    .expect("selected native input has valid Rust type syntax"))
                                .filter(|name| !matches!(name.as_str(), "'_" | "'static")),
                        );
                        let inferred_declarations = inferred_parameters
                            .iter()
                            .map(|name| {
                                let Some(parameter) = function
                                    .generic_parameters
                                    .iter()
                                    .chain(&function.operation_owner_generics)
                                    .find(|parameter| parameter.name == *name)
                                else {
                                    return name.clone();
                                };
                                if parameter.rust_bounds.is_empty() {
                                    name.clone()
                                } else {
                                    format!(
                                        "{name}: {}",
                                        parameter
                                            .rust_bounds
                                            .iter()
                                            .map(|bound| crate::rust_ir::instantiate_rust_generics(
                                                bound,
                                                &rust_replacements,
                                            ))
                                            .collect::<Vec<_>>()
                                            .join(" + ")
                                    )
                                }
                            })
                            .collect();
                        Some(PendingProjectedBound {
                            receiver_call: None,
                            generic: Some(generic.name.clone()),
                            direct_rust_type: rust_type.clone(),
                            borrowed_rust_type: borrowed_rust_type.clone(),
                            mutable_borrowed_rust_type: if let crate::rust_interop::projection::ProjectedType::Reference { inner, .. } = projected {
                                Some(format!("&mut {}", inner.rust_type()))
                            } else if borrowed_mutable {
                                borrowed_rust_type.clone()
                            } else if has_actual_reference || matches!(
                                projected,
                                crate::rust_interop::projection::ProjectedType::Foreign { .. }
                            ) {
                                Some(format!("&mut {rust_type}"))
                            } else {
                                None
                            },
                            borrowed_mutable,
                            rust_bound,
                            inferred_parameters: inferred_declarations,
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let native_target = if let Some(destination) =
            crate::rust_interop::projection::conversions::from_destination(&function)
        {
            let [parameter] = projected_parameters.as_mut_slice() else {
                unreachable!("native From has one argument")
            };
            let input = crate::rust_interop::projection::conversions::input_abi(parameter).ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0129",
                    "native From requires a concrete owned value or a native-compatible reference",
                    node.span,
                )
            })?;
            bounds.push(PendingProjectedBound {
                generic: None,
                receiver_call: None,
                direct_rust_type: destination.to_owned(),
                borrowed_rust_type: None,
                mutable_borrowed_rust_type: None,
                borrowed_mutable: false,
                rust_bound: crate::rust_interop::projection::conversions::from_bound(&input),
                inferred_parameters: Vec::new(),
            });
            Some(crate::rust_interop::projection::conversions::from_target(
                destination,
                &input,
            ))
        } else {
            None
        };
        // Receiver predicates validate the submitted value/reference ABI.
        // A by-value generic is not itself a declaration of borrowing.
        bounds.extend(receiver_input_bounds(
            package,
            unit,
            callee,
            &function,
            &rust_replacements,
            &projected_bindings,
            &callable_lifetimes,
        ));
        if !joint_result {
            bounds.extend(native_associated::equality_bounds(
                package,
                unit,
                node.span,
                &function,
                &projected_bindings,
                &bounds,
            )?);
        }
        if let Some(destination_result) = &function.destination_result {
            for parameter in &destination_result.parameters {
                let Some(projected) = specialization_substitutions.get(&parameter.name) else {
                    continue;
                };
                bounds.extend(
                    parameter
                        .rust_bounds
                        .iter()
                        .map(|bound| PendingProjectedBound {
                            receiver_call: None,
                            generic: None,
                            direct_rust_type: projected.rust_type(),
                            borrowed_rust_type: None,
                            mutable_borrowed_rust_type: None,
                            borrowed_mutable: false,
                            rust_bound: crate::rust_ir::instantiate_rust_generics(
                                bound,
                                &rust_replacements,
                            ),
                            inferred_parameters: Vec::new(),
                        }),
                );
            }
        }
        let emit_generic_arguments = !function.rust_generic_arguments.is_empty()
            && (matches!(
                function.result,
                crate::rust_interop::projection::ProjectedType::InvocationScoped { .. }
            ) || function.parameters.iter().any(|parameter| {
                matches!(
                    &parameter.ty,
                    crate::rust_interop::projection::ProjectedType::Callback {
                        result,
                        native_result,
                        ..
                    } if matches!(
                        result.as_ref(),
                        crate::rust_interop::projection::ProjectedType::InvocationScoped { .. }
                    ) || native_result.is_some()
                )
            }));
        let generic_arguments = if emit_generic_arguments {
            function
                .rust_generic_arguments
                .iter()
                .map(specialize)
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        for (argument, selected) in function
            .rust_generic_arguments
            .iter()
            .zip(&generic_arguments)
        {
            if let crate::rust_interop::projection::ProjectedType::Generic(name) = argument {
                specialization_substitutions.insert(name.clone(), selected.clone());
            }
        }
        let checked_pointer_integer = checked_pointer_integer_candidate(
            &function,
            &explicit_projected,
            &projected_bindings,
            &bounds,
        );
        pending.push(PendingProjectedSpecialization {
            unit: unit_index,
            span: node.span,
            operation_name: function.name.clone(),
            generic_arguments,
            substitutions: specialization_substitutions,
            projected_result,
            projected_parameters,
            nested_macro_inputs: None,
            projected_receiver: function.receiver,
            projected_receiver_lifetime: function.receiver_lifetime.clone(),
            native_target,
            direct_projected_call: true,
            value_parameters,
            value_type,
            bounds,
            checked_pointer_integer,
            native_construction: None,
            scoped_await: None,
        });
    }
    if node.kind == SyntaxKind::CallExpression
        && let Some(callee) = node.children.first()
        && let Some(function) =
            projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(node))
        && let Some(destination_result) = &function.destination_result
        && !function
            .generic_parameters
            .iter()
            .any(|generic| generic.input_selected)
    {
        let expected_projected = expected.project(package).map_err(|reason| {
            let message = if let Some(destination) = expected.value_type {
                format!("projected result destination `{destination}` is not supported: {reason}")
            } else if let Some(destination) = expected.projected_type {
                format!(
                    "projected result destination `{}` is not supported: {reason}",
                    destination.terrane_name()
                )
            } else {
                format!("projected result destination is not supported: {reason}")
            };
            failure(&unit.source, "T0118", message, node.span)
        })?;
        let explicit = explicit_projected_callable_arguments(callee)
            .map(|types| {
                let selected_names = destination_result
                    .parameters
                    .iter()
                    .map(|parameter| parameter.name.as_str())
                    .collect::<BTreeSet<_>>();
                let binders = function
                    .generic_parameters
                    .iter()
                    .filter(|generic| selected_names.contains(generic.name.as_str()))
                    .collect::<Vec<_>>();
                if types.len() != binders.len() {
                    return Err(failure(
                        &unit.source,
                        "T0129",
                        "explicit native type arguments must select every projected result parameter",
                        callee.span,
                    ));
                }
                binders
                    .into_iter()
                    .zip(types)
                    .map(|(generic, ty)| {
                        let value = super::types::declared_value_type(
                            unit,
                            ty,
                            &visible_descriptor_aliases(
                                &unit.descriptor_aliases,
                                ty.span.file,
                                ty.span.start,
                            ),
                        )
                        .map_err(|_| failure(&unit.source, "T0129", "explicit native type argument is not available", ty.span))?;
                        destination_projected_type(package, &value)
                            .map(|projected| (generic.name.clone(), projected))
                            .map_err(|reason| failure(&unit.source, "T0129", format!("explicit native type argument cannot be projected: {reason}"), ty.span))
                    })
                    .collect::<Result<BTreeMap<_, _>, SemanticFailure>>()
            })
            .transpose()?
            .unwrap_or_default();
        let parameters = destination_result
            .parameters
            .iter()
            .map(|parameter| parameter.name.clone())
            .collect::<BTreeSet<_>>();
        let explicit_result = if explicit.is_empty() {
            None
        } else {
            Some(
                destination_result
                    .parameters
                    .iter()
                    .map(|parameter| {
                        explicit.get(&parameter.name).cloned().map(|selected| (parameter.name.clone(), selected))
                    })
                    .collect::<Option<BTreeMap<_, _>>>()
                    .ok_or_else(|| failure(
                        &unit.source,
                        "T0129",
                        "explicit native type arguments do not select every projected result parameter",
                        callee.span,
                    ))?,
            )
        };
        let owner_substitutions = projected_call_owner_substitutions(package, unit, callee)
            .map_err(|reason| failure(&unit.source, "T0118", reason, callee.span))?;
        let result_template = owner_substitutions
            .iter()
            .fold(function.result.clone(), |result, (name, projected)| {
                substitute_projected_generic(&result, name, projected)
            });
        let destination_selection = expected_projected
            .as_ref()
            .map(|expected_projected| {
                select_projected_generic_destinations(
                    &result_template,
                    &parameters,
                    expected_projected,
                )
                .map_err(|parameter| failure(&unit.source, "T0117", format!("projected result template repeats its generic parameter with incompatible destination types (`{parameter}`)"), node.span))?
                .ok_or_else(|| failure(&unit.source, "T0117", format!("projected result template `{}` cannot produce the required destination `{}`", result_template.terrane_name(), expected_projected.terrane_name()), node.span))
            })
            .transpose()?;
        if let (Some(explicit), Some(destination_selection)) =
            (&explicit_result, &destination_selection)
            && (explicit.len() != destination_selection.len()
                || explicit.iter().any(|(name, selected)| {
                    destination_selection.get(name).is_none_or(|destination| {
                        !projected_types_share_concrete_rust_representation(selected, destination)
                    })
                }))
        {
            return Err(failure(
                &unit.source,
                "T0129",
                "explicit native type arguments conflict with the written result destination",
                node.span,
            ));
        }
        let selected_result = explicit_result.or(destination_selection).ok_or_else(|| {
            failure(
                &unit.source,
                "T0117",
                "projected generic result requires an explicit type argument or one explicit destination type",
                node.span,
            )
        })?;
        let mut substitutions = owner_substitutions;
        substitutions.extend(selected_result);
        let rust_replacements = substitutions
            .iter()
            .map(|(name, projected)| (name.clone(), projected.rust_type()))
            .collect::<BTreeMap<_, _>>();
        let projected_result = substitutions
            .iter()
            .fold(result_template.clone(), |result, (name, projected)| {
                substitute_projected_generic(&result, name, projected)
            });
        let projected_result = expected_projected.as_ref().map_or_else(
            || projected_result.clone(),
            |expected| align_projected_result_representation(&projected_result, expected),
        );
        let projected_result =
            scoped_receiver_result(package, unit, callee, function, projected_result);
        let destination_arguments = destination_result
            .parameters
            .iter()
            .map(|parameter| substitutions.get(&parameter.name).cloned())
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0119",
                    "projected result specialization did not resolve every correlated parameter",
                    node.span,
                )
            })?;
        let projected_parameters = function
            .parameters
            .iter()
            .cloned()
            .map(|mut parameter| {
                parameter.ty = substitutions
                    .iter()
                    .fold(parameter.ty, |ty, (name, projected)| {
                        substitute_projected_generic(&ty, name, projected)
                    });
                parameter
            })
            .collect();
        let bounds = destination_result
            .parameters
            .iter()
            .zip(&destination_arguments)
            .flat_map(|(parameter, projected)| {
                parameter
                    .rust_bounds
                    .iter()
                    .map(|bound| PendingProjectedBound {
                        receiver_call: None,
                        generic: None,
                        direct_rust_type: projected.rust_type(),
                        borrowed_rust_type: None,
                        mutable_borrowed_rust_type: None,
                        borrowed_mutable: false,
                        rust_bound: crate::rust_ir::instantiate_rust_generics(
                            bound,
                            &rust_replacements,
                        ),
                        inferred_parameters: Vec::new(),
                    })
            })
            .collect();
        let generic_arguments = if function.rust_generic_arguments.is_empty() {
            destination_arguments
        } else {
            function
                .rust_generic_arguments
                .iter()
                .map(|argument| {
                    substitutions
                        .iter()
                        .fold(argument.clone(), |ty, (name, projected)| {
                            substitute_projected_generic(&ty, name, projected)
                        })
                })
                .collect()
        };
        let value_type = match &projected_result {
            crate::rust_interop::projection::ProjectedType::InvocationScoped {
                rust_type,
                name,
                lifetimes,
                expression_scoped: true,
                owned,
                ..
            } => {
                let namespace = package
                    .projection
                    .borrowed_scope_owner(owned)
                    .map(|(namespace, _)| namespace)
                    .or_else(|| {
                        callee
                            .children
                            .first()
                            .and_then(|receiver| {
                                infer_value_type(unit, receiver, &unit.typed_bindings)
                                    .ok()
                                    .flatten()
                            })
                            .and_then(|value| match value {
                                ValueType::Object(identity)
                                | ValueType::InvocationScopedNative {
                                    family: identity, ..
                                } => Some(identity.into_namespace()),
                                _ => None,
                            })
                    })
                    .unwrap_or_else(|| unit.namespace.clone());
                ValueType::InvocationScopedNative {
                    rust_type: rust_type.clone(),
                    concrete: true,
                    family: ObjectIdentity::new(namespace, name.clone()),
                    lifetimes: lifetimes.clone(),
                    expression_scoped: true,
                    region: None,
                }
            }
            _ => expected.value_type.cloned().or_else(|| closed_projected_value_type(package, &projected_result)).ok_or_else(|| {
                failure(
                    &unit.source,
                    "T0129",
                    "explicit native type arguments do not close the projected result representation",
                    node.span,
                )
            })?,
        };
        pending.push(PendingProjectedSpecialization {
            unit: unit_index,
            span: node.span,
            operation_name: function.name.clone(),
            generic_arguments,
            substitutions,
            projected_result,
            value_type,
            value_parameters: function.parameters.iter().map(|_| None).collect(),
            bounds,
            projected_parameters,
            nested_macro_inputs: None,
            projected_receiver: function.receiver,
            projected_receiver_lifetime: function.receiver_lifetime.clone(),
            native_target: None,
            direct_projected_call: true,
            checked_pointer_integer: None,
            native_construction: None,
            scoped_await: None,
        });
    }
    Ok(())
}

type DestinationProjectionError = std::borrow::Cow<'static, str>;

fn borrowed_receiver_destination(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    mut receiver: &SyntaxNode,
    substitutions: &BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
) -> Option<ValueType> {
    while receiver.kind == SyntaxKind::GroupExpression {
        receiver = receiver.children.first()?;
    }
    let producer = receiver;
    let function = projected_function_for_call(
        package,
        unit,
        producer.children.first()?,
        crate::syntax::call_is_unsafe(producer),
    )?;
    let crate::rust_interop::projection::ProjectedType::InvocationScoped { owned, .. } =
        &function.result
    else {
        return None;
    };
    let projected = substitutions
        .iter()
        .fold(owned.as_ref().clone(), |result, (name, selected)| {
            substitute_projected_generic(&result, name, selected)
        });
    closed_projected_value_type(package, &projected)
}

fn explicit_projected_callable_arguments(callee: &SyntaxNode) -> Option<Vec<&SyntaxNode>> {
    let mut callee = callee;
    while matches!(
        callee.kind,
        SyntaxKind::GroupExpression | SyntaxKind::TypeExpression
    ) {
        callee = callee.children.first()?;
    }
    if callee.kind != SyntaxKind::AppliedType {
        return None;
    }
    let (_, arguments) = callee.children.split_first()?;
    Some(arguments.iter().collect())
}

fn close_projected_foreign_generic_arguments(
    package: &SemanticPackage,
    mut identity: ObjectIdentity,
    projected: &crate::rust_interop::projection::ProjectedType,
    generic_parameters: &[crate::rust_interop::projection::ProjectedGenericParameter],
) -> Option<ObjectIdentity> {
    use crate::rust_interop::projection::ProjectedType;
    let ProjectedType::Foreign {
        name,
        rust_path,
        base_rust_path,
        arguments,
    } = projected
    else {
        return None;
    };
    if arguments.len() > generic_parameters.len() {
        return None;
    }
    let mut selections = BTreeMap::new();
    let mut substitutions = BTreeMap::<String, ProjectedType>::new();
    for (index, parameter) in generic_parameters.iter().enumerate() {
        let argument = arguments
            .get(index)
            .or(parameter.default.as_ref())
            .map(|argument| {
                substitutions
                    .iter()
                    .fold(argument.clone(), |ty, (name, value)| {
                        substitute_projected_generic(&ty, name, value)
                    })
            })?;
        let selected = closed_projected_native_argument(package, &argument)?;
        substitutions.insert(parameter.name.clone(), argument);
        selections.insert(parameter.name.clone(), selected);
    }
    let language_arguments = generic_parameters
        .iter()
        .map(|parameter| selections[&parameter.name].clone())
        .collect();
    let projected_arguments = generic_parameters
        .iter()
        .map(|parameter| substitutions.remove(&parameter.name))
        .collect::<Option<Vec<_>>>()?;
    // Keep the exact native arguments instead of round-tripping the semantic facade.
    let selected = ProjectedType::Foreign {
        name: name.clone(),
        rust_path: rust_path.clone(),
        base_rust_path: base_rust_path.clone(),
        arguments: projected_arguments,
    };
    let native = package
        .projection
        .canonical_native_alias(&selected)
        .unwrap_or(selected)
        .rust_type();
    identity = identity
        .with_type_arguments(language_arguments)
        .with_native_parameters(
            generic_parameters
                .iter()
                .map(|parameter| parameter.name.clone())
                .collect(),
        )
        .with_native_arguments(selections)
        .with_native_projection(native);
    Some(identity)
}
fn closed_projected_foreign_value_type(
    package: &SemanticPackage,
    projected: &crate::rust_interop::projection::ProjectedType,
) -> Option<ValueType> {
    use crate::rust_interop::projection::{ProjectedKind, ProjectedType};
    let ProjectedType::Foreign {
        rust_path,
        arguments,
        ..
    } = projected
    else {
        return None;
    };
    let (namespace, name) = package.projection.owner_for_projected_type(projected)?;
    let item = package.projection.item(&namespace, &name)?;
    let mut identity = ObjectIdentity::new(namespace, name);
    let source_abi = super::native_constructors::source_abi_nominal(package, &identity);
    if source_abi {
        identity = super::native_constructors::canonical_source_nominal(package, &identity);
    }
    if let ProjectedKind::Interface(interface) = &item.kind
        && interface.associated_type.is_some()
    {
        if arguments.len() != 1 {
            return None;
        }
        let argument = closed_projected_value_type_with_context(package, &arguments[0], false)?;
        identity = identity.with_application(argument);
    } else if let Some(generic_parameters) = match &item.kind {
        ProjectedKind::Enum {
            generic_parameters, ..
        }
        | ProjectedKind::ForeignType {
            generic_parameters, ..
        } => Some(generic_parameters),
        _ => None,
    } && !generic_parameters.is_empty()
    {
        identity = close_projected_foreign_generic_arguments(
            package,
            identity,
            projected,
            generic_parameters,
        )?;
    } else if let Some(constructor) = crate::rust_interop::projection::bound_operation(
        package
            .projection
            .bind_native_constructor(&identity.namespace, &identity.name),
    ) && let ProjectedType::Foreign {
        arguments: templates,
        ..
    } = &constructor.result
    {
        let selections = templates
            .iter()
            .zip(arguments)
            .filter_map(|(template, actual)| {
                let ProjectedType::Generic(name) = template else {
                    return None;
                };
                Some(Some((
                    name.clone(),
                    closed_projected_native_argument(package, actual)?,
                )))
            })
            .collect::<Option<BTreeMap<_, _>>>()?;
        identity = identity.with_native_arguments(selections);
    }
    if identity.native_projection.is_none() && !identity.native_arguments.is_empty() {
        let native = destination_projected_object(package, &identity)
            .ok()?
            .rust_type();
        identity = identity.with_native_projection(native);
    } else if identity.native_projection.is_none() && !source_abi {
        identity = identity.with_native_projection(
            package
                .projection
                .canonical_native_type(rust_path)
                .into_owned(),
        );
    }
    if !source_abi
        && identity.native_projection.is_none()
        && let Some(selected) = close_written_native_nominal(package, &identity)
    {
        identity = selected;
    }
    if !source_abi
        && let Some(native_alias) = package.projection.canonical_native_alias(projected)
        && identity.native_projection.is_none()
    {
        identity = identity.with_native_projection(native_alias.rust_type());
    }
    Some(ValueType::Object(identity))
}

pub(super) fn closed_projected_value_type(
    package: &SemanticPackage,
    projected: &crate::rust_interop::projection::ProjectedType,
) -> Option<ValueType> {
    closed_projected_value_type_with_context(package, projected, false)
}

fn closed_projected_native_argument(
    package: &SemanticPackage,
    projected: &crate::rust_interop::projection::ProjectedType,
) -> Option<ValueType> {
    closed_projected_value_type_with_context(package, projected, true)
}

fn closed_projected_value_type_with_context(
    package: &SemanticPackage,
    projected: &crate::rust_interop::projection::ProjectedType,
    native_argument: bool,
) -> Option<ValueType> {
    use crate::rust_interop::projection::ProjectedType;
    let element = |projected: &ProjectedType| {
        closed_projected_value_type_with_context(package, projected, native_argument)
            .map(ElementType::new)
    };
    Some(match projected {
        ProjectedType::Generic(name) => ValueType::ProjectedGeneric(name.clone()),
        ProjectedType::Optional(inner) => ValueType::Optional(Box::new(
            closed_projected_value_type_with_context(package, inner, native_argument)?,
        )),
        ProjectedType::Foreign {
            name, rust_path, ..
        } if native_argument && name == native_factories::NATIVE_ASSOCIATED_ARGUMENT => {
            ValueType::Object(
                ObjectIdentity::new("/deps", name.clone())
                    .with_native_projection(rust_path.clone()),
            )
        }
        ProjectedType::Foreign { .. } => closed_projected_foreign_value_type(package, projected)?,
        ProjectedType::OwnedInterface {
            associated_type, ..
        } => {
            let (namespace, name) = package.projection.owner_for_projected_type(projected)?;
            let identity = ObjectIdentity::new(namespace, name);
            ValueType::Object(if let Some(associated) = associated_type {
                identity.with_application(closed_projected_value_type_with_context(
                    package,
                    &associated.ty,
                    native_argument,
                )?)
            } else {
                identity
            })
        }
        ProjectedType::None => ValueType::Scalar(ScalarType::None),
        ProjectedType::String | ProjectedType::BorrowedString => {
            ValueType::Scalar(ScalarType::String)
        }
        ProjectedType::Bool => ValueType::Scalar(ScalarType::Bool),
        ProjectedType::Int => ValueType::Scalar(ScalarType::Int),
        ProjectedType::RustInt(name) if native_argument => ValueType::Scalar(
            ScalarType::ALL
                .into_iter()
                .find(|scalar| scalar.rust_type() == Some(name.as_str()))?,
        ),
        ProjectedType::Char if native_argument => return None,
        ProjectedType::RustInt(_)
        | ProjectedType::FixedInt(_)
        | ProjectedType::Float
        | ProjectedType::Float32
        | ProjectedType::Char
        | ProjectedType::Bytes
        | ProjectedType::BorrowedBytes => {
            ValueType::Scalar(ScalarType::from_source_name(&projected.terrane_name())?)
        }
        ProjectedType::Sequence { item, .. } => ValueType::List(element(item)?),
        ProjectedType::Tuple(items) => {
            let [first, rest @ ..] = items.as_slice() else {
                return None;
            };
            if rest.iter().any(|item| item != first) {
                return None;
            }
            ValueType::Tuple(element(first)?, Some(items.len()))
        }
        ProjectedType::Mapping {
            key,
            value,
            ordered,
            ..
        } => {
            let key = element(key)?;
            let value = element(value)?;
            key.scalar()?;
            if *ordered {
                ValueType::Map(key, value)
            } else {
                ValueType::UnorderedMap(key, value)
            }
        }
        ProjectedType::Set { item, ordered, .. } => {
            let item = element(item)?;
            item.scalar()?;
            if *ordered {
                ValueType::Set(item)
            } else {
                ValueType::UnorderedSet(item)
            }
        }
        _ => return None,
    })
}

fn canonicalize_native_object_identity(package: &SemanticPackage, identity: &mut ObjectIdentity) {
    let mut type_arguments = identity.type_arguments.clone();
    for argument in &mut type_arguments {
        canonicalize_native_value_type(package, argument);
    }
    let application = identity.application.as_deref().map(|original| {
        if let Some(index) = identity
            .type_arguments
            .iter()
            .position(|argument| super::model::shares_value_payload(argument, original))
        {
            return type_arguments[index].clone();
        }
        let mut application = original.clone();
        canonicalize_native_value_type(package, &mut application);
        application
    });
    let mut native_arguments = identity.native_arguments.clone();
    for argument in native_arguments.values_mut() {
        if let Some(index) = identity
            .type_arguments
            .iter()
            .position(|original| super::model::shares_value_payload(original, argument))
        {
            argument.clone_from(&type_arguments[index]);
        } else if let (Some(original), Some(canonical)) =
            (identity.application.as_deref(), application.as_ref())
            && super::model::shares_value_payload(original, argument)
        {
            argument.clone_from(canonical);
        } else {
            canonicalize_native_value_type(package, argument);
        }
    }
    *identity = identity
        .clone()
        .with_type_arguments(type_arguments)
        .with_native_arguments(native_arguments);
    if let Some(application) = application {
        *identity = identity.clone().with_application(application);
    }
    // An interface value is the source protocol carrier, not its native
    // Box<dyn Trait<...>> crossing. Keep its associated application intact.
    if package
        .projection
        .item(&identity.namespace, &identity.name)
        .is_some_and(|item| {
            matches!(
                item.kind,
                crate::rust_interop::projection::ProjectedKind::Interface(_)
            )
        })
    {
        return;
    }
    // Named selections already carry the native signature's exact types.
    // Reclosing them as source arguments both repeats the whole subtree
    // and can reinterpret an adapted source facade's scalar spelling.
    if identity.native_arguments.is_empty()
        && let Some(closed) = close_written_native_nominal(package, identity)
    {
        *identity = closed;
    }
    if let Ok(projected) = destination_projected_object(package, identity) {
        let native = package
            .projection
            .canonical_native_alias(&projected)
            .unwrap_or(projected)
            .rust_type();
        identity.native_projection = Some(
            package
                .projection
                .canonical_native_type(&native)
                .into_owned(),
        );
    }
}

/// Rebuild native representations after source-generic substitution.
pub(crate) fn canonicalize_native_value_type(
    package: &SemanticPackage,
    value_type: &mut ValueType,
) {
    match value_type {
        ValueType::Object(identity) => canonicalize_native_object_identity(package, identity),
        ValueType::Optional(inner) => canonicalize_native_value_type(package, inner),
        ValueType::Reference(inner)
        | ValueType::MutableReference(inner)
        | ValueType::SharedReference(inner)
        | ValueType::List(inner)
        | ValueType::Set(inner)
        | ValueType::UnorderedSet(inner)
        | ValueType::Iterator(inner)
        | ValueType::IterationStep(inner)
        | ValueType::AsyncIterationStep(inner)
        | ValueType::Tuple(inner, _)
        | ValueType::Task(inner, _)
        | ValueType::ScopedTask(inner, _)
        | ValueType::TaskOutcome(inner)
        | ValueType::TaskGroup(inner)
        | ValueType::ChannelPair(inner)
        | ValueType::ChannelSender(inner)
        | ValueType::ChannelReceiver(inner)
        | ValueType::ChannelReceiveOutcome(inner)
        | ValueType::ChannelSendOutcome(inner)
        | ValueType::DocumentDecodeOutcome(inner) => {
            canonicalize_native_value_type(package, inner.value_type_mut());
        }
        ValueType::Map(key, value)
        | ValueType::UnorderedMap(key, value)
        | ValueType::Entry(key, value) => {
            canonicalize_native_value_type(package, key.value_type_mut());
            canonicalize_native_value_type(package, value.value_type_mut());
        }
        ValueType::Function(parameters, result, _)
        | ValueType::AsyncFunction(parameters, result, _, _) => {
            for parameter in parameters {
                canonicalize_native_value_type(package, parameter.value_type_mut());
            }
            canonicalize_native_value_type(package, result.value_type_mut());
        }
        _ => {}
    }
}

fn closed_written_projected_type(
    package: &SemanticPackage,
    value_type: &ValueType,
) -> Option<crate::rust_interop::projection::ProjectedType> {
    match value_type {
        ValueType::Object(identity) => {
            let selected =
                close_written_native_nominal(package, identity).unwrap_or_else(|| identity.clone());
            destination_projected_type(package, &ValueType::Object(selected)).ok()
        }
        _ => destination_projected_type(package, value_type).ok(),
    }
}

fn supplied_native_arguments(identity: &ObjectIdentity) -> &[ValueType] {
    if identity.type_arguments.is_empty() {
        identity
            .application
            .as_deref()
            .map_or(&[], std::slice::from_ref)
    } else {
        &identity.type_arguments
    }
}

#[derive(Clone, Copy)]
enum NativeDefaultProjection {
    SourceCanonical,
    SignatureOnly(NativeAliasUse),
}

fn close_native_arguments(
    package: &SemanticPackage,
    generic_parameters: &[crate::rust_interop::projection::ProjectedGenericParameter],
    identity: &ObjectIdentity,
    default_projection: NativeDefaultProjection,
) -> Result<
    (
        BTreeMap<String, ValueType>,
        Vec<crate::rust_interop::projection::ProjectedType>,
    ),
    DestinationProjectionError,
> {
    let supplied_arguments = supplied_native_arguments(identity);
    if supplied_arguments.len() > generic_parameters.len() {
        return Err("too many native generic selections".into());
    }
    let mut selections = BTreeMap::new();
    let mut arguments = Vec::with_capacity(generic_parameters.len());
    for (index, parameter) in generic_parameters.iter().enumerate() {
        let supplied = identity
            .native_arguments
            .get(&parameter.name)
            .or_else(|| supplied_arguments.get(index));
        let mut argument = if let Some(value) = supplied {
            match default_projection {
                NativeDefaultProjection::SourceCanonical => {
                    closed_written_projected_type(package, value)
                        .ok_or("native generic selection has no closed source representation")?
                }
                NativeDefaultProjection::SignatureOnly(alias_use) => {
                    projected_type_with_alias_use(package, value, alias_use)?
                }
            }
        } else {
            let default = parameter
                .default
                .as_ref()
                .ok_or("missing native generic selection")?;
            generic_parameters.iter().zip(&arguments).fold(
                default.clone(),
                |ty, (parameter, argument)| {
                    substitute_projected_generic(&ty, &parameter.name, argument)
                },
            )
        };
        if matches!(default_projection, NativeDefaultProjection::SourceCanonical) {
            let selected = closed_projected_native_argument(package, &argument)
                .ok_or("native generic selection has no closed source representation")?;
            argument = destination_projected_type(package, &selected)?;
            selections.insert(parameter.name.clone(), selected);
        }
        arguments.push(argument);
    }
    Ok((selections, arguments))
}

fn close_nongeneric_native_nominal(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
    rust_path: &str,
) -> Option<ObjectIdentity> {
    if let Some(projected) = package
        .projection
        .projected_type(&identity.namespace, &identity.name)
        && let Some(canonical) = package.projection.canonical_native_alias(&projected)
    {
        return Some(
            identity.clone().with_native_projection(
                package
                    .projection
                    .canonical_native_type(&canonical.rust_type())
                    .into_owned(),
            ),
        );
    }
    let constructor = crate::rust_ir::rust_type_constructor(rust_path)?;
    if identity.native_projection.is_none()
        && !package
            .projection
            .native_owner_aliases
            .contains_key(&constructor)
    {
        // Compiler-owned protocol families have no Rustdoc nominal declaration.
        return None;
    }
    let native = identity.native_projection.as_deref().unwrap_or(rust_path);
    Some(
        identity.clone().with_native_projection(
            package
                .projection
                .canonical_native_type(native)
                .into_owned(),
        ),
    )
}

pub(crate) fn close_written_native_nominal(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> Option<ObjectIdentity> {
    if super::native_constructors::source_abi_nominal(package, identity) {
        return Some(super::native_constructors::canonical_source_nominal(
            package, identity,
        ));
    }
    let item = package
        .projection
        .item(&identity.namespace, &identity.name)?;
    let (crate::rust_interop::projection::ProjectedKind::ForeignType {
        generic_parameters, ..
    }
    | crate::rust_interop::projection::ProjectedKind::Enum {
        generic_parameters, ..
    }) = &item.kind
    else {
        return None;
    };
    let supplied_arguments = supplied_native_arguments(identity);
    if supplied_arguments.len() > generic_parameters.len() {
        return None;
    }
    if generic_parameters.is_empty() {
        return close_nongeneric_native_nominal(package, identity, &item.rust_path);
    }
    let (selections, substitutions) = close_native_arguments(
        package,
        generic_parameters,
        identity,
        NativeDefaultProjection::SourceCanonical,
    )
    .ok()?;
    let rust_path = if package.projection.dependencies.iter().any(|dependency| {
        dependency
            .native_alias_identities
            .contains_key(&item.rust_path)
    }) {
        let alias = crate::rust_interop::projection::ProjectedType::Foreign {
            rust_path: item.rust_path.clone(),
            base_rust_path: item.rust_path.clone(),
            name: item.name.clone(),
            arguments: substitutions,
        };
        package
            .projection
            .canonical_native_alias(&alias)?
            .rust_type()
    } else {
        let base_rust_path = crate::rust_ir::rust_type_constructor(
            &package.projection.canonical_native_type(&item.rust_path),
        )?;
        format!(
            "{}<{}>",
            base_rust_path,
            substitutions
                .iter()
                .map(crate::rust_interop::projection::ProjectedType::rust_type)
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let mut selected = identity.clone();
    // Clear both halves of the legacy application identity before installing its
    // normalized ordered native arguments.
    selected.application = None;
    selected.application_key = None;
    Some(
        selected
            .with_type_arguments(
                generic_parameters
                    .iter()
                    .map(|parameter| selections[&parameter.name].clone())
                    .collect(),
            )
            .with_native_parameters(
                generic_parameters
                    .iter()
                    .map(|parameter| parameter.name.clone())
                    .collect(),
            )
            .with_native_arguments(selections)
            .with_native_projection(rust_path),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NativeAliasUse {
    Canonical,
    PublicCarrier,
}

pub(crate) fn native_alias_storage_type(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> Option<String> {
    if super::native_constructors::source_abi_nominal(package, identity) {
        return None;
    }
    let item = package
        .projection
        .item(&identity.namespace, &identity.name)?;
    if !package.projection.dependencies.iter().any(|dependency| {
        dependency
            .native_alias_identities
            .contains_key(&item.rust_path)
    }) {
        return None;
    }
    Some(
        projected_object_with_alias_use(package, identity, NativeAliasUse::PublicCarrier)
            .expect("closed native aliases have representable storage arguments")
            .rust_type(),
    )
}

pub(crate) fn destination_projected_type(
    package: &SemanticPackage,
    value_type: &ValueType,
) -> Result<crate::rust_interop::projection::ProjectedType, DestinationProjectionError> {
    projected_type_with_alias_use(package, value_type, NativeAliasUse::Canonical)
}

#[expect(
    clippy::too_many_lines,
    reason = "one closed conversion keeps every semantic destination category exhaustive"
)]
fn projected_type_with_alias_use(
    package: &SemanticPackage,
    value_type: &ValueType,
    alias_use: NativeAliasUse,
) -> Result<crate::rust_interop::projection::ProjectedType, DestinationProjectionError> {
    use crate::rust_interop::projection::ProjectedType;
    Ok(match value_type {
        ValueType::Scalar(ScalarType::None) => ProjectedType::None,
        ValueType::Scalar(ScalarType::Bool) => ProjectedType::Bool,
        ValueType::Scalar(ScalarType::Int) => ProjectedType::Int,
        ValueType::Scalar(
            scalar @ (ScalarType::Int8
            | ScalarType::Int16
            | ScalarType::Int32
            | ScalarType::Int64
            | ScalarType::Int128
            | ScalarType::Uint8
            | ScalarType::Uint16
            | ScalarType::Uint32
            | ScalarType::Uint64
            | ScalarType::Uint128),
        ) => ProjectedType::FixedInt(
            scalar
                .rust_type()
                .expect("fixed-width integer has a native Rust representation")
                .to_owned(),
        ),
        ValueType::Scalar(ScalarType::Float32) => ProjectedType::Float32,
        ValueType::Scalar(ScalarType::Float64) => ProjectedType::Float,
        ValueType::Scalar(ScalarType::String) => ProjectedType::String,
        ValueType::Scalar(ScalarType::Bytes) => ProjectedType::Bytes,
        ValueType::ProjectedGeneric(name) => ProjectedType::Generic(name.clone()),
        ValueType::Optional(inner) => ProjectedType::Optional(Box::new(
            projected_type_with_alias_use(package, inner, alias_use)?,
        )),
        ValueType::List(item) => {
            let item = projected_type_with_alias_use(package, item.value_type_ref(), alias_use)?;
            ProjectedType::Sequence {
                rust_path: format!("std::vec::Vec<{}>", item.rust_type()),
                item: Box::new(item),
            }
        }
        ValueType::Map(key, value) => {
            destination_projected_mapping(package, key, value, true, alias_use)?
        }
        ValueType::UnorderedMap(key, value) => {
            destination_projected_mapping(package, key, value, false, alias_use)?
        }
        ValueType::Set(item) | ValueType::UnorderedSet(item) => {
            let ordered = matches!(value_type, ValueType::Set(_));
            let item = projected_type_with_alias_use(package, item.value_type_ref(), alias_use)?;
            ProjectedType::Set {
                rust_path: format!(
                    "std::collections::{}<{}>",
                    if ordered { "BTreeSet" } else { "HashSet" },
                    item.rust_type()
                ),
                item: Box::new(item),
                ordered,
            }
        }
        ValueType::Tuple(item, Some(length)) => {
            let item = projected_type_with_alias_use(package, item.value_type_ref(), alias_use)?;
            ProjectedType::Tuple(vec![item; *length])
        }
        ValueType::Function(parameters, result, _) => projected_callback_with_alias_use(
            package, parameters, result, false, true, None, alias_use,
        )?,
        ValueType::AsyncFunction(parameters, result, transferability, _) => {
            projected_callback_with_alias_use(
                package,
                parameters,
                result,
                true,
                *transferability != TaskTransferability::Local,
                None,
                alias_use,
            )?
        }
        ValueType::InvocationScopedNative {
            rust_type,
            concrete: true,
            family,
            lifetimes,
            expression_scoped,
            ..
        } => ProjectedType::InvocationScoped {
            rust_type: rust_type.clone(),
            name: family.name.clone(),
            lifetimes: lifetimes.clone(),
            expression_scoped: *expression_scoped,
            variants: Vec::new(),
            owned: Box::new(ProjectedType::Foreign {
                rust_path: rust_type.clone(),
                name: family.name.clone(),
                base_rust_path: rust_type
                    .split_once('<')
                    .map_or_else(|| rust_type.clone(), |(base, _)| base.to_owned()),
                arguments: Vec::new(),
            }),
        },
        ValueType::InvocationScopedNative {
            rust_type,
            concrete: false,
            family,
            lifetimes,
            expression_scoped,
            ..
        } => ProjectedType::InvocationScoped {
            rust_type: rust_type.clone(),
            name: family.name.clone(),
            lifetimes: lifetimes.clone(),
            expression_scoped: *expression_scoped,
            variants: Vec::new(),
            owned: Box::new(ProjectedType::Foreign {
                rust_path: rust_type.clone(),
                name: family.name.clone(),
                base_rust_path: rust_type.clone(),
                arguments: Vec::new(),
            }),
        },
        ValueType::Object(identity) => {
            projected_object_with_alias_use(package, identity, alias_use)?
        }
        ValueType::Reference(_) | ValueType::SharedReference(_) => {
            return Err("borrowed results cannot escape a projected call".into());
        }
        _ => return Err("the destination is outside the closed projected result set".into()),
    })
}

/// Apply the already-selected owner arguments to its native field contract.
pub(crate) fn projected_stored_field_type(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
    name: &str,
) -> Option<crate::rust_interop::projection::ProjectedType> {
    let record = package
        .projection
        .native_record(&identity.namespace, &identity.name)?;
    let field = record.field(name)?;
    // Borrowed descriptors also keep owned slots in their native representation.
    // Borrowed leaves instead use backing storage (String for &str, Vec for slices).
    if record.storage != crate::rust_interop::projection::native_nominals::RecordStorage::Native
        && field.conversion.has_borrowed_leaves()
    {
        return None;
    }
    let mut projected = field.ty.clone();
    for (parameter, value_type) in &identity.native_arguments {
        let selected = destination_projected_type(package, value_type).ok()?;
        projected = substitute_projected_generic(&projected, parameter, &selected);
    }
    Some(projected)
}

fn projected_reference_type(
    projected: crate::rust_interop::projection::ProjectedType,
    mutable: bool,
) -> crate::rust_interop::projection::ProjectedType {
    crate::rust_interop::projection::ProjectedType::Reference {
        inner: Box::new(projected),
        mutable,
        lifetime: None,
    }
}

fn destination_projected_native_nominal(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
    item: &crate::rust_interop::projection::ProjectedItem,
    generic_parameters: &[crate::rust_interop::projection::ProjectedGenericParameter],
    alias_use: NativeAliasUse,
) -> Result<crate::rust_interop::projection::ProjectedType, DestinationProjectionError> {
    let (_, arguments) = close_native_arguments(
        package,
        generic_parameters,
        identity,
        NativeDefaultProjection::SignatureOnly(alias_use),
    )?;
    if package.projection.dependencies.iter().any(|dependency| {
        dependency
            .native_alias_identities
            .contains_key(&item.rust_path)
    }) {
        let alias = crate::rust_interop::projection::ProjectedType::Foreign {
            rust_path: if arguments.is_empty() {
                item.rust_path.clone()
            } else {
                format!(
                    "{}<{}>",
                    item.rust_path,
                    arguments
                        .iter()
                        .map(crate::rust_interop::projection::ProjectedType::rust_type)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            },
            base_rust_path: item.rust_path.clone(),
            name: item.name.clone(),
            arguments,
        };
        if alias_use == NativeAliasUse::PublicCarrier {
            return Ok(alias);
        }
        return package
            .projection
            .canonical_native_alias(&alias)
            .ok_or_else(|| {
                DestinationProjectionError::from("native alias selection is not closed")
            });
    }
    let base_rust_path = crate::rust_ir::rust_type_constructor(
        &package.projection.canonical_native_type(&item.rust_path),
    )
    .ok_or("selected native owner has no nominal Rust constructor")?;
    Ok(crate::rust_interop::projection::ProjectedType::Foreign {
        rust_path: format!(
            "{}<{}>",
            base_rust_path,
            arguments
                .iter()
                .map(crate::rust_interop::projection::ProjectedType::rust_type)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        name: item.name.clone(),
        base_rust_path,
        arguments,
    })
}
fn destination_projected_object(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> Result<crate::rust_interop::projection::ProjectedType, DestinationProjectionError> {
    projected_object_with_alias_use(package, identity, NativeAliasUse::Canonical)
}

fn projected_object_with_alias_use(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
    alias_use: NativeAliasUse,
) -> Result<crate::rust_interop::projection::ProjectedType, DestinationProjectionError> {
    if identity.name == native_factories::NATIVE_ASSOCIATED_ARGUMENT
        && let Some(rust_path) = &identity.native_projection
    {
        return Ok(crate::rust_interop::projection::ProjectedType::Foreign {
            rust_path: rust_path.clone(),
            base_rust_path: rust_path.clone(),
            name: identity.name.clone(),
            arguments: Vec::new(),
        });
    }
    if identity.native_arguments.is_empty()
        && let Some(selected) = close_written_native_nominal(package, identity)
        && !selected.native_arguments.is_empty()
    {
        return projected_object_with_alias_use(package, &selected, alias_use);
    }
    let supplied_arguments = supplied_native_arguments(identity);
    if let Some(item) = package.projection.item(&identity.namespace, &identity.name)
        && let crate::rust_interop::projection::ProjectedKind::ForeignType {
            generic_parameters,
            ..
        }
        | crate::rust_interop::projection::ProjectedKind::Enum {
            generic_parameters, ..
        } = &item.kind
        && (!identity.native_arguments.is_empty()
            || (!generic_parameters.is_empty()
                && generic_parameters
                    .iter()
                    .enumerate()
                    .all(|(index, parameter)| {
                        index < supplied_arguments.len() || parameter.default.is_some()
                    })))
    {
        return destination_projected_native_nominal(
            package,
            identity,
            item,
            generic_parameters,
            alias_use,
        );
    }
    if !identity.native_arguments.is_empty()
        && let Some(constructor) = crate::rust_interop::projection::bound_operation(
            package
                .projection
                .bind_native_constructor(&identity.namespace, &identity.name),
        )
    {
        let mut projected = constructor.result.clone();
        for (name, value_type) in &identity.native_arguments {
            let selected = projected_type_with_alias_use(package, value_type, alias_use)?;
            projected = substitute_projected_generic(&projected, name, &selected);
        }
        return Ok(projected);
    }
    if let Some(projected) = package
        .projection
        .projected_type(&identity.namespace, &identity.name)
    {
        return Ok(projected);
    }
    if let Some(details) = package
        .projection
        .item_ambiguity(&identity.namespace, &identity.name)
    {
        return Err(format!(
            "projected object `{}::{}` is ambiguous: {details}",
            identity.namespace, identity.name
        )
        .into());
    }
    let item = package
        .projection
        .item(&identity.namespace, &identity.name)
        .filter(|item| {
            matches!(
                item.kind,
                crate::rust_interop::projection::ProjectedKind::ForeignType { .. }
                    | crate::rust_interop::projection::ProjectedKind::Interface(_)
                    | crate::rust_interop::projection::ProjectedKind::Enum { .. }
            )
        })
        .ok_or("source-declared object destinations have no dependency conversion contract")?;
    Ok(crate::rust_interop::projection::ProjectedType::Foreign {
        rust_path: item.rust_path.clone(),
        name: item.name.clone(),
        base_rust_path: item.rust_path.clone(),
        arguments: Vec::new(),
    })
}

fn destination_projected_mapping(
    package: &SemanticPackage,
    key: &ElementType,
    value: &ElementType,
    ordered: bool,
    alias_use: NativeAliasUse,
) -> Result<crate::rust_interop::projection::ProjectedType, DestinationProjectionError> {
    let key = projected_type_with_alias_use(package, key.value_type_ref(), alias_use)?;
    let value = projected_type_with_alias_use(package, value.value_type_ref(), alias_use)?;
    Ok(crate::rust_interop::projection::ProjectedType::Mapping {
        rust_path: format!(
            "std::collections::{}<{}, {}>",
            if ordered { "BTreeMap" } else { "HashMap" },
            key.rust_type(),
            value.rust_type()
        ),
        key: Box::new(key),
        value: Box::new(value),
        ordered,
    })
}

fn destination_projected_callback(
    package: &SemanticPackage,
    parameters: &[CallableParameterType],
    result: &ElementType,
    is_async: bool,
    send: bool,
    projected_result: Option<crate::rust_interop::projection::ProjectedType>,
) -> Result<crate::rust_interop::projection::ProjectedType, DestinationProjectionError> {
    projected_callback_with_alias_use(
        package,
        parameters,
        result,
        is_async,
        send,
        projected_result,
        NativeAliasUse::Canonical,
    )
}

fn projected_callback_with_alias_use(
    package: &SemanticPackage,
    parameters: &[CallableParameterType],
    result: &ElementType,
    is_async: bool,
    send: bool,
    projected_result: Option<crate::rust_interop::projection::ProjectedType>,
    alias_use: NativeAliasUse,
) -> Result<crate::rust_interop::projection::ProjectedType, DestinationProjectionError> {
    if parameters.iter().any(CallableParameterType::is_variadic) {
        return Err("variadic source callables have no fixed Rust callback representation".into());
    }
    let parameter_borrows = parameters
        .iter()
        .map(|parameter| {
            matches!(
                parameter.element_type().value_type_ref(),
                ValueType::Reference(_) | ValueType::SharedReference(_)
            )
        })
        .collect::<Vec<_>>();
    let parameters = parameters
        .iter()
        .map(|parameter| {
            let element_type = parameter.element_type();
            let value_type = element_type.value_type_ref();
            let value_type = match value_type {
                ValueType::Reference(inner) | ValueType::SharedReference(inner) => {
                    inner.value_type_ref()
                }
                _ => value_type,
            };
            projected_type_with_alias_use(package, value_type, alias_use)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let result = if let Some(projected_result) = projected_result {
        projected_result
    } else {
        projected_type_with_alias_use(package, result.value_type_ref(), alias_use)?
    };
    let parameters_rust = parameters
        .iter()
        .map(crate::rust_interop::projection::ProjectedType::rust_type)
        .collect::<Vec<_>>()
        .join(", ");
    let rust_name = if is_async {
        format!(
            "fn({parameters_rust}) -> std::pin::Pin<std::boxed::Box<dyn Future<Output = {}>{}>>",
            result.rust_type(),
            if send { " + Send" } else { "" }
        )
    } else {
        format!("fn({parameters_rust}) -> {}", result.rust_type())
    };
    let parameter_rust_types = parameters
        .iter()
        .map(crate::rust_interop::projection::ProjectedType::rust_type)
        .collect();
    Ok(crate::rust_interop::projection::ProjectedType::Callback {
        carrier: None,
        rust_name,
        native_bound: None,
        native_method: None,
        native_result: None,
        native_substitutions: BTreeMap::new(),
        parameters,
        parameter_rust_types,
        admitted_shapes: Vec::new(),
        parameters_destination_selected: false,
        result: Box::new(result),
        invocation_mode: InvocationMode::Shared,
        is_async,
        retained: false,
        parameter_borrows,
        send,
        sync: true,
    })
}

fn projected_types_share_concrete_rust_representation(
    left: &crate::rust_interop::projection::ProjectedType,
    right: &crate::rust_interop::projection::ProjectedType,
) -> bool {
    use crate::rust_interop::projection::ProjectedType;

    fn integer_rust_type(projected: &ProjectedType) -> Option<&str> {
        match projected {
            ProjectedType::Int => Some("i64"),
            ProjectedType::FixedInt(name) | ProjectedType::RustInt(name) => Some(name),
            _ => None,
        }
    }

    left == right
        || integer_rust_type(left)
            .zip(integer_rust_type(right))
            .is_some_and(|(left, right)| left == right)
}

fn projected_call_owner_identity(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    callee: &SyntaxNode,
) -> Option<ObjectIdentity> {
    let mut callee = callee;
    while matches!(
        callee.kind,
        SyntaxKind::GroupExpression | SyntaxKind::TypeExpression | SyntaxKind::AppliedType
    ) {
        callee = callee.children.first()?;
    }
    let receiver = callee.children.first()?;
    let owner = if callee.kind == SyntaxKind::StaticMemberExpression {
        class_designator_identity(unit, receiver)?
    } else if callee.kind == SyntaxKind::MemberExpression {
        match infer_receiver_value_type(unit, receiver, &unit.typed_bindings)
            .ok()
            .flatten()?
        {
            ValueType::Object(identity)
            | ValueType::InvocationScopedNative {
                family: identity, ..
            } => identity,
            _ => return None,
        }
    } else {
        return None;
    };
    Some(close_written_native_nominal(package, &owner).unwrap_or(owner))
}

pub(super) fn projected_call_owner_substitutions(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    callee: &SyntaxNode,
) -> Result<BTreeMap<String, crate::rust_interop::projection::ProjectedType>, String> {
    let Some(owner) = projected_call_owner_identity(package, unit, callee) else {
        return Ok(BTreeMap::new());
    };
    let function =
        projected_function_for_call(package, unit, callee, crate::syntax::call_is_unsafe(callee));
    let Some(function) = function.filter(|function| !function.operation_owner_generics.is_empty())
    else {
        return owner
            .into_native_arguments()
            .into_iter()
            .map(|(name, value_type)| {
                destination_projected_type(package, &value_type)
                    .map(|projected| (name.clone(), projected))
                    .map_err(|reason| {
                        format!(
                            "projected method owner argument `{name}` is not supported: {reason}"
                        )
                    })
            })
            .collect();
    };
    let mut substitutions = BTreeMap::new();
    for owner_slot in &function.operation_owner_generics {
        let Some((nominal_name, value_type)) = owner.native_owner_argument(&owner_slot.name) else {
            continue;
        };
        let projected = destination_projected_type(package, value_type).map_err(|reason| {
            format!("projected method owner argument `{nominal_name}` is not supported: {reason}")
        })?;
        substitutions.insert(owner_slot.name.clone(), projected);
    }
    Ok(substitutions)
}

#[expect(
    clippy::too_many_lines,
    reason = "recursive projected type matching is clearest as one exhaustive traversal"
)]
fn select_projected_generic_destinations(
    template: &crate::rust_interop::projection::ProjectedType,
    parameters: &BTreeSet<String>,
    expected: &crate::rust_interop::projection::ProjectedType,
) -> Result<Option<BTreeMap<String, crate::rust_interop::projection::ProjectedType>>, String> {
    fn collect(
        template: &crate::rust_interop::projection::ProjectedType,
        parameters: &BTreeSet<String>,
        expected: &crate::rust_interop::projection::ProjectedType,
        destinations: &mut BTreeMap<String, crate::rust_interop::projection::ProjectedType>,
    ) -> Result<bool, String> {
        use crate::rust_interop::projection::ProjectedType;
        match (template, expected) {
            (
                ProjectedType::InvocationScoped {
                    owned,
                    expression_scoped: true,
                    ..
                },
                expected,
            ) => collect(owned, parameters, expected, destinations),
            (ProjectedType::Generic(name), expected) if parameters.contains(name) => {
                if let Some(previous) = destinations.get(name) {
                    return if previous == expected {
                        Ok(true)
                    } else {
                        Err(name.clone())
                    };
                }
                destinations.insert(name.clone(), expected.clone());
                Ok(true)
            }
            (ProjectedType::Optional(template), ProjectedType::Optional(expected))
            | (
                ProjectedType::Sequence { item: template, .. },
                ProjectedType::Sequence { item: expected, .. },
            )
            | (
                ProjectedType::Set { item: template, .. },
                ProjectedType::Set { item: expected, .. },
            ) => collect(template, parameters, expected, destinations),
            (
                ProjectedType::Mapping {
                    key: template_key,
                    value: template_value,
                    ..
                },
                ProjectedType::Mapping {
                    key: expected_key,
                    value: expected_value,
                    ..
                },
            ) => Ok(
                collect(template_key, parameters, expected_key, destinations)?
                    && collect(template_value, parameters, expected_value, destinations)?,
            ),
            (ProjectedType::Tuple(template), ProjectedType::Tuple(expected))
                if template.len() == expected.len() =>
            {
                for (template, expected) in template.iter().zip(expected) {
                    if !collect(template, parameters, expected, destinations)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (
                ProjectedType::Callback {
                    parameters: template_parameters,
                    result: template_result,
                    ..
                },
                ProjectedType::Callback {
                    parameters: expected_parameters,
                    result: expected_result,
                    ..
                },
            ) if template_parameters.len() == expected_parameters.len() => {
                for (template, expected) in template_parameters.iter().zip(expected_parameters) {
                    if !collect(template, parameters, expected, destinations)? {
                        return Ok(false);
                    }
                }
                collect(template_result, parameters, expected_result, destinations)
            }
            (
                ProjectedType::Foreign {
                    base_rust_path: template_base,
                    arguments: template_arguments,
                    ..
                },
                ProjectedType::Foreign {
                    base_rust_path: expected_base,
                    arguments: expected_arguments,
                    ..
                },
            ) if template_base == expected_base
                && template_arguments.len() >= expected_arguments.len() =>
            {
                for (template, expected) in template_arguments.iter().zip(expected_arguments) {
                    if !collect(template, parameters, expected, destinations)? {
                        return Ok(false);
                    }
                }
                Ok(template_arguments[expected_arguments.len()..]
                    .iter()
                    .all(|template| {
                        !matches!(
                            template,
                            ProjectedType::Generic(name) if parameters.contains(name)
                        )
                    }))
            }
            (template, expected)
                if projected_types_share_concrete_rust_representation(template, expected) =>
            {
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    let mut destinations = BTreeMap::new();
    if !collect(template, parameters, expected, &mut destinations)?
        || destinations.len() != parameters.len()
    {
        return Ok(None);
    }
    Ok(Some(destinations))
}

fn align_projected_result_representation(
    projected: &crate::rust_interop::projection::ProjectedType,
    expected: &crate::rust_interop::projection::ProjectedType,
) -> crate::rust_interop::projection::ProjectedType {
    use crate::rust_interop::projection::ProjectedType;

    match (projected, expected) {
        (
            ProjectedType::Sequence { rust_path, item },
            ProjectedType::Sequence {
                item: expected_item,
                ..
            },
        ) => {
            let item = align_projected_result_representation(item, expected_item);
            ProjectedType::Sequence {
                rust_path: instantiate_projected_container(rust_path, &[item.rust_type()]),
                item: Box::new(item),
            }
        }
        (
            ProjectedType::Mapping {
                rust_path,
                key,
                value,
                ordered,
            },
            ProjectedType::Mapping {
                key: expected_key,
                value: expected_value,
                ..
            },
        ) => {
            let key = align_projected_result_representation(key, expected_key);
            let value = align_projected_result_representation(value, expected_value);
            ProjectedType::Mapping {
                rust_path: instantiate_projected_container(
                    rust_path,
                    &[key.rust_type(), value.rust_type()],
                ),
                key: Box::new(key),
                value: Box::new(value),
                ordered: *ordered,
            }
        }
        (
            ProjectedType::Set {
                rust_path,
                item,
                ordered,
            },
            ProjectedType::Set {
                item: expected_item,
                ..
            },
        ) => {
            let item = align_projected_result_representation(item, expected_item);
            ProjectedType::Set {
                rust_path: instantiate_projected_container(rust_path, &[item.rust_type()]),
                item: Box::new(item),
                ordered: *ordered,
            }
        }
        (ProjectedType::Tuple(items), ProjectedType::Tuple(expected_items))
            if items.len() == expected_items.len() =>
        {
            ProjectedType::Tuple(
                items
                    .iter()
                    .zip(expected_items)
                    .map(|(item, expected)| align_projected_result_representation(item, expected))
                    .collect(),
            )
        }
        (ProjectedType::Optional(inner), ProjectedType::Optional(expected_inner)) => {
            ProjectedType::Optional(Box::new(align_projected_result_representation(
                inner,
                expected_inner,
            )))
        }
        (projected, expected)
            if projected_types_share_concrete_rust_representation(projected, expected) =>
        {
            expected.clone()
        }
        (projected, _) => projected.clone(),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "recursive projected type substitution is clearest as one exhaustive match"
)]
pub(super) fn substitute_projected_generic(
    template: &crate::rust_interop::projection::ProjectedType,
    parameter: &str,
    destination: &crate::rust_interop::projection::ProjectedType,
) -> crate::rust_interop::projection::ProjectedType {
    use crate::rust_interop::projection::ProjectedType;
    match template {
        ProjectedType::Generic(name) if name == parameter => destination.clone(),
        ProjectedType::Sequence { rust_path, item } => {
            let item = substitute_projected_generic(item, parameter, destination);
            ProjectedType::Sequence {
                rust_path: instantiate_projected_container(rust_path, &[item.rust_type()]),
                item: Box::new(item),
            }
        }
        ProjectedType::Mapping {
            rust_path,
            key,
            value,
            ordered,
        } => {
            let key = substitute_projected_generic(key, parameter, destination);
            let value = substitute_projected_generic(value, parameter, destination);
            ProjectedType::Mapping {
                rust_path: instantiate_projected_container(
                    rust_path,
                    &[key.rust_type(), value.rust_type()],
                ),
                key: Box::new(key),
                value: Box::new(value),
                ordered: *ordered,
            }
        }
        ProjectedType::Set {
            rust_path,
            item,
            ordered,
        } => {
            let item = substitute_projected_generic(item, parameter, destination);
            ProjectedType::Set {
                rust_path: instantiate_projected_container(rust_path, &[item.rust_type()]),
                item: Box::new(item),
                ordered: *ordered,
            }
        }
        ProjectedType::Tuple(items) => ProjectedType::Tuple(
            items
                .iter()
                .map(|item| substitute_projected_generic(item, parameter, destination))
                .collect(),
        ),
        ProjectedType::Optional(inner) => ProjectedType::Optional(Box::new(
            substitute_projected_generic(inner, parameter, destination),
        )),
        ProjectedType::AsyncIterationStep(item) => ProjectedType::AsyncIterationStep(Box::new(
            substitute_projected_generic(item, parameter, destination),
        )),
        ProjectedType::Callback {
            carrier,
            rust_name,
            native_bound,
            native_method,
            native_result,
            native_substitutions,
            parameters,
            admitted_shapes,
            parameter_rust_types,
            parameter_borrows,
            parameters_destination_selected,
            result,
            invocation_mode,
            is_async,
            retained,
            send,
            sync,
        } => ProjectedType::Callback {
            carrier: *carrier,
            rust_name: rust_name.clone(),
            native_bound: native_bound.as_ref().map(|bound| {
                crate::rust_ir::instantiate_rust_generics(
                    bound,
                    &BTreeMap::from([(parameter.to_owned(), destination.rust_type())]),
                )
            }),
            native_method: native_method.clone(),
            native_result: native_result.as_ref().map(|result| {
                crate::rust_ir::instantiate_rust_generics(
                    result,
                    &BTreeMap::from([(parameter.to_owned(), destination.rust_type())]),
                )
            }),
            native_substitutions: native_substitutions
                .iter()
                .map(|(name, ty)| {
                    (
                        name.clone(),
                        substitute_projected_generic(ty, parameter, destination),
                    )
                })
                .collect(),
            admitted_shapes: admitted_shapes
                .iter()
                .map(|shape| {
                    shape
                        .iter()
                        .map(|ty| substitute_projected_generic(ty, parameter, destination))
                        .collect()
                })
                .collect(),
            parameters_destination_selected: *parameters_destination_selected,
            parameter_rust_types: parameter_rust_types
                .iter()
                .map(|rust_type| {
                    crate::rust_ir::instantiate_rust_generics(
                        rust_type,
                        &BTreeMap::from([(parameter.to_owned(), destination.rust_type())]),
                    )
                })
                .collect(),
            parameter_borrows: parameter_borrows.clone(),
            parameters: parameters
                .iter()
                .map(|item| substitute_projected_generic(item, parameter, destination))
                .collect(),
            result: Box::new(substitute_projected_generic(result, parameter, destination)),
            invocation_mode: *invocation_mode,
            is_async: *is_async,
            retained: *retained,
            send: *send,
            sync: *sync,
        },
        ProjectedType::Reference {
            inner,
            mutable,
            lifetime,
        } => ProjectedType::Reference {
            inner: Box::new(substitute_projected_generic(inner, parameter, destination)),
            mutable: *mutable,
            lifetime: lifetime.clone(),
        },
        ProjectedType::Foreign {
            name,
            base_rust_path,
            arguments,
            ..
        } => {
            let arguments = arguments
                .iter()
                .map(|argument| substitute_projected_generic(argument, parameter, destination))
                .collect::<Vec<_>>();
            ProjectedType::Foreign {
                rust_path: if arguments.is_empty() {
                    base_rust_path.clone()
                } else {
                    format!(
                        "{base_rust_path}<{}>",
                        arguments
                            .iter()
                            .map(ProjectedType::rust_type)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                },
                name: name.clone(),
                base_rust_path: base_rust_path.clone(),
                arguments,
            }
        }
        other => other.clone(),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "closure capture syntax traversal and canonical binding publication form one pass"
)]
pub(super) fn populate_closure_captures(package: &mut SemanticPackage) {
    fn collect(
        unit: &SemanticUnit,
        closure: Span,
        node: &SyntaxNode,
        captures: &mut BTreeSet<String>,
        declaration_name: bool,
        package: &SemanticPackage,
    ) {
        if matches!(
            node.kind,
            SyntaxKind::RustBlock | SyntaxKind::UnsafeRustBlock
        ) {
            for identifier in
                crate::rust_ir::rust_free_value_identifiers(node_text(&unit.source, node))
            {
                if let Some((_, binding)) =
                    crate::lowering::rust_value_binding_at(unit, node.span.start, &identifier)
                    && !(closure.start <= binding.span.start && binding.span.end <= closure.end)
                    && !package
                        .resolve_name_at(unit, node.span.start, &identifier)
                        .is_some_and(|symbol| symbol.global)
                {
                    captures.insert(binding.name.clone());
                }
            }
            return;
        }
        if node.kind == SyntaxKind::Name && !declaration_name {
            let name = node_text(&unit.source, node);
            if unit
                .typed_bindings
                .iter()
                .rev()
                .find(|binding| {
                    binding.name == name && binding.is_visible_at(unit.source.id(), node.span.start)
                })
                .is_some_and(|binding| {
                    !(closure.start <= binding.span.start && binding.span.end <= closure.end
                        || package
                            .resolve_name_at(unit, node.span.start, name)
                            .is_some_and(|symbol| symbol.global))
                })
            {
                captures.insert(name.to_owned());
            }
            return;
        }
        match node.kind {
            SyntaxKind::Binding
            | SyntaxKind::FunctionDeclaration
            | SyntaxKind::AnonymousFunction => {
                let mut skipped_name = false;
                for child in &node.children {
                    if !skipped_name && child.kind == SyntaxKind::Name {
                        skipped_name = true;
                        continue;
                    }
                    collect(unit, closure, child, captures, false, package);
                }
            }
            SyntaxKind::MemberExpression | SyntaxKind::StaticMemberExpression => {
                if let Some(receiver) = node.children.first() {
                    collect(unit, closure, receiver, captures, false, package);
                }
            }
            SyntaxKind::ConstructionExpression => {}
            SyntaxKind::Argument if node.children.len() > 1 => {
                for child in node.children.iter().skip(1) {
                    collect(unit, closure, child, captures, false, package);
                }
            }
            _ => {
                for child in &node.children {
                    collect(unit, closure, child, captures, false, package);
                }
            }
        }
    }
    fn closure_node(node: &SyntaxNode, span: Span) -> Option<&SyntaxNode> {
        if node.kind == SyntaxKind::AnonymousFunction && node.span == span {
            return Some(node);
        }
        node.children
            .iter()
            .find_map(|child| closure_node(child, span))
    }

    let unit_captures = package
        .units
        .iter()
        .map(|unit| {
            unit.functions
                .iter()
                .filter(|contract| contract.is_anonymous)
                .map(|contract| {
                    let mut captures = BTreeSet::new();
                    if let Some(node) = closure_node(&unit.tree.root, contract.span) {
                        collect(unit, contract.span, node, &mut captures, false, package);
                    }
                    (contract.span, captures.into_iter().collect::<Vec<_>>())
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for (unit, captures) in package.units.iter_mut().zip(unit_captures) {
        for contract in &mut unit.functions {
            if let Some((_, captures)) = captures.iter().find(|(span, _)| *span == contract.span) {
                contract.captures.clone_from(captures);
            }
        }
    }
}

pub(super) fn validate_descriptor_value_uses(
    package: &SemanticPackage,
) -> Result<(), SemanticFailure> {
    for unit in &package.units {
        validate_descriptor_value_node(package, unit, &unit.tree.root, false)?;
    }
    Ok(())
}

pub(super) fn validate_descriptor_value_node(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
    descriptor_context: bool,
) -> Result<(), SemanticFailure> {
    if node.kind == SyntaxKind::TypeMembershipExpression
        && let Some(descriptor) = node.children.get(1)
        && descriptor_expression_type(package, unit, descriptor).is_none()
        && descriptor_expression_category(package, unit, descriptor).is_none()
    {
        return Err(failure(
            &unit.source,
            "T0001",
            format!(
                "`{}` does not resolve to a type descriptor",
                node_text(&unit.source, descriptor).trim()
            ),
            descriptor.span,
        ));
    }
    if !descriptor_context
        && node.kind == SyntaxKind::MemberExpression
        && package.reflection == crate::package::ReflectionProfile::Minimal
        && node.children.first().is_some_and(|receiver| {
            descriptor_expression_type(package, unit, receiver).is_some()
                || descriptor_expression_category(package, unit, receiver).is_some()
        })
    {
        return Err(failure(
            &unit.source,
            "T0070",
            "the selected minimal profile does not retain reflection metadata",
            node.span,
        ));
    }

    for (index, child) in node.children.iter().enumerate() {
        let child_is_descriptor_context = descriptor_context
            || node.kind == SyntaxKind::TypeExpression
            || node.kind == SyntaxKind::ImportDeclaration
            || (node.kind == SyntaxKind::TypeMembershipExpression && index == 1)
            || (node.kind == SyntaxKind::MemberExpression && index == 1)
            || (matches!(node.kind, SyntaxKind::Binding | SyntaxKind::Assignment) && index == 0)
            || (node.kind == SyntaxKind::BinaryExpression
                && node.children.len() == 2
                && node_text(&unit.source, node)[node.children[0].span.end - node.span.start
                    ..node.children[1].span.start - node.span.start]
                    .trim()
                    == "is")
            || (node.kind == SyntaxKind::BinaryExpression
                && node.children.len() == 2
                && matches!(
                    node_text(&unit.source, node)[node.children[0].span.end - node.span.start
                        ..node.children[1].span.start - node.span.start]
                        .trim(),
                    "==" | "!="
                )
                && node_text(&unit.source, child).trim() == "none")
            || (node.kind == SyntaxKind::CallExpression
                && index == 1
                && node.children.first().is_some_and(|callee| {
                    coercion_family_receiver(unit, callee)
                        || obsolete_integer_coercion_member(unit, callee).is_some()
                }));
        validate_descriptor_value_node(package, unit, child, child_is_descriptor_context)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{native_generic_argument, qualify_projected_rust_names};
    use crate::rust_interop::projection::ProjectedType;

    #[test]
    fn qualification_preserves_associated_type_equality_keys() {
        let names = BTreeMap::from([("Database".to_owned(), "witness::Database".to_owned())]);

        assert_eq!(
            qualify_projected_rust_names(
                "for<'connection> witness::Executor<'connection, Database = Database>",
                &names,
            ),
            "for<'connection> witness::Executor<'connection, Database = witness::Database>"
        );
        let names = BTreeMap::from([
            ("Item".to_owned(), "witness::Item".to_owned()),
            ("View".to_owned(), "witness::View".to_owned()),
        ]);
        assert_eq!(
            qualify_projected_rust_names("witness::Container<Item: View>", &names),
            "witness::Container<Item: witness::View>"
        );
        let names = BTreeMap::from([
            ("Local".to_owned(), "witness::Local".to_owned()),
            ("Item".to_owned(), "witness::Item".to_owned()),
            ("View".to_owned(), "witness::View".to_owned()),
        ]);
        for (input, expected) in [
            ("Local: Send", "witness::Local: Send"),
            (
                "where Other: Send, Local: Send",
                "where Other: Send, witness::Local: Send",
            ),
            (
                "witness::Container<Item: View<Local>>",
                "witness::Container<Item: witness::View<witness::Local>>",
            ),
            (
                "witness::Container<View<Local>, Item: View>",
                "witness::Container<witness::View<witness::Local>, Item: witness::View>",
            ),
            (
                "witness::Container<fn() -> Local, Item = Local>",
                "witness::Container<fn() -> witness::Local, Item = witness::Local>",
            ),
        ] {
            assert_eq!(qualify_projected_rust_names(input, &names), expected);
        }
    }
    #[test]
    fn generic_argument_respects_formal_borrow() {
        let reference = ProjectedType::Reference {
            inner: Box::new(ProjectedType::Generic("Connection".to_owned())),
            mutable: true,
            lifetime: None,
        };

        assert_eq!(
            native_generic_argument(&reference, true),
            ProjectedType::Generic("Connection".to_owned())
        );
        assert_eq!(native_generic_argument(&reference, false), reference);
    }
}
