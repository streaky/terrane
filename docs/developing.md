# Developing Terrane

This guide is for contributors to the compiler and its tooling. For writing Terrane programs, start with the [repository README](../README.md) and the [Terrane manual](https://github.com/streaky/terrane-manual).

## Before rejecting a Terrane program

> **Would this still be a Terrane error if the same program were lowered using a different valid Rust representation?**

Ask this before adding a diagnostic or turning an existing rejection into a language rule. A valid alternative must preserve the program’s observable behaviour, including ownership, mutation and failure order.

For example, using a reference after its owner has been destroyed violates a Terrane guarantee. Explain that guarantee in the diagnostic and enforce it consistently. By contrast, if a `try` block fails to compile only because a generated Rust closure captures a value, investigate how we lower `try` before asking the author to rewrite it.

Keep the protective check until the replacement preserves the guarantee on every exit. Test the distinction: the valid program should run, and the case that actually violates the guarantee should still be rejected.

## Build the compiler

The checkout selects its Rust toolchain in [`rust-toolchain.toml`](../rust-toolchain.toml). See the [current toolchain migration notes](rust-1.100-upgrade.md) for the Rust and Unicode compatibility details, and the [previous migration](rust-1.99-upgrade.md) for its projection and error-handling changes.

Run `make` or `make build` from the repository root to build both optimized binaries under `target/release/` without changing the installed tools. Use `make build-cli` or `make build-language-server` for just one. When you're ready to use a build in other projects, run [`make install`](../README.md#quick-start), `make install-cli` or `make install-language-server`. The install targets run Cargo themselves; no separate build step is required.

For a debug build of the compiler and a workspace lint check:

```sh
cargo build --locked --bin terrane
cargo clippy --workspace --all-targets -- -D warnings
```

Cargo displays a progress bar by default in this checkout. Set `CARGO_TERM_PROGRESS_WHEN=never` to disable it. Terrane's compiler-owned Cargo commands use `sccache` only with `TERRANE_SCCACHE=1`.

`terrane --version` (`terrane -V`) reports build identity and both Rust toolchains. Development builds include their Git branch and abbreviated commit when available. Cargo's `--release` selects an optimized Rust build; it does not designate a distribution build. Distributors can use `cargo build --locked --release --bin terrane --features release-build` to label the binary `release` and omit Git details. Both builds take the version from the workspace manifest. Rebuild checkout-local binaries when they warn that compiler inputs have changed; installed/copied binaries do not inspect a working tree.

### VS Code development

Keep the installed compiler and language server on `PATH` for ordinary projects. To try a checkout build in a trusted single-folder workspace, run `make build-language-server` and set that workspace's `terrane.server.path` to `target/release/terrane-language-server`. Use `terrane.debugger.path` to select a development CLI for debugging and source views. Reload the window after switching builds.

From `editors/vscode`, run `npm ci`, `npm run check` and `npx --yes @vscode/vsce package` to build the client-only VSIX. A server update needs a new server installation and window reload, not a new VSIX.

## Verify a change

If existing projects need an edit or a behaviour check, add a [language migration](language-migrations.md#recording-a-change) alongside the implementation. Include a way to find affected code, the before and after forms, exceptions and a focused check. Cover silent changes as well as diagnostics. This complements the manual changelog so projects can upgrade later without reconstructing the change from compiler history.

Run focused checks first. To select conformance cases by name fragment, use `TERRANE_CONFORMANCE_FILTER` (a single fragment or a comma-separated list):

```sh
TERRANE_CONFORMANCE_FILTER=time-exact-values \
  cargo test -p terrane-compiler --test conformance every_manifest_drives_a_conformance_case
```

Ordinary tests, conformance checks and coverage runs use the same Terrane cache as the CLI and editor. They honor `~/.terrane/config.yaml` and `TERRANE_CACHE_DIR`; the default is `~/.terrane/cache`. Conformance workers can share saved parsing and Rust dependency preparation. They still check each program and run its assertions, even on a warm cache.

Keep tests that intentionally corrupt or remove entries, exercise collection, or require a guaranteed cold start in a private cache. Use `tests/support/private_cache.rs` to run a single test in a child process, or `tests/support/cache_command.rs` when launching a command directly. Do not clear the user cache to measure a cold build.

- Keep regression programs minimal and self-contained under tracked fixtures. Debug package-shaped fixtures from disposable copies, not their tracked source directories. Workspace tests do not require local applications under `projects/`.
- Assert result classifications and failure details through structured reports rather than wording from human-readable summaries. Combine related CLI assertions when they can share one native build without losing a distinct failure case.
- Preserve native type and runtime boundaries with small local Rust witnesses. For example, `projected-generated-api-reexport` exercises a build-script-generated hidden owner and separate facade without pulling Godot into normal conformance. Real-crate compatibility evidence belongs in dedicated [native surveys](../tests/native-survey/) or application checks, not in claims about what those local fixtures prove. Small real Rustdoc inputs support focused cache-key tests without replacing real-sysroot coverage.
- Host-only Rustdoc fixtures must discover the host triple: selecting a hard-coded target also sets Cargo's `--target` and can accidentally require cross-compilation. Fixture registries may be symlinked into rejection cases; preserve shared API boundaries and exercise the dependent case family when reducing one.
- Keep profiling workloads long enough to collect meaningful samples and inspect fresh-source reports before changing a workload for comparison. The language-server package at `tests/fixtures/lsp-outside-namespace` covers documents outside package namespace roots.

## Refresh the test scoreboard

Run the timing collector from a clean, committed tree. Do not run competing Cargo processes during collection.

```sh
python docs/measure-test-times.py -- --workspace
```

The collector lists tests for the selected Cargo arguments before timing them and rejects fully qualified Rust test names longer than 80 characters, including module prefixes. Discovery may build the test targets; discovery time is not included in the measurements. The collector returns Cargo's exit status and still validates the collected rows before publishing, even with `--no-html`. It uses bounded parallelism; reduce `TERRANE_SCORECARD_JOBS` or `TERRANE_CONFORMANCE_JOBS` on constrained hosts. Commit the changes under `docs/published/scoreboards/tests/` together, including new and expired snapshots. The viewer itself only changes when its template, script or descriptive text changes.

The timing and Rust coverage drivers limit native builds separately from test workers. The default is **2 × 8**: up to two builds with up to eight Cargo jobs **each**. On smaller hosts the drivers divide available CPUs between builds, rounding down to at least one job per build. On a single CPU they run one build at a time. Queued builds wait before claiming a native cache directory, so they can reuse freshly built dependencies. Test execution, source checks and Cargo metadata queries do not occupy build slots.

Set `TERRANE_TEST_BUILDS` for the maximum simultaneous builds and `CARGO_BUILD_JOBS` for jobs per Cargo invocation, including discovery. For example, `TERRANE_TEST_BUILDS=1` can avoid duplicate work when many tests need the same cold dependencies. Alternatively, set `TERRANE_TEST_BUILD_JOBS` **instead of** `CARGO_BUILD_JOBS` to share jobs dynamically. A single busy build can borrow the entire pool. The outer Cargo build then uses at most eight jobs or the pool size, whichever is smaller. Use positive integers and keep the build count within the shared budget:

```sh
TERRANE_TEST_BUILD_JOBS=6 TERRANE_TEST_BUILDS=2 python docs/measure-test-times.py -- --workspace
```

The drivers set `CARGO_BUILD_JOBS` even when it was not supplied, so their calculated or explicitly selected limit overrides `[build] jobs` in Cargo configuration. Set `CARGO_BUILD_JOBS` explicitly to preserve a lower per-Cargo cap; it cannot be combined with the shared job pool.

In a shared pool, an abrupt build exit returns its admission job but may lose additional borrowed tokens for the rest of the run. The drivers warn at session end if tokens are unavailable; they may instead still be held by running descendants. Lost tokens are not replenished because an orphaned Cargo process could still hold them, making a refill exceed the budget. Restart the driver after stopping any remaining builds to restore the full pool.

The drivers record the settings in `runs.yaml` or `run.json`. These limits apply to one driver run, not to unrelated commands, plain `cargo test`, or individual linker threads.

To compare budgets locally, run the following from a checkout with the Cargo dependencies available offline. `2x8` means eight jobs per build; `2@8` means eight shared jobs. With no arguments the script compares the host-sized default with a shared pool of the same per-build size. Explicit configurations ignore ambient job limits. Use `--workers` to vary the number of simultaneous requests (default eight), `--repeat` for more samples, or `--json` for machine-readable results.

```sh
python tools/compare-test-builds.py 2x8 2@8 4x4
```

The script builds the checkout's debug CLI once outside the measurements. Each configuration runs the same debugger builds and small applications, checking their outputs. Each workload starts with a private empty Terrane cache under `temp-files/`, then builds new projects against that warmed cache. It does not clear your cache, flush the OS page cache or update the scoreboard. Compare wall time, child CPU time, dependency compilations, allocated native cache space and sampled peak `rust-lld` processes. A short link or a different linker can escape the samples. Timings vary with machine load; keep the machine otherwise idle.

On Btrfs, many linker threads waiting in `reserve_bytes` can indicate metadata pressure even when `df` shows ample data space. Check [device unallocated space and metadata usage](https://btrfs.readthedocs.io/en/latest/btrfs-filesystem.html) on the volumes holding the Cargo target and Terrane cache before retrying. Free bytes inside data block groups are not necessarily available to grow metadata. Clearing warm caches changes the workload and does not guarantee more unallocated space.

`tests/tests.csv` gives each test a stable numeric ID. `tests/runs.yaml` contains the last twelve run summaries in JSON-compatible YAML, plus older runs still needed by a test. Each `tests/timings/<run-id>.csv` stores the test ID, integer microseconds and status (`P`, `F`, `I`). The viewer uses each test’s latest eight observations, not just the last eight runs. Retired tests are hidden; their IDs remain reserved while historical snapshots reference them. Failed or partial runs preserve unobserved tests. Only a successful, unfiltered workspace run retires missing tests.

Serve `docs/published/scoreboards/` over HTTP and open `tests.html`. To view a single file offline, run `python docs/generate-test-scoreboard.py --standalone --output target/tests.html` and open that file directly. For scratch measurements, `--output` on the collector selects a data directory; the generator accepts that directory via `--input`.

To regenerate or verify the linked viewer and validate its data:

```sh
python docs/generate-test-scoreboard.py
python docs/generate-test-scoreboard.py --check
```

## Measure Rust implementation coverage

Coverage is a separate diagnostic run and does not update timing scoreboards. It measures handwritten Rust under `crates/*/src`, including support crates executed by generated conformance programs and native test runners. It is not Terrane source coverage. Use the checkout's selected Rust toolchain and matching LLVM tools:

```sh
rustup component add llvm-tools-preview
python tools/coverage.py
```

Open `target/coverage/index.html` in a browser for annotated source, execution counts, and next-uncovered navigation. Reports are self-contained. `--output <directory>` sets the exact report directory. Each run replaces the previous report, profiles, and executable coverage objects there but retains the reusable `build/` cache.

For individual test attribution, start with a focused selection:

```sh
python tools/coverage.py --per-test -- -p terrane-string-support --lib
python tools/coverage.py --filter tracked_native_testing_package_covers_all_tiers -- -p terrane-cli --test package_cli
TERRANE_CONFORMANCE_FILTER=time-exact-values python tools/coverage.py -- -p terrane-compiler --test conformance
```

Arguments after `--` select Cargo packages or targets; `--filter` selects Rust test names. Without a Cargo selection the runner uses `--workspace`. Per-test mode runs each non-ignored Rust test in its own process, showing linked reports, duration, executed-function footprint, unique functions within the selection, and overlap. Function identity uses canonical source ranges. Overlap can guide review, but it does not prove test redundancy. Conformance attribution stops at the outer Rust harness test, not individual Terrane cases. Run attribution regressions with `python -m unittest tools.test_coverage`.

`run.json` records revision, dirty-tree status, filters, environment overrides, toolchain, and failures. Failed tests still produce reports and a nonzero exit status; crashes without profiles are **unavailable**, not zero coverage. Build/report errors other than absent profiles stop the run. Outer build-script and test-discovery profiles are retained separately from execution totals; nested generated Cargo actions can contribute profiles. LLVM mapping warnings are linked from the report; counts can include dependency or fixture mappings and do not quantify missed compiler functions. Do not treat warned reports as clean baselines.

Stable doctests, integration-test source, generated Rust, dependencies, and `build.rs` are outside the reported source scope; colocated unit tests remain included. Embedded fragments executed only as generated Rust are not remapped. Files without mappings are listed as **unmeasured**; percentages apply to mapped executable code and are not branch coverage. Aborted subprocesses or children that clear the coverage environment may not contribute. The debugger host is measured, but native debuggees retain the caller's Rust flags so instrumentation cannot change stepping sequence points.

Do not run coverage beside competing Cargo or suite runs. There is no outer Rust-test deadline; supervise the command if one is needed. Native test-runner deadlines are unchanged.

## Implementation references

- [Compiler plan](compiler-plan.md#7-active-milestone-roadmap), [implemented object surface](surface-today.md), and [proposed version-one surface](surface-v1.md). The [legacy language/architecture draft](language-spec-and-compiler-architecture-draft.md) is a historical inventory, not authority over the manual or executable conformance.
- [Rust projection design](rust-deps.md), [projection census and compatibility evidence](../compatibility/projection-census/), and [source-intelligence protocol](tooling-schema.md).
- [Security contracts](security/README.md) record review boundaries, not a security certification. Run `terrane run tools/security-contracts -- check` from the repository root to validate registered regions or use `terrane run tools/security-contracts -- impact --base main` to report known contracts affected by changes.
