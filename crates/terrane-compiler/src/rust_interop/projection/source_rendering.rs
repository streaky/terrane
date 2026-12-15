use super::*;

// Inventory metadata shares the artifact with parseable Terrane declarations.
pub(super) fn write_inventory_comment(output: &mut String, indent: &str, parts: &[&str]) {
    output.push_str(indent);
    output.push_str("# ");
    for part in parts {
        let mut lines = part.split('\n');
        output.push_str(lines.next().expect("split always has a first segment"));
        for line in lines {
            output.push('\n');
            output.push_str(indent);
            output.push_str("#   ");
            output.push_str(line);
        }
    }
    output.push('\n');
}

pub(super) struct SourceTypes<'a> {
    pub(super) projection: &'a Projection,
    pub(super) aliases: &'a BTreeMap<String, String>,
}

impl SourceTypes<'_> {
    fn error(&self, function: &ProjectedFunction) -> Option<&str> {
        let path = function.error.as_deref()?;
        Some(
            self.projection
                .projected_error_identity(path)
                .and_then(|_| self.aliases.get(path))
                .map_or("dependency-error", String::as_str),
        )
    }
}

pub(super) fn render_callable_declaration(
    output: &mut String,
    item: &ProjectedItem,
    types: &SourceTypes<'_>,
) {
    match &item.kind {
        ProjectedKind::Function(function) => {
            render_function(
                output,
                function,
                true,
                0,
                types.aliases,
                None,
                types.error(function),
            );
        }
        ProjectedKind::Macro(_) => {
            writeln!(output, "# Native expression macro `{}`\n", item.name)
                .expect("writing to a string cannot fail");
        }
        _ => {}
    }
}

pub(super) fn projected_item_functions(item: &ProjectedItem) -> Vec<&ProjectedFunction> {
    match &item.kind {
        ProjectedKind::Function(function) => vec![function],
        ProjectedKind::Macro(_) => Vec::new(),
        ProjectedKind::ForeignType {
            methods,
            static_methods,
            ..
        }
        | ProjectedKind::Enum {
            methods,
            static_methods,
            ..
        } => methods.iter().chain(static_methods).collect(),
        ProjectedKind::Interface(interface) => interface
            .methods
            .iter()
            .map(|method| &method.function)
            .collect(),
    }
}
pub(super) fn propagate_partial_contract_requirements(unavailable: &mut [UnavailableProjection]) {
    let unavailable_paths = unavailable
        .iter()
        .map(|entry| entry.rust_path.clone())
        .collect::<BTreeSet<_>>();
    let mut required_paths = unavailable
        .iter()
        .filter(|entry| !entry.required_by.is_empty())
        .map(|entry| entry.rust_path.clone())
        .collect::<BTreeSet<_>>();
    loop {
        let inherited = unavailable
            .iter()
            .filter(|entry| required_paths.contains(&entry.rust_path))
            .flat_map(|entry| entry.references.intersection(&unavailable_paths).cloned())
            .collect::<BTreeSet<_>>();
        let previous_len = required_paths.len();
        required_paths.extend(inherited);
        if required_paths.len() == previous_len {
            break;
        }
    }
    let required_by_contracts = unavailable
        .iter()
        .filter(|target| required_paths.contains(&target.rust_path))
        .map(|target| {
            let contracts = unavailable
                .iter()
                .filter(|source| {
                    required_paths.contains(&source.rust_path)
                        && source.references.contains(&target.rust_path)
                })
                .map(|source| source.rust_path.clone())
                .collect();
            (target.rust_path.clone(), contracts)
        })
        .collect::<BTreeMap<_, _>>();

    for target in unavailable {
        target.required_by_contracts = required_by_contracts
            .get(&target.rust_path)
            .cloned()
            .unwrap_or_default();
    }
}
pub(super) fn unavailable_member_map(
    unavailable: &[UnavailableProjection],
) -> UnavailableMemberMap<'_> {
    let mut members = UnavailableMemberMap::new();
    for entry in unavailable.iter().filter(|entry| entry.member.is_some()) {
        members
            .entry((&entry.namespace, &entry.name))
            .or_default()
            .push(entry);
    }
    for entries in members.values_mut() {
        entries.sort_by(|left, right| {
            left.member
                .cmp(&right.member)
                .then_with(|| left.rust_path.cmp(&right.rust_path))
                .then_with(|| left.reason.cmp(&right.reason))
        });
    }
    members
}

pub(super) fn append_required_nominal_units(
    sources: &mut Vec<(String, String)>,
    projection: &Projection,
    unavailable: &[UnavailableProjection],
) {
    let mut candidates = BTreeMap::<(&str, &str), Vec<&UnavailableProjection>>::new();
    for entry in unavailable.iter().filter(|entry| entry.is_required()) {
        if matches!(entry.partial, Some(PartialProjection::NominalType { .. })) {
            candidates
                .entry((&entry.namespace, &entry.name))
                .or_default()
                .push(entry);
        }
    }
    for ((namespace, name), entries) in candidates {
        if entries.len() != 1
            || projection
                .dependencies
                .iter()
                .flat_map(|dependency| &dependency.items)
                .any(|item| item.namespace == namespace && item.name == name)
        {
            continue;
        }
        let entry = entries[0];
        let Some(PartialProjection::NominalType {
            declaration,
            native_kind,
            generic_parameters,
        }) = &entry.partial
        else {
            continue;
        };
        if native_kind == "trait" && !generic_parameters.is_empty() {
            continue;
        }
        let rendered_generics = if generic_parameters.is_empty() {
            "none".to_owned()
        } else {
            generic_parameters.join(", ")
        };
        let mut addition = String::new();
        write_inventory_comment(
            &mut addition,
            "",
            &["Partial native ", native_kind, ": ", &entry.rust_path],
        );
        write_inventory_comment(
            &mut addition,
            "",
            &[
                "Native generic parameters retained as a residual obligation: ",
                &rendered_generics,
            ],
        );
        addition.push_str("# This nominal class is not registered for lowering until its residual obligations are satisfied.\n");
        writeln!(addition, "{declaration}").expect("writing to a string cannot fail");
        if let Some((_, source)) = sources
            .iter_mut()
            .find(|(source_namespace, _)| source_namespace == namespace)
        {
            source.push('\n');
            source.push_str(&addition);
        } else {
            sources.push((
                namespace.to_owned(),
                format!(
                    "namespace {}\n\n{addition}",
                    namespace.trim_start_matches('/')
                ),
            ));
        }
    }
    sources.sort_by(|left, right| left.0.cmp(&right.0));
}

pub(super) fn render_required_projected_declarations(
    output: &mut String,
    projection: &Projection,
    unavailable: &[UnavailableProjection],
) {
    let mut required_projected = BTreeMap::<&str, (&ProjectedItem, BTreeSet<&str>)>::new();
    for source in unavailable.iter().filter(|entry| entry.is_required()) {
        for reference in &source.references {
            for item in projection
                .dependencies
                .iter()
                .flat_map(|dependency| &dependency.items)
                .filter(|item| item.rust_path == *reference)
            {
                required_projected
                    .entry(&item.rust_path)
                    .or_insert_with(|| (item, BTreeSet::new()))
                    .1
                    .insert(&source.rust_path);
            }
        }
    }
    output.push_str("#\n# Required admitted projected declarations\n");
    if required_projected.is_empty() {
        output.push_str("# None\n");
        return;
    }
    for (rust_path, (item, contracts)) in required_projected {
        output.push_str("#\n");
        write_inventory_comment(output, "", &["Native path: ", rust_path]);
        write_inventory_comment(output, "", &["Terrane namespace: ", &item.namespace]);
        write_inventory_comment(output, "", &["Projected declaration: ", &item.name]);
        output.push_str("# Required by projection contracts:\n");
        for contract in contracts {
            write_inventory_comment(output, "", &["- ", contract]);
        }
    }
}

pub(super) fn unavailable_member_name(
    owner: &ProjectedItem,
    declined: &DeclinedItem,
    demand_sites: &ProjectionDemandSites,
) -> Option<String> {
    let member = declined.rust_path.rsplit("::").next()?;
    // Synthetic methods can use Rust spelling directly in Terrane source.
    if member.contains('_') {
        let key = (
            owner.namespace.clone(),
            owner.name.clone(),
            Some(member.to_owned()),
        );
        if demand_sites.contains_key(&key) {
            return key.2;
        }
    }
    Some(member.replace('_', "-"))
}

pub(super) fn render_unavailable_projection(
    output: &mut String,
    unavailable: &UnavailableProjection,
) {
    let status = if unavailable.is_required() {
        "required"
    } else {
        "unused"
    };
    output.push_str("#\n");
    write_inventory_comment(output, "", &["Native path: ", &unavailable.rust_path]);
    write_inventory_comment(output, "", &["Terrane namespace: ", &unavailable.namespace]);
    let (separator, member) = unavailable
        .member
        .as_deref()
        .map_or(("", ""), |name| (".", name));
    write_inventory_comment(
        output,
        "",
        &[
            "Unavailable declaration: ",
            &unavailable.name,
            separator,
            member,
        ],
    );
    writeln!(output, "# Projection status: unavailable ({status})")
        .expect("writing to a string cannot fail");
    write_inventory_comment(output, "", &["Projection gap: ", &unavailable.reason]);
    if let Some(partial) = unavailable
        .partial
        .as_ref()
        .filter(|_| unavailable.is_required())
    {
        render_partial_projection(output, partial);
    }
    render_demand_sites(output, Some(&unavailable.required_by));
    if !unavailable.required_by_contracts.is_empty() {
        output.push_str("# Required by projection contracts:\n");
        for contract in &unavailable.required_by_contracts {
            write_inventory_comment(output, "", &["- ", contract]);
        }
    }
}

fn render_partial_projection(output: &mut String, partial: &PartialProjection) {
    match partial {
        PartialProjection::Function {
            signature,
            generic_constraints,
            callback_shapes,
        } => {
            output.push_str("# Generated partial contract: function\n");
            write_inventory_comment(output, "", &["Function shape: ", signature]);
            for constraint in generic_constraints {
                write_inventory_comment(output, "", &["Generic constraint: ", constraint]);
            }
            for callback in callback_shapes {
                write_inventory_comment(
                    output,
                    "",
                    &[
                        "Callback parameter `",
                        &callback.parameter,
                        "`: ",
                        &callback.contract,
                    ],
                );
                for method in &callback.methods {
                    write_inventory_comment(output, "", &["  Required callback method: ", method]);
                }
            }
        }
        PartialProjection::NominalType {
            declaration,
            native_kind,
            generic_parameters,
        } => {
            if native_kind == "trait" && !generic_parameters.is_empty() {
                output.push_str(
                    "# Generated partial contract: parameterized native trait template\n",
                );
                write_inventory_comment(
                    output,
                    "",
                    &[
                        "Native trait template parameters: ",
                        &generic_parameters.join(", "),
                    ],
                );
                output.push_str("# Terrane nominal declaration: none\n");
            } else {
                write_inventory_comment(output, "", &["Generated partial contract: ", native_kind]);
                write_inventory_comment(
                    output,
                    "",
                    &["Terrane nominal declaration: ", declaration],
                );
                if !generic_parameters.is_empty() {
                    write_inventory_comment(
                        output,
                        "",
                        &[
                            "Residual native generic parameters: ",
                            &generic_parameters.join(", "),
                        ],
                    );
                }
            }
        }
        PartialProjection::Namespace => {
            output.push_str(
                "# Generated partial contract: namespace container; no value declaration\n",
            );
        }
    }
}

pub(super) fn render_demand_sites(output: &mut String, sites: Option<&BTreeSet<String>>) {
    let Some(sites) = sites.filter(|sites| !sites.is_empty()) else {
        output.push_str("# Required by: none\n");
        return;
    };
    output.push_str("# Required by:\n");
    for site in sites {
        write_inventory_comment(output, "", &["- ", site]);
    }
}

/// Demand-selected declaration graph. Inventory rendering is one view of this graph,
/// not a serialization format for the checker.
pub(crate) struct ProjectedNamespace<'a> {
    pub(crate) namespace: String,
    pub(crate) aliases: BTreeMap<String, String>,
    pub(crate) nominals: Vec<(String, Option<&'a ProjectedItem>)>,
    pub(crate) callables: Vec<NamespaceCallable<'a>>,
    pub(crate) reexports: Vec<(&'a str, &'a ProjectedItem)>,
}

pub(crate) enum NamespaceCallable<'a> {
    Published(&'a crate::semantics::FunctionContract),
    Inventory(&'a ProjectedItem),
}

#[derive(Default)]
pub(crate) struct BindingNominals<'a> {
    by_path: Vec<&'a ProjectedItem>,
    by_name: Vec<&'a ProjectedItem>,
}

impl<'a> BindingNominals<'a> {
    pub(crate) fn new(projection: &'a Projection) -> Self {
        let mut by_path = projection
            .dependencies
            .iter()
            .flat_map(|dependency| &dependency.items)
            .filter(|item| !item.namespace.starts_with("/core/"))
            .collect::<Vec<_>>();
        let mut by_name = by_path.clone();
        by_path.sort_by_key(|item| item.rust_path.as_str());
        by_name.sort_unstable_by_key(|item| item.name.as_str());
        Self { by_path, by_name }
    }

    fn path(&self, rust_path: &str) -> &[&'a ProjectedItem] {
        let start = self
            .by_path
            .partition_point(|item| item.rust_path.as_str() < rust_path);
        let suffix = &self.by_path[start..];
        &suffix[..suffix.partition_point(|item| item.rust_path == rust_path)]
    }

    pub(crate) fn find(&self, rust_path: &str, name: &str) -> Option<&'a ProjectedItem> {
        let path = self.path(rust_path);
        path.iter()
            .copied()
            .find(|item| item.name == name)
            .or_else(|| path.first().copied())
            .or_else(|| {
                let start = self
                    .by_name
                    .partition_point(|item| item.name.as_str() < name);
                best_projected_prefix(
                    self.by_name[start..]
                        .iter()
                        .copied()
                        .take_while(|item| item.name == name),
                    rust_path,
                )
            })
    }
}

/// Select just the nominal names that participate in an operation's public
/// type. Bindings use the same type conversion as checker declaration intake.
pub(crate) fn binding_namespace<'a>(
    nominals: &std::cell::OnceCell<BindingNominals<'a>>,
    projection: &'a Projection,
    owner: &ProjectedItem,
    function: &ProjectedFunction,
    foreign: &mut BTreeMap<String, String>,
) -> ProjectedNamespace<'a> {
    collect_foreign_function(function, foreign);
    binding_type_namespace(nominals, projection, owner, foreign)
}

pub(crate) fn binding_nominal_namespace<'a, 't>(
    nominals: &std::cell::OnceCell<BindingNominals<'a>>,
    projection: &'a Projection,
    owner: &ProjectedItem,
    fields: impl Iterator<Item = &'t ProjectedType>,
) -> ProjectedNamespace<'a> {
    let mut foreign = BTreeMap::new();
    for field in fields {
        collect_foreign_type(field, &mut foreign);
    }
    binding_type_namespace(nominals, projection, owner, &mut foreign)
}

fn binding_type_namespace<'a>(
    nominals: &std::cell::OnceCell<BindingNominals<'a>>,
    projection: &'a Projection,
    owner: &ProjectedItem,
    foreign: &mut BTreeMap<String, String>,
) -> ProjectedNamespace<'a> {
    let (aliases, declarations) = if foreign.is_empty() {
        (BTreeMap::new(), Vec::new())
    } else {
        let lookup = nominals.get_or_init(|| BindingNominals::new(projection));
        for (path, name) in foreign.iter_mut() {
            if let Some(item) = lookup.path(path).last() {
                name.clone_from(&item.name);
            }
        }
        let aliases = source_foreign_aliases_with(foreign, &owner.namespace, |path, name| {
            lookup.find(path, name)
        });
        let declarations = foreign
            .iter()
            .map(|(path, name)| (aliases[path].clone(), lookup.find(path, name)))
            .collect();
        (aliases, declarations)
    };
    ProjectedNamespace {
        namespace: owner.namespace.clone(),
        aliases,
        nominals: declarations,
        callables: Vec::new(),
        reexports: Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum NamespaceView {
    Inventory,
    Declarations,
}

pub(super) fn projected_namespaces<'a>(
    projection: &'a Projection,
    imports: &BTreeMap<String, BTreeSet<String>>,
    demands: &ProjectedMemberDemands,
    view: NamespaceView,
) -> Result<(Vec<ProjectedNamespace<'a>>, ProjectedMemberDemands), String> {
    let all_items = projection
        .dependencies
        .iter()
        .flat_map(|dependency| &dependency.items)
        // Bundled core carriers must not redirect an advertised native declaration.
        .filter(|item| !item.namespace.starts_with("/core/"))
        .collect::<Vec<_>>();
    let demands = source_member_demands(projection, &all_items, demands);
    let projected_error = |path: &str| {
        let (namespace, name) = projection.projected_error_identity(path)?;
        projection.item(namespace, name)
    };
    let published = (view == NamespaceView::Declarations).then_some(projection);
    let imports =
        expanded_source_imports(&all_items, imports, &demands, &projected_error, published);
    let mut units = Vec::new();
    for (namespace, names) in imports {
        for name in &names {
            if let Some(details) = projection.item_ambiguity(&namespace, name) {
                return Err(format!(
                    "projected import `{namespace}::{name}` is ambiguous: {details}"
                ));
            }
        }
        let selected = all_items
            .iter()
            .copied()
            .filter(|item| item.namespace == namespace && names.contains(&item.name))
            .collect::<Vec<_>>();
        let mut foreign = SourceForeign::default();
        let mut callables = Vec::new();
        if let Some(projection) = published {
            for name in &names {
                if let Some(entry) = projection.checked_calls.free_callable(&namespace, name) {
                    callables.push(NamespaceCallable::Published(&entry.source));
                    foreign.collect_declaration(projection, &entry.source, &entry.imports);
                }
            }
        }
        if selected.is_empty() && callables.is_empty() {
            continue;
        }
        let foreign = collect_source_foreign(
            &all_items,
            &selected,
            &demands,
            &projected_error,
            published,
            foreign,
        );
        let find_item = |path: &str, name: &str| foreign.find_item(&all_items, path, name);
        let aliases = source_foreign_aliases_with(&foreign.names, &namespace, find_item);
        let mut ordered = foreign.names.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|(path, name)| {
            let item = find_item(path, name);
            let cross_namespace = item.is_some_and(|item| item.namespace != namespace);
            // Only the rendered inventory needs declaration-before-use ordering.
            if published.is_some() {
                return (!cross_namespace, 0, aliases.get(*path));
            }
            let dependency_count = inventory_dependency_count(&all_items, path, name);
            (!cross_namespace, dependency_count, aliases.get(*path))
        });
        let mut unique = BTreeSet::new();
        let nominals = ordered
            .into_iter()
            .filter_map(|(path, name)| {
                let item = find_item(path, name);
                let canonical_path = item.map_or(path.as_str(), |item| item.rust_path.as_str());
                unique
                    .insert(canonical_path)
                    .then(|| (aliases[path].clone(), item))
            })
            .collect();
        let mut reexports = Vec::new();
        for item in selected {
            if matches!(
                item.kind,
                ProjectedKind::Function(_) | ProjectedKind::Macro(_)
            ) {
                if published.is_none() || matches!(item.kind, ProjectedKind::Macro(_)) {
                    callables.push(NamespaceCallable::Inventory(item));
                }
            } else if aliases
                .get(&item.rust_path)
                .is_some_and(|name| name != &item.name)
                && let Some(canonical) = find_item(&item.rust_path, &foreign.names[&item.rust_path])
            {
                reexports.push((item.name.as_str(), canonical));
            }
        }
        units.push(ProjectedNamespace {
            namespace,
            aliases,
            nominals,
            callables,
            reexports,
        });
    }
    Ok((units, demands))
}

/// Look up the owner once, not once for every method in a Rust impl.
pub(crate) fn projected_member_filter<'a>(
    namespace: &str,
    owner: &str,
    demanded: &'a ProjectedMemberDemands,
) -> impl Fn(&str) -> bool + Copy + 'a {
    let members = demanded.get(&(namespace.to_owned(), owner.to_owned()));
    move |name| members.is_some_and(|names| names.contains(name))
}

pub(super) fn source_member_demands(
    projection: &Projection,
    all_items: &[&ProjectedItem],
    demanded: &ProjectedMemberDemands,
) -> ProjectedMemberDemands {
    let mut native_members = BTreeMap::<std::borrow::Cow<'_, str>, BTreeSet<&String>>::new();
    for item in all_items {
        if let Some(members) = demanded.get(&(item.namespace.clone(), item.name.clone())) {
            native_members
                .entry(projection.canonical_native_type(&item.rust_path))
                .or_default()
                .extend(members);
        }
    }
    let mut expanded = demanded.clone();
    for item in all_items {
        if let Some(members) =
            native_members.get(&projection.canonical_native_type(&item.rust_path))
        {
            expanded
                .entry((item.namespace.clone(), item.name.clone()))
                .or_default()
                .extend(members.iter().map(|name| (*name).clone()));
        }
    }
    expanded
}

fn expanded_source_imports<'a>(
    all_items: &[&'a ProjectedItem],
    imports: &BTreeMap<String, BTreeSet<String>>,
    demanded_members: &ProjectedMemberDemands,
    projected_error: &impl Fn(&str) -> Option<&'a ProjectedItem>,
    published: Option<&'a Projection>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut expanded = imports.clone();
    loop {
        let previous_count = expanded.values().map(BTreeSet::len).sum::<usize>();
        let selected = all_items
            .iter()
            .copied()
            .filter(|item| {
                expanded
                    .get(&item.namespace)
                    .is_some_and(|names| names.contains(&item.name))
            })
            .collect::<Vec<_>>();
        let mut foreign = SourceForeign::default();
        if let Some(projection) = published {
            for (namespace, names) in &expanded {
                for name in names {
                    if let Some(entry) = projection.checked_calls.free_callable(namespace, name) {
                        foreign.collect_declaration(projection, &entry.source, &entry.imports);
                    }
                }
            }
        }
        let foreign = collect_source_foreign(
            all_items,
            &selected,
            demanded_members,
            projected_error,
            published,
            foreign,
        );
        for (rust_path, name) in &foreign.names {
            if let Some(item) = foreign.find_item(all_items, rust_path, name).or_else(|| {
                let owner_path = crate::rust_ir::rust_type_constructor(rust_path)?;
                projected_item_for_foreign(all_items, &owner_path, name)
            }) {
                expanded
                    .entry(item.namespace.clone())
                    .or_default()
                    .insert(item.name.clone());
            }
        }
        if expanded.values().map(BTreeSet::len).sum::<usize>() == previous_count {
            return expanded;
        }
    }
}

pub(super) fn projected_item_for_foreign<'a>(
    all_items: &[&'a ProjectedItem],
    rust_path: &str,
    name: &str,
) -> Option<&'a ProjectedItem> {
    if let Some(exact_named) = all_items
        .iter()
        .copied()
        .find(|item| item.rust_path == rust_path && item.name == name)
    {
        return Some(exact_named);
    }
    if let Some(exact) = all_items
        .iter()
        .copied()
        .find(|item| item.rust_path == rust_path)
    {
        return Some(exact);
    }
    best_projected_prefix(
        all_items.iter().copied().filter(|item| item.name == name),
        rust_path,
    )
}

fn best_projected_prefix<'a>(
    items: impl Iterator<Item = &'a ProjectedItem>,
    rust_path: &str,
) -> Option<&'a ProjectedItem> {
    let mut best = None::<(usize, &ProjectedItem)>;
    let mut tied = false;
    for item in items {
        if let Some((parent, _)) = item.rust_path.rsplit_once("::")
            && rust_path
                .strip_prefix(parent)
                .is_some_and(|suffix| suffix.starts_with("::"))
        {
            match best {
                Some((rank, _)) if rank > parent.len() => {}
                Some((rank, _)) if rank == parent.len() => tied = true,
                _ => {
                    best = Some((parent.len(), item));
                    tied = false;
                }
            }
        }
    }
    best.filter(|_| !tied).map(|(_, item)| item)
}

#[derive(Default)]
pub(super) struct SourceForeign<'a> {
    pub(super) names: BTreeMap<String, String>,
    errors: BTreeMap<&'a str, &'a ProjectedItem>,
}

impl<'a> SourceForeign<'a> {
    fn find_item(
        &self,
        all_items: &[&'a ProjectedItem],
        path: &str,
        name: &str,
    ) -> Option<&'a ProjectedItem> {
        self.errors
            .get(path)
            .copied()
            .or_else(|| projected_item_for_foreign(all_items, path, name))
    }

    fn collect_error(
        &mut self,
        error: Option<&str>,
        projected_error: &impl Fn(&str) -> Option<&'a ProjectedItem>,
    ) {
        if let Some(path) = error
            && !self.errors.contains_key(path)
            && let Some(item) = projected_error(path)
        {
            self.insert_error(item);
        }
    }

    fn insert_error(&mut self, item: &'a ProjectedItem) {
        self.errors.insert(&item.rust_path, item);
        if !self.names.contains_key(&item.rust_path) {
            self.names.insert(item.rust_path.clone(), item.name.clone());
        }
    }

    fn collect_callable(
        &mut self,
        function: &ProjectedFunction,
        projected_error: &impl Fn(&str) -> Option<&'a ProjectedItem>,
    ) {
        collect_foreign_function(function, &mut self.names);
        self.collect_error(function.error.as_deref(), projected_error);
    }

    fn collect_declaration(
        &mut self,
        projection: &'a Projection,
        source: &crate::semantics::FunctionContract,
        imports: &[(String, String)],
    ) {
        for (path, name) in imports {
            if self.names.get(path) != Some(name) {
                self.names.insert(path.clone(), name.clone());
            }
        }
        for ty in &source.thrown_types {
            if let crate::semantics::ValueType::Object(error) = ty
                && let Some(item) = projection.item(&error.namespace, &error.name)
            {
                self.insert_error(item);
            }
        }
    }

    fn collect_members(
        &mut self,
        item: &'a ProjectedItem,
        demands: &ProjectedMemberDemands,
        projected_error: &impl Fn(&str) -> Option<&'a ProjectedItem>,
        published: Option<&'a Projection>,
    ) {
        let include = projected_member_filter(&item.namespace, &item.name, demands);
        if let Some(projection) = published {
            let protocol = matches!(item.kind, ProjectedKind::Interface(_));
            for (_, _, signature) in projection
                .checked_calls
                .member_declarations(item, |name| protocol || include(name))
            {
                if let Some(checked_calls::PublishedSignature::Contract(source, imports)) =
                    signature
                {
                    self.collect_declaration(projection, source, imports);
                }
            }
            return;
        }
        match &item.kind {
            ProjectedKind::Interface(interface) => {
                for method in &interface.methods {
                    self.collect_callable(&method.function, projected_error);
                }
            }
            ProjectedKind::ForeignType {
                methods,
                static_methods,
                ..
            }
            | ProjectedKind::Enum {
                methods,
                static_methods,
                ..
            } => {
                if let ProjectedKind::ForeignType {
                    constructor: Some(constructor),
                    ..
                } = &item.kind
                {
                    for parameter in &constructor.parameters {
                        collect_foreign_type(&parameter.ty, &mut self.names);
                    }
                    self.collect_error(constructor.error.as_deref(), projected_error);
                }
                for method in methods
                    .iter()
                    .chain(static_methods)
                    .filter(|method| include(&method.name))
                {
                    self.collect_callable(method, projected_error);
                }
            }
            _ => {}
        }
    }

    fn collect_nominal(
        &mut self,
        item: &'a ProjectedItem,
        demands: &ProjectedMemberDemands,
        projected_error: &impl Fn(&str) -> Option<&'a ProjectedItem>,
        published: Option<&'a Projection>,
    ) {
        if let ProjectedKind::ForeignType { fields, .. } = &item.kind {
            for field in fields {
                collect_foreign_type(&field.ty, &mut self.names);
            }
        }
        match &item.kind {
            ProjectedKind::Interface(interface) => {
                for supertrait in &interface.supertraits {
                    self.names
                        .insert(supertrait.rust_path.clone(), supertrait.name.clone());
                }
            }
            ProjectedKind::ForeignType { constants, .. }
            | ProjectedKind::Enum { constants, .. } => {
                for constant in constants {
                    collect_foreign_type(&constant.ty, &mut self.names);
                }
            }
            _ => return,
        }
        self.collect_members(item, demands, projected_error, published);
    }
}

pub(super) fn collect_source_foreign<'a>(
    all_items: &[&'a ProjectedItem],
    selected: &[&'a ProjectedItem],
    demanded_members: &ProjectedMemberDemands,
    projected_error: &impl Fn(&str) -> Option<&'a ProjectedItem>,
    published: Option<&'a Projection>,
    mut foreign: SourceForeign<'a>,
) -> SourceForeign<'a> {
    for item in selected {
        match &item.kind {
            ProjectedKind::Macro(_) => {}
            ProjectedKind::Function(function) => {
                if published.is_none() {
                    foreign.collect_callable(function, projected_error);
                }
            }
            _ => {
                foreign
                    .names
                    .insert(item.rust_path.clone(), item.name.clone());
                foreign.collect_nominal(item, demanded_members, projected_error, published);
            }
        }
    }
    loop {
        let previous_counts = (foreign.names.len(), foreign.errors.len());
        let referenced = foreign.names.keys().cloned().collect::<Vec<_>>();
        for rust_path in referenced {
            let Some(item) = foreign.errors.get(rust_path.as_str()).copied().or_else(|| {
                all_items
                    .iter()
                    .copied()
                    .find(|item| item.rust_path == rust_path)
            }) else {
                continue;
            };
            foreign.collect_nominal(item, demanded_members, projected_error, published);
        }
        if (foreign.names.len(), foreign.errors.len()) == previous_counts {
            for item in all_items {
                if let Some(name) = foreign.names.get_mut(&item.rust_path) {
                    let canonical = foreign.errors.get(item.rust_path.as_str()).unwrap_or(item);
                    name.clone_from(&canonical.name);
                }
            }
            return foreign;
        }
    }
}

fn source_foreign_aliases_with<'a>(
    foreign: &BTreeMap<String, String>,
    namespace: &str,
    find_item: impl Fn(&str, &str) -> Option<&'a ProjectedItem>,
) -> BTreeMap<String, String> {
    let is_generic = |item: &ProjectedItem| {
        matches!(
            &item.kind,
            ProjectedKind::ForeignType { generic_parameters, .. }
                | ProjectedKind::Enum { generic_parameters, .. }
                if !generic_parameters.is_empty()
        )
    };
    let mut declarations = BTreeMap::new();
    for (rust_path, name) in foreign {
        if let Some(item) = find_item(rust_path, name)
            && is_generic(item)
        {
            declarations.insert(item.rust_path.clone(), item.name.clone());
        } else {
            declarations.insert(rust_path.clone(), name.clone());
        }
    }
    let names = foreign_aliases(&declarations);
    let mut aliases = BTreeMap::new();
    for (rust_path, name) in foreign {
        let item = find_item(rust_path, name);
        let alias = match item {
            Some(item) if item.namespace == namespace => item.name.clone(),
            Some(item) => names
                .get(&item.rust_path)
                .unwrap_or_else(|| &names[rust_path])
                .clone(),
            None => names[rust_path].clone(),
        };
        aliases.insert(rust_path.clone(), alias.clone());
        if let Some(item) = item
            && is_generic(item)
        {
            // These constructor keys distinguish admitted generic declarations
            // from closed foreign fallback classes with readable applied names.
            if let Some(constructor) = crate::rust_ir::rust_type_constructor(rust_path) {
                aliases.insert(constructor, alias.clone());
            }
            if let Some(constructor) = crate::rust_ir::rust_type_constructor(&item.rust_path) {
                aliases.insert(constructor, alias);
            }
        }
    }
    aliases
}

pub(super) fn foreign_aliases(foreign: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let preferred = foreign
        .iter()
        .map(|(rust_path, name)| {
            (
                rust_path.as_str(),
                preferred_foreign_name(rust_path, name).replace('_', "-"),
            )
        })
        .collect::<Vec<_>>();
    let counts = preferred
        .iter()
        .fold(BTreeMap::new(), |mut counts, (_, name)| {
            *counts.entry(name.clone()).or_insert(0_usize) += 1;
            counts
        });
    let qualified = preferred
        .iter()
        .map(|(rust_path, name)| {
            (counts[name] != 1)
                .then(|| readable_generic_foreign_name(rust_path, name))
                .flatten()
        })
        .collect::<Vec<_>>();
    let qualified_counts = qualified
        .iter()
        .flatten()
        .fold(BTreeMap::new(), |mut counts, name| {
            *counts.entry(name.clone()).or_insert(0_usize) += 1;
            counts
        });
    preferred
        .into_iter()
        .zip(qualified)
        .map(|((rust_path, name), qualified)| {
            let alias = if counts[&name] == 1 {
                name
            } else if let Some(qualified) =
                qualified.filter(|candidate| qualified_counts[candidate] == 1)
            {
                qualified
            } else {
                let digest = format!("{:x}", Sha256::digest(rust_path.as_bytes()));
                format!("{name}-hash-h{}", &digest[..12])
            };
            (rust_path.to_owned(), alias)
        })
        .collect()
}

fn readable_generic_foreign_name(rust_path: &str, name: &str) -> Option<String> {
    let (_, arguments) = rust_path.split_once('<')?;
    let arguments = arguments.strip_suffix('>')?;
    let mut readable = String::with_capacity(name.len() + 4 + arguments.len());
    readable.push_str(name);
    readable.push_str("-of-");
    let mut separator = false;
    for character in arguments.chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !readable.ends_with('-') {
                readable.push('-');
            }
            separator = false;
            readable.push(character);
        } else {
            separator = true;
        }
    }
    (!readable.ends_with("-of-")).then_some(readable)
}

fn preferred_foreign_name(rust_path: &str, projected_name: &str) -> String {
    let constructor = rust_path
        .split_once('<')
        .map_or(rust_path, |(constructor, _)| constructor);
    let short = constructor.rsplit("::").next().unwrap_or(constructor);
    let generated = instantiated_type_name(short, rust_path);
    if generated == projected_name {
        short.to_owned()
    } else {
        projected_name.to_owned()
    }
}

pub(super) fn collect_foreign_function(
    function: &ProjectedFunction,
    foreign: &mut BTreeMap<String, String>,
) {
    for parameter in &function.parameters {
        collect_foreign_type(&parameter.ty, foreign);
        if let Some(associated) = &parameter.associated_type {
            collect_foreign_type(&associated.ty, foreign);
        }
    }
    collect_foreign_type(&function.result, foreign);
    if let Some(factory) = &function.conditional_factory {
        for candidate in &factory.awaitability {
            collect_foreign_type(&candidate.result, foreign);
        }
    }
}

pub(super) fn collect_foreign_type(ty: &ProjectedType, foreign: &mut BTreeMap<String, String>) {
    match ty {
        ProjectedType::Foreign {
            rust_path,
            name,
            arguments,
            ..
        } => {
            foreign.insert(rust_path.clone(), name.clone());
            for argument in arguments {
                collect_foreign_type(argument, foreign);
            }
        }
        ProjectedType::OwnedInterface {
            trait_path,
            name,
            associated_type,
            ..
        } => {
            foreign.insert(trait_path.clone(), name.clone());
            if let Some(associated) = associated_type {
                collect_foreign_type(&associated.ty, foreign);
            }
        }

        ProjectedType::InvocationScoped { owned, name, .. } => {
            if name == "borrowed-option" {
                foreign.insert("std::option::Option".to_owned(), name.clone());
            }
            collect_foreign_type(owned, foreign);
        }
        ProjectedType::Optional(inner)
        | ProjectedType::AsyncIterationStep(inner)
        | ProjectedType::Sequence { item: inner, .. }
        | ProjectedType::Set { item: inner, .. }
        | ProjectedType::Reference { inner, .. } => collect_foreign_type(inner, foreign),
        ProjectedType::Mapping { key, value, .. } => {
            collect_foreign_type(key, foreign);
            collect_foreign_type(value, foreign);
        }
        ProjectedType::Tuple(items) => {
            for item in items {
                collect_foreign_type(item, foreign);
            }
        }
        ProjectedType::Callback {
            parameters, result, ..
        } => {
            for parameter in parameters {
                collect_foreign_type(parameter, foreign);
            }
            collect_foreign_type(result, foreign);
        }
        _ => {}
    }
}
fn render_projected_type_parameters(
    output: &mut String,
    parameters: &[ProjectedGenericParameter],
    aliases: &BTreeMap<String, String>,
) {
    if parameters.is_empty() {
        return;
    }
    output.push_str(" of (");
    for (index, parameter) in parameters.iter().enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        output.push_str(&parameter.name);
        if let [bound] = parameter.rust_bounds.as_slice()
            && let Some(projected_bound) = aliases.get(bound)
        {
            write!(output, " implements {projected_bound}")
                .expect("writing to a string cannot fail");
        }
    }
    output.push(')');
}

fn projected_selector_type_name(
    ty: &ProjectedType,
    aliases: &BTreeMap<String, String>,
) -> Option<String> {
    match ty {
        ProjectedType::RustInt(name) => terrane_ir_interop::scalar::Primitive::classify(name)
            .and_then(terrane_ir_interop::scalar::Primitive::fixed_integer_spelling)
            .map(str::to_owned),
        ProjectedType::FixedInt(_)
        | ProjectedType::Float32
        | ProjectedType::Float
        | ProjectedType::Int
        | ProjectedType::Bool
        | ProjectedType::String
        | ProjectedType::BorrowedString
        | ProjectedType::Bytes
        | ProjectedType::BorrowedBytes
        | ProjectedType::None => Some(ty.terrane_name()),
        ProjectedType::Foreign {
            rust_path,
            base_rust_path,
            name,
            arguments,
        } => {
            let alias = aliases.get(base_rust_path)?;
            if arguments.is_empty() {
                return aliases
                    .get(rust_path)
                    .cloned()
                    .or_else(|| Some(name.clone()));
            }
            let arguments = arguments
                .iter()
                .map(|argument| projected_selector_type_name(argument, aliases))
                .collect::<Option<Vec<_>>>()?;
            Some(format!("{alias} of ({})", arguments.join(", ")))
        }
        ProjectedType::Sequence { item, .. } => Some(format!(
            "list of {}",
            projected_selector_type_name(item, aliases)?
        )),
        ProjectedType::Optional(inner) => Some(format!(
            "({})|none",
            projected_selector_type_name(inner, aliases)?
        )),
        _ => None,
    }
}

pub(super) fn render_foreign_import(
    output: &mut String,
    namespace: &str,
    imported: &str,
    name: &str,
) {
    write!(output, "from {namespace} import {imported}").expect("writing to a string cannot fail");
    if name != imported {
        write!(output, " as {name}").expect("writing to a string cannot fail");
    }
    output.push('\n');
}

fn foreign_generics(kind: Option<&ProjectedKind>) -> &[ProjectedGenericParameter] {
    match kind {
        Some(
            ProjectedKind::ForeignType {
                generic_parameters, ..
            }
            | ProjectedKind::Enum {
                generic_parameters, ..
            },
        ) => generic_parameters,
        _ => &[],
    }
}

pub(super) fn render_foreign_declaration(
    output: &mut String,
    namespace: &str,
    name: &str,
    projected_item: Option<&ProjectedItem>,
    types: &SourceTypes<'_>,
    demanded_members: &ProjectedMemberDemands,
    unavailable_members: Option<&UnavailableMemberMap<'_>>,
) {
    if let Some(item) = projected_item
        && item.namespace != namespace
    {
        render_foreign_import(output, &item.namespace, &item.name, name);
        return;
    }
    let aliases = types.aliases;
    match projected_item.map(|item| &item.kind) {
        Some(ProjectedKind::Interface(interface)) => {
            writeln!(
                output,
                "{}interface {name}",
                if interface.is_unsafe { "unsafe " } else { "" }
            )
            .expect("writing to a string cannot fail");
            for method in &interface.methods {
                render_interface_method(output, method, types);
            }
        }
        projected_kind => {
            output.push_str("class ");
            output.push_str(name);
            render_projected_type_parameters(output, foreign_generics(projected_kind), aliases);
            output.push('\n');
            if let Some(
                ProjectedKind::ForeignType {
                    methods,
                    static_methods,
                    constants,
                    ..
                }
                | ProjectedKind::Enum {
                    methods,
                    static_methods,
                    constants,
                    ..
                },
            ) = projected_kind
            {
                if let ProjectedKind::ForeignType {
                    fields,
                    constructor,
                    ..
                } = projected_kind.expect("matched projected kind")
                {
                    for field in fields {
                        writeln!(
                            output,
                            "    {} {}",
                            field.name,
                            projected_type_name(&field.ty, aliases)
                        )
                        .expect("writing to a string cannot fail");
                    }
                    if let Some(constructor) = constructor {
                        let mut declaration = constructor.clone();
                        declaration.result = ProjectedType::None;
                        render_function(
                            output,
                            &declaration,
                            false,
                            4,
                            aliases,
                            None,
                            types.error(constructor),
                        );
                    }
                }
                for constant in constants {
                    render_projected_constant(output, constant, aliases);
                }
                let include = projected_member_filter(namespace, name, demanded_members);
                for method in methods.iter().filter(|method| include(&method.name)) {
                    render_function(output, method, false, 4, aliases, None, types.error(method));
                }
                for method in static_methods.iter().filter(|method| include(&method.name)) {
                    render_function(
                        output,
                        method,
                        false,
                        4,
                        aliases,
                        Some(name),
                        types.error(method),
                    );
                }
            }
        }
    }
    if unavailable_members.is_some()
        && let Some(item) = projected_item.filter(|item| item.namespace == namespace)
    {
        render_omitted_admitted_members(output, item, demanded_members);
    }
    render_unavailable_members_for_item(output, namespace, projected_item, unavailable_members);
    output.push('\n');
}

fn render_projected_constant(
    output: &mut String,
    constant: &ProjectedConstant,
    aliases: &BTreeMap<String, String>,
) {
    write!(
        output,
        "    constant {} {}",
        constant.name,
        projected_type_name(&constant.ty, aliases)
    )
    .expect("writing to a string cannot fail");
    if let Some(value) = &constant.terrane_value {
        write!(output, " = {value}").expect("writing to a string cannot fail");
    }
    output.push('\n');
}

fn render_unavailable_members_for_item(
    output: &mut String,
    namespace: &str,
    item: Option<&ProjectedItem>,
    unavailable_members: Option<&UnavailableMemberMap<'_>>,
) {
    let Some(item) = item.filter(|item| item.namespace == namespace) else {
        return;
    };
    if let Some(unavailable) =
        unavailable_members.and_then(|members| members.get(&(namespace, item.name.as_str())))
    {
        render_unavailable_members(output, unavailable);
    }
}

pub(super) fn inventory_member_syntax_gap(function: &ProjectedFunction) -> Option<String> {
    let mut text = "namespace projection-inventory\n\nclass Inventory\n".to_owned();
    render_function(
        &mut text,
        function,
        false,
        4,
        &BTreeMap::new(),
        function.receiver.is_none().then_some("Inventory"),
        function.error.as_ref().map(|_| "dependency-error"),
    );
    let source = crate::SourceFile::new(0, PathBuf::from(super::GENERATED_PROJECTION_FILE), text);
    let lexed = match crate::lexer::lex(&source) {
        Ok(lexed) => lexed,
        Err(diagnostics) => {
            return diagnostics
                .first()
                .map(|diagnostic| diagnostic.message.clone());
        }
    };
    crate::parser::parse_with_generated_projection(&source, lexed, true)
        .diagnostics
        .first()
        .map(|diagnostic| diagnostic.message.clone())
}

fn render_omitted_admitted_members(
    output: &mut String,
    item: &ProjectedItem,
    demanded_members: &ProjectedMemberDemands,
) {
    let functions = match &item.kind {
        ProjectedKind::ForeignType {
            methods,
            static_methods,
            ..
        }
        | ProjectedKind::Enum {
            methods,
            static_methods,
            ..
        } => methods.iter().chain(static_methods),
        _ => return,
    };
    let include = projected_member_filter(&item.namespace, &item.name, demanded_members);
    let omitted = functions
        .filter(|function| {
            !include(&function.name) && !super::conversions::is_from_conversion(function)
        })
        .collect::<Vec<_>>();
    if omitted.is_empty() {
        return;
    }
    output.push_str("  #\n  # Admitted native members without syntax-valid generated source\n");
    for function in omitted {
        output.push_str("  #\n");
        write_inventory_comment(output, "  ", &[&function.name]);
        write_inventory_comment(
            output,
            "  ",
            &["Native path: ", &item.rust_path, "::", &function.name],
        );
        let reason = inventory_member_syntax_gap(function)
            .unwrap_or_else(|| "not selected for generated inventory source".to_owned());
        write_inventory_comment(output, "  ", &["Inventory omission: ", &reason]);
    }
}

fn render_unavailable_members(output: &mut String, unavailable: &[&UnavailableProjection]) {
    output.push_str("  #\n  # Unavailable native members retained for structure\n");
    for entry in unavailable {
        let member = entry.member.as_deref().unwrap_or(&entry.name);
        output.push_str("  #\n");
        write_inventory_comment(output, "  ", &[member]);
        write_inventory_comment(output, "  ", &["Native path: ", &entry.rust_path]);
        if let Some(PartialProjection::Function { signature, .. }) = &entry.partial {
            write_inventory_comment(output, "  ", &["Native signature: ", signature]);
        }
        write_inventory_comment(output, "  ", &["Projection gap: ", &entry.reason]);
    }
}

fn render_interface_method(
    output: &mut String,
    method: &ProjectedInterfaceMethod,
    types: &SourceTypes<'_>,
) {
    if let Some(docs) = &method.docs {
        for line in docs.lines() {
            writeln!(output, "  ## {}", line.trim()).expect("writing to a string cannot fail");
        }
    }
    let function = &method.function;
    let foreign_aliases = types.aliases;
    let mode = match function.receiver {
        Some(Receiver::MutableBorrow) => "mutable ",
        Some(receiver) if receiver.consumes() => "consuming ",
        _ => "",
    };
    let asynchronous = if function.is_async { "async " } else { "" };
    write!(output, "  {mode}{asynchronous}function {}", function.name)
        .expect("writing to a string cannot fail");
    if function.result != ProjectedType::None {
        write!(
            output,
            " {}",
            projected_type_name(&function.result, foreign_aliases)
        )
        .expect("writing to a string cannot fail");
    }
    render_error_clause(output, types.error(function));
    output.push(';');
    if !function.parameters.is_empty() {
        output.push(' ');
        for (index, parameter) in function.parameters.iter().enumerate() {
            if index > 0 {
                output.push_str(", ");
            }
            write!(
                output,
                "{} {}{}",
                parameter.name,
                if parameter.mutable_borrow {
                    "mutable ref "
                } else if !method.provided && parameter.borrowed {
                    "ref "
                } else {
                    ""
                },
                projected_type_name(&parameter.ty, foreign_aliases)
            )
            .expect("writing to a string cannot fail");
        }
    }
    output.push('\n');
}

fn render_error_clause(output: &mut String, error: Option<&str>) {
    if let Some(error) = error {
        output.push_str(" throws ");
        output.push_str(error);
    }
}

fn inventory_dependency_count(items: &[&ProjectedItem], path: &str, name: &str) -> usize {
    let Some(ProjectedItem {
        kind:
            ProjectedKind::ForeignType {
                methods,
                static_methods,
                ..
            },
        ..
    }) = items.iter().copied().find(|item| item.rust_path == path)
    else {
        return 0;
    };
    methods
        .iter()
        .chain(static_methods)
        .map(|method| foreign_function_dependency_count(method, name))
        .sum()
}

pub(super) fn foreign_function_dependency_count(
    function: &ProjectedFunction,
    owner: &str,
) -> usize {
    function
        .parameters
        .iter()
        .map(|parameter| &parameter.ty)
        .chain(std::iter::once(&function.result))
        .filter(|ty| foreign_type_name(ty).is_some_and(|name| name != owner))
        .count()
}

fn foreign_type_name(ty: &ProjectedType) -> Option<&str> {
    match ty {
        ProjectedType::Foreign { name, .. } => Some(name),
        ProjectedType::Optional(inner)
        | ProjectedType::AsyncIterationStep(inner)
        | ProjectedType::Sequence { item: inner, .. }
        | ProjectedType::Set { item: inner, .. }
        | ProjectedType::Reference { inner, .. } => foreign_type_name(inner),
        ProjectedType::Mapping { key, value, .. } => {
            foreign_type_name(key).or_else(|| foreign_type_name(value))
        }
        ProjectedType::Tuple(items) => items.iter().find_map(foreign_type_name),
        _ => None,
    }
}

fn render_function(
    output: &mut String,
    function: &ProjectedFunction,
    public: bool,
    indent: usize,
    foreign_aliases: &BTreeMap<String, String>,
    static_owner: Option<&str>,
    error: Option<&str>,
) {
    let prefix = " ".repeat(indent);
    let visibility = if public { "public " } else { "" };
    let unsafe_ = if function.is_unsafe { "unsafe " } else { "" };
    let static_ = if static_owner.is_some() {
        "static "
    } else {
        ""
    };
    let asynchronous = if function.is_async { "async " } else { "" };
    write!(
        output,
        "{prefix}{visibility}{unsafe_}{static_}{asynchronous}function {}",
        function.name
    )
    .expect("writing to a string cannot fail");
    if function.result != ProjectedType::None
        && (function.destination_result.is_none()
            || matches!(function.result, ProjectedType::InvocationScoped { .. })
            || function.receiver.is_some())
        && !(function.chain_role == Some(ChainRole::Root)
            && matches!(
                function.result,
                ProjectedType::Opaque {
                    anonymous_chain: true,
                    ..
                }
            ))
    {
        write!(
            output,
            " {}",
            projected_type_name(&function.result, foreign_aliases)
        )
        .expect("writing to a string cannot fail");
    }
    render_error_clause(output, error);
    output.push(';');
    if !function.parameters.is_empty() {
        output.push(' ');
        for (index, parameter) in function.parameters.iter().enumerate() {
            if index != 0 {
                output.push_str(", ");
            }
            write!(
                output,
                "{} {}",
                parameter.name,
                if parameter.mutable_borrow {
                    "mutable ref "
                } else if parameter.borrowed
                    && matches!(function.result, ProjectedType::InvocationScoped { .. })
                {
                    "ref "
                } else {
                    ""
                },
            )
            .expect("writing to a string cannot fail");
            if let Some(associated) = &parameter.associated_type
                && matches!(parameter.ty, ProjectedType::Foreign { .. })
            {
                write!(
                    output,
                    "({} of {})",
                    projected_type_name(&parameter.ty, foreign_aliases),
                    projected_type_name(&associated.ty, foreign_aliases),
                )
                .expect("writing to a string cannot fail");
            } else {
                output.push_str(&projected_parameter_type_name(
                    &parameter.ty,
                    foreign_aliases,
                ));
            }
        }
    }
    output.push('\n');
}

fn projected_parameter_type_name(ty: &ProjectedType, aliases: &BTreeMap<String, String>) -> String {
    match ty {
        ProjectedType::Optional(inner) => {
            format!("({}|none)", projected_parameter_type_name(inner, aliases))
        }
        ProjectedType::Callback { .. }
        | ProjectedType::Sequence { .. }
        | ProjectedType::Mapping { .. }
        | ProjectedType::Set { .. }
        | ProjectedType::Tuple(_)
        | ProjectedType::OwnedInterface {
            associated_type: Some(_),
            ..
        } => {
            format!("({})", projected_type_name(ty, aliases))
        }
        ProjectedType::InvocationScoped {
            owned,
            expression_scoped: true,
            ..
        } if !owned.contains_open_generic()
            && !matches!(owned.as_ref(), ProjectedType::Optional(_)) =>
        {
            projected_parameter_type_name(owned, aliases)
        }
        _ => projected_type_name(ty, aliases),
    }
}

fn projected_type_name(ty: &ProjectedType, foreign_aliases: &BTreeMap<String, String>) -> String {
    projected_type_name_in_context(ty, foreign_aliases, false)
}

#[expect(
    clippy::too_many_lines,
    reason = "projected source type rendering exhaustively covers one closed type model"
)]
fn projected_type_name_in_context(
    ty: &ProjectedType,
    foreign_aliases: &BTreeMap<String, String>,
    callback_result: bool,
) -> String {
    let nested =
        |ty: &ProjectedType| projected_type_name_in_context(ty, foreign_aliases, callback_result);
    match ty {
        // A callback result or still-open native family is supplied by native
        // inference, not a source-owned monomorphic nominal descriptor.
        ProjectedType::InvocationScoped { owned, .. }
            if callback_result || owned.contains_open_generic() =>
        {
            "_".to_owned()
        }
        ProjectedType::Reference { inner, .. } => nested(inner),
        ProjectedType::Foreign {
            rust_path,
            base_rust_path,
            name,
            arguments,
        } => {
            if let Some(base) = foreign_aliases.get(base_rust_path)
                && !arguments.is_empty()
                && let Some(rendered_arguments) = arguments
                    .iter()
                    .map(|argument| projected_selector_type_name(argument, foreign_aliases))
                    .collect::<Option<Vec<_>>>()
            {
                format!("{base} of ({})", rendered_arguments.join(", "))
            } else {
                foreign_aliases
                    .get(rust_path)
                    .cloned()
                    .unwrap_or_else(|| name.clone())
            }
        }
        ProjectedType::InvocationScoped {
            owned,
            name,
            expression_scoped: true,
            ..
        } => {
            if matches!(owned.as_ref(), ProjectedType::Optional(_)) {
                name.clone()
            } else {
                nested(owned)
            }
        }
        ProjectedType::InvocationScoped { owned, .. }
            if matches!(owned.as_ref(), ProjectedType::Foreign { .. }) =>
        {
            nested(owned)
        }
        ProjectedType::InvocationScoped { .. } => "_".to_owned(),
        ProjectedType::OwnedInterface {
            trait_path,
            name,
            associated_type,
            ..
        } => {
            let base = foreign_aliases
                .get(trait_path)
                .cloned()
                .unwrap_or_else(|| name.clone());
            associated_type.as_ref().map_or(base.clone(), |associated| {
                format!(
                    "{base} of {}",
                    projected_type_name(&associated.ty, foreign_aliases)
                )
            })
        }
        ProjectedType::Optional(inner) => {
            format!("(({})|none)", nested(inner))
        }
        ProjectedType::AsyncIterationStep(inner) => {
            format!("async-iteration-step of {}", nested(inner))
        }
        ProjectedType::Sequence { item, .. } => {
            format!("list of {}", nested(item))
        }
        ProjectedType::Mapping {
            key,
            value,
            ordered,
            ..
        } => format!(
            "{}map of {}, {}",
            if *ordered { "" } else { "unordered-" },
            nested(key),
            nested(value)
        ),
        ProjectedType::Set { item, ordered, .. } => format!(
            "{}set of {}",
            if *ordered { "" } else { "unordered-" },
            nested(item)
        ),
        ProjectedType::Tuple(items) => format!("tuple of {}", nested(&items[0])),
        ProjectedType::Callback {
            parameters,
            parameter_borrows,
            parameter_rust_types,
            result,
            invocation_mode,
            is_async,
            ..
        } => {
            let mut rendered = format!(
                "{}{}function",
                invocation_mode.source_prefix(),
                if *is_async { "async " } else { "" }
            );
            if !parameters.is_empty() {
                write!(
                    rendered,
                    " from {}",
                    parameters
                        .iter()
                        .enumerate()
                        .map(|(index, parameter)| format!(
                            "{}{}",
                            if parameter_borrows.get(index) == Some(&true) {
                                if parameter_rust_types.get(index).is_some_and(|rust| matches!(
                                    syn::parse_str::<syn::Type>(rust),
                                    Ok(syn::Type::Reference(reference)) if reference.mutability.is_some()
                                )) { "mutable ref " } else { "ref " }
                            } else {
                                ""
                            },
                            projected_type_name(parameter, foreign_aliases)
                        ))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
                .expect("writing to a string cannot fail");
            }
            write!(
                rendered,
                " to {}",
                projected_type_name_in_context(result, foreign_aliases, true)
            )
            .expect("writing to a string cannot fail");
            rendered
        }
        _ => ty.terrane_name(),
    }
}
