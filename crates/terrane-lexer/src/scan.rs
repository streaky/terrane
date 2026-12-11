use crate::Span;
use crate::tokens::{Attachment, LexedSource, Token, TokenKind, Trivia, TriviaKind};

pub const DOCUMENTATION_OPENER: &str = "@[doc;";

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

#[derive(Clone, Copy)]
enum BlockLayout {
    Statement,
    Arguments,
    Chain,
    Continuation,
}

impl BlockLayout {
    fn argument(self) -> bool {
        matches!(self, Self::Arguments | Self::Continuation)
    }
}

#[derive(Clone, Copy)]
struct LineContext<'a> {
    text: &'a str,
    base: usize,
    argument: bool,
    argument_boundary: bool,
    interpolation_depth: usize,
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

/// A parameter list is introduced by the semicolon of a callable header, not
/// by a function type in an earlier binding annotation or argument.
fn opens_parameter_list(source: &Source<'_>, tokens: &[Token]) -> bool {
    if tokens
        .last()
        .is_none_or(|token| token.kind != TokenKind::Semicolon)
    {
        return false;
    }
    let mut depth = 0usize;
    for (index, token) in tokens[..tokens.len() - 1].iter().enumerate().rev() {
        match token.kind {
            TokenKind::CloseParen | TokenKind::CloseBracket | TokenKind::CloseBrace => depth += 1,
            TokenKind::OpenParen | TokenKind::OpenBracket | TokenKind::OpenBrace => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            }
            _ if depth > 0 => {}
            TokenKind::Assign
            | TokenKind::Semicolon
            | TokenKind::Newline
            | TokenKind::Indent
            | TokenKind::Dedent
            | TokenKind::Comma => return false,
            _ if source.spelling(token) == "function"
                && (index == 0
                    || !matches!(
                        tokens[index - 1].kind,
                        TokenKind::Dot | TokenKind::DoubleColon
                    )) =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

fn sync_block_layouts(
    source: &Source<'_>,
    tokens: &[Token],
    code: &str,
    depth: usize,
    layouts: &mut Vec<BlockLayout>,
) -> bool {
    let boundary = layouts.get(depth..).is_some_and(|closed| {
        closed
            .iter()
            .any(|layout| matches!(layout, BlockLayout::Arguments | BlockLayout::Chain))
    });
    if depth <= layouts.len() {
        layouts.truncate(depth);
        return boundary;
    }
    let end = tokens
        .iter()
        .rposition(|token| {
            !matches!(
                token.kind,
                TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent
            )
        })
        .map_or(0, |index| index + 1);
    let start = tokens[..end]
        .iter()
        .rposition(|token| {
            matches!(
                token.kind,
                TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent
            )
        })
        .map_or(0, |index| index + 1);
    let header = &tokens[start..end];
    let callable = callable_header(source, &tokens[..end]);
    let statement = header.first().is_some_and(|token| {
        matches!(
            source.spelling(token),
            "if" | "while" | "for" | "switch" | "match" | "select"
        )
    }) || callable
        || opens_parameter_list(source, &tokens[..end])
        || header
            .last()
            .is_some_and(|token| token.kind == TokenKind::OpenBrace);
    let layout = if code.starts_with('.') {
        BlockLayout::Chain
    } else if statement {
        BlockLayout::Statement
    } else if header
        .iter()
        .any(|token| token.kind == TokenKind::Semicolon)
    {
        BlockLayout::Arguments
    } else if layouts.last().is_some_and(|layout| layout.argument()) {
        BlockLayout::Continuation
    } else {
        BlockLayout::Statement
    };
    layouts.push(layout);
    boundary
}

fn callable_header(source: &Source<'_>, tokens: &[Token]) -> bool {
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate().rev() {
        match token.kind {
            TokenKind::CloseParen | TokenKind::CloseBracket | TokenKind::CloseBrace => depth += 1,
            TokenKind::OpenParen | TokenKind::OpenBracket | TokenKind::OpenBrace => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            }
            _ if depth > 0 => {}
            TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent => return false,
            _ if source.spelling(token) == "function"
                && (index == 0
                    || !matches!(
                        tokens[index - 1].kind,
                        TokenKind::Dot | TokenKind::DoubleColon
                    ))
                && !tokens
                    .get(index + 1)
                    .is_some_and(|next| matches!(source.spelling(next), "from" | "to")) =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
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

/// Structural indentation is independent of the Markdown whitespace it encloses.
pub struct DocumentationIndent<'source> {
    opener: &'source str,
    unit: Option<&'static str>,
}

impl<'source> DocumentationIndent<'source> {
    const SPACES: &str = "    ";
    const TAB: &str = "\t";

    #[must_use]
    pub fn new(opener: &'source str) -> Self {
        let unit = match opener.as_bytes().first() {
            Some(b'\t') => Some(Self::TAB),
            Some(_) => Some(Self::SPACES),
            None => None,
        };
        Self { opener, unit }
    }

    /// Strip the matching prefix; an unindented opener admits either unit.
    #[must_use]
    pub fn strip_body<'line>(&self, line: &'line str) -> Option<&'line str> {
        let rest = line.strip_prefix(self.opener)?;
        if let Some(unit) = self.unit {
            return rest.strip_prefix(unit);
        }
        rest.strip_prefix(Self::TAB)
            .or_else(|| rest.strip_prefix(Self::SPACES))
    }

    fn body_help(&self) -> &'static str {
        match self.unit {
            Some(Self::TAB) => {
                "Start each nonblank body line with the opener's indentation plus one tab."
            }
            Some(_) => {
                "Start each nonblank body line with the opener's indentation plus four ASCII spaces."
            }
            None => "Start each nonblank body line with one tab or four ASCII spaces.",
        }
    }
}

struct DocumentationScan<'source> {
    /// Bytes from the opening line to the last consumed line.
    consumed: usize,
    last_line: &'source str,
    valid: bool,
}

fn scan_documentation<'source>(
    source: &Source<'_>,
    offset: usize,
    opener: &'source str,
    lines: &mut std::iter::Peekable<impl Iterator<Item = &'source str>>,
    logical_lines: &mut Vec<(usize, String)>,
    diagnostics: &mut Diagnostics,
) -> DocumentationScan<'source> {
    let indent = indentation_len(opener);
    let prefix = &opener[..indent];
    let start = offset + indent;
    let opener_end = start + DOCUMENTATION_OPENER.len();
    let suffix =
        opener[indent + DOCUMENTATION_OPENER.len()..].trim_end_matches(['\n', '\r', ' ', '\t']);
    let mut scan = DocumentationScan {
        consumed: 0,
        last_line: opener,
        valid: false,
    };
    if !suffix.is_empty() {
        if suffix.ends_with(']') {
            scan.valid = true;
        } else {
            diagnostics.push(|| {
                LexDiagnostic::error(
                    "L0016",
                    "inline documentation must end with `]`",
                    Span::new(source.id, start, opener_end),
                )
                .with_help("Add `]` as the last non-whitespace character on this line.")
            });
        }
        return scan;
    }

    let body_indent = DocumentationIndent::new(prefix);
    let mut valid = true;
    while let Some(&raw) = lines.peek() {
        let base = offset + scan.consumed + scan.last_line.len();
        let line = raw.trim_end_matches(['\n', '\r']);
        let width = indentation_len(line);
        let content = line[width..].trim_end_matches([' ', '\t']);
        let blank = content.is_empty();
        let body = !blank && body_indent.strip_body(line).is_some();
        let looks_like_closer = !body && content.starts_with(']');
        if !blank && !looks_like_closer && width <= indent {
            break;
        }
        lines.next();
        logical_lines.push((base, line.to_owned()));
        scan.consumed = base - offset;
        scan.last_line = raw;
        if looks_like_closer {
            if &line[..width] != prefix {
                diagnostics.push(|| {
                    LexDiagnostic::error(
                        "L0016",
                        "documentation closing `]` must align with its opener",
                        Span::new(source.id, base, base + width + 1),
                    )
                    .with_help("Put `]` alone at the same indentation as `@[doc;`.")
                });
            } else if content != "]" {
                diagnostics.push(|| {
                    LexDiagnostic::error(
                        "L0016",
                        "documentation closing `]` must be alone on its line",
                        Span::new(source.id, base + width + 1, base + width + content.len()),
                    )
                    .with_help("Move all other text to a body line or outside the documentation.")
                });
            } else {
                scan.valid = valid;
            }
            return scan;
        }
        if !blank && !body {
            valid = false;
            diagnostics.push(|| {
                LexDiagnostic::error(
                    "L0016",
                    "documentation body does not match its required indentation",
                    Span::new(source.id, base, base + width),
                )
                .with_help(body_indent.body_help())
            });
        }
    }
    diagnostics.push(|| {
        LexDiagnostic::error(
            "L0016",
            "multiline documentation is missing its closing `]`",
            Span::new(source.id, start, opener_end),
        )
        .with_help("Put `]` alone at the same indentation as `@[doc;`.")
    });
    scan
}

fn push_whitespace(source: &Source<'_>, trivia: &mut Vec<Trivia>, start: usize, end: usize) {
    if start < end {
        push_trivia(source, trivia, TriviaKind::Whitespace, start, end);
    }
}

fn push_trivia(
    source: &Source<'_>,
    trivia: &mut Vec<Trivia>,
    kind: TriviaKind,
    start: usize,
    end: usize,
) {
    if source.capture {
        trivia.push(Trivia {
            kind,
            span: Span::new(source.id, start, end),
            text: source.text[start..end].to_owned(),
        });
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "single scanner loop makes byte advancement auditable"
)]
fn lex_line(
    source: &Source<'_>,
    context: LineContext<'_>,
    tokens: &mut Vec<Token>,
    trivia: &mut Vec<Trivia>,
    diagnostics: &mut Diagnostics,
    block_comment_start: &mut Option<usize>,
) {
    let LineContext {
        text: line,
        base,
        argument,
        argument_boundary,
        interpolation_depth,
    } = context;
    let initial_tokens = tokens.len();
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if block_comment_start.is_some() {
            if let Some(relative_end) = line[index..].find("*/") {
                let end = index + relative_end + 2;
                push_trivia(
                    source,
                    trivia,
                    TriviaKind::BlockComment,
                    base + index,
                    base + end,
                );
                *block_comment_start = None;
                index = end;
                continue;
            }
            push_trivia(
                source,
                trivia,
                TriviaKind::BlockComment,
                base + index,
                base + line.len(),
            );
            break;
        }
        let start = index;
        match bytes[index] {
            b'"' => {
                let (end, has_interpolation) =
                    match scan_double_quoted(bytes, start, interpolation_depth) {
                        Ok(boundary) => boundary,
                        Err(error) => {
                            diagnostics.push(|| {
                                LexDiagnostic::error(
                                    error.code,
                                    error.message,
                                    Span::new(
                                        source.id,
                                        base + error.at,
                                        base + (error.at + 1).min(bytes.len()),
                                    ),
                                )
                            });
                            if let Some(end) = error.recovery {
                                index = end;
                                continue;
                            }
                            index = bytes.len();
                            continue;
                        }
                    };
                index = end;
                if !has_interpolation {
                    push_token(
                        source,
                        tokens,
                        TokenKind::String,
                        base + start,
                        base + end,
                        attachment(line, start, end),
                    );
                    if let Err((relative_start, relative_end)) =
                        validate_double_string(&line[start..end])
                    {
                        diagnostics.push(|| {
                            LexDiagnostic::error(
                                "L0013",
                                "invalid escape in double-quoted string",
                                Span::new(
                                    source.id,
                                    base + start + relative_start,
                                    base + start + relative_end,
                                ),
                            )
                        });
                    }
                    continue;
                }
                push_token(
                    source,
                    tokens,
                    TokenKind::StringStart,
                    base + start,
                    base + start + 1,
                    Attachment::Right,
                );
                let content_end = end - 1;
                let mut part = start + 1;
                let mut scan = part;
                while scan < content_end {
                    if bytes[scan] == b'\\' {
                        scan = skip_double_escape(bytes, scan);
                        continue;
                    }
                    if matches!(bytes[scan], b'{' | b'}')
                        && bytes.get(scan + 1) == Some(&bytes[scan])
                    {
                        scan += 2;
                        continue;
                    }
                    if bytes[scan] != b'{' {
                        scan += 1;
                        continue;
                    }
                    if part < scan {
                        push_double_fragment(source, line, base, part, scan, tokens, diagnostics);
                    }
                    push_token(
                        source,
                        tokens,
                        TokenKind::InterpolationOpen,
                        base + scan,
                        base + scan + 1,
                        Attachment::Right,
                    );
                    let expr_start = scan + 1;
                    let close =
                        scan_interpolation_close(bytes, expr_start, interpolation_depth + 1)
                            .expect("the quote boundary scan validated this interpolation");
                    let before = tokens.len();
                    let mut nested_comment = None;
                    lex_line(
                        source,
                        LineContext {
                            text: &line[expr_start..close],
                            base: base + expr_start,
                            argument: false,
                            argument_boundary: false,
                            interpolation_depth: interpolation_depth + 1,
                        },
                        tokens,
                        trivia,
                        diagnostics,
                        &mut nested_comment,
                    );
                    for selector_index in before..tokens.len().saturating_sub(1) {
                        if source.spelling(&tokens[selector_index]) == "!"
                            && source.spelling(&tokens[selector_index + 1]) == ":"
                            && tokens[selector_index].span.end
                                == tokens[selector_index + 1].span.start
                        {
                            tokens[selector_index].kind = TokenKind::RenderingSelector;
                        }
                    }
                    push_token(
                        source,
                        tokens,
                        TokenKind::InterpolationClose,
                        base + close,
                        base + close + 1,
                        Attachment::Left,
                    );
                    scan = close + 1;
                    part = scan;
                }
                if part < content_end {
                    push_double_fragment(
                        source,
                        line,
                        base,
                        part,
                        content_end,
                        tokens,
                        diagnostics,
                    );
                }
                push_token(
                    source,
                    tokens,
                    TokenKind::StringEnd,
                    base + content_end,
                    base + end,
                    Attachment::Left,
                );
            }
            b' ' | b'\t' => {
                index += 1;
                while index < bytes.len() && matches!(bytes[index], b' ' | b'\t') {
                    index += 1;
                }
                push_whitespace(source, trivia, base + start, base + index);
            }
            b'#' => {
                push_trivia(
                    source,
                    trivia,
                    TriviaKind::LineComment,
                    base + start,
                    base + bytes.len(),
                );
                break;
            }
            b'/' if bytes.get(index + 1) == Some(&b'/') => {
                if namespace_path_line(source, tokens)
                    && start > 0
                    && !line[..start]
                        .chars()
                        .next_back()
                        .is_some_and(char::is_whitespace)
                {
                    diagnostics.push(|| {
                        LexDiagnostic::error(
                            "L0010",
                            "`//` cannot begin a comment inside a namespace path",
                            Span::new(source.id, base + start, base + start + 2),
                        )
                    });
                }
                push_trivia(
                    source,
                    trivia,
                    TriviaKind::LineComment,
                    base + start,
                    base + bytes.len(),
                );
                break;
            }
            b'/' if bytes.get(index + 1) == Some(&b'*') => {
                if let Some(relative_end) = line[index + 2..].find("*/") {
                    index += relative_end + 4;
                    push_trivia(
                        source,
                        trivia,
                        TriviaKind::BlockComment,
                        base + start,
                        base + index,
                    );
                } else {
                    push_trivia(
                        source,
                        trivia,
                        TriviaKind::BlockComment,
                        base + start,
                        base + line.len(),
                    );
                    *block_comment_start = Some(base + start);
                    break;
                }
            }
            b'b' if bytes.get(index + 1) == Some(&b'\'') => {
                index += 2;
                let mut escaped = false;
                let mut terminated = false;
                while index < bytes.len() {
                    if bytes[index] == b'\'' && !escaped {
                        index += 1;
                        terminated = true;
                        break;
                    }
                    escaped = bytes[index] == b'\\' && !escaped;
                    index += 1;
                }
                if terminated {
                    if source.capture
                        && let Err((escape_start, escape_end)) =
                            unescape_bytes(&line[start + 2..index - 1])
                    {
                        diagnostics.push(|| {
                            LexDiagnostic::error(
                                "L0012",
                                "invalid bytes escape; use `\\\\`, `\\'`, `\\n`, `\\r`, `\\t`, `\\0`, or `\\xHH`",
                                Span::new(
                                    source.id,
                                    base + start + 2 + escape_start,
                                    base + start + 2 + escape_end,
                                ),
                            )
                        });
                    }
                    push_token(
                        source,
                        tokens,
                        TokenKind::String,
                        base + start,
                        base + index,
                        attachment(line, start, index),
                    );
                } else {
                    diagnostics.push(|| {
                        LexDiagnostic::error(
                            "L0007",
                            "unterminated bytes literal",
                            Span::new(source.id, base + start, base + index),
                        )
                    });
                }
            }
            byte if byte.is_ascii_alphabetic() || byte == b'_' => {
                index += 1;
                while index < bytes.len() {
                    if bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_' {
                        index += 1;
                        continue;
                    }
                    if !is_joiner(bytes[index]) {
                        break;
                    }
                    let joiner_start = index;
                    while index < bytes.len() && is_joiner(bytes[index]) {
                        index += 1;
                    }
                    let unit_start = index;
                    while index < bytes.len()
                        && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
                    {
                        index += 1;
                    }
                    if unit_start == index {
                        index = joiner_start;
                        break;
                    }
                    if !bytes[unit_start..index].iter().any(u8::is_ascii_alphabetic) {
                        diagnostics.push(|| {
                            LexDiagnostic::error(
                                "L0005",
                                "identifier joiner cannot introduce a digits-only terminal unit; add spaces for an operator expression",
                                Span::new(source.id, base + joiner_start, base + index),
                            )
                        });
                        break;
                    }
                }
                push_token(
                    source,
                    tokens,
                    TokenKind::Identifier,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            byte if byte.is_ascii_digit() => {
                index = scan_number(bytes, index);
                let text = &line[start..index];
                if is_number(text) {
                    push_token(
                        source,
                        tokens,
                        TokenKind::Number,
                        base + start,
                        base + index,
                        attachment(line, start, index),
                    );
                } else {
                    diagnostics.push(|| {
                        LexDiagnostic::error(
                            "L0009",
                            format!(
                                "invalid numeric literal `{text}`; version one accepts decimal digits, one `.` fraction, `0x` hexadecimal, and `_` between digits"
                            ),
                            Span::new(source.id, base + start, base + index),
                        )
                    });
                }
            }
            b'.' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::Dot,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b';' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::Semicolon,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b',' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::Comma,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'=' => {
                index += 1;
                let kind = if bytes.get(index) == Some(&b'=') {
                    index += 1;
                    TokenKind::Operator
                } else {
                    TokenKind::Assign
                };
                push_token(
                    source,
                    tokens,
                    kind,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b':' => {
                index += 1;
                let kind = if bytes.get(index) == Some(&b':') {
                    index += 1;
                    TokenKind::DoubleColon
                } else {
                    TokenKind::Colon
                };
                push_token(
                    source,
                    tokens,
                    kind,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'|' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::Pipe,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'(' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::OpenParen,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b')' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::CloseParen,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'[' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::OpenBracket,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b']' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::CloseBracket,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'{' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::OpenBrace,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'}' => {
                index += 1;
                push_token(
                    source,
                    tokens,
                    TokenKind::CloseBrace,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
            }
            b'\'' => {
                index += 1;
                let mut escaped = false;
                let mut terminated = false;
                while index < bytes.len() {
                    if bytes[index] == b'\'' && !escaped {
                        index += 1;
                        terminated = true;
                        break;
                    }
                    escaped = bytes[index] == b'\\' && !escaped;
                    if bytes[index] != b'\\' {
                        escaped = false;
                    }
                    index += 1;
                }
                if terminated {
                    push_token(
                        source,
                        tokens,
                        TokenKind::String,
                        base + start,
                        base + index,
                        attachment(line, start, index),
                    );
                } else {
                    diagnostics.push(|| {
                        LexDiagnostic::error(
                            "L0007",
                            "unterminated string literal",
                            Span::new(source.id, base + start, base + index),
                        )
                    });
                }
            }
            b'>' if argument_boundary && tokens.len() == initial_tokens
                || expression_start(source, tokens, argument) =>
            {
                if bytes.get(index + 1) == Some(&b'>') {
                    index += 2;
                    if index != bytes.len() {
                        diagnostics.push(|| {
                            LexDiagnostic::error(
                                "L0008",
                                "block string marker `>>` must be the final content on its line",
                                Span::new(source.id, base + start, base + line.len()),
                            )
                        });
                        break;
                    }
                    push_token(
                        source,
                        tokens,
                        TokenKind::BlockString,
                        base + start,
                        base + index,
                        attachment(line, start, index),
                    );
                    break;
                }
                index = bytes.len();
                push_token(
                    source,
                    tokens,
                    TokenKind::TailString,
                    base + start,
                    base + index,
                    attachment(line, start, index),
                );
                break;
            }
            byte if is_joiner(byte)
                || matches!(
                    byte,
                    b'!' | b'/' | b'<' | b'>' | b'%' | b'&' | b'^' | b'~' | b'@'
                ) =>
            {
                index += 1;
                if index < bytes.len()
                    && ((bytes[index] == byte && matches!(byte, b'+' | b'-' | b'<' | b'>'))
                        || bytes[index] == b'=')
                {
                    index += 1;
                }
                let text = &line[start..index];
                let kind = match text {
                    "++" => TokenKind::Increment,
                    "--" => TokenKind::Decrement,
                    _ => TokenKind::Operator,
                };
                let attached = attachment(line, start, index);
                if text == "/" && namespace_path_line(source, tokens) {
                    let leading_anchor = tokens
                        .last()
                        .is_some_and(|token| matches!(source.spelling(token), "from" | "import"));
                    let compact = if leading_anchor {
                        matches!(attached, Attachment::Right)
                    } else {
                        matches!(attached, Attachment::Both)
                    };
                    if !compact {
                        diagnostics.push(|| {
                            LexDiagnostic::error(
                                "L0011",
                                "namespace path separators must not have surrounding whitespace",
                                Span::new(source.id, base + start, base + index),
                            )
                        });
                    }
                }
                let allowed_left_attachment =
                    matches!(kind, TokenKind::Increment | TokenKind::Decrement)
                        || matches!(text, ">" | ">=")
                        || (text == "/" && namespace_path_line(source, tokens))
                        || text == "@";
                if matches!(attached, Attachment::Left | Attachment::Both)
                    && !allowed_left_attachment
                {
                    diagnostics.push(|| {
                        LexDiagnostic::error(
                            "L0006",
                            format!(
                                "operator `{text}` cannot be left-attached; add a space before it"
                            ),
                            Span::new(source.id, base + start, base + index),
                        )
                    });
                }
                push_token(source, tokens, kind, base + start, base + index, attached);
            }
            _ => {
                let character = line[start..].chars().next().expect("index is in bounds");
                let width = character.len_utf8();
                diagnostics.push(|| {
                    LexDiagnostic::error(
                        "L0001",
                        format!("invalid source character `{character}`"),
                        Span::new(source.id, base + start, base + start + width),
                    )
                });
                index += width;
            }
        }
    }
}

/// Strips the common payload indentation from block-string text.
#[must_use]
pub fn block_string(text: &str) -> String {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_default();
    if !first.trim().is_empty() {
        return first.to_owned();
    }
    let indent = lines
        .clone()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    let mut output = String::with_capacity(text.len());
    for (index, line) in lines.enumerate() {
        if index != 0 {
            output.push('\n');
        }
        output.push_str(line.get(indent..).unwrap_or_default());
    }
    output
}

/// Decodes a complete valid single- or double-quoted string literal.
#[must_use]
pub fn string_literal_value(text: &str) -> String {
    if text.len() < 2 {
        return text.to_owned();
    }
    let quote = text.as_bytes()[0];
    if !matches!(quote, b'\'' | b'"') || text.as_bytes().last() != Some(&quote) {
        return text.to_owned();
    }
    let body = &text[1..text.len() - 1];
    if quote == b'\'' {
        let mut output = String::with_capacity(body.len());
        let mut chars = body.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('\\') | None => output.push('\\'),
                    Some('\'') => output.push('\''),
                    Some(other) => {
                        output.push('\\');
                        output.push(other);
                    }
                }
            } else {
                output.push(ch);
            }
        }
        output
    } else {
        interpreted_text(body)
    }
}

/// Decodes double-string fragment escapes and doubled braces.
#[must_use]
pub fn interpreted_text(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '{' && chars.peek() == Some(&'{') {
            chars.next();
            output.push('{');
        } else if ch == '}' && chars.peek() == Some(&'}') {
            chars.next();
            output.push('}');
        } else if ch == '\\' {
            match chars.next() {
                Some('\\') | None => output.push('\\'),
                Some('\'') => output.push('\''),
                Some('"') => output.push('"'),
                Some('n') => output.push('\n'),
                Some('r') => output.push('\r'),
                Some('t') => output.push('\t'),
                Some('0') => output.push('\0'),
                Some('u') if chars.next() == Some('{') => {
                    let mut digits = 0usize;
                    let mut value = Some(0u32);
                    while let Some(next) = chars.next_if(|next| *next != '}') {
                        digits += 1;
                        value = value.and_then(|value| {
                            value.checked_mul(16)?.checked_add(next.to_digit(16)?)
                        });
                    }
                    if chars.next() == Some('}')
                        && (1..=6).contains(&digits)
                        && let Some(decoded) = value.and_then(char::from_u32)
                    {
                        output.push(decoded);
                    }
                }
                Some(other) => {
                    output.push('\\');
                    output.push(other);
                }
            }
        } else {
            output.push(ch);
        }
    }
    output
}

fn validate_double_string(text: &str) -> Result<(), (usize, usize)> {
    validate_double_fragment(&text[1..text.len() - 1]).map_err(|(start, end)| (start + 1, end + 1))
}

#[derive(Clone, Copy, Debug)]
struct QuotedScanFailure {
    code: &'static str,
    at: usize,
    message: &'static str,
    recovery: Option<usize>,
}

type QuotedScanError = QuotedScanFailure;

impl QuotedScanFailure {
    fn new(code: &'static str, at: usize, message: &'static str) -> Self {
        Self {
            code,
            at,
            message,
            recovery: None,
        }
    }

    fn at_interpolation(mut self, open: usize) -> Self {
        if self.code == "L0007" {
            self.recovery = Some(self.at + 1);
            self.code = "L0014";
            self.at = open;
            self.message = "unterminated string interpolation";
        }
        self
    }
}

fn recover_double_quote(bytes: &[u8], start: usize) -> Option<usize> {
    // Recovery ignores the semantic depth limit, but remains iterative. Do not
    // mistake an inner literal's delimiter for the outer string's boundary.
    let mut modes = vec![None::<usize>];
    let mut cursor = start + 1;
    while cursor < bytes.len() {
        let string = modes.last().is_some_and(Option::is_none);
        match bytes[cursor] {
            b'\\' if string => cursor = skip_double_escape(bytes, cursor),
            b'"' if string => {
                modes.pop();
                cursor += 1;
                if modes.is_empty() {
                    return Some(cursor);
                }
            }
            b'{' | b'}' if string && bytes.get(cursor + 1) == Some(&bytes[cursor]) => cursor += 2,
            b'{' if string => {
                modes.push(Some(0));
                cursor += 1;
            }
            b'/' if !string && bytes.get(cursor + 1) == Some(&b'*') => {
                cursor += 2;
                while cursor + 1 < bytes.len() && &bytes[cursor..cursor + 2] != b"*/" {
                    cursor += 1;
                }
                if cursor + 1 >= bytes.len() {
                    return None;
                }
                cursor += 2;
            }
            b'#' if !string => return None,
            b'/' if !string && bytes.get(cursor + 1) == Some(&b'/') => return None,
            b'"' => {
                modes.push(None);
                cursor += 1;
            }
            b'\'' if !string => {
                cursor += 1;
                while cursor < bytes.len() && bytes[cursor] != b'\'' {
                    cursor += if bytes[cursor] == b'\\' { 2 } else { 1 };
                }
                cursor = (cursor + 1).min(bytes.len());
            }
            b'{' if !string => {
                *modes.last_mut()?.as_mut()? += 1;
                cursor += 1;
            }
            b'}' if !string => {
                let braces = modes.last_mut()?.as_mut()?;
                if *braces == 0 {
                    modes.pop();
                } else {
                    *braces -= 1;
                }
                cursor += 1;
            }
            _ => cursor += 1,
        }
    }
    None
}

fn skip_double_escape(bytes: &[u8], start: usize) -> usize {
    if bytes.get(start + 1) == Some(&b'u') && bytes.get(start + 2) == Some(&b'{') {
        let mut end = start + 3;
        while end < bytes.len() && !matches!(bytes[end], b'}' | b'"') {
            end += 1;
        }
        end + usize::from(bytes.get(end) == Some(&b'}'))
    } else {
        (start + 2).min(bytes.len())
    }
}

/// Boundary discovery and token emission use the same scanner. Recursion is
/// bounded by the two-interpolating-level contract, not by the native stack.
fn scan_double_quoted(
    bytes: &[u8],
    start: usize,
    depth: usize,
) -> Result<(usize, bool), QuotedScanError> {
    let mut cursor = start + 1;
    let mut interpolated = false;
    while cursor < bytes.len() {
        match bytes[cursor] {
            b'\\' => cursor = skip_double_escape(bytes, cursor),
            b'"' => return Ok((cursor + 1, interpolated)),
            b'{' | b'}' if bytes.get(cursor + 1) == Some(&bytes[cursor]) => cursor += 2,
            b'{' => {
                if depth >= 2 {
                    let mut error = QuotedScanFailure::new(
                        "L0015",
                        cursor,
                        "string interpolation may nest at most two levels",
                    );
                    error.recovery = recover_double_quote(bytes, start);
                    return Err(error);
                }
                interpolated = true;
                cursor = match scan_interpolation_close(bytes, cursor + 1, depth + 1) {
                    Ok(close) => close + 1,
                    Err(mut error) => {
                        error.recovery = recover_double_quote(bytes, start).or(error.recovery);
                        return Err(error);
                    }
                };
            }
            b'}' => {
                let mut error = QuotedScanFailure::new(
                    "L0014",
                    cursor,
                    "literal `}` in a double-quoted string must be doubled",
                );
                error.recovery = recover_double_quote(bytes, start);
                return Err(error);
            }
            _ => cursor += 1,
        }
    }
    Err(QuotedScanFailure::new(
        "L0007",
        start,
        "unterminated string literal",
    ))
}

fn scan_interpolation_close(
    bytes: &[u8],
    start: usize,
    depth: usize,
) -> Result<usize, QuotedScanError> {
    let open = start.saturating_sub(1);
    let mut cursor = start;
    let mut braces = 0usize;
    let mut grouping = 0usize;
    while cursor < bytes.len() {
        match bytes[cursor] {
            b'"' => {
                cursor = scan_double_quoted(bytes, cursor, depth)
                    .map_err(|error| error.at_interpolation(open))?
                    .0;
            }
            b'\'' => {
                cursor += 1;
                while cursor < bytes.len() && bytes[cursor] != b'\'' {
                    cursor += if bytes[cursor] == b'\\' { 2 } else { 1 };
                }
                if cursor >= bytes.len() {
                    return Err(QuotedScanFailure::new(
                        "L0014",
                        open,
                        "unterminated string interpolation",
                    ));
                }
                cursor += 1;
            }
            b'/' if bytes.get(cursor + 1) == Some(&b'*') => {
                let mut comments = 1usize;
                cursor += 2;
                while cursor < bytes.len() && comments > 0 {
                    if bytes.get(cursor..cursor + 2) == Some(b"/*") {
                        comments += 1;
                        cursor += 2;
                    } else if bytes.get(cursor..cursor + 2) == Some(b"*/") {
                        comments -= 1;
                        cursor += 2;
                    } else {
                        cursor += 1;
                    }
                }
            }
            b'#' => break,
            b'/' if bytes.get(cursor + 1) == Some(&b'/') => break,
            b'{' => {
                braces += 1;
                cursor += 1;
            }
            b'}' if braces == 0 && grouping == 0 => return Ok(cursor),
            b'}' => {
                braces = braces.saturating_sub(1);
                cursor += 1;
            }
            b'(' | b'[' => {
                grouping += 1;
                cursor += 1;
            }
            b')' | b']' => {
                grouping = grouping.saturating_sub(1);
                cursor += 1;
            }
            _ => cursor += 1,
        }
    }
    Err(QuotedScanFailure::new(
        "L0014",
        open,
        "unterminated string interpolation",
    ))
}

fn push_double_fragment(
    source: &Source<'_>,
    line: &str,
    base: usize,
    start: usize,
    end: usize,
    tokens: &mut Vec<Token>,
    diagnostics: &mut Diagnostics,
) {
    if let Err((relative_start, relative_end)) = validate_double_fragment(&line[start..end]) {
        diagnostics.push(|| {
            LexDiagnostic::error(
                "L0013",
                "invalid escape in double-quoted string",
                Span::new(
                    source.id,
                    base + start + relative_start,
                    base + start + relative_end,
                ),
            )
        });
    }
    push_token(
        source,
        tokens,
        TokenKind::StringText,
        base + start,
        base + end,
        Attachment::Detached,
    );
}

fn validate_double_fragment(text: &str) -> Result<(), (usize, usize)> {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'\\' {
            index += 1;
            continue;
        }
        let start = index;
        index += 1;
        match bytes.get(index).copied() {
            Some(b'\\' | b'\'' | b'"' | b'n' | b'r' | b't' | b'0') => index += 1,
            Some(b'u') if bytes.get(index + 1) == Some(&b'{') => {
                index += 2;
                let digits = index;
                while bytes.get(index).is_some_and(u8::is_ascii_hexdigit) {
                    index += 1;
                }
                let valid = index > digits
                    && index - digits <= 6
                    && bytes.get(index) == Some(&b'}')
                    && std::str::from_utf8(&bytes[digits..index])
                        .ok()
                        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                        .and_then(char::from_u32)
                        .is_some();
                if !valid {
                    return Err((start, (index + 1).min(bytes.len())));
                }
                index += 1;
            }
            _ => return Err((start, (index + 1).min(bytes.len()))),
        }
    }
    Ok(())
}

/// Decodes the contents of a byte string literal.
///
/// # Errors
/// Returns the byte range of the first invalid escape.
pub fn unescape_bytes(value: &str) -> Result<Vec<u8>, (usize, usize)> {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'\\' {
            output.push(bytes[index]);
            index += 1;
            continue;
        }
        let start = index;
        index += 1;
        match bytes.get(index).copied() {
            Some(b'\\') => output.push(b'\\'),
            Some(b'\'') => output.push(b'\''),
            Some(b'n') => output.push(b'\n'),
            Some(b'r') => output.push(b'\r'),
            Some(b't') => output.push(b'\t'),
            Some(b'0') => output.push(0),
            Some(b'x') => {
                let end = (index + 3).min(bytes.len());
                let [high, low] = &bytes[index + 1..end] else {
                    return Err((start, end));
                };
                let (Some(high), Some(low)) = (hex_digit(*high), hex_digit(*low)) else {
                    return Err((start, end));
                };
                output.push((high << 4) | low);
                index += 2;
            }
            Some(_) => return Err((start, index + 1)),
            None => return Err((start, index)),
        }
        index += 1;
    }
    Ok(output)
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn check_indent(
    source: &Source<'_>,
    offset: usize,
    indent: &[u8],
    style: &mut Option<u8>,
    diagnostics: &mut Diagnostics,
) {
    if indent.contains(&b' ') && indent.contains(&b'\t') {
        diagnostics.push(|| {
            LexDiagnostic::error(
                "L0003",
                "mixed tabs and spaces in indentation",
                Span::new(source.id, offset, offset + indent.len()),
            )
        });
    } else if let Some(first) = indent.first().copied() {
        match style {
            Some(selected) if *selected != first => diagnostics.push(|| {
                LexDiagnostic::error(
                    "L0003",
                    "indentation style changes within the file",
                    Span::new(source.id, offset, offset + indent.len()),
                )
            }),
            None => *style = Some(first),
            _ => {}
        }
    }
}

fn emit_indentation(
    source: &Source<'_>,
    offset: usize,
    indent: usize,
    stack: &mut Vec<usize>,
    tokens: &mut Vec<Token>,
    diagnostics: &mut Diagnostics,
) {
    let current = *stack.last().expect("indentation stack is never empty");
    if indent > current {
        stack.push(indent);
        push_token(
            source,
            tokens,
            TokenKind::Indent,
            offset + indent,
            offset + indent,
            Attachment::Detached,
        );
    } else if indent < current {
        while stack.last().is_some_and(|level| *level > indent) {
            stack.pop();
            push_token(
                source,
                tokens,
                TokenKind::Dedent,
                offset + indent,
                offset + indent,
                Attachment::Detached,
            );
        }
        if stack.last() != Some(&indent) {
            diagnostics.push(|| {
                LexDiagnostic::error(
                    "L0004",
                    "inconsistent dedent",
                    Span::new(source.id, offset, offset + indent),
                )
            });
        }
    }
}

fn code_after_comments(line: &str, indent: usize, in_block_comment: bool) -> Option<&str> {
    let mut rest = if in_block_comment {
        line
    } else {
        &line[indent..]
    };
    if in_block_comment {
        let end = rest.find("*/")?;
        rest = &rest[end + 2..];
    }
    loop {
        rest = rest.trim_start();
        if rest.is_empty() || rest.starts_with('#') || rest.starts_with("//") {
            return None;
        }
        let Some(after) = rest.strip_prefix("/*") else {
            return Some(rest);
        };
        let end = after.find("*/")?;
        rest = &after[end + 2..];
    }
}

/// Consumes the maximal run a numeric literal could occupy, so a malformed
/// spelling is reported as one literal instead of splitting into a name.
fn scan_number(bytes: &[u8], start: usize) -> usize {
    let index = digit_run(bytes, start);
    if bytes.get(index) == Some(&b'.') && bytes.get(index + 1).is_some_and(u8::is_ascii_digit) {
        return digit_run(bytes, index + 1);
    }
    index
}

fn digit_run(bytes: &[u8], start: usize) -> usize {
    let mut index = start;
    while index < bytes.len() && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_') {
        index += 1;
    }
    index
}

fn is_number(text: &str) -> bool {
    if let Some(digits) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        return is_digit_run(digits, u8::is_ascii_hexdigit);
    }
    match text.split_once('.') {
        Some((whole, fraction)) => {
            is_digit_run(whole, u8::is_ascii_digit) && is_digit_run(fraction, u8::is_ascii_digit)
        }
        None => is_digit_run(text, u8::is_ascii_digit),
    }
}

fn is_digit_run(text: &str, admitted: fn(&u8) -> bool) -> bool {
    !text.is_empty()
        && !text.starts_with('_')
        && !text.ends_with('_')
        && !text.contains("__")
        && text.bytes().all(|byte| admitted(&byte) || byte == b'_')
}

fn is_joiner(byte: u8) -> bool {
    matches!(byte, b'+' | b'-' | b'*' | b'%' | b'<' | b'>')
}

fn indentation_len(line: &str) -> usize {
    line.bytes()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count()
}

fn expression_start(source: &Source<'_>, tokens: &[Token], argument: bool) -> bool {
    let end = if argument {
        tokens.iter().rposition(|token| {
            !matches!(
                token.kind,
                TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent
            )
        })
    } else {
        tokens.len().checked_sub(1)
    };
    end.is_none_or(|index| {
        let token = &tokens[index];
        matches!(
            token.kind,
            TokenKind::Newline
                | TokenKind::Indent
                | TokenKind::Dedent
                | TokenKind::Assign
                | TokenKind::Semicolon
                | TokenKind::Comma
                | TokenKind::OpenParen
                | TokenKind::OpenBracket
                | TokenKind::OpenBrace
                | TokenKind::Operator
        ) || token.kind == TokenKind::Identifier
            && source.spelling(token) == "return"
            && tokens[..index].last().is_none_or(|previous| {
                matches!(
                    previous.kind,
                    TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent
                )
            })
    })
}

fn namespace_path_line(source: &Source<'_>, tokens: &[Token]) -> bool {
    tokens
        .iter()
        .rev()
        .take_while(|token| token.kind != TokenKind::Newline)
        .filter(|token| !matches!(token.kind, TokenKind::Indent | TokenKind::Dedent))
        .last()
        .is_some_and(|token| matches!(source.spelling(token), "namespace" | "from" | "import"))
}

fn push_token(
    source: &Source<'_>,
    tokens: &mut Vec<Token>,
    kind: TokenKind,
    start: usize,
    end: usize,
    attachment: Attachment,
) {
    tokens.push(Token {
        kind,
        span: Span::new(source.id, start, end),
        text: if source.capture {
            source.text[start..end].to_owned()
        } else {
            String::new()
        },
        attachment,
    });
}

fn attachment(line: &str, start: usize, end: usize) -> Attachment {
    let left = start > 0 && !line.as_bytes()[start - 1].is_ascii_whitespace();
    let right = end < line.len() && !line.as_bytes()[end].is_ascii_whitespace();
    match (left, right) {
        (false, false) => Attachment::Detached,
        (true, false) => Attachment::Left,
        (false, true) => Attachment::Right,
        (true, true) => Attachment::Both,
    }
}

fn extend_token(source: &Source<'_>, token: &mut Token, end: usize) {
    if source.capture {
        token.text.push_str(&source.text[token.span.end..end]);
    }
    token.span.end = end;
}
