use crate::Span;
use crate::tokens::{Attachment, LexedSource, Token, TokenKind};

pub(super) mod documentation;
mod layout;
mod line;
pub(super) mod strings;

use documentation::{DOCUMENTATION_OPENER, scan_documentation};
use layout::{
    BlockLayout, callable_header, check_indent, emit_indentation, indentation_len,
    opens_parameter_list, sync_block_layouts,
};
use line::{LineContext, code_after_comments, extend_token, lex_line, push_token, push_whitespace};

/// The token stream and diagnostics produced by a recovering lexical scan.
#[derive(Clone, Debug)]
pub struct LexOutput {
    pub lexed: LexedSource,
    pub diagnostics: Vec<LexDiagnostic>,
}

/// A lexical error and its source location.
#[derive(Clone, Debug)]
pub struct LexDiagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
    pub help: Option<String>,
}

impl LexDiagnostic {
    fn error(code: &'static str, message: impl Into<String>, span: Span) -> Self {
        Self {
            code,
            message: message.into(),
            span,
            help: None,
        }
    }

    fn with_help(mut self, help: &str) -> Self {
        self.help = Some(help.into());
        self
    }
}

struct Diagnostics(Option<Vec<LexDiagnostic>>);

impl Diagnostics {
    fn push(&mut self, diagnostic: impl FnOnce() -> LexDiagnostic) {
        if let Some(output) = &mut self.0 {
            output.push(diagnostic());
        }
    }
}

struct Source<'a> {
    id: u32,
    text: &'a str,
    capture: bool,
}

impl<'a> Source<'a> {
    fn spelling(&self, token: &Token) -> &'a str {
        &self.text[token.span.start..token.span.end]
    }
}

/// Only a completed, explicitly grouped `with` initializer may precede a
/// parenthesized statement region. Ordinary parentheses retain expression layout.
#[derive(Default)]
enum WithLayout {
    #[default]
    None,
    Modifiers,
    Initializer,
    Grouped(usize),
    Complete,
}

#[derive(Clone, Copy)]
struct ParenLayout {
    baseline: usize,
    indent_depth: usize,
    active: bool,
    function_header: bool,
    call_line_indent: Option<usize>,
    previous_line_indent: usize,
    implicit_baseline: bool,
}

/// Tokenizes source while retaining useful tokens when diagnostics are present.
#[must_use]
pub fn lex_recovering(id: u32, text: &str) -> LexOutput {
    scan(
        &Source {
            id,
            text,
            capture: true,
        },
        None,
        |_| true,
    )
}

/// Lexical state at the end of one physical body line.
pub struct BodyLine {
    /// The entire line is payload of a block string or an indented Rust block.
    pub verbatim: bool,
    /// A Terrane block comment is still open at the end of this line.
    pub in_comment: bool,
    /// Zero-based byte column if the still-open comment began on this line.
    pub comment_start: Option<usize>,
}

/// Scans opaque function-body text without parsing declarations or documentation.
/// The visitor stops the scan by returning `false`. An inherited block comment
/// (started outside this text) has no local opening column.
pub fn scan_body(text: &str, in_comment: bool, visit: impl FnMut(BodyLine) -> bool) {
    scan(
        &Source {
            id: 0,
            text,
            capture: false,
        },
        in_comment.then_some(usize::MAX),
        visit,
    );
}

#[expect(
    clippy::too_many_lines,
    reason = "top-level lexer state transitions remain visible"
)]
fn scan(
    source: &Source<'_>,
    mut block_comment_start: Option<usize>,
    mut visit: impl FnMut(BodyLine) -> bool,
) -> LexOutput {
    let text = source.text;
    let mut tokens = Vec::new();
    let mut trivia = Vec::new();
    let mut diagnostics = Diagnostics(source.capture.then(Vec::new));
    let mut logical_lines = Vec::new();
    let mut offset = 0;
    let mut block_string: Option<(usize, usize, Option<&[u8]>)> = None;
    let mut rust_block: Option<(usize, Option<usize>)> = None;
    let mut block_terminator: Option<(usize, usize)> = None;
    let mut indent_style = None;
    let mut indent_stack = vec![0];
    let mut block_layouts = vec![BlockLayout::Statement];
    let mut parenthesis_depth = 0usize;
    let mut with_layout = WithLayout::default();
    let mut parenthesis_kinds = Vec::new();
    let mut layout_parens = Vec::<ParenLayout>::new();
    let mut pending_layout_newline = None;
    // A field-operation block restores statement layout even inside an
    // otherwise layout-free parenthesized argument list.
    let mut brace_parentheses = Vec::new();
    let mut lines = text.split_inclusive('\n').peekable();
    while let Some(mut raw) = lines.next() {
        let mut line = raw.trim_end_matches(['\n', '\r']);
        if source.capture {
            logical_lines.push((offset, line.to_owned()));
        }
        let indent = indentation_len(line);
        let in_rust_block = match &mut rust_block {
            Some((marker_indent, token_index))
                if line.trim().is_empty() || indent > *marker_indent =>
            {
                if let Some(index) = *token_index {
                    extend_token(source, &mut tokens[index], offset + raw.len());
                } else if !line.trim().is_empty() {
                    check_indent(
                        source,
                        offset,
                        &line.as_bytes()[..indent],
                        &mut indent_style,
                        &mut diagnostics,
                    );
                    emit_indentation(
                        source,
                        offset,
                        indent,
                        &mut indent_stack,
                        &mut tokens,
                        &mut diagnostics,
                    );
                    push_token(
                        source,
                        &mut tokens,
                        TokenKind::RawRust,
                        offset + indent,
                        offset + raw.len(),
                        Attachment::Detached,
                    );
                    *token_index = Some(tokens.len() - 1);
                }
                true
            }
            Some(_) => {
                rust_block = None;
                false
            }
            None => false,
        };
        if in_rust_block {
            if !source.capture && !visit(body_line(true, offset, line, block_comment_start)) {
                break;
            }
            offset += raw.len();
            continue;
        }
        let in_block_string = match &mut block_string {
            Some((_, token_index, _)) if line.trim().is_empty() => {
                extend_token(source, &mut tokens[*token_index], offset + line.len());
                true
            }
            Some((marker_indent, token_index, prefix @ None)) if indent > *marker_indent => {
                *prefix = Some(&line.as_bytes()[..indent]);
                extend_token(source, &mut tokens[*token_index], offset + line.len());
                check_indent(
                    source,
                    offset,
                    &line.as_bytes()[..indent],
                    &mut indent_style,
                    &mut diagnostics,
                );
                true
            }
            Some((_, token_index, Some(prefix))) if line.as_bytes().starts_with(prefix) => {
                extend_token(source, &mut tokens[*token_index], offset + line.len());
                check_indent(
                    source,
                    offset,
                    &line.as_bytes()[..indent],
                    &mut indent_style,
                    &mut diagnostics,
                );
                true
            }
            Some(_) => {
                block_string = None;
                false
            }
            None => false,
        };
        if !in_block_string {
            let documentation = if source.capture
                && block_comment_start.is_none()
                && line[indent..].starts_with(DOCUMENTATION_OPENER)
            {
                Some(scan_documentation(
                    source,
                    offset,
                    raw,
                    &mut lines,
                    &mut logical_lines,
                    &mut diagnostics,
                ))
            } else {
                None
            };
            let mut argument_boundary = false;
            if parenthesis_depth == 0
                && let Some((start, end)) = block_terminator.take()
            {
                push_token(
                    source,
                    &mut tokens,
                    TokenKind::Newline,
                    start,
                    end,
                    Attachment::Detached,
                );
            }
            if parenthesis_depth == 0
                && let Some(code) = code_after_comments(line, indent, block_comment_start.is_some())
            {
                let preceding_tokens = tokens.len();
                check_indent(
                    source,
                    offset,
                    &line.as_bytes()[..indent],
                    &mut indent_style,
                    &mut diagnostics,
                );
                emit_indentation(
                    source,
                    offset,
                    indent,
                    &mut indent_stack,
                    &mut tokens,
                    &mut diagnostics,
                );
                argument_boundary = sync_block_layouts(
                    source,
                    &tokens[..preceding_tokens],
                    code,
                    indent_stack.len(),
                    &mut block_layouts,
                );
            } else if parenthesis_depth > 0
                && let Some(code) = code_after_comments(line, indent, block_comment_start.is_some())
                && let Some(scope) = layout_parens.last_mut()
            {
                let begins_chain = code.starts_with('.') && indent > scope.previous_line_indent;
                let follows_call = scope.call_line_indent.is_some_and(|level| indent > level);
                if !scope.active
                    && !scope.function_header
                    && indent > scope.baseline
                    && (begins_chain || follows_call)
                {
                    scope.active = true;
                    scope.baseline = scope.previous_line_indent;
                    if indent_stack
                        .last()
                        .is_some_and(|level| *level < scope.baseline)
                    {
                        indent_stack.push(scope.baseline);
                        block_layouts.extend(block_layouts.last().copied());
                        scope.implicit_baseline = true;
                    }
                }
                scope.call_line_indent = None;
                scope.previous_line_indent = indent;
                if scope.active {
                    if let Some((start, end)) = pending_layout_newline.take() {
                        push_token(
                            source,
                            &mut tokens,
                            TokenKind::Newline,
                            start,
                            end,
                            Attachment::Detached,
                        );
                    }
                    if !code.starts_with(')') {
                        let preceding_tokens = tokens.len();
                        check_indent(
                            source,
                            offset,
                            &line.as_bytes()[..indent],
                            &mut indent_style,
                            &mut diagnostics,
                        );
                        emit_indentation(
                            source,
                            offset,
                            indent,
                            &mut indent_stack,
                            &mut tokens,
                            &mut diagnostics,
                        );
                        argument_boundary = sync_block_layouts(
                            source,
                            &tokens[..preceding_tokens],
                            code,
                            indent_stack.len(),
                            &mut block_layouts,
                        );
                    }
                }
            }
            let token_count = tokens.len();
            if let Some(scan) = documentation {
                let end = offset
                    + scan.consumed
                    + scan
                        .last_line
                        .trim_end_matches(['\n', '\r', ' ', '\t'])
                        .len();
                push_whitespace(source, &mut trivia, offset, offset + indent);
                push_token(
                    source,
                    &mut tokens,
                    if scan.valid {
                        TokenKind::Documentation
                    } else {
                        TokenKind::DocumentationRecovery
                    },
                    offset + indent,
                    end,
                    Attachment::Detached,
                );
                offset += scan.consumed;
                raw = scan.last_line;
                line = raw.trim_end_matches(['\n', '\r']);
                push_whitespace(source, &mut trivia, end, offset + line.len());
            } else {
                lex_line(
                    source,
                    LineContext {
                        text: line,
                        base: offset,
                        argument: block_layouts.last().is_some_and(|mode| mode.argument()),
                        argument_boundary,
                        interpolation_depth: 0,
                    },
                    &mut tokens,
                    &mut trivia,
                    &mut diagnostics,
                    &mut block_comment_start,
                );
            }
            let mut index = token_count;
            while index < tokens.len() {
                if index == token_count
                    && parenthesis_depth == 0
                    && source.spelling(&tokens[index]) == "with"
                {
                    with_layout = WithLayout::Modifiers;
                }
                match tokens[index].kind {
                    TokenKind::OpenBrace => {
                        brace_parentheses.push((
                            parenthesis_depth,
                            std::mem::take(&mut with_layout),
                            indent_stack.len(),
                        ));
                        parenthesis_depth = 0;
                    }
                    TokenKind::CloseBrace => {
                        if let Some((depth, layout, indentation)) = brace_parentheses.pop() {
                            // A brace also closes its layout levels when it shares
                            // the last field's line. Do not leak a later Dedent into
                            // the enclosing function or parenthesized expression.
                            while indent_stack.len() > indentation {
                                indent_stack.pop();
                                block_layouts.pop();
                                let position = tokens[index].span.start;
                                tokens.insert(
                                    index,
                                    Token {
                                        kind: TokenKind::Dedent,
                                        span: Span::new(source.id, position, position),
                                        text: String::new(),
                                        attachment: Attachment::Detached,
                                    },
                                );
                                index += 1;
                            }
                            parenthesis_depth = depth;
                            with_layout = layout;
                        }
                    }
                    TokenKind::Semicolon if parenthesis_depth > 0 => {
                        if let Some(scope) = layout_parens.last_mut() {
                            scope.call_line_indent = Some(indent);
                        }
                    }
                    TokenKind::Assign if parenthesis_depth == 0 => {
                        if matches!(with_layout, WithLayout::Modifiers) {
                            with_layout = WithLayout::Initializer;
                        }
                    }
                    TokenKind::OpenParen => {
                        let region =
                            parenthesis_depth == 0 && matches!(with_layout, WithLayout::Complete);
                        parenthesis_kinds.push(region);
                        if region {
                            with_layout = WithLayout::None;
                        } else {
                            parenthesis_depth += 1;
                            layout_parens.push(ParenLayout {
                                baseline: indent,
                                indent_depth: indent_stack.len(),
                                active: false,
                                call_line_indent: None,
                                previous_line_indent: indent,
                                implicit_baseline: false,
                                function_header: opens_parameter_list(source, &tokens[..index]),
                            });
                            if matches!(with_layout, WithLayout::Initializer) {
                                with_layout = WithLayout::Grouped(parenthesis_depth);
                            }
                        }
                    }
                    TokenKind::CloseParen => {
                        if !parenthesis_kinds.pop().unwrap_or(false) {
                            if let Some(scope) = layout_parens.pop() {
                                let floor =
                                    scope.indent_depth + usize::from(scope.implicit_baseline);
                                while indent_stack.len() > floor {
                                    indent_stack.pop();
                                    block_layouts.pop();
                                    let position = tokens[index].span.start;
                                    tokens.insert(
                                        index,
                                        Token {
                                            kind: TokenKind::Dedent,
                                            span: Span::new(source.id, position, position),
                                            text: String::new(),
                                            attachment: Attachment::Detached,
                                        },
                                    );
                                    index += 1;
                                }
                                if scope.implicit_baseline
                                    && indent_stack.len() > scope.indent_depth
                                {
                                    indent_stack.pop();
                                    block_layouts.pop();
                                }
                            }
                            if matches!(with_layout, WithLayout::Grouped(depth) if depth == parenthesis_depth)
                            {
                                with_layout = WithLayout::Complete;
                            }
                            parenthesis_depth = parenthesis_depth.saturating_sub(1);
                        }
                    }
                    _ if matches!(with_layout, WithLayout::Initializer | WithLayout::Complete) => {
                        with_layout = WithLayout::None;
                    }
                    _ => {}
                }
                index += 1;
            }
            if tokens
                .last()
                .is_none_or(|token| token.kind != TokenKind::Semicolon)
                && let Some(scope) = layout_parens.last_mut()
                && scope.call_line_indent.is_some()
                && !callable_header(source, &tokens)
            {
                scope.call_line_indent = None;
            }
            if let Some(relative_index) = tokens[token_count..]
                .iter()
                .position(|token| token.kind == TokenKind::BlockString)
            {
                block_string = Some((indent, token_count + relative_index, None));
            }
            if is_rust_block_marker(source, &tokens[token_count..]) {
                rust_block = Some((indent, None));
            }
        }
        if raw.ends_with('\n') {
            if parenthesis_depth == 0 {
                if block_string.is_some() {
                    block_terminator = Some((offset + line.len(), offset + raw.len()));
                } else {
                    push_token(
                        source,
                        &mut tokens,
                        TokenKind::Newline,
                        offset + line.len(),
                        offset + raw.len(),
                        Attachment::Detached,
                    );
                }
                with_layout = WithLayout::None;
            } else {
                pending_layout_newline = Some((offset + line.len(), offset + raw.len()));
            }
        }
        if !source.capture
            && !visit(body_line(
                in_block_string,
                offset,
                line,
                block_comment_start,
            ))
        {
            break;
        }
        offset += raw.len();
    }
    if !source.capture {
        return LexOutput {
            lexed: LexedSource {
                tokens: Vec::new(),
                trivia,
                logical_lines,
            },
            diagnostics: Vec::new(),
        };
    }
    if let Some((start, end)) = block_terminator.filter(|_| parenthesis_depth == 0) {
        push_token(
            source,
            &mut tokens,
            TokenKind::Newline,
            start,
            end,
            Attachment::Detached,
        );
    }
    if text.is_empty() {
        logical_lines.push((0, String::new()));
    } else if !text.ends_with('\n') && parenthesis_depth == 0 {
        push_token(
            source,
            &mut tokens,
            TokenKind::Newline,
            text.len(),
            text.len(),
            Attachment::Detached,
        );
    }
    if let Some(start) = block_comment_start {
        diagnostics.push(|| {
            LexDiagnostic::error(
                "L0002",
                "unterminated block comment",
                Span::new(source.id, start, start + 2),
            )
        });
    }
    while indent_stack.len() > 1 {
        indent_stack.pop();
        push_token(
            source,
            &mut tokens,
            TokenKind::Dedent,
            text.len(),
            text.len(),
            Attachment::Detached,
        );
    }
    push_token(
        source,
        &mut tokens,
        TokenKind::Eof,
        text.len(),
        text.len(),
        Attachment::Detached,
    );

    LexOutput {
        lexed: LexedSource {
            tokens,
            trivia,
            logical_lines,
        },
        diagnostics: diagnostics.0.unwrap_or_default(),
    }
}

fn body_line(verbatim: bool, offset: usize, text: &str, comment: Option<usize>) -> BodyLine {
    BodyLine {
        verbatim,
        in_comment: comment.is_some(),
        comment_start: comment
            .filter(|start| (offset..offset + text.len()).contains(start))
            .map(|start| start - offset),
    }
}

fn is_rust_block_marker(source: &Source<'_>, tokens: &[Token]) -> bool {
    match tokens {
        [rust] => source.spelling(rust) == "rust",
        [qualifier, rust] => {
            matches!(source.spelling(qualifier), "unsafe" | "return")
                && source.spelling(rust) == "rust"
        }
        [.., assign, rust] if assign.kind == TokenKind::Assign => source.spelling(rust) == "rust",
        [.., assign, unsafe_keyword, rust] if assign.kind == TokenKind::Assign => {
            source.spelling(unsafe_keyword) == "unsafe" && source.spelling(rust) == "rust"
        }
        [return_keyword, unsafe_keyword, rust] => {
            source.spelling(return_keyword) == "return"
                && source.spelling(unsafe_keyword) == "unsafe"
                && source.spelling(rust) == "rust"
        }
        _ => false,
    }
}
