# Compiler projection handoff — design note

The current contract is in the manual's [interface IR and native binding
record](../manual/reference/records/internals/interface-ir.yaml) and [projection resolution
record](../manual/reference/records/internals/projection-resolution.yaml). This note tracks the
evidence for retiring legacy discovery, not a second statement of compiler guarantees.

## Evidence for scalar methods

The checked-integer crossing is `HeaderMap.reserve`. The [executable
caller](../tests/conformance/run/shared-native-call-arguments/src/main.trn) passes the length of
the map it is reserving; the [counter
witness](../tests/conformance/run/shared-native-call-arguments-counter/src/main.trn) observes
whether failed narrowing enters native code at all. These witnesses exercise the ordinary
executable path. Separately, [interface IR tests](../crates/terrane-interface-ir/src/native/tests.rs)
assert the declaration and binding independently, and [semantic
tests](../crates/terrane-compiler/src/semantics/tests.rs) reject a missing binding, an absent
free-function slot, and a different build with the same public signature. The checker replays
the published declaration and conversion without the original method. The closed-owner test
also rejects a swap between two owners with identical public signatures.

The stronger check is a cold caller against a previously published interface. In an isolated
copy of the counter package, remove **all** `ReserveCounter` instance methods from the
discovery inventory after publication. Preserve the declaration index, native bindings and
build identity. Recompute the artifact content hash, install it without caller caches or
prior projection history, then build and run. Require an exact projection cache hit and
unchanged artifact bytes so rediscovery cannot turn a failed experiment into a pass.

With those records absent, the counter still produces the [expected
trace](../tests/conformance/run/shared-native-call-arguments-counter/stdout.txt). A negative
reserve leaves the count at zero; reserving zero increments it once. The first failed `record`
operand skips the next argument. On success, `low` runs before `high`, each once, while Rust
receives `high` first and records `304`. Both conversions precede the mutable guard. This
establishes the crossing, not independence from discovery for arbitrary dependency graphs.

## Criteria for retiring the old path

- Count producer invocations and native proof queries separately. The [reuse
  regression](../crates/terrane-compiler/src/rust_interop/projection/work.rs) distinguishes a
  literal-only edit, which should repeat neither producer work nor an established proof, from a
  new generic type argument, which may require a new proof in the unchanged resolved graph
  without republishing its declarations or bindings.
- Keep free-function chain roles on the selected checked operation. The [native result
  emitter](../crates/terrane-compiler/src/lowering/emitter/native_bridge/result.rs) uses that
  role for the scoped expression. Scalar methods use the verified argument and result
  conversions. Other calls share a `NativeInvocation`, not a `ProjectedFunction`. Receiver
  requirements, destination templates and conditional completion proofs stay in selection.
  Keep the written operand order separate from the native slot order in both paths.
- Extend the binding vocabulary from [frozen surface witnesses](../crates/terrane-interface-ir/CORPUS.md)
  and the [ownership ledger](../crates/terrane-interface-ir/EXTRACTION.md), not from package-specific
  lowering branches. Existing supported calls must work through validated handoffs with executable
  conformance retained before removing the old path. Closing unrelated projection gaps is not
  a prerequisite.
