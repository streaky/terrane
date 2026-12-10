# Terrane interface IR experiment

This standalone crate tests whether a Rust public surface and an independently authored Terrane interface can produce the same Terrane declaration. It does not depend on the Terrane compiler, change member lookup, invoke Cargo on a user's package, or generate native call implementations. The library returns an `Interface` for Terrane input and a `Projection { interface, gaps }` for Rustdoc input. Native paths and reasons for rejected candidates belong to the gap report, not the interface type vocabulary.

## Try both producers

From the workspace root, with the repository’s pinned Rustdoc nightly installed:

```sh
work=$(mktemp -d)
fixture=crates/terrane-interface-ir/tests/fixtures
rustdoc +nightly-2026-10-02 --edition=2024 --crate-type lib --crate-name ledger \
  -Z unstable-options --output-format json -o "$work" "$fixture/ledger.rs"
cargo build -p terrane-interface-ir
ir=target/debug/terrane-interface-ir
"$ir" from-rustdoc "$work/ledger.json" ledger > "$work/native.ir.json"
"$ir" from-terrane "$fixture/ledger.trn" > "$work/authored.ir.json"
diff -u "$work/authored.ir.json" "$work/native.ir.json"
"$ir" to-terrane "$work/native.ir.json" > "$work/ledger.trn"
"$ir" from-terrane "$work/ledger.trn" > "$work/reread.ir.json"
diff -u "$work/native.ir.json" "$work/reread.ir.json"
```

The first diff asks whether the projection is right; the second asks whether the interface can be rendered without losing meaning. The fixture exercises a consuming async method with a typed error and optional unsigned result, a shared method, an associated result selected by a generic bound, and docs. The JSON envelope (`terrane-interface/1`) contains only Terrane declarations. Namespaces and members are keyed by name, parameter lists preserve order, and documentation is carried on declarations and methods. This is an experimental schema, not a stable compiler interchange promise. Equality in this experiment is structural (including docs, binder names, and import bindings), not a proof of type equivalence or native behavior.

## Boundaries

- Rust input is **an already resolved crate’s Rustdoc JSON** in the workspace-supported format, not an arbitrary Cargo source tree. `from-rustdoc FILE NAMESPACE` places that surface in the specified Terrane namespace. When something cannot be represented, the CLI reports native paths and reasons on stderr. By default it fails without publishing a partial artifact. `--allow-gaps` explicitly opts into writing the representable subset. A single document cannot supply definitions for every external re-export.
- Terrane input and output are **interface text**: namespaces, imports, documented bodyless signatures, classes and interfaces, including associated slot references such as `R.Value`. This is not a second parser for executable Terrane programs. Not every Terrane or Rust declaration is supported. Unsupported semantics should be reported rather than weakened (for example, losing which receiver a result borrows, or discarding an implementation predicate).
- Nothing in this crate establishes that a projected declaration has a valid native calling convention or implementation for a particular call. Rust implementation links, package-specific resolvers, and replacing the compiler’s projection path are separate decisions. The experiment’s test is in `tests/conversion.rs`; run `cargo test -p terrane-interface-ir`.
