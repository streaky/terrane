# Migrating Terrane projects

Use this guide to update a package or application that has skipped compiler changes. Each entry describes **one change to make or check in a project**. Record it with the compiler change, while the old behaviour, replacement and tests are still available. Projects can then migrate independently.

**Starting point:** `d2c2c145d` (2026-12-14). [Project migrations](#project-migrations) covers changes after that compiler revision. For older projects, also consult the [manual changelog](../manual/reference/records/manual/changelog.yaml), including [Unreleased](../manual/reference/records/manual/changelog/unreleased.yaml), and the [earlier worked examples](#earlier-worked-examples). The examples are not a complete history. The manual defines current behaviour; this guide explains how to get there.

## Upgrading a project

1. **Identify both compilers.** Record the last compiler revision the project passed with and the target revision. `terrane --version` identifies the active build and toolchains. Development versions can share a version number; use the commit or release identity where available. If the starting point is unknown, review every potentially applicable entry, including silent changes.
2. **Find the applicable changes.** In the target compiler checkout, `git diff d2c2c145d HEAD -- docs/language-migrations.md` shows the guide since the starting point. Substitute the project's last verified compiler revision when known. Check added **and amended** entries, including prerequisites and superseding changes. Use dates for orientation, not to infer which branches contain a change.
3. **Work from producers to consumers.** Start with shared packages, source generators and build tools, then their callers, applications, examples and tests. Inspect each checkout separately. Search authored `.trn` files, manifests, templates and maintained native adapters where relevant. Change the generator, not its output. Do not edit `.trn/`, `target/` or generated Rust to make a project pass.
4. **Apply the smallest relevant edit.** Follow the entry's before/after examples and exceptions. If an API changes, check imports, aliases, named arguments, callbacks and consumers of its result. Review dependency and lock changes deliberately; do not upgrade unrelated dependencies to mask a language change.
5. **Verify the behaviour.** From the package root run `terrane check .`, `terrane test` where tests exist, and `terrane build .` for buildable targets. Exercise the affected path in a real consumer, especially for a library, generator or Rust boundary. A clean check cannot establish runtime behaviour. For editor-visible changes, compare completion, signature help and diagnostics with the same compiler and dependency configuration.
6. **Record the result per project.** In the migration review or project issue, note the checkout and revision, target compiler, entry IDs applied or ruled out, checks and results, and any blocked cases. Advance that project's last verified revision only after its applicable changes pass. Updating a library does not establish that its applications migrated successfully.

## Recording a change

Add an entry to [Project migrations](#project-migrations) **in the same change as the implementation**. Use an oldest-first heading such as `YYYY-MM-DD — Short action` and a stable, searchable ID based on the action. Keep the ID when clarifying an entry. For a later change that alters the migration again, add a new entry and cross-link both so a project skipping several revisions can go straight to the right result.

Include syntax, typing and inference changes, ownership and error rules, projected signatures and imports, and changes to runtime results, configuration or generated interfaces that affect existing consumers. A bug fix can require migration even if the old behaviour was never promised. Include an optional simplification when projects can remove a workaround. Keep unimplemented proposals, internal refactors with no downstream action and routine release notes out of this guide.

| Field | What a maintainer needs to know |
| --- | --- |
| **ID and impact** | A stable name, date and implementation reference, such as a conformance case or pull request. Mark **required edit**, **behaviour review** or **optional cleanup**. A change can need more than one. |
| **Find** | Affected constructs and configurations, diagnostic codes or symptoms, and a search pattern or concrete example. Say explicitly if the old code still compiles. Include indirect uses such as re-exports and generated callers. |
| **Change** | Explain the old and new behaviour. Show a minimal before/after edit, including any imports or declarations it depends on. Identify alternatives when the right edit depends on intent. |
| **Keep** | Lookalikes that must not be rewritten, remaining restrictions, and any change in identity, mutation, error handling or lifetime that makes a bulk replacement unsafe. |
| **Verify** | Expected output or observable effect, any rejection that must remain, and links to the current contract and focused executable evidence. State any prerequisite tool, package or data migration. |

Keep the record about the change, not a list of private projects. Update the manual, relevant changelog entry and in-scope consumers alongside the implementation. If a correction changes what already-migrated projects must do, make that action explicit rather than silently rewriting the old instructions.

## Earlier worked examples

These two changes predate the starting point. They illustrate why a migration pass needs both compiler diagnostics and a review of code that still compiles.

### 2026-10-26 — Let the declaration select borrowing

**`declaration-directed-borrowing` · Required edit.** [Original change](../manual/reference/records/manual/changelog/unreleased.yaml#L153) · [Reference rules](../manual/reference/records/language/types/references.yaml#L104)

**Find.** `T0146` on a call argument or return expression. Search for `ref` in authored sources, including named and parenthesised arguments. Check both Terrane and projected calls. Treat matches as candidates, not a replacement list.

**Change.** When `inspect` declares `value ref int`, pass the value directly. A function returning `ref int` likewise returns the lender expression directly.

```diff
 function borrow ref int; value ref int
-    return ref value
+    return value

 function inspect none; value ref int

 function main;
     value = 1
-    inspect; ref value
+    inspect; value
```

**Keep.** The `ref int` declarations above still matter. So does `selected = ref values[1]` when deliberately binding a local alias. Removing `ref` at a call does not extend the owner's lifetime or turn a temporary into a valid lender for a source `ref` parameter.

**Verify.** The new forms should check without `T0146`. Compare the [rejected argument](../tests/conformance/reject/explicit-ref-call-argument/case.trn), [grouped named argument](../tests/conformance/reject/explicit-ref-call-argument-grouped/case.trn) and [rejected return](../tests/conformance/reject/explicit-ref-return/case.trn) with the [accepted reference flow](../tests/conformance/run/references-derived-provenance/case.trn#L10). For a mutating call, also assert which caller-owned value changed.

### 2026-11-18 — Review escapes in single-quoted strings

**`single-quoted-escapes` · Behaviour review.** [Original change](../manual/reference/records/manual/changelog/unreleased.yaml#L623) · [Literal rules](../manual/reference/records/language/lexical-structure/literals.yaml#L49)

**Find.** The old source still compiles **without a migration warning**. Look for backslashes in single-quoted strings, especially delimiters, protocol messages, test expectations and templates. Only `\'` and `\\` are decoded in single quotes now.

**Change.** If the intended output was a line break, switch to double quotes. Double literal braces to keep them from introducing interpolation.

```diff
-separator = '\n'
+separator = "\n"
-template = 'literal {name}\n'
+template = "literal {{name}}\n"
```

**Keep.** If a backslash followed by `n` is the desired text, keep `'\n'`. Do not blindly convert regex patterns, paths or templates to interpolated strings.

**Verify.** Check the actual bytes, not just rendered output. A newline is `0A`; a literal backslash and `n` are `5C 6E` in UTF-8. The corrected template should end in the literal characters `{name}` followed by a newline. See the [quoted-string assertions](../tests/fixtures/conformance-suites/value-protocols/tests/integration/quoted-interpolation/case.trn#L90).

## Project migrations

Entries begin after `d2c2c145d`. No source change is required merely because a design has been proposed.

### 2026-12-14 — Read resource fields and traverse lists directly

**`observe-resource-items` · optional cleanup.** Look for `(ref items[index]).field` and `for item in ref items` in code using a list of move-only objects. The old forms still work. A read of a copyable field now observes the element without taking it. The same applies to indexed fields in ordered and unordered maps.

```diff
-first-name = (ref items[0]).name
-for item in ref items
+first-name = items[0].name
+for item in items
     print; item.name
```

You can also pass the item directly to a synchronous `ref` parameter that only observes it. For example, `name-of; item` may return the item's name as a `string`. Returning a reference or storing one through another argument is not observation.

**Keep** explicit references when the reference itself is the result, for explicit method receivers, or when the body needs more than observation. Do not change a loop over a copyable list mechanically: ordinary iteration there takes a value snapshot. Resource maps still use `.keys;` and lookup. A loop cannot transfer a resource item, store an implicit reference to it, or invalidate the collection. Use removal to take ownership.

**Verify** that selectors run once, missing keys and bounds errors still propagate, and the owner can be used after the loop. Check destruction order, not just the values printed. See [collection lookup](../manual/reference/records/standard-library/collections.yaml), [resource observations](../tests/fixtures/conformance-suites/object-protocols/tests/integration/resource-owning-collections/case.trn), [owned lookup rejection](../tests/conformance/reject/resource-owning-index-snapshot/) and [mutation rejection](../tests/conformance/reject/resource-owning-ordinary-loop-mutation/).

### 2026-12-14 — Match an integer callback to its native input

**`match-callback-integer` · optional cleanup.** Look for named callbacks accepting `int` solely to convert it back to the exact fixed-width type supplied by Rust. For a by-value `i64` input, the callback can accept `int64` directly:

```diff
-function update; state mutable ref MutableState, message int
+function update; state mutable ref MutableState, message int64
     if message == 1
         state.mark;
```

**Keep** `int` when the callback needs adaptive arithmetic or also serves callers with other input types. This is not a general integer coercion: another width or signedness does not match. Do not remove conversions that implement a range check or error policy. No package change is needed.

**Check error handling** if a callback or trait method returns an adaptive integer to a narrower Rust signature. Under unwinding, catch `dependency-panic` at the enclosing call rather than relying on stderr or a panic hook. The message includes the failed conversion; writes completed before returning are still visible. See [callback overflow](../tests/conformance/run/rust-dependency-callbacks/src/main.trn).

**Verify** the Rust host invokes the callback and observes the same state. Check the selected Rust signature, not just the projected name. See [Rust callbacks](../manual/reference/records/packages/rust-dependencies.yaml), the [application host](../tests/conformance/run/projected-invocation-scoped-callback/src/main.trn) and the [mismatched-width rejection](../tests/conformance/reject/projected-callback-native-integer-width/).

### 2026-12-14 — Restore a moved value inside a synchronous `try`

**`restore-in-try` · optional cleanup.** Look for helper functions or extra copies introduced because an explicit move inside `try` was rejected even though the binding was restored before use. If `eat` consumes a `list of int` and the old value is no longer needed, this form is now accepted:

```diff
 try
-    print; (eat; value)
+    print; (eat; move value)
     value = list; 2
 catch
     print; 9
 return value[0]
```

**Keep** ordinary value passing when a handler, `finally`, next iteration or later statement might need the old value. A fallible call or replacement expression can leave a binding unrestored. Do not apply this change to async cleanup or insert `move` as a general optimisation.

**Verify** both success and failure paths, including early exits and nested cleanup. A read before restoration still reports `T0058`. See [error handling](../manual/reference/records/language/errors/handling.yaml), [restored paths](../tests/conformance/run/completion-parameter-body-only-restore/case.trn) and [interrupted restoration](../tests/conformance/reject/completion-explicit-move-fallible-restore/).
