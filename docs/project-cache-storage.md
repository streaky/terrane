# Project cache inspection and cleanup — milestone 3 measurements

On a disposable copy of `game-gateway`, `terrane cache clean --project` removed **6.22 GiB of allocated files (91.29%)**. Preview and removal agreed, including the reason groups. A second pass removed nothing. This measures migration of an existing checkout, not savings on a fresh build or a prediction of free space on another disk.

## Migrating an older checkout

Copy the existing `.trn/` with hard links preserved and copy-on-write extents, alongside the locked [gateway inputs](artifact-build-storage.md#workload-and-accounting). Use an isolated home, a separate empty `TERRANE_CACHE_DIR` and the release compiler built on `651662fc0`. Do not run commands in the original project. Independently enumerate regular files by device and inode, counting `st_blocks × 512` and `st_size`, without following symlinks. Directory metadata and the fixed Cargo registry are excluded. The copy shared extents with the original, so unlinking it did **not** free 6.22 GiB of unique physical extents.

| Project `.trn/` | Files | Allocated bytes | Logical bytes |
| --- | ---: | ---: | ---: |
| Before | 108,512 | 7,314,997,248 | 7,022,982,910 |
| Selected by both preview and cleanup | 93,540 | 6,677,950,464 | 6,391,567,431 |
| After | 14,972 | 637,046,784 | 631,415,479 |

The independent totals agreed with `terrane cache info --project` on both sides. Preview left the inventory unchanged. The files left after removal retained their identities, lengths, block counts, modification times and link counts. Preview took 26.5 seconds and removal 29.9 seconds in this run; rechecking the remaining files took 1.8 seconds. These are explicit operations, not part of an ordinary check or editor refresh.

| Removed group | Files | Allocated bytes |
| --- | ---: | ---: |
| Obsolete Cargo intermediates | 93,346 | 6,240,784,384 |
| Superseded Rustdoc data | 109 | 250,597,376 |
| Staged executable identical to the published one | 1 | 175,767,552 |
| Old compiler snapshots | 82 | 10,203,136 |
| Old workspace proof answers | 2 | 598,016 |

Holding the dependency resolution lock excluded 91,360 candidates. The remaining 2,180 were outside that workspace. After release, the ordinary cleanup matched the unlocked preview. The [CLI cases](../crates/terrane-cli/tests/shared_cache.rs) also exercise busy role, Cargo, oracle and incremental-session locks, missing and mismatched build-script receipts, links, nested projects, other exports and malformed options.

The published runner remained (175,767,552 allocated bytes), as did 7,847,936 bytes of rebuildable work and 208,146,432 bytes of protected data including the old local projection, history and locks. Another 245,284,864 bytes were unclassified and intentionally left alone. For example, a runner deep in a Cargo output directory had a different length from the published runner. A filename is not evidence of an independent, identical copy.

## Offline recovery and collection

With the prepared Cargo registry and toolchains, an offline `check` on the cleaned copy took 118.855 seconds. `test --filter test-admission-session-ownership` took 32.040 seconds and passed. These times include populating an initially empty user cache; they are not the marginal cost of deleting the legacy files. The dependency lock was unchanged. The check replaced the old full projection with a reference, and neither command recreated local proof maps.

After both commands, `.trn/` occupied **432,496,640 allocated bytes** across 14,997 distinct regular files. `cache info --project` attributed another 2,591,592,448 allocated bytes to 99 managed entries, including 606,208 bytes for two independent proof entries and 8,192 bytes for the reference index. The warm total for this one project and its observed entries was 3,024,089,088 bytes. Do not sum these estimates across projects: some entries belong to several projects, and the index is a bounded observation history, not an ownership list.

For a separate collection test, move this store to a different absolute path, set `TERRANE_CACHE_DIR` accordingly and set a one-byte budget in the isolated home. With a shared reader on the declaration proofs, `cache gc` removed 98 entries, including the reference index, and skipped one busy entry. The 542,978-byte proof map was still readable and unchanged across another collection. After release, collection removed it without reopening the project. No project files changed during that last collection. These forced evictions do **not** count towards savings.

## Fresh workspaces

The [milestone 2 workload](artifact-build-storage.md#workload-and-accounting) used **122,880 more allocated bytes (120 KiB)** this time. The benefit on fresh projects is that private proof answers now expire under the normal cache policy, not that moving them saves bytes. No fresh project reported any eligible legacy files.

Use the same x86-64 Linux toolchains, default profiles and offline sources, with a new absolute cache shared by the two gateway checkouts, HTTP Server and the two small fixtures. The 203 input files matched the [recorded input fingerprint](artifact-build-storage.md#correctness-checks). The initial trees occupied 5,660,672 allocated bytes. Count each device/inode pair once across **all** project roots and the cache, not once per project report.

| Cumulative checkpoint | Milestone 2 bytes | Milestone 3 bytes | Files before | Files after |
| --- | ---: | ---: | ---: | ---: |
| Gateway A check | 1,774,145,536 | 1,774,153,728 | 7,816 | 7,820 |
| First selected test and unchanged repeats | 2,775,478,272 | 2,775,576,576 | 10,191 | 10,195 |
| Gateway B check | 2,982,260,736 | 2,982,367,232 | 10,449 | 10,457 |
| HTTP Server check | 4,112,662,528 | 4,112,777,216 | 15,256 | 15,268 |
| First fixture | 4,308,430,848 | 4,308,549,632 | 16,104 | 16,119 |
| Second fixture and both edit/restore cycles | 4,309,147,648 | 4,309,270,528 | 16,149 | 16,166 |
| Feature enabled | 4,530,405,376 | 4,530,528,256 | 17,032 | 17,049 |
| Feature restored, before and after GC | 4,530,401,280 | 4,530,524,160 | 17,032 | 17,049 |

The second gateway added 206,790,656 bytes; the server added 1,130,409,984. The two fixtures added 195,772,416 and 720,896 bytes respectively. Each source edit added 16,384 bytes and each restore returned to the same allocation. Enabling `serde` on `bytes` added 221,257,728 bytes. Restoring the original manifest and lock kept the alternate graph warm. Ordinary `cache gc` removed no entries. Final logical length was 4,480,788,853 bytes and the summed Btrfs exclusive column was 4,462,845,952 bytes.

Project trees fell from 208,183,296 to 206,782,464 bytes. The same 1,490,944 bytes of answers moved to seven private proof slots, with seven extra lock files. Five observation indexes and their locks added 32,768 bytes. The other 90,112 bytes of the net increase were in the artifact directories, which include the gateway runner and freshness records. Managed native work remained at 3,740,364,800 bytes. The second gateway referenced 2,572,345,344 shared bytes, much more than its incremental cost because the two gateways used the same native storage.

## Compiler work and correctness

Count successful toolchain executions with the [same trace method](oracle-build-storage.md#compiler-work-and-outcomes). Counts matched milestone 2 **at every step**. Probes are a subset of rustc.

| Operation | Wall seconds, milestone 2 | Wall seconds, milestone 3 | Cargo | rustc | Rustdoc | Probe rustc |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Gateway A check | 215.566 | 190.225 | 79 | 4,244 | 59 | 3,473 |
| First selected test | 43.460 | 42.506 | 18 | 226 | 0 | 0 |
| Repeat check | 0.414 | 0.414 | 3 | 1 | 0 | 0 |
| Repeat test | 0.715 | 0.665 | 5 | 1 | 0 | 0 |
| Gateway B check | 117.971 | 107.497 | 79 | 3,506 | 58 | 3,473 |
| HTTP Server check | 85.984 | 74.485 | 54 | 1,912 | 33 | 1,312 |
| First fixture | 7.677 | 7.325 | 15 | 186 | 2 | 44 |
| Second fixture | 1.116 | 1.065 | 10 | 29 | 0 | 0 |
| Each source edit or return | 0.665 | 0.615–0.665 | 12 | 6 | 0 | 0 |
| Feature enabled | 10.182 | 9.879 | 18 | 187 | 2 | 44 |
| Feature restored | 0.615 | 0.615 | 13 | 5 | 0 | 0 |

Through feature restoration, the commands took 437.185 seconds versus 486.359 seconds previously. One traced run per revision cannot establish a speedup. There were still 342 Cargo, 10,321 rustc, 154 Rustdoc and 8,346 probe executions, including 318 dependency compilations in the probe directories, none on gateway B. The harness recorded 104.639 user and 173.704 system CPU seconds for waited-for children, including tracing. This is not a compiler-only CPU measurement and there is no corresponding milestone 2 sample.

For the [separate new-question case](oracle-build-storage.md#one-new-question-and-incremental-history), the six checks submitted **8, 0, 1, 0, 0, 0** probes again. The first extension took 3.920 seconds, with no dependency compilation or Rustdoc. Each extension added 8,192 bytes. Both restores returned to 187,817,984 allocated bytes and 857 files, up one 4,096-byte block and four files from milestone 2, excluding fixed vendored inputs.

The gateway ownership test passed twice. The gateway and server locks were unchanged. The normalized projection and lock fingerprint matched milestone 2, including the six recorded interface fields. The two gateways agreed on all 2,461 common decisive bound answers and 19 call answers. The gateways used distinct projection payloads; the small fixtures used the same one.
