use std::path::Path;
use std::process::{Command, Stdio};

use terrane_compiler::BuildTarget;
use terrane_compiler::firmware::{Board, EspChip};

use super::CliFailure;

pub(super) fn select(
    target: &mut BuildTarget,
    selection: Option<&str>,
) -> Result<Option<EspChip>, CliFailure> {
    let BuildTarget::Firmware(board) = target else {
        if selection.is_some() {
            return Err(CliFailure::usage_with(
                "`--board` requires a firmware package",
            ));
        }
        return Ok(None);
    };
    if let Some(name) = selection {
        *board = if name.ends_with(".toml") {
            let text = std::fs::read_to_string(name).map_err(|error| {
                CliFailure::package(format!("cannot read board {name}: {error}"))
            })?;
            Board::parse(&text)
                .map_err(|error| CliFailure::package(format!("invalid board {name}: {error}")))?
        } else {
            Board::named(name).map_err(CliFailure::package)?
        };
    }
    Ok(Some(board.chip))
}

pub(super) fn configure_cargo(cargo: &mut Command, chip: EspChip) {
    // Host flags (including coverage instrumentation) cannot be applied to bare metal.
    cargo
        .args(["--target", chip.rust_target()])
        .env_remove("RUSTFLAGS")
        .env("CARGO_ENCODED_RUSTFLAGS", "-Clink-arg=-Tlinkall.x");
}

pub(super) fn flash(chip: EspChip, artifact: &Path, port: &Path) -> Result<(), CliFailure> {
    // Resolve by-id links so espflash can identify the native USB Serial/JTAG interface.
    let device = port.canonicalize().map_err(|error| {
        CliFailure::backend(format!(
            "cannot resolve serial port {}: {error}",
            port.display()
        ))
    })?;
    let status = Command::new("espflash")
        .args([
            "flash",
            "--chip",
            chip.name(),
            "--non-interactive",
            "--skip-update-check",
            "--port",
        ])
        .arg(device)
        .arg(artifact)
        .stdout(Stdio::from(std::io::stderr()))
        .status()
        .map_err(|error| {
            CliFailure::backend(format!(
                "cannot start espflash: {error}; install espflash 4.x to deploy"
            ))
        })?;
    if !status.success() {
        return Err(CliFailure::backend(format!(
            "espflash failed on {}: {status}",
            port.display()
        )));
    }
    Ok(())
}
