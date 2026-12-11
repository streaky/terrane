use super::Parser;
use crate::syntax::{Documentation, SyntaxNode};
use crate::{Diagnostic, Span};
use terrane_lexer::tokens::TokenKind;
use terrane_lexer::{DOCUMENTATION_OPENER, DocumentationIndent};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DeclarationPrefix {
    Statement,
    Parameter,
    Variant,
}

impl Parser<'_> {
    pub(super) fn parse_declaration_prefix(
        &mut self,
        site: DeclarationPrefix,
    ) -> (Vec<SyntaxNode>, Option<Span>) {
        let mut annotations = Vec::new();
        let mut documentation = None;
        loop {
            if self.at(TokenKind::DocumentationRecovery) {
                self.bump();
                self.skip_newlines();
                documentation = None;
                continue;
            }
            let raw = self.at(TokenKind::Documentation);
            let end = if raw {
                let span = self.current().span;
                self.position += 1;
                if documentation.is_some() {
                    self.diagnostics.push(
                        Diagnostic::error("S1124", "duplicate declaration documentation", span)
                            .with_help("Combine the documentation into a single `@[doc; …]`."),
                    );
                } else {
                    documentation = Some(span);
                }
                self.skip_newlines();
                span.end
            } else if site != DeclarationPrefix::Variant && self.at_text("@") {
                let annotation = self.parse_annotation();
                let end = annotation.span.end;
                annotations.push(annotation);
                if site == DeclarationPrefix::Statement {
                    self.expect(
                        TokenKind::Newline,
                        "S1100",
                        "declaration annotations require a following declaration on a new line",
                    );
                    self.skip_newlines();
                }
                end
            } else {
                break;
            };
            if documentation.is_some()
                && !contiguous(&self.source.text()[end..self.current().span.start], raw)
            {
                self.reject_detached_documentation(documentation.take());
            }
        }
        (annotations, documentation)
    }

    pub(super) fn reject_detached_documentation(&mut self, span: Option<Span>) {
        if let Some(span) = span {
            self.diagnostics.push(
                Diagnostic::error("S1124", "documentation is not attached to a declaration", span)
                    .with_help("Put documentation directly before a declaration or its annotations, with no blank or comment lines between them."),
            );
        }
    }

    pub(super) fn reject_statement_documentation(&mut self, span: Option<Span>) {
        if let Some(span) = span {
            self.diagnostics.push(
                Diagnostic::error(
                    "S1124",
                    "this statement cannot carry declaration documentation",
                    span,
                )
                .with_help("Use a regular comment here, or move `@[doc; …]` to a documentable declaration such as a named function or typed binding."),
            );
        }
    }

    pub(super) fn set_documentation(&self, declaration: &mut SyntaxNode, span: Option<Span>) {
        declaration.documentation =
            span.map(|span| Box::new(normalize(&self.source.text()[span.start..span.end], span)));
    }
}

fn contiguous(gap: &str, documentation_line: bool) -> bool {
    let newlines = gap.bytes().filter(|byte| *byte == b'\n').count();
    newlines <= 1
        && (!documentation_line || newlines == 1)
        && gap.bytes().all(|byte| byte.is_ascii_whitespace())
}

fn normalize(raw: &str, span: Span) -> Documentation {
    let after_opener = &raw[DOCUMENTATION_OPENER.len()..];
    if let Some((opener_tail, rest)) = after_opener.split_once('\n') {
        let body_start = DOCUMENTATION_OPENER.len() + opener_tail.len() + 1;
        let (body, closer) = rest.rsplit_once('\n').map_or(("", rest), |(body, closer)| {
            (body.strip_suffix('\r').unwrap_or(body), closer)
        });
        let indent = DocumentationIndent::new(&closer[..closer.len() - 1]);
        let mut text = String::with_capacity(body.len());
        for raw_line in body.split_inclusive('\n') {
            let (line, newline) = raw_line.strip_suffix('\n').map_or((raw_line, ""), |line| {
                (line.strip_suffix('\r').unwrap_or(line), "\n")
            });
            text.push_str(
                if line
                    .trim_end_matches('\r')
                    .trim_matches([' ', '\t'])
                    .is_empty()
                {
                    line
                } else {
                    indent
                        .strip_body(line)
                        .expect("validated documentation body prefix")
                },
            );
            text.push_str(newline);
        }
        Documentation {
            text,
            body_span: Span::new(
                span.file,
                span.start + body_start,
                span.start + body_start + body.len(),
            ),
        }
    } else {
        let body = &after_opener[..after_opener.len() - 1];
        let text = body.strip_prefix(' ').unwrap_or(body);
        Documentation {
            text: text.to_owned(),
            body_span: Span::new(span.file, span.end - 1 - text.len(), span.end - 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::lexer::lex_recovering;
    use crate::parser::{ParseOutput, parse};
    use crate::syntax::{SyntaxKind, SyntaxNode};
    use crate::{SourceFile, Span};
    use terrane_lexer::tokens::TokenKind;

    fn parse_text(text: &str) -> ParseOutput {
        let source = SourceFile::new(1, "documentation.trn".into(), text.to_owned());
        let lexed = lex_recovering(&source);
        let mut parsed = parse(&source, lexed.lexed);
        parsed.diagnostics.extend(lexed.diagnostics);
        parsed
    }

    fn slice(text: &str, span: Span) -> &str {
        assert_eq!(span.file, 1);
        &text[span.start..span.end]
    }

    fn collect<'a>(node: &'a SyntaxNode, docs: &mut Vec<(SyntaxKind, &'a str)>) {
        docs.extend(node.documentation().map(|doc| (node.kind, doc)));
        for child in &node.children {
            collect(child, docs);
        }
    }

    #[test]
    fn inline_text_is_opaque_and_preserves_whitespace() {
        let text = "@[doc;  # [text](link) /** { \" λ  ] \t\nfunction main;\n    return\n";
        let parsed = parse_text(text);
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let function = &parsed.tree.root.children[0];
        let expected = " # [text](link) /** { \" λ  ";
        assert_eq!(function.documentation(), Some(expected));
        assert_eq!(
            slice(text, function.documentation_span().unwrap()),
            expected
        );
        assert_eq!(function.annotations().count(), 0);
        let raw = parsed
            .tree
            .lexed
            .tokens
            .iter()
            .find(|token| token.kind == TokenKind::Documentation)
            .unwrap();
        assert_eq!(slice(text, raw.span), format!("@[doc; {expected}]"));
    }

    #[test]
    fn block_preserves_extra_layout_and_raw_line_endings() {
        let text = "class example\r\n    @[doc; \t\r\n\r\n        Summary.  \r\n \t\r\n            [code]\r\n        ]\r\n\r\n    ] \t\r\n    field int\r\n";
        let parsed = parse_text(text);
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let field = &parsed.tree.root.children[0]
            .children
            .last()
            .unwrap()
            .children[0];
        assert_eq!(
            field.documentation(),
            Some("\nSummary.  \n \t\n    [code]\n]\n")
        );
        assert_eq!(
            slice(text, field.documentation_span().unwrap()),
            "\r\n        Summary.  \r\n \t\r\n            [code]\r\n        ]\r\n",
        );
    }

    #[test]
    fn tab_documentation_preserves_markdown_indent() {
        let text = concat!(
            "@[doc;\n    Root spaces.\n\tRoot tab.\n]\n",
            "class example\n",
            "\t@[doc;\n\t\tField.  \n \t\n\t\t    [code]\n\t\t]\n\t]\n",
            "\tfield int\n",
        );
        let parsed = parse_text(text);
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let class = &parsed.tree.root.children[0];
        assert_eq!(class.documentation(), Some("Root spaces.\nRoot tab."));
        let field = &class.children.last().unwrap().children[0];
        assert_eq!(field.documentation(), Some("Field.  \n \t\n    [code]\n]"));
        assert_eq!(
            slice(text, field.documentation_span().unwrap()),
            "\t\tField.  \n \t\n\t\t    [code]\n\t\t]",
        );
    }

    #[test]
    fn tab_docs_reject_space_body_prefix() {
        let text = "class example\n\t@[doc;\n\t    Not a tab prefix.\n\t]\n\tfield int\n";
        let parsed = parse_text(text);
        assert_eq!(parsed.diagnostics.len(), 1, "{:?}", parsed.diagnostics);
        let diagnostic = &parsed.diagnostics[0];
        assert_eq!(diagnostic.code, "L0016");
        assert_eq!(slice(text, diagnostic.primary.unwrap()), "\t    ");
        assert!(diagnostic.help.as_deref().unwrap().contains("one tab"));
        let field = &parsed.tree.root.children[0]
            .children
            .last()
            .unwrap()
            .children[0];
        assert_eq!(field.kind, SyntaxKind::Binding);
        assert_eq!(field.documentation(), None);
    }

    #[test]
    fn docs_before_nondocumentable_statements() {
        for statement in [
            "value = 1\n",
            "add = function int;\n    return 1\n",
            "return\n",
        ] {
            let text = format!("@[doc; text]\n{statement}function kept;\n    return\n");
            let parsed = parse_text(&text);
            assert_eq!(parsed.diagnostics.len(), 1, "{:?}", parsed.diagnostics);
            let diagnostic = &parsed.diagnostics[0];
            assert_eq!(diagnostic.code, "S1124");
            assert_eq!(slice(&text, diagnostic.primary.unwrap()), "@[doc; text]");
            assert!(diagnostic.message.contains("this statement cannot carry"));
            assert!(
                diagnostic
                    .help
                    .as_deref()
                    .unwrap()
                    .contains("regular comment")
            );
            let kept = parsed.tree.root.children.last().unwrap();
            assert_eq!(kept.kind, SyntaxKind::FunctionDeclaration);
            assert_eq!(kept.documentation(), None);
        }
    }

    #[test]
    fn declaration_sites() {
        let text = concat!(
            "@[doc; global binding]\namount int = 1\n",
            "@[doc; class]\nclass example\n",
            "    @[doc; field]\n    field int\n",
            "    @[doc; method]\n    function method int; (\n",
            "        @[test;]\n        @[doc;\n            parameter\n        ]\n        limit int,\n    )\n",
            "        @[doc; local binding]\n        tmp int = limit\n        return tmp\n",
            "@[doc; interface]\ninterface example-interface\n",
            "    @[doc; associated type]\n    associated type item\n",
            "@[doc; trait]\ntrait example-trait\n",
            "@[doc; enum]\nenum choice\n    @[doc; variant]\n    first\n",
            "@[doc; function]\n@[test;]\nfunction main;\n    return\n",
        );
        let parsed = parse_text(text);
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let mut docs = Vec::new();
        collect(&parsed.tree.root, &mut docs);
        assert_eq!(
            docs,
            [
                (SyntaxKind::Binding, "global binding"),
                (SyntaxKind::ClassDeclaration, "class"),
                (SyntaxKind::Binding, "field"),
                (SyntaxKind::FunctionDeclaration, "method"),
                (SyntaxKind::Parameter, "parameter"),
                (SyntaxKind::Binding, "local binding"),
                (SyntaxKind::InterfaceDeclaration, "interface"),
                (SyntaxKind::AssociatedTypeDeclaration, "associated type"),
                (SyntaxKind::TraitDeclaration, "trait"),
                (SyntaxKind::EnumDeclaration, "enum"),
                (SyntaxKind::EnumVariant, "variant"),
                (SyntaxKind::FunctionDeclaration, "function"),
            ],
        );
    }

    #[test]
    fn old_doc_delimiters_are_ordinary_comments() {
        let parsed = parse_text("/// line\n/** block */\nfunction main;\n    return\n");
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        assert_eq!(parsed.tree.root.children[0].documentation(), None);
    }

    #[test]
    fn detached_and_duplicate_docs_recover() {
        for separator in ["\n", "# comment\n", "// comment\n", "/* comment */\n"] {
            let text = format!("@[doc; detached]\n{separator}function main;\n    return\n");
            let parsed = parse_text(&text);
            assert_eq!(
                parsed.diagnostics.len(),
                1,
                "{text}: {:?}",
                parsed.diagnostics
            );
            let diagnostic = &parsed.diagnostics[0];
            assert_eq!(diagnostic.code, "S1124");
            assert_eq!(
                slice(&text, diagnostic.primary.unwrap()),
                "@[doc; detached]"
            );
            assert_eq!(
                parsed.tree.root.children.last().unwrap().documentation(),
                None
            );
        }
        let text = "@[doc; first]\n@[tag;]\n@[doc; second]\nfunction main;\n    return\n";
        let parsed = parse_text(text);
        assert_eq!(parsed.diagnostics.len(), 1, "{:?}", parsed.diagnostics);
        let diagnostic = &parsed.diagnostics[0];
        assert_eq!(diagnostic.code, "S1124");
        assert_eq!(slice(text, diagnostic.primary.unwrap()), "@[doc; second]");
        assert_eq!(parsed.tree.root.children[0].documentation(), Some("first"));
        assert_eq!(parsed.tree.root.children[0].annotations().count(), 1);
    }

    #[test]
    fn detached_at_layout_boundaries() {
        for text in [
            "@[doc; detached]",
            "class example\n    @[doc; detached]\nfunction main;\n    return\n",
            "enum choice\n    @[doc; detached]\nfunction main;\n    return\n",
            "function main; (\n    @[doc; detached]\n)\n    return\n",
        ] {
            let parsed = parse_text(text);
            assert_eq!(
                parsed.diagnostics.len(),
                1,
                "{text}: {:?}",
                parsed.diagnostics
            );
            let diagnostic = &parsed.diagnostics[0];
            assert_eq!(diagnostic.code, "S1124");
            assert_eq!(slice(text, diagnostic.primary.unwrap()), "@[doc; detached]");
        }
    }

    #[test]
    fn malformed_blocks_preserve_following_code() {
        for (prefix, primary) in [
            ("@[doc; missing\n", "@[doc;"),
            ("@[doc; text] trailing\n", "@[doc;"),
            ("@[doc;\n    missing closer\n", "@[doc;"),
            ("@[doc;\n  underindented\n]\n", "  "),
            ("@[doc;\n    valid body\n] following\n", " following"),
            ("@[doc;\n    valid body\n  ]\n", "  ]"),
        ] {
            let text = format!("{prefix}function kept;\n    return\n");
            let parsed = parse_text(&text);
            assert_eq!(
                parsed.diagnostics.len(),
                1,
                "{text}: {:?}",
                parsed.diagnostics
            );
            let diagnostic = &parsed.diagnostics[0];
            assert_eq!(diagnostic.code, "L0016");
            assert_eq!(slice(&text, diagnostic.primary.unwrap()), primary);
            assert!(diagnostic.help.is_some());
            let raw = parsed
                .tree
                .lexed
                .tokens
                .iter()
                .find(|token| token.kind == TokenKind::DocumentationRecovery)
                .unwrap();
            assert_eq!(slice(&text, raw.span), prefix.trim_end_matches('\n'));
            let declaration = &parsed.tree.root.children[0];
            assert_eq!(declaration.kind, SyntaxKind::FunctionDeclaration);
            assert_eq!(declaration.documentation(), None);
        }
    }

    #[test]
    fn empty_body_has_a_precise_span() {
        for prefix in ["@[doc; ]\n", "@[doc;\n]\n"] {
            let text = format!("{prefix}function main;\n    return\n");
            let parsed = parse_text(&text);
            assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
            let declaration = &parsed.tree.root.children[0];
            assert_eq!(declaration.documentation(), Some(""));
            let body = declaration.documentation_span().unwrap();
            assert_eq!(body.start, text.find(']').unwrap());
            assert_eq!(body.start, body.end);
        }
    }

    #[test]
    fn malformed_annotation_args_and_targets_diagnose() {
        for source in [
            "@[tag]\nfunction main;\n    return\n",
            "@[tag; name = 'x', 1]\nfunction main;\n    return\n",
            "function main;\n    @[tag;]\n    return\n",
        ] {
            let parsed = parse_text(source);
            assert!(
                parsed
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == "S1100"),
                "{source}"
            );
        }
    }
}
