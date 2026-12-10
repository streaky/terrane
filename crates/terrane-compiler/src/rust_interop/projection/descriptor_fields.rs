//! Materialize shared native descriptor recipes as compiler backing types.
use super::{
    BTreeMap, HashMap, Id, Item, ItemSummary, ProjectedFieldConversion, ProjectedType, Type,
    canonicalize_rust_path, descriptor_owners, project_type, resolved_path_name,
};
use ProjectedFieldConversion as Conversion;
use terrane_ir_interop::fields::{
    DescriptorNode, DescriptorOwner, DescriptorProjection, FieldScalar, project_descriptor,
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
    type Owner = String;

    fn owner(&self, path: &rustdoc_types::Path) -> (DescriptorOwner, Self::Owner) {
        let resolved = resolved_path_name(path, self.paths);
        let canonical = canonicalize_rust_path(&resolved);
        let owner = if resolved == "std::ffi::os_str::OsStr" {
            DescriptorOwner::OsStr
        } else {
            DescriptorOwner::compiler(&canonical)
        };
        (owner, canonical)
    }

    fn project(
        &self,
        native: &'native Type,
        node: DescriptorNode<Self::Value, Self::Owner>,
    ) -> Result<Self::Value, String> {
        use ProjectedType as Backing;
        Ok(match node {
            DescriptorNode::Leaf(canonical) => {
                let scalar = match native {
                    Type::Primitive(name) => scalar_backing(name),
                    _ => None,
                };
                let projected = match scalar {
                    Some(projected) => projected,
                    None => project_type(native, self.index, self.paths, self.generics)?,
                };
                let conversion = match (native, canonical) {
                    (Type::ResolvedPath(path), Some(canonical))
                        if matches!(projected, Backing::Foreign { .. }) =>
                    {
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
