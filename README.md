# Terrane

![High-level source. Native output.](docs/assets/readme-hero.svg)

Terrane is an experimental programming language for writing native software. You write indentation-sensitive source with static types, value semantics, and explicit contracts. Terrane emits readable Rust, then Cargo and rustc build a native executable. There’s no interpreter or VM, and you can inspect the code that actually gets compiled.

[Quick start](#quick-start) · [The Terrane Book](https://github.com/streaky/terrane-manual/tree/main/tutorial-book) · [Reference](https://github.com/streaky/terrane-manual/tree/main/reference) · [Language scoreboard](https://streaky.github.io/terrane/published/scoreboards/language.html)

> **Experimental · Linux host · Build from source.** The language, CLI, and generated-code contracts are still evolving. There’s no finalized release distribution; Windows and macOS aren’t supported.
>
> **ESP firmware experiment:** [Try or contribute a board](#contribute-an-esp-board) for the ESP32-C3, ESP32-C6 or ESP32-H2. Firmware uses a synchronous, allocation-free subset, not the Linux runtime. `terrane build` only produces an ELF. `--flash` **replaces firmware**; back up your board first. Ordinary Linux builds need no ESP tools or hardware.

## Quick start

On Linux, install [Rust through rustup](https://rustup.rs/), a native linker and GNU Make. From the repository root, install the compiler and language server. The checkout selects the [Rust toolchain](rust-toolchain.toml).

```sh
make install
export PATH="$HOME/.local/bin:$PATH"
terrane toolchain install
terrane --version
```

`make install` uses Cargo to install both tools under `~/.local/bin` by default. Use `make install-cli` or `make install-language-server` for just one. To change the destination, set `CARGO_INSTALL_ROOT` or pass `make install PREFIX=/path/to/prefix` and put that prefix's `bin` directory on `PATH`. An explicit `PREFIX` takes precedence.

`terrane toolchain install` asks rustup for the stable build tools and the nightly Rustdoc tools (including `rust-src`) pinned by this Terrane binary. It skips requirements already installed. In CI or an offline environment, use `terrane toolchain check` to verify the image without downloading anything.

The [VS Code extension](editors/vscode/) does not ship a server. For remote workspaces, install the tools on the remote host. Make sure the install directory is on the extension host's `PATH`, or set `terrane.server.path` to the absolute executable path. Reload the window after installing or updating the server.

`terrane fetch <package>` downloads the crates in the package's and build-time consumers' projection locks without compiling them. It does not fetch every Rust support crate needed by generated code. To prepare an offline builder, also run `terrane build <package>` once while connected with the same target, profile, and Cargo cache you will use offline.

Save this as `total.trn`:

```terrane
namespace example

from /core/collections import list

function sum int; values list of int
  total = 0
  for value in values
    total = total + value
  return total

function main;
  values = list; 10, 12, 20
  total = sum; values
  print; "Total: {total}"
```

```console
$ terrane run total.trn
Total: 42
```

`terrane check total.trn` validates the program, `terrane build total.trn` prints the path to its native executable, and `terrane rust -o total.rs total.trn` writes the Rust for inspection, with a support sidecar when needed. Add `--release` to `build` or `run` to optimize the program.

<details>
<summary>Turn this into a multi-file package</summary>

Put the same source in `example/src/main.trn` and save this as `example/package.toml`:

```toml
package = "example"

[namespaces]
example = "src"
```

Run `terrane run example` from the parent directory. Commands accept a package directory, manifest, or standalone source file. Ignore generated `**/.trn/` directories in Git; if the package uses Rust dependencies, commit `terrane-dependencies.lock`. See the [package manifest reference](https://github.com/streaky/terrane-manual/blob/main/reference/records/packages/package-manifest.yaml) for configuration and the [CLI reference](https://github.com/streaky/terrane-manual/blob/main/reference/records/packages/command-line.yaml) for standalone scripts and other workflows.

</details>

## What makes it Terrane?

**Objects without a mandatory heap model.** Everything is an object in Terrane’s semantics, but a value needn’t become a heap object. Integers can use machine scalars, calls can lower directly to Rust, and independent values can share copy-on-write storage until mutation. The compiler chooses the representation without changing what the source means.

**Rust libraries through Terrane contracts.** Declare an exact crate version, its features, and required effects in `package.toml`, then import the supported API from `/deps/<alias>/…`. This is called *projection*: the compiler exposes Terrane declarations while retaining the native types and checking supported ownership, borrowing, and error crossings. It reports unsupported calls instead of silently substituting an adapter. See the [Rust dependency guide](https://github.com/streaky/terrane-manual/blob/main/reference/records/packages/rust-dependencies.yaml) for the workflow, Linux sandbox requirements, and explicit native escape hatches.

**Native tools that work in source terms.** `terrane test` runs unit, integration, and end-to-end tests in isolated native processes. The [VS Code extension](editors/vscode/) provides compiler-backed editing; the [LLDB-backed debugger](https://github.com/streaky/terrane-manual/blob/main/reference/records/tooling/debugging.yaml) maps frames and locals back to Terrane. The [profiler](https://github.com/streaky/terrane-manual/blob/main/reference/records/tooling/profiling.yaml) captures CPU samples, allocations, and process-memory timelines, with source attribution where the capture provides it.

## What you can use today

| Area | Implemented |
| --- | --- |
| Types and behavior | Classes, interfaces, traits, generics, closures, payload enums with exhaustive matching, optional and union types, reflection |
| Values and ownership | Exact adaptive integers, Unicode strings, typed collections, copy-on-write values, references, explicit moves, deterministic destruction |
| Errors and concurrency | Typed throwable errors and `throws` contracts, async functions, structured task scopes, cancellation, deadlines, channels, async selection |
| Standard library | Capability-gated filesystem and process operations, streams, JSON and safe YAML, codecs, TLS, networking, structured logging |
| Packages and tooling | Terrane libraries, projected Rust dependencies, authored Rust modules and C ABI boundaries, build-time source generation, formatting, native testing, debugging, profiling |

The [language scoreboard](https://streaky.github.io/terrane/published/scoreboards/language.html) links features to their implementation evidence. The [current limitations](https://github.com/streaky/terrane-manual/blob/main/reference/records/tooling/current-limitations.yaml) cover known gaps and workarounds. The [roadmap](docs/compiler-plan.md#7-active-milestone-roadmap) tracks broader Rust API coverage, release hardening, and offline projection distribution.

## Contribute an ESP board

Firmware packages declare `target = "firmware"` and the logical pins they need, for example `required-pins = ["uart-tx", "uart-rx"]` in the [UART probe](tests/fixtures/firmware/package.toml). The person building the package chooses the wiring. Pass `--board` to every `check`, `rust` or `build`; there is no saved default or USB-based guess. Terrane rejects missing pins before compilation.

To ship the same source for several boards, build once per board without editing the package. For example, `terrane build --board waveshare-esp32-c6-dev-kit-n8 tests/fixtures/firmware` prints the path of the release ELF. Distinct wiring maps keep separate outputs even on the same chip. For binary releases, copy each ELF to a filename labelled with its board and include the board file if it isn't bundled.

For a board using a supported chip, the PR can be **one TOML file**. Start with the [Waveshare ESP32-C6 definition](crates/terrane-compiler/src/boards/waveshare-esp32-c6-dev-kit-n8.toml). Copy it to `my-board.toml` outside the compiler sources and edit `chip` and `[pins]` from the board schematic. Use GPIO numbers, not header positions. Check reserved, flash and boot-strapping pins yourself. Give each pin a unique lowercase kebab-case name and number. The [UART probe](tests/fixtures/firmware/) needs `uart-tx` and `uart-rx`; omit `rgb` if there is no addressable pixel.

From the checkout, use a current `terrane` on `PATH`. Install `riscv32imc-unknown-none-elf` for `esp32c3`, or `riscv32imac-unknown-none-elf` for `esp32c6` and `esp32h2`. Test the file directly before rebuilding the compiler:

```sh
rustup target add riscv32imac-unknown-none-elf
terrane check --board ./my-board.toml tests/fixtures/firmware
terrane build --board ./my-board.toml tests/fixtures/firmware
```

These commands don't open a serial port. To test on hardware, back up the board, install `espflash` 4.x, then explicitly add `--flash /dev/serial/by-id/…` before the package path. The probe prints `Terrane <chip> ready` once a second on UART0 at 115200 8N1. A successful build alone cannot verify wiring.

Save the file as `crates/terrane-compiler/src/boards/<vendor-model>.toml` using a lowercase kebab-case filename. Include a schematic link or revision in a comment. There's no registry to edit. Run the board tests, rebuild the CLI, and check the name without the extension:

```sh
cargo test -p terrane-compiler --lib firmware::tests
cargo build --release -p terrane-cli --bin terrane
export PATH="$PWD/target/release:$PATH"
terrane build --board vendor-model tests/fixtures/firmware
```

Report the commands and any hardware observations in the PR. New chip families and new peripheral drivers are separate work, not board settings.

## Where next?

- **Contribute:** See [Developing Terrane](docs/developing.md) for building the compiler, running focused tests, refreshing scoreboards, and collecting coverage.

## License

Terrane is dual-licensed under the [Apache License 2.0](LICENSE-APACHE) and the [MIT license](LICENSE-MIT), at your option.
