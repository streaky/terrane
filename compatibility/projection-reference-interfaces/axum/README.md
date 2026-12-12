# Axum projection reference

[**Handwritten Terrane**](expected.trn) · [**IR-generated Terrane**](actual.trn) · [**Comparison findings**](findings.md)

The independent reference asks: can a Terrane caller build a router, turn a *ready* router into a service and await `axum::serve(listener, service)` without changing native meaning? This is a maintained, partial contract for the existing Rust crate, not a wrapper library, a full Axum binding, or a list of whatever the compiler accepts today. In particular, an `async function serve` would hide operations available on the owned server **before** it is awaited.

- **Subject:** crates.io `axum = 0.8.9`, default features plus `ws`, `x86_64-unknown-linux-gnu`. The [standalone Cargo manifest](Cargo.toml) and [lock](Cargo.lock) pin this reference independently of any consumer. The native Rustdoc toolchain is `nightly-2026-10-02`. This is not the full, feature-unified HTTP Server application graph.
- **Reviewed:** the routing declarations in [routing notes](notes/routing.md) and server construction, observation, shutdown and conditional await in [serving notes](notes/serving.md). Those notes are part of the contract wherever declaration text alone cannot encode a native obligation. The [positive](uses/accept/serve.trn) and [negative](uses/reject/missing-state.trn) examples describe caller behavior. They are not runnable servers or claims about current acceptance.
- **Outside this review:** declarations without an explicit expectation are **unreviewed**, not erroneous extra exposures. An explicitly excluded private carrier is not a missing type. Enabled Cargo features do not imply review coverage of every API they enable.

## Reproduce and inspect

From the repository root, run `compatibility/projection-reference-interfaces/axum/regenerate.sh`. Use `CARGO_NET_OFFLINE=true` with a populated Cargo cache. The script builds the pinned crate's Rustdoc, runs `terrane-interface-ir from-rustdoc --allow-gaps` on that document, then runs `to-terrane` on the resulting YAML. Only the generated side is replaced. The command prints its run directory under `target/projection-reference-interfaces/axum/`; retain `actual.ir.yaml`, `gaps.yaml` and `provenance.txt` when investigating a discrepancy. These artifacts are not compiler demand inventories or native proof results. This experiment supplies the Axum document, not defining documents for every transitive re-export.

Run `compatibility/projection-reference-interfaces/axum/regenerate.sh --check` to compare a fresh render byte-for-byte with `actual.trn` without replacing it. This checks snapshot drift only. The `uses/` sketches are reviewed manually; the command does not execute them or compare them with `expected.trn`.

The same run writes `requirements.yaml`. Look up `/projection/actual/axum/serve` under `constructors`, then `/projection/actual/axum/serve/Serve` under `into_future`. The first record describes the immediate native return; the second describes what must hold to consume it by awaiting. Neither is an executable binding.

Start comparisons at the same public module and operation, ignoring only `projection/expected` versus `projection/actual`. Check the YAML and the native evidence before assigning a cause: an omitted declaration, a wrong surface and a missing call-site proof are different findings. Snapshot text is useful for inspection, not a semantic completeness score.

For an upstream upgrade, review the manifest/lock, changed native signatures, feature gates and impl bounds first. Update handwritten expectations with native evidence, regenerate the actual side independently, and update the findings. Never copy generated declarations into the reference merely to remove a difference.
