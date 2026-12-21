"""Run a Terrane marquee and heartbeat on an Arduino UNO R4 WiFi.

From this directory in the Terrane checkout:
  cargo run --locked --bin terrane -- test .    # host only, no board tools
  rustup target add thumbv7em-none-eabihf
  arduino-cli core install arduino:renesas_uno@1.6.0
  python board.py build                         # no device access
  arduino-cli board list
  python board.py upload PORT                   # replace sketch, then verify
  python board.py verify PORT                   # probe, restore TERRANE and heart
  python board.py message PORT "HELLO R4 *"     # * draws a heart
  python board.py draw PORT < picture.txt       # eight 12-character rows of . and #
  python board.py frame PORT                    # print the live scan buffer

Use Arduino CLI 1.x on PATH or in .trn/bin. Serial commands require pyserial.
Only the generated library goes into the no_std bridge. Arduino supplies the
startup code, linker script, timer, serial port and LED driver.
"""

import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parent
OUT = ROOT / ".trn"
BUILD = OUT / "uno"
BOARD = "arduino:renesas_uno:unor4wifi"
GLYPHS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 !*-./:?"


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


def columns(rows):
    return bytes(sum((row[x] == "#") << y for y, row in enumerate(rows)) for x in range(12))


def display(connection, command):
    connection.write(command + b"\n")
    if connection.read(1) != b"+":
        raise SystemExit("Matrix command failed; check the firmware and matrix timer.")


def frame(connection):
    connection.write(b"F\n")
    pixels = connection.read(12)
    if len(pixels) != 12:
        raise SystemExit("Could not read the matrix scan buffer.")
    # The driver scans the low bit of each byte first, across row boundaries.
    bits = int.from_bytes(pixels, "little")
    return ["".join("#" if bits & (1 << (12 * y + x)) else "." for x in range(12))
            for y in range(8)]


def verify(connection):
    # Include both corners, all eight rows and non-byte-aligned row boundaries.
    picture = ["#..........#", ".#........#.", "..#......#..", "...#....#...",
               "....#..#....", ".....##.....", "............", "############"]
    display(connection, b"D" + columns(picture).hex().encode())
    if frame(connection) != picture:
        raise SystemExit("The matrix scan buffer did not match the picture.")

    for pattern in range(256):
        connection.write(f"P{pattern:02x}\n".encode())
        reply = connection.read(2)
        high, low = divmod(pattern, 128)
        expected = bytes([low * 2 + high, high])
        if reply != expected:
            raise SystemExit(f"Pattern {pattern:#04x}: expected next state and LED pin "
                             f"{expected.hex(' ')}, got {reply.hex(' ') or 'timeout'}")
    connection.write(b"Pa0\n")  # Leave the repeating double flash running.
    if connection.read(2) != b"\x41\x01":
        raise SystemExit("Could not restore the heartbeat pattern.")
    print("All 256 Terrane transitions and LED pin readbacks passed; heartbeat restored.")

    # Wait for the entire T and heart to scroll into view on the board's clock.
    expected = ["#####.......", "..#....#.#..", "..#...#####.", "..#...#####.",
                "..#...#####.", "..#....###..", "..#.....#...", "............"]
    display(connection, b"MT*")
    deadline = time.monotonic() + 2
    while frame(connection) != expected:
        if time.monotonic() >= deadline:
            raise SystemExit("Did not see the expected scrolling T and heart.")
        time.sleep(0.02)
    display(connection, b"MTERRANE *")
    print("Static picture and scrolling T and heart matched the matrix scan buffer.")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("build")
    commands.add_parser("upload").add_argument("port")
    commands.add_parser("verify").add_argument("port")
    message = commands.add_parser("message")
    message.add_argument("port")
    message.add_argument("text", help=f"1–64 characters from {GLYPHS} (case insensitive)")
    commands.add_parser("draw").add_argument("port")
    commands.add_parser("frame").add_argument("port")
    args = parser.parse_args()
    if args.command == "message":
        text = args.text.upper()
        if not args.text.isascii() or not 1 <= len(text) <= 64 or any(c not in GLYPHS for c in text):
            parser.error(f"Use 1–64 characters from {GLYPHS} (case insensitive).")
    elif args.command == "draw":
        rows = sys.stdin.read().splitlines()
        if len(rows) != 8 or any(len(row) != 12 or set(row) - {".", "#"} for row in rows):
            parser.error("Supply eight rows of twelve . or # characters on stdin.")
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
        if args.command == "upload":
            time.sleep(2)  # Let the sketch start after the bootloader releases the port.
        connection.reset_input_buffer()
        if args.command == "message":
            display(connection, b"M" + text.encode())
        elif args.command == "draw":
            display(connection, b"D" + columns(rows).hex().encode())
        elif args.command == "frame":
            print("\n".join(frame(connection)))
        else:
            verify(connection)


if __name__ == "__main__":
    main()
