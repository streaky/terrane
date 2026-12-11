//! Materialize shared native descriptor recipes as compiler backing types.
use super::{
    BTreeMap, HashMap, Id, Item, ItemSummary, ProjectedFieldConversion, ProjectedType, Type,
    canonicalize_rust_path, descriptor_owners, project_type, resolved_path_name,
};
use ProjectedFieldConversion as Conversion;
use terrane_ir_interop::{
    collections::{Collection, Order},
    fields::{
        DescriptorNode, DescriptorOwner, DescriptorProjection, FieldScalar, is_os_str_owner,
        project_descriptor,
    },
};

pub(super) fn project_field(
    ty: &Type,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<(ProjectedType, ProjectedFieldConversion), String> {
    project_descriptor(
        ty,
        &CompilerDescriptor {
            index,
            paths,
            generics,
        },
    )
}

struct CompilerDescriptor<'a> {
    index: &'a HashMap<Id, Item>,
    paths: &'a HashMap<Id, ItemSummary>,
    generics: &'a BTreeMap<String, ProjectedType>,
}

impl<'native> DescriptorProjection<'native> for CompilerDescriptor<'_> {
    type Value = (ProjectedType, Conversion);

    fn owner(&self, path: &rustdoc_types::Path) -> DescriptorOwner {
        let summary = self.paths.get(&path.id);
        if summary.is_some_and(is_os_str_owner) {
            return DescriptorOwner::OsStr;
        }
        if let Some(leaf) = summary.and_then(|summary| summary.path.last()) {
            return legacy_descriptor_carrier(leaf);
        }
        // The legacy written-path fallback also normalizes `crate::`.
        let resolved = resolved_path_name(path, self.paths);
        legacy_descriptor_carrier(resolved.rsplit("::").next().unwrap_or(&resolved))
    }

    fn project(
        &self,
        native: &'native Type,
        node: DescriptorNode<Self::Value>,
    ) -> Result<Self::Value, String> {
        use ProjectedType as Backing;
        Ok(match node {
            DescriptorNode::Leaf => {
                let scalar = match native {
                    Type::Primitive(name) => scalar_backing(name),
                    _ => None,
                };
                let projected = match scalar {
                    Some(projected) => projected,
                    None => project_type(native, self.index, self.paths, self.generics)?,
                };
                let conversion = match native {
                    Type::ResolvedPath(path) if matches!(projected, Backing::Foreign { .. }) => {
                        let canonical =
                            canonicalize_rust_path(&resolved_path_name(path, self.paths));
                        descriptor_owners::owned_field_conversion(
                            &canonical, path.id, self.index, self.paths,
                        )
                    }
                    _ => Conversion::Identity,
                };
                (projected, conversion)
            }
            DescriptorNode::StringBorrow => (Backing::String, Conversion::StringBorrow),
            DescriptorNode::OsStrBorrow => (Backing::String, Conversion::OsStrBorrow),
            DescriptorNode::SliceBorrow((item, _)) => (sequence(item), Conversion::SliceBorrow),
            DescriptorNode::Tuple(items) => {
                let (items, recipes) = items.into_iter().unzip();
                (Backing::Tuple(items), Conversion::Tuple(recipes))
            }
            DescriptorNode::Optional((item, recipe)) => (
                Backing::Optional(Box::new(item)),
                Conversion::Optional(Box::new(recipe)),
            ),
            DescriptorNode::Sequence((item, recipe)) => {
                (sequence(item), Conversion::Sequence(Box::new(recipe)))
            }
            DescriptorNode::Mapping {
                key: (key, key_recipe),
                value: (value, value_recipe),
                order,
            } => {
                let ordered = order.is_ordered();
                let container = if ordered { "BTreeMap" } else { "HashMap" };
                (
                    Backing::Mapping {
                        rust_path: format!(
                            "std::collections::{container}<{}, {}>",
                            key.rust_type(),
                            value.rust_type()
                        ),
                        key: Box::new(key),
                        value: Box::new(value),
                        ordered,
                    },
                    Conversion::Mapping {
                        key: Box::new(key_recipe),
                        value: Box::new(value_recipe),
                    },
                )
            }
        })
    }

    fn backing_equal(&self, left: &Self::Value, right: &Self::Value) -> bool {
        left.0 == right.0
    }

    fn is_optional_or_unit(&self, value: &Self::Value) -> bool {
        matches!(value.0, ProjectedType::Optional(_) | ProjectedType::None)
    }
}

// Only compiler descriptor reconstruction historically treated any defining
// path with one of these four final segments as a carrier. Do not apply that
// compatibility rule to another producer or another projection boundary.
fn legacy_descriptor_carrier(leaf: &str) -> DescriptorOwner {
    match leaf {
        "Option" => DescriptorOwner::Optional,
        "Vec" => DescriptorOwner::Collection(Collection::Vec),
        "HashMap" => DescriptorOwner::Collection(Collection::Map(Order::Unordered)),
        "BTreeMap" => DescriptorOwner::Collection(Collection::Map(Order::Ordered)),
        _ => DescriptorOwner::Native,
    }
}

fn sequence(item: ProjectedType) -> ProjectedType {
    ProjectedType::Sequence {
        rust_path: format!("Vec<{}>", item.rust_type()),
        item: Box::new(item),
    }
}

fn scalar_backing(name: &str) -> Option<ProjectedType> {
    Some(match FieldScalar::classify(name)? {
        FieldScalar::Integer(_) => ProjectedType::RustInt(name.to_owned()),
        FieldScalar::Signed64 => ProjectedType::Int,
        FieldScalar::UnicodeScalar => ProjectedType::Char,
        FieldScalar::Float32 => ProjectedType::Float32,
        FieldScalar::Float64 => ProjectedType::Float,
    })
}

#[cfg(test)]
mod tests {
    use rustdoc_types::{GenericArg, GenericArgs, ItemKind, Path};

    use super::*;

    fn summary(kind: ItemKind, path: &str) -> ItemSummary {
        ItemSummary {
            crate_id: 1,
            kind,
            path: path.split("::").map(str::to_owned).collect(),
        }
    }

    fn nominal(id: Id, path: &str, args: Vec<GenericArg>) -> Type {
        Type::ResolvedPath(Path {
            id,
            path: path.to_owned(),
            args: (!args.is_empty()).then(|| {
                Box::new(GenericArgs::AngleBracketed {
                    args,
                    constraints: Vec::new(),
                })
            }),
        })
    }

    #[test]
    fn os_str_defining_owner() {
        let paths = HashMap::from([
            (Id(0), summary(ItemKind::Struct, "std::ffi::os_str::OsStr")),
            (Id(1), summary(ItemKind::Struct, "std::ffi::OsStr")),
            (
                Id(2),
                summary(ItemKind::Struct, "alloc::ffi::os_str::OsStr"),
            ),
            (Id(3), summary(ItemKind::Struct, "alloc::ffi::OsStr")),
            (
                Id(4),
                summary(ItemKind::Struct, "facade::ffi::os_str::OsStr"),
            ),
            (Id(5), summary(ItemKind::TypeAlias, "std::ffi::OsStr")),
        ]);
        let loan = |id, written| Type::BorrowedRef {
            lifetime: Some("'a".to_owned()),
            is_mutable: false,
            type_: Box::new(nominal(Id(id), written, Vec::new())),
        };
        let index = HashMap::new();
        let generics = BTreeMap::new();
        for id in 0..=1 {
            let ty = loan(id, "renamed::NativeName");
            assert!(matches!(
                project_field(&ty, &index, &paths, &generics),
                Ok((ProjectedType::String, Conversion::OsStrBorrow))
            ));
        }
        for id in 2..=6 {
            let ty = loan(id, "std::ffi::OsStr");
            assert_eq!(
                project_field(&ty, &index, &paths, &generics).unwrap_err(),
                "borrowed field has no stable owned backing conversion",
                "unexpected admission for {id}",
            );
        }
    }

    #[test]
    fn legacy_carriers() {
        let names = ["Option", "Vec", "HashMap", "BTreeMap", "BTreeSet"];
        let paths = names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let id = Id(u32::try_from(i).unwrap());
                (id, summary(ItemKind::Struct, &format!("lookalike::{name}")))
            })
            .collect();
        let index = HashMap::new();
        let generics = BTreeMap::new();
        let project = |id, written, count| {
            let args = (0..count)
                .map(|_| GenericArg::Type(Type::Primitive("i64".to_owned())))
                .collect();
            let ty = nominal(Id(id), written, args);
            project_field(&ty, &index, &paths, &generics).unwrap()
        };
        assert!(matches!(
            project(0, "imported::Alias", 1),
            (ProjectedType::Optional(_), Conversion::Optional(_))
        ));
        assert!(matches!(
            project(1, "imported::Alias", 1),
            (ProjectedType::Sequence { .. }, Conversion::Sequence(_))
        ));
        for (id, ordered) in [(2, false), (3, true)] {
            assert!(matches!(
                project(id, "imported::Alias", 2),
                (ProjectedType::Mapping { ordered: actual, .. }, Conversion::Mapping { .. })
                    if actual == ordered
            ));
        }
        for (id, written) in [(4, "imported::Alias"), (5, "mycrate::Vec")] {
            assert!(matches!(
                project(id, written, 1),
                (
                    ProjectedType::Foreign { .. },
                    Conversion::OwnedNative { .. }
                )
            ));
        }
    }
}
