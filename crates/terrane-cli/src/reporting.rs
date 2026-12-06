use std::fmt;
use std::path::PathBuf;

use serde_json::Value;
use terrane_compiler::{CompilationFailure, PackageLoadError};

#[derive(Debug)]
pub(super) enum FailureMessage {
    Text(String),
    Diagnostic {
        path: PathBuf,
        code: &'static str,
        message: String,
    },
    Compilation(Box<CompilationFailure>),
    PackageLoad(Vec<PackageLoadError>),
}

impl FailureMessage {
    pub(super) fn into_text(self) -> String {
        match self {
            Self::Text(message) => message,
            structured => structured.to_string(),
        }
    }
}

impl fmt::Display for FailureMessage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(message) => formatter.write_str(message),
            Self::Diagnostic {
                path,
                code,
                message,
            } => {
                writeln!(formatter, "{}: error[{code}]: {message}", path.display())
            }
            Self::Compilation(failure) => {
                for (source, diagnostic) in failure.located_diagnostics() {
                    formatter.write_str(&diagnostic.render(source))?;
                }
                Ok(())
            }
            Self::PackageLoad(errors) => {
                for error in errors {
                    formatter.write_str(&error.diagnostic.render(&error.source))?;
                }
                Ok(())
            }
        }
    }
}

pub(super) fn primary_native_spans(message: &Value) -> impl Iterator<Item = &Value> {
    message["spans"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|span| span["is_primary"] == true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_compiler::{Diagnostic, SourceFile};

    #[test]
    fn unlocated_cli_error_matches_compiler_rendering() {
        let source = SourceFile::new(0, PathBuf::from("input.trn"), String::new());
        let compiler = Diagnostic::unlocated_error("S9001", "build failed");
        let cli = FailureMessage::Diagnostic {
            path: source.path().to_owned(),
            code: "S9001",
            message: "build failed".to_owned(),
        };

        assert_eq!(cli.into_text(), compiler.render(&source));
    }
}
