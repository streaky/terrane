//! A Rust holder can carry one invariant lifetime across all its fields. Even
//! reading an unrelated field through that holder can keep a stored loan live.
//! Borrow stable, independent leaves before any store, and let flow analysis
//! narrow a read only when lowering will use that same split borrow.
use super::super::{mutation::for_each_mutation_place, prelude::*};
use super::{aggregate_loans::may_contain_loan, binding_identity_at, root_name};

#[derive(Clone, Debug, Default)]
pub(crate) struct FieldObservations {
    /// Observation (including `.length`) to its physical field expression.
    pub(super) places: BTreeMap<Span, Span>,
    /// Field expression to the first use, which names the shared borrow.
    pub(crate) reads: BTreeMap<Span, Span>,
    pub(crate) borrows: BTreeMap<Span, Vec<(Span, Vec<String>)>>,
    pub(crate) shared_async: super::shared_async_views::SharedAsyncViews,
}

#[derive(Default)]
struct Holder {
    projected: BTreeSet<Span>,
    fields: Fields,
    stores_loans: bool,
}

// A write to any prefix disqualifies its entire subtree. Index paths once;
// do not compare each observation to every other use of a large holder.
#[derive(Default)]
struct Fields {
    blocked: bool,
    children: BTreeMap<String, Fields>,
    observations: Vec<(Span, Span)>,
}

impl Fields {
    fn at(&mut self, path: Vec<ReferenceProjection>) -> &mut Self {
        path.into_iter().fold(self, |fields, projection| {
            let ReferenceProjection::Field(name) = projection else {
                unreachable!("plain field paths contain only field names")
            };
            fields.children.entry(name).or_default()
        })
    }

    fn finish(self, owner: Span, path: &mut Vec<String>, plan: &mut FieldObservations) {
        if self.blocked {
            return;
        }
        if let Some(&(_, first)) = self.observations.first() {
            plan.borrows
                .entry(owner)
                .or_default()
                .push((first, path.clone()));
            for (read, field) in self.observations {
                plan.places.insert(read, field);
                plan.reads.insert(field, first);
            }
        }
        for (name, child) in self.children {
            path.push(name);
            child.finish(owner, path, plan);
            path.pop();
        }
    }
}

struct Inventory<'a> {
    package: &'a SemanticPackage,
    unit: &'a SemanticUnit,
    candidates: BTreeSet<Span>,
    holders: BTreeMap<Span, Holder>,
}

impl Inventory<'_> {
    fn visit(&mut self, node: &SyntaxNode, receiver: bool) {
        let Self {
            package,
            unit,
            candidates,
            holders,
        } = self;
        if node.kind == SyntaxKind::Block {
            for statement in &node.children {
                if let Some(target) = statement.assignment_target()
                    && target.kind == SyntaxKind::Name
                    && candidates.contains(&statement.span)
                {
                    holders.insert(statement.span, Holder::default());
                }
            }
        }
        if !holders.is_empty() {
            for_each_mutation_place(package, unit, node, |target| {
                let Some(holder) = root_name(target)
                    .and_then(|root| binding_identity_at(unit, root))
                    .and_then(|owner| holders.get_mut(&owner))
                else {
                    return;
                };
                let target = ungrouped_expression(target);
                let Some((_, path, _)) = package.plain_field_path(unit, target) else {
                    holder.fields.blocked = true;
                    return;
                };
                holder.fields.at(path).blocked = true;
                holder.stores_loans |= unit
                    .inferred_value_type(target)
                    .is_some_and(|ty| may_contain_loan(package, &ty, true));
            });
            if !receiver && node.kind == SyntaxKind::MemberExpression {
                self.observe(node);
            }
        }
        for (index, child) in node.children.iter().enumerate() {
            let receiver = (node.kind == SyntaxKind::MemberExpression && index == 0)
                || (receiver && node.kind == SyntaxKind::GroupExpression)
                || (node.kind == SyntaxKind::UnaryExpression
                    && node.unary_operator_text(self.unit.source.text()) == Some("move"));
            self.visit(child, receiver);
        }
    }

    fn observe(&mut self, node: &SyntaxNode) {
        let [receiver, member] = node.children.as_slice() else {
            return;
        };
        let unit = self.unit;
        let receiver = ungrouped_expression(receiver);
        // A method or collection property is not itself a physical field.
        let (field, (owner, path, root)) =
            if let Some(access) = self.package.plain_field_path(unit, node) {
                (node, access)
            } else if let Some(access) = self.package.plain_field_path(unit, receiver) {
                (receiver, access)
            } else {
                return;
            };
        let Some(holder) = self.holders.get_mut(&owner) else {
            return;
        };
        holder.projected.insert(root);
        let independent = match unit.inferred_value_type(field) {
            Some(ValueType::Scalar(_)) => field.span == node.span,
            Some(
                ty @ (ValueType::List(_)
                | ValueType::Map(_, _)
                | ValueType::UnorderedMap(_, _)
                | ValueType::Set(_)
                | ValueType::UnorderedSet(_)),
            ) => {
                field.span != node.span
                    && node_text(&unit.source, member) == "length"
                    && !may_contain_loan(self.package, &ty, true)
            }
            _ => false,
        };
        let fields = holder.fields.at(path);
        if independent {
            fields.observations.push((node.span, field.span));
        } else {
            // An enclosing value or aliased leaf is not a split read. Leave
            // unrelated siblings eligible, but never borrow through this use.
            fields.blocked = true;
        }
    }
}

fn plan(package: &SemanticPackage, unit: &SemanticUnit) -> FieldObservations {
    let mut plan = FieldObservations::default();
    if unit.bundled || package.plain_field_roots(unit).is_empty() {
        return plan;
    }
    let candidates: BTreeSet<_> = unit
        .typed_bindings
        .iter()
        .filter(|binding| {
            package.plain_field_roots(unit).contains(&binding.span)
                && may_contain_loan(
                    package,
                    unit.flow_binding_types
                        .get(&binding.span)
                        .unwrap_or(&binding.value_type),
                    false,
                )
        })
        .map(|binding| binding.span)
        .collect();
    if candidates.is_empty() {
        return plan;
    }
    let mut inventory = Inventory {
        package,
        unit,
        candidates,
        holders: BTreeMap::new(),
    };
    inventory.visit(&unit.tree.root, false);
    for (owner, holder) in inventory.holders {
        if holder.stores_loans
            && binding_reads_confined(package, owner, |read| {
                holder.projected.contains(&read)
                    && unit.enclosing_function_spans.get(&read.start)
                        == unit.enclosing_function_spans.get(&owner.start)
            })
        {
            holder.fields.finish(owner, &mut Vec::new(), &mut plan);
        }
    }
    plan
}

pub(in crate::semantics) fn record(package: &mut SemanticPackage) {
    for index in 0..package.units.len() {
        package.units[index].field_observations = plan(package, &package.units[index]);
    }
}
