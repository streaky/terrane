# Scientific mathematics and data benchmarks

This corpus compares clear implementations of the same scientific or data problem in two groups. `language-baseline` exercises ordinary language facilities in Terrane, Python, Rust, Go, and C. `scientific-stack` exercises harder numerical workloads in pure Terrane, C, Python with NumPy/SciPy, and Terrane with the pinned `numr` Rust dependency.

The corpus is design and performance evidence, not compiler conformance. Every implementation must pass its problem's correctness profile before the runner records performance measurements.

## Run it

Python 3.11 or newer is required for the runner, `uv` provisions the locked NumPy/SciPy environment, Go is required for the Go control, and the Terrane, Terrane+numr, and Rust lanes use the repository's Rust toolchain.
The C lane needs a C17 compiler available as `cc` with link-time optimization and the system math library (`libm`). It covers all seven problems without external scientific packages.

```console
python3 benchmarks/sci-maths/run.py list
python3 benchmarks/sci-maths/run.py lower
python3 benchmarks/sci-maths/run.py check
python3 benchmarks/sci-maths/run.py benchmark --runs 7 --warmups 2 \
  --output benchmarks/sci-maths/results/local.json
python3 benchmarks/sci-maths/run.py report
python3 benchmarks/sci-maths/run.py report --cold-builds
```

The language-neutral implementation lives in `benchmarks/runner.py`; each suite has a thin
`run.py` entry point that selects its own `suite.toml`. Run the shared runner through one of
those entry points so it can resolve suite paths and repository-relative tools correctly.

Shared runner regression checks live in `benchmarks/tests/` and run with
`python3 -m unittest discover -s benchmarks/tests -v`.

Global group, problem, and lane selectors go before the command and may be repeated:

```console
python3 benchmarks/sci-maths/run.py --lane c check
python3 benchmarks/sci-maths/run.py \
  --group language-baseline --problem scalar-reduction --lane rust check
python3 benchmarks/sci-maths/run.py \
  --group scientific-stack --lane terrane-numr check
```

`check` prepares each selected implementation and runs the small correctness profile. `benchmark` and `report` preserve adapter-declared build caches by default, complete all lane setup before running a case, recheck correctness, perform warm-ups, and then record end-to-end program runs. Compilation and preparation time is never included in an execution result; a lane with no build step, such as Python, follows the same timing boundary. Cases are interleaved in suite order within each warm-up or measured run index, rather than finishing all repetitions for one lane before starting another. Pass `--cold-builds` to clear only adapter-declared caches inside this suite and record separate cold and immediately repeated incremental preparation measurements. `benchmark` emits JSON. `report` writes a timestamped Markdown report and a same-named complete JSON record under `reports/` by default; `--output path/report.md` chooses another pair of paths. Neither command removes the repository's Cargo target directory.

Markdown reports separate results by problem. Within each problem, lanes are sorted by median wall time from fastest to slowest, and `Longer than fastest` reports the percentage overhead relative to that problem's fastest lane.

`Rounds won` counts measured rounds in which a lane had the lowest unrounded wall time for that problem. Exact ties count for each tied lane. When timing ranges overlap, small differences in medians or win counts alone do not establish a reliable ranking.

`lower` refreshes each lane's declared inspectable lowering by passing the first resolved
`lower-outputs` path as `$lowered` and requiring every declared output to be rewritten. The Terrane
and Terrane+numr lanes write clean application lowering to `main.lowered.rs` and compiler
infrastructure to `main.lowered.support.rs` beside every `main.trn`, keeping both generated Rust
receipts with the solution.

The Terrane sources use current call/chain layout and grouped imports where useful.
Syntax refreshes preserve scalar types, numerical evaluation order, and each problem's
materialization/fusion boundary; sequential pipelines are not substituted for a different
workload. After refreshing lowering, run `check` for both `terrane` and `terrane-numr`.
See [Published evidence](#published-evidence) for the comparison including C.

On Linux systems with delegated cgroup-v2 memory accounting, every launched program and its descendants run in a fresh cgroup. Reports record that cgroup's `memory.peak`: total peak memory charged to the group, including anonymous memory, charged page cache, and kernel memory. Shared pages are charged once, potentially to a cgroup outside the measured execution, so small-footprint results depend on page-cache state and are not directly comparable across machines or reboots. Reports summarize the median and range across measured runs and deliberately label the metric peak memory rather than RSS. When this accounting is unavailable, memory results remain unavailable rather than falling back to a misleading process estimate.

If delegation is unavailable, the runner prints the exact current command wrapped in a delegated
user scope. For example:

```console
systemd-run --user --scope --quiet --property=Delegate=yes --same-dir \
  python3 benchmarks/sci-maths/run.py report
```

Inside that scope the runner moves itself to a coordinator leaf and places each launched program
in a fresh sibling measurement cgroup, so systemd startup is outside the measured execution. At
normal interpreter exit or a termination signal it moves back to the delegated parent, removes the
coordinator leaf, and restores the parent's memory-controller state when the runner enabled it.

The Terrane adapters build both the compiler and every generated benchmark executable with Cargo's optimized release profile. Generated release crates and the Rust control both use optimization level 3, fat LTO, and one codegen unit, so their whole-program optimization opportunity is aligned; the control remains a direct native-code reference rather than a claim that the source programs lower identically. When `sccache` is executable on `PATH`, the runner overrides any disabled or absent inherited wrapper with its absolute path and starts the cache server before creating measured process cgroups. When it is unavailable, builds proceed without the runner adding a wrapper. This changes compilation reuse only: compilation and preparation remain outside benchmark execution measurement.

## Groups and fairness

The `language-baseline` group retains the five original deterministic workloads. Its Python lane uses only the standard library, its Terrane lane uses only Terrane's standard surface, and its Rust, Go, and C lanes are direct, standalone controls. The implementations preserve each problem's intended materialization or fusion boundary rather than optimizing the benchmark into a different algorithm.

The `scientific-stack` group contains pairwise oscillatory Bessel-kernel energy and gamma survival-model calibration. Python uses vectorized NumPy arrays and SciPy special functions. Terrane+numr imports `numr` 0.7.0 through `/deps/numr/algorithm/special` and calls its public scalar special-function entry points. All lanes receive the same size, generate the same data in-process, evaluate every ordered Bessel pair or gamma sample, and emit one scalar mean. The runner checks each result against the shared SciPy-derived references.

Pure Terrane and C use the same scalar algorithms: a rational Bessel approximation with square root, sine and cosine, and incomplete-gamma series and continued fractions with logarithm, exponential and a source-authored log-gamma approximation. Both compute coordinates inside the ordered-pair loops. C uses `double` and `libm`, with `-O3 -flto -ffp-contract=off` and no fast math or host-specific CPU flags.

The pure Terrane gamma implementation uses ordinary multiply/add expressions in
its exponent, continued-fraction update, and loss accumulation rather than explicit
`multiply-add` calls. This avoids requesting fused-rounding semantics that the
workload's tolerance-based contract does not require, and matches numr's use of
ordinary arithmetic at those operations. The log-gamma approximation, convergence
threshold, iteration limits, input sizes, and correctness tolerances are unchanged.
Separate operations may round differently from fused operations; this is a source
implementation choice, not a weakening of Terrane's `multiply-add` contract.

A supplementary, unarchived local release comparison on 2026-11-18 at 20,000,000
observations measured 2.410 s before this arithmetic change and 2.028 s afterward
(median of seven executions per version, two warm-ups, alternating order,
normalized `argv[0]`). Every output was `0.14715086979582306` and passed the
unchanged performance tolerance. These are local observations, not independently
archived A/B evidence or an isolated instruction-cost attribution.

`multiply-add` lowers to Rust's `f64::mul_add`, preserving fused rounding. The
default benchmark build does not opt into a target CPU or FMA feature. On a
baseline target without enabled FMA instructions, this can require an out-of-line
`fma` implementation rather than a hardware instruction. The earlier CPU capture
showed a native `fma` path; attributing the timing difference specifically to that
path remains an inference, not a disassembly-proven causal result. Ordinary
multiply/add changes the required semantics and can avoid that cost; it does not
repair fused-operation lowering. The portability and investigation conditions are
recorded with the floating-point milestone in the
[compiler plan](../../docs/compiler-plan.md).

The November 2026 report measured gamma at 1.980 s for Terrane, 1.840 s for
Terrane+numr, and 2.714 s for NumPy/SciPy, with zero warnings. See
[`gamma-plain-arithmetic-2026-11-18.md`](reports/gamma-plain-arithmetic-2026-11-18.md)
and its [raw measurements](reports/gamma-plain-arithmetic-2026-11-18.json).
Memory figures are unavailable because cgroup delegation was unavailable in that run.

Python dependencies are resolved by the checked-in `scientific-python/uv.lock`; each Terrane+numr package pins `numr = "=0.7.0"` and checks in its Terrane dependency projection lock. Pure Terrane uses only the standard process and output surfaces. Setup and dependency compilation remain outside execution measurements.

## Published evidence

The [2026-12-26 comparison](reports/added-c-2026-12-26.md) includes C in both groups.
All 33 problem/lane combinations passed the shared checks with zero warnings.
The [raw measurements](reports/added-c-2026-12-26.json) include seven timed runs
per case after two warm-ups, with cgroup peak memory recorded for every run.

The full-suite measurement of the refreshed sources and plain-arithmetic
gamma implementation **before C was added** is
[`gamma-plain-arithmetic-2026-11-18.md`](reports/gamma-plain-arithmetic-2026-11-18.md),
with [complete JSON records](reports/gamma-plain-arithmetic-2026-11-18.json).
It uses two warm-ups and seven measured executions per problem and lane and
passes every correctness check with zero warnings. Peak-memory figures were
unavailable; the report records the delegated-scope command for a future
memory-accounted measurement.

The historical initial two-lane baseline is
[`initial-two-lane-baseline.md`](reports/initial-two-lane-baseline.md), with its complete process
records and frozen workload profiles in the adjacent
[JSON report](reports/initial-two-lane-baseline.json). It was produced with the suite's default two
warm-ups and seven measured executions per problem and lane.

The historical expanded three-lane and scientific-stack measurement is
[`scientific-stack-20260901.md`](reports/scientific-stack-20260901.md), with its
[complete JSON process records](reports/scientific-stack-20260901.json). It was measured under a
delegated cgroup with memory accounting available. The recorded one-minute load average was 6.86
on this 12-core host, so treat small timing differences as provisional rather than idle-host
evidence.

The historical suite measured after iterator-backed list-builder lowering became enabled is
[`iterator-list-builders-2026-09-16.md`](reports/iterator-list-builders-2026-09-16.md), with its
[complete JSON process records](reports/iterator-list-builders-2026-09-16.json). It contains one
Terrane lane and is not isolated A/B evidence for that lowering change; differences from earlier
published suites may also include intervening compiler changes and the recorded environment.

## Historical pre-optimization diagnostics

The measurements and disassembly in this section are a frozen snapshot from 2026-08-31, before
this branch added fixed-width helper inlining, direct fixed-width integer-to-float lowering, and
bounded loop conversion proofs. They describe the pipeline that produced the initial two-lane
baseline above, not the current compiler. Every measurement was `perf stat` against the release
binary each problem built at its `problem.toml` performance size.

| Problem | Work unit | Instructions | Per unit | IPC |
|---|---|---|---|---|
| scalar reduction | 50,000,000 elements | 2.850 G | 57 | 5.15 |
| branch-heavy Collatz | 131,434,424 loop iterations | 10.050 G | 76 | 4.16 |
| fused transform and reduction | 20,000,000 elements | 8.376 G | 419 | 3.04 |
| materialized element-wise | 10,000,000 elements | 4.506 G | 451 | 2.44 |
| composed moments and classification | 10,000,000 elements | 8.430 G | 843 | 2.32 |

The last row makes several passes over its data, so its per-element figure is not comparable with
the others.

Two observations frame the rest. The processor is saturated: the Collatz binary reports 99.2% CPU
and a 0.84% branch-miss rate, and instructions-per-cycle across the corpus ranges from 2.3 to 5.15,
which is a large fraction of the machine's issue width. And the work being retired is far larger
than the arithmetic requires — a Collatz step is roughly ten machine instructions written directly
in Rust, and the lane executes about 76. The lane is therefore not slow because the generated code
stalls; it is slow because it executes several times more instructions than the equivalent
hand-written Rust would.

Three mechanisms are visible in the disassembly of the built binaries.

**Fixed-width arithmetic helpers are not inlined.** `terrane_int_support::fixed_remainder`,
`fixed_division`, and their siblings carry no `#[inline]` attribute, and each appears in the hot
loop as an out-of-line call. In the Collatz inner loop:

```text
mov  $0x2,%edx            ; divisor
lea  0x90(%rsp),%rdi      ; return buffer
mov  %r12,%rsi            ; value
call *0x64eae(%rip)       ; fixed_remainder
mov  0x90(%rsp),%rcx      ; read the result back
mov  0x98(%rsp),%rax
mov  0xa0(%rsp),%rbx
```

Written directly in Rust, `value % 2` against a constant divisor is a single instruction.

**The support crates' arithmetic error type is large, so every checked operation returns through
memory.** `ArithmeticError` is 72 bytes, because its `IntegerConversionOverflowDetail` variant
carries an owned `String` and three `&'static str`. `Result<i64, ArithmeticError>` is therefore also
72 bytes and cannot be returned in registers, which is the return buffer visible above. The
cheapest and most frequent operation in the language pays the representation cost of its rarest
error variant. The size also enlarges each helper's body, which is part of why the inliner declines
them across the crate boundary.

**Integer-to-float conversion routes through the adaptive integer type.** In the fused problem,
`(index % 1000)` reaching a `float64` binding lowers to a call to
`terrane_int_support::exact_f64` taking a pointer to an adaptive `Int`, rather than the single
`cvtsi2sd` a direct `i64` to `f64` conversion compiles to. The surrounding floating-point
arithmetic is clean and inline; the conversion at the edge is not.

None of these is a property of the language's semantics. Checked fixed-width arithmetic is a
deliberate guarantee, and honouring it costs an add and a not-taken branch — in the Collatz loop
that check compiles to `imul`/`jo` and `inc`/`jo`, which the branch predictor handles essentially
for free. What the measurements show is the cost of how the guarantee is currently *packaged*: an
out-of-line call, a 72-byte memory round trip, and a conversion through a wider representation than
the operands need.

These limits had not been addressed in that historical snapshot. They remain recorded so the
initial lane results can be interpreted against the lowering and support crates that produced
them, rather than as a bound on the approach. Current measurements must not be explained from this
table without fresh counters and disassembly. Anyone re-measuring after a code-generation change
should also control code alignment: layout luck produced reproducible 19% swings between binaries
whose hot loops were instruction-for-instruction identical, in both directions, and repeating a
run cannot detect it because alignment is a property of the binary rather than of the execution.

## Corpus shape

`suite.toml` is the ordered index of lane adapters and compatibility groups. Each group selects its own lanes and problems, so a lane is never required to implement unrelated workloads. A problem owns:

- a declarative `problem.toml` with dataset construction, correctness results, tolerances, and correctness/performance sizes;
- one implementation directory per lane in its group;
- no stored large dataset or language-specific correctness policy.

The `language-baseline` problems cover:

1. scalar reduction;
2. materialized element-wise transformation;
3. fused transformation and reduction;
4. branch-heavy irregular iteration;
5. composed generation, moment calculation, and classification.

The `scientific-stack` problems cover:

1. an all-pairs oscillatory kernel using the Bessel function $J_0$;
2. a gamma-distribution survival-probability calibration loss using the regularized upper incomplete gamma function.

The performance profiles intentionally perform about twenty times the work of the suite's initial
scientific profiles and about twice the work of the preceding profiles. Bessel uses 6,709
coordinates, or 45,010,681 ordered kernel evaluations, versus the initial 1,500-coordinate
profile's 2,250,000 evaluations. Gamma evaluates 20,000,000 observations versus the initial
1,000,000-observation profile. Correctness profiles remain small so failures stay quick to diagnose.

Inputs are generated deterministically inside each process from the formula and size in `problem.toml`. Data preparation therefore belongs to the reported end-to-end time and memory. The correctness profile is deliberately small enough to diagnose; the performance profile is reproducible without checked-in bulk data.

Each implementation prints exactly one finite decimal integer or floating-point result. The runner parses it according to the problem's shared result kind and applies the shared exact or tolerance-based correctness contract. Baseline floating expected values are mathematical references rather than fingerprints of one accumulation order; their tolerances account for binary64 accumulation error. Scientific-stack references are computed by the locked SciPy environment and independently checked against numr at both profile sizes. Their tolerances admit the documented cross-library special-function approximation difference while remaining narrow enough to reject a changed formula or omitted terms. As in `math.isclose`, a result passes when either its absolute or relative tolerance holds.

## Add a language lane

Add one TOML file under `lanes/`, index it from `suite.toml`, and include its id only in groups for which it implements every problem. The adapter declares reusable command templates and the implementation path relative to each compatible problem:

```toml
id = "example"
name = "Example language"
implementation = "example/main.ext"
setup = ["examplec", "--version"]                  # optional, once per report
prepare = ["examplec", "$implementation", "-o", "$implementation_dir/program"]
lower = ["examplec", "--emit-readable", "--output", "$lowered", "$implementation"] # optional
lower-outputs = [                                      # every generated receipt, first is $lowered
  "$implementation_dir/main.lowered.ext",
  "$implementation_dir/main.lowered.support.ext",
]
prepare-output = "none"                            # or "executable-path"
run = ["$implementation_dir/program"]
cache-paths = ["$implementation_dir/cache"]        # optional, suite-local only
environment = [["examplec", "--version"]]          # optional report metadata

[metadata]
implementation = "Example compiler 1.x"
```

Available placeholders are `$repo`, `$suite`, `$problem`, `$implementation`,
`$implementation_dir`, `$lowered` for the first declared lowering destination, and, after
preparation, `$prepared`. Use `${name}` where a placeholder touches adjacent text. Before lowering,
the runner removes every declared output; the command must recreate all of them. The runner does
not reinterpret stdout as generated source. Commands are argument arrays, not shell strings;
literal braces require no escaping. Adapters contain no problem-specific commands or expected
values, and adding one does not change `run.py`.

Additional scientific-stack lanes in Java, Julia, and other specialised environments can use the same group and adapter boundary when they provide a useful comparison.
