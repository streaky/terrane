# Overlapping dependency graphs — milestone 4 measurements

Adding the second project in a `bytes` / `bytes` + `itoa` pair cost **31.8–32.0 MiB instead of 386.5–386.7 MiB**, a 91.7–91.8% reduction. Cargo compiled 145 fewer registry units and Rustdoc generated one fewer document in either order. The two projects still had separate interfaces, answers and executables.

## What can be reused

[Milestone 3](project-cache-storage.md#fresh-workspaces) already reused the gateway's native build directories on a second checkout of the same graph: no probe dependencies compiled again. A different graph, HTTP Server, added 1,130,409,984 bytes. Its lock shared 89 package/version/source combinations with the gateway. Comparing rustc output paths below the separate managed native roots gave 63 matching suffixes for Rustdoc work, 62 for probes and 141 for application checks. Those are leads, **not** evidence that a host program observed the same inputs.

- For a dependency document, check the actual pinned nightly Cargo unit plan for the selected library and its dependencies, including feature selection, package checksums and target. A build script or procedural macro **in that selection** prevents sharing it across graphs. Unrelated host code does not. Retain package provenance; compose aliases, re-exports, owner bindings, demand and history in the receiving project.
- For native work, choose a compatible idle build directory, not a cached answer. Require compatible sources, features, dependency edges, toolchain, effective Cargo configuration, target, role and containment. For generated applications also check the generated workspace's profile and host inputs. Cargo still checks flags, declared environment inputs and source freshness and builds changed units. No fingerprints are copied. Unknown inputs, incompatible graphs, busy slots and a full working set do not force a shared writer.
- Keep the projection and proof identities unchanged. The two small graphs retained 11,157,504 allocated bytes of projections in both releases. A projection describes the whole consumer graph; replacing its key with the common package would hide real differences.

See the manual for [cache ownership](../manual/reference/records/packages/command-line.yaml), [build directories](../manual/reference/records/internals/build-toolchain-profiles.yaml) and [document resolution](../manual/reference/records/internals/projection-resolution.yaml).

## Method

Use the [same workload and accounting](artifact-build-storage.md#workload-and-accounting) and [toolchain exec tracing](oracle-build-storage.md#compiler-work-and-outcomes). Compare release builds of milestone 3 (based on `651662fc0`, committed as `5a3c6266b3`) and milestone 4 (based on `5a3c6266b3`), on x86-64 Linux with Rust 1.100.1, projection nightly 2026-10-02 and default profiles. Use fresh inputs and a new absolute `TERRANE_CACHE_DIR` shared within each run, an isolated home and a private offline registry. The small comparisons used the saved milestone 3 executable and the same source store as milestone 4. The large baseline is the recorded milestone 3 run.

The measurements below used the same shell environment within each comparison. The original milestone 4 implementation also required every inherited variable to match for directory selection. Changing even a terminal identifier could leave another full native directory. The corrected policy uses the same Cargo freshness rules as graph-specific builds, without an additional whole-environment directory key. Old directories expire under normal collection. Separately cached compiler snapshots and Rustdoc JSON can still miss when the environment changes.

The measurements predate a further correction: changing directories used to change `PWD` in the Rustdoc and shared bound keys even with the same effective Cargo inputs. Compiler-managed Cargo now excludes shell bookkeeping and test-run paths from both the inherited environment and the corresponding cache keys. Other inherited variables can still matter.

Count each device/inode once across **all** project trees and their managed cache. Include locks, hidden files, deliverables and alternate warm entries, but not traces, directory metadata or the fixed registry. Use `st_blocks × 512` for allocated bytes and `st_size` for logical length. Btrfs extent accounting, compression and shared extents mean a change in allocated bytes is not a promise of reclaimable disk space. These are fresh builds, not [legacy cleanup](project-cache-storage.md#migrating-an-older-checkout).

Arrows mean milestone 3 → 4; single values are unchanged. Wall seconds include tracing and are single observations. Counts are successful toolchain executions, including version and configuration queries. Probes are a subset of rustc. Registry builds count rustc invocations with a crate name, an output directory and a registry source path, including build scripts, not distinct package names.

## Rebuilding from another shell

With the corrected release CLI, run a disposable copy of [projected-static-associated-owner](../tests/conformance/run/projected-static-associated-owner) offline with a fresh home and managed cache, using the existing Cargo registry. Before each repeat, remove only `.trn/build/application/artifacts` to force a native build. These figures cover **only the managed native directories**, not the entire workload below.

| Run | Wall seconds | Directories | Logical bytes |
| --- | ---: | ---: | ---: |
| First | 12.919 | 3 | 372,319,902 |
| Same environment | 0.291 | 3 | 372,331,285 |
| Change `REVIEW_SESSION` | 0.442 | 3 | 372,331,285 |
| Change it again | 0.441 | 3 | 372,331,285 |
| Change working directory, `SHLVL` and timing-file path | 0.446 | 3 | 372,331,285 |

All runs printed the same result. The directory names and the `bytes` library's inode and modification time stayed unchanged. As a separate control, print `cfg!(debug_assertions)` from the application, set `CARGO_ENCODED_RUSTFLAGS=-Cdebug-assertions=no`, then restore the default. The result changed from `true` to `false` and back to `true`. Cargo built a second `bytes` variant in the same directory and retained the original for reuse.

## One extra dependency, both orders

Copy [projected-static-associated-owner](../tests/conformance/run/projected-static-associated-owner) twice. X declares `bytes` 1.12.1. Y additionally pins `itoa` to 1.0.18. Start with 16,384 bytes in four input files. Check and run each project, repeat X's check, then run ordinary `terrane cache gc`. Repeat in reverse order in new roots. The tables show **increments**, including each application's first check and run; the last table breaks out selected storage categories in bytes.

| Check + run | M3 added bytes | M4 added bytes | M3 files | M4 files | Wall seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| X first | 485,720,064 | 485,732,352 | 1,394 | 1,397 | 17.156 → 17.705 |
| Y after X | 405,495,808 | 33,566,720 | 1,401 | 126 | 10.645 → 4.434 |
| Y first | 485,933,056 | 485,949,440 | 1,406 | 1,410 | 17.108 → 17.907 |
| X after Y | 405,282,816 | 33,345,536 | 1,389 | 108 | 11.096 → 4.234 |

| Check + run | Cargo | rustc | Rustdoc | Probes | Registry builds |
| --- | ---: | ---: | ---: | ---: | ---: |
| X first | 20 → 25 | 257 → 267 | 3 | 44 | 149 |
| Y after X | 21 → 26 | 260 → 106 | 3 → 2 | 46 | 150 → 5 |
| Y first | 21 → 27 | 260 → 274 | 4 | 46 | 150 |
| X after Y | 20 → 24 | 257 → 97 | 2 → 1 | 44 | 149 → 4 |

| Added allocation | Native | Rustdoc | Projection | Proofs | Output and inspection |
| --- | ---: | ---: | ---: | ---: | ---: |
| Y after X | 386,961,408 → 16,048,128 | 1,097,728 → 81,920 | 5,595,136 | 8,192 | 11,485,184 |
| X after Y | 386,863,104 → 15,949,824 | 1,015,808 → 0 | 5,562,368 | 8,192 | 11,485,184 |

- The first project cost 12–16 KiB more. The extra rustc invocations on that project were version and target queries, not additional registry builds. Across the pair Cargo ran 51 times instead of 41: four additional configuration queries, four metadata requests and three unit-plan requests, less one generation command. The repeated check compiled no crate and generated no document.
- The second project avoided 370,913,280 bytes of native work and 1,015,808 bytes of Rustdoc in **each** order. Instead of two copies of `bytes.json`, the cache held one. Both versions' documents agreed after removing only Terrane's cache identity. With Y second, only `itoa` needed documentation; with X second, Rustdoc only printed its version.
- Neither order compiled `bytes` for the second project. The added pin really changed the generated runtime's dependency: X selected `itoa` 1.0.19, Y 1.0.18. Cargo rebuilt `itoa` and `serde_json` for check and run, plus nightly `itoa` for Y when added second. Project support, application code and native questions still ran. Both copies printed `associated operation namespaced`.

The warm pair occupied **891,232,256 → 519,315,456 bytes** forward and **891,232,256 → 519,311,360 bytes** in reverse, including inputs. Neither the warm check nor normal collection changed these totals. Final logical lengths were 514,498,188 and 514,500,892 bytes respectively. The checks and runs together took 27.801 → 22.139 seconds and 28.204 → 22.141 seconds respectively. Do not extrapolate this reduction to arbitrary graphs.

Both orders matched the isolated first-build results, including all 30 decisive bound answers for X and 32 for Y, compared by question. The [six-field projection and lock fingerprint](artifact-build-storage.md#correctness-checks) for a single `[lock hash, projection object]` was `2541952c24886490e007f1b47f5a3c82dc47ada5f82f3b9f760ee54ffdf71821` for X and `7af3de5621922a7a77a2f7a9ea2981e0bf5869d1df00dee1c29fa2db633a1210` for Y.

## Gateway, HTTP Server and edit cycles

The [full sequence](oracle-build-storage.md#what-was-measured) saved **24,510,464 allocated bytes (0.54%)** relative to milestone 3. The native graphs here include build scripts and procedural macros. They do not qualify for the small pair's cross-graph native reuse. Most of the saving was from portable documents on the second gateway, not the server.

Start with 5,660,672 bytes of inputs. After the selected test and unchanged repeats, gateway A's tree plus the cache alone occupied **2,771,972,096 bytes**. The cumulative totals below also count 3,604,480 bytes of still-unbuilt B and server inputs at that point.

| Cumulative checkpoint | M3 bytes | M4 bytes | M3 files | M4 files |
| --- | ---: | ---: | ---: | ---: |
| Gateway A check | 1,774,153,728 | 1,774,157,824 | 7,820 | 7,821 |
| First selected test and unchanged repeats | 2,775,576,576 | 2,775,576,576 | 10,195 | 10,196 |
| Gateway B check | 2,982,367,232 | 2,959,876,096 | 10,457 | 10,413 |
| HTTP Server check | 4,112,777,216 | 4,088,250,368 | 15,268 | 15,183 |
| First fixture | 4,308,549,632 | 4,284,035,072 | 16,119 | 16,037 |
| Second fixture and both edit/restore cycles | 4,309,270,528 | 4,284,755,968 | 16,166 | 16,084 |
| Feature enabled | 4,530,528,256 | 4,506,017,792 | 17,049 | 16,968 |
| Feature restored, before and after GC | 4,530,524,160 | 4,506,013,696 | 17,049 | 16,968 |

Gateway B added 206,790,656 → **184,299,520** bytes. It generated 34 instead of 57 dependency documents, but still needed its own 91,361,280-byte projection, 69,054,464 bytes of documents and 606,208 bytes of proof storage. Its probe dependencies stayed warm, as in milestone 3. The server added 1,130,409,984 → **1,128,374,272** bytes. It generated 23 instead of 32 documents, reusing selections including `ipnet`, `futures-core` and `tower-service`. It spent 1,039,876,096 bytes on separate native work. Even `bytes` differs here: the gateway resolved 1.12.2 and the server 1.12.1.

The first and second unmodified fixtures added 195,784,704 and 720,896 bytes. Each `BytesMut` edit added 16,384 bytes and both restores returned to the same allocation. Enabling `serde` added 221,261,824 bytes. Both stable and nightly rustc compiled `bytes` with `--cfg feature="serde"`. Restoring the original manifest and lock kept the alternate configuration available. **Normal GC removed nothing.**

At the end, the project trees occupied 206,794,752 bytes, including 186,806,272 for deliverables and inspection data. The managed cache occupied 4,299,218,944: 3,740,278,784 of native work (83% of the whole), 238,600,192 of projections, 195,977,216 of Rustdoc, 1,490,944 of proofs and 122,871,808 for other entries including the sysroot, compiler phases, source records and references. Total logical length was 4,456,416,144 bytes. The summed Btrfs exclusive column was 4,314,275,840 bytes, a separate observation, not the saving.

### Compiler work

| Operation | M3 seconds | M4 seconds | Cargo | rustc | Rustdoc | Probes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Gateway A check | 190.225 | 186.358 | 79 → 124 | 4,244 → 4,248 | 59 | 3,473 |
| First selected test | 42.506 | 39.387 | 18 | 226 | 0 | 0 |
| Repeat check | 0.414 | 0.364 | 3 | 1 | 0 | 0 |
| Repeat test | 0.665 | 0.665 | 5 | 1 | 0 | 0 |
| Gateway B check | 107.497 | 105.184 | 79 → 101 | 3,506 → 3,510 | 58 → 35 | 3,473 |
| HTTP Server check | 74.485 | 76.291 | 54 → 73 | 1,912 → 1,922 | 33 → 24 | 1,312 |
| First fixture | 7.325 | 7.477 | 15 → 18 | 186 → 194 | 2 | 44 |
| Second fixture | 1.065 | 1.266 | 10 → 12 | 29 → 31 | 0 | 0 |
| Each source edit or return | 0.615–0.665 | 0.715–0.765 | 12 → 14 | 6 → 8 | 0 | 0 |
| Feature enabled | 9.879 | 9.781 | 18 → 19 | 187 → 191 | 2 | 44 |
| Feature restored | 0.615 | 0.715 | 13 → 15 | 5 → 7 | 0 | 0 |

Through feature restoration the traced commands took 437.185 → 430.496 seconds. That single comparison cannot establish a speedup. The server and fixture edits took longer. Waited-for children, including tracing, used 104.075 user and 173.822 system seconds, not a compiler-only CPU measurement.

- Cargo ran **342 → 444** times. The extra work was 120 unit-plan queries, seven configuration reads and seven metadata invocations, offset by 32 avoided Rustdoc generations. Planning and verifying inputs is real work even when no dependency is rebuilt.
- Rustdoc ran **154 → 122** times, including version and sysroot work. Rustc ran **10,321 → 10,363** times. The extra 42 calls had no output directory. Counts with an output directory were unchanged at each step: 8,346 probes, 33 projection-library compilations and 1,645 other invocations overall. The gateway and server still compiled 194 and 124 dependencies in their probe directories respectively.
- For [one new native question](oracle-build-storage.md#one-new-question-and-incremental-history), keep the directory source fixed and excluded from accounting. The six `render_many` checks submitted **8, 0, 1, 0, 0, 0** probes. The first extension took 3.920 → 4.120 seconds and compiled no dependency or document. Each extension added 8,192 bytes. Both restores returned to 187,817,984 allocated bytes and 857 files, unchanged from milestone 3.

### Opposite order and correctness

As a separate control, check **only** HTTP Server, then gateway A, in fresh trees with a new cache. This is not the full test-and-edit sequence. The server took 83.907 seconds (82 Cargo, 1,922 rustc, 34 Rustdoc, 1,312 probes). The gateway took 177.110 seconds (115 Cargo, 4,248 rustc, 49 Rustdoc, 3,473 probes). The server added 1,210,851,328 bytes; the gateway added 1,686,028,288. Including inputs the result was 2,902,540,288 bytes and 12,591 files, unchanged after normal collection.

The second project avoided the **same nine document generations** in both orders: `ipnet`, `pin-project-lite`, `urlencoding`, `futures-core`, `futures-sink`, `futures-task`, `tower-layer` and two selections of `tower-service`. Compared with its own cold check, the server added 1,941,504 fewer Rustdoc bytes when second; the gateway added 1,933,312 fewer when second. The six separate native build directories remained. Neither the common sysroot nor the difference between a check and a test build is counted as cross-graph reuse.

The [203-file input and normalized output digests](artifact-build-storage.md#correctness-checks) matched milestone 3. Both gateway ownership tests passed. All original files, including the gateway and server locks, matched the input after restoration. The gateways used distinct private projections; the identical small fixtures shared one. Project interfaces, history hashes and decisive answers matched across build orders: 2,461 bounds and 19 calls for the gateway, 1,067 bounds and six calls for the server. Compare answers by question, not recycled probe filenames.

The [overlap and recovery cases](../crates/terrane-cli/tests/shared_cache.rs) also exercise differing source demand, distinct program output, busy builds, collection and eviction. The [alias case](../crates/terrane-cli/tests/compilation_cache.rs) checks the same `S2027` error and history cold and warm, then repairs the import. These guard against a smaller cache obtained by sharing consumer-specific conclusions.
