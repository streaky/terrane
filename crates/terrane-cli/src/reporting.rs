use std::borrow::Cow;
use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::Value;
use terrane_compiler::{
    CompilationFailure, Diagnostic, PackageLoadError, Severity, SourceFile, Span,
};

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
    Native(Vec<ReportedDiagnostic>),
}

impl FailureMessage {
    pub(super) fn into_text(self) -> String {
        match self {
            Self::Text(message) => message,
            structured => structured.to_string(),
        }
    }

    pub(super) fn append_diagnostics(self, path: &Path, reported: &mut Vec<ReportedDiagnostic>) {
        match self {
            Self::Text(mut message) => {
                message.truncate(message.trim_end().len());
                reported.push(ReportedDiagnostic::unlocated(
                    path.to_owned(),
                    None,
                    message,
                ));
            }
            Self::Diagnostic {
                path,
                code,
                message,
            } => {
                reported.push(ReportedDiagnostic::unlocated(path, Some(code), message));
            }
            Self::Compilation(failure) => {
                reported.extend(failure.diagnostics.into_iter().map(|diagnostic| {
                    ReportedDiagnostic::from_diagnostic(&failure.source, diagnostic)
                }));
            }
            Self::PackageLoad(errors) => {
                reported.extend(errors.into_iter().map(|error| {
                    ReportedDiagnostic::from_diagnostic(&error.source, error.diagnostic)
                }));
            }
            Self::Native(diagnostics) => reported.extend(diagnostics),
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
                for diagnostic in &failure.diagnostics {
                    formatter.write_str(&diagnostic.render(&failure.source))?;
                }
                Ok(())
            }
            Self::PackageLoad(errors) => {
                for error in errors {
                    formatter.write_str(&error.diagnostic.render(&error.source))?;
                }
                Ok(())
            }
            Self::Native(diagnostics) => {
                for diagnostic in diagnostics {
                    write!(formatter, "{}:", diagnostic.path.display())?;
                    if let Some((line, column)) = diagnostic.location {
                        write!(formatter, "{line}:{column}:")?;
                    }
                    formatter.write_str(" ")?;
                    formatter.write_str(diagnostic.severity_name())?;
                    if let Some(code) = &diagnostic.code {
                        write!(formatter, "[{code}]")?;
                    }
                    writeln!(formatter, ": {}", diagnostic.message)?;
                    if let Some(help) = &diagnostic.help {
                        writeln!(formatter, "  help: {help}")?;
                    }
                }
                Ok(())
            }
        }
    }
}

#[derive(Debug)]
pub(super) struct ReportedDiagnostic {
    code: Option<Cow<'static, str>>,
    severity: Severity,
    message: String,
    path: PathBuf,
    location: Option<(usize, usize)>,
    help: Option<String>,
}

impl ReportedDiagnostic {
    pub(super) fn unlocated(path: PathBuf, code: Option<&'static str>, message: String) -> Self {
        Self {
            code: code.map(Cow::Borrowed),
            severity: Severity::Error,
            message,
            path,
            location: None,
            help: None,
        }
    }

    pub(super) fn new(source: &SourceFile, diagnostic: &Diagnostic) -> Self {
        Self::from_diagnostic(source, diagnostic.clone())
    }

    fn from_diagnostic(source: &SourceFile, diagnostic: Diagnostic) -> Self {
        Self {
            code: Some(diagnostic.code),
            severity: diagnostic.severity,
            message: diagnostic.message,
            path: source.path().to_owned(),
            location: diagnostic
                .primary
                .map(|span| source.line_column(span.start)),
            help: diagnostic.help,
        }
    }

    pub(super) fn native(message: &Value, origin: Option<(&SourceFile, Span)>) -> Option<Self> {
        let severity = match message["level"].as_str()? {
            "error" => Severity::Error,
            "warning" => Severity::Warning,
            _ => return None,
        };
        let (path, location) = if let Some((source, span)) = origin {
            (
                source.path().to_owned(),
                Some(source.line_column(span.start)),
            )
        } else {
            primary_native_spans(message)
                .find_map(|span| {
                    let path = PathBuf::from(span["file_name"].as_str()?);
                    let location = span["line_start"]
                        .as_u64()
                        .zip(span["column_start"].as_u64())
                        .and_then(|(line, column)| {
                            Some((usize::try_from(line).ok()?, usize::try_from(column).ok()?))
                        });
                    Some((path, location))
                })
                .unwrap_or_else(|| (PathBuf::from("<generated Rust>"), None))
        };
        let mut help = String::new();
        for child in message["children"].as_array().into_iter().flatten() {
            if child["level"] == "help"
                && let Some(text) = child["message"].as_str()
            {
                if !help.is_empty() {
                    help.push('\n');
                }
                help.push_str(text);
            }
        }
        let code = message["code"]["code"]
            .as_str()
            .map(|code| Cow::Owned(code.to_owned()))
            .or_else(|| {
                (severity == Severity::Error).then_some(Cow::Borrowed(if origin.is_some() {
                    "S9003"
                } else {
                    "S9002"
                }))
            });
        Some(Self {
            code,
            severity,
            message: message["rendered"]
                .as_str()
                .map(str::trim_end)
                .or_else(|| message["message"].as_str())?
                .to_owned(),
            path,
            location,
            help: (!help.is_empty()).then_some(help),
        })
    }

    pub(super) fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    fn severity_name(&self) -> &'static str {
        match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }

    pub(super) fn to_json(&self) -> Value {
        serde_json::json!({
            "code": self.code,
            "severity": self.severity_name(),
            "message": self.message,
            "path": self.path.to_string_lossy(),
            "line": self.location.map(|(line, _)| line),
            "column": self.location.map(|(_, column)| column),
            "help": self.help,
        })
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

    // Native reports can already have a location and may not have a code. Compare
    // the overlapping formats without adding a compiler API or allocating a
    // compiler diagnostic just to render a CLI failure.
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

    #[test]
    fn native_diagnostics_match_compiler_rendering() {
        let source = SourceFile::new(0, PathBuf::from("input.trn"), "first\nsecond".to_owned());
        let span = Span::new(0, 7, 8);
        let warning = ReportedDiagnostic::native(
            &serde_json::json!({
                "level": "warning",
                "code": { "code": "unused_variables" },
                "message": "unused variable",
                "children": [{ "level": "help", "message": "remove the binding" }],
            }),
            Some((&source, span)),
        )
        .unwrap();
        let compiler_warning = Diagnostic::warning("unused_variables", "unused variable", span)
            .with_help("remove the binding");

        let generated = SourceFile::new(0, PathBuf::from("<generated Rust>"), String::new());
        let error = ReportedDiagnostic::native(
            &serde_json::json!({ "level": "error", "message": "build failed" }),
            None,
        )
        .unwrap();
        let compiler_error = Diagnostic::unlocated_error("S9002", "build failed");

        assert_eq!(
            FailureMessage::Native(vec![warning, error]).into_text(),
            compiler_warning.render(&source) + &compiler_error.render(&generated),
        );
    }

    #[test]
    fn native_warning_without_code_omits_brackets() {
        let warning = ReportedDiagnostic::native(
            &serde_json::json!({ "level": "warning", "message": "unused variable" }),
            None,
        )
        .unwrap();

        assert_eq!(
            FailureMessage::Native(vec![warning]).into_text(),
            "<generated Rust>: warning: unused variable\n",
        );
    }
}
