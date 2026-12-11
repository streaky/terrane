use crate::{CallableMode, CallableType};
use crate::{
    Declaration, Function, Gap, Generic, Interface, Kind, Method, Namespace, Owner, Param,
    Projection, Receiver, Type, validate_body, yaml_emit, yaml_parse::MAX_DEPTH,
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

mod descriptor;
mod enumeration;

const FORMAT: &str = "terrane-interface/2";
type Fields = Map<String, Value>;
type Result<T, E = String> = std::result::Result<T, E>;

pub(crate) fn encode(ir: &Interface) -> Result<Value> {
    Ok(artifact_record(encode_map(
        &ir.namespaces,
        encode_namespace,
    )?))
}

fn artifact_record(namespaces: Value) -> Value {
    record([
        ("format", Some(FORMAT.into())),
        ("namespaces", Some(namespaces)),
    ])
}

fn encode_namespace(namespace: &Namespace) -> Result<Value> {
    Ok(namespace_record(
        nonempty_map(&namespace.imports, |path| Ok(path.as_str().into()))?,
        nonempty_map(&namespace.declarations, encode_declaration)?,
    ))
}

fn namespace_record(imports: Option<Value>, declarations: Option<Value>) -> Value {
    record([("imports", imports), ("declarations", declarations)])
}

pub(crate) fn remove_over_depth_declarations(projection: &mut Projection) {
    for (namespace, module) in &mut projection.interface.namespaces {
        module.declarations.retain(|name, declaration| {
            if !may_exceed_depth(&declaration.kind) {
                return true;
            }
            let check = encode_declaration(declaration).and_then(|encoded| {
                let module = namespace_record(None, Some(record([(name, Some(encoded))])));
                yaml_emit::validate_depth(&artifact_record(record([(namespace, Some(module))])))
            });
            if let Err(reason) = check {
                projection.gaps.push(Gap {
                    path: format!("/{namespace}/{name}"),
                    reason,
                });
                return false;
            }
            true
        });
    }
}

// Shallow declarations need no temporary encoding. In the largest envelope
// (a method's generic bounds), ten containers precede the type. Each type node
// adds at most three (a callable record containing its parameter list).
// Near the limit, check the encoded artifact to account for
// the exact envelope and container count.
fn may_exceed_depth(kind: &Kind) -> bool {
    fn deep(ty: &Type) -> bool {
        const MIN_TYPE_LEVELS: usize = (MAX_DEPTH - 10) / 3;
        reaches_type_depth(ty, MIN_TYPE_LEVELS)
    }
    let deep_generics = |generics: &[Generic]| generics.iter().flat_map(|g| &g.bounds).any(deep);
    let deep_function = |function: &Function| {
        deep_generics(&function.generics)
            || function.params.iter().any(|param| deep(&param.ty))
            || function.result.iter().chain(&function.throws).any(deep)
    };
    match kind {
        Kind::Function(function) => deep_function(function),
        Kind::Macro(_) => false,
        Kind::Class(owner) | Kind::Interface(owner) => {
            owner.implements.iter().any(deep)
                || deep_generics(&owner.generics)
                || owner.fields.iter().any(|field| deep(&field.ty))
                || owner.constructor.as_ref().is_some_and(|constructor| {
                    constructor.params.iter().any(|param| deep(&param.ty))
                        || constructor.throws.iter().any(deep)
                })
                || owner
                    .methods
                    .values()
                    .any(|method| deep_function(&method.function))
        }
        Kind::Enum(enumeration) => {
            deep_generics(&enumeration.generics)
                || enumeration
                    .methods
                    .values()
                    .any(|method| deep_function(&method.function))
                || enumeration.variants.iter().any(|variant| {
                    variant
                        .shape
                        .types()
                        .chain(&variant.payload_record)
                        .any(deep)
                })
        }
    }
}

fn reaches_type_depth(ty: &Type, remaining: usize) -> bool {
    if remaining == 0 {
        return true;
    }
    match ty {
        Type::Named(_) => false,
        Type::Callable(call) => call
            .parameters
            .iter()
            .chain(&call.result)
            .chain(&call.throws)
            .any(|ty| reaches_type_depth(ty, remaining - 1)),
        Type::Ref(inner)
        | Type::MutRef(inner)
        | Type::Optional(inner)
        | Type::List(inner)
        | Type::Associated(inner, _) => reaches_type_depth(inner, remaining - 1),
        Type::Apply(_, args) => args
            .iter()
            .any(|arg| reaches_type_depth(arg, remaining - 1)),
    }
}

fn encode_declaration(declaration: &Declaration) -> Result<Value> {
    let (kind, mut fields) = match &declaration.kind {
        Kind::Class(owner) => ("class", encode_owner(owner, false)?),
        Kind::Interface(owner) => ("interface", encode_owner(owner, true)?),
        Kind::Function(function) => ("function", encode_function(function)?),
        Kind::Macro(signature) => (
            "macro",
            fields([(
                "signature",
                Some(serde_json::to_value(signature).map_err(|e| e.to_string())?),
            )]),
        ),
        Kind::Enum(enumeration) => ("enum", enumeration::encode(enumeration)?),
    };
    fields.insert("kind".into(), kind.into());
    insert_docs(&mut fields, declaration.docs.as_deref());
    Ok(Value::Object(fields))
}

fn encode_owner(owner: &Owner, is_interface: bool) -> Result<Fields> {
    crate::descriptor::validate(owner, is_interface)?;
    Ok(fields([
        ("implements", nonempty_seq(&owner.implements, encode_type)?),
        ("generics", nonempty_seq(&owner.generics, encode_generic)?),
        (
            "fields",
            nonempty_seq(&owner.fields, descriptor::encode_field)?,
        ),
        (
            "constructor",
            owner
                .constructor
                .as_ref()
                .map(descriptor::encode_constructor)
                .transpose()?,
        ),
        (
            "associated",
            nonempty_seq(&owner.associated, |name| Ok(name.as_str().into()))?,
        ),
        (
            "methods",
            nonempty_map(&owner.methods, |method| {
                validate_method_body(&method.function, is_interface)?;
                let mut fields = encode_function(&method.function)?;
                insert_docs(&mut fields, method.docs.as_deref());
                Ok(Value::Object(fields))
            })?,
        ),
    ]))
}

fn validate_method_body(function: &Function, is_interface: bool) -> Result<()> {
    if is_interface && function.body.is_some() {
        return Err("body: interface methods do not support source bodies".into());
    }
    Ok(())
}

fn encode_function(function: &Function) -> Result<Fields> {
    let receiver = match function.receiver {
        Receiver::Free => "free",
        Receiver::Static => "static",
        Receiver::Shared => "shared",
        Receiver::Mutable => "mutable",
        Receiver::Consuming => "consuming",
    };
    Ok(fields([
        ("receiver", Some(receiver.into())),
        (
            "generics",
            nonempty_seq(&function.generics, encode_generic)?,
        ),
        (
            "params",
            nonempty_seq(&function.params, |param| {
                Ok(record([
                    ("name", Some(param.name.as_str().into())),
                    ("type", Some(encode_type(&param.ty)?)),
                ]))
            })?,
        ),
        (
            "returns",
            function.result.as_ref().map(encode_type).transpose()?,
        ),
        (
            "throws",
            function.throws.as_ref().map(encode_type).transpose()?,
        ),
        ("async", function.is_async.then_some(Value::Bool(true))),
        (
            "body",
            function
                .body
                .as_deref()
                .map(|body| at("body", validate_body(body)).map(|()| body.into()))
                .transpose()?,
        ),
    ]))
}

fn encode_generic(generic: &Generic) -> Result<Value> {
    Ok(record([
        ("name", Some(generic.name.as_str().into())),
        ("bounds", nonempty_seq(&generic.bounds, encode_type)?),
    ]))
}

fn encode_type(ty: &Type) -> Result<Value> {
    let (key, value) = match ty {
        Type::Named(name) => return Ok(name.as_str().into()),
        Type::Callable(call) => (
            "callable",
            record([
                (
                    "mode",
                    match call.mode {
                        CallableMode::Shared => None,
                        CallableMode::Mutable => Some("mutable".into()),
                        CallableMode::Once => Some("consuming".into()),
                    },
                ),
                ("async", call.is_async.then(|| "true".into())),
                ("parameters", nonempty_seq(&call.parameters, encode_type)?),
                (
                    "returns",
                    call.result.as_ref().map(encode_type).transpose()?,
                ),
                ("throws", call.throws.as_ref().map(encode_type).transpose()?),
            ]),
        ),
        Type::Ref(inner) => ("ref", encode_type(inner)?),
        Type::MutRef(inner) => ("mutable-ref", encode_type(inner)?),
        Type::Optional(inner) => ("optional", encode_type(inner)?),
        Type::List(inner) => ("list", encode_type(inner)?),
        Type::Associated(base, slot) => (
            "associated",
            Value::Array(vec![encode_type(base)?, slot.as_str().into()]),
        ),
        Type::Apply(name, args) => {
            if args.is_empty() {
                return Err(format!(
                    "type application `{name}` requires at least one argument"
                ));
            }
            let mut items = Vec::with_capacity(args.len() + 1);
            items.push(name.as_str().into());
            for arg in args {
                items.push(encode_type(arg)?);
            }
            ("apply", Value::Array(items))
        }
    };
    Ok(record([(key, Some(value))]))
}

fn insert_docs(fields: &mut Fields, docs: Option<&str>) {
    if let Some(docs) = docs {
        fields.insert("docs".into(), docs.into());
    }
}

fn fields<const N: usize>(pairs: [(&str, Option<Value>); N]) -> Fields {
    pairs
        .into_iter()
        .filter_map(|(key, value)| value.map(|value| (key.into(), value)))
        .collect()
}

fn record<const N: usize>(pairs: [(&str, Option<Value>); N]) -> Value {
    Value::Object(fields(pairs))
}

fn encode_map<T>(
    items: &BTreeMap<String, T>,
    encode: impl Fn(&T) -> Result<Value>,
) -> Result<Value> {
    items
        .iter()
        .map(|(key, value)| Ok((key.clone(), at(key, encode(value))?)))
        .collect::<Result<Fields>>()
        .map(Value::Object)
}

fn nonempty_map<T>(
    items: &BTreeMap<String, T>,
    encode: impl Fn(&T) -> Result<Value>,
) -> Result<Option<Value>> {
    (!items.is_empty())
        .then(|| encode_map(items, encode))
        .transpose()
}

fn nonempty_seq<'a, T: 'a, I>(
    items: I,
    encode: impl Fn(&T) -> Result<Value>,
) -> Result<Option<Value>>
where
    I: IntoIterator<Item = &'a T>,
    I::IntoIter: ExactSizeIterator,
{
    let items = items.into_iter();
    (items.len() != 0)
        .then(|| {
            items
                .map(encode)
                .collect::<Result<Vec<_>>>()
                .map(Value::Array)
        })
        .transpose()
}

pub(crate) fn decode(node: Value) -> Result<Interface> {
    let mut fields = Object::new(node)?;
    let format = fields.required("format", string)?;
    if format != FORMAT {
        return Err(format!(
            "unsupported interface format {format:?}; expected {FORMAT:?}"
        ));
    }
    let namespaces = fields.required("namespaces", |node| decode_map(node, decode_namespace))?;
    fields.finish(Interface { namespaces })
}

fn decode_namespace(node: Value) -> Result<Namespace> {
    let mut fields = Object::new(node)?;
    let imports = fields.default("imports", |node| decode_map(node, string))?;
    let declarations =
        fields.default("declarations", |node| decode_map(node, decode_declaration))?;
    fields.finish(Namespace {
        imports,
        declarations,
    })
}

fn decode_declaration(node: Value) -> Result<Declaration> {
    let mut fields = Object::new(node)?;
    let kind = fields.required("kind", string)?;
    let docs = fields.optional("docs", string)?;
    let kind = match kind.as_str() {
        "class" => Kind::Class(decode_owner(&mut fields, false)?),
        "interface" => Kind::Interface(decode_owner(&mut fields, true)?),
        "function" => Kind::Function(decode_function(&mut fields)?),
        "macro" => Kind::Macro(fields.required("signature", |node| {
            serde_json::from_value(node).map_err(|e| e.to_string())
        })?),
        "enum" => Kind::Enum(enumeration::decode(&mut fields)?),
        _ => {
            return Err(format!(
                "unknown declaration kind {kind:?}; expected class, interface, function, enum, or macro"
            ));
        }
    };
    fields.finish(Declaration { docs, kind })
}

fn decode_owner(fields: &mut Object, is_interface: bool) -> Result<Owner> {
    let owner = Owner {
        implements: fields.default("implements", |node| decode_seq(node, decode_type))?,
        generics: fields.default("generics", |node| decode_seq(node, decode_generic))?,
        associated: fields.default("associated", decode_associated)?,
        fields: fields.default("fields", |node| decode_seq(node, descriptor::decode_field))?,
        constructor: fields.optional("constructor", descriptor::decode_constructor)?,
        methods: fields.default("methods", |node| {
            decode_map(node, |node| {
                let mut fields = Object::new(node)?;
                let docs = fields.optional("docs", string)?;
                let function = decode_function(&mut fields)?;
                validate_method_body(&function, is_interface)?;
                fields.finish(Method { docs, function })
            })
        })?,
    };
    crate::descriptor::validate(&owner, is_interface)?;
    Ok(owner)
}

fn decode_associated(node: Value) -> Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for (i, node) in sequence(node)?.into_iter().enumerate() {
        let name = at(i, string(node))?;
        if !names.insert(name) {
            return Err(format!("{i}: duplicate associated slot"));
        }
    }
    Ok(names)
}

fn decode_bool(node: Value) -> Result<bool> {
    match string(node)?.as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        value => Err(format!("expected true or false, got {value:?}")),
    }
}

fn decode_function(fields: &mut Object) -> Result<Function> {
    Ok(Function {
        receiver: fields.required("receiver", |node| match string(node)?.as_str() {
            "free" => Ok(Receiver::Free),
            "static" => Ok(Receiver::Static),
            "shared" => Ok(Receiver::Shared),
            "mutable" => Ok(Receiver::Mutable),
            "consuming" => Ok(Receiver::Consuming),
            value => Err(format!(
                "unknown receiver {value:?}; expected free, static, shared, mutable, or consuming"
            )),
        })?,
        generics: fields.default("generics", |node| decode_seq(node, decode_generic))?,
        params: fields.default("params", |node| {
            decode_seq(node, |node| {
                let mut fields = Object::new(node)?;
                let name = fields.required("name", string)?;
                let ty = fields.required("type", decode_type)?;
                fields.finish(Param { name, ty })
            })
        })?,
        result: fields.optional("returns", decode_type)?,
        throws: fields.optional("throws", decode_type)?,
        is_async: fields.default("async", decode_bool)?,
        body: fields.optional("body", |node| {
            let mut body = string(node)?;
            if body.ends_with('\n') {
                body.pop();
            }
            validate_body(&body)?;
            Ok(body)
        })?,
    })
}

fn decode_generic(node: Value) -> Result<Generic> {
    let mut fields = Object::new(node)?;
    let name = fields.required("name", string)?;
    let bounds = fields.default("bounds", |node| decode_seq(node, decode_type))?;
    fields.finish(Generic { name, bounds })
}

fn decode_type(node: Value) -> Result<Type> {
    let fields = match node {
        Value::String(name) => return Ok(Type::Named(name)),
        Value::Object(fields) if fields.len() == 1 => fields,
        _ => {
            return Err(
                "expected a type name or a mapping with exactly one type constructor".into(),
            );
        }
    };
    let (tag, value) = fields.into_iter().next().unwrap();
    let inner = |value| at(&tag, decode_type(value)).map(Box::new);
    match tag.as_str() {
        "callable" => {
            let mut fields = Object::new(value)?;
            let call = CallableType {
                mode: fields.default("mode", |node| match string(node)?.as_str() {
                    "shared" => Ok(CallableMode::Shared),
                    "mutable" => Ok(CallableMode::Mutable),
                    "consuming" => Ok(CallableMode::Once),
                    value => Err(format!("unknown callable mode {value:?}")),
                })?,
                is_async: fields.default("async", decode_bool)?,
                parameters: fields.default("parameters", |node| decode_seq(node, decode_type))?,
                result: fields.optional("returns", decode_type)?,
                throws: fields.optional("throws", decode_type)?,
            };
            fields.finish(Type::Callable(Box::new(call)))
        }
        "ref" => Ok(Type::Ref(inner(value)?)),
        "mutable-ref" => Ok(Type::MutRef(inner(value)?)),
        "optional" => Ok(Type::Optional(inner(value)?)),
        "list" => Ok(Type::List(inner(value)?)),
        "associated" => {
            let items = at(&tag, sequence(value))?;
            let [base, slot] = items
                .try_into()
                .map_err(|_| "associated: expected [type, slot name]")?;
            Ok(Type::Associated(
                Box::new(at("associated[0]", decode_type(base))?),
                at("associated[1]", string(slot))?,
            ))
        }
        "apply" => {
            let mut items = at(&tag, sequence(value))?.into_iter();
            if items.len() < 2 {
                return Err(
                    "apply: expected a constructor name and at least one type argument".into(),
                );
            }
            let name = at("apply[0]", string(items.next().unwrap()))?;
            let args = items
                .enumerate()
                .map(|(i, node)| {
                    decode_type(node).map_err(|err| format!("apply[{}]: {err}", i + 1))
                })
                .collect::<Result<_>>()?;
            Ok(Type::Apply(name, args))
        }
        _ => Err(format!("unknown type constructor {tag:?}")),
    }
}

struct Object(Fields);

impl Object {
    fn new(node: Value) -> Result<Self> {
        mapping(node).map(Self)
    }

    fn required<T>(&mut self, key: &str, decode: impl FnOnce(Value) -> Result<T>) -> Result<T> {
        self.optional(key, decode)?
            .ok_or_else(|| format!("missing field {key:?}"))
    }

    fn optional<T>(
        &mut self,
        key: &str,
        decode: impl FnOnce(Value) -> Result<T>,
    ) -> Result<Option<T>> {
        self.0
            .remove(key)
            .map(|node| at(key, decode(node)))
            .transpose()
    }

    fn default<T: Default>(
        &mut self,
        key: &str,
        decode: impl FnOnce(Value) -> Result<T>,
    ) -> Result<T> {
        Ok(self.optional(key, decode)?.unwrap_or_default())
    }

    fn finish<T>(self, value: T) -> Result<T> {
        match self.0.keys().next() {
            Some(key) => Err(format!("unknown field {key:?}")),
            None => Ok(value),
        }
    }
}

fn at<T>(key: impl std::fmt::Display, value: Result<T>) -> Result<T> {
    value.map_err(|err| format!("{key}: {err}"))
}

fn mapping(node: Value) -> Result<Fields> {
    match node {
        Value::Object(fields) => Ok(fields),
        _ => Err("expected a mapping".into()),
    }
}

fn sequence(node: Value) -> Result<Vec<Value>> {
    match node {
        Value::Array(items) => Ok(items),
        _ => Err("expected a sequence".into()),
    }
}

fn string(node: Value) -> Result<String> {
    match node {
        Value::String(value) => Ok(value),
        _ => Err("expected a scalar string".into()),
    }
}

fn decode_map<T>(node: Value, decode: impl Fn(Value) -> Result<T>) -> Result<BTreeMap<String, T>> {
    mapping(node)?
        .into_iter()
        .map(|(key, node)| {
            let value = at(&key, decode(node))?;
            Ok((key, value))
        })
        .collect()
}

fn decode_seq<T>(node: Value, decode: impl Fn(Value) -> Result<T>) -> Result<Vec<T>> {
    sequence(node)?
        .into_iter()
        .enumerate()
        .map(|(i, node)| at(i, decode(node)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{read_artifact, write_artifact, yaml_parse};

    #[test]
    fn bodies_affect_equality_but_not_contracts() {
        let source = r"
format: terrane-interface/2
namespaces:
  example:
    declarations:
      pick:
        kind: function
        receiver: free
        body: return 1
      Owner:
        kind: class
        methods:
          pick:
            receiver: shared
            body: return 1
";
        let mut left = read_artifact(source).unwrap();
        let mut right = read_artifact(&source.replace("return 1", "return 2")).unwrap();
        assert_ne!(left, right);
        left.strip_bodies();
        right.strip_bodies();
        assert_eq!(left, right);
    }

    #[test]
    fn bodies_normalize_one_final_lf_and_keep_interior_lines() {
        let source = r"
format: terrane-interface/2
namespaces:
  example:
    declarations:
      run:
        kind: function
        receiver: free
        body: |
          if ready:
              run()

          return
";
        let ir = read_artifact(source).unwrap();
        let Kind::Function(function) = &ir.namespaces["example"].declarations["run"].kind else {
            panic!("expected a function");
        };
        assert_eq!(
            function.body.as_deref(),
            Some("if ready:\n    run()\n\nreturn")
        );
        assert_eq!(read_artifact(&write_artifact(&ir).unwrap()).unwrap(), ir);
    }

    #[test]
    fn both_artifact_boundaries_reject_interface_method_bodies() {
        let source = r"
format: terrane-interface/2
namespaces:
  example:
    declarations:
      Contract:
        kind: interface
        methods:
          run:
            receiver: shared
";
        let bad = format!("{source}            body: return\n");
        let expected = "interface methods do not support source bodies";
        let error = read_artifact(&bad).unwrap_err();
        assert!(error.contains(expected), "{error}");

        let mut ir = read_artifact(source).unwrap();
        let declaration = ir
            .namespaces
            .get_mut("example")
            .unwrap()
            .declarations
            .get_mut("Contract")
            .unwrap();
        let Kind::Interface(owner) = &mut declaration.kind else {
            panic!("expected an interface");
        };
        owner.methods.get_mut("run").unwrap().function.body = Some("return".into());
        let error = write_artifact(&ir).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }

    #[test]
    fn malformed_yaml_bodies_are_rejected() {
        for (body, expected) in [
            ("\"\"", "empty or whitespace-only"),
            ("\" \\n\\t\"", "empty or whitespace-only"),
            ("\"return\\r\\nmore\"", "use LF"),
            ("\"return\\n\\n\"", "must not end with LF"),
            ("|+\n  return\n", "must not end with LF"),
            ("\"\\treturn\"", "must be unindented"),
            ("[return]", "expected a scalar string"),
        ] {
            let value = yaml_parse::parse(&format!("receiver: free\nbody: {body}\n")).unwrap();
            let error = decode_function(&mut Object::new(value).unwrap()).unwrap_err();
            assert!(
                error.starts_with("body:") && error.contains(expected),
                "{error}"
            );
        }
    }
}
