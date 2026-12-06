//! Check independent paths in one process and report one JSON result per path.

use std::ffi::OsString;
use std::io::{self, BufRead as _, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use terrane_compiler::{Diagnostic, SourceFile};

use super::{CliCommand, CliFailure, ParsedInput, run_package_command};

#[derive(Debug)]
pub(super) struct ReportedDiagnostic {
    code: String,
    pub(super) message: String,
    path: String,
    line: Option<usize>,
    column: Option<usize>,
}

impl ReportedDiagnostic {
    pub(super) fn new(source: &SourceFile, diagnostic: &Diagnostic) -> Self {
        let (line, column) = diagnostic.primary.map_or((None, None), |span| {
            let (line, column) = source.line_column(span.start);
            (Some(line), Some(column))
        });
        Self {
            code: diagnostic.code.to_string(),
            message: diagnostic.message.clone(),
            path: source.path().to_string_lossy().into_owned(),
            line,
            column,
        }
    }

    fn into_json(self) -> serde_json::Value {
        serde_json::json!({
            "code": self.code,
            "message": self.message,
            "path": self.path,
            "line": self.line,
            "column": self.column,
        })
    }
}

pub(super) fn run(paths: &[OsString]) -> Result<ExitCode, CliFailure> {
    // Reuse compiler preparation across requests without bypassing the normal
    // Terrane and native checks for each path.
    terrane_compiler::with_check_batch(|| run_paths(paths))
}

fn run_paths(paths: &[OsString]) -> Result<ExitCode, CliFailure> {
    let mut all_ok = true;
    let mut output = BufWriter::new(io::stdout().lock());
    if paths.is_empty() {
        let mut input = io::stdin().lock();
        let mut line = String::new();
        while input.read_line(&mut line).map_err(|error| {
            CliFailure::package(format!("cannot read batch check path: {error}"))
        })? != 0
        {
            let path = line.strip_suffix('\n').map_or(line.as_str(), |path| {
                path.strip_suffix('\r').unwrap_or(path)
            });
            all_ok &= write_result(Path::new(path), &mut output)?;
            line.clear();
        }
    } else {
        for path in paths {
            all_ok &= write_result(Path::new(path), &mut output)?;
        }
    }
    Ok(if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn write_result(path: &Path, output: &mut impl Write) -> Result<bool, CliFailure> {
    let parsed = ParsedInput {
        input_path: path.to_path_buf(),
        ..ParsedInput::default()
    };
    let mut reported = Vec::new();
    let result = run_package_command(
        &[],
        CliCommand::Check,
        parsed,
        None,
        None,
        Some(&mut reported),
    );
    let ok = result.is_ok();
    let mut diagnostics = reported
        .into_iter()
        .map(ReportedDiagnostic::into_json)
        .collect::<Vec<_>>();
    if let Err(failure) = result {
        if failure.diagnostics.is_empty() {
            diagnostics.push(serde_json::json!({
                "code": null,
                "message": failure.message.trim_end(),
                "path": path.to_string_lossy(),
                "line": null,
                "column": null,
            }));
        } else {
            diagnostics.extend(
                failure
                    .diagnostics
                    .into_iter()
                    .map(ReportedDiagnostic::into_json),
            );
        }
    }
    let row = serde_json::json!({
        "path": path.to_string_lossy(),
        "ok": ok,
        "diagnostics": diagnostics,
    });
    serde_json::to_writer(&mut *output, &row).map_err(|error| {
        CliFailure::package(format!("cannot encode batch check result: {error}"))
    })?;
    output
        .write_all(b"\n")
        .and_then(|()| output.flush())
        .map_err(|error| {
            CliFailure::package(format!("cannot write batch check result: {error}"))
        })?;
    Ok(ok)
}
