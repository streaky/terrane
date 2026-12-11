use crate::syntax::{SyntaxKind, SyntaxNode, SyntaxTree, is_reserved_declaration_name};
use crate::{Diagnostic, SourceFile, Span};
use terrane_lexer::tokens::{Attachment, LexedSource, Token, TokenKind};

#[path = "parser/documentation.rs"]
mod documentation;
use documentation::DeclarationPrefix;

#[path = "parser/control_flow.rs"]
mod control_flow;

#[path = "parser/modifiers.rs"]
mod modifiers;

#[path = "parser/structured_assignment.rs"]
mod structured_assignment;

#[path = "parser/call_layout.rs"]
mod call_layout;
#[path = "parser/interpolated_string.rs"]
mod interpolated_string;

/// The recovered syntax tree and any source-oriented syntax diagnostics.
#[derive(Clone, Debug)]
pub struct ParseOutput {
    pub tree: SyntaxTree,
    pub diagnostics: Vec<Diagnostic>,
}

/// Parses lexer output into a lossless, formatter-ready syntax tree.
///
/// Parsing always returns the recovered tree and token stream. Callers that
/// require valid syntax must gate later phases on an empty diagnostic list.
#[must_use]
pub fn parse(source: &SourceFile, lexed: LexedSource) -> ParseOutput {
    parse_with_generated_projection(source, lexed, false)
}

pub(crate) fn parse_with_generated_projection(
    source: &SourceFile,
    lexed: LexedSource,
    generated_projection: bool,
) -> ParseOutput {
    let mut parser = Parser {
        source,
        tokens: &lexed.tokens,
        position: 0,
        block_depth: 0,
        class_body_depth: usize::MAX,
        associated_body_depth: usize::MAX,
        semicolon_boundary: false,
        layout_header: false,
        layout_argument: None,
        argument_grouping: 0,
        generated_projection,
        diagnostics: Vec::new(),
    };
    let root = parser.parse_compilation_unit();
    let diagnostics = std::mem::take(&mut parser.diagnostics);
    ParseOutput {
        tree: SyntaxTree { lexed, root },
        diagnostics,
    }
}

struct Parser<'source> {
    source: &'source SourceFile,
    tokens: &'source [Token],
    position: usize,
    block_depth: usize,
    class_body_depth: usize,
    associated_body_depth: usize,
    semicolon_boundary: bool,
    layout_header: bool,
    layout_argument: Option<call_layout::ArgumentLayout>,
    argument_grouping: usize,
    generated_projection: bool,
    diagnostics: Vec<Diagnostic>,
}

impl Parser<'_> {
    fn parse_compilation_unit(&mut self) -> SyntaxNode {
        let start = self.position;
        let mut children = Vec::new();
        self.skip_newlines();
        while !self.at(TokenKind::Eof) {
            if self.at(TokenKind::Dedent) {
                self.error_here("S1001", "unexpected dedent");
                self.bump();
            } else if self.at(TokenKind::Indent) {
                self.error_here("S1001", "unexpected indentation outside a block");
                self.bump();
                self.recover_nested_block();
            } else if let Some(statement) = self.parse_statement() {
                Self::append_statement(&mut children, statement);
                self.finish_statement();
            }
            self.skip_newlines();
        }
        self.node(SyntaxKind::CompilationUnit, start, self.position, children)
    }
    fn parse_statement(&mut self) -> Option<SyntaxNode> {
        let start = self.position;
        let (annotations, documentation) =
            self.parse_declaration_prefix(DeclarationPrefix::Statement);
        if annotations.is_empty()
            && self.position > start
            && (self.at_line_end() || self.at(TokenKind::Indent))
        {
            self.reject_detached_documentation(documentation);
            return None;
        }
        let previous_header = self.layout_header;
        let previous_argument = self.layout_argument.take();
        let previous_grouping = std::mem::replace(&mut self.argument_grouping, 0);
        self.layout_header = matches!(
            self.text(),
            "if" | "while" | "for" | "switch" | "match" | "select"
        );
        let mut declaration = self.parse_unannotated_statement();
        if !(annotations.is_empty()
            || matches!(
                declaration.kind,
                SyntaxKind::ClassDeclaration | SyntaxKind::FunctionDeclaration
            )
            || declaration.kind == SyntaxKind::Binding && self.block_depth == self.class_body_depth)
        {
            self.error_at(
                declaration.token_range.start,
                "S1100",
                "annotations attach only to classes, callables, parameters, and fields",
            );
        }
        declaration.annotation_applications = annotations;
        if matches!(
            declaration.kind,
            SyntaxKind::ClassDeclaration
                | SyntaxKind::FunctionDeclaration
                | SyntaxKind::Binding
                | SyntaxKind::AssociatedTypeDeclaration
                | SyntaxKind::InterfaceDeclaration
                | SyntaxKind::TraitDeclaration
                | SyntaxKind::EnumDeclaration
        ) {
            self.set_documentation(&mut declaration, documentation);
        } else {
            self.reject_statement_documentation(documentation);
        }
        self.layout_header = previous_header;
        self.layout_argument = previous_argument;
        self.argument_grouping = previous_grouping;
        Some(declaration)
    }

    fn parse_annotation(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        self.expect(TokenKind::OpenBracket, "S1100", "expected `[` after `@`");
        if self.at_text("doc") {
            self.error_here_with_help(
                "S1124",
                "`doc` is raw declaration documentation, not an annotation",
                "Start a line with `@[doc;` immediately before the declaration.",
            );
        }
        let name = self.parse_import_name("S1100", "expected an annotation name");
        self.expect(
            TokenKind::Semicolon,
            "S1100",
            "annotation applications require `;`, including without arguments",
        );
        let list_start = self.position;
        let mut arguments = Vec::new();
        let mut named = false;
        while !self.at(TokenKind::CloseBracket) && !self.at_line_end() {
            let argument_start = self.position;
            let mut parts = Vec::new();
            if self.at(TokenKind::Identifier) && self.peek_kind(1) == Some(TokenKind::Assign) {
                named = true;
                parts.push(self.leaf(SyntaxKind::Name));
                self.bump();
            } else if named {
                self.error_here(
                    "S1100",
                    "positional annotation arguments must precede named arguments",
                );
            }
            parts.push(self.parse_expression(0, false));
            arguments.push(self.node(SyntaxKind::Argument, argument_start, self.position, parts));
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        let arguments = self.node(
            SyntaxKind::ArgumentList,
            list_start,
            self.position,
            arguments,
        );
        self.expect(
            TokenKind::CloseBracket,
            "S1100",
            "expected `]` after annotation arguments",
        );
        self.node(
            SyntaxKind::AnnotationApplication,
            start,
            self.position,
            vec![name, arguments],
        )
    }

    fn parse_unannotated_statement(&mut self) -> SyntaxNode {
        match self.text() {
            "associated"
                if self.peek_text(1) == Some("type")
                    && self.peek_kind(2) == Some(TokenKind::Identifier)
                    && self.associated_body_depth > 0
                    && self.block_depth == self.associated_body_depth =>
            {
                self.parse_associated_type()
            }
            "with" => self.parse_with(),
            "namespace" => self.parse_namespace(),
            "class" => self.parse_object_declaration(SyntaxKind::ClassDeclaration),
            "interface" => self.parse_object_declaration(SyntaxKind::InterfaceDeclaration),
            "enum" => self.parse_enum_declaration(),
            "public" | "private" | "protected" if self.peek_text(1) == Some("class") => {
                self.parse_object_declaration(SyntaxKind::ClassDeclaration)
            }
            "owning" | "unsafe" | "public" | "private" | "protected"
                if self.looks_like_interface_declaration() =>
            {
                self.parse_object_declaration(SyntaxKind::InterfaceDeclaration)
            }
            "public" | "private" | "protected" if self.peek_text(1) == Some("trait") => {
                self.parse_object_declaration(SyntaxKind::TraitDeclaration)
            }
            "trait" => self.parse_object_declaration(SyntaxKind::TraitDeclaration),
            "global" | "constant" | "pure" | "io" | "blocks" | "mutating" | "mutates"
            | "awaits" | "foreign"
                if self.peek_text(1) == Some("function") =>
            {
                self.parse_invalid_function_qualifier()
            }
            "global"
                if self.peek_kind(1) == Some(TokenKind::Identifier)
                    && matches!(
                        self.peek_kind(2),
                        Some(TokenKind::Increment | TokenKind::Decrement)
                    ) =>
            {
                self.parse_global_postfix()
            }
            _ if self.looks_like_function_declaration() => self.parse_function(),
            "if" => self.parse_if(),
            "while" => self.parse_while(),
            "for" => self.parse_for(),
            "select" => self.parse_select(),
            "switch" => self.parse_switch(),
            "match" => self.parse_match(),
            "return" => self.parse_simple_value_statement(SyntaxKind::ReturnStatement),
            "throw" => self.parse_simple_value_statement(SyntaxKind::ThrowStatement),
            "try" => self.parse_try(),
            "break" => self.parse_bare_statement(SyntaxKind::BreakStatement),
            "continue" => self.parse_bare_statement(SyntaxKind::ContinueStatement),
            "await" | "unsafe" if self.peek_text(1) != Some("rust") => {
                self.parse_expression_statement()
            }
            "from" => self.parse_import_declaration(),
            "import"
                if self.peek_kind(1) == Some(TokenKind::Assign)
                    || (self.peek_kind(1) == Some(TokenKind::Identifier)
                        && self.peek_kind(2) == Some(TokenKind::Assign)) =>
            {
                self.parse_binding()
            }
            "import" if self.peek_text(1) == Some("with") => self.parse_import_selection(),
            "import" => self.parse_namespace_import(),
            "linear"
                if matches!(
                    self.peek_text(1),
                    Some("class" | "interface" | "trait" | "function")
                ) =>
            {
                self.parse_unsupported()
            }
            "rust" => self.parse_rust_block(false),
            "unsafe" if self.peek_text(1) == Some("rust") => self.parse_rust_block(true),
            "yield" | "label" | "goto" | "when" | "use" | "catch" | "finally" | "case" => {
                self.parse_unsupported()
            }
            _ if self.looks_like_binding() => self.parse_binding(),
            _ => self.parse_expression_statement(),
        }
    }
    fn parse_associated_type(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        self.bump();
        let mut children = vec![self.leaf(SyntaxKind::Name)];
        if self.eat(TokenKind::Assign) {
            children.push(self.parse_type_expression());
        }
        self.node(
            SyntaxKind::AssociatedTypeDeclaration,
            start,
            self.position,
            children,
        )
    }

    fn parse_global_postfix(&mut self) -> SyntaxNode {
        let start = self.position;
        let qualifier = self.leaf(SyntaxKind::DeclarationQualifier);
        let value = self.leaf(SyntaxKind::Name);
        self.bump();
        self.node(
            SyntaxKind::PostfixExpression,
            start,
            self.position,
            vec![value, qualifier],
        )
    }

    fn parse_invalid_function_qualifier(&mut self) -> SyntaxNode {
        let start = self.position;
        self.error_here(
            "S1029",
            format!("`{}` cannot modify a function declaration", self.text()),
        );
        self.bump();
        let function = self.parse_function();
        self.node(SyntaxKind::Error, start, self.position, vec![function])
    }

    fn parse_namespace(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        let mut children = Vec::new();
        if self.at(TokenKind::Identifier) {
            children.push(self.leaf(SyntaxKind::Name));
            while self.eat_text("/") {
                if self.at(TokenKind::Identifier) {
                    children.push(self.leaf(SyntaxKind::Name));
                } else {
                    self.error_here("S1002", "expected a namespace component after `/`");
                    break;
                }
            }
        } else {
            self.error_here("S1002", "namespace declaration requires an unanchored path");
        }
        if !self.at_line_end() {
            self.error_here("S1002", "namespace components must be separated by `/`");
            self.recover_line();
        }
        self.node(
            SyntaxKind::NamespaceDeclaration,
            start,
            self.position,
            children,
        )
    }

    fn looks_like_interface_declaration(&self) -> bool {
        let mut offset = 0;
        while matches!(
            self.peek_text(offset),
            Some("owning" | "unsafe" | "public" | "private" | "protected")
        ) {
            offset += 1;
        }
        self.peek_text(offset) == Some("interface")
            && self.peek_kind(offset + 1) == Some(TokenKind::Identifier)
    }

    fn parse_object_declaration(&mut self, kind: SyntaxKind) -> SyntaxNode {
        let start = self.position;
        let mut children = Vec::new();
        loop {
            if matches!(self.text(), "unsafe" | "owning") {
                if children.iter().any(|child: &SyntaxNode| {
                    child.kind == SyntaxKind::DeclarationQualifier
                        && &self.source.text()[child.span.start..child.span.end] == self.text()
                }) {
                    self.error_here("S1042", "duplicate interface qualifier");
                }
                children.push(self.leaf(SyntaxKind::DeclarationQualifier));
            } else if matches!(self.text(), "public" | "private" | "protected") {
                self.parse_visibility(&mut children);
            } else {
                break;
            }
        }
        self.bump();
        if self.at(TokenKind::Identifier) {
            self.reject_keyword_declaration_name();
            children.push(self.leaf(SyntaxKind::Name));
        } else {
            self.error_here("S1034", "object declaration requires a name");
        }
        if self.at_text("of") {
            children.push(self.parse_type_parameter_list());
        }
        while !self.at_line_end() {
            let clause_start = self.position;
            let clause_kind = match self.text() {
                "extends" => SyntaxKind::ExtendsClause,
                "implements" => SyntaxKind::ImplementsClause,
                "uses" => SyntaxKind::UsesClause,
                _ => {
                    self.error_here(
                        "S1035",
                        "expected `extends`, `implements`, or `uses` in object declaration",
                    );
                    self.recover_line();
                    break;
                }
            };
            self.bump();
            let mut names = Vec::new();
            if matches!(
                clause_kind,
                SyntaxKind::ImplementsClause | SyntaxKind::ExtendsClause
            ) && self.at_text("unsafe")
            {
                names.push(self.leaf(SyntaxKind::DeclarationQualifier));
            }
            loop {
                if self.at(TokenKind::Identifier)
                    || clause_kind == SyntaxKind::ImplementsClause && self.at(TokenKind::OpenParen)
                {
                    names.push(if clause_kind == SyntaxKind::ImplementsClause {
                        self.parse_prefix_type()
                    } else {
                        self.leaf(SyntaxKind::Name)
                    });
                } else {
                    self.error_here("S1041", "object clause requires a declared object name");
                    self.recover_line();
                    break;
                }
                if !self.eat(TokenKind::Comma) {
                    break;
                }
            }
            if clause_kind == SyntaxKind::ExtendsClause && names.len() > 1 {
                self.error_here("S1036", "an `extends` clause supports only one base name");
            }
            children.push(self.node(clause_kind, clause_start, self.position, names));
        }
        let previous_class_body_depth = self.class_body_depth;
        if kind == SyntaxKind::ClassDeclaration {
            self.class_body_depth = self.block_depth + 1;
        }
        let previous_associated_body_depth = self.associated_body_depth;
        if matches!(
            kind,
            SyntaxKind::ClassDeclaration | SyntaxKind::InterfaceDeclaration
        ) {
            self.associated_body_depth = self.block_depth + 1;
        }
        children.push(self.parse_object_body());
        self.class_body_depth = previous_class_body_depth;
        self.associated_body_depth = previous_associated_body_depth;
        self.node(kind, start, self.position, children)
    }

    fn parse_object_body(&mut self) -> SyntaxNode {
        let body = self.parse_block();
        for member in &body.children {
            if !matches!(
                member.kind,
                SyntaxKind::Binding
                    | SyntaxKind::FunctionDeclaration
                    | SyntaxKind::AssociatedTypeDeclaration
                    | SyntaxKind::ClassDeclaration
                    | SyntaxKind::InterfaceDeclaration
                    | SyntaxKind::TraitDeclaration
                    | SyntaxKind::EnumDeclaration
                    | SyntaxKind::Error
                    | SyntaxKind::Unsupported
            ) {
                self.error_at(
                    member.token_range.start,
                    "S1043",
                    "object bodies require member declarations, not executable statements",
                );
            }
        }
        body
    }

    fn parse_type_parameter_list(&mut self) -> SyntaxNode {
        let start = self.position;
        self.expect_text("of", "S1090", "expected `of` before type parameters");
        self.expect(
            TokenKind::OpenParen,
            "S1090",
            "expected `(` after type-parameter `of`",
        );
        let mut parameters = Vec::new();
        loop {
            let parameter_start = self.position;
            if !self.at(TokenKind::Identifier) {
                self.error_here("S1090", "expected a type-parameter name");
                break;
            }
            let mut parts = vec![self.leaf(SyntaxKind::Name)];
            if self.eat_text("implements") {
                parts.push(self.parse_type_expression());
            }
            parameters.push(self.node(
                SyntaxKind::TypeParameter,
                parameter_start,
                self.position,
                parts,
            ));
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        self.expect(
            TokenKind::CloseParen,
            "S1090",
            "expected `)` after type parameters",
        );
        self.node(
            SyntaxKind::TypeParameterList,
            start,
            self.position,
            parameters,
        )
    }

    fn parse_enum_declaration(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        let mut children = Vec::new();
        if self.at(TokenKind::Identifier) {
            self.reject_keyword_declaration_name();
            children.push(self.leaf(SyntaxKind::Name));
        } else {
            self.error_here("S1034", "enum declaration requires a name");
        }
        if self.at_text("of") {
            children.push(self.parse_type_parameter_list());
        }
        let block_start = self.position;
        self.expect(
            TokenKind::Newline,
            "S1023",
            "expected newline before enum variants",
        );
        self.skip_newlines();
        let mut variants = Vec::new();
        if self.eat(TokenKind::Indent) {
            self.block_depth += 1;
            self.skip_newlines();
            while !self.at(TokenKind::Dedent) && !self.at(TokenKind::Eof) {
                let (_, documentation) = self.parse_declaration_prefix(DeclarationPrefix::Variant);
                if self.at(TokenKind::Identifier) {
                    let mut variant = self.parse_enum_variant();
                    self.set_documentation(&mut variant, documentation);
                    variants.push(variant);
                } else {
                    self.reject_detached_documentation(documentation);
                    if self.at(TokenKind::Dedent) || self.at(TokenKind::Eof) {
                        break;
                    }
                    self.error_here("S1090", "expected an enum variant");
                    self.recover_line();
                }
                self.finish_statement();
                self.skip_newlines();
            }
            self.block_depth -= 1;
            self.expect(TokenKind::Dedent, "S1024", "expected end of enum variants");
        }
        children.push(self.node(SyntaxKind::Block, block_start, self.position, variants));
        self.node(SyntaxKind::EnumDeclaration, start, self.position, children)
    }

    fn parse_enum_variant(&mut self) -> SyntaxNode {
        let start = self.position;
        let mut children = vec![self.leaf(SyntaxKind::Name)];
        if self.eat(TokenKind::Semicolon) {
            let fields_start = self.position;
            let mut fields = Vec::new();
            loop {
                let field_position = self.position;
                if !self.at(TokenKind::Identifier) {
                    self.error_here("S1090", "expected an enum payload field name");
                    break;
                }
                let mut parts = vec![self.leaf(SyntaxKind::Name)];
                if !self.at_line_end() && !self.at(TokenKind::Comma) {
                    parts.push(self.parse_type_expression());
                } else {
                    self.error_here("S1090", "enum payload fields require a type");
                }
                fields.push(self.node(SyntaxKind::Parameter, field_position, self.position, parts));
                if !self.eat(TokenKind::Comma) {
                    break;
                }
            }
            children.push(self.node(
                SyntaxKind::ParameterList,
                fields_start,
                self.position,
                fields,
            ));
        }
        self.node(SyntaxKind::EnumVariant, start, self.position, children)
    }

    fn parse_namespace_import(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        let path = self.parse_namespace_path();
        self.node(
            SyntaxKind::ImportDeclaration,
            start,
            self.position,
            vec![path],
        )
    }

    fn parse_import_declaration(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        let mut children = vec![self.parse_namespace_path()];
        self.expect_text("import", "S1026", "expected `import` after namespace path");
        let grouped = self.eat(TokenKind::Newline);
        if grouped {
            self.skip_newlines();
            if !self.eat(TokenKind::Indent) {
                self.error_here("S1026", "expected an indented import list after `import`");
                return self.node(
                    SyntaxKind::ImportDeclaration,
                    start,
                    self.position,
                    children,
                );
            }
            self.skip_newlines();
        }
        if self.at_line_end() {
            self.error_here("S1026", "expected an object name after `import`");
        } else {
            self.parse_import_items(&mut children, grouped);
        }
        if grouped {
            self.expect(
                TokenKind::Dedent,
                "S1026",
                "expected end of indented import list",
            );
        }
        self.node(
            SyntaxKind::ImportDeclaration,
            start,
            self.position,
            children,
        )
    }

    fn parse_import_items(&mut self, children: &mut Vec<SyntaxNode>, grouped: bool) {
        loop {
            let diagnostics_before_item = self.diagnostics.len();
            children.push(self.parse_object_import());
            let malformed_item = grouped && self.diagnostics.len() != diagnostics_before_item;
            let comma_position = self.position;
            let mut comma = !malformed_item && self.eat(TokenKind::Comma);
            let repeated_alias = grouped && !comma && self.at_text("as");
            let mut recovered_item = grouped
                && (malformed_item
                    || repeated_alias
                    || !self.at_line_end() && !self.at(TokenKind::Identifier));
            if recovered_item {
                if !malformed_item {
                    self.error_here(
                        "S1026",
                        if repeated_alias {
                            "an import item may have only one alias"
                        } else if comma {
                            "expected an imported name"
                        } else {
                            "expected `,` between imported names"
                        },
                    );
                }
                self.recover_import_segment(malformed_item);
                // Treat the malformed segment as consumed, including its separator,
                // so recovery does not blame its remaining tokens a second time.
                comma = true;
            }
            let (mut newline, mut recovered_indent) = if grouped {
                self.skip_import_layout()
            } else {
                (false, false)
            };
            if grouped && !comma && self.at_text("as") {
                self.error_here(
                    "S1026",
                    "an import alias must stay on the same line as its item",
                );
                self.recover_import_segment(false);
                comma = true;
                recovered_item = true;
                let (alias_newline, alias_indent) = self.skip_import_layout();
                newline |= alias_newline;
                recovered_indent |= alias_indent;
            }
            if !grouped && self.recover_inline_import_continuation() {
                break;
            }
            if self.at_line_end() {
                if comma && !recovered_indent && !recovered_item {
                    self.error_at(
                        comma_position,
                        "S1026",
                        "an import list must not have a trailing comma",
                    );
                }
                break;
            }
            if newline && self.at(TokenKind::Comma) {
                self.error_here(
                    "S1026",
                    if comma {
                        "unexpected extra comma before imported name"
                    } else {
                        "a separating comma must end the previous import line"
                    },
                );
                while self.eat(TokenKind::Comma) {}
                comma = true;
                if self.at_line_end() {
                    self.skip_import_layout();
                    if self.at_line_end() {
                        break;
                    }
                }
            }
            if !comma {
                if !grouped {
                    break;
                }
                if self.at(TokenKind::Identifier) {
                    self.error_here("S1026", "expected `,` between imported names");
                }
            }
        }
    }

    fn recover_import_segment(&mut self, malformed_item: bool) {
        let consumed = malformed_item.then(|| self.tokens[self.position - 1].kind);
        // A child parser can consume an opening delimiter or the real separator.
        // Keep inner commas inside a malformed group, and never skip the next item.
        if consumed != Some(TokenKind::Comma) {
            let mut depth = usize::from(matches!(
                consumed,
                Some(TokenKind::OpenParen | TokenKind::OpenBracket | TokenKind::OpenBrace)
            ));
            while !(self.at_line_end() || depth == 0 && self.at(TokenKind::Comma)) {
                match self.current().kind {
                    TokenKind::OpenParen | TokenKind::OpenBracket | TokenKind::OpenBrace => {
                        depth += 1;
                    }
                    TokenKind::CloseParen | TokenKind::CloseBracket | TokenKind::CloseBrace => {
                        depth = depth.saturating_sub(1);
                    }
                    _ => {}
                }
                self.bump();
            }
        }
        while self.eat(TokenKind::Comma) {}
    }

    fn skip_import_layout(&mut self) -> (bool, bool) {
        let newline = self.at(TokenKind::Newline);
        self.skip_newlines();
        let mut recovered_indent = false;
        while self.at(TokenKind::Indent) {
            self.error_here("S1026", "import items must use the same indentation");
            self.bump();
            self.recover_nested_block();
            self.skip_newlines();
            recovered_indent = true;
        }
        (newline, recovered_indent)
    }

    fn recover_inline_import_continuation(&mut self) -> bool {
        let mut next = self.position;
        while self.tokens[next].kind == TokenKind::Newline {
            next += 1;
        }
        if next == self.position || self.tokens[next].kind != TokenKind::Indent {
            return false;
        }
        self.error_at(
            next,
            "S1026",
            "an inline import list cannot continue on indented lines; end the header after `import` to group names",
        );
        self.position = next + 1;
        self.recover_nested_block();
        true
    }

    fn parse_namespace_path(&mut self) -> SyntaxNode {
        let start = self.position;
        let mut children = Vec::new();
        let mut needs_component = false;
        if self.at_text("/") {
            children.push(self.leaf(SyntaxKind::NamespaceAnchor));
            needs_component = true;
        } else {
            while self.at(TokenKind::Dot) && self.peek_kind(1) == Some(TokenKind::Dot) {
                let anchor_start = self.position;
                self.bump();
                self.bump();
                children.push(self.node(
                    SyntaxKind::NamespaceAnchor,
                    anchor_start,
                    self.position,
                    Vec::new(),
                ));
                if !self.eat_text("/") {
                    self.error_here(
                        "S1026",
                        "parent namespace components must be followed by `/`",
                    );
                    break;
                }
                needs_component = true;
            }
        }
        if self.at(TokenKind::Identifier) {
            children.push(self.leaf(SyntaxKind::Name));
            needs_component = false;
            while self.eat_text("/") {
                needs_component = true;
                if self.at(TokenKind::Identifier) {
                    children.push(self.leaf(SyntaxKind::Name));
                    needs_component = false;
                } else {
                    break;
                }
            }
        }
        if needs_component {
            self.error_here("S1026", "expected a namespace path component after `/`");
        } else if children.is_empty() {
            self.error_at(start, "S1026", "expected a namespace path after `from`");
        }
        if !self.at_text("import") && !self.at_line_end() {
            self.error_here("S1026", "namespace components must be separated by `/`");
            while !self.at_text("import") && !self.at_line_end() {
                self.bump();
            }
        }
        self.node(SyntaxKind::NamespacePath, start, self.position, children)
    }

    fn parse_object_import(&mut self) -> SyntaxNode {
        let start = self.position;
        let mut children = Vec::new();
        children.push(self.parse_import_name("S1026", "expected an imported name"));
        if self.eat_text("as") {
            let alias_start = self.position.saturating_sub(1);
            let alias = self.parse_import_name("S1026", "expected an import alias after `as`");
            children.push(self.node(
                SyntaxKind::ImportAlias,
                alias_start,
                self.position,
                vec![alias],
            ));
        }
        self.node(SyntaxKind::ObjectImport, start, self.position, children)
    }

    fn parse_import_selection(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        self.expect_text("with", "S1027", "expected `with` after `import`");
        let importer = self.parse_import_name("S1027", "expected an importer name after `with`");
        self.node(
            SyntaxKind::ImportSelection,
            start,
            self.position,
            vec![importer],
        )
    }

    fn parse_import_name(&mut self, code: &'static str, message: &str) -> SyntaxNode {
        let start = self.position;
        if self.at(TokenKind::Identifier) {
            self.leaf(SyntaxKind::Name)
        } else {
            self.error_here(code, message);
            if !self.at_line_end() {
                self.bump();
            }
            self.node(SyntaxKind::Error, start, self.position, Vec::new())
        }
    }

    fn parse_binding(&mut self) -> SyntaxNode {
        let start = self.position;
        let mut children = Vec::new();
        self.parse_visibility(&mut children);
        let mut qualifiers = std::collections::BTreeSet::new();
        while matches!(self.text(), "global" | "constant" | "static") {
            let qualifier = self.text().to_owned();
            if !qualifiers.insert(qualifier.clone()) {
                self.error_here("S1029", "duplicate binding qualifier");
            }
            if qualifier == "static" && self.block_depth != self.class_body_depth {
                self.error_here("S1029", "`static` bindings are only valid in class bodies");
            }
            if qualifiers.len() > 1 {
                self.error_here(
                    "S1029",
                    "a binding may have only one of `global`, `constant`, or `static`",
                );
            }
            children.push(self.leaf(SyntaxKind::DeclarationQualifier));
        }
        if matches!(self.text(), "public" | "private" | "protected") {
            self.error_here("S1029", "visibility must precede binding qualifiers");
            children.push(self.leaf(SyntaxKind::Visibility));
        }
        let discard = self.at(TokenKind::Identifier) && self.text() == "_";
        let mut discard_span = None;
        if self.at(TokenKind::Identifier) {
            if discard && (!qualifiers.is_empty() || !children.is_empty()) {
                self.error_here(
                    "S1098",
                    "`_` discard bindings cannot have visibility or storage qualifiers",
                );
            }
            self.reject_keyword_declaration_name();
            let name = self.leaf(SyntaxKind::Name);
            discard_span = discard.then_some(name.span);
            children.push(name);
        } else if self.at(TokenKind::Dot) && self.peek_kind(1) == Some(TokenKind::Identifier) {
            self.error_here_with_help(
                "S1017",
                "member access requires a receiver before `.`",
                "remove the leading `.` from the declaration name",
            );
            self.bump();
            self.bump();
        } else {
            self.error_here("S1003", "expected a binding name");
        }
        if !self.at(TokenKind::Assign) && !self.at_line_end() {
            children.push(self.parse_type_expression());
        }
        let initializer = if self.eat(TokenKind::Assign) {
            if self.at_line_end() {
                self.error_here("S1004", "expected an initializer after `=`");
                None
            } else if self.at(TokenKind::OpenBrace) {
                self.error_here("S1121", "an update block cannot initialize a declaration; use an existing simple binding");
                let target = children
                    .iter()
                    .find(|child| child.kind == SyntaxKind::Name)
                    .cloned()
                    .unwrap_or_else(|| {
                        self.node(SyntaxKind::Error, start, self.position, Vec::new())
                    });
                Some(self.parse_update_block(start, target))
            } else {
                Some(self.parse_expression(0, true))
            }
        } else {
            None
        };
        if let Some(span) = discard_span
            && initializer.is_none()
        {
            self.diagnostics.push(Diagnostic::error(
                "S1098",
                "`_` discard bindings require an initializer",
                span,
            ));
        }
        if self.at_text("metadata") {
            if self.block_depth != self.class_body_depth {
                self.error_here("S1097", "field metadata is only valid on class fields");
            }
            children.push(self.parse_field_metadata());
        }
        if let Some(initializer) = initializer {
            children.push(initializer);
        }
        self.node(SyntaxKind::Binding, start, self.position, children)
    }
    fn parse_field_metadata(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        self.expect(TokenKind::OpenParen, "S1097", "field metadata requires `(`");
        let mut entries = Vec::new();
        while !self.at(TokenKind::CloseParen) && !self.at_line_end() {
            let entry_start = self.position;
            if self.at(TokenKind::Identifier) {
                self.bump();
            } else {
                self.error_here("S1097", "field metadata requires a metadata name");
                self.recover_to_comma_or_text(")");
            }
            self.expect(
                TokenKind::Assign,
                "S1097",
                "field metadata requires `=` after its name",
            );
            if matches!(
                self.current().kind,
                TokenKind::String | TokenKind::TailString | TokenKind::BlockString
            ) || self.at_text("true")
                || self.at_text("false")
            {
                self.bump();
            } else {
                self.error_here("S1097", "field metadata values must be strings or booleans");
                self.recover_to_comma_or_text(")");
            }
            entries.push(self.node(
                SyntaxKind::FieldMetadataEntry,
                entry_start,
                self.position,
                Vec::new(),
            ));
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        self.expect(
            TokenKind::CloseParen,
            "S1097",
            "expected `)` after field metadata",
        );
        self.node(SyntaxKind::FieldMetadata, start, self.position, entries)
    }

    fn parse_function_qualifiers(&mut self, allow_static: bool) -> Vec<SyntaxNode> {
        let mut children = Vec::new();
        let mut qualifiers = std::collections::BTreeSet::new();
        let mut previous_rank = 0;
        while matches!(
            self.text(),
            "unsafe" | "static" | "mutable" | "consuming" | "async"
        ) && (allow_static || self.text() != "static")
        {
            let qualifier_start = self.position;
            let qualifier = self.text().to_owned();
            let rank = match qualifier.as_str() {
                "unsafe" => 0,
                "static" => 1,
                "mutable" | "consuming" => 2,
                "async" => 3,
                _ => unreachable!("matched function qualifier"),
            };
            if rank < previous_rank {
                self.error_here(
                    "S1029",
                    "function qualifiers must be ordered `unsafe`, `static`, invocation mode, then `async`",
                );
            }
            previous_rank = rank;
            if !qualifiers.insert(qualifier.clone()) {
                self.error_here("S1029", "duplicate function qualifier");
            }
            if matches!(qualifier.as_str(), "mutable" | "consuming")
                && qualifiers.iter().any(|existing| {
                    existing != &qualifier && matches!(existing.as_str(), "mutable" | "consuming")
                })
            {
                self.error_here("S1029", "conflicting function invocation qualifiers");
            }
            self.bump();
            children.push(self.node(
                SyntaxKind::DeclarationQualifier,
                qualifier_start,
                self.position,
                Vec::new(),
            ));
        }
        if qualifiers.contains("static")
            && qualifiers
                .iter()
                .any(|qualifier| matches!(qualifier.as_str(), "mutable" | "consuming"))
        {
            self.error_here(
                "S1029",
                "static functions cannot declare an invocation mode",
            );
        }
        children
    }
    fn parse_function(&mut self) -> SyntaxNode {
        let start = self.position;
        let mut children = Vec::new();
        self.parse_visibility(&mut children);
        if self.text() == "static" && self.block_depth != self.class_body_depth {
            self.error_here("S1029", "`static` functions are only valid in class bodies");
        }
        let static_member = self.at_text("static")
            || (self.at_text("unsafe") && self.peek_text(1) == Some("static"));
        children.extend(self.parse_function_qualifiers(true));
        self.expect_text("function", "S1005", "expected `function`");
        if self.at(TokenKind::Identifier)
            && (!self.at_text("from") || (static_member && self.generated_projection))
            && !self.at_text("to")
        {
            if !self.at_text("from") || !self.generated_projection {
                self.reject_keyword_declaration_name();
            }
            children.push(self.leaf(SyntaxKind::Name));
            if self.at_text("of") {
                children.push(self.parse_type_parameter_list());
            }
            if !self.at(TokenKind::Semicolon) && !self.at_line_end() && !self.at_text("throws") {
                children.push(self.parse_type_expression());
            }
            if self.eat_text("throws") {
                let effect_start = self.position - 1;
                let parts = if self.at(TokenKind::Semicolon) || self.at_line_end() {
                    self.error_here("S1039", "`throws` requires a throwable upper bound");
                    Vec::new()
                } else {
                    vec![self.parse_type_expression()]
                };
                children.push(self.node(
                    SyntaxKind::EffectClause,
                    effect_start,
                    self.position,
                    parts,
                ));
            }
            if self.eat_text("throws") {
                self.error_at(
                    self.position - 1,
                    "S1039",
                    "function declaration accepts only one `throws` upper bound",
                );
                if !self.at(TokenKind::Semicolon) && !self.at_line_end() {
                    self.parse_type_expression();
                }
            }
        }
        self.expect(
            TokenKind::Semicolon,
            "S1038",
            "expected `;` before function parameters",
        );
        children.push(self.parse_parameter_list());
        if !self.at(TokenKind::Newline) {
            self.error_here("S1006", "unexpected content in function header");
            self.recover_line();
        }
        children.push(self.parse_block());
        self.node(
            SyntaxKind::FunctionDeclaration,
            start,
            self.position,
            children,
        )
    }

    fn parse_anonymous_function(&mut self) -> SyntaxNode {
        let start = self.position;
        let mut children = self.parse_function_qualifiers(false);
        self.expect_text("function", "S1005", "expected `function`");
        if !self.at(TokenKind::Semicolon) && !self.at_line_end() {
            children.push(self.parse_type_expression());
        }
        self.expect(
            TokenKind::Semicolon,
            "S1038",
            "expected `;` before anonymous function parameters",
        );
        children.push(self.parse_parameter_list());
        if !self.at(TokenKind::Newline) {
            self.error_here("S1006", "unexpected content in anonymous function header");
            self.recover_line();
        }
        children.push(self.parse_block());
        self.node(
            SyntaxKind::AnonymousFunction,
            start,
            self.position,
            children,
        )
    }

    fn parse_parameter_list(&mut self) -> SyntaxNode {
        let start = self.position;
        let grouped = self.eat(TokenKind::OpenParen);
        let mut children = Vec::new();
        while !(self.at_line_end() || grouped && self.at(TokenKind::CloseParen)) {
            let prefix_start = self.position;
            let (annotations, documentation) =
                self.parse_declaration_prefix(DeclarationPrefix::Parameter);
            if self.position > prefix_start
                && annotations.is_empty()
                && (self.at_line_end() || grouped && self.at(TokenKind::CloseParen))
            {
                self.reject_detached_documentation(documentation);
                break;
            }
            let parameter_start = self.position;
            if self.at(TokenKind::Identifier) {
                self.reject_keyword_declaration_name();
                let mut parts = vec![self.leaf(SyntaxKind::Name)];

                if !(self.at(TokenKind::Assign)
                    || self.at(TokenKind::Comma)
                    || self.at_line_end()
                    || self.at_ellipsis()
                    || grouped && self.at(TokenKind::CloseParen))
                {
                    parts.push(self.parse_type_expression());
                }
                if self.at_ellipsis() {
                    let variadic_start = self.position;
                    self.bump();
                    self.bump();
                    self.bump();
                    parts.push(self.node(
                        SyntaxKind::VariadicMarker,
                        variadic_start,
                        self.position,
                        Vec::new(),
                    ));
                }
                if self.eat(TokenKind::Assign) {
                    parts.push(self.parse_expression(0, false));
                }
                let mut parameter =
                    self.node(SyntaxKind::Parameter, parameter_start, self.position, parts);
                parameter.annotation_applications = annotations;
                self.set_documentation(&mut parameter, documentation);
                children.push(parameter);
            } else {
                self.reject_detached_documentation(documentation);
                self.error_here("S1007", "expected a parameter name");
                while !(self.at(TokenKind::Comma)
                    || self.at_line_end()
                    || grouped && self.at(TokenKind::CloseParen))
                {
                    self.bump();
                }
            }
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        if grouped {
            self.expect(
                TokenKind::CloseParen,
                "S1040",
                "expected `)` after function parameters",
            );
        }
        self.node(SyntaxKind::ParameterList, start, self.position, children)
    }

    fn parse_if(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        let mut children = vec![self.require_expression("if condition")];
        self.reject_assignment_in_condition();
        children.push(self.parse_block());
        while self.at_text("else") {
            let clause_start = self.position;
            self.bump();
            let mut clause = Vec::new();
            if self.eat_text("if") {
                clause.push(self.require_expression("else-if condition"));
                self.reject_assignment_in_condition();
            }
            clause.push(self.parse_block());
            children.push(self.node(SyntaxKind::ElseClause, clause_start, self.position, clause));
        }
        self.node(SyntaxKind::IfStatement, start, self.position, children)
    }

    fn parse_try(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        if !self.at_line_end() {
            self.error_here("S1030", "`try` does not take an expression");
            self.recover_line();
        }
        let mut children = vec![self.parse_block()];
        while self.at_text("catch") {
            let clause_start = self.position;
            self.bump();
            let mut clause = Vec::new();
            if self.at(TokenKind::Identifier) && !self.at_text("as") {
                clause.push(self.leaf(SyntaxKind::Name));
                while self.eat(TokenKind::Comma) {
                    if self.at(TokenKind::Identifier) && !self.at_text("as") {
                        clause.push(self.leaf(SyntaxKind::Name));
                    } else {
                        self.error_here("S1031", "expected a throwable descriptor after `,`");
                        break;
                    }
                }
            }
            if self.eat_text("as") {
                if self.at(TokenKind::Identifier) {
                    clause.push(self.leaf(SyntaxKind::CatchBinding));
                } else {
                    self.error_here("S1032", "expected a binding name after `as`");
                }
            }
            clause.push(self.parse_block());
            children.push(self.node(SyntaxKind::CatchClause, clause_start, self.position, clause));
        }
        if self.at_text("finally") {
            let clause_start = self.position;
            self.bump();
            let block = self.parse_block();
            children.push(self.node(
                SyntaxKind::FinallyClause,
                clause_start,
                self.position,
                vec![block],
            ));
        }
        if children.len() == 1 {
            self.diagnostics.push(Diagnostic::error(
                "S1033",
                "`try` requires at least one `catch` or `finally` clause",
                self.current().span,
            ));
        }
        self.node(SyntaxKind::TryStatement, start, self.position, children)
    }

    fn parse_while(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        let condition = self.require_expression("while condition");
        self.reject_assignment_in_condition();
        let block = self.parse_block();
        self.node(
            SyntaxKind::WhileStatement,
            start,
            self.position,
            vec![condition, block],
        )
    }

    fn parse_for(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        let mut children = Vec::new();
        if self.line_has_semicolons(2) {
            children.push(self.parse_for_clause());
            self.expect(
                TokenKind::Semicolon,
                "S1008",
                "expected `;` after for initializer",
            );
            children.push(self.parse_for_expression());
            self.expect(
                TokenKind::Semicolon,
                "S1008",
                "expected `;` after for condition",
            );
            children.push(self.parse_for_clause());
            if self.at(TokenKind::Semicolon) {
                self.error_here_with_help(
                    "S1016",
                    "calls inside three-clause `for` clauses must be parenthesized",
                    "parenthesize the call, for example `(next;)`",
                );
                self.recover_line();
            }
        } else {
            children.push(self.parse_for_target());
            if self.eat_text("in") {
                children.push(self.require_expression("for collection"));
            } else {
                self.error_here("S1009", "expected `in` in collection for");
                self.recover_line();
            }
        }
        children.push(self.parse_block());
        self.node(SyntaxKind::ForStatement, start, self.position, children)
    }
    fn parse_for_target(&mut self) -> SyntaxNode {
        let start = self.position;
        let mut children = Vec::new();
        loop {
            if self.at(TokenKind::Identifier) && !self.at_text("in") {
                self.reject_keyword_declaration_name();
                children.push(self.leaf(SyntaxKind::Name));
            } else {
                self.error_here("S1028", "expected a name in collection for target");
                self.recover_to_comma_or_text("in");
            }
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        self.node(SyntaxKind::ForTarget, start, self.position, children)
    }

    fn parse_for_clause(&mut self) -> SyntaxNode {
        let start = self.position;
        let left = self.parse_for_expression();
        if self.eat(TokenKind::Assign) {
            let right = self.parse_for_expression();
            self.node(
                SyntaxKind::Assignment,
                start,
                self.position,
                vec![left, right],
            )
        } else {
            left
        }
    }

    fn parse_for_expression(&mut self) -> SyntaxNode {
        let previous = self.semicolon_boundary;
        self.semicolon_boundary = true;
        let expression = self.parse_expression(0, false);
        self.semicolon_boundary = previous;
        expression
    }

    fn parse_simple_value_statement(&mut self, kind: SyntaxKind) -> SyntaxNode {
        let start = self.position;
        self.bump();
        let mut children = Vec::new();
        if !self.at_line_end() {
            children.push(self.parse_expression(0, true));
        }
        self.node(kind, start, self.position, children)
    }

    fn parse_bare_statement(&mut self, kind: SyntaxKind) -> SyntaxNode {
        let start = self.position;
        self.bump();
        if !self.at_line_end() {
            self.error_here("S1011", "this statement does not take a value");
            self.recover_line();
        }
        self.node(kind, start, self.position, Vec::new())
    }

    fn parse_unsupported(&mut self) -> SyntaxNode {
        let start = self.position;
        let feature = self.text().to_owned();
        self.diagnostics.push(Diagnostic::error(
            "S1090",
            format!("`{feature}` syntax is reserved but not supported by this compiler milestone"),
            self.current().span,
        ));
        self.recover_line();
        if self.at(TokenKind::Newline) && self.peek_kind(1) == Some(TokenKind::Indent) {
            self.bump();
            self.bump();
            self.recover_nested_block();
        }
        self.node(SyntaxKind::Unsupported, start, self.position, Vec::new())
    }

    fn parse_rust_block(&mut self, unsafe_boundary: bool) -> SyntaxNode {
        let start = self.position;
        if unsafe_boundary {
            self.bump();
            self.expect_text("rust", "S1090", "`unsafe` must be followed by `rust`");
        } else {
            self.bump();
        }
        if !self.at(TokenKind::Newline) {
            self.error_here("S1090", "a Rust block requires an indented body");
            self.recover_line();
            return self.node(
                if unsafe_boundary {
                    SyntaxKind::UnsafeRustBlock
                } else {
                    SyntaxKind::RustBlock
                },
                start,
                self.position,
                Vec::new(),
            );
        }
        self.bump();
        if self.eat(TokenKind::Indent) {
            let body_start = self.position;
            self.recover_nested_block();
            if !unsafe_boundary
                && self.tokens[body_start..self.position].iter().any(|token| {
                    token.kind == TokenKind::RawRust
                        && crate::rust_ir::rust_syntactic_identifiers(&token.text)
                            .contains("unsafe")
                })
            {
                self.diagnostics.push(Diagnostic::error(
                    "S1091",
                    "unsafe Rust requires an explicit `unsafe rust` block",
                    self.node(SyntaxKind::RustBlock, start, self.position, Vec::new())
                        .span,
                ));
            }
        } else {
            self.error_here("S1090", "a Rust block requires an indented body");
        }
        self.node(
            if unsafe_boundary {
                SyntaxKind::UnsafeRustBlock
            } else {
                SyntaxKind::RustBlock
            },
            start,
            self.position,
            Vec::new(),
        )
    }

    fn parse_expression_statement(&mut self) -> SyntaxNode {
        let start = self.position;
        let left = self.parse_expression(0, true);
        if self.eat(TokenKind::Assign) {
            if self.at(TokenKind::OpenBrace) {
                return self.parse_update_block(start, left);
            }
            let right = self.require_expression("assignment value");
            self.node(
                SyntaxKind::Assignment,
                start,
                self.position,
                vec![left, right],
            )
        } else {
            left
        }
    }

    fn parse_expression(&mut self, minimum: u8, allow_call: bool) -> SyntaxNode {
        self.skip_argument_wrapping();
        let start = self.position;
        let mut left = self.parse_prefix(allow_call);
        loop {
            self.skip_argument_wrapping();
            if self.argument_ended() {
                break;
            }
            if minimum <= 3 && self.at_text("is") && self.argument_type_membership_ahead() {
                self.bump();
                self.skip_argument_wrapping();
                self.bump();
                self.skip_argument_wrapping();
                let type_expression = self.parse_type_expression();
                left = self.node(
                    SyntaxKind::TypeMembershipExpression,
                    start,
                    self.position,
                    vec![left, type_expression],
                );
                if self.at_text("is") {
                    self.error_here(
                        "S1012",
                        "identity and type-membership expressions do not chain; join tests with `and`",
                    );
                    self.recover_expression();
                    break;
                }
                if self
                    .binary_precedence()
                    .is_some_and(|precedence| precedence > 2)
                {
                    self.error_here(
                        "S1012",
                        "a type-membership expression may only be joined with `and` or `or`",
                    );
                    self.recover_expression();
                    break;
                }
                continue;
            }
            if let Some(precedence) = self.binary_precedence() {
                if precedence < minimum {
                    break;
                }
                if self.at_text("==") && self.peek_kind(1) == Some(TokenKind::Assign) {
                    self.error_here_with_help(
                        "S1091",
                        "`===` is unsupported",
                        "use `==` for equality or `is` for identity",
                    );
                    self.bump();
                    self.bump();
                    self.recover_expression();
                    break;
                }
                let operator = self.text().to_owned();
                self.bump();
                // Recover the unfinished operand as one expression after diagnosing its
                // column boundary, rather than cascading into missing-expression/comma errors.
                let recovery_column = self
                    .diagnose_inline_operand_boundary()
                    .then(|| self.set_inline_argument_column(None));
                let right = self.parse_expression(precedence + 1, allow_call);
                if let Some(column) = recovery_column {
                    self.set_inline_argument_column(column);
                }
                left = self.node(
                    SyntaxKind::BinaryExpression,
                    start,
                    self.position,
                    vec![left, right],
                );
                if (Self::is_comparison(&operator) || operator == "is")
                    && self.binary_precedence() == Some(precedence)
                {
                    self.error_here(
                        "S1012",
                        "comparison and identity expressions do not chain; join tests with `and`",
                    );
                    self.recover_expression();
                    break;
                }
                continue;
            }
            break;
        }
        left
    }

    fn parse_prefix(&mut self, allow_call: bool) -> SyntaxNode {
        self.skip_argument_wrapping();
        if self.at_text("unsafe") && self.peek_text(1) != Some("rust") {
            let start = self.position;
            self.bump();
            let call = self.parse_postfix(true);
            if call.kind != SyntaxKind::CallExpression {
                self.error_here_with_help(
                    "S1090",
                    "`unsafe` must select exactly one function call",
                    "write `unsafe operation; arguments`",
                );
                return self.node(SyntaxKind::Error, start, self.position, vec![call]);
            }
            let mut call = self.node(
                SyntaxKind::CallExpression,
                start,
                self.position,
                call.children,
            );
            call.is_unsafe_call = true;
            call.children
                .first_mut()
                .expect("a parsed call has a callee")
                .is_unsafe_call = true;
            return call;
        }
        if matches!(self.text(), "not" | "ref" | "move" | "await")
            || (self.text() == "shared" && self.peek_text(1) == Some("ref"))
            || (self.text() == "mutable" && self.peek_text(1) == Some("ref"))
            || (self.at(TokenKind::Operator) && matches!(self.text(), "-" | "~"))
        {
            let start = self.position;
            let operator_text = if self.text() == "shared" || self.text() == "mutable" {
                format!("{} ref", self.text())
            } else {
                self.text().to_owned()
            };
            if matches!(self.text(), "shared" | "mutable") {
                self.bump();
            }
            self.bump();
            let operator = self.node(SyntaxKind::UnaryOperator, start, self.position, Vec::new());
            let operand = if operator_text == "await" {
                self.parse_prefix(true)
            } else if matches!(
                operator_text.as_str(),
                "ref" | "mutable ref" | "move" | "shared ref"
            ) {
                self.parse_postfix(false)
            } else {
                self.parse_prefix(allow_call)
            };
            return self.node(
                SyntaxKind::UnaryExpression,
                start,
                self.position,
                vec![operator, operand],
            );
        }
        self.parse_postfix(allow_call)
    }

    fn reject_construction_postfix(&mut self, value: &SyntaxNode) -> bool {
        if value.kind != SyntaxKind::ConstructionExpression
            || !matches!(
                self.current().kind,
                TokenKind::Dot
                    | TokenKind::DoubleColon
                    | TokenKind::OpenBracket
                    | TokenKind::Increment
                    | TokenKind::Decrement
            )
        {
            return false;
        }
        self.error_here_with_help(
            "S1096",
            "member and index operations cannot attach before construction is invoked",
            "invoke construction first, for example `(instance class;).member`",
        );
        self.recover_expression();
        true
    }

    fn parse_postfix(&mut self, allow_call: bool) -> SyntaxNode {
        let start = self.position;
        let value = self.parse_primary();
        if self.reject_construction_postfix(&value) {
            return value;
        }
        let mut value = self.parse_postfix_operations(start, value);
        self.skip_argument_wrapping();
        if self.at(TokenKind::Semicolon) {
            if allow_call {
                self.bump();
                let arguments = self.parse_argument_list();
                value = self.node(
                    SyntaxKind::CallExpression,
                    start,
                    self.position,
                    vec![value, arguments],
                );
            } else if !self.semicolon_boundary {
                self.error_here_with_help(
                    "S1016",
                    "nested calls must be parenthesized",
                    "parenthesize the nested call, for example `outer; (inner; value)`",
                );
                self.recover_expression();
            }
        } else if value.kind == SyntaxKind::ConstructionExpression {
            self.error_here_with_help(
                "S1093",
                "class construction requires `;`, including with zero arguments",
                "write `instance class;`",
            );
        }
        if self.at(TokenKind::OpenBrace)
            && value.kind == SyntaxKind::CallExpression
            && value
                .children
                .first()
                .is_some_and(|callee| callee.kind == SyntaxKind::ConstructionExpression)
        {
            value = self.parse_initialization_block(start, value);
        }
        if allow_call && !self.layout_header {
            value = self.parse_call_layout(start, value);
        }
        value
    }

    fn parse_postfix_operations(&mut self, start: usize, mut value: SyntaxNode) -> SyntaxNode {
        while value.kind != SyntaxKind::ConstructionExpression {
            // Preserve structural newlines for the owning chain parser. Only a
            // wrapped generic suffix belongs to this postfix operation.
            if self.layout_argument.is_some()
                && self.at(TokenKind::Newline)
                && self.tokens[self.position..]
                    .iter()
                    .find(|token| {
                        !matches!(
                            token.kind,
                            TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent
                        )
                    })
                    .is_some_and(|token| token.text == "of")
            {
                self.skip_argument_wrapping();
            }
            if self.eat_text("of") {
                let mut arguments = vec![value];
                let grouped = self.eat(TokenKind::OpenParen);
                loop {
                    arguments.push(self.parse_type_expression());
                    if !grouped || !self.eat(TokenKind::Comma) {
                        break;
                    }
                }
                if grouped {
                    self.expect(
                        TokenKind::CloseParen,
                        "S1021",
                        "expected `)` after type arguments",
                    );
                }
                value = self.node(SyntaxKind::AppliedType, start, self.position, arguments);
                continue;
            }
            if self.at(TokenKind::Dot) {
                if self.current().attachment != Attachment::Both {
                    self.error_here(
                        "S1013",
                        "member access requires no whitespace before the dot; write `value.member`",
                    );
                }
                self.bump();
                if self.at(TokenKind::Identifier) {
                    let name = self.leaf(SyntaxKind::Name);
                    value = self.node(
                        SyntaxKind::MemberExpression,
                        start,
                        self.position,
                        vec![value, name],
                    );
                } else {
                    self.error_here("S1014", "expected a member name after `.`");
                }
            } else if self.at(TokenKind::DoubleColon) {
                if self.current().attachment != Attachment::Both {
                    self.error_here("S1091", "static member selection requires no whitespace around `::`; write `class::member`");
                }
                self.bump();
                if self.at(TokenKind::Identifier) {
                    let name = self.leaf(SyntaxKind::Name);
                    value = self.node(
                        SyntaxKind::StaticMemberExpression,
                        start,
                        self.position,
                        vec![value, name],
                    );
                } else {
                    self.error_here("S1092", "expected a static member name after `::`");
                }
            } else if self.eat(TokenKind::OpenBracket) {
                let index = self.require_expression("index");
                self.expect(TokenKind::CloseBracket, "S1015", "expected `]` after index");
                value = self.node(
                    SyntaxKind::IndexExpression,
                    start,
                    self.position,
                    vec![value, index],
                );
            } else if self.at(TokenKind::Increment) || self.at(TokenKind::Decrement) {
                self.bump();
                value = self.node(
                    SyntaxKind::PostfixExpression,
                    start,
                    self.position,
                    vec![value],
                );
            } else {
                break;
            }
        }
        value
    }

    fn parse_argument_list(&mut self) -> SyntaxNode {
        let start = self.position;
        let grouped = self.parenthesis_delimits_argument_list() && self.eat(TokenKind::OpenParen);
        let column = if grouped {
            None
        } else {
            self.inline_call_column()
        };
        let previous_column = self.set_inline_argument_column(column);
        if grouped {
            self.argument_grouping += 1;
        }
        let previous_header = self.layout_header;
        if grouped {
            self.layout_header = false;
        }
        let mut children = Vec::new();
        let mut pending_comma = None;
        while !(self.at_expression_end() || grouped && self.at(TokenKind::CloseParen)) {
            pending_comma = None;
            let argument_start = self.position;
            let mut parts = Vec::new();
            if let Some(name) = self.parse_argument_name() {
                parts.push(name);
            }
            let argument_header = self.layout_header;
            self.layout_header |= !grouped;
            parts.push(self.parse_expression(0, grouped));
            self.layout_header = argument_header;
            children.push(self.node(SyntaxKind::Argument, argument_start, self.position, parts));
            if self.argument_ended() || !self.at(TokenKind::Comma) {
                break;
            }
            if self.separator_ends_inline_call() {
                break;
            }
            pending_comma = Some(self.position);
            self.bump();
            if column.is_some() && self.call_layout_start_is_arguments() {
                break;
            }
            self.skip_argument_wrapping();
        }
        if !grouped
            && !self.layout_header
            && self.parse_layout_arguments(&mut children, pending_comma)
        {
            pending_comma = None;
        }
        if let Some(comma) = pending_comma {
            self.reject_trailing_argument_comma(comma);
        }
        if grouped {
            self.expect(
                TokenKind::CloseParen,
                "S1018",
                "expected `)` after call arguments",
            );
        }
        if grouped {
            self.argument_grouping -= 1;
        }
        self.set_inline_argument_column(previous_column);
        self.layout_header = previous_header;
        self.node(SyntaxKind::ArgumentList, start, self.position, children)
    }

    fn parse_primary(&mut self) -> SyntaxNode {
        match self.current().kind {
            TokenKind::Identifier if self.at_text("true") || self.at_text("false") => {
                self.leaf(SyntaxKind::Literal)
            }
            TokenKind::Identifier if self.looks_like_anonymous_function() => {
                let argument = self.layout_argument.take();
                let function = self.parse_anonymous_function();
                self.layout_argument = argument;
                function
            }
            TokenKind::Identifier if self.at_text("instance") => self.parse_construction(),
            TokenKind::Identifier if self.at_text("select") => {
                let start = self.position;
                self.error_here(
                    "S1108",
                    "`select` is a statement and cannot be used as an expression",
                );
                self.bump();
                self.node(SyntaxKind::Error, start, self.position, Vec::new())
            }
            TokenKind::Identifier if self.at_text("rust") => self.parse_rust_block(false),
            TokenKind::Identifier
                if self.at_text("unsafe") && self.peek_text(1) == Some("rust") =>
            {
                self.parse_rust_block(true)
            }
            TokenKind::Identifier => self.leaf(SyntaxKind::Name),
            TokenKind::StringStart => self.parse_interpolated_string(),
            TokenKind::Number
            | TokenKind::String
            | TokenKind::TailString
            | TokenKind::BlockString => self.leaf(SyntaxKind::Literal),
            TokenKind::Dot => {
                let start = self.position;
                self.error_here_with_help(
                    "S1017",
                    "member access requires a receiver before `.`",
                    "write `value.member` with an explicit receiver",
                );
                self.bump();
                if self.at(TokenKind::Identifier) {
                    self.bump();
                }
                self.node(SyntaxKind::Error, start, self.position, Vec::new())
            }
            TokenKind::OpenParen => {
                let start = self.position;
                self.bump();
                self.argument_grouping += 1;
                let previous_header = self.layout_header;
                self.layout_header = false;
                let expression = self.parse_expression(0, true);
                self.layout_header = previous_header;
                self.expect(
                    TokenKind::CloseParen,
                    "S1018",
                    "expected `)` after grouped expression",
                );
                self.argument_grouping -= 1;
                self.node(
                    SyntaxKind::GroupExpression,
                    start,
                    self.position,
                    vec![expression],
                )
            }
            _ => {
                let start = self.position;
                self.error_here("S1019", "expected an expression");
                if !self.at_expression_end() {
                    self.bump();
                }
                self.node(SyntaxKind::Error, start, self.position, Vec::new())
            }
        }
    }

    fn parse_construction(&mut self) -> SyntaxNode {
        let start = self.position;
        self.bump();
        self.skip_argument_wrapping();
        let mut class = if self.at(TokenKind::Identifier) || self.at(TokenKind::OpenParen) {
            self.parse_prefix_type()
        } else {
            self.error_here(
                "S1094",
                "expected a class or enum designator after `instance`",
            );
            self.node(SyntaxKind::Error, self.position, self.position, Vec::new())
        };
        if self.eat(TokenKind::DoubleColon) {
            if self.at(TokenKind::Identifier) {
                let variant = self.leaf(SyntaxKind::Name);
                class = self.node(
                    SyntaxKind::StaticMemberExpression,
                    start + 1,
                    self.position,
                    vec![class, variant],
                );
            } else {
                self.error_here("S1092", "expected a variant name after `::`");
            }
        }
        self.node(
            SyntaxKind::ConstructionExpression,
            start,
            self.position,
            vec![class],
        )
    }

    fn parse_type_expression(&mut self) -> SyntaxNode {
        let start = self.position;
        let mut left = self.parse_prefix_type();
        let mut members = vec![left];
        while self.at(TokenKind::Pipe) {
            self.bump();
            members.push(self.parse_prefix_type());
        }
        left = if members.len() > 1 {
            self.node(SyntaxKind::UnionType, start, self.position, members)
        } else {
            members.remove(0)
        };
        self.node(SyntaxKind::TypeExpression, start, self.position, vec![left])
    }

    fn parse_function_type(&mut self, start: usize, mut children: Vec<SyntaxNode>) -> SyntaxNode {
        if self.eat_text("from") {
            loop {
                children.push(self.parse_type_expression());
                if self.at_ellipsis() {
                    let variadic_start = self.position;
                    self.bump();
                    self.bump();
                    self.bump();
                    children.push(self.node(
                        SyntaxKind::VariadicMarker,
                        variadic_start,
                        self.position,
                        Vec::new(),
                    ));
                    break;
                }
                if !self.eat(TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect_text("to", "S1020", "function type requires `to`");
        children.push(self.parse_type_expression());
        if self.eat_text("throws") {
            let effect_start = self.position - 1;
            let parts = if self.at(TokenKind::Semicolon)
                || self.at(TokenKind::Assign)
                || self.at(TokenKind::Comma)
                || self.at(TokenKind::CloseParen)
                || self.at_line_end()
            {
                self.error_here("S1039", "`throws` requires a throwable upper bound");
                Vec::new()
            } else {
                vec![self.parse_type_expression()]
            };
            children.push(self.node(SyntaxKind::EffectClause, effect_start, self.position, parts));
        }
        self.node(SyntaxKind::FunctionType, start, self.position, children)
    }

    fn parse_prefix_type(&mut self) -> SyntaxNode {
        self.skip_argument_wrapping();
        let start = self.position;
        if self.at_text("unsafe") && self.peek_text(1) != Some("function") {
            self.bump();
            let inner = self.parse_prefix_type();
            return self.node(SyntaxKind::PrefixType, start, self.position, vec![inner]);
        }
        if self.at_text("shared") && self.peek_text(1) == Some("ref") {
            self.bump();
            self.bump();
            let inner = self.parse_prefix_type();
            return self.node(SyntaxKind::PrefixType, start, self.position, vec![inner]);
        }
        if self.at_text("mutable") && self.peek_text(1) == Some("ref") {
            self.bump();
            self.bump();
            let inner = self.parse_prefix_type();
            return self.node(SyntaxKind::PrefixType, start, self.position, vec![inner]);
        }
        if self.eat_text("ref") {
            let inner = self.parse_prefix_type();
            return self.node(SyntaxKind::PrefixType, start, self.position, vec![inner]);
        }
        let children = self.parse_function_qualifiers(false);
        if !children.is_empty() && !self.at_text("function") {
            self.error_here(
                "S1005",
                "function qualifiers must be followed by `function`",
            );
            return self.node(SyntaxKind::Error, start, self.position, children);
        }
        if self.eat_text("function") {
            return self.parse_function_type(start, children);
        }
        let mut base = if self.at(TokenKind::Identifier) {
            let angle_generic = self.text().contains('<');
            if angle_generic {
                self.error_here_with_help(
                    "S1092",
                    "angle-bracket generic syntax is unsupported",
                    "write `list of string`",
                );
            }
            let name = self.leaf(SyntaxKind::Name);
            if angle_generic {
                self.recover_line();
                return name;
            }
            name
        } else if self.eat(TokenKind::OpenParen) {
            let inner = self.parse_type_expression();
            self.expect(TokenKind::CloseParen, "S1021", "expected `)` after type");
            self.node(
                SyntaxKind::GroupExpression,
                start,
                self.position,
                vec![inner],
            )
        } else {
            self.error_here("S1022", "expected a type expression");
            self.node(SyntaxKind::Error, start, self.position, Vec::new())
        };
        self.skip_argument_wrapping();
        if self.eat_text("of") {
            let constructor = &self.source.text()[base.span.start..base.span.end];
            let ungrouped_arity = match constructor {
                "map" | "unordered-map" | "entry" => 2,
                _ => 1,
            };
            let grouped = self.eat(TokenKind::OpenParen);
            let mut args = vec![base];
            loop {
                args.push(self.parse_type_expression());
                if !(grouped || args.len() <= ungrouped_arity) || !self.eat(TokenKind::Comma) {
                    break;
                }
            }
            if grouped {
                self.expect(
                    TokenKind::CloseParen,
                    "S1021",
                    "expected `)` after type arguments",
                );
            }
            base = self.node(SyntaxKind::AppliedType, start, self.position, args);
        }
        base
    }

    fn parse_block(&mut self) -> SyntaxNode {
        let start = self.position;
        self.expect(
            TokenKind::Newline,
            "S1023",
            "expected a newline before block body",
        );
        self.skip_newlines();
        let mut children = Vec::new();
        if self.eat(TokenKind::Indent) {
            self.block_depth += 1;
            self.skip_newlines();
            while !self.at(TokenKind::Dedent) && !self.at(TokenKind::Eof) {
                if self.at(TokenKind::Indent) {
                    self.error_here("S1001", "unexpected indentation inside a block");
                    self.bump();
                    self.recover_nested_block();
                } else if let Some(statement) = self.parse_statement() {
                    Self::append_statement(&mut children, statement);
                    self.finish_statement();
                }
                self.skip_newlines();
            }
            self.block_depth -= 1;
            self.expect(
                TokenKind::Dedent,
                "S1024",
                "expected the end of the indented block",
            );
        }
        self.node(SyntaxKind::Block, start, self.position, children)
    }

    fn finish_statement(&mut self) {
        if self.at(TokenKind::Newline) {
            self.bump();
        } else if self.position > 0
            && matches!(
                self.tokens[self.position - 1].kind,
                TokenKind::Newline | TokenKind::Dedent
            )
        {
            // Compound statements consume their body's final layout token.
        } else if !self.at(TokenKind::Dedent) && !self.at(TokenKind::Eof) {
            self.error_here("S1025", "unexpected content after statement");
            self.recover_line();
            if self.at(TokenKind::Newline) {
                self.bump();
            }
        }
    }

    fn binary_precedence(&self) -> Option<u8> {
        match self.text() {
            "or" => Some(1),
            "and" => Some(2),
            "is" => Some(3),
            "==" | "!=" | "<" | "<=" | ">" | ">=" => Some(4),
            "|" => Some(5),
            "^" => Some(6),
            "&" => Some(7),
            "<<" | ">>" => Some(8),
            "+" | "-" => Some(9),
            "*" | "/" | "%" => Some(10),
            _ => None,
        }
    }

    fn is_comparison(text: &str) -> bool {
        matches!(text, "==" | "!=" | "<" | "<=" | ">" | ">=")
    }
    fn require_expression(&mut self, context: &str) -> SyntaxNode {
        if self.at_expression_end() {
            self.error_here("S1019", format!("expected {context}"));
            self.node(SyntaxKind::Error, self.position, self.position, Vec::new())
        } else {
            self.parse_expression(0, true)
        }
    }

    fn reject_assignment_in_condition(&mut self) {
        if self.at(TokenKind::Assign) {
            self.error_here_with_help(
                "S1037",
                "assignment is not allowed in a condition",
                "use `==` for equality",
            );
            self.recover_line();
        }
    }

    fn reject_keyword_declaration_name(&mut self) {
        if is_reserved_declaration_name(self.text()) {
            self.error_here(
                "S1095",
                format!("`{}` is reserved and cannot be declared", self.text()),
            );
        }
    }

    fn parse_visibility(&mut self, children: &mut Vec<SyntaxNode>) {
        if matches!(self.text(), "public" | "private" | "protected") {
            children.push(self.leaf(SyntaxKind::Visibility));
            while matches!(self.text(), "public" | "private" | "protected") {
                self.error_here("S1029", "a declaration may have only one visibility");
                children.push(self.leaf(SyntaxKind::Visibility));
            }
        }
    }

    fn looks_like_binding(&self) -> bool {
        let mut offset = 0usize;
        let mut has_prefix = false;
        if matches!(
            self.peek_text(offset),
            Some("public" | "private" | "protected")
        ) {
            has_prefix = true;
            offset += 1;
        }
        while matches!(
            self.peek_text(offset),
            Some("global" | "constant" | "static")
        ) {
            has_prefix = true;
            offset += 1;
        }
        let bare_discard = self.peek_text(offset) == Some("_")
            && matches!(
                self.peek_kind(offset + 1),
                Some(TokenKind::Assign | TokenKind::Newline)
            );
        let bare_reserved = self
            .peek_text(offset)
            .is_some_and(is_reserved_declaration_name)
            && self.peek_kind(offset + 1) == Some(TokenKind::Assign)
            && (self.peek_text(offset) != Some("this")
                || self.block_depth <= self.class_body_depth);
        self.peek_kind(offset) == Some(TokenKind::Identifier)
            && (self.peek_text(offset) != Some("instance")
                || self.binding_initializer_before_call_marker(offset + 1))
            && !matches!(self.peek_text(offset + 1), Some("in" | "is" | "and" | "or"))
            && (bare_discard
                || bare_reserved
                || self.peek_kind(offset + 1) == Some(TokenKind::Identifier)
                || (self.peek_kind(offset + 1) == Some(TokenKind::OpenParen)
                    && self.grouped_binding_type_has_declaration_boundary(
                        offset + 1,
                        !matches!(
                            self.peek_text(offset),
                            Some("not" | "ref" | "move" | "await")
                        ),
                    ))
                || (has_prefix
                    && matches!(
                        self.peek_kind(offset + 1),
                        Some(TokenKind::Assign | TokenKind::Newline)
                    )))
    }

    fn binding_initializer_before_call_marker(&self, offset: usize) -> bool {
        // An explicit initializer still disambiguates a declaration whose attempted
        // name is reserved. Constructor arguments/fields follow `;`/`{`, so their
        // assignments must not turn an ordinary construction into a declaration.
        self.tokens[self.position + offset..]
            .iter()
            .take_while(|token| {
                !matches!(
                    token.kind,
                    TokenKind::Semicolon
                        | TokenKind::OpenBrace
                        | TokenKind::CloseBrace
                        | TokenKind::Newline
                        | TokenKind::Dedent
                        | TokenKind::Eof
                )
            })
            .any(|token| token.kind == TokenKind::Assign)
    }

    fn grouped_binding_type_has_declaration_boundary(
        &self,
        offset: usize,
        allow_uninitialized: bool,
    ) -> bool {
        // Parentheses alone are not evidence of a binding type: calls such as
        // `show(5)` can otherwise be consumed as grouped types before statement parsing.
        // A type-shaped group followed by a declaration boundary is valid in
        // every binding position, with or without an initializer.
        if !matches!(
            self.peek_kind(offset + 1),
            Some(TokenKind::Identifier | TokenKind::OpenParen)
        ) {
            return false;
        }
        let mut depth = 0usize;
        let mut cursor = offset;
        while let Some(kind) = self.peek_kind(cursor) {
            match kind {
                TokenKind::OpenParen => depth += 1,
                TokenKind::CloseParen => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        cursor += 1;
                        while self.peek_kind(cursor) == Some(TokenKind::Pipe)
                            && self.peek_kind(cursor + 1) == Some(TokenKind::Identifier)
                        {
                            cursor += 2;
                        }
                        // An initializer disambiguates even a prefix-word name;
                        // without one, `ref (value)` remains an expression.
                        return self.peek_kind(cursor) == Some(TokenKind::Assign)
                            || allow_uninitialized
                                && (matches!(
                                    self.peek_kind(cursor),
                                    Some(TokenKind::Newline | TokenKind::Dedent | TokenKind::Eof)
                                ) || self.peek_text(cursor) == Some("metadata"));
                    }
                }
                TokenKind::Newline | TokenKind::Eof => return false,
                _ => {}
            }
            cursor += 1;
        }
        false
    }

    fn looks_like_function_declaration(&self) -> bool {
        let mut offset = 0usize;
        if matches!(
            self.peek_text(offset),
            Some("public" | "private" | "protected")
        ) {
            offset += 1;
        }
        loop {
            match self.peek_text(offset) {
                Some("unsafe" | "static" | "mutable" | "consuming" | "async") => offset += 1,
                Some("throws") => {
                    offset += 1;
                    if self.peek_text(offset) != Some("function") {
                        offset += 1;
                    }
                }
                _ => break,
            }
        }
        self.peek_text(offset) == Some("function")
    }

    fn looks_like_anonymous_function(&self) -> bool {
        let mut offset = 0usize;
        while matches!(
            self.peek_text(offset),
            Some("mutable" | "consuming" | "async")
        ) {
            offset += 1;
        }
        self.peek_text(offset) == Some("function")
    }
    fn parenthesis_delimits_argument_list(&self) -> bool {
        if !self.at(TokenKind::OpenParen) {
            return false;
        }
        let mut depth = 0usize;
        for (offset, token) in self.tokens[self.position..].iter().enumerate() {
            match token.kind {
                TokenKind::OpenParen => depth += 1,
                TokenKind::CloseParen => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return self.peek_kind(offset + 1).is_none_or(|kind| {
                            matches!(
                                kind,
                                TokenKind::Newline
                                    | TokenKind::Dedent
                                    | TokenKind::Eof
                                    | TokenKind::CloseParen
                                    | TokenKind::CloseBracket
                                    | TokenKind::CloseBrace
                            )
                        });
                    }
                }
                _ => {}
            }
        }
        true
    }

    fn line_has_semicolons(&self, count: usize) -> bool {
        let mut depth = 0usize;
        let mut semicolons = 0usize;
        for token in self.tokens[self.position..]
            .iter()
            .take_while(|token| token.kind != TokenKind::Newline)
        {
            match token.kind {
                TokenKind::OpenParen | TokenKind::OpenBracket | TokenKind::OpenBrace => depth += 1,
                TokenKind::CloseParen | TokenKind::CloseBracket | TokenKind::CloseBrace => {
                    depth = depth.saturating_sub(1);
                }
                TokenKind::Semicolon if depth == 0 => semicolons += 1,
                _ => {}
            }
        }
        semicolons >= count
    }
    fn recover_line(&mut self) {
        while !self.at_line_end() {
            self.bump();
        }
    }
    fn recover_expression(&mut self) {
        while !self.at_expression_end() {
            self.bump();
        }
    }
    fn recover_to_comma_or_text(&mut self, text: &str) {
        while !self.at(TokenKind::Comma) && !self.at_text(text) && !self.at_line_end() {
            self.bump();
        }
    }
    fn recover_nested_block(&mut self) {
        let mut depth = 1usize;
        while depth > 0 && !self.at(TokenKind::Eof) {
            match self.current().kind {
                TokenKind::Indent => depth += 1,
                TokenKind::Dedent => depth -= 1,
                _ => {}
            }
            self.bump();
        }
    }
    fn skip_newlines(&mut self) {
        while self.at(TokenKind::Newline) {
            self.bump();
        }
    }
    fn at_line_end(&self) -> bool {
        matches!(
            self.current().kind,
            TokenKind::Newline | TokenKind::Dedent | TokenKind::Eof
        )
    }
    fn at_expression_end(&self) -> bool {
        self.at_line_end()
            || matches!(
                self.current().kind,
                TokenKind::Comma
                    | TokenKind::CloseParen
                    | TokenKind::CloseBracket
                    | TokenKind::OpenBrace
                    | TokenKind::CloseBrace
                    | TokenKind::InterpolationClose
                    | TokenKind::RenderingSelector
                    | TokenKind::StringEnd
            )
    }
    fn at(&self, kind: TokenKind) -> bool {
        self.current().kind == kind
    }
    fn at_ellipsis(&self) -> bool {
        self.at(TokenKind::Dot)
            && self.peek_kind(1) == Some(TokenKind::Dot)
            && self.peek_kind(2) == Some(TokenKind::Dot)
    }
    fn at_text(&self, text: &str) -> bool {
        self.text() == text
    }
    fn text(&self) -> &str {
        &self.current().text
    }
    fn peek_kind(&self, offset: usize) -> Option<TokenKind> {
        self.tokens
            .get(self.position + offset)
            .map(|token| token.kind)
    }
    fn peek_text(&self, offset: usize) -> Option<&str> {
        self.tokens
            .get(self.position + offset)
            .map(|token| token.text.as_str())
    }
    fn type_starts_at(&self, offset: usize) -> bool {
        matches!(
            self.peek_kind(offset),
            Some(TokenKind::Identifier | TokenKind::OpenParen)
        )
    }
    fn current(&self) -> &Token {
        &self.tokens[self.position.min(self.tokens.len() - 1)]
    }
    fn bump(&mut self) {
        if self.at(TokenKind::Documentation) {
            self.reject_detached_documentation(Some(self.current().span));
        }
        if !self.at(TokenKind::Eof) {
            self.position += 1;
        }
    }
    fn eat(&mut self, kind: TokenKind) -> bool {
        if self.at(kind) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn eat_text(&mut self, text: &str) -> bool {
        if self.at_text(text) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, kind: TokenKind, code: &'static str, message: &str) {
        if !self.eat(kind) {
            self.error_here(code, message);
        }
    }
    fn expect_text(&mut self, text: &str, code: &'static str, message: &str) {
        if !self.eat_text(text) {
            self.error_here(code, message);
        }
    }
    fn error_here(&mut self, code: &'static str, message: impl Into<String>) {
        self.diagnostics
            .push(Diagnostic::error(code, message, self.current().span));
    }

    fn error_here_with_help(
        &mut self,
        code: &'static str,
        message: impl Into<String>,
        help: impl Into<String>,
    ) {
        self.diagnostics
            .push(Diagnostic::error(code, message, self.current().span).with_help(help));
    }
    fn error_at(&mut self, index: usize, code: &'static str, message: impl Into<String>) {
        let span = self
            .tokens
            .get(index)
            .map_or(self.current().span, |token| token.span);
        self.diagnostics
            .push(Diagnostic::error(code, message, span));
    }
    fn leaf(&mut self, kind: SyntaxKind) -> SyntaxNode {
        let start = self.position;
        self.bump();
        self.node(kind, start, self.position, Vec::new())
    }
    fn node(
        &self,
        kind: SyntaxKind,
        start: usize,
        end: usize,
        children: Vec<SyntaxNode>,
    ) -> SyntaxNode {
        let span = if start < end {
            Span::new(
                self.source.id(),
                self.tokens[start].span.start,
                self.tokens[end - 1].span.end,
            )
        } else {
            let offset = self.current().span.start;
            Span::new(self.source.id(), offset, offset)
        };
        SyntaxNode::new(kind, span, start..end, children)
    }
}
