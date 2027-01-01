# Finished artifacts and projection storage — milestone 2 measurements

The two gateway checkouts, HTTP Server, two fixtures and their shared cache used **875,683,840 fewer allocated bytes (16.20%)** than [milestone 1](oracle-build-storage.md). The project trees shrank by 1,145,180,160 bytes and the cache grew by 269,496,320 bytes. This is a net saving on fresh builds, not an estimate of what cleanup would reclaim on an existing checkout.

## Workload and accounting

Repeat the [milestone 1 workload](oracle-build-storage.md#what-was-measured) on x86-64 Linux with default application profiles, release compilers, Rust 1.100.1 and projection nightly 2026-10-02. Compare the earlier milestone 1 run (based on `fdc43d8b8`, committed as `be97ad85fb`) with milestone 2 based on `be97ad85fb`. Use one fresh absolute `TERRANE_CACHE_DIR` for the three independent trees, a private offline Cargo registry and no pre-existing build directories. The [fixture](../tests/conformance/run/projected-static-associated-owner) copies are inside the gateway trees. The original projects and user cache are not measurement roots.

Both input sets occupied 5,660,672 allocated bytes. The gateway and server locks again had 188 and 111 packages with 89 in common, excluding the synthetic root. The earlier input trees and private registry were not retained; these comparisons establish matching sizes and graph counts, not byte identity of every input across runs. A separate comparison below uses the saved milestone 1 executable and identical current fixture inputs.

Count files once by device and inode across **all** roots, including hidden files, deliverables and the cache. Use `st_blocks × 512` for allocation and `st_size` for logical length. Exclude trace logs, directory metadata and the fixed Cargo registry. Figures are cumulative, including the initial inputs.

| Checkpoint | Milestone 1 bytes | Milestone 2 bytes | Files before | Files after |
| --- | ---: | ---: | ---: | ---: |
| Gateway A check | 1,976,688,640 | 1,774,145,536 | 7,810 | 7,816 |
| First selected test and unchanged repeats | 3,329,867,776 | 2,775,478,272 | 10,187 | 10,191 |
| Gateway B check | 3,739,299,840 | 2,982,260,736 | 10,440 | 10,449 |
| HTTP Server check | 4,958,625,792 | 4,112,662,528 | 15,240 | 15,256 |
| First fixture | 5,176,414,208 | 4,308,430,848 | 16,091 | 16,104 |
| Second fixture and both edit/restore cycles | 5,190,414,336 | 4,309,147,648 | 16,138 | 16,149 |
| Feature enabled | 5,406,150,656 | 4,530,405,376 | 17,017 | 17,032 |
| Feature restored, before and after GC | 5,406,085,120 | 4,530,401,280 | 17,017 | 17,032 |

The second gateway added 206,782,464 bytes instead of 409,432,064. HTTP Server added 1,130,401,792 instead of 1,219,325,952. The first fixture added 195,768,320 instead of 217,788,416; the compatible second fixture added **716,800 instead of 14,000,128**. Both `BytesMut::with_capacity` / `remaining_mut` edits cost 16,384 bytes while present and nothing on return. The `serde` variant of `bytes` 1.12.1 cost more to add (221,257,728 versus 215,736,320 bytes). Restoring the original manifest and lock kept the alternate graph warm, including its 5,586,944-byte projection. Ordinary `terrane cache gc` removed zero entries on both sides.

Final logical length fell from 5,356,527,973 to 4,480,672,624 bytes. The summed **exclusive** column from `btrfs filesystem du --raw -s` fell from 4,810,620,928 to 4,462,731,264 bytes. Shared extents, compression, metadata and references outside a tree mean neither difference predicts the space freed by deleting it.

## What remains

| Retained allocation, bytes | Milestone 1 | Milestone 2 |
| --- | ---: | ---: |
| All project trees | 1,353,363,456 | 208,183,296 |
| Managed native work, including its staging | 3,915,579,392 | 3,740,364,800 |
| Other managed entries | 137,142,272 | 581,853,184 |

- **Native outputs.** The gateway test slot and its records occupied 175,964,160 bytes. The runner had one link and no identical managed copy. The former project Cargo target occupied 175,947,776 bytes; the new managed target retained 8,192 allocated bytes of dependency information and empty lock files. No named probe fingerprints, diagnostics, sources or incremental files remained. The distinct HTTP graph still built its own dependencies.
- **Projection data.** Local projection workspace records excluding proof maps and targets fell from 544,587,776 to 204,800 bytes. Five `projection.ref` files used 1,282 logical bytes (20,480 allocated); no workspace retained `projection.json`. Managed payloads occupied 238,600,192 bytes. The two eligible fixtures read one 5,562,368-byte payload. Each gateway retained its own 91,361,280-byte payload despite matching content: host-sensitive graphs cannot borrow each other's results. HTTP Server also used a private entry. Local proof maps stayed at 1,490,944 bytes.
- **Rustdoc.** Local staging and metadata fell from 424,898,560 to 49,152 bytes. Only Cargo bookkeeping remained in the dependency targets, not raw crate JSON or project artifact maps. Managed Rustdoc occupied 219,398,144 private and 1,015,808 portable bytes, including the information needed to distinguish same-named crates. These figures and the projection payloads are subsets of other managed entries, not additional costs.

## Compiler work and recovery costs

Count successful real toolchain executions using the [same trace method](oracle-build-storage.md#compiler-work-and-outcomes). Probes are a subset of rustc. One number means identical counts; arrows show milestone 1 → milestone 2. Times are single traced observations, not benchmark distributions.

| Operation | Wall seconds | Cargo | rustc | Rustdoc | Probe rustc |
| --- | ---: | ---: | ---: | ---: | ---: |
| Gateway A check | 184.123 → 215.566 | 78 → 79 | 4,244 | 59 | 3,473 |
| First selected test | 70.732 → 43.460 | 18 | 226 | 0 | 0 |
| Repeat check | 0.364 → 0.414 | 3 | 1 | 0 | 0 |
| Repeat test | 0.665 → 0.715 | 5 | 1 | 0 | 0 |
| Gateway B check | 108.686 → 117.971 | 78 → 79 | 3,506 | 58 | 3,473 |
| HTTP Server check | 77.044 → 85.984 | 53 → 54 | 1,912 | 33 | 1,312 |
| First fixture | 7.376 → 7.677 | 15 | 186 | 2 | 44 |
| Second fixture | 1.115 → 1.116 | 10 | 29 | 0 | 0 |
| Each source edit or return | 0.614–0.715 → 0.665 | 12 | 6 | 0 | 0 |
| Feature enabled | 9.930 → 10.182 | 17 → 18 | 187 | 2 | 44 |
| Feature restored | 0.765 → 0.615 | 13 | 5 | 0 | 0 |

The sequence through feature restoration took 463.459 versus 486.359 seconds. It used 338 versus 342 Cargo executions, with the same 10,321 rustc, 154 Rustdoc and 8,346 probe executions. A matched feature-change trace identified the extra invocation there as `cargo config get --format json`. Both stable and nightly rustc received `--cfg feature="serde"`. There were still 318 probe dependency compilations, none on gateway B. The gateway ownership test passed twice, including actual execution on the warm repeat. The trace does not explain the variation in cold-build time.

For [one new native question](oracle-build-storage.md#one-new-question-and-incremental-history), repeat the separate `render_many` experiment with fixed vendored sources excluded. Both versions submitted **8, 0, 1, 0, 0, 0** probes. The first extension took 4.121 versus 4.471 seconds, with no Rustdoc or dependency compilation. Both restores occupied 188,051,456 versus 187,813,888 bytes and 853 files; each extension added 8,192 bytes temporarily.

Deleting the sole public artifact has a cost. A small executable that printed `41` retained two identical allocations totaling 11,853,824 bytes before and one of 5,926,912 after. Removing only the published executable and rebuilding took 0.125 versus 0.309 seconds. Milestone 1 could republish without compiling; milestone 2 compiled the application once and **no dependencies**. Changing the output to `42` compiled just the application on both versions. Neither unchanged repeat compiled a crate. Same-device and cross-device builds of an executable, an inspection archive and a dynamic library all produced independent, usable files without retained duplicates.

## Correctness checks

The gateway and server lockfiles were unchanged. The gateway copies agreed on all 2,461 common bound answers. After normalizing disposable roots, each project pair agreed on projected dependencies, interface inventories, checked calls, bound dependencies, native owner aliases and removals. Declaration counts matched the earlier run: 3,595 per gateway, 1,740 for HTTP Server and 129 per fixture. The saved milestone 1 and current compilers also agreed on those six fields and the lock for the same fixture. Passing a string to `BytesMut::with_capacity` produced the same `T0012` at line 7, column 39, and restoring the source succeeded offline.

The [cache scenarios](../crates/terrane-cli/tests/shared_cache.rs), [compilation recovery cases](../crates/terrane-cli/tests/compilation_cache.rs) and [resolution tests](../crates/terrane-compiler/src/rust_interop/projection/resolution/tests.rs) exercise damaged or missing entries, untrusted local data, isolation, offline replay and replacement while a binary is running. See the manual for [cache ownership](../manual/reference/records/packages/command-line.yaml), [artifact publication](../manual/reference/records/internals/build-toolchain-profiles.yaml) and [projection resolution](../manual/reference/records/internals/projection-resolution.yaml).

For subsequent comparisons, these SHA-256 fingerprints use compact UTF-8 JSON with sorted object keys, no ASCII escaping and lowercase hexadecimal hashes:

- Inputs: `6ddca6c16a41a1d28e6742568b6a6482ff53275b604db1fa03c149c37aa85f76` over the sorted list of `[relative POSIX path, file hash]` pairs for the 203 files in a single unbuilt tree (`projects/`, `packages/`, `fixture/`).
- Outputs: `c5c3f2bb6720542d9432d70849cea246f0b6745bb61e01c2ae7f68089fb7a453` over a list of `[lockfile hash, projection object]` pairs for gateway A, HTTP Server and fixture A in that order after restoration. Include only `dependencies`, `interface_inventory`, `checked_calls`, `bound_dependencies`, `native_owner_aliases` and `removed`. None of these fields contained a disposable root path.
