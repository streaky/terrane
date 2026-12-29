use std::path::Path;
use std::process::{Command, Stdio};

use super::CliFailure;

pub(super) const TARGET: &str = "riscv32imac-unknown-none-elf";

pub(super) fn configure_cargo(cargo: &mut Command) {
    // Host flags (including coverage instrumentation) cannot be applied to bare metal.
    cargo
        .args(["--target", TARGET])
        .env_remove("RUSTFLAGS")
        .env("CARGO_ENCODED_RUSTFLAGS", "-Clink-arg=-Tlinkall.x");
}

pub(super) fn flash(artifact: &Path, port: &Path) -> Result<(), CliFailure> {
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
            "esp32c6",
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
