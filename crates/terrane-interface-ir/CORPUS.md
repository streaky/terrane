# Rust surface corpus

## Frozen Rust surface tests

[tests/surfaces](tests/surfaces) is the single parity baseline for the standalone Rust producer. Its [accepted-case index](tests/surfaces/accepted-cases.txt) freezes the 281 accepted compiler cases declaring native dependencies in the manifest audit at `32b1607e8cbb`. The [review](tests/surfaces/review) maps each case to the declarations its caller actually uses, separating those from call checking, lowering, and runtime behavior. Cases and surfaces are not one-to-one. A rejected call is not evidence that the declaration must be omitted.

Each named specimen owns a small `lib.rs`, optional direct dependency crates in `deps/`, and `case.json` recording its provenance and caller-visible contract. For a representable contract, `expected.trn` is independently authored, not copied from the converter. The test constructs both interfaces, checks YAML serialization and Terrane rendering, and compares declarations. An unrepresentable contract records the missing fact; a partial artifact is **not** evidence that the contract is supported. The test also checks that every specimen is registered and that every frozen compiler case is accounted for exactly once in the review.

Where a partial projection has a reviewed shape worth protecting, `projected.trn` describes that observed shape, **not** the desired interface. Selected omissions check the diagnostic and verify that the rejected item was not exposed anyway. Once the producer matches, retain the independent `expected.trn` alone. The [byte-storage specimen](tests/surfaces/calls/read_bytes_storage) now requires `ref bytes`, using the same native vector rule as the compiler.

From the workspace root:

```sh
cargo test --offline -p terrane-interface-ir --test rust_surfaces
```

| `TERRANE_SURFACE_GATE` | What must pass |
| --- | --- |
| `baseline` (default) | Reviewed outcomes remain accurate; supported contracts still match. |
| `model` | Every reviewed obligation has a specimen and an independently representable contract. Producer gaps may remain. |
| `projection` | Every actual declaration matches the expected interface, renders as Terrane, and has no reported native gaps. |

Keep the frozen baseline in the default workspace suite. Its Rustdoc invocations have a measurable standalone cost, but that timing is not the marginal cost of a parallel workspace run. Revisit test placement after the compiler refactor, using measured workspace impact rather than the isolated binary time.

Set `TERRANE_SURFACE_OUTPUT` to a fresh directory to keep `coverage.md` and per-specimen `actual.ir.yaml`, `actual.trn`, `gaps.yaml`, and (when representable) `expected.ir.yaml`. A known rendering error is recorded in `render-error.txt` instead of `.trn`. A declaration can match while unrelated native impls are omitted; these are accounted for separately and still block the projection gate.

Fixtures may supply defining Rust crates under `deps/`. Their documents permit resolving a facade re-export, but by default the caller cannot name those packages directly. `dependencies.json` maps directly visible Rust crate names to their Terrane dependency namespaces; it describes the input graph, not expected output.

Round-tripping body source checks lexical boundaries, not body type checking. In particular, a shift followed by a multiline comment in an indented call argument must remain a shift and cannot publish declarations from the comment. The compiler's later operator-spelling diagnostic for that particular expression is a separate semantic issue; revisit it in compiler expression checking, not in the interface lexer.

## Scope

Extract a compiler crossing rule only against a frozen surface and an existing compiler witness. Put the rule and its classification tests in [`terrane-ir-interop`](../terrane-ir-interop/src/lib.rs); keep the authored interface here and the executing caller in compiler conformance. Recognition does not imply representability: both consumers recognize `Box<Self>`, for example, but the interface producer must not publish that method as consuming plain `Self`. Package graph discovery, concrete obligation proofs, guard placement and emitted calls are separate questions. Even a green projection gate does not retire their compiler tests.

Legacy compiler descriptor fields recognize `Option`, `Vec`, `HashMap`, and `BTreeMap` by leaf name. This is a compatibility exception for that compiler path, not a shared identity rule. New producers must use defining identities. Tightening the old path would be a separate behavior change and needs compiler conformance evidence for same-named user types.

The [compiler extraction ledger](EXTRACTION.md) accounts for the frozen specimens by native rule and compiler responsibility. Use it to find the implementation or the reason a decision stays at a call site. Use the gates above, not the ledger, to determine whether the standalone producer emits a faithful interface.

For example, [callback recognition](../terrane-ir-interop/src/callback.rs) distinguishes invocation through `Fn`, `FnMut` and `FnOnce` from ownership through `Box` or `Arc`; it does not decide whether a captured value may escape. [Struct fields](../terrane-ir-interop/src/fields.rs) retain native tuple positions even when neighboring slots are hidden. [Enum variants](../terrane-ir-interop/src/variants.rs) distinguish constructor layout and native payload conversions from what a caller may move out of a matched value. A specimen can exercise a shared rule while still recording a model gap: count it as evidence of extraction, not as a complete projected declaration.

A useful cross-check is a [synchronous factory returning a borrowed future](tests/surfaces/calls/borrowed_future_argument). Knowing the future's `Output` lets the compiler project an awaited call; it does not turn the factory into an `async` declaration or make its lender disappear. Likewise, the [two traits with a `Response` slot](tests/surfaces/generics/associated_same_name_defining_trait) must keep separate equations for the same implementing type. Check those distinctions at the declaration boundary; keep concrete call selection and loan enforcement in the executing compiler witnesses.

A native proof is not part of the standalone Rustdoc converter. In the compiler, distinguishing “not awaitable” from “not proved” requires a well-formed, publicly nameable owner and evidence about that exact owner's `IntoFuture` obligation. An error from a dependency, an unnameable argument, or a failed probe process is not evidence that a synchronous value should be published. Keep native negative and failure-recovery controls alongside positive factory witnesses.

The [fallible async sequence factory](tests/surfaces/interop/fallible_async_sequence_factory) illustrates why executing evidence matters even for a handwritten contract. The native `next` success contains `Option<String>`, but the [accepted Terrane caller](../../tests/conformance/run/rust-dependency-async-sequences/src/main.trn) reads a step's `value` and `end`; its declared success is `async-iteration-step of string`, not `string|none`.

For fallibility, check both native identity and the position of the result in the signature. In the [nominal lookalike](tests/surfaces/data/nominal_result_lookalike), `Result` is a local name for `Either`: it is an ordinary value, not a thrown error. Conversely, the [external fallible method](tests/surfaces/interop/external_fallible_trait_method) can genuinely fail without exposing a nameable native error class. Use the compiler witness to check what callers can catch; a type's spelling alone proves neither fallibility nor a catchable class.

The [optional discovery audit](README.md#surface-tests) scans the live compiler corpus to identify new evidence. Its whole-crate diagnostics are leads, not a second parity score. To add coverage, isolate the distinguishing Rust declaration in this crate, record the compiler evidence and independently specify the expected contract. Keep package-level reference interfaces independent of both the producer and the frozen specimens.
