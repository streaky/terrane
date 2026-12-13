use super::{
    Object, Result, Value, at, decode_seq, decode_type, encode_type, nonempty_seq, record, string,
    validate_body,
};
use crate::{Constructor, Field, FieldAccess, Param};

pub(super) fn encode_field(field: &Field) -> Result<Value> {
    let access = match field.access {
        FieldAccess::Instance => "instance",
        FieldAccess::Static => "static",
        FieldAccess::Constant => "constant",
    };
    Ok(record([
        ("name", Some(field.name.as_str().into())),
        ("type", Some(encode_type(&field.ty)?)),
        ("access", Some(access.into())),
        ("docs", field.docs.as_deref().map(Value::from)),
    ]))
}

pub(super) fn decode_field(node: Value) -> Result<Field> {
    let mut fields = Object::new(node)?;
    let field = Field {
        name: fields.required("name", string)?,
        ty: fields.required("type", decode_type)?,
        access: fields.required("access", |node| match string(node)?.as_str() {
            "instance" => Ok(FieldAccess::Instance),
            "static" => Ok(FieldAccess::Static),
            "constant" => Ok(FieldAccess::Constant),
            other => Err(format!("unknown field access {other:?}")),
        })?,
        docs: fields.optional("docs", string)?,
    };
    fields.finish(field)
}

pub(super) fn encode_constructor(constructor: &Constructor) -> Result<Value> {
    Ok(record([
        ("docs", constructor.docs.as_deref().map(Value::from)),
        (
            "params",
            nonempty_seq(&constructor.params, |param| {
                Ok(record([
                    ("name", Some(param.name.as_str().into())),
                    ("type", Some(encode_type(&param.ty)?)),
                ]))
            })?,
        ),
        (
            "throws",
            constructor.throws.as_ref().map(encode_type).transpose()?,
        ),
        (
            "body",
            constructor
                .body
                .as_deref()
                .map(|body| at("body", validate_body(body)).map(|()| body.into()))
                .transpose()?,
        ),
    ]))
}

pub(super) fn decode_constructor(node: Value) -> Result<Constructor> {
    let mut fields = Object::new(node)?;
    let constructor = Constructor {
        docs: fields.optional("docs", string)?,
        params: fields.default("params", |node| {
            decode_seq(node, |node| {
                let mut fields = Object::new(node)?;
                let name = fields.required("name", string)?;
                let ty = fields.required("type", decode_type)?;
                fields.finish(Param { name, ty })
            })
        })?,
        throws: fields.optional("throws", decode_type)?,
        body: fields.optional("body", |node| {
            let mut body = string(node)?;
            if body.ends_with('\n') {
                body.pop();
            }
            validate_body(&body)?;
            Ok(body)
        })?,
    };
    fields.finish(constructor)
}
