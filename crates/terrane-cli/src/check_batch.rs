//! Check independent paths in one process and report one JSON result per path.

use std::ffi::OsString;
use std::io::{self, BufRead as _, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use super::{CliCommand, CliFailure, ParsedInput, run_package_command};

pub(super) fn run(paths: &[OsString]) -> Result<ExitCode, CliFailure> {
    let (paths, literal_paths) = batch_paths(paths)?;
    // Reuse compiler preparation across requests without bypassing the normal
    // Terrane and native checks for each path.
    terrane_compiler::with_check_batch(|| run_paths(paths, literal_paths))
}

fn batch_paths(paths: &[OsString]) -> Result<(&[OsString], &[OsString]), CliFailure> {
    let (paths, literal_paths) = paths
        .iter()
        .position(|argument| argument == "--")
        .map_or((paths, &[][..]), |index| {
            (&paths[..index], &paths[index + 1..])
        });
    for argument in paths {
        if argument.as_encoded_bytes().starts_with(b"-") {
            return Err(CliFailure::usage_with(format!(
                "unexpected batch check option `{}`; use `--` before paths beginning with `-`",
                argument.to_string_lossy()
            )));
        }
    }
    Ok((paths, literal_paths))
}

fn run_paths(paths: &[OsString], literal_paths: &[OsString]) -> Result<ExitCode, CliFailure> {
    let mut all_ok = true;
    let mut output = BufWriter::new(io::stdout().lock());
    if paths.is_empty() && literal_paths.is_empty() {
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
        for path in paths.iter().chain(literal_paths) {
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
    if let Err(failure) = result {
        failure.message.append_diagnostics(path, &mut reported);
    }
    let row = serde_json::json!({
        "path": path.to_string_lossy(),
        "ok": ok,
        "diagnostics": reported.iter().map(super::ReportedDiagnostic::to_json).collect::<Vec<_>>(),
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
