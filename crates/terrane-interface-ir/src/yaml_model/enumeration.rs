use crate::{Enum, EnumVariant, EnumVariantShape};

use super::{
    Fields, Method, Object, Param, Result, Value, decode_function, decode_generic, decode_map,
    decode_seq, decode_type, encode_function, encode_generic, encode_type, fields, insert_docs,
    nonempty_map, nonempty_seq, record, string,
};

pub(super) fn encode(enumeration: &Enum) -> Result<Fields> {
    enumeration.validate()?;
    Ok(fields([
        (
            "generics",
            nonempty_seq(&enumeration.generics, encode_generic)?,
        ),
        ("open", flag(enumeration.open)),
        ("comparable", flag(enumeration.comparable)),
        ("copyable", flag(enumeration.copyable)),
        ("cloneable", flag(enumeration.cloneable)),
        ("displayable", flag(enumeration.displayable)),
        (
            "variants",
            nonempty_seq(&enumeration.variants, encode_variant)?,
        ),
        (
            "methods",
            nonempty_map(&enumeration.methods, |method| {
                let mut fields = encode_function(&method.function)?;
                insert_docs(&mut fields, method.docs.as_deref());
                Ok(Value::Object(fields))
            })?,
        ),
    ]))
}

fn flag(value: bool) -> Option<Value> {
    value.then_some(Value::Bool(true))
}

fn encode_variant(variant: &EnumVariant) -> Result<Value> {
    let mut fields = match &variant.shape {
        EnumVariantShape::Unit => fields([("kind", Some("unit".into()))]),
        EnumVariantShape::Tuple {
            fields: types,
            construct_from,
            extract_as,
        } => fields([
            ("kind", Some("tuple".into())),
            ("fields", nonempty_seq(types, encode_type)?),
            (
                "construct-from",
                construct_from.as_ref().map(encode_type).transpose()?,
            ),
            (
                "extract-as",
                extract_as.as_ref().map(encode_type).transpose()?,
            ),
        ]),
        EnumVariantShape::Named(params) => fields([
            ("kind", Some("named".into())),
            (
                "fields",
                nonempty_seq(params, |param| {
                    Ok(record([
                        ("name", Some(param.name.as_str().into())),
                        ("type", Some(encode_type(&param.ty)?)),
                    ]))
                })?,
            ),
        ]),
    };
    fields.insert("name".into(), variant.name.as_str().into());
    if let Some(ty) = &variant.payload_record {
        fields.insert("payload-record".into(), encode_type(ty)?);
    }
    insert_docs(&mut fields, variant.docs.as_deref());
    Ok(Value::Object(fields))
}

pub(super) fn decode(fields: &mut Object) -> Result<Enum> {
    let enumeration = Enum {
        generics: fields.default("generics", |node| decode_seq(node, decode_generic))?,
        open: fields.default("open", boolean)?,
        comparable: fields.default("comparable", boolean)?,
        copyable: fields.default("copyable", boolean)?,
        cloneable: fields.default("cloneable", boolean)?,
        displayable: fields.default("displayable", boolean)?,
        variants: fields.default("variants", |node| decode_seq(node, decode_variant))?,
        methods: fields.default("methods", |node| {
            decode_map(node, |node| {
                let mut fields = Object::new(node)?;
                let docs = fields.optional("docs", string)?;
                let function = decode_function(&mut fields)?;
                fields.finish(Method { docs, function })
            })
        })?,
    };
    enumeration.validate()?;
    Ok(enumeration)
}

fn decode_variant(node: Value) -> Result<EnumVariant> {
    let mut fields = Object::new(node)?;
    let name = fields.required("name", string)?;
    let docs = fields.optional("docs", string)?;
    let payload_record = fields.optional("payload-record", decode_type)?;
    let shape = match fields.required("kind", string)?.as_str() {
        "unit" => EnumVariantShape::Unit,
        "tuple" => EnumVariantShape::Tuple {
            fields: fields.default("fields", |node| decode_seq(node, decode_type))?,
            construct_from: fields.optional("construct-from", decode_type)?,
            extract_as: fields.optional("extract-as", decode_type)?,
        },
        "named" => EnumVariantShape::Named(fields.default("fields", |node| {
            decode_seq(node, |node| {
                let mut fields = Object::new(node)?;
                let name = fields.required("name", string)?;
                let ty = fields.required("type", decode_type)?;
                fields.finish(Param { name, ty })
            })
        })?),
        shape => {
            return Err(format!(
                "unknown enum variant kind {shape:?}; expected unit, tuple, or named"
            ));
        }
    };
    fields.finish(EnumVariant {
        name,
        docs,
        shape,
        payload_record,
    })
}

fn boolean(node: Value) -> Result<bool> {
    match string(node)?.as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        value => Err(format!("expected true or false, got {value:?}")),
    }
}
