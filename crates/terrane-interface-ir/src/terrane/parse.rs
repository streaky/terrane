use std::collections::BTreeSet;

use crate::{
    Declaration, Enum, EnumVariant, EnumVariantShape, Function, Generic, Interface, Kind, Method,
    Namespace, Owner, Param, Receiver, Type,
};

use super::lex::{Kind as TokenKind, Lexer, Location, Token};
use super::{
    MAX_TYPE_DEPTH, absolute_name, declaration_name, function_name, identifier, namespace_path,
    type_name,
};

mod descriptor;

pub(super) fn parse(input: &str) -> Result<Interface, String> {
    let mut parser = Parser {
        lexer: Lexer::new(input),
        tokens: Vec::new(),
        pos: 0,
        wrapped: false,
    };
    parser.next_line()?;
    parser.interface()
}

struct Parser<'a> {
    lexer: Lexer<'a>,
    tokens: Vec<Token<'a>>,
    pos: usize,
    wrapped: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum FunctionScope {
    Free,
    Class,
    Interface,
}

struct ParsedType {
    node: Type,
    depth: usize,
}

impl ParsedType {
    fn nested(node: Type, inner_depth: usize, at: Location) -> Result<Self, String> {
        if inner_depth >= MAX_TYPE_DEPTH {
            return Err(at.error("type nesting exceeds the interface text limit"));
        }
        Ok(Self {
            node,
            depth: inner_depth + 1,
        })
    }

    fn wrap(self, at: Location, make: impl FnOnce(Box<Type>) -> Type) -> Result<Self, String> {
        Self::nested(make(Box::new(self.node)), self.depth, at)
    }
}

impl<'a> Parser<'a> {
    fn token(&self) -> &Token<'a> {
        &self.tokens[self.pos]
    }

    fn text(&self) -> Option<&'a str> {
        match self.token().kind {
            TokenKind::Text(text) => Some(text),
            _ => None,
        }
    }

    fn at(&self) -> Location {
        self.token().at
    }

    fn eof(&self) -> bool {
        matches!(self.token().kind, TokenKind::Eof)
    }

    fn newline(&self) -> bool {
        matches!(self.token().kind, TokenKind::Newline)
    }

    fn eat(&mut self, text: &str) -> bool {
        if self.text() == Some(text) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, text: &str) -> Result<(), String> {
        if self.eat(text) {
            Ok(())
        } else {
            Err(self.at().error(format_args!("expected `{text}`")))
        }
    }

    fn name(&mut self, valid: impl FnOnce(&str) -> bool, context: &str) -> Result<&'a str, String> {
        let word = self
            .text()
            .filter(|word| valid(word))
            .ok_or_else(|| self.at().error(format_args!("expected {context}")))?;
        self.pos += 1;
        Ok(word)
    }

    fn next_line(&mut self) -> Result<(), String> {
        self.pos = 0;
        self.lexer.read_line(&mut self.tokens)
    }

    fn skip_lines(&mut self) -> Result<(), String> {
        while self.newline() {
            self.next_line()?;
        }
        Ok(())
    }

    fn wrap(&mut self) -> Result<(), String> {
        if self.wrapped {
            self.skip_lines()?;
        }
        Ok(())
    }

    fn expect_end_line(&self, context: &str) -> Result<(), String> {
        if !self.newline() {
            return Err(self.at().error(format_args!(
                "unsupported or unexpected content after {context}"
            )));
        }
        Ok(())
    }

    fn end_line(&mut self, context: &str) -> Result<(), String> {
        self.expect_end_line(context)?;
        self.next_line()
    }

    fn docs(&mut self) -> Result<Option<String>, String> {
        if !matches!(self.token().kind, TokenKind::Doc(_)) {
            return Ok(None);
        }
        let Token { at, indent, .. } = *self.token();
        let TokenKind::Doc(text) =
            std::mem::replace(&mut self.tokens[self.pos].kind, TokenKind::Newline)
        else {
            unreachable!()
        };
        self.next_line()?; // A documentation token occupies the complete logical line.
        if self.newline() || self.eof() || self.token().indent != indent {
            return Err(at.error(
                "documentation must immediately precede a declaration at the same indentation",
            ));
        }
        if matches!(self.token().kind, TokenKind::Doc(_)) {
            return Err(self.at().error("duplicate documentation"));
        }
        Ok(Some(text))
    }

    fn interface(mut self) -> Result<Interface, String> {
        let mut ir = Interface::default();
        let mut namespace = None;
        self.skip_lines()?;
        while !self.eof() {
            let at = self.at();
            if !self.token().indent.is_empty() {
                return Err(
                    at.error("unexpected indentation outside a declaration or function body")
                );
            }
            let docs = self.docs()?;
            if self.eat("namespace") {
                if docs.is_some() {
                    return Err(at.error("documentation cannot attach to a namespace"));
                }
                let at = self.at();
                let path = self.path()?;
                if !namespace_path(&path) {
                    return Err(at.error("invalid namespace path"));
                }
                self.end_line("namespace")?;
                ir.namespaces.entry(path.clone()).or_default();
                namespace = Some(path);
            } else {
                let path = namespace.as_deref().ok_or_else(|| {
                    at.error("expected `namespace` before declarations or imports")
                })?;
                let scope = ir.namespaces.get_mut(path).unwrap();
                if self.eat("from") {
                    if docs.is_some() {
                        return Err(at.error("documentation cannot attach to an import"));
                    }
                    self.imports(path, scope)?;
                } else {
                    let at = self.at();
                    self.visibility()?;
                    let (name, kind) = if self.eat("class") {
                        let (name, owner) = self.owner(true)?;
                        (name, Kind::Class(owner))
                    } else if self.eat("interface") {
                        let (name, owner) = self.owner(false)?;
                        (name, Kind::Interface(owner))
                    } else if self.eat("enum") {
                        let (name, enumeration) = self.enumeration()?;
                        (name, Kind::Enum(enumeration))
                    } else {
                        let (name, function) = self.function(FunctionScope::Free)?;
                        (name, Kind::Function(function))
                    };
                    if scope
                        .declarations
                        .insert(name.to_owned(), Declaration { docs, kind })
                        .is_some()
                    {
                        return Err(at.error(format_args!("duplicate declaration `{name}`")));
                    }
                }
            }
            self.skip_lines()?;
        }
        Ok(ir)
    }

    fn path(&mut self) -> Result<String, String> {
        let mut path = self.name(identifier, "a path component")?.to_owned();
        while self.eat("/") {
            path.push('/');
            path.push_str(self.name(identifier, "a path component after `/`")?);
        }
        Ok(path)
    }

    fn imports(&mut self, path: &str, ns: &mut Namespace) -> Result<(), String> {
        let at = self.at();
        let absolute = self.eat("/");
        let mut base = if absolute { "" } else { path };
        if !absolute {
            while self.eat("..") {
                self.expect("/")?;
                base = if let Some((parent, _)) = base.rsplit_once('/') {
                    parent
                } else if !base.is_empty() {
                    ""
                } else {
                    return Err(at.error("relative import goes above the root namespace"));
                };
            }
        }
        let source = self.path()?;
        if !namespace_path(&source) {
            return Err(at.error("invalid imported namespace path"));
        }
        let source = if base.is_empty() {
            source
        } else {
            format!("{base}/{source}")
        };
        self.expect("import")?;
        let grouped = self.newline();
        let indent = if grouped {
            self.skip_lines()?;
            let indent = self.token().indent;
            if indent.is_empty() {
                return Err(self.at().error("expected an indented import list"));
            }
            indent
        } else {
            ""
        };
        loop {
            let at = self.at();
            if self.token().indent != indent {
                return Err(at.error("expected another import item at the same indentation"));
            }
            let name = self.name(identifier, "an imported name")?;
            let alias = if self.eat("as") {
                self.name(declaration_name, "an import alias")?
            } else {
                name
            };
            let target = format!("/{source}/{name}");
            if let Some(old) = ns.imports.get(alias) {
                if *old != target {
                    return Err(at.error(format_args!(
                        "import alias `{alias}` is already bound to `{old}`"
                    )));
                }
            } else {
                ns.imports.insert(alias.to_owned(), target);
            }
            if !self.eat(",") {
                return self.end_line("import list");
            }
            if grouped {
                self.skip_lines()?;
            }
        }
    }

    fn visibility(&mut self) -> Result<(), String> {
        if !self.eat("public") && matches!(self.text(), Some("private" | "protected" | "internal"))
        {
            return Err(self.at().error("only public declarations are supported"));
        }
        Ok(())
    }

    fn at_method(&self, pos: usize) -> bool {
        let mut words = self.tokens[pos..].iter().map(|token| &token.kind);
        let mut head = words.next();
        // Recognize unsafe method headers too, so we reject them as unsupported
        // instead of treating `unsafe` as a field with an ungrouped callable type.
        if matches!(head, Some(TokenKind::Text("unsafe"))) {
            head = words.next();
        }
        if matches!(
            head,
            Some(TokenKind::Text("static" | "mutable" | "consuming"))
        ) {
            head = words.next();
        }
        if matches!(head, Some(TokenKind::Text("async"))) {
            head = words.next();
        }
        matches!(head, Some(TokenKind::Text("function")))
    }

    fn enumeration(&mut self) -> Result<(&'a str, Enum), String> {
        let at = self.at();
        let name = self.name(declaration_name, "an enum name")?;
        let mut enumeration = Enum {
            generics: self.generics()?,
            open: self.eat("open"),
            comparable: self.eat("comparable"),
            copyable: self.eat("copy"),
            cloneable: self.eat("clone"),
            displayable: self.eat("display"),
            ..Enum::default()
        };
        self.end_line("enum header")?;
        self.skip_lines()?;
        let indent = self.token().indent;
        while !self.eof() && !self.token().indent.is_empty() {
            let at = self.at();
            if self.token().indent != indent {
                return Err(at.error("unexpected indentation: enum members must align"));
            }
            let docs = self.docs()?;
            if self.at_method(self.pos + usize::from(self.text() == Some("public"))) {
                self.visibility()?;
                let (name, function) = self.function(FunctionScope::Class)?;
                if enumeration
                    .methods
                    .insert(name.to_owned(), Method { docs, function })
                    .is_some()
                {
                    return Err(at.error(format_args!("duplicate enum method `{name}`")));
                }
            } else {
                let name = self
                    .name(declaration_name, "an enum variant name")?
                    .to_owned();
                let shape = if self.eat("(") {
                    let mut fields = Vec::new();
                    if !self.eat(")") {
                        loop {
                            fields.push(self.ty(0)?.node);
                            if !self.eat(",") {
                                break;
                            }
                        }
                        self.expect(")")?;
                    }
                    let construct_from = self
                        .eat("from")
                        .then(|| self.ty(0).map(|ty| ty.node))
                        .transpose()?;
                    let extract_as = self
                        .eat("into")
                        .then(|| self.ty(0).map(|ty| ty.node))
                        .transpose()?;
                    EnumVariantShape::Tuple {
                        fields,
                        construct_from,
                        extract_as,
                    }
                } else if self.eat(";") {
                    let mut fields = Vec::new();
                    if !self.newline() && self.text() != Some("as") {
                        loop {
                            let name = self
                                .name(declaration_name, "an enum payload field name")?
                                .to_owned();
                            let ty = self.ty(0)?.node;
                            fields.push(Param { name, ty });
                            if !self.eat(",") {
                                break;
                            }
                        }
                    }
                    EnumVariantShape::Named(fields)
                } else {
                    EnumVariantShape::Unit
                };
                let payload_record = self
                    .eat("as")
                    .then(|| self.ty(0).map(|ty| ty.node))
                    .transpose()?;
                self.end_line("enum variant")?;
                enumeration.variants.push(EnumVariant {
                    name,
                    docs,
                    shape,
                    payload_record,
                });
            }
            self.skip_lines()?;
        }
        enumeration.validate().map_err(|reason| at.error(reason))?;
        Ok((name, enumeration))
    }

    fn owner(&mut self, class: bool) -> Result<(&'a str, Owner), String> {
        let name = self.name(declaration_name, "a class or interface name")?;
        let mut owner = Owner {
            generics: self.generics()?,
            ..Owner::default()
        };
        if class && self.eat("implements") {
            loop {
                owner.implements.push(self.prefix_type(0)?.node);
                if !self.eat(",") {
                    break;
                }
            }
        }
        self.end_line("class or interface header")?;
        self.skip_lines()?;
        let indent = self.token().indent;
        let scope = if class {
            FunctionScope::Class
        } else {
            FunctionScope::Interface
        };
        while !self.eof() && !self.token().indent.is_empty() {
            let at = self.at();
            if self.token().indent != indent {
                return Err(at.error("unexpected indentation: members must align"));
            }
            let mut docs = self.docs()?;
            self.visibility()?;
            if self.text() == Some("associated")
                && (!class
                    || matches!(
                        self.tokens.get(self.pos + 1).map(|token| &token.kind),
                        Some(TokenKind::Text("type"))
                    ))
            {
                self.pos += 1;
                self.expect("type")?;
                let name = self.name(declaration_name, "an associated type name")?;
                if docs.is_some() {
                    return Err(at.error(
                        "associated type documentation is not supported by the interface IR",
                    ));
                }
                self.end_line("associated type slot (bindings and bounds are not supported)")?;
                if !owner.associated.insert(name.to_owned()) {
                    return Err(at.error(format_args!("duplicate associated type `{name}`")));
                }
            } else if class && self.descriptor_member(&mut owner, &mut docs)? {
                // The descriptor parser consumed the complete member.
            } else {
                let (name, function) = self.function(scope)?;
                if name == "construct" {
                    return Err(at.error("constructors are unqualified class members"));
                }
                if owner
                    .methods
                    .insert(name.to_owned(), Method { docs, function })
                    .is_some()
                {
                    return Err(at.error(format_args!("duplicate method `{name}`")));
                }
            }
            self.skip_lines()?;
        }
        Ok((name, owner))
    }

    fn generics(&mut self) -> Result<Vec<Generic>, String> {
        let mut generics = Vec::new();
        if self.eat("of") {
            self.expect("(")?;
            let mut names = BTreeSet::new();
            loop {
                let at = self.at();
                let name = self.name(declaration_name, "a generic parameter name")?;
                if !names.insert(name) {
                    return Err(at.error(format_args!("duplicate generic parameter `{name}`")));
                }
                let bounds = if self.eat("implements") {
                    vec![self.ty(0)?.node]
                } else {
                    Vec::new()
                };
                generics.push(Generic {
                    name: name.to_owned(),
                    bounds,
                });
                if !self.eat(",") {
                    break;
                }
            }
            self.expect(")")?;
        }
        Ok(generics)
    }

    fn function(&mut self, scope: FunctionScope) -> Result<(&'a str, Function), String> {
        let at = self.at();
        let indent = self.token().indent;
        let member = scope != FunctionScope::Free;
        let receiver = if self.eat("static") {
            Receiver::Static
        } else if self.eat("mutable") {
            Receiver::Mutable
        } else if self.eat("consuming") {
            Receiver::Consuming
        } else if member {
            Receiver::Shared
        } else {
            Receiver::Free
        };
        if !member && receiver != Receiver::Free {
            return Err(at.error("receiver qualifiers are only supported on methods"));
        }
        let is_async = self.eat("async");
        if !self.eat("function") {
            return Err(self
                .at()
                .error("expected a public function, class, interface, or selective import"));
        }
        let name = self.name(function_name, "a function name")?;
        let generics = self.generics()?;
        let result = if matches!(self.text(), Some(";" | "throws")) || self.newline() {
            None
        } else {
            Some(self.ty(0)?.node)
        };
        let throws = if self.eat("throws") {
            Some(self.ty(0)?.node)
        } else {
            None
        };
        self.expect(";")?;
        let params = self.params()?;
        self.expect_end_line("function signature")?;
        let body = self.lexer.body(indent, scope != FunctionScope::Interface)?;
        self.next_line()?;
        Ok((
            name,
            Function {
                receiver,
                generics,
                params,
                result,
                throws,
                is_async,
                body,
            },
        ))
    }

    fn params(&mut self) -> Result<Vec<Param>, String> {
        let mut params = Vec::new();
        let mut names = BTreeSet::new();
        self.wrapped = self.eat("(");
        self.wrap()?;
        if !(self.newline() || self.wrapped && self.text() == Some(")")) {
            loop {
                let at = self.at();
                if matches!(self.token().kind, TokenKind::Doc(_)) {
                    return Err(
                        at.error("parameter documentation is not supported by the interface IR")
                    );
                }
                let name = self.name(declaration_name, "a parameter name")?;
                if !names.insert(name) {
                    return Err(at.error(format_args!("duplicate parameter `{name}`")));
                }
                let ty = self.ty(0)?.node;
                if matches!(self.text(), Some("=" | "...")) {
                    return Err(self
                        .at()
                        .error("parameter defaults and variadics are not supported"));
                }
                params.push(Param {
                    name: name.to_owned(),
                    ty,
                });
                if !self.eat(",") {
                    break;
                }
                self.wrap()?;
            }
        }
        if self.wrapped {
            self.expect(")")?;
            self.wrapped = false;
        }
        Ok(params)
    }

    fn ty(&mut self, depth: usize) -> Result<ParsedType, String> {
        let left = self.prefix_type(depth)?;
        self.wrap()?;
        if !self.eat("|") {
            return Ok(left);
        }
        let at = self.at();
        let right = self.prefix_type(depth)?;
        self.wrap()?;
        if self.text() == Some("|") {
            return Err(self
                .at()
                .error("only a two-member optional union is supported"));
        }
        let is_none = |ty: &ParsedType| matches!(&ty.node, Type::Named(name) if name == "none");
        match (is_none(&left), is_none(&right)) {
            (true, false) => right.wrap(at, Type::Optional),
            (false, true) => left.wrap(at, Type::Optional),
            _ => Err(at.error("only optional unions of a type and `none` are supported")),
        }
    }

    fn callable_type(&mut self, depth: usize) -> Result<ParsedType, String> {
        let at = self.at();
        let mode = if self.eat("mutable") {
            crate::CallableMode::Mutable
        } else if self.eat("consuming") {
            crate::CallableMode::Once
        } else {
            crate::CallableMode::Shared
        };
        let is_async = self.eat("async");
        self.expect("function")?;
        let mut parameters = Vec::new();
        let mut max_depth = 0;
        if self.eat("from") {
            loop {
                let param = self.ty(depth + 1)?;
                max_depth = max_depth.max(param.depth);
                parameters.push(param.node);
                if !self.eat(",") {
                    break;
                }
            }
        }
        self.expect("to")?;
        let result = self.ty(depth + 1)?;
        max_depth = max_depth.max(result.depth);
        let result =
            (!matches!(&result.node, Type::Named(name) if name == "none")).then_some(result.node);
        let throws = if self.eat("throws") {
            let error = self.ty(depth + 1)?;
            max_depth = max_depth.max(error.depth);
            Some(error.node)
        } else {
            None
        };
        ParsedType::nested(
            Type::Callable(Box::new(crate::CallableType {
                parameters,
                result,
                throws,
                mode,
                is_async,
            })),
            max_depth,
            at,
        )
    }

    fn prefix_type(&mut self, depth: usize) -> Result<ParsedType, String> {
        self.wrap()?;
        let at = self.at();
        // Grouping also recurses but does not add depth to the IR. Keep a
        // separate stack limit for source with arbitrarily redundant grouping.
        if depth >= MAX_TYPE_DEPTH * 2 + 2 {
            return Err(at.error("type grouping exceeds the interface text limit"));
        }
        if self.eat("ref") {
            return self.prefix_type(depth + 1)?.wrap(at, Type::Ref);
        }
        if matches!(self.text(), Some("function" | "consuming" | "async"))
            || self.text() == Some("mutable")
                && matches!(
                    self.tokens[self.pos + 1].kind,
                    TokenKind::Text("async" | "function")
                )
        {
            return self.callable_type(depth);
        }
        if self.eat("mutable") {
            self.expect("ref")?;
            return self.prefix_type(depth + 1)?.wrap(at, Type::MutRef);
        }
        if self.text() == Some("shared")
            && matches!(self.tokens[self.pos + 1].kind, TokenKind::Text("ref"))
        {
            return Err(at.error("`shared ref` is distinct from `ref` and is not supported"));
        }
        let mut ty = if self.eat("(") {
            let ty = self.ty(depth + 1)?;
            self.expect(")")?;
            ty
        } else {
            let name = if self.eat("/") {
                let path = format!("/{}", self.path()?);
                if absolute_name(&path).is_none() {
                    return Err(at.error("expected an absolute `/namespace/Name` type path"));
                }
                path
            } else {
                self.name(type_name, "a supported type expression")?
                    .to_owned()
            };
            self.wrap()?;
            if self.eat("of") {
                self.application(name, depth + 1)?
            } else {
                ParsedType {
                    node: Type::Named(name),
                    depth: 0,
                }
            }
        };
        self.wrap()?;
        while self.eat(".") {
            let at = self.at();
            let name = self.name(declaration_name, "an associated type name after `.`")?;
            ty = ty.wrap(at, |inner| Type::Associated(inner, name.to_owned()))?;
            self.wrap()?;
        }
        Ok(ty)
    }

    fn application(&mut self, name: String, depth: usize) -> Result<ParsedType, String> {
        self.wrap()?;
        let grouped = self.eat("(");
        // The source grammar also permits these legacy ungrouped binary constructors.
        let ungrouped_arity = if matches!(name.as_str(), "map" | "unordered-map" | "entry") {
            2
        } else {
            1
        };
        let at = self.at();
        let first = self.ty(depth)?;
        let mut max_depth = first.depth;
        let mut args = vec![first.node];
        while (grouped || args.len() < ungrouped_arity) && self.eat(",") {
            let arg = self.ty(depth)?;
            max_depth = max_depth.max(arg.depth);
            args.push(arg.node);
        }
        if grouped {
            self.expect(")")?;
        }
        if name == "list" {
            if args.len() != 1 {
                return Err(at.error("`list` requires exactly one element type"));
            }
            return ParsedType::nested(Type::List(Box::new(args.pop().unwrap())), max_depth, at);
        }
        ParsedType::nested(Type::Apply(name, args), max_depth, at)
    }
}
