# Compiler projection handoff

Design for the compiler refactor, not a description of a completed migration. The compiler consumes projection decisions. It can instantiate an obligation for a new caller, but it must not rediscover a fact the producer already established.

## Contracts and ownership

| Stage | Receives | Guarantees | Reuse boundary |
|---|---|---|---|
| Package resolution | Manifest, lock, target, features and effective build inputs | Exact dependency identities and caller-visible bindings, not merely a list of acquired documents | Resolved build graph |
| Interface production | Terrane declarations or resolved native documents and their export graph | Validated Terrane declarations, each with an identity; omissions are explicit | Interface semantics independently of documentation and body text |
| Native binding production | Same resolved native build and declarations | Native targets, receiver conventions, ordered conversion rules, and any obligations still parameterized by the caller | Binding semantics and the native build they depend on |
| Program checking | Caller body, visible interfaces and applicable binding obligations | A checked operation with argument types, ownership and effects resolved for that call, or a diagnostic at the caller | Body and semantic inputs actually consulted |
| Native lowering | Checked operation and matching binding | Apply its operations to the actual expressions; never reopen Rustdoc to reconstruct the contract | Checked operation and binding inputs |

Keep the two producer outputs separate. Pair a callable's binding with its declaration identity, semantic interface fingerprint and resolved native build identity. An identical Terrane signature from another build is not sufficient evidence for using that build's binding. A documentation edit alone must not break the pairing. A missing, unsupported or mismatched binding must not trigger a legacy lookup. Signatures and documentation require only the interface; editor diagnostics should use the same checker and obligations as a build.

## Two walks through the boundary

For an ordinary Terrane function taking `int`, the Terrane producer publishes the declaration; its body is checked against that declaration. A caller's integer expression is checked against the parameter, and lowering emits the checked call. Editing the caller's arithmetic does not change the callee's declaration or require native binding production.

For `HeaderMap.reserve`, the public parameter is a Terrane `int`. The binding identifies the native method, the checked conversion to `usize`, and the mutable receiver convention. Consider [the existing caller](../tests/conformance/run/shared-native-call-arguments/src/main.trn) that passes the length of the very map it is reserving. Preserve source evaluation order and evaluate each expression once. Reading the argument and narrowing it must finish before acquiring the mutable receiver guard; conversion failure must not invoke the method. The [current Rust witness](../tests/conformance/run/shared-native-call-arguments/lower.rs) already exercises this ordering. The migration changes who supplies the contract, not the observed result.

## First migration gate

Start with this checked-integer crossing. Require independent declaration and binding expectations, then run the executable caller through the new path with legacy discovery unavailable for that crossing. Include a negative conversion, a missing binding, and a binding from a different build with the same public signature. A passing generated-Rust snapshot by itself does not establish which producer was used.

Measure producer invocations and native proof queries separately from elapsed time. Editing only an argument literal must not reacquire Rustdoc, reproject the interface, regenerate the binding or repeat an established proof. In a separate generic call, introducing a previously unseen type argument may require a new proof in the resolved graph, **not** rebuilding the package interface. This distinction permits on-demand compilation rather than forcing up-front proof of every possible call.

Extend the binding vocabulary from [frozen surface witnesses](../crates/terrane-interface-ir/CORPUS.md) and the [ownership ledger](../crates/terrane-interface-ir/EXTRACTION.md), not from package-specific branches in lowering. Completion means existing supported calls work through validated handoffs, with the old path removable and executable conformance retained. Closing unrelated projection gaps is not a prerequisite.

## Implementation boundaries

- The [native contracts](../crates/terrane-interface-ir/src/native.rs) pair a declaration with an exact build and a plan. The compiler's [producer](../crates/terrane-compiler/src/rust_interop/projection/checked_calls.rs) publishes the lookup slots, including separate slots for closed owners with the same Terrane name. Source signatures that need implicit native types retain their typed compiler representation; a missing portable spelling is not permission to invent one.
- [Native declaration intake](../crates/terrane-compiler/src/semantics/native_declarations.rs) binds those facts to the current source and diagnostic locations. Rendered dependency files remain useful for inspection, but they are not parsed to check native declarations. Completion and signature help read the declaration inventory retained by analysis.
- [The reuse regression](../crates/terrane-compiler/src/rust_interop/projection/work.rs) exercises actual package builds, counts cold and warm producer calls, and compares the persisted artifact bytes. [The counter witness](../tests/conformance/run/shared-native-call-arguments-counter/src/main.trn) complements the real `HeaderMap` example: it observes whether a failed conversion entered native code at all.
- This is a compiler-consumption boundary, not a replacement Rustdoc importer. Rust package discovery and native proofs still exist, as does Rust expression emission. The standalone YAML model does not yet describe every operation the compiler supports, and ordinary authored declarations outside the source handoff's supported signatures still use the ordinary frontend.
