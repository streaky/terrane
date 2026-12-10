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
"$ir" from-rustdoc "$work/ledger.json" ledger > "$work/native.ir.yaml"
"$ir" from-terrane "$fixture/ledger.trn" > "$work/authored.ir.yaml"
diff -u "$work/authored.ir.yaml" "$work/native.ir.yaml"
"$ir" to-terrane "$work/native.ir.yaml" > "$work/ledger.trn"
"$ir" from-terrane "$work/ledger.trn" > "$work/reread.ir.yaml"
diff -u "$work/native.ir.yaml" "$work/reread.ir.yaml"
```

The first diff asks whether the projection is right; the second asks whether the interface can be rendered without losing meaning. The fixture exercises a consuming async method with a typed error and optional unsigned result, a shared method, an associated result selected by a generic bound, and docs. Equality here is structural (including docs, binder names, and import bindings), not proof of type equivalence or native behavior.

## The artifact readers see

`terrane-interface/2` is a strict YAML profile, replacing the experiment's JSON envelope. Rustdoc input remains JSON. The separate gap report is a YAML sequence of `path` and `reason` records; redirect stderr to `package.gaps.yaml` to keep it beside `package.ir.yaml`. A complete projection emits no gap report. Namespaces and members are keyed by name; parameters and type arguments retain their order. This is an experimental schema, not a stable compiler interchange promise. Regenerate old artifacts from the Terrane or Rustdoc source.

```yaml
format: terrane-interface/2
namespaces:
  ledger:
    declarations:
      ready:
        kind: function
        receiver: free
        params:
          - {name: entry, type: {ref: Entry}}
        returns: bool
        docs: |-
          Check whether this entry can be used immediately.
          Does not wait for it to become ready.
```

The reader treats scalars as text first. Only an `async` field interprets `true` or `false` as a boolean. Omit `docs` for absent documentation; `docs: ""` is present but empty and `docs: "null"` is literally the word *null*. There is no wire null. The writer quotes ambiguous text and keys and preserves documentation’s trailing newlines. The reader rejects duplicate keys, unknown contract fields, explicit tags, anchors, aliases, merge keys, and multiple documents. Consumers should compare decoded interfaces, not alternate YAML layouts.

## Boundaries

- Rust input is **an already resolved crate’s Rustdoc JSON** in the workspace-supported format, not an arbitrary Cargo source tree. `from-rustdoc FILE NAMESPACE` places that surface in the specified Terrane namespace. When something cannot be represented, the CLI reports native paths and reasons on stderr. By default it fails without publishing a partial artifact. `--allow-gaps` explicitly opts into writing the representable subset. A single document cannot supply definitions for every external re-export.
- Terrane input and output are **interface text**: namespaces, imports, documented bodyless signatures, classes and interfaces, including associated slot references such as `R.Value`. This is not a second parser for executable Terrane programs. Not every Terrane or Rust declaration is supported. Unsupported semantics should be reported rather than weakened (for example, losing which receiver a result borrows, or discarding an implementation predicate).
- Nothing in this crate establishes that a projected declaration has a valid native calling convention or implementation for a particular call. Rust implementation links, package-specific resolvers, and replacing the compiler’s projection path are separate decisions. The experiment’s test is in `tests/conversion.rs`; run `cargo test -p terrane-interface-ir`.
