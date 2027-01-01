# Rust oracle storage — milestone 1 measurements

Across two independent gateway checkouts, HTTP Server, two small fixtures and **their shared cache**, retained allocation fell by **624,467,968 bytes (10.36%)**. The largest saving was the second gateway: it added 409,432,064 bytes instead of 888,156,160. The first gateway still benefits on its own, but by much less. This is a comparison of fresh workspaces, not an estimate of space recoverable from an existing installation.

The contracts are in the manual's [shared cache](../manual/reference/records/packages/command-line.yaml), [build profiles](../manual/reference/records/internals/build-toolchain-profiles.yaml) and [projection resolution](../manual/reference/records/internals/projection-resolution.yaml) records.

## What was measured

Use separate release compilers and disposable trees for each side. Here the baseline was the installed development release `3feefa16e` and the comparison was the milestone 1 checkout based on `fdc43d8b8`, with Rust 1.100.1 and projection nightly 2026-10-02 on x86-64 Linux. Both used default application profiles, the same locked inputs and a private offline Cargo registry. Exclude existing `.trn`, `target` and VCS state. Give each side one fresh absolute `TERRANE_CACHE_DIR`, shared by all its commands. The original projects and normal user cache are not measurement roots.

Check gateway A, run `terrane test --filter test-admission-session-ownership`, repeat both commands, then check gateway B and the independent `streaky/http-server` tree. The gateway and server locks shared 89 package/version/source combinations out of 188 and 111 respectively, excluding the synthetic root. Then check two copies of [projected-static-associated-owner](../tests/conformance/run/projected-static-associated-owner), edit and restore the first twice, enable `serde` on `bytes` 1.12.1, then restore its original manifest and lock. Finish with ordinary `terrane cache gc`, not a clean.

Count files once by device and inode across the three non-overlapping trees (the small fixtures are inside A and B) and the managed cache. Allocation is `st_blocks × 512`; logical length is `st_size`. Include input files, hidden files, staging, current deliverables and all live cache entries, not trace logs or the unchanged Cargo registry. The copied inputs occupied 5,660,672 allocated bytes before either first check.

| Cumulative checkpoint | Allocated bytes before | Allocated bytes after | Files before | Files after |
| --- | ---: | ---: | ---: | ---: |
| Gateway A check | 2,069,614,592 | 1,976,688,640 | 28,479 | 7,810 |
| First test and unchanged repeats | 3,423,010,816 | 3,329,867,776 | 30,848 | 10,187 |
| Gateway B | 4,311,166,976 | 3,739,299,840 | 53,778 | 10,440 |
| HTTP Server | 5,579,522,048 | 4,958,625,792 | 68,303 | 15,240 |
| First small fixture | 5,799,174,144 | 5,176,414,208 | 69,537 | 16,091 |
| Second fixture and both edit/restore cycles | 5,813,174,272 | 5,190,414,336 | 69,584 | 16,138 |
| Feature enabled | 6,030,618,624 | 5,406,150,656 | 70,807 | 17,017 |
| Feature restored, before and after GC | 6,030,553,088 | 5,406,085,120 | 70,807 | 17,017 |

HTTP Server added 1,268,355,072 versus 1,219,325,952 bytes. Its distinct graph still compiled its own dependencies. The second small fixture cost 14,000,128 bytes in both runs. Source edits using `BytesMut::with_capacity` and `remaining_mut` added 12,288 versus 16,384 bytes while present and none on return. These edits did not ask a new question; the separate specialization case below did. Both feature variants remained warm. Normal collection removed zero entries on both sides.

Final logical length fell from 5,816,580,775 to 5,356,527,973 bytes. Btrfs can share extents between different inodes. Summing the **exclusive** column of `btrfs filesystem du --raw -s` for the four roots gave 5,251,842,048 versus 4,810,620,928 bytes. Neither the file allocation delta nor these extent snapshots predict bytes freed by deleting a particular tree: other references, compression and filesystem metadata matter.

## Where the bytes went

| Retained allocation, bytes | Before | After |
| --- | ---: | ---: |
| All project roots, excluding managed cache | 2,601,566,208 | 1,353,363,456 |
| Managed native intermediates | 3,291,844,608 | 3,915,579,392 |
| Other managed entries | 137,142,272 | 137,142,272 |

The following are **subsets**, not additional costs. Named probe files were counted across both local and managed storage. No unnamed file was attributed to a probe by size alone.

| Selected retained files, allocated bytes | Before | After |
| --- | ---: | ---: |
| Probe fingerprints, excluding diagnostics | 55,570,432 | 0 |
| Probe diagnostics | 90,931,200 | 0 |
| Other named probe outputs | 45,797,376 | 0 |
| Generated probe sources | 401,408 | 0 |
| Named probe incremental files | 0 | 0 |
| Local proof maps | 1,462,272 | 1,490,944 |
| Local projection workspace records, excluding proof maps and targets | 544,587,776 | 544,587,776 |
| Local Rustdoc staging and metadata | 424,972,288 | 424,898,560 |
| Published test artifacts | 176,029,696 | 175,939,584 |
| Cargo staging target for finished artifacts | 176,037,888 | 175,947,776 |

The existing gateway checkout's historical incremental directories were **not** present in the fresh baseline. No legacy cleanup, artifact deduplication or cross-graph reuse is credited here.

## Compiler work and outcomes

Count successful toolchain `execve` calls with `strace -f -qq -s 8192 -e trace=execve`, joining unfinished/resumed calls by process. Exclude proxies and failed path searches. Probe counts are the bound, call and type probe binaries within the rustc column. Attribute dependency work by the rustc output directory used by those binaries, excluding the synthetic library and the probes themselves. Each entry is **before → after**. Wall time includes tracing and is a single observation, not a benchmark distribution.

| Operation | Wall seconds | Cargo | rustc | Rustdoc | Probe rustc |
| --- | ---: | ---: | ---: | ---: | ---: |
| Gateway A check | 254.514 → 184.123 | 78 → 78 | 6,652 → 4,244 | 59 → 59 | 5,882 → 3,473 |
| First selected test | 43.106 → 70.732 | 19 → 18 | 248 → 226 | 0 → 0 | 16 → 0 |
| Repeat check | 0.314 → 0.364 | 3 → 3 | 1 → 1 | 0 → 0 | 0 → 0 |
| Repeat test | 0.615 → 0.665 | 5 → 5 | 1 → 1 | 0 → 0 | 0 → 0 |
| Gateway B check | 192.044 → 108.686 | 78 → 78 | 6,127 → 3,506 | 58 → 58 | 5,882 → 3,473 |
| HTTP Server check | 122.576 → 77.044 | 53 → 53 | 4,063 → 1,912 | 33 → 33 | 3,464 → 1,312 |
| First small fixture | 8.380 → 7.376 | 15 → 15 | 278 → 186 | 2 → 2 | 138 → 44 |
| Second small fixture | 1.015 → 1.115 | 10 → 10 | 29 → 29 | 0 → 0 | 0 → 0 |
| Each source edit or return | 0.565–0.615 → 0.614–0.715 | 12 → 12 | 6 → 6 | 0 → 0 | 0 → 0 |
| Feature enabled | 10.180 → 9.930 | 17 → 17 | 281 → 187 | 2 → 2 | 138 → 44 |
| Feature restored | 0.565 → 0.765 | 13 → 13 | 5 → 5 | 0 → 0 | 0 → 0 |

The first test was 27.626 seconds slower despite the same 220 application build-directory rustc executions and fewer probes. The test itself took 0.016 versus 0.028 seconds and passed on all four runs. The trace does not establish the reason for the wall-time difference. Together, the first check and first test took 297.620 versus 254.855 seconds.

Across the main sequence, probe dependency compilations fell from 509 to 318. Gateway A needed 191 on each side; B went from 191 to **zero**. HTTP Server needed 121 on each side. Discarding the synthetic package has a cost: its empty library compiled 33 times instead of 8. A separate build directory for each generated manifest would have compiled the first gateway's 191 dependencies twice: exposing existing owners changed only the generated root. The final comparison used one compatible directory, without sharing answers.

The locks, projected dependencies, interface inventories, checked calls, bound dependencies, owner aliases and removed-member records agreed across all five projects after normalizing disposable root paths. No common bound question changed answer. In the gateway, 2,405 bound questions were common; the new maps omitted 30 old keys and added 56. The current proof maps are not expected to be byte-identical to the old ones.

The baseline retained four failures each for `Option<&T>`, `GetAll<'a, T>`, `Iter<'a, T>` and `ValueIter<'a, T>`. Watching generated files before cleanup accounted for all 3,473 probes per gateway and 1,312 for the server. None of the bound sources contained a standalone `T`. With `http::HeaderValue` selected, each project saved 10 positive and 6 negative answers: the option satisfied all four traits; the three views satisfied `Send` and `Sync` but not `Clone` or `Copy`. The [scoped view fixture](../crates/terrane-compiler/src/semantics/capabilities.rs) and [oracle tests](../crates/terrane-rust-analysis/src/oracle.rs) distinguish valid rejection from an ill-formed or unresolved question.

## One new question and incremental history

Run the [generic specialization fixture](../crates/terrane-compiler/src/rust_interop/projection/work.rs) separately with a fresh cache, excluding its fixed vendored sources. Check `render_many` on `First`, repeat, add a call on `bool` without removing `First`, restore, then repeat the edit and restore. Both compilers submitted **8, 0, 1, 0, 0, 0** probes. The first extension required no dependency or Rustdoc compilation. Its wall time was 4.371 versus 4.121 seconds. The two restores agreed at 188,235,776 bytes and 894 files before, 188,051,456 bytes and 853 files after. The edited state occupied 8,192 bytes more on both sides.

To separate the effects, use two small Cargo workspaces on the pinned nightly, each with `itoa` 1.0.18 and `memchr` 2.8.3. Check a batch of alternating `Copy` successes and failures on `(u8, [u8; N])` and `(String, [u8; N])`, then just two probes. Reverse outcomes on the second root and on the smaller batch while recycling binary names. Include both roots and the build directory. This controlled Cargo experiment explicitly enables incrementals in its first row; it does not describe the fresh gateway default.

| Retained allocation after both small batches | 8 initial probes per root | 64 initial probes per root |
| --- | ---: | ---: |
| Forced incremental, private builds | 8,593,408 | 42,311,680 |
| Incremental off, private builds | 2,924,544 | 5,218,304 |
| Incremental off, shared build | 1,511,424 | 2,887,680 |
| Shared build, retire synthetic package after each batch | 1,286,144 | 1,286,144 |

At 64 probes, 37,093,376 bytes were incremental state alone. Without incremental compilation, the second large batch took 0.590 seconds privately and 0.305 seconds shared; Cargo reported both dependencies fresh only in the latter. Sharing alone still left 1,601,536 bytes under the synthetic package. The last row uses package-only Cargo cleanup as a control, not whole-cache deletion. The [leased build tests](../crates/terrane-compiler/src/rust_interop/projection/cargo_workspace/probe_tests.rs) exercise the compiler's own cleanup, concurrent name reuse, changed inputs, failed and interrupted batches, and collection while busy.
