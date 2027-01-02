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

**Keep.** The `ref int` declarations above still matter. So does `selected = ref values[1]` when deliberately binding a local alias. Removing `ref` at a call does not extend the owner's lifetime. For reads of temporary values, see [bounded reads](#2026-12-15--remove-bindings-used-only-for-bounded-reads).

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

In generic code, check the **field you need**, not the whole item. `return items[0].number + 1` works when `number` is an `int`, even if another field holds an unconstrained `T`. The same applies inside a selector, a constructor or a nested field path. Replace tests expecting `T0135` for those reads with checks of the result. [Returning the `T` field by value](../tests/conformance/reject/field-indexed-nonclone-snapshot/) still requires a copy the generic contract does not promise. See [indexed reads in a generic class](../tests/conformance/run/generic-field-conditional-clone/src/main.trn).

For a shared collection whose elements cannot be copied, evaluate an effectful selector first: `key = select-key;` followed by `items[key].name`. Evaluating a call inside the brackets would require keeping the old collection available while that call runs.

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

**Keep** ordinary value passing when a handler, `finally`, next iteration or later statement might need the old value. A fallible call or replacement expression can leave a binding unrestored. This includes a contained Rust panic even when the declaration has no `throws` clause. A successful path may [consume and replace a native owner on every iteration](../tests/conformance/run/native-try-outer-holder-loop/); [catching the panic and using an unrestored value](../tests/conformance/reject/native-try-outer-view-catch/) is still an error. Do not apply this change to async cleanup or insert `move` as a general optimisation.

**Verify** both success and failure paths, including early exits and nested cleanup. A read before restoration still reports `T0058`. See [error handling](../manual/reference/records/language/errors/handling.yaml), [restored paths](../tests/conformance/run/completion-parameter-body-only-restore/case.trn) and [interrupted restoration](../tests/conformance/reject/completion-explicit-move-fallible-restore/).

### 2026-12-14 — Omit the native callback result marker

**`infer-invocation-result` · required edit.** Search source and generated callers for `host-invocation-scoped-native`. It is no longer a built-in type. Remove it from named synchronous callbacks and forwarding helpers, including public helpers. Let appends establish the element type of an initially empty scoped child list.

```diff
-function view host-invocation-scoped-native; state ref string
-    children list of host-invocation-scoped-native = list;
+function view; state ref string
+    children = list;
     children.append; (borrowed_label; state)
     return borrowed_row; children
```

**Keep** the dependency imports, lender's `ref`, and explicit `return`. A call statement alone does not return its result. Keep ordinary owned result annotations. Do not replace the marker with `_` or use it as a parameter. Each helper must resolve to one native result family. This does not allow a returned value to borrow a local, escape its invocation or cross suspension. A retained callback still cannot capture a loan.

**Verify** both the callback and its callers after regenerating dependency interfaces. Exercise every return path and a second invocation with different input. See [callbacks](../manual/reference/records/packages/rust-dependencies.yaml), [helpers and child lists](../tests/conformance/run/projected-invocation-scoped-callback/), [local lender](../tests/conformance/reject/projected-invocation-scoped-local-borrow/) and [mixed children](../tests/conformance/reject/projected-invocation-scoped-mixed-list/).

### 2026-12-14 — Pass native sequences according to the parameter

**`native-sequence-access` · behaviour review and optional cleanup.** Look for wrappers around Rust vector and slice arguments, including bound methods, named arguments supplied out of order and tasks saved for later. Existing read calls usually need no edit. For an imported `replace_first` taking `items: &mut Vec<String>` and `text: String`, use `replace_first; text = 'new', items = values`. Do not add `ref` at the call.

**Change** a copy–update–replace workaround to a direct call only when the caller should observe the mutation, even on failure. A compatible read can borrow the list; an owned vector takes independent contents. A mutable vector or slice needs exclusive writable storage. A separate value assignment such as `saved = values` preserves the old value through copy-on-write. Mutable byte buffers use `bytes`. No write through a converted element buffer is implied.

**Keep** a separate working value if changes should commit only on success. Use `await replace_after_yield; values, 'new'` rather than saving a task that writes the list. A retained read owns its input; await it immediately instead if a move-only list is needed again.

**Recheck `select` even if you already removed a temporary.** The outer `await` in a case header retains the operation. A [writable sequence](../tests/conformance/reject/native-select-sequence-write/) there reports `T0106`; a [move-only input](../tests/conformance/reject/native-select-sequence-reuse/) is no longer available to a winning case. If the write should happen only on a win, await it in the case body instead. A separate `await` used to compute an argument is still immediate.

**Verify** the caller's value, any independent copy and the error path. Recheck named calls: a read-only destination (`T0148`), overlapping read and write (`T0149`), deferred write (`T0106`) and reuse after transfer (`T0058`) must fail. See [crossing types](../manual/reference/records/packages/rust-dependencies.yaml), [storage and mutation](../tests/conformance/run/native-read-storage/) and [overlap](../tests/conformance/reject/native-read-storage-overlap/).

### 2026-12-14 — Handle native future setup failures

**`catch-native-future-setup` · behaviour review.** Under an unwinding profile, check handlers around native awaits, including wrappers and re-exports. A panic constructing or converting the future now reaches `catch dependency-panic` in the same way as a panic during polling. Put recovery around the actual await, not just task creation. Do not change catches for projected `Result` errors. This does not recover from process abort or promise recovery from destructor panics.

**Verify** that recovery runs once and reports the original package and member. See [projected async calls](../manual/reference/records/packages/rust-dependencies.yaml) and [construction, conversion and second-poll failures](../tests/conformance/run/projected-into-future-output/).

### 2026-12-14 — Distinguish signature hints from checked calls

**`check-signature-help` · behaviour review for tooling clients.** Look for code that treats a non-null signature as proof that an edited call resolves. The compiler can now return a declaration for an incomplete call, including an imported alias. No Terrane source edit is required. Clients that only display hints can keep doing so.

**Change** consumers of the [compiler's `signature-help` query](tooling-schema.md#signature-help) to use `checked` when they need a selected contract. For example, show the label for `fetch; mistyped = unresolved,` even when `checked` is false, but leave the argument unhighlighted if `active_parameter` is `null`. Do not default to parameter zero. Keep using diagnostics for program validity; even a selected signature does not prove the whole program checks.

The language server keeps the signature label but omits the parameter list when no argument can be highlighted. This does not change the compiler query's `parameters` array. Recheck static as well as instance calls after a dependency interface changes; old hints must not survive a change of the published projection.

**Verify** a valid call, an incomplete call after opening the valid package, and two imports with the same alias. Ambiguity must give no signature. A cold or changed dependency configuration need not recover the earlier declaration. See [compiler query controls](../crates/terrane-compiler/src/tooling.rs#L5457) and [editor integration](../manual/reference/records/tooling/editor-support.yaml).

### 2026-12-15 — Remove bindings used only for bounded reads

**`bounded-reads` · Optional cleanup.** Existing code still works. Look for one-use locals introduced to satisfy `T0064`, or explicit element aliases used only to call a shared method. An ordinary read-only parameter can observe a computed value until the call completes, including through an immediate `await`.

```diff
 function read int; value ref int
     return value
-total = 1 + 2
-print; (read; total)
+print; (read; 1 + 2)
-selected = ref items[index]
-selected.inspect;
+items[index].inspect;
```

**Keep** the binding if the value needs a stable identity, the call can return or store its loan, the parameter permits mutation, or a task is saved or used as a `select` case. A synchronous shared method or function value can also observe a resource-list loop item without taking ownership. Copyable lists still iterate over snapshots. Don't inline an expression past another effect: arguments run once in written order, even when named.

**Keep a local when reading a field of a temporary.** If `read` takes `ref int`, you can pass an owned integer result as `read; (make-value;)`. Inlining `number = (make-holder;).value` into `read; number` instead gives `read; (make-holder;).value`, which reports `T0064` even for a non-escaping read. Keep `number`, or bind `item = make-holder;` and pass `read; item.value` to borrow the field itself.

**Distinguish a returned reference from an owned result.** If `config-snapshot` returns `ref T`, inlining it as `show; (config-snapshot of app-settings; store)` can report `T0064` even when `show` only reads the settings. Keep `current = config-snapshot of app-settings; store` followed by `show; current`. This names the existing loan without copying the settings. Take a fresh snapshot after reloading the store.

**Borrow a collection field before indexing it.** If passing `validate; candidate.items[index]` to a `ref` parameter fails with `S9002` and Rust `E0716` (“temporary value dropped while borrowed”), the generated code may be borrowing from a temporary copy of the collection. Bind `items = ref candidate.items` before the read-only loop and pass `validate; items[index]` inside it. For generated callers, change the generator and check that a failing validator still reports the correct index or key.

**Check calls that also write to the owner.** In `items[0].read; (mutate; items)`, replacing the element would invalidate the receiver. The same applies to an earlier `ref` argument, even through a nested helper (`T0149`). If you mean to read the replacement, call `amount = mutate; items` first, then `items[0].read; amount`. If you need the old field value, take that **value**, not an alias, before the write. A computed argument also needs a stable owner if the selected helper forwards its loan into storage (`T0064`).

**Keep a read-only reborrow even if it is used only once.** If `value` is a `mutable ref string` and the callback `validate` expects `ref string`, keep `current = ref value` and call `validate; current`. Passing `validate; value` directly reports `T0012`. The binding gives the callback read-only access; it is not just a temporary owner. Don't move `ref` into the [call argument](#2026-10-26--let-the-declaration-select-borrowing) either (`T0146`).

**Trace `T0104` back from a threaded spawn.** A worker may lend its own state to a [directly awaited helper](../manual/reference/records/language/functions/asynchronous.yaml#L107), but the state itself must be transferable. Check its fields, not just the arguments to `spawn`. A `failure throwable|none = none` field can make the whole worker executor-local even if the helper only updates a counter. If the field just carries a callback error back to the caller, return the error separately and rethrow it outside the retry handler. Test that a callback error of the same type as a retryable operation error escapes without a retry. Don't spawn the borrowed operation instead.

**Verify** the [reference calls](../tests/conformance/run/source-reference-argument/case.trn) print the second argument's marker before the first and then `72`. The [collection example](../tests/fixtures/conformance-suites/object-protocols/tests/integration/resource-owning-collections/case.trn) observes resources without taking them. See [reference rules](../manual/reference/records/language/types/references.yaml) and [collection lookups](../manual/reference/records/standard-library/collections.yaml).

### 2026-12-15 — Borrow within one Rust call

**`local-rust-call-loans` · Optional cleanup.** Existing code still works. Look for copies made solely to capture an input in a synchronous callback, and one-use locals introduced solely to await a receiver-borrowing method. For the `open_callback` and `new-builder` imports in the examples below:

```diff
 function use-local; offset ref int
-    snapshot int = offset
     add-offset = function int; value int
-        return value + snapshot
+        return value + offset
     print; (open_callback; 2, add-offset)

-builder = new-builder; 20
-value int64 = await builder.drive; move io, move service
+value int64 = await (new-builder; 20).drive; move io, move service
```

**Keep** a deliberate snapshot, an owning or transferable callback, and any owner needed after the await. Only a proven synchronous shared callback with an owned result can borrow this way. A fresh receiver must be an owned, non-suspending call result. This does not let a guard cross suspension or make the future storable.

**Check whether the method borrows or consumes its receiver.** The immediate `await` above borrows the builder. It does not remove the named binding required by a resource-consuming call. For example, `await (request-builder; client, request).send;` reports `T0101` when `send` takes ownership of the builder. Keep `outgoing = request-builder; client, request` followed by `response = await outgoing.send;`. The request itself can still be a temporary when passed to a [bounded read](#2026-12-15--remove-bindings-used-only-for-bounded-reads).

**Recheck receiver effects.** A computed native receiver now runs before the arguments, even if a later conversion fails. Do not depend on the old reversed order. A method borrowing through polling needs guard-free storage: [shared receivers](../tests/conformance/reject/native-select-guarded-abort/) are not fixed by switching panic profiles. Keep the native owner local across the await and share the completed result instead when that matches the intended ownership.

**Verify** the [callback example](../tests/conformance/run/projected-callback-open-bound/src/main.trn) invokes the same closure again after both calls. The [retained version](../tests/conformance/reject/projected-callback-borrowed-capture/src/main.trn) still fails with `T0083`. The [immediate await](../tests/conformance/run/projected-conditional-borrowed-method/src/main.trn) completes with `37`; saving the task still fails with `T0106`. See [Rust dependency contracts](../manual/reference/records/packages/rust-dependencies.yaml).

### 2026-12-15 — Restore moved values across suspension

**ID: `restore-across-suspension` · required check, optional simplification.** The [synchronous restoration rule](#2026-12-14--restore-a-moved-value-inside-a-synchronous-try) also applies to asynchronous `try` blocks. Remove a spare binding or copy used only to carry a replacement out of `try` when every path to a later read has already stored a new value.

**Check** assignments such as `item = await (replace; move item)`. If `finally` needs `item`, passing it by ordinary value can preserve the original where value semantics allow. Otherwise move the ownership handoff after the suspension or let cleanup use independent state. A `catch` cannot repair the cancellation path. Likewise, `select` constructs even the losing operands before entering a winning case.

**Recheck existing handlers** even if the compiler previously accepted them. Under unwinding, a [native await](../tests/conformance/reject/completion-native-await-panic/) can enter `catch dependency-panic` before the next assignment, even without a declared error. Restore the value inside the handler before reading it, or retain the original. The cancellation rule also covers [locals first declared inside `try`](../tests/conformance/reject/completion-cancelled-local/case.trn).

**Check sibling handlers that use the same value.** If two mutually exclusive `catch` handlers both pass a logger by value, `S9003` may report Rust `E0382` even without a source `move`. This is a compiler limitation. If only the message differs, set `diagnostic string|none = none` before `try`, assign the appropriate message in each handler, then log once when `diagnostic != none`. Preserve the order relative to cleanup and check that success and cancellation don't log a spurious failure.

**Verify** [successful replacement and catch recovery](../tests/fixtures/conformance-suites/control-flow/tests/integration/async-finalizer-ownership-routes/case.trn). A read after an [interrupted replacement](../tests/conformance/reject/completion-cancelled-replacement/case.trn) or a [losing operand's transfer](../tests/conformance/reject/completion-select-loser-move/case.trn) reports `T0058`.

### 2026-12-17 — Read positioned YAML without a parser bridge

**ID:** `scan-yaml-events` · **optional cleanup** · [Conformance](../tests/fixtures/conformance-suites/value-protocols/tests/integration/positioned-yaml-events/case.trn)

**Find:** Readers that use a second YAML parser or embedded Rust to retain key locations, quoted strings or number spellings. Existing `parse-yaml` calls still compile and retain their value semantics.

**Change:** Instead of calling a private event adapter, import `scan-yaml` from `/core/documents/yaml` and call `stream = scan-yaml; input` on the original bytes. Check `stream.failed` before accepting the stream. Remove parser dependencies and `build` permissions only if otherwise unused.

**Keep:** Use the document API for resolved values. A syntax reader still owns its document count, key policy, scalar schema and treatment of tags and aliases. Offsets count Unicode scalar values, not bytes.

**Verify:** Check [the event contract](../manual/reference/records/standard-library/documents.yaml) against the reader's fixtures. A plain `1e3` retains its spelling, a quoted `"1000"` retains its style, and two keys that decode to the same string retain distinct locations. A failed scan must not publish a partial document.

### 2026-12-20 — Install the VS Code language server separately

**`install-editor-server` · Required setup for users of the bundled server.** From extension 0.0.30, a VSIX no longer includes `terrane-language-server`. No Terrane source edit is needed.

**Change:** Follow the [installation steps](../README.md#quick-start) on the host running the extension. Remove settings pointing inside an older VSIX. Leave `terrane.server.path` empty to use the installed server on `PATH`, or select its absolute path. Keep a working development override; relative paths require a trusted single-folder workspace.

**Verify:** Reload the window and open a `.trn` file. Go to Definition should reach an imported declaration. If the executable is missing, check the [extension host's search path](../manual/reference/records/tooling/editor-support.yaml), not just your local terminal.

### 2026-12-23 — Check automatic consumer selection

**`automatic-consumer-selection` · Behaviour review; optional cleanup.** Find `[consumer-tools.<name>]` exports with `selection = "annotated"` or `"files"` and their `[consumers.<id>]` callers. Existing non-empty `declarations` still select exactly the listed records for these exports. Remove an anchor such as `declarations = ["/app::main"]` only to opt into the export's automatic behaviour. Keep it for direct commands and exact tools; `class-graph` still requires class roots.

**Change:** For automatic discovery, mark the application class and use `root = "/app::server"` instead of `declarations` to disambiguate it. If `S2060` reports an inherited handler, override and annotate it on the receiving class; unmarked overrides hide the annotation. When a dependency hides the declaring class or trait, the diagnostic names only the receiver. Regenerate interfaces for such routers even if the previous version reported no error: it could omit the handler entirely. Give a branch a result containing a concrete class rather than only an interface or scalar. Regenerate other old declaration interfaces when requested. Branch parameters and classes used as both routers and models can now bring additional fields into the request; check the generated schema.

**Verify:** Check the generated inventory and a real invocation, including a nested handler or model. File-only generation can supply types for authored signatures only when no consumer needs an initial declaration pass. See [build-time tools](../manual/reference/records/tooling/build-time-tools.yaml) and the [consumer tool fixtures](../crates/terrane-compiler/tests/consumer_tools.rs).

### 2026-12-24 — Replace program-global bindings

**`replace-program-globals` · Required edit and behaviour review.** Program-global bindings no longer exist. Search authored source, generators and templates for former `global` declarations and updates, and for their readers across namespaces. `global` is an ordinary identifier, not a reserved word or a qualifier, and no migration diagnostic is guaranteed. In particular, `global count = 1` can now be interpreted as a typed declaration of `global` when `count` names a type. Other former forms may fail or resolve to different visible names.

**Change.** Carry mutable state through parameters and return values, keeping ownership and update order explicit:

```diff
-global count int = 0
-function increment;
-    global count = count + 1
+function increment int; count int
+    return count + 1
 function main;
-    increment;
-    print; count
+    count = 0
+    count = increment; count
+    print; count
```

For immutable values, use a namespace `constant` where appropriate. Namespace constants are public by default and accessible to descendants without imports; private constants are confined to their declaring namespace. Function constants remain lexical. Namespace variables cannot substitute for mutable state read by functions: they remain confined to namespace-level declarations in their own namespace.

**Review assignments even without `global`.** An untyped assignment to a visible ancestor or imported constant, including a function-local import, now reports `S2022`; previously an ancestor assignment could compile but silently leave the constant unchanged. If a separate local was intended, declare it explicitly, for example `limit int = 3`. An ancestor's private constant no longer blocks a same-named local: code that formerly reported `S2021` can now create that local. Parameters can also shadow visible namespace constants and functions rather than reporting `S2012`; review names where the intended binding matters.

Namespace bindings that store callable values now report `T0012`; declare a named function directly, keep the callable local or pass it as a parameter. Initialize every namespace `constant`, even an unread one. An ordinary namespace variable can still receive its first value from a later assignment in the same file. A missing constant initializer or a read without an assigned value reports `T0007`.

**Keep.** Do not mechanically rewrite ordinary identifiers or namespace paths such as `/deps/godot/global`, class static fields, thread-local facilities or prelude names. `global import with` is not a supported importer form.

**Verify.** Exercise readers and updates, including callbacks and cross-namespace callers, and compare ordering and state. The revised example prints `1`. See [namespace initialization](../manual/reference/records/language/declarations/namespace-initialization.yaml); direct and function-mediated dependency cycles remain rejected.

### 2026-12-24 — Move namespace startup statements into functions

**`move-namespace-startup-statements` · Required edit and behaviour review.** Search authored sources, generators and templates for standalone calls, bare expressions, discards, `if` and `while` at namespace level. These now report `S2034`; previously they could compile but be silently ignored, or a block assigning an uninitialized variable could produce a backend `S9003`.

**Trailing `main`.** Delete a line containing only `main` at namespace level. Keep the `function main;` declaration and its body: an executable runs its entry point automatically. The bare name never called it. Check embedded test programs and consumer tools as well as application source.

**Change.** Move intended executable work into a function such as `main` and call it from the appropriate entry point. If the work computes a namespace value, use a function result as its initializer instead. Review intended effects: formerly ignored statements did not run, so moving them into an invoked function can change behaviour.

**Keep.** Namespace and import forms, declarations, and direct plain-name assignments to namespace storage remain legal under ordinary lookup and assignment rules. Assignments folded into initialization are not general startup statements. Namespace variables remain unavailable to function bodies; pass values through parameters and results instead.

**Inline Rust.** A `rust` or `unsafe rust` namespace initializer can now read a visible variable in its own namespace. A former missing-value backend error or unused-variable warning for such a read may no longer occur. These reads participate in dependency, cycle and availability checks; Rust-local shadowing and function-boundary restrictions still apply.

**Verify.** Exercise the intended entry point and resulting values, rather than assuming previously ignored work ran. See [namespace initialization](../manual/reference/records/language/declarations/namespace-initialization.yaml), the `namespace-executable-statement` rejection and the `namespace-scalar-storage` conformance case.

### 2026-12-24 — Keep inherited field types unchanged

**`preserve-inherited-field-types` · Required edit.** Check classes with `extends` for fields that replace a base field of the same name, including replacements supplied by `uses`. A different type now reports `T0063` even when no inherited method is called. Some such programs compiled; others failed in generated Rust or converted an inherited write without checking it against the new type.

**Change.** If the base declares `static n int = 1`, change a replacement such as `static n float64 = 5.0` to `static n int = 5` to vary only the initial value. If the subclass needs a distinct floating-point value, give it a different name and update its callers. Inherited methods still use the original field.

**Keep.** Instance and static names are separate. A class can still replace a trait-only field without matching its type when no base class establishes that field's contract.

**Verify.** Check the subclass and exercise inherited reads and writes on both classes. See [inheritance](../manual/reference/records/language/classes/inheritance.yaml), `inherited-static-field-type` and `imported-effective-fields`.

### 2026-12-25 — Resolve competing members in nested traits

**`resolve-nested-trait-conflicts` · Required edit.** Check `uses` on traits as well as classes, including imported traits. Distinct declarations of the same member may previously have compiled with a winner chosen by source order, failed in generated Rust, or caused an inherited-type error on a subclass. The using class now reports `T0063` first.

**Change.** If `trait c uses a, b` brings two declarations of `n` into `class mid uses c`, declare the intended field explicitly, for example `n int = 1` in `mid` or in `c` for all its users. Resolve competing methods by supplying the intended implementation. Do not reorder traits or change a subclass to match an accidental winner.

**Keep.** Two paths to the same declaration are valid, as are separate instance and static members. A replacement still has to respect any base-class field type.

**Verify.** Check the using class and exercise the selected field or method on it and its subclasses. See [traits](../manual/reference/records/language/classes/traits.yaml) and `transitive_trait_conflicts_precede_subclass_checks`.

### 2027-01-01 — Select the defining Rust dependency for ambiguous types

**`select-versioned-rust-owner` · Behaviour review; required edit for ambiguous imports.** Check facades that mention the same type path from multiple versions of a Rust crate. A signature-only name could previously expose fields or methods from the wrong version, even when the application compiled.

**Change.** Instead of `from /deps/witness import Hidden`, use `from /deps/terrane-versioned-trait import Hidden` for the integer-backed type or `from /deps/provider-v2 import Hidden` for the boolean-backed type when those are the declared dependency aliases. A real, unambiguous facade re-export remains valid. Do not change a field type to accommodate an accidental binding.

**Verify.** Check and run consumers of both versions, including generated callers. The first check regenerates the projected interfaces; keep the dependency lock. Compare the exact field types and methods after a repeat. See [Rust dependency imports](../manual/reference/records/packages/rust-dependencies.yaml), [the versioned descriptor fixture](../tests/conformance/run/projected-versioned-trait-defaults/) and `versioned_signature_owners`.

### 2027-01-02 — Use explicit native build inputs

**`native-build-shell-state` · Behaviour review.** Check build scripts, procedural macros and embedded Rust for build-time reads of `PWD`, `OLDPWD`, `SHLVL` or `_`. Terrane no longer passes those shell variables to Cargo. A required read can fail; an optional read can silently take its fallback.

**Change.** For a path relative to the Rust crate, replace `env!("PWD")` with `env!("CARGO_MANIFEST_DIR")`. If the input really comes from the invoking project, pass it explicitly instead. A generated crate's manifest directory is not the Terrane package root. Do not change runtime environment reads.

**Verify.** Check and build from the package directory and its parent, then compare the generated interface and program output. The first check can regenerate older records without changing the lock. See [generated builds](../manual/reference/records/internals/build-toolchain-profiles.yaml) and `overlapping_graphs_reuse_common_native_and_rustdoc_work`.
