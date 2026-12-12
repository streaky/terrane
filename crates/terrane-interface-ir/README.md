# Terrane interface IR experiment

This standalone crate tests whether a Rust public surface and an independently authored Terrane interface can produce the same Terrane declaration. It does not depend on the Terrane compiler, change member lookup, invoke Cargo on a user's package, or generate native call implementations. The library returns an `Interface` for Terrane input and a `Projection { interface, gaps, requirements }` for Rustdoc input. Native candidate requirements and gap reasons are separate from the public declaration vocabulary.

For a real ecosystem comparison, see the [maintained Axum reference](../../compatibility/projection-reference-interfaces/axum/README.md): the handwritten interface and the Terrane rendered from Rustdoc-derived IR live side by side. Neither is a compiler override.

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

Use `from-rustdoc ... --requirements package.requirements.yaml` to retain the `terrane-native-requirements/1` companion. Its factory records describe calls returning owned values; separate `IntoFuture` candidates describe the owner pattern, native conditions and associated output of consuming await. Neither collection authorizes a native call. Read it with `read_native_requirements`, not `read_artifact`.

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

## Optional source bodies

A Terrane-authored function or class method can carry a `body` string. Write ordinary Terrane source relative to the signature; `to-terrane` supplies the enclosing indentation. Omit the field for a declaration without an implementation. Rustdoc projection never invents a body.

Exact IR equality includes the body string. When comparing only the public contract, call `Interface::strip_bodies()` on the comparison inputs. Interface methods remain declarations, without default implementations.

```yaml
body: |-
  answer int = Answer::value;
  print; answer
```

Try the [runnable YAML example](tests/fixtures/source-bodies.ir.yaml): `target/debug/terrane-interface-ir to-terrane crates/terrane-interface-ir/tests/fixtures/source-bodies.ir.yaml > /tmp/source-bodies.trn`, then `terrane run /tmp/source-bodies.trn`. Conversion only transports text; it does not parse body expressions, validate types, or execute source. Review it before running it, as with any source file.

## Surface tests

Start with the [individual Rust surface tests and readiness gates](CORPUS.md#frozen-rust-surface-tests). Their native inputs belong to this crate and do not require the Terrane compiler. Use the original compiler cases as provenance, not as mutable test inputs.

The [frozen specimens](tests/surfaces) are the parity baseline. The compiler conformance suite separately owns evidence that a Terrane caller can use those declarations. Neither replaces handwritten package-level design references.

Run the standalone tests from the repository root:

```sh
cargo test --offline -p terrane-interface-ir --test rust_surfaces --test conversion
```

To discover changes outside the frozen baseline, run the optional compiler-case audit separately:

```sh
cargo build --offline -p terrane-interface-ir
python3 crates/terrane-interface-ir/tools/audit_compiler_surfaces.py
```

The Python audit uses PyYAML and the pinned Rustdoc nightly. Its outputs under `target/terrane-interface-ir/compiler-corpus/` are `cases.yaml` (provenance and unresolved inputs), `configurations.yaml` (actual Rustdoc → IR outcomes and explicit skips), `gap-reasons.yaml` (exact converter messages grouped with affected native paths and referencing cases), and `summary.yaml`. Repeated case references do not multiply a configuration's gap count. A grouped message is a diagnostic lead, not proof of a single fix. The runner exercises standalone direct fixture libraries on the host; it explicitly marks configurations needing a Cargo graph, a build script, or a different target. It does not download dependencies, run compiler programs, or classify an omitted export as supported merely because no gap was emitted.

## Boundaries

- Rust input is **an already resolved crate’s Rustdoc JSON** in the workspace-supported format, not an arbitrary Cargo source tree. `from-rustdoc FILE NAMESPACE` places that surface in the specified Terrane namespace. When something cannot be represented, the CLI reports native paths and reasons on stderr. By default it fails without publishing a partial artifact. `--allow-gaps` explicitly opts into writing the representable subset. A single document cannot supply definitions for every external re-export.
- To resolve an external owner, pass `--dependency CRATE_ID DOCUMENT.json NAMESPACE` for each defining document. `CRATE_ID` identifies the dependency in the root Rustdoc's `external_crates` table. Give its caller-visible absolute Terrane namespace (for example `/deps/protocol`), or `-` if only the facade can expose it. Supplying a document alone does not make its native errors nameable to the Terrane caller. The library entry point is `project_rustdoc_with_dependencies`; `project_rustdoc` remains the single-document operation.
- The shared `BoxFuture` rule recognizes a resolved type alias at the defining Rust crate path `futures_core::future::BoxFuture`. This is not a Cargo package identity check: an unrelated package publishing the same crate name, path and item kind also matches. Dependency-document IDs and artifact paths link documents in one build, but do not establish a registry, package source or version. Keep this limitation until the classifier receives resolved package identities; do not infer provenance from a filename or import spelling.
- Terrane input and output describe namespaces, imports, functions, classes, interfaces and enums, including associated slot references such as `R.Value`. Optional bodies are source strings, not a second executable-language AST. Not every Terrane or Rust declaration is supported. Unsupported semantics should be reported rather than weakened (for example, losing which receiver a result borrows, or discarding an implementation predicate).
- Enum declarations retain case order, whether matching requires a fallback, and any payload shape and public methods. Unit cases are literals without exposed Rust discriminants. Interface text spells native positional payloads as `Case(Type, ...)` and named payloads as `Case; field Type, ...`; `as Carrier` identifies a generated payload record. When a single positional payload accepts or yields a different public type from its match field, `from Type` and `into Type` distinguish those types. These spellings describe contracts, not native conversion code.
- A declaration by itself does not authorize a native call. The `native` module pairs a producer-supplied operation plan with its declaration identity, semantic signature and resolved build. Missing or mismatched bindings fail validation. Caller-specific obligations, such as whether an argument can be borrowed here, still belong to checking. Binding plans are not embedded in the public interface YAML.
- A callable type describes its invocation mode (`function`, `mutable function` or `consuming function`), parameter and result types, and optional `async` and `throws`. Native capture requirements such as `Send` and `'static` are not Terrane type spellings; preserve them in the binding instead of changing the public signature.
