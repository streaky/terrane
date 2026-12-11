use crate::tokens::LexedSource;
use crate::{Diagnostic, SourceFile};

pub(crate) use terrane_lexer::{
    DOCUMENTATION_OPENER, DocumentationIndent, block_string, unescape_bytes,
};
pub use terrane_lexer::{interpreted_text, string_literal_value};

/// The token stream and diagnostics produced by a recovering lexical scan.
#[derive(Clone, Debug)]
pub struct LexOutput {
    pub lexed: LexedSource,
    pub diagnostics: Vec<Diagnostic>,
}

/// Tokenizes one UTF-8 Terrane source file.
///
/// # Errors
///
/// Returns every lexical diagnostic found while scanning the source.
pub fn lex(source: &SourceFile) -> Result<LexedSource, Vec<Diagnostic>> {
    let output = lex_recovering(source);
    if output.diagnostics.is_empty() {
        Ok(output.lexed)
    } else {
        Err(output.diagnostics)
    }
}

/// Tokenizes source while retaining useful tokens when diagnostics are present.
#[must_use]
pub fn lex_recovering(source: &SourceFile) -> LexOutput {
    let output = terrane_lexer::lex_recovering(source.id(), source.text());
    LexOutput {
        lexed: output.lexed,
        diagnostics: output
            .diagnostics
            .into_iter()
            .map(|error| Diagnostic {
                severity: crate::diagnostic::Severity::Error,
                code: error.code.into(),
                message: error.message,
                primary: Some(error.span),
                help: error.help,
            })
            .collect(),
    }
}
