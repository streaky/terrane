# Proof and planning reuse — milestone 6 measurements

The second gateway checkout submitted **1,024 instead of 3,473 probes** (−70.5%) and ran **57 instead of 103 Cargo commands**. Its complete private answer maps still matched the reviewed baseline. Across the full workload, Cargo invocations fell from 454 to 390, including 45 fewer Rustdoc unit plans. The new records occupied **560 KiB**; they did not replace any native build directories. The first project still has to establish the evidence.

## Comparison

Compare the saved [milestone 5 release](mixed-build-storage.md#comparison) with `980b330af5` (release CLI SHA-256 `801fdd0008e9a23e0fb9e2d7dcabed46cad1a41c6aa105673918837b9f162d5c`). Use the same Linux host, pinned Rust toolchains, profiles, isolated home, offline registry and `CARGO_BUILD_JOBS=8`. Use new disposable trees, one absolute shared cache per run, and no test worker pool or competing Cargo jobs. Neither changing concurrency nor clearing old projects accounts for these results.

Follow the [full workload and accounting rules](artifact-build-storage.md#workload-and-accounting), including both gateway checkouts, the selected session-ownership test, HTTP Server, both small `bytes` fixtures, two edit/return cycles, feature change, lock restoration and ordinary collection. Repeat the reverse-order control, mixed fixtures and one-new-question sequence independently. The [203-file input and semantic output digests](artifact-build-storage.md#correctness-checks) matched. The arrows below mean M5 → M6. Times in the work tables include tracing; use the separate untraced samples for timing comparisons.

## Which questions disappeared?

Count successful toolchain executions, joining interrupted `execve` records by PID. Watch generated `src/bin` files before launching the compiler. Record each filename once per directory-watch ID, with its source and the hash of the active generated manifest. Re-arm on directory replacement. All observed source counts matched actual probe compilations; there were no missed reads or queue overflows. A filename is not a question: each new batch can reuse the same names.

Both M5 gateways submitted exactly the same multiset of sources under the same two manifests. There were 3,445 distinct source texts but **no exact duplicates within a manifest**. The 28 cross-manifest matches are not an equivalence class: caller proofs use promoted owners and have different bindings. The first gateway saved seven positive caller probes within its own context, including differently spaced `core::marker::Send` bounds on `axum::extract::ConnectInfo<std::net::SocketAddr>`. The compiler compares parsed type and trait tokens in its restricted assertion language, not strings with whitespace removed.

| Gateway question | M5 each | M6 first | M6 second | Decisive yes / no in each private map |
| --- | ---: | ---: | ---: | ---: |
| Declaration bounds, e.g. `Clone` and `Deref` | 676 | 676 | 298 | 73 / 305 |
| Declaration receiver coercions | 480 | 480 | 480 | 1 / 1 |
| Declaration `Send` / `Sync` | 2,062 | 2,062 | 214 | 1,805 / 43 |
| Implementation witnesses | 19 | 19 | 19 | 16 / 0 |
| Caller closed bounds | 223 | 216 | 0 | 174 / 49 |
| Caller scoped bounds | 12 | 12 | 12 | 6 / 6 |
| Caller receiver check | 1 | 1 | 1 | 1 / 0 |
| **Total** | **3,473** | **3,466** | **1,024** | **2,076 / 404** |

For each removed source, reconstruct the exact closed assertion from the cold private question and match it under its original role and manifest, with multiplicity. All 2,449 omissions on the second gateway matched **2,052 positive and 397 negative** decisions. Seven were the within-project equivalents above; the first gateway supplied 2,442 distinct decisions. The 993 submissions without a decisive answer are not rejections. All were retried, alongside 12 scoped questions and 19 decisive calls. There were no standalone type or future-control probes in these traces. The receiver checks are not controls.

HTTP Server submitted 1,312 → 1,305 probes: 1,085 declaration questions and 227 → 220 caller questions. It saved the same seven within-project equivalents, not the gateway's answers. Its private records retained 841 declaration bounds, five declaration calls, 226 caller bounds and one caller check. Compare by complete question and role, not by order or cache key. The full and reverse comparisons agreed with the reviewed M4 run on every recorded answer, dependency lock, history and the six projected fields. Both executions of the selected gateway test passed.

### Verification work that remains

A candidate is only a decision bit. The [oracle](../crates/terrane-rust-analysis/src/oracle/bounds.rs) checks the unmatched questions first. In the same Cargo check it fingerprints the current dependency artifacts, including fresh units and the libraries produced using host code. This adds file reads and hashing; these were included in wall time, not timed separately. If every question is a candidate, Cargo still checks the generated library. In the second gateway the nine `check --bins` batches became six `--bins` and three `--lib` checks. No Cargo invocation was saved by pretending a dependency check had already succeeded.

The graph, compiler, environment, role, generated manifest, lock and [actual library inputs](../crates/terrane-rust-analysis/src/oracle/artifacts.rs) must agree. Mismatches require fresh probes. Failed or incomplete compilation does not establish a negative. Only contained checks with eligible configuration can publish candidates; scoped generics, arbitrary calls, macros, diagnostics and inconclusive outcomes are not shared. Each graph and role retains at most 4,096 decisions, not a history per edit or shell. Consumers keep their own question spellings, demand, owner bindings and diagnostic positions.

## Planning and compilation

| Full sequence | M5 | M6 |
| --- | ---: | ---: |
| Effective configuration and target queries | 65 | 53 |
| Metadata | 53 | 53 |
| Rustdoc unit plans | 120 | 75 |
| Rustdoc generation through Cargo | 116 | 116 |
| Fetch, including offline resolution | 41 | 34 |
| Check, including verification | 44 | 44 |
| Other Cargo: 14 version queries and one build | 15 | 15 |
| **Cargo total** | **454** | **390** |
| Actual Rustdoc, including queries | 122 | 122 |
| rustc, all invocations | 10,236 | 7,767 |
| Of which probe targets | 8,346 | 5,883 |
| Of which registry compilations | 1,409 | 1,409 |

The first gateway still needed 45 actual single-document plans. Of those, 23 allowed portable documents; the other 22 recorded that the selection did not qualify. The second gateway needed **zero** plans but still generated 34 documents. HTTP Server needed its own 28 plans; the two small fixture configurations needed one apiece. Across the 75 plans, 42 yielded a portable fingerprint and 33 did not. A cache entry records a verified selection, not a document and not the union of Cargo metadata features. Failed planning is not a reusable decision.

The target comes from the same effective configuration read used for identity. No additional offline fetch is needed when no owner bindings are added. Gateway metadata still cost four invocations per checkout: base and owner-expanded resolutions, a freshness check and the generated role. These have different inputs or observation times. The mixed fixture below did avoid a duplicate metadata query. In total the 2,469 fewer rustc invocations comprised 2,463 probes and a net six fewer version or target-information queries. Registry counts by stage and native bytes by role stayed the same as M5.

## Storage and command costs

Cumulative files and bytes include all project roots and the cache, starting at 5,660,672 allocated bytes and 560 files. Count each device/inode once. Work and traced seconds are per command. See the [M5 accounting](mixed-build-storage.md#all-roots-work-and-cost) for the preceding sizes and tool counts.

| M6 checkpoint | Allocated bytes | Files | Wall seconds | Cargo | rustc | Rustdoc | Probes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Gateway A check | 1,774,104,576 | 7,876 | 193.370 | 125 | 4,243 | 59 | 3,466 |
| Selected test | 2,775,322,624 | 10,251 | 42.177 | 19 | 228 | 0 | 0 |
| Repeat check | unchanged | unchanged | 0.364 | 3 | 1 | 0 | 0 |
| Repeat test | unchanged | unchanged | 0.614 | 5 | 1 | 0 | 0 |
| Gateway B check | 2,959,429,632 | 10,467 | 71.322 | 57 | 1,059 | 35 | 1,024 |
| HTTP Server | 4,056,797,184 | 14,443 | 79.338 | 74 | 1,801 | 24 | 1,305 |
| Small fixture A | 4,252,565,504 | 15,301 | 7.074 | 16 | 195 | 2 | 44 |
| Small fixture B | 4,253,286,400 | 15,348 | 1.015 | 10 | 28 | 0 | 0 |
| Each edit / restore, twice | +16,384 / back | unchanged | 0.615 | 12 | 8 | 0 | 0 |
| Enable `serde` | 4,468,101,120 | 16,086 | 9.579 | 20 | 172 | 2 | 44 |
| Restore manifest and lock | 4,468,097,024 | 16,086 | 0.564 | 13 | 7 | 0 | 0 |
| Ordinary GC | unchanged | unchanged | 0.464 | 0 | 0 | 0 | 0 |

The first gateway check added 364,544 bytes over M5. B's increment was 184,111,104 → 184,107,008; the server's was 1,097,175,040 → 1,097,367,552. Nightly and stable both compiled `bytes` with `feature="serde"`. The full trace before GC took 439.233 → 407.877 seconds, including 233.797 → 235.547 for the first check plus test. The first project did not get the second project's benefit.

Six candidate files held 3,550 decisions in 266,240 allocated bytes. The 75 plan files cost 307,200 bytes. The same private maps, documents and projections remained. The net change was **+458,752 bytes and 90 files**: the published test binary used 110,592 fewer allocated bytes and B had one fewer 4,096-byte `.rustc_info.json`. Do not credit the incidental binary size difference as a cache saving. Relative to the reviewed M4 run the combined change saved 36,904,960 allocated bytes (0.82%).

Of the final 206,684,160 project bytes, 186,699,776 were deliverables and inspection output. The 4,261,412,864 managed bytes included 3,702,390,784 native, 238,600,192 projection, 195,772,416 Rustdoc and 1,757,184 proof bytes. No legacy cleanup was involved. Logical length was 4,421,455,744 → 4,421,619,561 bytes. The separate sum of Btrfs exclusive columns was 4,242,554,880 → 4,242,591,744. Neither file allocation nor extent reports predict independent reclamation.

### Order and specialisation controls

- With HTTP Server first, its check used 83 Cargo, 1,917 rustc, 34 Rustdoc and 1,305 probes in 89.095 seconds. Gateway then used 116, 4,127, 49 and 3,466 in 184.254 seconds. Both needed their own plans. Before and after ordinary GC the total was 2,871,484,416 bytes and 11,852 files. The 116 avoided registry compilations on the second graph held in both orders.
- In the [mixed fixture](mixed-build-storage.md#mixed-fixture-both-orders) the first and second check/run pairs used 25 and 24 Cargo calls instead of 28 and 27. Each actual run reused the already verified local manifests of the generated workspace, reducing metadata from three calls to two. A staged lock's resolution is not reused for the final root. Both projects still submitted 44 probes: their local host inputs differed. Native bytes were unchanged from M5, as were the 149 and 92 registry compilations. The A-first pair used 923,152,384 bytes and 2,550 files; B-first added 8,192 bytes. Output, lock, history, private answers and normalized interfaces agreed with the isolated cases.
- The separate [one-new-question witness](oracle-build-storage.md#one-new-question-and-incremental-history) kept `render_many` on `First` and added `bool`. Both releases submitted **8, 0, 1, 0, 0, 0** targets on first check, repeat, extend, restore, extend and restore. The initial check took 10.080 → 9.479 traced seconds, the first extension 3.919 → 3.469. Both M6 restores returned to 187,748,352 allocated bytes, 185,039,763 logical bytes and 857 files excluding the fixed vendor tree. The `BytesMut` edit above did not ask a new question.

## Repeated gateway timings

Run three new gateway pairs per release **without tracing**, eight Cargo jobs throughout. Start each pair with an empty managed store. Check A, repeat A, check B, then append a newline to B's `src/gateway.trn` and restore it twice, checking each time. The two projects' locks and histories agreed after restoration. Times are median wall seconds with the observed range in parentheses. Each edit and restore row contains six observations; the others contain three.

| Operation | M5 | M6 |
| --- | ---: | ---: |
| First checkout | 124.616 (124.550–125.248) | 126.110 (126.015–126.687) |
| Unchanged first checkout | 0.176 (0.170–0.179) | 0.171 (0.169–0.175) |
| Second checkout | 61.671 (61.450–62.297) | 43.371 (43.351–43.431) |
| Source-only edit | 11.011 (10.635–11.262) | 10.943 (10.566–11.118) |
| Restore source | 11.075 (10.914–11.306) | 11.044 (10.830–11.351) |

The median first check took **1.494 seconds longer**. The second took **18.300 seconds less** (29.7%). All three second-checkout measurements improved; the edit and restore ranges overlap. These samples support reuse across checkouts, not a general speedup for routine edits.

## Recovery and diagnostics

The [oracle cases](../crates/terrane-compiler/src/rust_interop/projection/cargo_workspace/probe_tests.rs) distinguish equal spelling from equal evidence. An external build-script input changed a `Copy` answer from no to yes without changing the question or lock. Removing the input caused a build failure. An unresolved type was submitted again while decisive neighbours were reused. Simultaneous requests after corruption rebuilt just the two distinct closed questions. A separate race between cold builds exposed contention for the same first vacant lane; the selector now tries remaining vacancies under the existing cap. Collection skipped all active leases, including under a single shared build job.

The [CLI recovery case](../crates/terrane-cli/tests/compilation_cache.rs) removed the completed projection, compared fresh roots, truncated plan and proof records and checked their replacement, the diagnostic's own path, source location, message, lock and history. In independent language-server sessions, an undeclared dependency produced the same `S2027` at line 3, column 86 as the CLI. Correcting the overlay cleared the error and undoing the correction restored it without modifying the source on disk.

The cold editor submitted 44 probes. A debug editor after a release CLI also submitted 44: the compiler envelopes differed. With another fresh root, the same editor build and the completed projection removed again, it submitted **14**. The lock, history, diagnostic and decision payloads agreed. In a separate forced eviction, holding the proof and plan locks through `cache clean` preserved exactly those two busy slots. Releasing them allowed both to be collected. The release CLI regenerated its original records offline and printed the expected fixture output. This forced eviction is not included in the storage comparison.
