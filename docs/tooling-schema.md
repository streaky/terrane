# Terrane source-intelligence protocol 1.0

This document is the compatibility reference for the compiler-owned source-intelligence projection in
`terrane_compiler::tooling`. It documents public JSON fields, not internal Rust layouts or lowering IR.

## Transport and envelope

`terrane tooling --stdio` reads and writes one UTF-8 JSON object per line. Standard output contains
protocol frames only. `terrane query --request <json-file>` accepts one request or an array and emits
one response envelope per request. Within an array or one JSON-lines session, `$last`, `$last-build`,
and `$last-proposal` refer to the latest successful snapshot, generated build, and edit proposal.

Every request has:

```json
{
  "schema_version": "1.0",
  "request_id": "client-chosen-id",
  "operation": "open-snapshot"
}
```

Unknown request fields are rejected. This keeps misspelled or newer fields from silently changing a
request's meaning.

Every response has `compiler_version`, `schema_version`, `request_id`, and nullable `snapshot_id`,
`source_uri`, and `source_hash` context fields. A successful response has `result`; a failed response
has `error`:

```json
{
  "code": "expired-snapshot",
  "message": "snapshot is closed, evicted, or unknown; open a fresh snapshot",
  "retry_fresh_query": true
}
```

Schema `1.x` evolves additively. A different major version is rejected as `unsupported-schema` rather
than guessed. Compiler spans are zero-based, half-open UTF-8 byte ranges:

```json
{"start": 12, "end": 18}
```

## Snapshots

### `open-snapshot`

```json
{
  "schema_version": "1.0",
  "request_id": "open",
  "operation": "open-snapshot",
  "sources": [{"uri": "file:///work/main.trn", "text": "function main;\n"}],
  "manifest": null,
  "lock": null,
  "options": {
    "semantic": false,
    "generated": false,
    "allow_consumer_execution": false,
    "testing": false,
    "target": "host",
    "profile": "development",
    "capabilities": [],
    "generated_entrypoint": "src/main.rs"
  }
}
```

`manifest` and `lock`, when present, use the same `{uri,text}` shape. A manifest supplies the package's
actual namespace, prelude, profile, executor, and dependency configuration; a lock input must match
the on-disk locked input consumed by analysis. Only the host target is currently supported. Sources
are sorted by logical URI before hashing; duplicate URIs and empty source sets are rejected. The
result contains:

- `compiler_version` and `schema_version`;
- content-derived `snapshot_id`;
- sorted `sources` with `uri` and SHA-256 `content_hash`;
- `manifest_hash` and `lock_hash` availability;
- `target`, effective `profile`, `capabilities`, and `generated_entrypoint`;
- dependency-projection cache/content identities and projected artifact names;
- `build_id` availability for exact generated output.

Snapshots are immutable. The service retains at most 32 snapshots and 64 MiB of source text by
default, evicting oldest snapshots first. Reopening identical inputs and options reuses the same ID.

With a manifest, `testing: true` requires a test source from exactly one configured tier.
Include the package's production sources and any overlays for that tier. The compiler loads
unopened tests in the selected tier and uses the test profile, source roles, dependencies and
consumers. Production-only input and overlays outside the composed graph, including a second
test tier, are rejected with `invalid-manifest`.

Consumer execution is disabled by default. Without permission, a semantic
snapshot for a package with configured consumers reports `S2060`. Syntax
tooling remains available. If syntax errors prevent preparation, permission
is missing, or preparation fails, semantic navigation is unavailable even for
authored declarations: a generated name could change which object a use
denotes. Edit previews retain their snapshot's execution permission.

### `close-snapshot`

```json
{"schema_version":"1.0","request_id":"close","operation":"close-snapshot","snapshot_id":"sha256:..."}
```

Closing also expires continuations and unapplied proposals associated with the snapshot.

## Availability

Facts never use an empty value to disguise missing analysis. A known value is encoded as an object;
unit states are strings:

```json
{"known":"/pkg/name::symbol"}
"unresolved"
"invalid"
"not-yet-analyzed"
"unsupported"
```

`invalid` means attempted analysis was blocked by invalid source. `not-yet-analyzed` means the
snapshot did not request that phase. `unsupported` means the public schema deliberately has no fact
for the object or target.

## Syntax and semantic queries

### `syntax`

Fields: `snapshot_id`, `uri`, and nullable `node_id`. Omitting `node_id` returns the root. The result
contains the source identity, ordered diagnostics, exact token/trivia arrays, and a recursive node:

```json
{
  "id": 0,
  "kind": "CompilationUnit",
  "span": {"start": 0, "end": 15},
  "state": "complete",
  "children": [{"field": "item", "node": {"id": 1, "kind": "FunctionDeclaration"}}]
}
```

The five node states are `complete`, `error`, `recovery`, `contains-recovery`, and `unsupported`.
`recovery` identifies a directly recovered node; `contains-recovery` identifies an otherwise valid
ancestor. Node IDs are deterministic only inside the exact snapshot. Tokens and trivia carry `kind`,
exact authored `text`, and `span`. Diagnostic objects carry `severity`, stable `code`, `message`,
nullable primary `span`, and nullable `help`.

Declaration annotations are `AnnotationApplication` nodes under the `annotation` child field;
their name and argument-list fields are `annotation-type` and `arguments`. Metadata syntax is
separate from executable declaration children internally, but appears in the same tooling tree.
The lexer emits one opaque `Documentation` token for a valid `@[doc; ...]`
directive. For a malformed directive it emits `DocumentationRecovery` over
the consumed bytes and reports `L0016`. Neither token is an annotation argument
list, comment trivia, or a syntax child node. Its text retains the authored bytes.

### Analysis status and batch queries

`analysis-status` accepts `snapshot_id` and returns `state` (`ready`, `blocked`
or `not-yet-analyzed`), the package, manifest, tier and profile under `scope`,
and the first blocking diagnostic when available. A CLI snapshot is immutable:
open another after changing inputs. A ready snapshot is not a promise that
every selected name resolves. Conversely, a blocked graph can still answer
read-only navigation for bindings established from intact current sources,
including across dependencies. An incomplete declaration or import cannot
expose an outer name in its place. No last-good snapshot or text match is used.
Those batch items are incomplete. Missing evidence is not a known empty list;
rename, call hierarchy, impact and ownership still require checked facts.

`batch-query` accepts `snapshot_id`, up to 256 `items` and up to 256 source
URIs in `diagnostics`. Each item has a string `id`, `uri`, and byte `offset`.
Set `definition` or `references` to true to select one; neither or both requests
both. `include_declaration` defaults to false. The following request can follow
`open-snapshot` in the same CLI request array:

```json
{
  "schema_version": "1.0",
  "request_id": "review",
  "operation": "batch-query",
  "snapshot_id": "$last",
  "items": [
    {"id": "api", "uri": "file:///work/main.trn", "offset": 24},
    {"id": "helper", "uri": "file:///work/main.trn", "offset": 82, "references": true}
  ],
  "diagnostics": ["file:///work/main.trn"]
}
```

Answers retain input order and IDs. Read `error` and `complete` on each answer
before using its availability-tagged `definition` and `references`. Only a
complete `{"known":[]}` establishes zero references in this graph. An invalid
position (including a negative byte offset) or unrelated URI does not discard
other items. Invocation names follow the checked overload, including the
distinction between safe and unsafe functions. Diagnostics are grouped
once per distinct source, including on blocked snapshots. `limit` budgets
reference locations across items in order (default 4096, maximum 16384). A
truncated item is incomplete and may omit references if none fit. Diagnostics
have an independent 16384-entry ceiling with `diagnostic-limit`. These limits
do not change ordinary single-symbol requests.

### Call hierarchy, ownership and change impact

These operations take `snapshot_id`, `uri` and `offset` and use semantic
snapshots. All locations refer to captured source, not subsequent disk contents.

- `prepare-call-hierarchy` returns a callable's qualified identity, declaration
  extent and name selection. `incoming-calls` and `outgoing-calls` group checked
  invocations by `item`, preserving all `sites` in the caller. Each expansion
  covers one hop including dependency source in this graph; imports and passing
  a callback as a value are not calls. Over 10000 sites returns `result-limit`.
- `explain-ownership` returns the action, reason, whether it was implicit,
  location and labelled evidence for a checked use. A semantic copy is not
  proof of a native allocation. A use without sufficient evidence is not guessed.
- `change-impact` returns `analysis`, the availability-tagged `impact`, separate
  `test_tiers` and `complete`. Callers have distances; a candidate test has one
  shortest checked path from test to target. `unscoped_calls` (`unscopedCalls`
  in LSP) lists invocations such as namespace initializers with no enclosing
  callable. They are not synthetic callers. `non_call_references`,
  `possible_calls` and `possible_implementations` are separate from direct
  edges. Read `limitations` even on a complete search. Evidence is bounded to
  10000 entries per graph, including path nodes. Production packages inspect
  their own test roots by default. They read current test files, retain the
  captured Terrane production and dependency sources, and inherit the original
  consumer permission. Reopen the snapshot to pick up Terrane source changes.
  Rust projections instead use current Cargo inputs and local Rust sources:
  a native change can alter or block a tier without changing the production
  snapshot. No test is run.
  `include_tests: false` skips test reads.
  An empty, skipped or blocked tier is distinguished from a ready tier with no
  matches. A separate suite needs its own package context. External harnesses,
  unopened applications and unproved dispatch paths can add further impact.
  These results are not a safe test-selection filter or a proof of compatibility.

### Package declaration consumers

Package manifests may explicitly configure trusted compile-time metadata consumers:

```toml
[consumers.cli]
tool = "example/generator::cli"
args = []
declarations = ["/example::run", "/example::run::name"]
interfaces = ["metadata/library-interface.json"]
```

`tool` selects a named `[consumer-tools]` export from a resolved Terrane dependency; the exporting library maps that name to a package-relative executable manifest. Terrane builds the executable for the host and recursively prepares any consumers needed to build it. Real tool-build action cycles diagnose. Alternatively, `command` selects an existing executable path or command name; exactly one of `tool` and `command` is required. Both forms accept string-array `args`, `declarations`, and optional `interfaces`. Every configured consumer selects explicit canonical declaration identities. Interface paths add exported declaration metadata whose dependency bodies or source text need not be loaded. The executable runs synchronously in the caller's package directory; this is an explicit trusted-tool boundary, not a sandbox.

The compiler sends one UTF-8 JSON request on stdin with protocol `format: 1`, the package identity, and selected declarations. A declaration record contains `identity`, `span`, `origin`, `visibility`, `kind`, nullable `documentation`, ordered `annotations`, and signature, fields, and contracts snapshots. Annotation records contain canonical `identity`, their own `span`, and a tagged immutable `payload` (`kind` plus `value` where applicable). Metadata spans use source-file IDs, paths, and half-open byte offsets. Consumer tools should use canonical identities and spans, not infer declaration origins from names.

`documentation` is nullable normalized text, with no compiler-side Markdown parsing.
When present, `documentation_span` identifies the raw body as a half-open source-byte
range, distinct from the declaration's `span` and `origin`. A callable's documented
parameter entries likewise carry text and raw body spans. These spans are omitted
when unavailable; consumers can use the normalized text without source bodies.

Terrane consumers import `/core/build/consumer` directly for the bundled protocol helpers. Neither this import nor the optional cache import requires a manifest dependency.

The request also carries `preparation.state_directory` and `preparation.tool_identity` (an executable-content identity). Every preparation consults the consumer, which owns freshness checks and any cached generated sources. Consumers must account for their arguments, metadata, executable identity, and external generation inputs. Fresh consumers still return their complete source inventory. Returning an empty inventory removes outputs; it is not an unchanged-result marker. The optional `/core/build/consumer/cache` helper stores exact caller-supplied input identities and source with bounded reads and atomic writes.

The cache helper always includes executable identity and arguments, but its optional `metadata` constructor argument is explicitly selected by the consumer. A template generator may omit caller metadata it does not use; a metadata-driven HTTP generator can include the request. File input identities and metadata are separate structured key components, not an ambiguous concatenation.

The Rust `DeclarationInterface` format 1 API provides `to_json` and `from_json`, validating the metadata fingerprint and source/span mappings. Its JSON contains package identity, fingerprint, file-ID-to-path `sources`, and declaration records; it contains no source bodies. Export omits bundled roots and private descendants/fields and redacts defaults for non-public or secret fields. The source map retains only files referenced by exported records. Fingerprints include origin byte spans, deliberately invalidating on whitespace changes that move source locations. Defaults requiring runtime evaluation have tagged `kind: "unsupported"` instead of silently appearing absent. Annotation schemas require public data fields. Annotation payloads use tagged immutable values: `none`, `boolean`, `integer`, `float`, `string`, `bytes`, `tuple`, `list`, `map`, `set`, `descriptor`, and `kind`.

The response is one JSON object on stdout with `format: 1`, `generated_sources`, and `diagnostics`. Each generated source has a relative safe `identity` and Terrane `source` text; the compiler namespaces its identity by consumer and writes it beneath `.trn/generated/<consumer>/<identity>.trn`. Each diagnostic has a `message` and an optional declaration source span; selected source spans report at their source location, unavailable dependency text is reported as an origin diagnostic, and omitted spans use the package fallback. All diagnostics are reported. Consumer-reported errors use `S2061`; failed processes, malformed responses, invalid identities, duplicate generated identities, or invalid diagnostic spans use `S2060`.

Successful consumer preparation reconciles the persisted generated `.trn` files with the current response, removing obsolete outputs even when a consumer returns no source or is removed from the manifest. Failed execution or invalid responses preserve the previous inventory. Cleanup stays within the compiler-owned generated-source tree and does not traverse symbolic links to outside paths.

Consumer input, stdout and stderr, and imported declaration-interface files are capped at 16 MiB. Generated sources are added after declaration preparation and before ordinary whole-package checking, including test discovery, then parsed and checked with authored source through the normal pipeline. Consumer execution itself is synchronous, with no wall-clock timeout in the current contract.

The query option `allow_consumer_execution` is a boolean and defaults to `false`. The LSP
initialization option `allowConsumerExecution` defaults to `false` too. `true` grants permission
for the session; `"workspace"` grants it only to packages whose resolved manifest is under
an initial local workspace folder (or `rootUri` if no folder list was supplied). Later folder
changes do not alter this grant. Opening only `pkg/src` excludes `pkg/package.toml`.

When enabled, editor preparation analyzes declarations first, executes configured consumers,
and includes their generated Terrane sources in ordinary snapshot analysis. Consumer failures and
untrusted-consumer configurations are reported as diagnostics. Editor-generated sources are stored
under content-addressed `.trn/editor-generated/<session>/<source-hash>/` paths, separate from the build
inventory under `.trn/generated`; this makes generated declarations navigable as ordinary files
without letting editor snapshots modify build outputs. Consumer outputs participate in snapshot
identity, so reopening unchanged authored text after a consumer output changes creates a distinct
snapshot. The language server reuses a document's prepared snapshot for up to one second;
the first semantic request after that interval refreshes external inputs, even without a source
edit. Authored document changes prepare immediately. Preparation runs on a blocking worker and
superseded document versions are discarded. Each engine owns its output session and collects
unchanged generated files when no retained snapshot needs them or on normal shutdown, preserving
modified/untracked files and other sessions. Crashes and failed deletion may leave residue.
Edit previews do not publish generated files. The VS Code client
supplies permission from workspace trust and restarts the server when trust is granted. Build the
native reference consumers after the compiler with `sh tools/annotation-consumers/build.sh`.

### `locate`, `definition`, `references`, and `implementations`

Each accepts `snapshot_id`, `uri`, and an `offset` at a UTF-8 boundary and is available through both
JSON-lines stdio and one-shot query transports. `locate` returns the smallest syntax object containing
the position, augmented with nullable name and availability-tagged canonical symbol identity,
descriptor identity, value type, ownership, exact effects, capability requirements, declaration,
invocation mode, member facts, inheritance, and `declaration_metadata`. The latter is an
availability-tagged canonical declaration record, containing identity, kind, source/origin spans,
documentation, ordered typed annotations, and signature/field/contract snapshots. It reports the
actual declaring origin, not metadata copied onto callable value aliases or overrides.
Semantic hover presents the compiler's normalized documentation and annotation identities
from this record; Markdown rendering belongs to the editor. Ownership is `unsupported`
until the semantic model exposes an authoritative ownership state. Locations contain `{uri,span}`.
At a proven native bridge callee, `locate` additionally returns `native_target`: the
exact selected Rust callable before formatting. Hover uses this fact; `generated-rust`
still returns the actual rendered bytes, including the surrounding call boundary.
Definitions and references
resolve by syntactic role and canonical semantic identity, not matching text. A reference query for
an interface method returns sites resolved directly to that interface identity; calls through a
concrete receiver belong to the resolved concrete override and remain discoverable from the
interface through `implementations`. `implementations` returns implementing descriptors for an
interface or implementing methods for an interface method. A query from a concrete method use first
follows its resolved method's owning interface contract, so its result contains every method
implementing that contract, including the resolved concrete method.

### `signature-help`

Pass `snapshot_id`, `uri`, and a UTF-8 byte `offset` as for `locate`. The result is `null` if no unambiguous signature is available. Otherwise `label` is the displayed Terrane signature, `parameters` is the ordered array of parameter labels, and `active_parameter` is a zero-based index or `null` when the argument cannot be assigned to a slot. `documentation`, when present, includes the native origin and applicable requirements.

`checked` distinguishes a selected semantic contract from advisory help recovered from source or a published dependency declaration. Recovery does not authorize a call. Ambiguous imports do not select the first matching line. Incomplete edits can reuse a previously resolved projection only while both the dependency inputs and the published artifact still match; a cold syntax failure need not have native information.

The language server keeps the signature label when `active_parameter` is `null`, but omits the LSP `parameters` and `activeParameter` fields to avoid highlighting the first parameter by default. This does not change the compiler query result.

### `find`

```json
{
  "operation": "find",
  "snapshot_id": "sha256:...",
  "selector": {
    "kind": "Name",
    "child_field": null,
    "containing": null,
    "text": "value",
    "token_kind": "Identifier",
    "symbol_identity": null,
    "descriptor_identity": null,
    "include_recovery": false
  },
  "page_size": 100,
  "continuation": null
}
```

All selector fields are optional constraints. Results are sorted by URI, start, then end. Page sizes
are clamped to 1–1000. `complete: false` always carries an opaque continuation token whose remaining
match set is retained rather than recomputed. A continuation is single-use, bound to the exact
snapshot and selector, and one of at most 128 active continuations; expiry returns a retryable error.

With `include_recovery: false`, `find` excludes only nodes whose own state is `error`, `recovery`, or
`unsupported`. An otherwise valid `contains-recovery` ancestor remains eligible; clients can inspect
its state without treating the entire surrounding construct as a directly recovered match.

### `generated-rust`

Fields: `snapshot_id`, `uri`, `node_id`, and exact `build_id`. The result is an availability-tagged list
of `{build_id,path,span,rust}` associations. `rust` contains the exact rendered item at the
generated byte span, including any native borrow region it contains. Parse-only snapshots
return `not-yet-analyzed`; a different build is rejected as `mismatched-build`.

## Edits

### `propose-edits`

Fields: `snapshot_id` and `replacements`, where each replacement is `{uri,span,text}`. The engine
rejects invalid UTF-8 boundaries and overlapping replacements, reparses every changed source, and
performs semantic reanalysis when the original snapshot had semantic analysis. The proposal result
contains:

- `proposal_id` and `snapshot_id`;
- every affected `{uri,content_hash}` precondition;
- sorted non-overlapping `replacements`;
- `preview_diagnostics`;
- `semantic_reanalysis`.

### `propose-rename`

Fields: `snapshot_id`, `uri`, `offset`, and `new_name`. Rename finds references by canonical symbol
identity. Interface method contracts form one rename family with every implementing override, so a
request from either the interface or a concrete implementation updates the entire contract. Rename
rejects invalid identifiers (`invalid-name`), capture (`rename-capture`), and any candidate with parse
or semantic diagnostics (`invalid-rename`); the latter error includes the first preview diagnostic to
explain which contract would be broken. Rejected rename proposals are not retained. A clean rename
returns the ordinary edit-proposal shape only after successful semantic reanalysis.

Introducing an alias (`from /namespace import f` → `from /namespace import f as x`) is not a rename operation. Rename must not silently add an `as` clause when an exported-symbol rename fails. Renaming an existing alias (`import f as x` → `import f as y`) instead targets `x` or a use bound through it and updates only that binding's scoped uses. The exported name `f`, other aliases and importers, and unrelated same-spelled names remain untouched. Selecting the original export token of an aliased import, including its end offset, is rejected with `import-export-rename`; its message directs the caller to the alias or the exporting declaration. The `as` keyword and internal import-clause whitespace after the export-token end select the alias. Alias introduction requires an explicit source edit or a separate refactoring, not this operation. The distinction applies equally to Terrane and projected dependency imports.

To remove an existing alias, set `new_name` to the original imported spelling: renaming `x` to `f` in `import f as x` produces `import f` and updates its bound uses to `f`. The proposal preserves comments and rejects capture. Explicit `import f as f` is a language error (`S2063`), so removal deletes the alias clause rather than generating that form. Use the ordinary non-empty exported name; neither `null` nor an empty string is an alias-removal convention.

Renaming at the exporting declaration updates its canonical name and every selective import's export token, including imports with explicit aliases. Plain import bindings and their uses follow the new name; explicit local aliases and their bound uses keep their spelling. If the new export name equals an existing alias, that import's redundant `as` clause is removed instead of emitting `x as x`. Import export tokens resolve to the exporting declaration for navigation and references even though initiating rename on an aliased import's export token is rejected.

### `apply-edits`

Fields: `proposal_id`. Proposals carrying preview diagnostics fail with `invalid-proposal` and are
never applicable. Disk application
accepts `file://` sources only. It reads and validates every content hash before the first write,
writes same-directory temporary files, then replaces originals. Stale content is never overwritten.
Cross-file crash atomicity is not promised; a `partial-apply` error carries a structured
`apply_report` with committed and uncommitted URIs and retained recovery paths.

LSP clients do not call disk apply. Rename uses the editor's document versions
for open buffers, including unsaved changes. After preview, the server checks
each unopened target against the captured bytes. If a target is missing,
unreadable, changed or no longer a regular file, the whole edit fails with
`ContentModified` (`-32801`). A named pipe does not need a writer to be rejected.
Unopened files have no editor version; changes after this check, including
before the client applies the edit, cannot be ruled out. Rename engine errors
surface as JSON-RPC invalid-params errors (`-32602`) whose message retains the
tooling error code and explanation.

## Language-server surface

The language server advertises the standard diagnostics, completion, hover, definition, references,
implementation, call hierarchy, rename, document-symbol, formatting, signature-help, parameter-inlay-hint,
and semantic-token capabilities. Code actions are disabled (`textDocument/codeAction`
returns `MethodNotFound`); use `textDocument/formatting`. Ordinary `didOpen` and `didChange`
analysis snapshots do not compile generated Rust. The custom `terrane/generatedRust` request accepts
a text-document position, lazily opens a short-lived generated snapshot from the exact current package
and editor overlays, returns the same availability-tagged exact-build generated locations as
`generated-rust`, and closes that generated snapshot before responding.

`terrane/analysisStatus` takes `textDocument` and does not start or wait for
analysis. It reports `not-open`, `queued`, `preparing`, `stale`, `ready`,
`blocked`, `failed` or `not-yet-analyzed`, with `retry`, `phase`, scope,
version and snapshot information, blocker/error, active `queries` and the
`lastQuery` timing and outcome. `refreshDue` means an external-input check is
due, not that the document is invalid. A client timeout is not evidence of
failed preparation. Request cancellation stops that waiter, not the shared pass.

For an open document, `snapshotId` is the identifier of the retained view, or
`null` when no view is available. `evicted: true` means the server released an
idle view under memory pressure. Until refresh starts, that document reports
`state: "stale"`, `retry: "refresh"` and `snapshotId: null`. The next request
that needs analysis prepares it from the open buffers. `lastSuccessfulSnapshotId`
is historical and does not pin a view. A view can also be absent before the
first preparation, while a new edit is pending, or after a failure; check
`evicted` rather than inferring it from `snapshotId`. A `not-open` response
omits these fields.

Independent packages can prepare concurrently. Large reference requests can
search across source files in parallel, retaining deterministic location order.
Highlighting, document symbols and formatting have separate capacity from
semantic searches. Highlighting uses the open buffer directly; symbols and
formatting may still need to rebuild an evicted view.
Standard references can return a partial list on a blocked graph. Use
`terrane/batchQuery` for explicit completeness. `reportNavigationErrors: true`
reports an error when a blocker prevents an answer, not when locations are available.
When too many requests are outstanding, additional ordinary requests can
return `Server busy` (`-32000`). Wait for outstanding work before retrying.
Status, cancellation and batches with `waitMs: 0` have reserved transport
capacity. Successive edits to a queued document keep its place and prepare
the latest text rather than adding a waiting task for every edit.
Requests waiting for the previous text stop waiting on edit or close, without
waiting for the replacement analysis. A batch with an obsolete anchor version
returns `ContentModified`; an unversioned batch can return pending status.
Read `state` independently of `lastQuery.outcome`: `completed` describes a
successful RPC, including a pending or unavailable answer. A document can
already be `ready` while a query or its shared preparation finishes publishing.
An edit anywhere in the open overlays can conservatively make that view stale.
Progress describes phases, not a measured percentage or a trace of every wait.

`terrane/batchQuery` uses one open `textDocument` as its context. It takes the
same items as `batch-query` with a negotiated LSP `position` instead of `offset`,
optional `uri` (defaults to the anchor), `includeDeclaration`, and optional
expected open `version` on the anchor and individual items. `diagnostics` is an
array of URIs. Set `waitMs` to bound the preparation wait. Zero starts or joins
an outstanding refresh and returns status without `items`. That is not a search
result. If already ready, a zero-wait batch either starts the query immediately
or returns `Server busy` (`-32000`) instead of waiting for a worker. `waitMs`
is not a deadline for executing the search. An obsolete anchor
version returns `ContentModified`, including while preparation is pending or
failed. An item version must match the exact open URI and captured text, not
just an alias of the same file. Mismatches report `stale-version` on that item.
Rename rejects a superseded preview with `ContentModified` instead of
returning edits for old bytes.

`terrane/explainOwnership` and `terrane/changeImpact` take `textDocument`,
`position` and optional `version`. Read `explanation` or `impact` respectively.
Impact also reports `testTiers`, `dependants` and `dependantScope`. Pass
`includeTests: false` or `includeDependants: false` to limit work. Incoming
hierarchy and impact include open production packages that already resolved the
target as a dependency, not every directory in a workspace. Standard
`textDocument/prepareCallHierarchy` items carry opaque `data`: pass it unchanged
to `callHierarchy/incomingCalls` or `callHierarchy/outgoingCalls`. Prepare again
after `ContentModified`. References, hierarchy, batch, impact and explanation
accept `workDoneToken` for phase progress. Keep the expanded item's original
application context. A caller reached via several applications may be shown
once, not once per path. Dependants are reported separately, not as a single
workspace-wide snapshot. Example batch request:

```json
{
  "textDocument": {"uri": "file:///work/main.trn"},
  "waitMs": 250,
  "items": [
    {"id": "api", "position": {"line": 1, "character": 9}},
    {"id": "use", "position": {"line": 4, "character": 8}, "definition": true}
  ],
  "diagnostics": ["file:///work/main.trn"]
}
```

When opened separately, a `.trn/terrane-projection.generated.trn` report with the
generator header and valid unit markers is parsed with generated declaration
syntax for inspection, not analyzed as authored package source.

Parameter hints name both the owning callable and parameter (for example `opt.value:`). Signature
help uses compiler-owned argument and separator ranges: after a comma, the active parameter belongs
to the call owning that comma, with named arguments bound by name. Projected-callable fallback uses
the same parsed call context rather than searching a source line for its last call marker.

## Formatting

`format` accepts `snapshot_id` and `uri`, returning `uri`, `changed`, complete resulting `text`, and
zero or one replacement. It removes safe trailing whitespace and canonicalises parser-proven
assignment and infix gaps. It does not split operator-bearing identifiers, alter newline style,
rewrite comments or multiline strings, or modify malformed source that cannot safely be formatted.
Formatting also reparses its result and rejects changes to the call/argument tree or separator
ownership. This guard applies to mixed inline, indented, and explicitly parenthesized calls.

The CLI exposes the operation as `terrane fmt [--check] <file-or-manifest>`. Check mode prints each
drifting path, returns exit status 1, and performs no write.

## Cancellation and lifecycle errors

`cancel` has a target `request_id`. A canceled queued request receives `canceled`. The initial stdio
transport processes frames serially; cancellation is therefore observable for a request ID queued
after its cancellation frame, not as thread preemption of a response already being encoded.

Clients should reopen and retry after `expired-snapshot`, `expired-continuation`, or
`stale-continuation` when `retry_fresh_query` is true. They must not reinterpret `canceled`, a partial
page, or unavailable facts as a successful empty query.

Consumer-generated source reconciliation is scoped to manifest-loaded packages. An implicit
single-file compilation in the same directory does not reconcile or delete a neighboring
manifest package's generated sources; preparing the manifest package still removes obsolete
outputs, including when its last consumer is removed.
