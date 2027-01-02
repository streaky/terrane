# Native reuse with host code — milestone 5 measurements

In either build order, the second of the gateway and HTTP Server compiled **116 fewer registry units** and added about **30 MiB less native work**. The complete sequence saved **37,363,712 allocated bytes (0.83%)**. The small mixed fixture saved 37 MiB on its second project alone. Neither result approaches the [pure registry pair](overlapping-build-storage.md#one-extra-dependency-both-orders): the big host programs and crates using their output are still separate. Planning cost increased, and this comparison does not establish a speedup.

## Comparison

Use the [same inputs and accounting](artifact-build-storage.md#workload-and-accounting) and [exec tracing](oracle-build-storage.md#compiler-work-and-outcomes) as before. These are new runs on both sides of the change, not a subtraction from an old table. The reviewed baseline is `e48bb35e53` (run 86); the saved release CLI identifies `308cd8751`, the same compiler before the concise-spec correction. The intermediate M5 release measures the split in `c80e695d46`, before changing proof reuse or planning. The later fix for two writers competing for the same empty slot is included in the [combined comparison](proof-build-storage.md); these serial builds had no such contention. Executable SHA-256 values, M4 then M5:

```text
fd1339e3e01990f74cc19b40063d565712bcfedaa32bb5569bdb2296e6b98eb3
398845b8931c21c87def0d9f2743d9d4ed97f0c8f95b0e472e5eef9769ea9f03
```

Use Linux x86-64, Rust 1.100.1, projection nightly 2026-10-02, ordinary profiles, `CARGO_BUILD_JOBS=8` and no test-worker pool. Give each release and order fresh trees and one new absolute shared cache. Use an isolated home and the same private offline Cargo registry. The developer's projects and cache are not part of the experiment. Count all roots together, once per device/inode, including authored inputs, hidden files, generated roles and the managed cache. Allocation is `st_blocks × 512`; directory metadata, traces and the fixed source store are excluded. Btrfs exclusive extents are a separate observation, not a prediction of reclaimable space.

Arrows mean reviewed M4 → M5. Times are individual traced wall seconds. Count successful real toolchain executions, not rustup dispatch or failed path lookups. A registry compilation has a crate name, output directory and registry source. Count repeated selections, not unique package names. For each missing invocation on the second project, match an actual first-project compilation by role, registry package/version, crate, selected cfgs and target, with multiplicity. All 57 and all 116 matched in both orders. This is a measurement cross-check, not a freshness key.

## Mixed fixture, both orders

Copy [mixed-native](../tests/fixtures/mixed-native) twice. A and B use the same `bytes` but different local script and macro inputs. In B change the build input from 11 to 12 and the macro expansion from 21 to 22. Check and run the first project, check and run the second, check A again and run ordinary `cache gc`. Reverse the order with a new store. Each row is the **increment** for check plus run, not a cumulative size.

| Project | All allocated bytes | Native bytes | Files | Registry compilations | Wall seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| A first | 521,674,752 → 521,682,944 | 418,406,400 → 418,414,592 | 1,481 → 1,486 | 149 | 17.052 → 17.456 |
| B second | 440,201,216 → 401,387,520 | 418,381,824 → 379,568,128 | 1,465 → 1,042 | 149 → 92 | 10.845 → 10.795 |
| B first | 521,678,848 → 521,687,040 | 418,410,496 → 418,418,688 | 1,481 → 1,486 | 149 | 17.203 → 17.504 |
| A second | 440,205,312 → 401,391,616 | 418,385,920 → 379,572,224 | 1,465 → 1,042 | 149 → 92 | 10.846 → 10.745 |

The first project cost 8,192 extra bytes. On the second, the oracle avoided one registry compilation and 638,976 bytes; the generated application avoided 56 and 38,182,912 bytes. Rustdoc added 8,192 bytes and avoided no registry compilation. In either order the first check/run used 24 → 28 Cargo, 276 → 280 rustc and four Rustdoc invocations; the second used 23 → 27, 272 → 223 and two. Both checks still submitted 44 probes. The unchanged check added no bytes. The final A-first totals before and after collection were 961,949,696 → 923,144,192 bytes and 2,964 → 2,546 files; B-first added 8,192 bytes to both totals.

Both orders printed `true`, `11`, `21` for A and `true`, `12`, `22` for B on separate lines. All 10 positive and 20 negative bound answers agreed by question. Compare the lock, six projection fields and history with each project's isolated run, replacing only the actual path-sensitive native build ID in the projected fields and excluding the two derived identity hashes from history. The [CLI regression](../crates/terrane-cli/tests/shared_cache.rs) changes the script alone to 13, then the macro alone to 23, checks A again and forces B through Cargo after removing its published artifact. `bytes` archives and metadata retained their inodes and modification times.

## Gateway and HTTP Server

Use the [full check, selected test and edit sequence](oracle-build-storage.md#what-was-measured), starting with 5,660,672 bytes. As a separate control check **only** the server, then gateway A, with new trees. The following are incremental native bytes and registry compilations. The first three rows of each order include no test build.

| Order and role | First native bytes | First units | Second native bytes | Second units |
| --- | ---: | ---: | ---: | ---: |
| Gateway first, Rustdoc | 502,771,712 → 502,775,808 | 182 | 285,483,008 → 277,233,664 | 120 → 92 |
| Gateway first, oracle | 385,781,760 → 385,789,952 | 189 | 223,924,224 → 216,281,088 | 121 → 91 |
| Gateway first, application | 596,574,208 → 596,586,496 | 284 | 530,333,696 → 515,231,744 | 252 → 194 |
| Server first, Rustdoc | 285,581,312 → 285,585,408 | 120 | 502,673,408 → 494,424,064 | 182 → 154 |
| Server first, oracle | 223,924,224 → 223,932,416 | 121 | 385,781,760 → 378,138,624 | 189 → 159 |
| Server first, application | 530,337,792 → 530,345,984 | 252 | 596,578,304 → 581,480,448 | 284 → 226 |

When second, HTTP Server added 1,128,165,376 → 1,097,175,040 bytes overall. The second gateway with the **same** graph as A still added 184,107,008 → 184,111,104 bytes. It had no registry compilations to remove, and still asked all the same questions. In the reverse control, server and gateway took 84.396 → 88.148 and 180.655 → 181.542 seconds. The server used 82 → 84 Cargo, 1,922 → 1,924 rustc and 34 Rustdoc; the gateway used 115 → 117, 4,248 → 4,134 and 49. Reverse totals before and after GC were 2,901,889,024 → 2,870,927,360 bytes, 12,591 → 11,769 files.

### Where the native bytes went

Follow actual `--extern` edges from rustc output directories, translating sandbox destinations back to their leased storage. Identify host programs by build-script and proc-macro compilations. Associate script runs with their output directories by Cargo's run fingerprints, and match the compiled script to its dependent package in the same graph. Propagate effects to consumers before classifying remaining inputs of host programs. These are disjoint **retained allocations** after the full sequence, not package counts. Downstream includes generated application and support crates. Other includes document fingerprints, locks, rosters and directory-wide Cargo records. Do not assign native source or a script's C archives to a Rust probe merely because it was the caller.

| Native allocation | Rustdoc | Oracle | Application and tests |
| --- | ---: | ---: | ---: |
| Independent libraries | 39,464,960 → 32,641,024 | 40,828,928 → 33,693,696 | 158,531,584 → 140,701,696 |
| Independent inputs of host programs | 11,223,040 → 9,801,728 | 4,640,768 → 4,132,864 | 12,242,944 → 8,540,160 |
| Scripts and procedural macros | 478,363,648 | 353,439,744 | 900,591,616 |
| Script execution and output | 30,121,984 | 30,019,584 | 119,652,352 |
| Downstream units | 241,532,928 | 194,850,816 | 1,123,295,232 |
| Other | 946,176 → 942,080 | 20,480 → 28,672 | 28,672 → 40,960 |

The server avoided 28 Rustdoc, 30 oracle and 58 application compilations; seven of the 116 were inputs of host programs. The feature edit avoided another 21 application compilations. The compiler leases only the matching independent package directories. It does not copy fingerprints or mount a different graph's output tree writable. The generated role has its own resolution and profile. A package that runs host code, observes mutable sources or depends on either stays out of the shared selection, as does another version with the same directory name. Even an inactive metadata edge can veto reuse. Cargo decides which units and features actually build. See the [build contract](../manual/reference/records/internals/build-toolchain-profiles.yaml).

### All roots, work and cost

Cumulative storage includes the other projects' as-yet unbuilt inputs. Work and wall time are per command. Probes are part of rustc.

| Checkpoint | Allocated bytes | Files | Wall seconds | Cargo | rustc | Rustdoc | Probes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A check | 1,773,711,360 → 1,773,740,032 | 7,821 → 7,826 | 183.497 → 191.917 | 124 → 126 | 4,248 → 4,250 | 59 | 3,473 |
| Selected test | 2,775,011,328 → 2,775,068,672 | 10,196 → 10,201 | 41.679 → 41.880 | 18 → 20 | 226 → 228 | 0 | 0 |
| Repeat check | unchanged | unchanged | 0.314 | 3 | 1 | 0 | 0 |
| Repeat test | unchanged | unchanged | 0.615 → 0.564 | 5 | 1 | 0 | 0 |
| B check | 2,959,118,336 → 2,959,179,776 | 10,413 → 10,418 | 99.668 → 105.227 | 101 → 103 | 3,510 → 3,512 | 35 | 3,473 |
| Server | 4,087,283,712 → 4,056,354,816 | 15,183 → 14,361 | 76.491 → 78.538 | 73 → 75 | 1,922 → 1,808 | 24 | 1,312 |
| First small fixture | 4,283,043,840 → 4,252,114,944 | 16,037 → 15,215 | 6.975 → 7.025 | 18 | 194 | 2 | 44 |
| Second small fixture | 4,283,764,736 → 4,252,835,840 | 16,084 → 15,262 | 1.065 → 1.115 | 12 | 31 | 0 | 0 |
| Each edit / restore, twice | +16,384 / back | unchanged | 0.665–0.715 → 0.665 | 14 | 8 | 0 | 0 |
| Enable `serde` | 4,505,006,080 → 4,467,642,368 | 16,968 → 15,996 | 9.479 → 9.379 | 19 → 21 | 191 → 172 | 2 | 44 |
| Restore manifest and lock | 4,505,001,984 → 4,467,638,272 | 16,968 → 15,996 | 0.615 | 15 | 7 | 0 | 0 |
| Ordinary GC | unchanged | unchanged | 0.414 → 0.464 | 0 | 0 | 0 | 0 |

Before GC the traced sequence took 423.107 → 439.233 seconds. Five more Cargo configuration reads and five more metadata queries checked generated workspaces. Cargo ran **444 → 454** times, including 120 unit plans and 116 document generations on each side. Rustc ran 10,363 → 10,236 times: 137 fewer registry compilations offset by 10 extra invocations. Rustdoc ran 122 times including queries. Both sides submitted 8,346 probes. This is the baseline for [milestone 6](proof-build-storage.md).

M5 retained 206,798,848 project bytes including 186,810,368 for deliverables and inspection. Of 4,260,839,424 managed bytes, 3,702,390,784 were native, 238,600,192 projections, 195,465,216 Rustdoc and 1,490,944 proofs. There was no legacy cleanup. Total logical length fell from 4,455,473,824 to 4,421,455,744 bytes. The sum of the Btrfs exclusive columns was 4,303,024,128 → 4,242,554,880 bytes.

### Correctness

The [203-file input and six-field output fingerprints](artifact-build-storage.md#correctness-checks) matched. Original files, locks, histories, projected interfaces, owner aliases, checked calls and removals agreed in both orders. Compare decisive answers by role and full question, not by recycled file name: all 2,461 bounds and 19 calls on the gateway and 1,067 bounds and six calls on the server agreed. Both gateway ownership tests passed. Nightly and stable rustc both received the enabled `serde` feature. The separate [one-question witness](oracle-build-storage.md#one-new-question-and-incremental-history) submitted 8, 0, 1, 0, 0, 0 probes. Both restores returned to 187,748,352 allocated bytes and 857 files excluding its fixed vendor tree.
