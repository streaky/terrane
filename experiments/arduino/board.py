"""Build the Terrane pulse library for an Arduino UNO R4 WiFi.

From this directory in the Terrane checkout:
  cargo run --locked --bin terrane -- test .    # host only, no board tools
  rustup target add thumbv7em-none-eabihf
  arduino-cli core install arduino:renesas_uno@1.6.0
  python board.py build                         # no device access
  arduino-cli board list
  python board.py upload PORT                   # replace sketch, then verify
  python board.py verify PORT                   # probe without flashing

Use Arduino CLI 1.x on PATH or in .trn/bin. Upload and verify require pyserial.
Only the generated library goes into the no_std bridge. Arduino supplies the
startup code, linker script, timer, serial port and LED driver.
"""

import argparse
import json
from pathlib import Path
import shutil
import subprocess
import time

ROOT = Path(__file__).resolve().parent
OUT = ROOT / ".trn"
BUILD = OUT / "uno"
BOARD = "arduino:renesas_uno:unor4wifi"


def build(cli):
    # Keep the compiler's output intact: hosted dependencies must fail the ARM build.
    obj = OUT / "pulse.o"
    subprocess.run(
        ["cargo", "run", "--quiet", "--locked", "--bin", "terrane", "--",
         "rust", "--require-canonical-rust", "-o", OUT / "pulse.rs", "."],
        cwd=ROOT, check=True,
    )
    rustc = ["rustc", "--edition=2024", "--crate-type=lib", "--emit=obj",
             "--target=thumbv7em-none-eabihf", "-Ctarget-cpu=cortex-m4", "-Copt-level=s",
             "-Cpanic=abort", "-Dwarnings", "bridge.rs", "-o", obj]
    if cache := shutil.which("sccache"):
        rustc.insert(0, cache)
    subprocess.run(rustc, cwd=ROOT, check=True)
    # The external object is not a sketch source tracked by Arduino's build cache.
    subprocess.run(
        [cli, "compile", "--fqbn", BOARD, "--build-path", BUILD, "--clean",
         "--build-property", f'compiler.c.elf.extra_flags="{obj.as_posix()}"', "uno"],
        cwd=ROOT, check=True,
    )


def require_board(cli, port):
    listing = subprocess.check_output([cli, "board", "list", "--json"], cwd=ROOT)
    for device in json.loads(listing)["detected_ports"]:
        if device["port"]["address"] == port and any(
            board["fqbn"] == BOARD for board in device.get("matching_boards", [])
        ):
            return
    raise SystemExit(f"No UNO R4 WiFi identified at {port}; check `arduino-cli board list`.")


def verify(connection):
    # Allow the sketch to start after the bootloader releases the serial port.
    time.sleep(2)
    connection.reset_input_buffer()
    for pattern in range(256):
        connection.write(bytes([pattern]))
        reply = connection.read(2)
        high, low = divmod(pattern, 128)
        expected = bytes([low * 2 + high, high])
        if reply != expected:
            raise SystemExit(f"Pattern {pattern:#04x}: expected next state and LED pin "
                             f"{expected.hex(' ')}, got {reply.hex(' ') or 'timeout'}")
    connection.write(b"\xa0")  # Leave the repeating double flash running.
    if connection.read(2) != b"\x41\x01":
        raise SystemExit("Could not restore the heartbeat pattern.")
    print("All 256 Terrane transitions and LED pin readbacks passed; heartbeat restored.")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("build")
    commands.add_parser("upload").add_argument("port")
    commands.add_parser("verify").add_argument("port")
    args = parser.parse_args()
    cli = shutil.which("arduino-cli") or shutil.which("arduino-cli", path=str(OUT / "bin"))
    if not cli:
        parser.error("Install arduino-cli on PATH or in .trn/bin.")
    if args.command == "build":
        build(cli)
        return

    import serial

    if args.command == "upload":
        build(cli)
    require_board(cli, args.port)
    if args.command == "upload":
        subprocess.run(
            [cli, "upload", "--fqbn", BOARD, "--port", args.port, "--build-path", BUILD, "uno"],
            cwd=ROOT, check=True,
        )
    with serial.Serial(args.port, 115200, timeout=2, write_timeout=2) as connection:
        verify(connection)


if __name__ == "__main__":
    main()
