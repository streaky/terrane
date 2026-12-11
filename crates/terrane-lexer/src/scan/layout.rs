use super::line::push_token;
use super::{Diagnostics, LexDiagnostic, Source};
use crate::Span;
use crate::tokens::{Attachment, Token, TokenKind};

#[derive(Clone, Copy)]
pub(super) enum BlockLayout {
    Statement,
    Arguments,
    Chain,
    Continuation,
}

impl BlockLayout {
    pub(super) fn argument(self) -> bool {
        matches!(self, Self::Arguments | Self::Continuation)
    }
}

/// A parameter list is introduced by the semicolon of a callable header, not
/// by a function type in an earlier binding annotation or argument.
pub(super) fn opens_parameter_list(source: &Source<'_>, tokens: &[Token]) -> bool {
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

pub(super) fn sync_block_layouts(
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

pub(super) fn callable_header(source: &Source<'_>, tokens: &[Token]) -> bool {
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

pub(super) fn check_indent(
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

pub(super) fn emit_indentation(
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

pub(super) fn indentation_len(line: &str) -> usize {
    line.bytes()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count()
}
