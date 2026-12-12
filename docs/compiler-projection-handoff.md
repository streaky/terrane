# Compiler projection handoff — design note

The current contract is in the manual's [interface IR and native binding
record](../manual/reference/records/internals/interface-ir.yaml) and [projection resolution
record](../manual/reference/records/internals/projection-resolution.yaml). This note tracks the
evidence for retiring legacy discovery, not a second statement of compiler guarantees.

## Evidence and remaining gate

The checked-integer crossing is `HeaderMap.reserve`. The [executable
caller](../tests/conformance/run/shared-native-call-arguments/src/main.trn) passes the length of
the map it is reserving; the [counter
witness](../tests/conformance/run/shared-native-call-arguments-counter/src/main.trn) observes
whether failed narrowing enters native code at all. These witnesses exercise the ordinary
executable path. Separately, [interface IR tests](../crates/terrane-interface-ir/src/native/tests.rs)
assert the declaration and binding independently, and [semantic
tests](../crates/terrane-compiler/src/semantics/tests.rs) reject a missing binding, an absent
free-function slot, and a different build with the same public signature. A checker test replaces
the legacy operand spelling to verify that the published conversion wins. The closed-owner index
test selects bindings with the legacy inventory cleared and rejects a swap between two closed
owners with identical public signatures. It does not execute a caller.

Together these checks establish more than a generated-Rust snapshot, but they do not run a
single executable caller with legacy discovery unavailable for that crossing. Retain that
stronger proof as a retirement criterion: execute the crossing with legacy discovery disabled,
preserve source evaluation order, evaluate each operand once, and finish narrowing before the
mutable guard. Keep independent expectations for the declaration and binding and retain the
absent-slot, swapped-owner, missing-binding and wrong-build controls above.

## Criteria for retiring the old path

- Count producer invocations and native proof queries separately. The [reuse
  regression](../crates/terrane-compiler/src/rust_interop/projection/work.rs) distinguishes a
  literal-only edit, which should repeat neither producer work nor an established proof, from a
  new generic type argument, which may require a new proof in the unchanged resolved graph
  without republishing its declarations or bindings.
- Move free-function chain roles to a checked call-site fact before removing the remaining
  parallel lookup. The [native result emitter](../crates/terrane-compiler/src/lowering/emitter/native_bridge/result.rs)
  currently resolves the callee by name and reads its role from the in-memory projection
  inventory. It does not reopen Rustdoc.
- Extend the binding vocabulary from [frozen surface witnesses](../crates/terrane-interface-ir/CORPUS.md)
  and the [ownership ledger](../crates/terrane-interface-ir/EXTRACTION.md), not from package-specific
  lowering branches. Existing supported calls must work through validated handoffs with executable
  conformance retained before removing the old path. Closing unrelated projection gaps is not
  a prerequisite.
