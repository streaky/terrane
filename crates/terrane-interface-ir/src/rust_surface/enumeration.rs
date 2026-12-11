use rustdoc_types::{GenericArg, GenericArgs, Id, Impl, Type as RustType};
use terrane_ir_interop::{
    fields::can_construct_record,
    public_bindings::is_documented_public,
    traits::{declared_impls_of, is_explicit_impl},
    variants::{self, Layout, Scalar, UnavailableField},
};

use crate::{
    Declaration, Enum, EnumVariant, EnumVariantShape, Field, FieldAccess, Function, Method, Param,
    Receiver,
};

use super::{
    AssociatedConstant, BTreeMap, BTreeSet, Converter, Crate, Gap, ImplOrigin, Item, ItemEnum,
    Kind, MethodScope, Owner, Projection, Type, declaration_name, gap, impl_parameters,
    insert_method, item_kind, member_item, member_path, project_methods,
    report_associated_constant, valid_member_name,
};

pub(super) fn project(
    doc: &Crate,
    converter: &Converter<'_>,
    item: &Item,
    native: &rustdoc_types::Enum,
    path: &str,
    gaps: &mut Vec<Gap>,
) -> Result<Enum, String> {
    let converter = converter.with_owner(item.id);
    let owner = Owner {
        generics: converter.generics(&native.generics)?,
        ..Owner::default()
    };
    let methods = inherent_methods(doc, &converter, item.id, native, &owner, path, gaps);
    // Capability flags apply to the whole enum, just like an inherent member.
    // Reuse the owner-domain check rather than promoting a conditional impl.
    let capability = |trait_, accepts: fn(&Impl) -> bool| {
        declared_impls_of(&native.impls, &doc.index, &doc.paths, trait_).any(|implementation| {
            is_explicit_impl(implementation)
                && implementation.blanket_impl.is_none()
                && accepts(implementation)
                && impl_parameters(&converter, item.id, &owner.generics, implementation).is_ok()
        })
    };
    let copyable = capability("core::marker::Copy", |_| true);
    let cloneable = copyable || capability("core::clone::Clone", |_| true);
    let comparable = capability("core::cmp::PartialEq", compares_with_self);
    let displayable = capability("core::fmt::Display", |_| true);
    let mut enumeration = Enum {
        generics: owner.generics,
        methods,
        open: !variants::exhaustive(native, &item.attrs, &doc.index),
        comparable,
        copyable,
        cloneable,
        displayable,
        ..Enum::default()
    };
    let mut data_carrying = false;
    for (variant, name, layout) in variants::documented_variants(native, &doc.index) {
        data_carrying |= !matches!(layout, Layout::Unit);
        let projected = if !can_construct_record(&variant.attrs) {
            Err("non-exhaustive Rust variant cannot be constructed outside its crate".into())
        } else if declaration_name(name) {
            project_shape(doc, &converter, layout)
        } else {
            Err("Rust variant name has no Terrane representation".into())
        };
        match projected {
            Ok(shape) => enumeration.variants.push(EnumVariant {
                name: name.to_owned(),
                docs: variant.docs.clone(),
                shape,
                payload_record: None,
            }),
            Err(reason) => {
                enumeration.open = true;
                gap(gaps, &member_path(path, name), reason);
            }
        }
    }
    enumeration.methods.retain(|name, method| {
        if method.function.receiver == Receiver::Static
            && enumeration
                .variants
                .iter()
                .any(|variant| &variant.name == name)
        {
            gap(
                gaps,
                &member_path(path, name),
                "Rust static method conflicts with an enum variant constructor",
            );
            return false;
        }
        true
    });
    if data_carrying {
        enumeration.methods.insert(
            "variant-name".into(),
            observer(Receiver::Shared, Type::Named("string".into())),
        );
    }
    enumeration.validate()?;
    Ok(enumeration)
}

fn compares_with_self(implementation: &Impl) -> bool {
    let Some(trait_) = &implementation.trait_ else {
        return false;
    };
    let rhs = match trait_.args.as_deref() {
        None => return true, // PartialEq's default RHS is Self.
        Some(GenericArgs::AngleBracketed { args, constraints }) if constraints.is_empty() => {
            match args.as_slice() {
                [] => return true,
                [GenericArg::Type(rhs)] => rhs,
                _ => return false,
            }
        }
        _ => return false,
    };
    match (&implementation.for_, rhs) {
        (_, RustType::Generic(rhs)) => rhs == "Self",
        (RustType::ResolvedPath(owner), RustType::ResolvedPath(rhs)) => {
            owner.id == rhs.id && owner.args == rhs.args
        }
        _ => false,
    }
}

fn inherent_methods<'a>(
    doc: &'a Crate,
    converter: &Converter<'a>,
    id: Id,
    native: &rustdoc_types::Enum,
    owner: &Owner,
    path: &str,
    gaps: &mut Vec<Gap>,
) -> BTreeMap<String, Method> {
    let mut methods = BTreeMap::new();
    let mut origins = Vec::new();
    for impl_id in &native.impls {
        let Some(Item {
            inner: ItemEnum::Impl(implementation),
            ..
        }) = doc.index.get(impl_id)
        else {
            gap(gaps, path, "enum impl is missing from the Rustdoc index");
            continue;
        };
        if implementation.is_synthetic
            || implementation.blanket_impl.is_some()
            || implementation.trait_.is_some()
        {
            continue;
        }
        let origin =
            impl_parameters(converter, id, &owner.generics, implementation).map(|renames| {
                let index = origins.len();
                origins.push(ImplOrigin {
                    generics: &implementation.generics,
                    renames,
                });
                index
            });
        for &member_id in &implementation.items {
            let Some(member) = member_item(doc, member_id, path, gaps)
                .filter(|member| is_documented_public(member))
            else {
                continue;
            };
            if let Some(constant) = AssociatedConstant::of(implementation, member) {
                report_associated_constant(doc, constant, path, gaps);
                continue;
            }
            let Some(name) = valid_member_name(member, path, gaps) else {
                continue;
            };
            if !matches!(member.inner, ItemEnum::Function(_)) {
                gap(
                    gaps,
                    &member_path(path, name),
                    format!("unsupported public associated Rust {}", item_kind(member)),
                );
                continue;
            }
            match &origin {
                Ok(origin) => {
                    insert_method(&mut methods, name, member, MethodScope::Inherent(*origin));
                }
                Err(reason) => gap(gaps, &member_path(path, name), reason.clone()),
            }
        }
    }
    project_methods(converter, methods, &origins, owner, path, gaps)
}

fn project_shape(
    doc: &Crate,
    converter: &Converter<'_>,
    layout: Layout<'_>,
) -> Result<EnumVariantShape, String> {
    match layout {
        Layout::Unit => Ok(EnumVariantShape::Unit),
        Layout::Single(slot) => {
            let native =
                variants::single_field(slot, &doc.index).map_err(UnavailableField::reason)?;
            let ty = converter.enum_payload_type(native)?;
            let nominal =
                matches!(&ty, Type::Named(name) | Type::Apply(name, _) if name.starts_with('/'));
            let conversions = if nominal {
                variants::boundary_conversions(native, &doc.index, &doc.paths)
            } else {
                variants::BoundaryConversions::default()
            };
            Ok(EnumVariantShape::Tuple {
                fields: vec![ty],
                construct_from: conversions.constructor().map(scalar_ty),
                extract_as: conversions
                    .extraction()
                    .map(|(scalar, _)| scalar_ty(scalar)),
            })
        }
        Layout::Positional(_) => Ok(EnumVariantShape::Tuple {
            fields: layout
                .fields()
                .enumerate()
                .map(|(position, slot)| {
                    let field = slot.resolve(&doc.index).map_err(UnavailableField::reason)?;
                    project_record_field(converter, field.ty, format_args!("item-n{position}"))
                })
                .collect::<Result<_, String>>()?,
            construct_from: None,
            extract_as: None,
        }),
        Layout::Named { stripped: true, .. } => {
            Err("payload enum variant has stripped named fields".into())
        }
        Layout::Named { .. } => {
            let mut names = BTreeSet::new();
            let fields = layout
                .fields()
                .map(|slot| {
                    let field = slot.resolve(&doc.index).map_err(UnavailableField::reason)?;
                    let native = field.name.expect("named field has a name");
                    let mut name = native.replace('_', "-");
                    if terrane_lexer::is_keyword(native) {
                        name.push_str("-value");
                    }
                    if !declaration_name(&name) || !names.insert(name.clone()) {
                        return Err(format!(
                            "Rust payload field `{native}` has an invalid or colliding Terrane name"
                        ));
                    }
                    let ty = project_record_field(converter, field.ty, native)?;
                    Ok(Param { name, ty })
                })
                .collect::<Result<_, String>>()?;
            Ok(EnumVariantShape::Named(fields))
        }
    }
}

fn project_record_field(
    converter: &Converter<'_>,
    native: &super::RustType,
    name: impl std::fmt::Display,
) -> Result<Type, String> {
    fn direct(ty: &Type) -> bool {
        matches!(ty, Type::Named(_))
            || matches!(ty, Type::Apply(owner, _) if owner.starts_with('/'))
    }
    let ty = converter.enum_payload_type(native)?;
    if !direct(&ty) && !matches!(&ty, Type::Optional(inner) if direct(inner)) {
        return Err(format!(
            "payload enum variant field `{name}` has no owned field conversion"
        ));
    }
    Ok(ty)
}

fn scalar_ty(scalar: Scalar) -> Type {
    Type::Named(
        match scalar {
            Scalar::String => "string",
            Scalar::Bytes => "bytes",
        }
        .into(),
    )
}

fn observer(receiver: Receiver, result: Type) -> Method {
    Method {
        docs: None,
        function: Function {
            receiver,
            generics: Vec::new(),
            params: Vec::new(),
            result: Some(result),
            throws: None,
            is_async: false,
            body: None,
        },
    }
}

pub(super) fn publish_payload_records(projection: &mut Projection) {
    for (namespace, module) in &mut projection.interface.namespaces {
        // Native names contain no dashes; only a previously projected
        // interface name can collide with a generated enum-payload name.
        let mut taken: BTreeSet<_> = module
            .declarations
            .keys()
            .filter(|name| name.contains('-'))
            .cloned()
            .collect();
        let mut records = Vec::new();
        for (name, declaration) in &mut module.declarations {
            let Kind::Enum(enumeration) = &mut declaration.kind else {
                continue;
            };
            let count = enumeration.variants.len();
            enumeration.variants.retain_mut(|variant| {
                let extraction = match &variant.shape {
                    EnumVariantShape::Unit => None,
                    EnumVariantShape::Tuple { fields, extract_as, .. } if fields.len() == 1 => {
                        let ty = extract_as.as_ref().unwrap_or(&fields[0]);
                        match ty {
                            Type::Optional(_) => None,
                            Type::Named(name) if name == "none" => None,
                            _ => Some(ty.clone()),
                        }
                    }
                    _ => {
                        let carrier = format!("{name}-{}", variant.name);
                        if !taken.insert(carrier.clone()) {
                            gap(
                                &mut projection.gaps,
                                &member_path(&format!("/{namespace}/{name}"), &variant.name),
                                format!("enum payload record `{carrier}` conflicts with another declaration"),
                            );
                            return false;
                        }
                        let record_fields = record_fields(&variant.shape);
                        let generics = payload_generics(&enumeration.generics, &record_fields);
                        let carrier_path = format!("/{namespace}/{carrier}");
                        let ty = if generics.is_empty() {
                            Type::Named(carrier_path)
                        } else {
                            Type::Apply(carrier_path, generics.iter().map(|parameter| Type::Named(parameter.name.clone())).collect())
                        };
                        records.push((carrier, Declaration {
                            docs: variant.docs.clone(),
                            kind: Kind::Class(Owner { generics, fields: record_fields, ..Owner::default() }),
                        }));
                        variant.payload_record = Some(ty.clone());
                        Some(ty)
                    }
                };
                if let Some(ty) = extraction {
                    let method_name = format!("into-{}", variant.name);
                    enumeration.methods.insert(method_name, observer(Receiver::Consuming, Type::Optional(Box::new(ty))));
                }
                true
            });
            enumeration.open |= enumeration.variants.len() != count;
        }
        module.declarations.extend(records);
    }
}

fn record_fields(shape: &EnumVariantShape) -> Vec<Field> {
    let field = |name, ty| Field {
        name,
        ty,
        access: FieldAccess::Instance,
        docs: None,
    };
    match shape {
        EnumVariantShape::Named(fields) => fields
            .iter()
            .map(|param| field(param.name.clone(), param.ty.clone()))
            .collect(),
        EnumVariantShape::Tuple { fields, .. } => fields
            .iter()
            .enumerate()
            .map(|(index, ty)| field(format!("item-n{index}"), ty.clone()))
            .collect(),
        EnumVariantShape::Unit => unreachable!("a unit literal has no payload record"),
    }
}

fn payload_generics(generics: &[crate::Generic], fields: &[Field]) -> Vec<crate::Generic> {
    let mut parameters: Vec<_> = generics
        .iter()
        .filter(|parameter| {
            fields
                .iter()
                .any(|field| uses_parameter(&field.ty, &parameter.name))
        })
        .map(|parameter| crate::Generic {
            name: parameter.name.clone(),
            bounds: Vec::new(),
        })
        .collect();
    // Generated native carrier binders are selected from the compiler's keyed
    // substitutions, not by the position of their binders on the enum itself.
    parameters.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    parameters
}

fn uses_parameter(ty: &Type, name: &str) -> bool {
    match ty {
        Type::Named(candidate) => candidate == name,
        Type::Apply(_, arguments) => arguments
            .iter()
            .any(|argument| uses_parameter(argument, name)),
        Type::Ref(inner)
        | Type::MutRef(inner)
        | Type::Optional(inner)
        | Type::List(inner)
        | Type::Associated(inner, _) => uses_parameter(inner, name),
        Type::Callable(callable) => {
            super::callable_types(callable).any(|ty| uses_parameter(ty, name))
        }
    }
}
