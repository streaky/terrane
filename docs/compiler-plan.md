# Terrane first-version compiler plan

## 1. Purpose

Build the first usable Terrane compiler as a source-to-Rust toolchain. The compiler must accept a deliberately bounded, coherent subset of Terrane, produce readable and deterministic Rust, invoke Cargo/rustc, and return diagnostics in Terrane source terms.

This plan is for an executable compiler, not another language-design prototype. Every milestone must finish with source programs that are compiled and run through the real pipeline.

`demos/` is explicitly outside the compiler conformance contract. Files there are exploratory pressure tests and may intentionally combine unfinished syntax, package adapters, kernel facilities, unsafe contracts, or speculative semantics. They must not be used as smoke tests, parser fixtures, acceptance criteria, or examples of what the current compiler is expected to build. Compiler development will create purpose-built test programs under `tests/` and runnable examples under `examples/` instead.

## 2. First-version outcome

The first version is complete when a user can:

```text
terrane check path/to/program.trn
terrane run path/to/program.trn -- program-arguments
terrane path/to/script.trn -- program-arguments
terrane build path/to/program.trn
terrane rust path/to/program.trn
```

and the toolchain can compile and run a small but nontrivial command-line program using:

- a namespace declaration;
- namespace-local bindings and functions;
- core scalar values;
- quoted, tail, and indented block strings;
- arithmetic, comparisons, and Boolean conditions;
- explicit semicolon calls, member invocation, and dot-objects passed as ordinary argument values;
- positional and named arguments, including optional parameters;
- `if`/`else`, `while`, collection and three-clause `for`, and `return`;
- the exact version-one default prelude and standard output facility;
- deterministic generated Rust and a Cargo project;
- source-oriented lexer, parser, resolver, type, and backend diagnostics.

That list is the **first runnable outcome**, reached at milestone 6, not the boundary of version one. Version one as now specified also requires structured errors, the callable-family and descriptor models, collections and iteration, classes and interfaces, ownership and resources, callable contracts and reflection, async with structured concurrency, and the standard facilities in milestones 20 through 26. Milestones 7 onward deliver those.

Version one still does not need universal dynamic values, source-declared generics, general pattern matching, multiple class inheritance, generators, labels and `goto`, hot-code replacement, `no_std`, embedded targets, or kernel targets. Syntax for deferred features may be recognized only when doing so enables a precise “not supported in this compiler version” diagnostic; it must never be accepted and lowered incorrectly.

### Bundled text composition and ordered branching

The following completed language changes are bundled rather than assigned a new numbered milestone:

- Pairwise, left-associated string `+` composition, preserving numeric subexpressions.
- Structural `.to-string;` display shared by composition, printing, `.concat`, and `.join`, including normal renderer error propagation.
- Original-input multi-search `.replace;` with paired or broadcast replacements and typed length-mismatch errors.
- Ordered selector and predicate `switch` statements with no fallthrough.

The canonical contracts live in the manual's [operators](../manual/reference/records/language/expressions/operators.yaml),
[display](../manual/reference/records/language/text/display.yaml), [transformation](../manual/reference/records/language/text/transformation.yaml),
and [branching](../manual/reference/records/language/control-flow/branching-and-loops.yaml) records.
Executable evidence includes `string-display-composition`, `string-display-boundaries`,
`string-display-generic`, `string-display-imported`, `text-families`, `switch-statements`, and
`switch-boundaries` under `tests/conformance/run/`. The switch scoreboard entry therefore records
an explicit null milestone rather than retroactively attributing this bundle to milestone 4.

### Ordered sequential collection pipelines

This explicitly approved language extension is bundled with the collection/compiler
work rather than retroactively assigned to a numbered milestone. Its scoreboard
entry therefore has `milestone: null`.

- **Capability:** `with pipeline-sequential` selects an ordered, fused
  `filter`/`map`/`take`/`collect` initializer over lists and list references.
  The typed modifier identity selects compiler-owned operations; ordinary fluent
  methods retain normal lookup and semantics. Parallel/SIMD strategies and general
  iterable sources are outside this capability.
- **Exit criterion:** source and stage operands evaluate once in written order;
  callbacks short-circuit at each take limit; borrowing, native Copy, required
  value copies, callback state isolation and throwing effects remain correct.
  Valid source produces readable warning-free Rust with one traversal, no
  intermediate collections and one output vector; invalid stages, types and
  declaration targets fail in source terms. Repeated callable operands share a
  setup lifetime and cannot move a carrier still borrowed by another stage.
- **Evidence:** `sequential-pipeline` and `sequential-pipeline-native-copy` run
  cases, the `sequential-pipeline-*` rejection cases, generated Rust at the
  `value-protocols`/`native-lifetimes` suite roots, and the latest committed
  workspace run in `docs/published/scoreboards/tests/runs.yaml`. Canonical syntax, ownership and
  current limits live in the manual's
  [collection contract](../manual/reference/records/language/collections.yaml#sequential-pipelines)
  and [lowering contract](../manual/reference/records/internals/proof-guided-lowering.yaml#sequential-pipelines).

## 3. Delivery principles

1. **Tests define implemented behavior.** The design draft informs the implementation, but an executable conformance case is required before a feature is considered supported.
2. **No dependency on `demos/`.** CI must neither compile nor parse files from `demos/` unless a future, explicitly named demo-specific job is introduced.
3. **Vertical slices before breadth.** Establish `source -> Rust -> Cargo -> executable` early, then expand the language through end-to-end slices.
4. **One semantic path.** `check`, `run`, `build`, and `rust` — and `test` when delivered — share the same frontend and semantic pipeline. Commands must not grow separate parsers or validators.
5. **No silent repair.** Invalid Terrane is rejected at its source span. The compiler must not reinterpret failed syntax as a nearby construct merely to continue.
6. **Deterministic output.** The same source, compiler version, target, and declared inputs produce byte-identical generated source and manifests.
7. **Readable lowering.** Generated Rust is a public debugging surface, not opaque compiler debris.
8. **Narrow runtime.** Statically known fixed-width scalars and functions lower directly to Rust types and calls where Rust preserves the complete Terrane contract; core `int` uses the narrowest exact representation required by its adaptive semantics. The first compiler must not introduce a universal boxed `Value` as a shortcut.
9. **Standard facilities are written in Terrane.** The Rust core stays deliberately minimal. Document formats, networking protocols, compression framing, date and time arithmetic, paths, CLI parsing, logging, and application testing are Terrane packages over that core, not Rust support crates. A Rust support crate is permanently opaque to the compiler, so implementing a facility in Rust forecloses inlining, specialisation, and whole-program analysis for it forever; it also loses the readable Terrane frames the diagnostics contract requires. The boundary runs per layer rather than per facility: Rust owns the layer that is a syscall or ABI boundary, carries a guarantee the optimiser would destroy, is a large audited security-critical implementation, or is generated data — and a language-visible facility uses that minimum layer from ordinary Terrane source. Every layer implemented in Rust must state which justification applies. “Performance” alone is insufficient without a measurement proving the Terrane implementation cannot lower equivalently.

### Build reuse and semantic work boundaries

Terrane currently composes dependency sources into the consumer before namespace,
projection, and semantic analysis. A dependency still receives full frontend
checking even if the consumer calls none of its functions. Consumer-local
compilation and test-tier caches reuse exact results; neither is a checked
library artifact that can be shared across consumers.

A candidate separate-compilation boundary is a package-owned checked interface
and body artifact. It would need stable declaration identities, canonical
inferred types, effects and ownership contracts, dependency interface
fingerprints, and proof that consumer-selected Rust projection and build
profiles agree with the artifact. Rebind source provenance at composition:
numeric source IDs belong to the consumer graph. Keep graph-wide namespace,
global initialization and native ABI reconciliation at that boundary. Prove
reuse with two independent consumers and exercise changes to a library body,
an exported contract, a transitive dependency, and a local Rust dependency.
Do not treat skipping analysis of unreferenced bodies as a substitute for
validating the owning package.

Code-emission reachability is a separate concern. The support sidecar contains
selected runtime slices, bundled source and projected Rust bindings; ordinary
Terrane library code is normally emitted with application modules. Pruning
generated items needs roots for callable values, dynamic dispatch, globals,
reflection, test entrypoints and opaque Rust. A Cargo `include!` sidecar is
still part of the same Rust crate, not a separate compilation or reuse boundary.

Executable lowering reconciles reachability across source, bundled and
native-support functions after semantic checking. It retains entrypoints,
test dispatch, non-function items and linked or expansion-sensitive
definitions as roots. It does not prune library artifacts, source-debug
builds, or builds with opaque Rust. An optional trusted `TERRANE_DEMAND_CACHE`
directory shares exact generated-token summaries across CLI consumers.
These entries are disposable and do not replace frontend analysis. Moving the
boundary earlier requires resolved declaration edges and the facts that
selected them; equal Rust identifier spelling is not source identity.
Rust consumers that append code after lowering must request retained
definitions through `CompilerOptions::retain_rust_definitions`, as the
conformance harness does for dependency-panic tests.

Runtime bundle selection and Cargo dependency binding precede this pass.
For example, an unused async function may still bring in Tokio even if the
function itself is pruned. Reducing that overhead requires reachability-aware
runtime requirements, including support for roots such as destructors and
global initialization; the post-lowering pass alone does not establish them.

## 4. Proposed repository layout

```text
compiler/
  Cargo.toml
  crates/
    terrane-cli/
      Cargo.toml
      src/
        main.rs
    terrane-compiler/
      Cargo.toml
      src/
        diagnostics.rs
        source.rs
        lexer.rs
        tokens.rs
        syntax.rs
        parser.rs
        ast.rs
        names.rs
        resolver.rs
        types.rs
        semantics.rs
        lower.rs
        rust_names.rs
        rust_emit.rs
        cargo.rs
        source_map.rs
        prelude/
      tests/
        unit/
        conformance/
          accept/
          reject/
          parse/
          resolve/
          lower/
          run/
        fixtures/
examples/
  hello.trn
  word-count.trn
  build-report.trn
```

The first compiler and its CLI should be implemented in Rust. This gives the project one distributable executable, exhaustive phase models, direct integration with Cargo diagnostics and any support crates, and no later frontend rewrite boundary.

Use mature Rust parsing tooling rather than treating Rust as a requirement to hand-write every frontend component. Chumsky is a strong initial candidate: it supports separate character and token parsers, token-associated spans, recursive combinators, Pratt expression parsing, rich errors, and recovery. Prototype Terrane's hardest lexical and grammatical boundaries with it before freezing the parser architecture. Keep Terrane tokens, syntax nodes, spans, and diagnostics compiler-owned so replacing or selectively bypassing the parsing library would not change the language model.

Do not create a general runtime crate before an implemented feature requires one. Core `int` is the first such feature: introduce a small support crate with its first semantic/lowering slice for adaptive exact integers and their normative failures. Keep other statically known values on direct Rust lowering and add support only for behavior that generated code cannot express cleanly.

## 5. Test corpus design

### 5.1 Fixture contract

Each conformance case is a directory or manifest entry containing only the artifacts relevant to its assertion:

```terrane
case.trn     # single-source input
package.toml    # optional package manifest for multi-source cases
case.toml       # phase/status, entrypoint/arguments, canonical-Rust, interactive run controls
stdin.txt       # optional exact input
stdout.txt      # optional exact output
stderr.txt      # optional exact diagnostic or uncaught source-runtime error
exit-code.txt   # optional exact exit code; defaults to zero for accepted runs
parse.json      # optional normalized syntax shape
resolve.json    # optional symbol-resolution facts
lower.rs        # optional canonical generated Rust
```

`package.toml` is the authored package contract exercised by milestone 3; `case.toml` remains
test-harness metadata and points to it when present. An accepted case may set
`canonical-rust = true` once its untouched lowering is known to match the bundled formatter; the
conformance runner then compiles that case with canonical validation enabled so later formatting
regressions fail at their source. Runtime cases may set `hold-stdin-until-stdout = true` to release
stdin after the first output line, or `signals = "INT,TERM"` to wait for that readiness line and then
send the named host signals to the child in order. Absence means no canonical-format claim, not that
noncanonical output is expected. Runtime-failure fixtures must provide both `stderr.txt` and
`exit-code.txt`.

Golden files must be reviewed output, not snapshots accepted blindly. Unstable data such as temporary paths is normalized by the test harness before comparison.

### 5.2 Test layers

- **Lexer unit tests:** tokens, trivia, indentation transitions, spans, UTF-8 boundaries, comments, strings, identifier/operator attachment, and malformed input.
- **Parser conformance tests:** accepted and rejected syntax plus compact normalized trees.
- **Resolver tests:** namespace paths, root/parent anchors, ordinary versus object-form lookup, scopes, duplicate names, and unresolved names.
- **Semantic tests:** type compatibility, call binding, control-flow validity, definite return, and unsupported-feature diagnostics.
- **Lowering goldens:** readable Rust for small constructs, including exact source identity comments or map entries where applicable.
- **Corpus scale:** expect hundreds or thousands of minimal snippets, each isolating one lowering decision and comparing canonical Rust byte for byte.
- **Compile tests:** batch independent accepted snippets into deterministic generated crates for `cargo check`; compile cases individually when crate structure, linking, or diagnostics are part of the contract.
- **Run tests:** purpose-built Terrane programs execute and produce exact output and exit status.
- **CLI integration tests:** command arguments, exit codes, output locations, and diagnostic behavior.
- **Differential invariants:** `check` and `build` accept or reject the same source; `rust` uses the same semantic model; formatting or comments do not alter runtime behavior.

### 5.3 Initial real programs

Create these incrementally rather than borrowing from `demos/`:

1. **hello:** import/bind output, define `main`, print exact text.
2. **build-report:** kebab-case bindings, typed integers and strings, receiver-based string joining, named arguments, and output. Because fixed-width names are `/core/types` descriptor objects rather than prelude bindings, the authored file either uses `int` or writes the explicit descriptor import and ordinary binding for each width it names.
3. **fizz-buzz:** arithmetic, comparisons, `if`/`else`, a loop, function calls, and return.
4. **word-count:** command-line arguments, string iteration or splitting, a standard collection, mutation, and deterministic formatted output. Add only after milestone 4 selects and implements an explicit grapheme/scalar/byte iteration contract and a collection subset whose mutation preserves version-one value semantics.
5. **multi-file greeting:** two namespaces, explicit object import, ordinary binding, and deterministic module lowering.

Each program becomes a permanent end-to-end regression test. Examples should demonstrate only released behavior and must build in CI.

## 6. Architecture contracts to freeze early

### 6.1 Source and spans

- Assign every source file a stable file ID within a compilation.
- Store byte offsets as the canonical span representation and derive line/column lazily.
- Preserve trivia in the lossless syntax layer even if the semantic AST discards it.
- A diagnostic owns a primary span, message, stable diagnostic code, optional labels, notes, and help.

### 6.2 Syntax model

Use three layers:

1. immutable token stream with trivia and indentation tokens;
2. lossless concrete syntax tree for formatting/tooling;
3. compact semantic AST with source spans for resolution and lowering.

The parser must recover at statement and dedent boundaries so one error does not turn a file into noise, but recovered nodes may never reach lowering as valid constructs.

### 6.3 Names

- Preserve exact Terrane spelling as symbol identity.
- Maintain ordinary names and object-form names as distinct lookup views.
- Encode Rust identifiers with one deterministic, injective algorithm shared by declarations, references, source maps, and tests.
- Never normalize punctuation away: `foo+bar`, `foobar`, and `fooplusbar` remain distinct.

### 6.4 Semantic model

Every resolved expression records:

- source span and stable node ID;
- resolved symbol or builtin operation;
- static type or finite dynamic alternatives;
- value category needed by lowering;
- selected call target and argument binding;
- control-flow facts relevant to reachability and returns.

The first version may reject a dynamic construct whose finite representation cannot yet be proven. It must explain that limitation rather than emit a universal runtime representation silently.

### 6.5 Backend boundary

Lower the semantic model to a small Rust-oriented IR before rendering text. The IR should represent modules, items, blocks, expressions, types, calls, and source associations without containing formatting decisions. Rust emission then becomes deterministic pretty-printing rather than semantic analysis embedded in string concatenation.

## 7. Active milestone roadmap

This section contains only work that remains required by the settled version-one design. For a partially delivered milestone, its heading and exit criterion have been rewritten around the unfinished capability rather than repeating already implemented work. Requirements superseded by later language decisions are called out and excluded. Completely delivered milestones and completed portions of split milestones are retained in Appendix A.


### Milestone 31.1 — Scalable Rust binding synthesis and generated host integration

**Status:** partially delivered. The bounded capabilities identified below are implemented; the
remaining requirements in this milestone are planned work, not currently supported syntax.

**Outcome:** adding an ordinary new package through `[rust-dependencies]` on the pinned Rust
language/toolchain must not require a package-specific compiler change, handwritten Rust adapter,
AI-assisted generation, or prior catalog entry. Automatically compose Terrane-generated Rust with
the package's public native API, retaining its type and ownership obligations until the exact
composition is checked. Package authors need not have anticipated Terrane.

Iced, Godot and SQLx are mandatory regression witnesses, not the scope or definition of success.
The deliverable is an ecosystem-scale deterministic analysis and binding-synthesis facility in
the core Terrane CLI, together with the source-language expressiveness needed to use it.

#### Scope, evidence, and reconciliation

This milestone is the implementation home for
[Iced's projection gaps](../projects/gui-test/docs/projection-gap.md),
[S1](dump/adapt-crate.md#132-s1--separate-spec-first-iteratorstreamsink-extension), and
[H1](dump/adapt-crate.md#133-h1--separate-typed-host-registration-program).
The earlier automatic-binding plan remains architectural background; its completed M0–M8
extraction and adapter-retirement work must not be repeated. S1 and H1 remain separate
specification gates inside this milestone, not competing binding engines.

| Requirement and witness | Shared work owner | Distinct acceptance obligation |
| --- | --- | --- |
| Iced `BootFn`, `UpdateFn`, higher-ranked `ViewFn` | Contextual constraints and callback generation | Concrete state/message/theme/renderer selection and a view result tied to each state borrow |
| Iced lifetime-bearing `Element`, widgets, fluent builders and terminal `run` | Scoped native composition and demanded member graph | Nested widget construction and application execution without escaping open intermediates |
| S1 consuming iterator/stream/sink projection | Scoped ownership plus native protocol mapping | Incremental non-Clone items, polling/backpressure, failure and cancellation-safe release |
| H1 Godot declarations, macros and entrypoint | Typed host profiles and generated registration | Host loads and calls Terrane-defined classes, methods, properties and lifecycle bodies |
| Repeated package integration maintenance | One binding contract, declarative profiles, proof and cache lifecycle | Unknown/private packages work locally; reviewed metadata is portable and reusable |

Preserve existing concrete callback, destination-selected generic, expression-local chain,
public-reexport, trait-implementation, `Future`/`IntoFuture`, and exact-graph oracle machinery.
Existing projected async `next`/`send`/`close` patterns are useful building blocks, not proof of
arbitrary Rust `Iterator`, `Stream`, or `Sink` support. Byte/text streams are not generic item
streams. Godot public API discovery already works; generating host declarations is the remaining
different problem. Do not count discovery, a compiling native probe, or a collected list as
completion of these source-language capabilities.

#### First deliverable: compiler-backed projection gap census

**Status:** complete on `feature/projection-gap-census`; the architectural decision gate remains
open and no downstream representation choice is implied.


Measure the breadth and causes of ordinary package incompatibility before deciding the scale of
architectural change. Build a small assessment tool on the existing native survey and compiler
projection machinery, not a parallel implementation of projection rules. First establish what
existing survey output already provides; add only the missing compiler admission, explanation
and source-use evidence. This deliverable does not depend on implementing the proposed shared IR.

Accept a declarative package list with pinned versions, features, targets and reproducible Cargo
graphs. Begin with a manageable cross-domain sample of common real packages, including Iced,
then add independently selected packages. The package list and batch runner belong to the
separate compatibility infrastructure; reusable analysis/reporting hooks belong to the compiler
and core CLI. Keep broad builds outside ordinary compiler tests and run without AI.

For each public operation or type, retain canonical identity, public access paths, native shape,
source location and the current compiler's actual result. Separate discovered/projectable surface,
admitted concrete use, deferred generic/contextual obligations, unsupported capability, invalid
test use, missing metadata, environment failure, resource-limited unproven results and engine
defects. Deduplicate reexports while retaining their paths. Do not count every unspecialized
generic signature as unsupported, omit declined items, or call a package usable from import
success alone.

Use two evidence levels: broad static surface assessment, followed by small representative
Terrane consumer programs for important deferred or composition-sensitive APIs. Generate concrete
probes only where selections are justified by available evidence; otherwise report the missing
usage context rather than guessing. The census cannot prove all possible generic uses. Preserve
denominators, configuration coverage and which operations were actually exercised.

Group failures by structural cause and dependency, not package name or raw diagnostic count.
Report both affected public surface and blocked representative workflows: one missing callback/
region capability can prevent a large widget surface from being used. Trace a sample from each
major cluster through admission and lowering, and retain minimal reproducers for engine defects.
Export machine-readable reports plus a concise ranked summary of capability gaps, confidence
and unclassified results.

Treat Godot's unsafe extension entrypoint, registration macros and host lifecycle as an explicitly
separate host-integration cohort. Its ordinary API still participates in the ordinary projection
census. A reviewed reusable Rust host-support surface is a legitimate candidate for H1 and must
not, by itself, be treated as evidence that ordinary projection needs a redesign. Decide its
packaging/generation boundary separately; application behavior must remain Terrane.

The first decision gate consumes the census and representative-use evidence. Determine whether
the dominant failures are a small number of missing composable capabilities, inconsistent
representations across existing stages, or genuinely exceptional host contracts. If focused
generic extensions suffice, choose them. If duplicated models prevent clean composition,
justify consolidation with specific traces. Revise and approve the downstream implementation
scope on that evidence rather than assuming a rewrite or assuming the last gaps are already known.
Deliver the runnable assessment workflow, pinned corpus, reproducible report and recommended
next work units before committing to a new core representation.

**Delivered evidence (2026-09-24):**

- `terrane projection-census` composes shared native discovery with the compiler's real projection
  resolver and emits native identity, public paths, package-relative source locations, signatures,
  exact compiler results, explanations and structural classifications in machine-readable form.
  It directly surveys exact resolved closure owners, parent enum members and pinned `core`/`std`
  evidence for external public declarations while retaining admission through the original facade;
  unresolved and ambiguous owners remain explicit report evidence.
- `compatibility/projection-census/packages.yaml` pins 17 configurations across the proposed three
  priority bands without adding them to compiler dependencies or test corpora.
  `tools/run-projection-census.py` retains exact graph workspaces and full reports only under
  ignored `target/projection-census/`; the reviewed portable summary is
  `compatibility/projection-census/baseline-linux-x86-64.json`.
- All 17 Linux x86-64 configurations completed. Thirty-nine additional closure-owner surveys,
  parent-enum recovery, 16 requested pinned-`core` definitions and three pinned-`std` summaries
  reduce selected public paths with missing metadata from 132 to zero. This recovers, for example,
  `axum::body::HttpBody` from `http-body@1.1.0`, Iced's externally owned enum variants, libc's C
  primitive aliases, and Tokio's IO reexports. The report retains separate denominators of 9,921
  discovered declarations, 4,586 projected operations and 11,497 declined operations; it does not
  turn those unlike units into a usability percentage. The four intentionally difficult
  low-priority packages account for 8,604 of 9,017 unsupported declarations, so system/runtime
  volume is kept separate from ordinary-package conclusions.
- Ordinary package compilation now persists the complete resolved Rust graph in
  `terrane-dependencies.lock`. Projection can privately inject a unique exact recursive owner from
  that graph without creating a Terrane import root or widening features. Across the census, 21
  private edges remove 266 of 272 recursive-owner declines and add 242 projected operations.
  The remaining six Iced operations refer to a crate root with two locked `bitflags` versions and
  remain declined rather than selecting an identity heuristically.
- Representative source evidence admits a concrete Strsim call through checking and lowering and
  reproduces Iced's direct `application` decline at the unresolved `BootFn` callback context.
  The maintained-Rust GUI remains explicitly context-only rather than being counted as direct
  admission evidence.
  `terrane-projection.generated.trn` materializes the otherwise ephemeral projection at
  `.trn/terrane-projection.generated.trn` under each package root. `terrane-dependencies.lock`
  remains at package root as the tracked exact dependency graph. The ignored
  `.trn/projection-cache.json` stores disposable local projection cache/history. The generated
  inventory orders currently required unavailable declarations and the required-admitted index
  first, active projected Terrane source second, and unreachable unavailable declarations last.
  Report comments retain every exact decline, demand site, partial function/callback contract,
  and transitive requirement. Deterministic `Generated source unit` markers delimit
  one-namespace units even when projected namespaces are cyclic. The renderer screens
  candidate members for syntax; package analysis does not validate the assembled
  report before publication. Semantic checking consumes published typed declarations.
  Authored files retain `S2002`; the generated-container rule is not a general
  multi-namespace language change. Native identity and Terrane source naming are separate:
  canonical public re-exports and repeated observations of one exact Rust type share one readable
  Terrane nominal declaration. A unique closed generic therefore uses its constructor name, while
  actual collisions first gain deterministic path-derived qualifiers and use a short digest only
  when those qualifiers still collide. Closed numeric specializations of one Rust type constructor
  likewise share one public declaration: `Point<f32>`, `Point<u32>`, and `iced::Point` appear as
  `Point`, while exact native arguments and provider paths remain compiler-owned semantic metadata
  used for member selection and generic Rust lowering. Universal panic translation is implicit and
  omitted from generated declarations; fallible projections publish the admitted Terrane
  error in their `throws` clause, or `dependency-error` when only the generic channel is
  supported. The same bound is checked when a projected function is passed as a callable
  argument. Other generic shapes retain distinct internal identities until
  equivalent correlation is proven. Admitted nominal classes contain the union of methods,
  associated constants, and enum constructors whose rendered declarations are syntax-valid
  Terrane source, independently of current imports. Associated constants render as
  `constant` and are selected with `Type::CONSTANT`. Rustdoc determines visibility and
  type; missing value text is recovered from the Cargo-resolved source file through a
  per-projection parsed-file cache. Exactly translatable literal, tuple, array, and arithmetic
  expressions become Terrane initializers. Other constants remain compiler-backed and lower
  directly to their canonical Rust associated-constant paths. Projection parses each candidate
  declaration before admitting it to the generated unit; admitted members whose
  rendering is not yet syntax-valid remain inert comments with the exact parser rejection.
  Unsupported public members remain inert comments inside the owning class with native path,
  recoverable signature, and exact decline, while their complete records remain in the unavailable
  section.
  Recoverable unavailable non-generic structs, enums, aliases, and traits additionally receive active
  class or interface skeletons under their public `/deps/<package>` namespace. Parameterized native
  traits retain their generic/lifetime template only in inventory metadata and emit no misleading
  parameterless Terrane interface. Unexpressed native obligations do not turn a decline into success.
  Successfully admitted named Rust structs with complete public fields expose those fields directly.
  Owned structs lower construction to native Rust literals. Lifetime-parameterized structs are
  admitted only with complete owned string, optional-string, slice, optional-slice, and copy-field
  recipes; lowering stores owned values and reconstructs the exact temporary native view around
  shared-borrowed or consuming calls. Private, stripped, tuple, non-exhaustive, mutable-borrowed,
  and borrowed-result shapes remain opaque or unavailable rather than gaining inferred ownership.
  Representable value-style `impl Trait` inputs remain caller-selected synthetic generics with
  their complete canonical Rust bounds. Call analysis infers an exact Rust witness from the written
  Terrane argument, substitutes related generics, and batch-proves the full bound conjunction
  through the existing projection oracle. Successful calls lower directly to the native operation;
  failed or unknown proof is `T0119`. This admits Iced `Border::rounded`, `Border::color`,
  `Border::width`, and the analogous `Radius` methods without selecting one `Into<T>` implementation
  during projection or adding Iced-specific compiler behavior.
  Rust modules are structural namespace segments rather than projected value declarations or
  unavailable API members, so a module and value may share one public path segment. Value imports
  select the value declaration while nested `/deps` traversal retains the module. Opaque chain-owner
  identity includes retained witness bounds, and generated import closure follows the producer's
  exact projected owner rather than the first owner sharing a native base path. Output aliases are
  expanded before `Option`/`Result` classification, including `Result<(), E>` terminal methods.
  Producer-selected return-position `impl Trait` results retain an owned opaque witness recursively
  inside their named outer type, including every canonical trait bound and associated-type equality.
  Such values are expression-local chain state: a terminal member must consume or close the chain in
  the same expression. Lowering omits generated aliases and explicit signatures containing the
  witness, emits the producer/member calls directly, and lets Rust infer the hidden concrete type.
  Binding, returning, capturing, collecting, or suspending the intermediate remains unavailable.
  Direct `Fn`, `FnMut`, and `FnOnce` callback inputs may retain open generic types recursively in
  callback parameters and exact results. Parameterized native adapter-trait inputs inspect blanket
  implementations whose generic `Self` has one parenthesized callable bound. Projection substitutes
  the adapter's trait arguments, rejects recipes whose callable parameters remain open, follows a
  generic native future to its exact `Output`, retains every implementation-local result bound, and
  requires one unique recipe. A clone-required `FnOnce` adapter projects a reusable Terrane function
  so independently cloned native handlers remain callable. Call analysis jointly infers callback
  parameters and result from the written callable and ordinary arguments, then proves the complete
  substituted result-bound conjunction. Lowering passes a fresh concrete Rust closure rather than
  Terrane's reusable `Arc<dyn Fn...>` representation. This generically admits callable adapter
  traits such as Axum's zero-argument `Handler`, while leaving extractor-bearing recipes open until
  their input types have an exact Terrane representation. Omitted Rust generic defaults are expanded
  before projected nominal identity is selected, and static calls on instantiated owners use
  turbofish syntax.
  Every native declaration referenced by a required partial contract is marked required recursively
  by stable Rustdoc identity: unavailable
  dependencies move into the required section with the requiring contract, while admitted
  dependencies appear in a required-admitted index. A demanded residual still fails at application
  source and points to the generated artifact; subsequent builds replace demand annotations.
- `compatibility/projection-census/findings.md` records representative traces, confidence limits,
  cohort interpretation and recommended next work. The census selected compiler-owned native
  conversion metadata rather than a second binding engine: source types remain ordinary Terrane
  values while exact Rust identity, specialization, borrowing, and field conversion remain hidden
  lowering contracts.
- Higher-ranked callback recipes now retain two terminal paths. The preferred owned-result path
  proves one external `for<'a> Owned: Into<Terminal<'a, ...>>` conversion. When the callback
  itself must return a lifetime-bearing producer result, projection admits that producer only as
  an invocation-scoped semantic value selected by the exact callback use; semantics rejects
  ordinary storage, and lowering emits a statically typed callback adapter carrying the invocation
  lifetime, correlated native parameters, owned captures, and external terminal conversion.
  Package-independent executable evidence covers direct and captured exact callbacks without
  source lifetime syntax, erased result storage, dynamic dispatch, or `'static` promotion.
  Receiver-tied outputs, mutable borrowed descriptors, and consuming collection protocols remain
  explicit subsequent capability gaps.


#### Architectural simplification gate

Increase capability by simplifying the integration model, not by accumulating special cases.
Repeated failure on ordinary APIs is a reason to challenge the abstraction itself. Extending
every existing mechanism until the examples pass is not sufficient; moving those mechanisms
into a catalog of package recipes is not simplification.

After the projection census, and before committing to additional machinery:

1. Trace working and failing compositions through discovery, admission, specialization, proof
   and lowering. Establish which decisions and native facts are duplicated.
2. Identify where eager convenience conversion or closed representations lose usable native
   relationships, and where parallel inference/admission paths can disagree.
3. Prototype a smaller faithful native-composition path against difficult combinations of
   borrowing, generics, callbacks and ownership, including unrelated-package witnesses.
4. Compare capability, correctness, diagnostics and maintenance structure with the current path.
   Decide what Terrane must understand to preserve source semantics and what it can retain as
   an obligation for Rust rather than reconstructing approximately.
5. Select the architecture from that evidence, revise the downstream work breakdown, then
   migrate callers and delete superseded paths rather than retaining a second binding engine.

The target is fewer authoritative representations and independent decisions with broader native
composition. Reuse code where it serves that target; replacing the current approach is explicitly
allowed. The mechanisms below are requirements and candidate design directions, not a mandate
to preserve today's internal architecture.

Exit evidence must name mechanisms consolidated or removed, show the same path handling
previously failing combinations, and account for new complexity introduced. Line count alone
is not evidence. Do not weaken ownership, effects, safety, diagnostics or existing supported
behavior to make the implementation appear smaller.

#### Candidate core: shared package semantic interface IR

Evaluate a versioned semantic interface IR as a leading candidate for the common representation,
not as a predetermined additional abstraction. It would describe a package's public contract once
so the compiler, language server, debugger and other tools consume consistent identities and facts.
Its success criterion is replacing duplicated discovery, projection models and interpretation,
not adding a serialization layer over several disagreeing implementations.

Model canonical item identity and public paths; types, fields and enum variants; functions,
constructors and methods with receiver modes; traits/interfaces, implementations and associated
items; generic/const parameters and constraints; callback signatures, invocation modes and lifetime
binders; ownership, borrowing, async and native error contracts; visibility, documentation and
source provenance; and feature/target conditions. Retain structural relationships and unresolved
obligations rather than reducing contracts to display strings or currently admitted signatures.
Separate extracted facts, derived facts, reviewed external assumptions and unknown information.
The IR must not invent effects, retention guarantees or host invariants absent from its evidence.

Distinguish three connected layers with stable identity links:

- **Package interface graph:** configuration-specific native contracts, including open generic
  APIs, independent of one application's selections or today's projection coverage.
- **Contextual binding/proof graph:** selected source-visible names and representations, concrete
  substitutions, region/conversion decisions, admission or decline reasons, and exact proof
  evidence for a particular Terrane demand.
- **Build/debug provenance:** the mapping from those identities and selected bindings to emitted
  Rust, monomorphized symbols, source locations, native debug information and runtime layouts.
  Static package metadata alone cannot establish runtime layout, optimized variable availability
  or a safe debugger evaluation.

Use these layers to give the compiler one semantic input, the language server accurate
completions/signatures/navigation and contextual availability explanations, and the debugger
consistent source/native identities and proved representation mappings. Tools may render
different views, but must not independently re-infer compatibility or falsely advertise deferred
items as usable. Incremental editor queries must not require rebuilding an entire package graph.

The connecting contract must support access **through Terrane and lowering from Terrane**, not
merely describe Rust APIs. Evaluate an authoritative typed binding contract linking native
interface facts to source-visible operations and their checked realization:

- what source code can name: types, constructors, members, traits and callbacks;
- what each operation means: receiver authority, argument passing, moves, borrows, result
  relationships, effects and selected conversions;
- what remains to be established: generic selections, lifetime relationships and native trait
  obligations;
- how an admitted use lowers: the exact native item, selected representations and calling form;
- how tools explain it: source identity, contextual signatures, availability, diagnostics and
  generated/native provenance.

The intended flow is native interface facts to Terrane binding contract to checked source use
to Rust lowering. The language server presents the contract, semantic analysis checks its use,
and lowering realizes that same checked contract rather than independently rediscovering what
the call means. Debugging follows its identities and representation mappings into the artifact.
Describe typed operations and obligations with compiler-owned lowering rules, not arbitrary
Rust templates. This is the operational role of the contextual binding/proof graph above, not
an additional competing IR or a subsystem coordinating several incompatible models.

Investigate whether the missing ingredient is an authoritative connection between existing
discovery, source expressibility, admission and emission rather than more individual projection
features. Treat this as a hypothesis to test against the implementation, not an established
diagnosis. At the architectural gate, trace every representative exposed operation through one
binding identity, one explicit set of obligations and one checked lowering decision; account for
any subsystem that reconstructs them. Consolidate the substantial existing machinery around
that contract where the evidence supports it.

Keep the logical schema separate from its YAML/JSON transport and indexed in-memory form.
Require exact configuration/provenance keys, explicit schema compatibility, bounded validation,
deterministic normalization and incremental invalidation. Reuse existing canonical identities,
native analysis artifacts and compiler/debug provenance where sound. Package documents from the
external infrastructure should encode this shared contract rather than a separate metadata model.
An IR records constraints and proof results; it is not another approximate Rust trait solver.

At the simplification gate, prototype one difficult generic/borrowed callback API through
extraction, source binding and proof, language-server presentation, and build/debug identity
mapping using the same graph. Include unresolved and rejected usage, not only a successful call.
Compare the resulting architecture with improving existing representations directly; identify
which representations, translators and independent decisions can actually be removed. Adopt,
revise or reject the candidate on that evidence before freezing its schema.

#### Governing contract: native composition before convenience projection

Both sides compile as Rust. Preserve native types, generic/associated constraints, moves, borrows,
callable families and trait obligations through the generated composition instead of requiring
every API to fit an eagerly closed Terrane convenience type. Rust checks that exact composition;
Terrane checks faithful source lowering and guarantees not established by Rust. Compilation
proves static compatibility, not arbitrary behavior or external unsafe invariants.

Provide faithful native composition and ergonomic convenience projection as two views of the
same binding plan. An unavailable convenience conversion must not hide a usable native operation.
A newly selected ordinary package must support representative use without a compiler patch merely
for exposing generic, borrowing or async Rust APIs. Do not require familiar API naming, eager
List conversion, Clone, a synthetic close operation, or a package recipe. Report real runtime/
system dependencies separately from language support.

Necessary analysis time, specialization, support artifacts and justified runtime representation
cost are acceptable. Establish correct coverage before optimization; a cheap heuristic decline
is not preferable to a sound buildable integration. This permits neither hidden copies nor changes
to ownership, lifetime or observable semantics. Explicitly justified allocation or dynamic dispatch
may implement an approved source contract; zero-cost lowering is not an admission requirement.

Freeze a pinned-Rust capability matrix, not a list of successful packages. Cover public data and
enum operations; moves and receiver modes; generics and const parameters; traits, coherence,
associated types and GATs; impl/dyn Trait and dispatch; closures, higher-ranked and dependent
lifetimes; borrowing/pinning; futures, iterators/streams; cfg/features, generated public APIs,
macros and unsafe boundaries. Each cell needs a source representation, exact proof mechanism,
composition constraints and explicit supported or exceptional boundary. Missing ordinary
expressiveness is milestone work, not a permanent package-profile escape.

#### Source-language expressiveness is in scope

Review and extend Terrane syntax/semantics where necessary for explicit generic/associated
selections, native trait implementations, payload-bearing native enums, consuming move-only
operations, scoped shared/mutable native borrows, and region-dependent callable results.
Consider a general scoped native-composition construct instead of repeated expression-pattern
exceptions. These must be typed Terrane operations, not embedded Rust strings.

Specify which obligations Terrane checks and which it defers to the pinned Rust compiler; carry
source spans through generated constraints and translate native failures into actionable source
diagnostics. An approximate duplicate trait solver must not veto an exact provable composition.
Approve syntax through the manual/conformance process, preserving existing source meaning but
not treating today's projection representation or absence of borrow syntax as an immutable ceiling.

#### Automated CLI and ecosystem artifact pipeline

Extend existing survey/projection machinery into a documented core-CLI workflow for analysis,
application-demand specialization, generation/proof, explanation and artifact export/import.
Ordinary builds invoke the same engine automatically. Every stage runs non-interactively with
stable machine-readable results and distinct exit categories; final command spelling is a CLI
design decision.

An infrastructure worker must be able to analyze every package version/configuration and produce
a versioned YAML or JSON document containing discovered public facts, deferred generic constraints,
coverage, proof evidence, declines and provenance. Mechanically derive ordinary package data;
do not manually author one recipe per package. Package-wide capability evidence is distinct from
proof of a particular application use. Uninstantiated generics remain deferred, and an unsupported
unrelated export must not poison usable operations.

Precompute stable native facts; finish unbounded generic instantiations and source callback/borrow
obligations locally. Key artifacts by exact graph/source, features/cfg, target, toolchain and schema,
not version alone. Declare sampled configurations rather than claiming exhaustive feature coverage
from a default build. 31 owns local analysis/export/import/proof; 32.1 owns remote distribution.

Discovery, synthesis, validation and builds require no AI. Optional AI assistance may propose a
reviewed engine change or exceptional host contract, never certify correctness or supply a build
dependency. Separate compiler proofs, reviewed external assumptions and runtime evidence.
A cache miss triggers local automated analysis, not a request for a handwritten adapter.

#### Design principle: one synthesis pipeline, two kinds of extension

There is no sound universal inference of arbitrary procedural-macro semantics or foreign ABI
invariants. The practical unification is one checked pipeline with reusable structural rules and
explicit host contracts, not a promise that JSON can make every Rust API safe:

1. Resolve the exact Cargo graph and discover canonical public items through the existing
   `terrane-rust-analysis` metadata and public-path index.
2. Retain deferred candidates, including generic, associated, callback and lifetime constraints;
   an initially open signature is not a permanently missing import.
3. Combine actual Terrane receiver/argument/callback/destination/terminal demand with optional
   validated profile facts. Solve only the demanded connected constraint graph.
4. Produce one compiler-owned binding plan with substitutions, conversion selections, borrow
   regions, ownership transfers, callback/effect contracts, cleanup and native proof obligations.
5. Prove the exact proposed calls, impls and generated host declarations against the resolved
   graph. Native proof and Terrane ownership/effect/capability checks must both succeed.
6. Lower that admitted plan, retaining source/native provenance. Semantics, lowering, LSP,
   explanations and durable locks consume the same selected facts.

Evolve the existing `ProjectedFunction`, `ProjectedType`, chain roles and per-call specialization
representations where sound; replace insufficient closed representations when the capability
matrix requires it. Avoid parallel resolvers or approximate Rust solvers. Native facts and
`Yes`/`No`/`Unknown` probes remain in `terrane-rust-analysis`; source meaning, region/escape checks,
source declarations and lowering remain in `terrane-compiler`. Generated glue is build output.

Ordinary binding rules dispatch on proven Rust shapes, never on `iced`, `godot`, or another
package name. An explicitly selected host profile may name its real macro/ABI provider: that is
a framework contract, not a secret exception in ordinary call projection. A new structural
capability may require a compiler change once; a new package using it must not.

#### A. Specification and evidence baseline

Before implementation, freeze a requirement ledger with stable shape-oriented keys, each mapped
to a source demand, native obligation, current admission/decline, owning work unit, regression
witness and removal criterion. Snapshot both public applications and their maintained Rust
boundaries. Use Iced `=0.14.0`, default features disabled, with `wgpu`, `tokio`, `wayland`, and
`x11` as the initial GUI profile; read Godot's exact version/features from its checked-in manifest
and lock rather than choosing a nearby release.

Approve source contracts in the authoritative manual and concise reference before implementing:

- region-scoped foreign values and lifetime-dependent callback results, including the distinction
  between a retained callback environment and a result borrowed only during one invocation;
- consuming iteration and native asynchronous item/sink mapping, including item/error/end states;
- typed host declarations and profile selection, with lifecycle, thread, ABI and unsafe policy.

Specify how engineers explicitly choose otherwise ambiguous state, message, associated types,
theme, renderer, host base and exported identity in Terrane. Prefer existing declarations and
written destinations; any new syntax requires the normal language review. Do not silently select
the first Rust implementation or introduce unreviewed recipe-only source syntax.

#### B. Contextual constraints, callback families, and scoped native composition

Generalize contextual closure across free, static, instance and trait calls in one path. Solve
receiver, argument, repeated generic occurrences, associated equalities, callback input/output,
written destination and terminal constraints together to a bounded fixed point. Preserve
canonical aliases, defaults and public reexports; defaults apply only where the Rust contract
allows them and cannot resolve a genuine user choice by guesswork.

Recognize callback-bearing custom traits through their actual required operations and selected
impl obligations, not only the spelling `Fn`. Distinguish an existing blanket implementation
satisfied by a generated closure from a trait requiring an emitted implementation. Generate the
minimum appropriate closure or nominal shim and prove the complete selected contract, including
supertraits, associated outputs, invocation authority and coherence constraints. Do not assume
every one-method trait is callable or forge implementations prohibited by Rust coherence.

Implemented foundation: projected blanket callable recipes may retain correlated open generics.
Compatible recipe families whose invocation/result obligations agree but whose callback parameter
shapes differ are represented as destination-selected; the supplied Terrane callable chooses the
shape. Semantics jointly unifies every callback argument and reports incompatible correlations
before Rust lowering. Axum's arity-indexed `Handler<T, S>` implementations are the executable
ecosystem witness. Exact higher-ranked native callback input types now survive specialization,
and source `ref` parameters receive invocation-local converted values.

**Resolved: mutable native-reference parameters in function-typed slots.**

Review N3 exposed native-mutating named and anonymous callables entering shared-reference function-typed storage and leaking Rust E0631. Source checking now conservatively rejects those incompatible destinations with T0140, including arguments, initial bindings, reassignment, returns, and class fields. Mutable native-reference requirements survive callable specialization; final boundary validation runs after native mutation inference.

Focused rejection witnesses cover named and anonymous function-typed arguments, conditional reassignment, initial binding, return, field initialization, and field assignment. Direct native mutation, inferred aliases, shared observers, native-selected mutable callbacks, and ordinary scalar callable behavior remain supported. This does not add mutable-reference syntax or a mutable erased function-slot ABI.

Review N4 extended the same rejection to inferred collection constructor elements, including lists, tuples, maps, unordered maps, entries, and nested constructors. Constructor validation runs after mutation inference regardless of whether a destination type was written. Shared native observers remain valid collection elements; this is not a mutable erased callable ABI.

Review N5 and M2 close existing-collection storage boundaries: collection method element/value arguments and indexed assignment reuse destination compatibility validation, rejecting incompatible native mutators with T0140 rather than leaking Rust errors or displaying identical callable types in a T0046 mismatch.


Implemented: a selected blanket callback recipe may retain an invocation-lifetime-dependent
terminal entirely in its result obligation. Call analysis jointly selects the owned Terrane callback
result and every correlated native parameter, then the projection oracle proves the complete
`for<'view> OwnedResult: Into<ScopedTerminal<'view, ...>>` contract. All owner paths inside that
higher-ranked bound are rewritten to the declared manifest alias before the proof crate is emitted.
Lowering supplies one fresh concrete closure; the native blanket implementation performs the
terminal conversion inside the invocation and is therefore the terminal export authority. The
scoped nominal never enters the Terrane value model, so binding, field storage, return, collection,
capture, and suspension of that value are impossible rather than temporarily admitted.
`projected-invocation-scoped-callback` proves direct callback use, an owned capture, an ordinary
Terrane helper call, three correlated native parameters, execution, and canonical Rust.
`projected-invocation-scoped-nominal-escape` proves that the underlying lifetime-bearing producer
remains unavailable outside that authorized callback recipe.
Implemented: expression-scoped composition also retains destination-selected existential
parameters that cannot be named independently of their producer call. Semantic bound probes do
not extract such a producer into a standalone Rust type assertion; lowering emits the complete
nested producer/consumer expression once and Rust jointly resolves hidden closure, extractor
tuple, service, renderer, and comparable parameters. Bare return-position `impl Trait` producers
may be anonymous chain roots without a fabricated foreign owner. The Axum
`from_fn(access_middleware(...)) -> Router::layer` cutover is the ecosystem witness.

For native contracts with a callable result generic under a higher-ranked conversion obligation,
retain the binder and complete input/output relationship in the selected blanket recipe. Prove one
owned callback result converts for every permitted invocation lifetime; specializing a single
lifetime or promoting it to `'static` is not sufficient. Prefer the native blanket implementation
as the terminal authority when it already owns that conversion: this preserves the analyzed
Terrane callable, recursion, helpers, captures, diagnostics, and static result type without a
second compiler representation.

Implemented for the bounded exact-result subset: projection retains invocation-scoped native inputs,
producer results, and homogeneous sequence elements. Semantic values carry the enclosing
scoped-function span as a stable region identity; each dynamic callback invocation is represented
by that same static identity because values cannot escape or cross invocations. Same-type
region-local bindings, nested projected calls, branches, and scoped child lists are legal; ordinary
storage, local lenders, aggregate escape, capture, suspension, incompatible native producer
contracts, and cross-region flow are rejected. Scoped values use ordinary move checking and are
never implicitly cloned.

The currently implemented exact-result subset is deliberately narrower than the full design above.
A named Terrane callback may return one exact lifetime-dependent native producer type per scoped
function. Semantic analysis resolves each scoped function's direct returns, local-binding aliases,
and return-forwarding edges, converges recursive components without merging nested callees into
their callers, records the resulting native `ValueType` against that function's source identity,
and attaches that typed plan to the analyzed unit. Authored calls consume that plan during semantic
type inference, including region rebinding to the caller invocation. Projected consumers compare
those concrete producer families before lowering, so a bound helper cannot hide an incompatible
native argument until rustc. Lowering consumes the same plan directly; it does not walk return
syntax or re-infer producer types. The named function is passed directly to a proven native callback
blanket, leaving terminal conversion to the native implementation and avoiding a compiler-forged
implementation of an external trait. All explicit returns from one function must currently
converge on that function's producer type.

That producer may flow through same-type local bindings, projected calls, ordinary helpers,
branches, and homogeneous scoped child lists inside one invocation. It may borrow the callback's
lender parameter but not an ordinary callback-local value. A named synchronous helper or
callback omits the result annotation when its explicit value returns or a selected callback
contract establish an exact invocation-scoped result. Ordinary owned results still require a
declared type. A final call statement is not a return. Unresolved source parameter types,
mixed native list elements, storage escape, capture, suspension, region mixing, and unauthorized
return are source errors. Distinct native return types and exact higher-ranked anonymous or
capturing callbacks remain open work.

`projected-invocation-scoped-callback` exercises the supported direct, nested, same-type branching,
helper, bound-and-wrapped return, bound helper-return forwarding, distinct nested-callee producer,
direct recursion, mutual recursion, aggregate, and defaulted-terminal paths. Focused rejection
fixtures cover nested and bound local lenders, unresolved source parameters, heterogeneous scoped
lists, restrictive native callback traits, incompatible bound projected consumers, escape,
capture, suspension, invalid reuse, and incompatible recursive graphs.
The maintained
`packages/iced-ui` renderer executes the supported projected Iced widget operations through named
callbacks. A narrow host crate still owns Iced's event-loop entrypoint, while a package-local Rust
module converts the public Terrane `View`/`Event` data-transfer objects.

Preserve independent `Fn`/`FnMut`/`FnOnce`, native `Result`, source `throws`, retention,
`Send`/`Sync`, thread affinity, and asynchronous obligations. A retained environment may be
`'static` without making each borrowed result `'static`.

Implemented for result-generic blanket recipes: the callback constructs an ordinary owned operation
graph before the native terminal conversion. `projected-invocation-scoped-callback` now exercises
projected constructors nested as arguments, multiple owned intermediates, branches that converge to
one owned `Widget`, an ordered child collection, an ordinary Terrane helper, and an owned capture.
A traced aggregate proves exact-once source-order evaluation. The selected native blanket recipe
then converts that one owned graph result into the invocation-scoped terminal.
`projected-invocation-scoped-owned-blanket-bound` rejects an owned graph result that does not
satisfy the complete higher-ranked terminal bound before Rust lowering.

The owned blanket-recipe path deliberately reuses ordinary Terrane control flow, collection
ownership, move/borrow rules, projected generic specialization, and the terminal authority
established above. It does not introduce a second scoped graph representation: its intermediate
nodes are ordinary owned values, so mixed invocation regions and escaping scoped aggregates are
structurally impossible on that path. The exact callback-result path described above separately
admits lifetime-bearing nodes under the enclosing scoped-function region and applies its region,
lender, and escape checks. No lifetime erasure, `transmute`, forced cloning, leaked allocation, or
universal boxed value.
Box only where the native public API requires it or the reviewed representation contract
explicitly justifies it.

Discover and materialize demanded widget constructors, methods and recursively reachable types
through the existing public-path machinery. Do not broadly admit every member in `iced::widget`.
Resolve demanded mutually dependent declarations as a graph with canonical identities rather
than relying on accidental generated-source order; retain precise per-member declines.

#### C. S1: consuming iteration, native streams, and sinks

Compare existing core stream and projected async endpoint contracts first. Reuse matching
operations and runtime machinery; add a distinct typed item protocol only for semantics the
existing byte/text contracts cannot express. Specify all of the following before lowering:

- consuming `Iterator`/`IntoIterator` ownership, move-only items, exhaustion, `break`, error and
  destruction; collection traversal must not clone a non-Clone element to simulate consumption;
- canonical `Stream` and `Sink` trait identities from the resolved graph, associated item/error
  closure, pinned owner lifetime, `Poll`/wake registration and executor compatibility;
- item versus end versus failure, preserving nested `Option`/`Result` order rather than
  flattening an item that is itself optional or fallible;
- sink readiness before send, backpressure, flush and close, remote closure only when supported
  by the native contract, and partial progress when failure or cancellation interrupts a send;
- early stop, cancellation, task-transfer and local-executor restrictions, receiver reborrow,
  destructor order and release of borrowed connections/resources on every exit path.

Do not infer that arbitrary `Sink` has the current boolean remote-closed outcome, that dropping
a future flushes a sink, or that asynchronous cleanup can happen in ordinary Rust `Drop`.
Connect explicit asynchronous close/finalization to Terrane's existing cancellation-scoped
runtime; do not add a hidden task, second executor, eager collection or busy polling.

Keep borrowed owners alive throughout native stream use. Distinguish a stream borrowing its
connection from an item borrowing the stream: the SQLx row-stream gate requires the former.
Specify a scoped per-item no-escape rule for supported lending items, and explicit diagnostics
for remaining unrepresentable lending/GAT shapes; never silently turn borrowed items into owned
ones. The bounded supported set must be listed in the specification, not widened by name matching.

Acceptance includes the proposed `projected-sqlx-row-stream` fixture: consume distinct rows
incrementally, stop early, observe a real failure, then demonstrate connection reuse/release.
Add independent consuming non-Clone iterator, stream and sink witnesses, including a genuinely
pending/woken producer, bounded backpressure, cancellation and exactly-once drop.

#### D. H1: typed host declarations and generated registration

Design a host-neutral declaration model for exported classes, native base selection, methods,
properties, lifecycle callbacks, extension entrypoints and supported value conversions.
Applications declare these identities and write all bodies in Terrane. The Godot profile maps
these declarations to the exact `GodotClass`, `godot_api`, `gdextension`, base-handle and
`ExtensionLibrary` contracts; it must not generate N-body simulation or rendering policy.

Validate signature and property compatibility, initialization/destruction ordering, base access,
host-owned versus Terrane-owned handles, thread affinity, reentrant callbacks and mutable
exclusivity. Define failure/panic handling at each host boundary; unwinding into an incompatible
ABI is forbidden, and a profile cannot invent a successful default return after failure.
Host registration names and duplicate exports require deterministic source diagnostics.

Keep ordinary generated application code under its existing unsafe prohibition. Before emitting
Godot registration, approve a narrow separately generated host-support crate/module boundary
whose lint policy, macro expansion, unsafe operations and safety invariants are explicitly
reviewed. Choose the containment design at the specification gate, including how typed calls
cross back to Terrane code without a dependency cycle. Metadata cannot grant arbitrary unsafe
authority or suppress compiler checks; compile-only macro acceptance cannot establish thread,
reentrancy or lifetime safety.

The real Godot gate removes `rust/godot_bridge.rs` and its manifest entry. Initialization, frame
updates, drawing and exported queries run through Terrane declarations and generic projected
operations. Migrate the bridge's current drawing loop into Terrane rather than encoding it in
the host profile. Exercise a property round trip and teardown in addition to today's method and
lifecycle witness. Preserve dynamic-library packaging and host loading through the existing
artifact pipeline.

#### E. Declarative integration profiles, not executable adapter recipes

Introduce a versioned, schema-validated normalized JSON profile format only for facts not
reliably derivable from the public native API. Separate three artifacts: discovered native facts,
authored supplemental/host contracts, and derived compiler binding/proof artifacts. A catalog
entry is not evidence that a binding has been proved.

The minimal profile contract includes:

- format and capability versions, stable profile identity and exact provider/source identity;
- supported package/version/feature/target selectors, canonical item identities and signature
  fingerprints; a compatibility range selects a candidate but never substitutes for exact proof;
- named associated-type/role selections and references to compiler-owned structural operations,
  callback/region contracts or host-declaration forms;
- for host profiles, typed macro/attribute identities and parameter schemas, entrypoint/lifecycle/
  conversion contracts, required capabilities, safety assumptions and reviewed support boundary;
- provenance, content hash, compatibility evidence and named conformance/runtime witnesses.

Use typed structural operations, not interpolated Rust strings, embedded scripts, downloadable
plugins, arbitrary command hooks or executable templates. Macro names refer only to actual
resolved dependencies; invocation still requires the ordinary build capability and containment.
A profile may supply an explicitly reviewed host invariant rustdoc cannot express, but cannot
override a contradictory signature, manufacture `Send`/`Sync`, claim a borrow is owned, or turn
an unproven call into an admission. Separate native compiler proofs from externally reviewed
host assumptions in explanations and artifacts.

Prototype the vocabulary against a shape-driven corpus across independent package families before
freezing it; Iced and Godot cannot determine the schema. Iced should need no profile where native
evidence suffices. Godot's macro contract is a legitimate explicit profile, also exercised through
unrelated host witnesses. Missing ordinary pinned-language capabilities are engine coverage defects,
not routine package onboarding. Do not conceal them in an executable recipe language.

Allow identical profiles from project-local, dependency-shipped and optionally curated central
sources. Explicit project selection pins one content hash; conflicting automatic candidates
produce an ambiguity rather than precedence-dependent semantics. Local/private packages must
work without publication, accounts, network lookup or central approval.

A central repository is an optional distribution and review mechanism for the same data, not a
runtime dependency or a resurrection of `terrane-integration-adapters`. Reuse Milestone 32.1's
artifact envelope, hash validation, vendoring/offline and distribution ownership. Milestone 31.1
owns profile semantics, local loading, pinning and generation; 32.1 owns release bundling and
remote transport. Local generation and both application gates must not wait for a hosted service.

#### F. Determinism, diagnostics, and maintenance workflow

Extend existing identities with the profile content hash, structural-rule version, demanded
source contracts, region/callback specialization and host ABI policy wherever they affect output.
Retain exact Cargo source/version/checksum or path/Git content, features, target, toolchains,
rustdoc schema and containment. Native discovery/probe caches remain distinct from contextual
source plans. Update projection schemas and locks explicitly when semantic representation changes.

Bound graph expansion and proof work; share native indexing, batch equivalent obligations and
cache exact reusable proofs. Budgets yield retryable **unproven**, never false rejection.
Keep **needs selection**, **unsupported shape**, **rejected use**, **unproven** and **engine
error** distinct. Explanations identify the demanded operation, failed obligation, relevant source
span, selected profile/provenance and whether a type choice, profile update or engine rule is
needed. Tooling exposes deferred members without falsely advertising them as admitted.

For upgrades, regenerate from the exact changed graph, compare used contracts and generated
plans, and rerun the profile's witnesses. Stale signatures or host ABI policy fail closed.
Ordinary compatible packages should need no profile edits; a reusable profile correction is
reviewed once, not copied into every application. Test unrelated-package renames and new
private/path packages so supported shapes cannot accidentally require a registry entry.

Record cold/warm indexing, proof count, cache reuse, source-edit invalidation and generated
allocation/dispatch costs on the same pinned profiles before and after each work unit. No
eager ecosystem monomorphization, repeated owner rustdoc per call, or added runtime overhead
merely to simplify the binding engine.

#### Implementation sequence and reviewable work units

1. **Census, decision and baseline (A):** deliver the compiler-backed projection gap census first.
   Use its structural clusters and representative-use evidence to choose focused extensions or
   justified consolidation at the architectural simplification gate. Then settle the shared
   representation/proof boundary, any replacement/deletion plan, and approved source/unsafe
   contracts. Reconcile the following work units with that decision before implementing them;
   neither a new IR nor broad reengineering is a prerequisite for the census.
2. **Shared contextual plan (B):** carry binder/associated/region facts through the existing
   pipeline and prove one unrelated custom callback plus higher-ranked borrowed-result witness.
3. **Scoped composition (B):** admit nested demanded builders and per-invocation result regions;
   prove escape/alias/suspension rejections and cycle-safe demanded declarations.
4. **Native iteration and protocols (C):** land consuming iteration, then incremental stream and
   sink slices, each with its own runtime and failure/cleanup proof. Share B's ownership machinery,
   but do not wait for Iced rendering or host registration.
5. **Profiles and host generation (D/E):** settle the data schema with real prototypes, implement
   deterministic local loading and validation, then generated host registration and its isolated
   safety boundary. H1's declaration design can proceed alongside B/C after A; host implementation
   consumes the shared contract rather than forking it.
6. **Iced cutover:** application state, event handling, and widget/view composition now live in
   Terrane; the maintained renderer invokes projected Iced widget operations and returns through
   the selected higher-ranked terminal conversion. Keep the remaining host crate and
   `packages/iced-ui/rust/iced_ui.rs` limited to event-loop startup and `View`/`Event` DTO
   conversion. Remove those boundaries only when projected host entrypoints and cross-package
   native DTO representation make that deletion real; do not move rendering back behind them.
7. **Godot cutover:** remove the registration bridge only after generated extension loading,
   lifecycle, drawing, exports/properties and shutdown succeed in `projects/godot-test`.
8. **Cross-package hardening:** prove metadata-independent new-package use, profile pin/replay/
   corruption/conflict behavior, upgrade invalidation, performance and all release gates below.

Each work unit lands coherent source-to-runtime evidence and an independently reviewable commit.
Do not bundle new schema semantics with unrelated extraction or formatting. Delete obsolete
projection branches and application Rust modules as their replacements pass, without aliases or
compatibility wrappers. The finite GUI protocol is not the final generic Iced API.

#### Acceptance and exit criteria

Completion requires ecosystem automation and the capability matrix, not just the named applications.
Before implementation approve corpus size/configurations, required ordinary capability cells and
explicit exceptional boundaries; do not choose coverage targets retrospectively to fit successes.
The simplification gate also requires demonstrable closeout: identify eliminated duplicate
decisions and superseded paths, justify remaining mechanisms, and show capability gains through
the selected common path rather than accumulated package-specific exceptions.


- Select real packages independently of the implementation's design witnesses, including common
  packages across several domains and a rotating held-out set not used to tune the engine.
  Pin each run's versions/features/targets for reproducibility. Representative Terrane applications
  must execute without package-specific compiler changes, authored Rust adapters, ordinary-package
  recipes or AI. No particular database client or newly invented package is a required witness.
- Test compositions of supported capabilities, not only isolated shapes. Report operation-level
  coverage with denominators, deferred obligations and infrastructure failures. Discovery alone
  does not establish usability.
- Exercise core-CLI package export/import and local demand proof with and without cached artifacts.
  Distinguish invalid use, missing selection, unsupported capability, unavailable environment,
  budget exhaustion and engine defect. Reproduce semantic results for fixed inputs; inconclusive
  proof is never promoted to incompatibility. No AI or remote service is required.

- Focused accepted/rejected conformance demonstrates generic/HRTB callbacks, region-safe nested
  composition, direct widget imports, explicit terminal selections, consuming non-Clone iteration,
  stream/sink lifecycle, and generated host declarations. Negative cases reject lifetime escape,
  invalid thread transfer, reentrant mutable aliasing, wrong associated selections and unsupported
  ABI/signature shapes before invalid generated Rust.
- `projects/gui-test` runs a native Iced application with its state, view composition and handlers
  authored in Terrane: visibly create/update/remove tasks and observe changed state and summary.
  No Rust renderer, authored inline Rust substitute, precompiled application facade, or
  package-specific convenience adapter may supply the missing behavior.
- `projects/godot-test` loads the generated extension in the real host, runs initialization,
  simulation updates and drawing, exercises exported methods and a property, and tears down
  correctly without an authored Rust registration/behavior bridge.
- SQLx and independent iterator/stream/sink programs establish incremental observation, real
  errors, early stop, readiness/backpressure, cancellation and resource release/reuse. Whole-result
  collection, sleep-only polling or compile-only native witnesses cannot satisfy this gate.
- Every new general rule has a minimal adversarial witness and unrelated-package evidence.
  A new local package with supported shapes binds with the central catalog unavailable; a local
  supported host profile generates the same reviewed result without central approval.
- Identical inputs reproduce normalized plans and generated Rust; corrupt/stale/conflicting
  profiles reject, exact pinned local artifacts replay offline, and changed source/feature/target/
  toolchain/profile inputs invalidate affected proofs. No private source is uploaded.
- Existing conformance, strict workspace Clippy and the measured workspace suite pass. Dedicated
  GUI/Godot environments record actual runtime evidence; an unavailable host is explicitly
  unavailable and blocks milestone completion, not silently counted as passed. Wider ecosystem
  survey runs stay on dedicated infrastructure rather than ordinary per-change CI.

#### Separate ecosystem compatibility infrastructure

Keep broad package testing in an independently operated CI project, outside the core compiler
test architecture and ordinary developer test loop. It consumes a pinned Terrane CLI build and
its machine-readable analysis/proof interfaces; the compiler must not contain the ecosystem
runner, package inventory, service orchestration or a dependency on that infrastructure.

Run scheduled, release-candidate and explicitly requested campaigns against common real packages
and independently selected held-out packages. Preserve a stable regression cohort while rotating
new coverage. Record the compiler revision, package locks, features, targets and test-program
versions so every failure is replayable locally through the normal CLI. Use meaningful Terrane
consumer programs, not import-only success, and separate build/runtime/environment failures from
semantic incompatibility. Report unsupported operations rather than silently removing difficult
packages from coverage.

The external harness owns large downloads/build matrices, databases and other services, graphical
hosts, platform workers, timeouts, isolation, artifact retention and compatibility dashboards.
Treat dependency builds as untrusted execution and isolate workers accordingly. Full ecosystem
campaigns must not run as part of `cargo test --workspace`, ordinary per-change conformance, or
the compiler's measured workspace suite.

When a campaign exposes a compiler defect, minimize it into a small deterministic structural
regression for the core suite where practical, while retaining the real-package case externally.
Core tests protect language/interop contracts; the external corpus measures ecosystem coverage
and catches combinations the design did not anticipate. Milestone acceptance consumes a recorded
campaign result, but everyday compiler development must not wait for that campaign.

Update the manual's package, projection, stream and host contracts, the concise specification,
integration pages, gap/removal records and language scoreboard as each capability actually lands.
Record generated-code quality and warm/cold measurements with the final evidence. Preserve
honest declines at approved exceptional boundaries; the named applications passing cannot excuse
ordinary supported Rust capabilities still requiring package-by-package compiler intervention.
New Rust language/toolchain capabilities may require engine work; new package names must not.

### Milestone 31.2 — Caught-error payloads and scalable annotation lookup

**Status:** planned. Neither capability is currently supported. Both were accepted as non-blocking
follow-ups during milestone 31.0 review: the caught-payload limitation as a language follow-up
rather than a branch change, and the linear lookups as an observation with no demonstrated defect.

**Outcome:** a typed `catch` clause can read the concrete fields of the throwable it caught, so
annotation consumers and other programs no longer carry error context through global state; and
annotation evaluation's descriptor and syntax-node lookups are measured at a large-package size
and, where the measurement justifies it, served from canonical indexes rather than repeated
whole-package scans.

#### A. Typed access to a caught throwable's concrete payload

Today every catch binding, including one bound by a typed clause, has the static type
`throwable`. In `catch tagged-error as error`, `error.message` is accepted but a field that
`tagged-error` declares beyond the interface is rejected with ``T0055 `throwable` has no instance
member``, even though the clause has already established the caught kind. The runtime envelope
retains the concrete descriptor, message/render text, cause, and source context, but not the
original source object or arbitrary payload fields. Typed payload access therefore needs safe
runtime retention and recovery as well as source typing; descriptor identity alone is not a payload.

The current matching and effect limitations also apply to grouped catches: only exact throwable class identities and the canonical `throwable` catch-all descriptor are admitted, not other interface descriptors. Rethrowing a catch binding preserves its runtime kind but statically escapes as `throwable`, even in a single-class clause. Part A must align interface matching, reachability, and effect subtraction with implementor compatibility, and preserve the established caught-kind set in rethrow inference rather than widening it to `throwable`. Grouped syntax alone does not provide these planned semantics.

The bundled consumer protocol works around this. `consumer-error` in
`/core/build/consumer` stores its declaration record in
`static origin` from its constructor, and both consumers report through `error-origin;` after
`catch consumer-error as error`. That is global mutable state with last-constructed-wins
semantics. It is correct only because each consumer handles one synchronous request per process
and never constructs a second `consumer-error` before the first is caught. Constructing an error
that is not thrown, nested handling, or any reuse in a long-lived or concurrent process would
report the wrong origin.

Deliver:

- In a clause naming a class, the binding has that class's type and exposes its public instance
  members, in addition to the envelope's `message`, `cause` and `render`. In a clause naming an
  interface, the binding exposes that interface's members. A catch-all binding remains
  `throwable`. If a clause can name several kinds, its binding is their union and member access
  follows the ordinary union and narrowing rules.
- Clause matching remains descriptor compatibility, never message text. There is no new downcast
  or unchecked-cast operator, and no source-visible way to view a caught value as a kind the
  clause did not establish.
- Rethrowing the bound value, with or without reading its fields, preserves its kind, cause chain
  and origin exactly as today.
- Settle and document whether the binding may be mutated or moved out of, consistently with
  ordinary ownership of a function-owned local, and whether a later rethrow observes such a
  mutation.
- Add safe ownership and retention of the concrete source payload before lowering reads its
  fields. Define cloning, drop, cause, and rethrow behavior; today's generated error carries
  diagnostic data, not the original object. Recover only descriptor-compatible payloads, with
  no unchecked or `unsafe` access, and avoid payload cost when clauses need only the envelope.
- Remove `static origin`, `error-origin` and the explanatory comment from the bundled
  `/core/build/consumer` source (`crates/terrane-compiler/src/core/build_consumer.trn`). Both
  reference consumers read the origin from the caught `consumer-error` itself, and their
  conformance cases still produce identical diagnostics.
- Recheck the bundled helper surface for anything shaped by the static-origin workaround,
  including `consumer-error` and `emit-error`'s declaration argument, and update its
  `tool.build-time-tools` documentation. Visibility and naming of the other helpers are
  settled when the helpers are bundled, not deferred to this milestone.

Evidence:

- Run fixtures cover:
  - concrete field access in a class clause;
  - interface-member access in an interface clause;
  - two errors of the same class constructed before either is caught, each reporting its own
    field values (the case the static workaround gets wrong);
  - nested `try` blocks;
  - a rethrow after field access that keeps the original cause chain and source context.
- Reject fixtures cover a concrete field read through a catch-all binding, and a class-only
  member read through an interface clause.
- Update `reference/records/language/errors/handling.yaml` and the concise specification.
  Review the error-handling tutorial and the annotation consumer protocol records for the
  removed workaround.

#### B. Indexed descriptor and node lookup in annotation evaluation

Annotation evaluation currently resolves by scanning:

- `descriptor()` in `semantics/annotations.rs` flattens every unit's descriptors and compares
  `identity.qualified()` against the requested identity on each call. `qualified()` formats a
  new `String` for every comparison, so a single lookup allocates once per descriptor in the
  package.
- `find_node` walks a unit's syntax tree from the root to recover a node by span. Its uses in
  `semantics/annotations.rs` cover declaration, field, payload expression and schema lookups.
  The same function is copied in `semantics/selection.rs`. A kind-and-span variant lives in
  `lowering/helpers.rs`.

Each scan is linear, so evaluating annotations across a package grows roughly with
`applications × package size`. At current fixture and package sizes this has no measured cost.
This part is gated on measurement, not on the observation:

1. Add a deterministic synthetic package generator, outside the conformance corpus, that
   produces annotation-heavy packages: many annotated classes, fields and functions spread over
   many units, with nested payload references. Measure `terrane check` at sizes at least ten
   times larger than the largest tracked annotation package, using the unified profiler from
   milestone 30.4 to attribute time to these lookups.
2. If the lookups are not a material share of check time at those sizes, record the
   measurement in this milestone's evidence and close part B without code changes.
3. Otherwise:
   - Resolve descriptors through an identity-keyed index owned by the canonical semantic package
     model, built once when the package is analysed. It must not be a parallel table maintained
     separately from the descriptors it indexes.
   - Compare structured identities, never freshly formatted strings.
   - Recover syntax nodes from identities or node references already recorded in the semantic
     contracts, or from one span index per unit. Do not re-walk from the root.
   - Consolidate the three `find_node` variants into the single canonical mechanism.

Lookup results, diagnostics and their ordering, and generated output must be byte-for-byte
unchanged. Record before-and-after timings from the same synthetic sizes with the milestone
evidence.

#### Exit criteria

- Part A's run and reject fixtures pass through the real CLI, and the reference consumers no
  longer contain static error-origin state.
- Part B is closed either by the recorded measurement showing no material cost, or by the
  indexed lookup with unchanged conformance output and recorded timings.
- The manual, concise specification and catalog are regenerated and checked, and a clean
  full-workspace run is recorded.

Excluded: exposing concrete payloads through catch-all bindings, reflective or string-based
error inspection, changes to throwable matching or propagation, and indexing beyond the
annotation and selection lookups named above.

### Milestone 31.6 — Transparent class-wide field access interception

**Status:** planned language design and implementation. The hook declarations, field-descriptor parameters and compile-time type branches shown below are illustrative proposed syntax, not currently supported Terrane. Finalize their spelling and the open contracts before implementation; do not record this capability as delivered in the language reference.

**Outcome:** a class can define one typed getter or setter hook applying to multiple or all declared instance fields. Ordinary `object.field` reads and `object.field = value` writes transparently invoke the applicable hook. This is class-wide field middleware, not merely a collection of independently authored property accessors. Fields remain statically resolved, typed and subject to ordinary visibility and receiver-authority checks; misspelled or nonexistent fields remain errors.

#### Typed field descriptors and direct target access

- Supply a canonical field descriptor identifying the field name, declaring class, declared type (including optional or union alternatives), metadata and read/write capabilities. Reuse the existing declaration/reflection model rather than introduce a parallel field registry. Declared alternatives and the incoming value's active alternative are distinct facts.
- Specialize the handler for the selected field type `T`. Compile-time descriptor inspection must permit type-specific code only in compatible branches; a runtime comparison of type names must not make otherwise ill-typed code valid. Unselected branches generate no runtime work. Do not introduce universal boxed values, per-access descriptor allocation or string-based field dispatch.
- A setter receives the actual field target as `mutable ref T` and the incoming value as a read-only `ref T`. The compiler evaluates the receiver and incoming expression exactly once, retains the selected receiver identity, and keeps the incoming value stable for the hook's invocation. Existing value/COW semantics govern a write from the incoming value; the read-only argument must not imply an unconditional clone.
- There is **no automatic assignment after the setter returns**. Writing through the supplied target reference performs the update. Returning without writing leaves the field unchanged; assigning `none` remains an ordinary optional-field write, not field removal. The target also permits observing the old value.
- Access through the supplied target reference bypasses interception for that selected access, so reading or writing it does not recursively invoke the hook. This is a capability of the supplied reference, not a blanket disabling of hooks while a handler runs. Ordinary named accesses, including accesses through `this`, retain interception and ordinary alias/exclusive-borrow checks.
- Throwing before any write leaves the field unchanged. Throwing after a write does not roll it back. Multiple explicit writes take effect in source order. These are ordinary mutation semantics, not an implicit transaction.

#### Illustrative examples

The following proposed declaration names the compiler-supplied descriptor parameter `target-field`, with proposed type `field T`, and the backing-storage reference `stored-value`. It uses `set` as a class-wide hook marker. The type and hook spellings are not settled. Reference parameters borrow implicitly at the call boundary; assignment through a mutable reference writes its referent.

```terrane
class Profile
    name string
    city string
    enabled bool

    mutable set function field-write of T;
        target-field field T, stored-value mutable ref T, incoming ref T

        if comptime target-field.value-type is string
            stored-value = incoming.trim;
        else
            stored-value = incoming

profile = instance Profile;
profile.name = '  Ada  '
profile.city = '  London  '
profile.enabled = true
print; profile.name
```

The same setter normalizes both string fields and forwards the boolean unchanged. The printed name is `Ada`. Its assignments to `stored-value` write the actual selected field without re-entering `field-write`. Removing the fallback assignment would leave non-string fields unchanged on intercepted writes; omission is meaningful, not an instruction to perform a default write.

A getter needs a separate result contract rather than pretending that an ordinary read grants mutation authority. This second illustrative hook borrows the backing target read-only and explicitly returns the outgoing value:

```terrane
class Credentials
    label string
    token string

    get function field-read of T T;
        target-field field T, stored-value ref T

        if comptime target-field.name == 'token' and target-field.value-type is string
            return '[redacted]'
        else
            return stored-value

credentials = instance Credentials;
credentials.label = 'service'
credentials.token = 'secret'
print; credentials.label
print; credentials.token
```

The reads produce `service` and `[redacted]`; the getter does not overwrite the stored token. This is an example of read transformation, not a security boundary: reflection, serialization, debugger inspection and explicit raw/native access each need their own documented policy. Returning an owned value must obey ordinary copy/ownership rules; the generic fallback is not permission to clone a noncopyable field or move it through a read-only reference.

#### Contracts to settle before implementation

- **Coverage and composition:** define all-fields default coverage, explicit selection/exclusion, inheritance and trait composition, override/conflict rules, and interaction with any future per-property accessors. Do not require a separate wrapper method per field to obtain shared policy.
- **Getter results and authority:** settle owned versus borrowed results and their provenance, noncopyable fields, optional/union refinement, and whether an explicitly mutable getter is admitted. A normal getter must not gain implicit mutation authority or manufacture a mutable reference from a read-only receiver. Do not silently snapshot every field read to accommodate interception.
- **Construction:** an uninitialized required field cannot supply `mutable ref T`. Specify a distinct initialization path or explicit hook bypass for initial construction writes, and preserve exact-once required-field initialization and incomplete-receiver restrictions. Do not silently skip an incoming initialization when a hook returns without writing. Post-construction assignment blocks must use ordinary intercepted writes in source order, with no rollback on later failure.
- **Places and aliases:** define interception boundaries for explicit references, moves, compound/read-modify-write operations, nested member/index mutation and callable-field invocation. Intercepting replacement of `object.settings` must not be advertised as intercepting all mutations beneath it. Do not turn nested writes into hidden read-copy-write operations or allow escaping raw target references to silently bypass the promised policy.
- **Effects and shared storage:** hooks participate in ordinary throwable inference and mutation checking. There is no hidden `await`. Preserve current receiver-before-RHS ordering and acquire shared mutation guards only after incoming evaluation; hooks and their direct target borrows must respect exclusive acquisition, reentry checks and bounded lifetimes. Coordinate with 31.7 without assuming a different synchronization contract.
- **Tooling and generated consumers:** expose hook declarations, field descriptors and implicit invocation sites to source intelligence, diagnostics and debugging. Decide explicitly whether reflection-driven serialization/deserialization invokes hooks; enumerating metadata or inspecting a value must not accidentally execute arbitrary user getters. Preserve secret-field handling independently of hook output.

#### Exit criteria

- Final syntax and all contracts above are documented, distinguishing stored fields, access hooks and any future computed-property surface.
- Real CLI run witnesses prove one class-wide handler covers multiple field types, type-specific normalization, unchanged targets when no write occurs, old-value inspection, getter transformation, nonrecursive direct target access, and exact-once receiver/RHS evaluation.
- Run/reject witnesses cover throwing before/after writes, visibility and mutation authority, incompatible incoming types, construction, inheritance/composition, ordinary internal accesses, noncopyable/borrowed results, optional fields, nested mutation/alias boundaries and shared-storage conflicts. Ordinary assignment compatibility is checked before interception; the hook is not an implicit arbitrary-input conversion facility.
- Inspect representative generated Rust and run the emitted programs: direct typed operations, bounded borrows, no avoidable cloning, boxing, descriptor allocation or runtime name dispatch. Update the authoritative manual, concise specification and affected tooling contracts only alongside implemented evidence.

### Milestone 31.7 — Revisit implicit shared-state synchronization semantics

**Status:** planned design review. The current checked shared-storage contract is correct
and documented. This milestone asks whether its shape is the one Terrane should keep. Do not
change shared-state semantics before the review records a decision for each item below.

`shared ref` storage is synchronized implicitly: the programmer never writes a lock. That
choice decides where atomicity boundaries fall and whether developers can see them. Four
parts of the current contract differ from what developers coming from mainstream languages
are likely to expect. Each is documented, but each should be confirmed deliberately or
changed. The manual's references `shared-deadlocks` and shared-state `advanced-boundaries`
sections are the current authority.

#### Current baseline this milestone builds on

- Shared storage lowers to `Arc<TerraneSharedCell<T>>`, with runtime-checked exclusive guards.
  Same-thread reentry fails fast with a borrow-conflict panic instead of self-waiting. Other
  threads wait normally. The cheap `T0143` check rejects obvious cases early. Loop proofs and
  transitive helper summaries were removed in favor of the runtime check and must not return
  as an expanding alias solver.
- Synchronous mutable methods hold one guard for the whole call, so they are atomic.
- Async source methods receive a cloneable shared handle (`__terrane_shared_async_*`). Each
  field access takes its own bounded guard, and no guard is held across `await`. Inherited
  dispatch reuses the same handle through `TerraneSharedProjection`. As a result, async
  read-modify-write is not atomic, even without an `await`. This is documented, and a
  synchronous mutable helper called through `this` is the recommended pattern
  (`run/shared-async-atomic-helper`).
- Static object fields are `TerraneStaticObject` slots. A call captures the object's `Arc`
  at call time, so replacing the slot mid-call does not retarget `this`, including when a
  synchronous method replaces its own slot. Static scalars remain direct shared cells.
- The default executor profile is `Threaded` (`ExecutionStrategy::Parallel`), so spawned
  tasks run concurrently on real threads.
- Cross-thread lock-order deadlocks remain possible. Deadlines do not interrupt blocking
  acquisition. Try/timed acquisition, compatible reader borrows and generic guards are not
  implemented.

#### Review scope

1. **Async atomicity granularity.** Swift actors make execution between `await` points
   atomic. Terrane's per-access guards are finer than that, and they are finer than the
   source text suggests. Evaluate:
   - keeping per-access guards, with a best-effort warning for `this.f = <expression reading
     this.f>` and similar read-then-write patterns in async methods on shared receivers;
   - segment atomicity: one guard per span of code between awaits;
   - an explicit exclusive block or method modifier.

   Segment atomicity must still release the guard before every suspension. It must also
   route nested `this` calls, including the synchronous-helper pattern, through the held
   guard instead of taking a new one. Otherwise the documented helper would start hitting the
   same-thread reentry check. Check how guard lifetimes interact with generated future frame
   size, with the handle/projection lowering, and with task migration between threads.
2. **Visibility of critical sections.** Whether code is atomic currently depends on whether
   it is in a synchronous or an async method, and nothing at the call site shows it. Decide
   whether the language should mark critical sections (for example a modifier or block), or
   whether developer tools should (for example language-server hints marking guard extent).
   Any marker must describe the lowering that actually happens, not a parallel model.
3. **Non-reentrant implicit guards.** Java's implicit monitors are reentrant; Terrane's guards
   are not, and they fail fast instead. Rust can't hand out two live `&mut` borrows of the
   same value, so reentrancy through a second alias (a static path, or another `shared ref`
   to the same object) can't simply be allowed. Calls through `this` already reuse the
   current borrow. Decide whether to keep fail-fast as the contract, and whether its
   diagnostics should name the conflicting object, path and source span. Also decide whether
   the cheap `T0143` check should cover more obvious alias forms without becoming a solver.
   Keep both the static-class self-reentry case and the synchronous self-replacement case as
   pressure cases.
4. **Parallel-by-default execution.** With a threaded default, races show up in ordinary
   programs. That is honest, but newcomers meet it earlier than they would on a
   single-threaded event loop. Decide whether the threaded default stays. Also decide whether
   to add a deliberate stress or deterministic executor mode for tests, or more prominent
   onboarding documentation. Counting-based atomicity evidence depends on genuinely parallel
   execution, so a changed default must not hide such regressions.

#### Exit criteria

- Record a decision and rationale for each of the four items in the authoritative manual
  sections and the concise specification. A decision may confirm the current contract.
- Define each justified change as a separately reviewable implementation unit, with
  acceptance criteria. Inspect the generated Rust for any change to guard placement or
  handle lowering.
- Preserve the existing evidence unless a recorded decision deliberately changes it:
  - the `shared-async-*` and `static-async-*` run cases;
  - `static-class-reentry` and the `shared-storage-reentry-*` cases;
  - two-task counting probes, compared with a synchronous-method control, on the threaded
    executor.
- Any warning or static check stays best-effort and cheap. Runtime checking remains the
  correctness backstop.

Excluded from this review: preventing lock-order deadlocks, general async transactions or
software transactional memory, deadline-interruptible acquisition, and the rest of the
advanced synchronization toolkit. This review may decide that one of these becomes its own
milestone.

### Milestone 31.8 — Efficient borrowed reads and source/native composition

**Status:** core read-preserving lowering implemented; broader capability investigation and design review remain open. Builtin observations, immediate text/byte traversal, and storage-preserving native inputs now retain borrowed places through direct calls and synchronous provided-interface facades. The `native-read-storage` and `borrowed-text-observations` core witnesses exercise storage identity, COW mutation isolation, bounded shared guards, retained-future snapshots, and source traversal replacement. Packages/projects have not been migrated as part of this core change. The remaining review scope below is not claimed complete; reducing the `rust` keyword count is not the goal.

Use the [HTTP Rust-usage audit](docs/dump/http-server-rust-usage.md) **note: this isn't in repo** as initial evidence
(G1–G13, last checked just after PR #107), not as a permanent dependency or an HTTP-specific
implementation contract. Reproduce and reduce the findings before deciding their causes.

The generated borrow-region lowering selects a native receiver place before materializing
an owned result. A synchronous chain with guard setup or a mutable intermediate
receiver has one enclosing Rust region: establish the lender, stage each needed
native producer once, and keep the region alive through the owned exit. Other
setup-free chains remain nested for joint Rust inference. Grouped fields, direct
native forwarding, borrowed scalar conversions, and typed snapshots use the same
native call and representation machinery. A guarded loan is receiver-only and
cannot escape into storage, an argument, or a suspension.

The `native-lifetimes` witnesses cover grouped fields, direct and aliased optional/fallible
text and byte results, forwarded `Cow` methods, defaulted generic snapshots, one guarded
lookup including dependency panic attribution, and `Iterator<Item = &T>::find_map`.
The guard-escape rejection is an independent conformance case. Generated source locations
return the exact Rust containing the bridge, not a separate documentation rendering.

The checked native `From` bridge uses the existing projected argument and proof
pipeline to select a concrete trait-qualified Rust operation. The native-lifetimes
witness checks both borrowed text and transfer of the original string allocation.
The reject witness distinguishes a missing `From` implementation from an `Into`-only
implementation, and the language-server protocol tests compare hover's selected
target with the exact rendered Rust.

Native `Deref` receiver discovery indexes normalized public paths once per Rustdoc
document, preserving all matching document-local IDs in traversal order. The index
only narrows lookup; receiver access still requires the existing exact Rust proofs.

#### Review scope

- Preserve read-only loans through native fields, projected receivers/arguments,
  callbacks, optional/result carriers, and bounded shared-storage guards. Investigate
  unnecessary URI/string/buffer snapshots separately from required owned outputs.
- Investigate short-circuiting byte/scalar scans without materialized collections or
  per-scalar strings, and the unsupported indexing of `string.bytes` views. Ordinary
  owned `bytes` indexing already exists.
- Review native member exposure, borrowed text terminals, native iterator/tuple loans,
  source-class/native generic contracts, and ownership-preserving `From`/`TryInto`/`Cow`
  composition.
- Check the remaining exploratory boundaries: native formatting, trait calls and static
  values, native body trait implementation, and direct finite binary-float text parsing.
  Distinguish actual gaps from overlooked existing source operations and deliberate
  native integration choices; the method-comparison rewrite is already demonstrated.

Reuse Milestone 31.1's projection/composition work rather than create a second integration
pipeline. Coordinate shared-guard lifetime work with 31.7 without conflating efficient
borrowing with changes to synchronization semantics. Do not add package-shaped compiler
helpers, duplicate upstream parsers, or weaken value semantics to eliminate a Rust block.

#### Exit criteria

- Record a disposition for each gap: existing efficient source route, justified generic
  implementation work, or an explicit retained boundary with rationale and revisit conditions.
- Define justified changes as separately reviewable units with source-level acceptance
  criteria. Preserve upstream parsing, malformed-input, ownership, and HTTP behavior.
- Prove claimed efficient alternatives through runnable source programs and explicit
  inspection of generated Rust for moves, borrows, clones, allocations, and guard lifetimes.
  Source compilation alone is not evidence of equivalent cost. Keep durable decisions and
  limitations in the appropriate manual/specification records, independent of the scratch audit.

### Milestone 31.9 — Investigate compiler-owned support dependency selection

**Status:** planned investigation. Do not change support provisioning as part of the current
split-lowering work. Establish the intended contract and implementation evidence before
deciding whether a cutover is necessary.

The compiler should automatically identify and provision the support crates needed to compile
a generated program. Investigate whether the current compiler and build integration already
provide that contract consistently, or whether callers and test infrastructure supply
dependencies independently and thereby hide missing compiler-owned dependency information.

The motivating case is `tests/conformance/check/cross-unit-object-types/lower.rs`: it references
`terrane_int_support::Int` without needing a generated `lower.support.rs`. The conformance
harness currently supplies vendored support crates through its generated Cargo manifest and
copies their sources into its build workspace. A sidecar contains generated in-crate support
code, not the implementation of every external support crate. Its absence therefore does not
prove that a program has no support-crate dependencies.

#### Investigation scope

- Trace required support dependencies from lowering through compilation results, split output,
  Cargo manifest generation, vendored source provisioning, and actual builds. Compare library
  compiler consumers, conformance, and CLI `rust`, `check`, `build`, `run`, and native testing.
- Determine whether the compiler records the exact required support-crate set, including
  application-only references, generated runtime references, and transitive dependencies.
  Distinguish automatically required compiler support from user-authored Rust dependencies.
- Check whether conformance's broad support dependency provisioning masks missing dependency
  selection or provisioning in production paths. Use the cross-unit object fixture as a
  pressure case, alongside programs needing no support crates and programs needing generated
  runtime support.
- Decide which compiler-owned representation should drive dependency selection, provisioning,
  and review metadata. Evaluate current rendered-Rust identifier detection against information
  already available during lowering; do not establish a second independent dependency table.
- Decide how generated artifacts expose required vendored crates when no support sidecar is
  needed. Preserve the distinction between external crate dependencies and generated support
  code; do not create an otherwise empty sidecar merely to assume the build is self-contained.
- Clarify what compiling an exported split Rust program requires, including Cargo metadata,
  vendored crate sources, authored modules, and offline/relocatable provisioning. Coordinate
  distribution responsibilities with milestone 32.1 rather than duplicating its scope.

#### Exit criteria

- Record the current dependency/provisioning flow and a decision on the intended compiler-owned
  contract, with observed evidence rather than assuming the conformance arrangement is correct.
- Demonstrate representative programs through real generation and Cargo compilation, including
  the integer-only case without a sidecar, a no-support case, and a runtime-support case.
- If changes are justified, define separately reviewable implementation work and acceptance
  criteria ensuring ordinary consumers automatically receive all required support dependencies,
  without relying on conformance's blanket provisioning or manually maintained crate lists.
- Update the authoritative documentation to explain the agreed artifact and dependency contract.

Excluded from this investigation: an immediate support-crate or build-system redesign, changes
to integer semantics, and unrelated projection/package distribution work.

### Milestone 31.10 — General correctness fixes

**Status:** planned. This milestone collects small, independently fixable defects in existing
contracts. They are found during review, and each is too narrow to justify its own milestone.
Each entry states the defect, the expected behaviour under the current contract, and its
evidence. Entries are delivered as separate, reviewable `fix/` branches in any order. An entry
that turns out to need a new language decision moves to its own milestone instead of growing
here.

#### A. Generic classes implementing an interface applied to their own type parameter

A generic class whose interface clause uses its own type parameter does not conform to the
applied interface:

- `class box of (T) implements (holder of T)`, then
  `stored holder of int = instance box of int; 8`, is rejected with
  ``T0002 `stored` requires `holder of int`, found `box of int` ``.
- Passing `instance box of int; 7` to a `holder of int` parameter is rejected with `T0012`.

Non-generic classes implementing an applied interface, such as
`class message-source implements (source of string)` in
`tests/conformance/run/authored-generic-interfaces`, already conform.

**Cause.** `object_types_compatible` in `semantics/types.rs` prefers an exact applied descriptor.
When none exists, it falls back to the generic declaration's contract. That contract's
`interfaces` and `base` are still written in terms of the class's type parameters, and
`same_applied_nominal` compares type arguments strictly. So `holder of T` never equals
`holder of int`, and inherited bases such as `extends base of T` never match their applied form.
The failure is conservative: such programs are rejected, never wrongly accepted. The fallback
remains correct for argument-free interfaces such as `throwable`.

Deliver:

- When conformance falls back to a generic declaration, substitute the actual identity's type
  arguments for the declaration's type parameters before comparing its interfaces. Apply the
  same substitution at each step of the `base` chain, composing substitutions across generic
  bases.
- Reuse the compiler's existing type-parameter substitution, not a parallel string or identity
  rewrite. Keep the existing precedence: an exact applied descriptor, including projected
  interfaces with specialised inherited applications, still wins before the substituted
  declaration fallback.
- Keep applied-type equality strict: `box of int` must still not conform to `holder of string`.

Evidence:

- Run fixture: a generic class implementing `holder of T`, used through:
  - a typed binding;
  - a function argument;
  - a return value;
  - a class field;
  - an interface method call on the erased value.
  Include a generic subclass `extends base of T` whose base implements `holder of T`.
- Reject fixture: `box of int` passed where `holder of string` is required.
- `rust-dependency-associated-interface` and the generic throwable fixtures keep passing
  unchanged. Generated Rust compiles, and the run fixtures execute.

#### Exit criteria

- Each delivered entry's run and reject fixtures pass through the real CLI.
- Contracts touched by an entry are reflected in the manual and concise specification where they
  were previously silent or wrong.
- A clean full-workspace run is recorded after the last entry lands.

Excluded: new language features, changes to settled contracts, and performance work. Those
belong in their own milestones.

### Milestone 31.11 — Native inline assembly

**Status:** planned. Add a relatively small, Terrane-native assembly surface so real usage can
establish demand before investing in instruction validation or a richer safety model.

Deliver:

- Require `unsafe assembly` for every assembly operation initially; provide no safe spelling.
  The acknowledgement marks an author-owned safety boundary, not a compiler guarantee about
  instruction behaviour. Keep declaration-site `unsafe function` and caller acknowledgement
  independent under the existing safety contract.
- Provide structured Terrane operands around raw instruction text, lowering directly to Rust's
  inline-assembly support rather than implementing a Terrane assembler or a runtime builder.
  Finalise the operand syntax during implementation; the discussion sketches are not a settled
  grammar.
- Support typed inputs, outputs and input/output operands, register classes and fixed registers,
  early/late output constraints, clobbers including ABI clobbers, and explicit backend-supported
  effects/options. Preserve backend restrictions rather than silently approximating them.
- Integrate operands with Terrane type, availability, ownership and mutation checking. Preserve
  direct, allocation-free lowering and exact-once operand evaluation.
- Make target requirements explicit and diagnose unsupported targets and invalid source-level
  operand combinations at their Terrane spans. Retain useful backend diagnostics and source
  mapping for instruction-level errors.
- Document that Terrane does not verify arbitrary instruction text or the truth of authored
  effect declarations. The author must uphold the backend's memory, register, stack and
  control-flow safety obligations; an option such as `no-memory` is a promise, not proof.

#### Exit criteria

- Real CLI run cases exercise register-only arithmetic, input/output operands and constrained
  registers on supported test targets; rejection cases cover missing unsafe acknowledgement,
  invalid operands and unsupported target selections.
- Inspect representative generated Rust and execute the generated programs, proving operand
  evaluation, output assignment and backend constraints survive lowering without runtime
  assembly machinery.
- Publish the implemented syntax, target limitations and author-owned safety obligations in the
  manual and concise specification, clearly separating them from compiler-checked guarantees.

Excluded: a Terrane instruction parser/validator, portable instruction abstraction, safe raw
assembly spelling, and a broad hardware-intrinsics library. Use experience from this milestone
to decide whether stronger contracts or validated safe subsets are worthwhile. A later proven-safe
subset may relax the unsafe requirement compatibly; this milestone does not promise one.

### Milestone 32 — First-version hardening and release gate

Deliver:

- complete CLI help and documented exit codes, including a stable distinct code for uncaught source-language runtime failures;
- stable build-directory and cache behavior;
- repository-local binaries under `target/` embed their Git commit and a fast fingerprint of the
  modification times of dirty Rust and Cargo inputs, then issue a convenience warning when the
  checkout has changed since that binary was built; copied and installed binaries do not inspect
  a working tree;
- interruption and subprocess cleanup;
- Windows/macOS/Linux path handling where CI is available;
- deterministic tests and generated artifacts;
- parser/lexer fuzz targets seeded from conformance cases;
- performance baselines for cold check, warm check, build, and run;
- compiler self-diagnostics for unsupported draft features;
- make backend-validation failures directly actionable: the ordinary diagnostic identifies the
  generated artifact and offers an explicit CLI rerun switch such as
  `--write-bug-report <report.md>`; that opt-in rerun writes a self-contained, human-readable
  Markdown report containing the exact invocation, compiler/toolchain/target versions, relevant
  package and dependency metadata, complete raw backend diagnostic, implicated Terrane source
  with stable file/span context, and the corresponding generated Rust with source mappings.
  Preserve both complete source forms when minimization would hide the lowering defect, format
  each with correctly labelled fenced blocks, normalize incidental machine-local paths, and
  record hashes for separately attached oversized artifacts. Never upload a report, include
  unrelated environment variables, or collect source without that explicit user action; make
  redaction and report-size limits visible rather than silently omitting diagnostic material;
- `when build` compile-time selection over the documented literal, immutable manifest/target/
  capability, Boolean/comparison, and pure-query inputs; selection occurs before ordinary
  semantic analysis, inactive branches are excluded from validation and lowering, and every
  consulted input plus selected result participates in build-cache identity;
- a release manifest listing the exact implemented language subset;
- runnable `examples/` that all compile in CI;
- no test or release command that treats `demos/` as supported source.

Exit criterion: the clean-checkout release scenario below passes on supported platforms, no
semantically accepted conformance case emits backend-invalid Rust, and the implemented-subset
document agrees with executable conformance tests. A fault-injected lowering regression must also
produce the opt-in Markdown report, and that report plus declared attachments must contain enough
Terrane and generated Rust context to reproduce and diagnose the failure without access to the
reporter's build directory.

### Milestone 32.1 — Finish projection artifact distribution

The exact artifact envelope, content hash, exact-match acceptance, cache and local-rustdoc sources, optional published lookup, resolution events, and lock provenance are complete. The remaining work turns that foundation into a release-owned, offline distribution channel.

Deliver:

- ship a release-manifest-selected bundled artifact set with the compiler and resolve it before network sources;
- add content-addressed, relocatable artifact search paths so vendored, mirrored, copied, and fetched artifacts use the same verified representation;
- pin accepted artifact hashes through compiler/release metadata and refuse corruption or substitution;
- provide a vendoring command or documented project layout plus a network-disable switch for offline and air-gapped builds;
- measure resolution outcomes and settle whether Terrane operates the published source or relies on a third party;
- use measured exact-feature misses and oracle feasibility to settle whether matching remains exact or may admit proved used-member compatibility; and
- define cache pruning and retention for artifacts superseded by a later lock.

Exit criterion: a bundled dependency builds with no nightly and no network; an uncovered dependency reports its fallback reason; corrupted or unverified artifacts are refused; a vendored tree builds with fetching disabled; and the published-source and feature-strictness decisions record the measurements that selected them.

## 8. Clean-checkout release scenario

The release pipeline must prove, from a clean checkout:

1. build the Rust compiler workspace;
2. report `terrane --version`;
3. run unit and conformance tests;
4. verify rejected fixtures and diagnostic goldens;
5. compile every accepted compile fixture with Cargo;
6. execute every run fixture and compare exact stdout, stderr, and exit code;
7. build every file under `examples/`;
8. run `terrane rust` twice for selected cases and compare generated artifacts byte-for-byte;
9. verify no test enumerated, parsed, or built anything under `demos/`;
10. record and show optimized CPU, allocation, and process-memory profiling fixtures; verify their
    exact-build attribution, metric-specific accounting, and correctly labelled flame-graph or
    timeline views; expand one source cost center into generated and native evidence;
11. package the `terrane` executable and install that artifact into a second clean environment;
12. compile and run `examples/build-report.trn` using only the installed artifact and Rust toolchain prerequisites.

## 9. Initial feature boundary

### Required in first version

- UTF-8, indentation, all three comment forms, exact spans, and legal empty blocks;
- exact ASCII-only version-one identifier character/joiner policy, spacing-sensitive operators, prefix negation, postfix `++`/`--`, and layered angle-generic rejection;
- normative §34 precedence, associativity, non-associative comparisons, call-free arguments, explicit semicolon calls, and grouping rules;
- a minimal package manifest, manifest-enumerated source units, implicit single-file package identity, namespace declarations, and the fixed version-one bootstrap module table;
- ordinary/object-form lexical lookup distinction, collision/idempotent-import rules, and structural imports unaffected by ordinary bindings;
- locals, namespace bindings, visibility, explicit `global` bindings, definite assignment, and the exact default prelude;
- core literals and static scalar types, including adaptive exact `int`, fixed-width integer contracts, `float` with its explicit `float32`/`float64` widths, the grouped integer `.coerce` family, normative arithmetic/conversion failures, and target capability diagnostics;
- functions, required, optional, and variadic parameters, positional/named arguments, calls, and return values;
- basic expressions, descriptor-object identity and `.type`, type-membership predicates, assignment, shifts, bitwise operators, and specified evaluation order; ordinary values remain identity-less and `===` is rejected;
- `if`/`else`, `while`, collection and three-clause `for`, `break`, `continue`, and `return`;
- grapheme-defined default string length with capability diagnostics, explicit string views, and the `trim`, `contains`, and `find` families;
- deterministic Rust lowering, a compiler-bundled integer support component usable offline, Cargo build/run, source maps, and diagnostics;
- abstract category descriptors and declared conformance, replacing enumerated category predicates;
- the general callable-family model: member families, bound methods, callable signatures, and typed member availability on one call-checking path;
- structured errors with `throw`/`try`/`catch`/`finally`, catchable core errors, and deterministic uncaught rendering;
- the named bounded-arithmetic families with their policy children and named result types;
- `bytes` as a real value type, explicit encoding objects, and typed decode failures;
- the iterator protocol with `iteration-step of Item`, and list, map, set, tuple, range, and entry under `/core/collections`;
- function values, closures, and storable bound method families;
- classes, single inheritance, nominal interfaces, structural protocols, traits, `construct`, and deterministic drop;
- ownership: semantic value assignment, linear resources, non-owning `ref`, owning `shared ref`, explicit `move`, and the drop pipeline;
- orthogonal throwable and async callable contracts, with inferred suspension, receiver-mutation, concrete `unsafe rust`, and foreign-transition facts plus profile-governed reflection retention;
- async with `await`, task objects, the structured-concurrency scope, cooperative cancellation, and scope-propagated deadlines;
- byte and text stream protocols, process standard streams, files, paths, and race-resistant filesystem traversal;
- environment, arguments, the schema-driven CLI parser, and `exit-status`;
- date/time with monotonic timers, deadlines, and tickers;
- the document-value model with JSON, safe YAML, descriptor-driven mapping, and parsed URLs;
- secure and pseudo-random sources, hex and base64 codecs, digests and MACs, UUIDs, and bounded compression;
- networking addresses, DNS, TCP and UDP resources, and validated TLS;
- structured logging over profile sinks;
- LLDB-backed source debugging and one unified compiler-attributed profiler for native CPU,
  allocation/retention, and process-memory evidence over exact build provenance;
- direct Rust dependency declaration with a locked Cargo graph, the `reqwest::blocking` slice, and resolution-aware editor integration.

### Explicitly deferred

- source-declared generics and general pattern matching;
- multiple class inheritance and implicit signature overloading or multimethods;
- generators and `yield`;
- labels and `goto`;
- user-replaceable core structural constructs, including `function`;
- a truncating (C/Rust-style) signed integer division and remainder family alongside the specified default contract;
- additional package-defined declaration-realization operations and package-defined type constructors; general typed `with` machinery and its compiler-defined `scoped-access` region are implemented;
- custom importers and registries beyond the locked Cargo graph version one requires;
- C ABI export and foreign-runtime adapters, including Python;
- tracing, off-CPU/wall-clock attribution, hardware-counter interpretation, memory-access
  attribution, and profiling evidence beyond the initial CPU and memory slices;
- stateful hot-code replacement and time-travel or replay;
- locale-policy-rich text APIs until deterministic policy objects are specified;
- `no_std`, embedded, firmware, and kernel compilation.

Items moved out of this list by the settled decisions — classes, interfaces, traits, ownership and `ref`/`move`, `throw`/`try`/`catch`/`finally`, float and string coercion destinations, closures, inline Rust with locked Rust dependencies, reflection, and async — are now required above and scheduled in milestones 7 through 27.

Deferral means “diagnose as unsupported,” not “leave behavior accidental.”

### Note on the deferred truncating-division family

Version one specifies exactly one signed division and remainder contract. A later version
may add an explicit truncating pair. It is deferred rather than rejected because the
compatibility case is real even though the performance case is weak.

Performance is not the justification, and this should not be reopened on intuition alone.
Signed division already costs tens of cycles, so the rounding correction is noise beside
it; where both operands are provably non-negative the two contracts agree and the
correction folds away entirely; and for a constant power-of-two divisor the specified
contract is the *cheaper* one, lowering to an arithmetic shift and a mask where truncation
needs sign correction before and after. Reopen this on a measured hot path.

Compatibility is the justification. Porting an algorithm whose reference implementation is
specified in C, Java, Go, or Rust semantics, or implementing a published spec that defines
truncation, otherwise forces a hand-written correction at every division site, which is
both noisy and easy to get wrong.

Constraints on any future design:

- name the operation for its rounding behavior, never for a backend. A "Rust division"
  spelling inherits an underspecified contract at signed minimum divided by `-1` and at a
  zero divisor, and stops being true the moment a second backend exists;
- ship the division and remainder together, because mixing rounding modes across the two
  breaks `quotient * divisor + remainder == dividend`;
- do not cross the rounding axis with the overflow-policy families. Offer truncation at the
  default failure policy only; `checked-truncating-divide` is where the naming scheme fails
  and the combination can be composed by hand;
- no capability gate is warranted. Truncation is well defined, not unsafe, so it belongs in
  the ordinary named-operation tier beside the other explicit families.

### Note on the `.coerce` object and its policy table

Milestone 4.5 establishes one compiler-owned `.coerce` family carrying `.checked`,
`.wrap`, and `.saturate` members, reached through ordinary receiver syntax:

```terrane
value.coerce; int8              # throwing default
value.coerce.checked; int8      # int8|none
value.coerce.wrap; int8
value.coerce.saturate; int8
```

Conversion and overflow policy are independent axes, so flat names make every later
policy-bearing operation family multiply the source surface. The canonical grouping
prevents that growth without pretending that the policies share a result shape.

`.coerce` is one canonical compiler-owned family, not a protocol each type implements
separately. **Which policies exist is a property of the source and destination pair, not
of the family.** Saturating an `int` into a `string` is meaningless because a string has
no range to clamp against, while saturating a `string` into an `int8` can be defined once
text parsing exists. Version one rejects `wrap` and `saturate` for an `int` destination
because the adaptive integer is unbounded. The general model is a table.

Consequences for the implementation:

- applicability is a lookup on `(source type, destination type, policy)` returning a
  result shape or a source-oriented rejection. Version one covers integer sources and
  destinations only; non-integer pairs remain deferred above;
- the check happens on the complete call, not member access, because the destination
  follows policy selection;
- rejections name both types and the policy rather than reporting an unknown member;
- `.coerce` and its policies resolve statically and erase. A bare family outside a call is
  rejected until bound-method values and closures are implemented;
- `.wrap` and `.saturate` are total, `.checked` is partial, and the bare form raises;
- arithmetic retains its distinct named overflow-policy surface because operator syntax is
  its default form; coercion has no operator spelling.

## 10. Work sequencing inside each milestone

For every language feature:

1. write at least one accepted and one plausible rejected source fixture;
2. add the smallest lexer/parser support needed;
3. add resolution and semantic rules with source diagnostics;
4. add lowering and a reviewed Rust golden where the output contract changes;
5. compile the generated crate;
6. run the source program when the feature has runtime behavior;
7. add the case to the permanent conformance suite;
8. update the implemented-feature manifest only after the end-to-end case passes.

A feature is not complete when it merely parses or emits plausible Rust.

## 11. Prototype evidence discipline

When an active milestone exposes an unresolved design choice, settle it through the smallest
accepted/rejected conformance branch before freezing the implementation contract. Record the
decision in the specification and in that milestone rather than maintaining a second implicit
backlog here.

The early prototype questions that previously occupied this section—adaptive `int`, finite dynamic
alternatives, generated module boundaries, source maps, manifests, and the initial collection
support boundary—have been resolved by completed milestones. Consolidating object protocols and
member lookup onto the descriptor model remains explicit milestone-16 work. Do not use `demos/` as
prototype evidence because their surrounding unsupported constructs confound the result.

## 12. Current implementation backlog

Section 7 is the authoritative remaining-work list. In milestone order, the open work is:

- close the real-application projection, authored Rust, binary/protocol, control-flow, ownership,
  and documentation gaps exposed by the WebSocket server experiment (milestone 30.3);
- add compiler-attributed native CPU profiling over representative optimized artifacts and the
  shared profile artifact/presentation model (milestone 30.4);
- add allocation/retention and process-memory evidence to the unified profiler (milestone 30.5);
- add general typed declaration annotations, documentation reflection, and independent CLI/serialization consumers (milestone 31.0);
- give typed `catch` bindings their concrete payload type, retire the consumer protocol's static
  error origin, and measure (then index, if justified) annotation descriptor/node lookups
  (milestone 31.2);
- add transparent class-wide field get/set hooks with typed reflection descriptors and direct mutable setter targets (milestone 31.6);
- revisit implicit shared-state synchronization: async atomicity granularity, visible critical
  sections, non-reentrant guards, and the parallel default executor (milestone 31.7);
- investigate efficient borrowed reads and source/native composition, including avoidable
  copies, text-view traversal/indexing, and the remaining HTTP audit capability gaps
  (milestone 31.8);
- investigate compiler-owned support-crate selection and provisioning across generated artifacts,
  conformance, and production build paths, including dependencies without a support sidecar
  (milestone 31.9);
- fix small defects in existing contracts collected during review, starting with generic classes
  that implement an interface applied to their own type parameter (milestone 31.10);
- add native inline assembly with mandatory unsafe acknowledgement and direct backend lowering,
  using real usage to guide any later safety-contract investment (milestone 31.11);
- complete the release hardening gate (milestone 32); and
- turn projection artifact resolution into a release-owned bundled, relocatable, and offline
  distribution channel (milestone 32.1).

The active milestone text carries the exact boundaries and exit criteria. Appendix A is historical
evidence only: a capability recorded there must not be rescheduled unless its active milestone
explicitly names unfinished work. In particular, structural *named interfaces* and compact-value
Tier 3 are not hidden backlog items. The settled language uses nominal named interfaces plus
structural protocols, and the measured Tier-3 representation experiment was intentionally declined.

## 13. Definition of done

The first-version compiler is done only when:

- its supported subset is explicit and executable;
- accepted programs are checked, lowered, compiled, and run through one pipeline;
- rejected programs fail at the correct Terrane spans with stable diagnostics;
- generated Rust and Cargo files are deterministic and readable;
- a nontrivial purpose-built CLI program builds from a clean installed compiler;
- tests cover parsing, semantics, lowering, Cargo integration, runtime behavior, and backend diagnostic projection;
- `examples/` contains only programs guaranteed to build;
- `demos/` remains clearly excluded from all support and conformance claims;
- unsupported draft features fail clearly rather than being silently miscompiled.


## Appendix A. Completed milestone record

This appendix keeps delivered milestone contracts and evidence out of the active roadmap. Full milestone records below are preserved as completed implementation history. Entries titled “Completed portion” contain only the delivered side of a milestone whose remaining work appears in section 7; superseded requirements are recorded as such rather than carried forward.

### Milestone 31.0 — General declaration annotations and documentation reflection

**Status:** complete; implementation and integration verification passed. Canonical language reference: [General declaration annotations](../manual/reference/records/language/declarations/annotations.yaml).

**Outcome:** Packages define typed immutable declaration metadata, attach it without executing decorators, and consume it through an explicit compiler consumer mechanism to validate declarations or generate ordinary Terrane/Rust code. CLI and codec consumers demonstrate independent uses of one general mechanism; HTTP remains a possible use, not a compiler subsystem or required dependency.

#### Source and metadata contract

- Annotation applications use `@[name; arguments]`, with ordinary imported-name resolution, positional arguments followed by `name = value`, and an explicit semicolon for zero arguments.
- Annotations target classes, functions/methods, parameters, and fields. Declaration applications precede the declaration; parameter applications precede the parameter, including multiline parameter lists.
- The compiler-owned annotation marker and target descriptor declare annotation types, valid targets, and repeatability. Unknown names, invalid construction, wrong targets, and disallowed duplicate applications diagnose at source.
- Annotation payload construction admits immutable compile-time data and explicitly typed descriptor/kind slots: canonical descriptors can include builtin type names, `none`, and named function declarations, but not arbitrary runtime function/type values. Arbitrary constructors, runtime state, I/O, and decorator execution are excluded.
- Source order is retained for inspection without hidden execution precedence. Metadata does not redefine visibility, name resolution, invocation authority, ownership, effects, safety, or throwable contracts.
- Annotation metadata remains separate from the deferred `with` decorative realization protocol.

#### Documentation and declaration reflection

Declaration documentation is raw `@[doc; ...]` metadata, independent of runtime code and typed annotation values. The [declaration annotations reference](../manual/reference/records/language/declarations/annotations.yaml#docs-and-metadata) owns the syntax, attachment, payload layout, and normalized text/raw source span contract.

Declaration metadata exposes canonical identity, source and origin spans, annotations and documentation, parameter names/types/defaults, fields and visibility, declared results, and existing callable contracts. `DeclarationInterface` format 1 exposes `to_json`/`from_json`, package identity, metadata fingerprint, file-ID-to-path `sources`, and declarations without source bodies. It omits bundled roots and private declarations/fields and redacts defaults for non-public or secret fields. Relevant metadata edits participate in interface fingerprints.

#### Explicit package consumers

A package configures each trusted consumer in `[consumers.<id>]` with `command`, string-array `args`, explicit canonical `declarations`, and optional `interfaces` paths to declaration-interface JSON. The compiler sends a JSON format-1 request to stdin and accepts a response on stdout containing `format`, `generated_sources` (each with `identity` and Terrane `source`), and `diagnostics` with messages and optional declaration spans. Generated identities are safe, unique, and namespaced by consumer; source text persists at `.trn/generated/<consumer>/<identity>.trn`. Diagnostics map to an available source span, report exported origin when dependency source is unavailable, or use the package fallback when the span is omitted. All returned diagnostics are reported as `S2061`; process and protocol failures use `S2060`. Input, stdout, stderr, and declaration-interface files are capped at 16 MiB. Executables are trusted tools, run synchronously in the package directory; the current contract specifies no wall-clock timeout.

Consumers run after declaration preparation but before ordinary full-package checking. Generated sources join authored sources and go through ordinary parsing, semantic checking, lowering, and compilation. This does not bypass source-language contracts or create metadata-driven runtime behavior.

1. The CLI consumer accepts standalone synchronous, safe, non-throwing, non-variadic functions returning `int`, with immutable scalar `string`/`int` parameters. Command metadata supplies name and nullable summary; parameter metadata supplies long option name and nullable help. Summary precedence is explicit consumer `--summary` (including empty string), annotation, then declaration docs.
2. The codec consumer accepts public, non-derived classes with the canonical default constructor; it supports string, bool, int, fixed-width signed/unsigned integers, and nullable scalar fields. It skips static/private/secret fields, validates integer constraints, honors defaults, and rejects unknown/inaccessible fields.

Tracked consumers are native Terrane packages at `tools/annotation-consumers/cli-consumer` and `tools/annotation-consumers/codec-consumer`, using the compiler-bundled `/core/build/consumer` helpers. After building the compiler, `sh tools/annotation-consumers/build.sh` builds their executables into `target/annotation-consumers` and installs fixture copies under `.trn/consumers`; they do not participate in building the compiler itself. Conformance `native-tools` declarations independently build/stage each required executable from source. Focused cases are under `tests/conformance/run/annotation-cli-consumer`, `annotation-codec-consumer`, `annotation-source-free`, and `declaration-annotations`; unit evidence is `crates/terrane-compiler/tests/annotations.rs`.

Libraries may also export buildable tools through `[consumer-tools]`, selected by canonical dependency identity with `[consumers.<id>].tool`. Host-native tools use the shared generated-Cargo preparation pipeline, with recursive tool actions and actual action-cycle diagnostics. Every build/editor preparation consults the consumer; the consumer owns generated-source freshness using the request's preparation state and executable identity. `/core/build/consumer/cache` provides optional consumer-owned exact-input source reuse. Trusted source-intelligence snapshots use the same declaration-first preparation with overlays and separate immutable editor-generated files; language-server semantic requests refresh preparation when external inputs change. Self-contained evidence is `crates/terrane-compiler/tests/consumer_tools.rs`; the explicit command-based reference fixtures above remain supported independently.

#### Verification

`cargo test -p terrane-compiler --test annotations` passed all 10 tests. `TERRANE_CONFORMANCE_FILTER=annotation cargo test -p terrane-compiler --test conformance` passed all 12 harness test functions, including CLI, codec, declaration, and source-free interface cases through generated Rust/Cargo. `cargo clippy --workspace --all-targets -- -D warnings` passed. The latest full-workspace timing evidence, including the checked revision and pass/failure/ignored totals, is the final `runs[]` entry in `docs/published/scoreboards/tests/runs.yaml`; refresh it with `python docs/measure-test-times.py -- --workspace` and commit the refreshed scoreboard data together. Source-free fixture `tests/conformance/run/annotation-source-free` consumes `library.interface.json` after the dependency `.trn` source is absent; its `case.toml` records the regeneration command and tracked producer source.

Arbitrary executable decorators, HTTP/OpenAPI implementation, database drivers, test-discovery migration, and the deferred `with` protocol remain outside this milestone.

This is a distinct general language capability alongside milestone 31.1's native integration work. It may reuse canonical exported metadata machinery, but must not require unrelated native-package cohorts or establish a second semantic interface model.

### Milestone 28.1 — Concrete projected interfaces and class implementations

Project a representable Rust trait as an imported Terrane interface with no new declaration kind or
conformance clause. The projection artifact records the trait's canonical identity, required and
provided methods, receiver modes, signatures, throwable/result shapes, transfer and thread
obligations, documentation, and a stable reason for every declined trait or member. Default methods
are provided interface members: always callable; overridable only when their foreign signature uses
the currently supported owned, non-`Result` shape.

`implements` admits source-declared, compiler-owned, and projected interface identities through one
descriptor rule. Conformance reads requirements from the descriptor, checks each matching class
method after type projection, permits unrelated inherent class methods, and diagnoses receiver,
signature, throwable, lifetime, and ownership mismatches at Terrane source spans. Generic methods,
higher-ranked lifetimes, unresolved associated types, required borrowed parameters, required
`Result` methods at this milestone, static requirements, and unprojectable method types remain
precise declines. Provided methods with borrowed parameters or `Result` returns remain callable
through their Rust defaults but cannot yet be overridden by a Terrane class.

For each candidate projected interface, first extend the projection oracle with an impl-shaped
question for the complete generated witness and compile it against the resolved dependency. Only
interfaces with a successful witness enter the admitted projection artifact; a failed witness
declines that interface with a stable tooling-visible reason and does not block unrelated proven
interfaces.

Lower each admitted class-interface pair to one readable `impl ForeignTrait for LocalClass` whose
methods delegate to the lowered Terrane bodies through the existing callback conversion layer.
Admit immediate concrete generic or `impl Trait` input calls only when exactly one written argument
selects the concrete class and the substituted call is independently proven. Borrowed parameters
use non-escaping Rust borrows at the foreign boundary. Rust dyn compatibility is checked only at a
boundary that actually asks for a Rust trait object. A foreign type cannot be named as the
implementor.

Trait admission is intentionally narrower than ordinary projected-method admission: only plain
`self`, `&self`, and `&mut self` receivers participate. Methods using `Box<Self>`, `Arc<Self>`,
`Pin<&mut Self>`, or another wrapped receiver decline. On the representative stack this removes
tokio's owned semaphore/notification and sleep-reset methods, `asyncbufread::consume`, and two
tower-http methods from the instance/static projection totals; the classification records that
breadth change explicitly.

Exit criterion: two deliberately dissimilar projected crates require no package-specific projector
logic; Terrane classes implement their fixed-signature traits, use the projected identities as
ordinary Terrane interface annotations, cross immediate concrete Rust bounds, call required and
provided methods, and produce deterministic warning-free canonical Rust. Focused accepts cover
non-`Clone` foreign fields propagating resource ownership without an invalid generated `Clone`.
Focused rejects cover missing methods, receiver-mode mismatches, parameter/result mismatches,
throwable mismatches, unsupported provided overrides, interface-typed generic arguments,
ambiguous generic bounds, foreign implementors, and every unsupported trait shape.
A focused oracle-failure regression proves that one failed witness declines only that candidate
interface, and every public trait or member omitted from projection has a tooling-visible reason.
Projected interface `Send`/`Sync` obligations against Terrane class fields are delivered by
milestone 28.2.

Evidence: `rust-dependency-callbacks` uses two deliberately dissimilar local witness crates. A
Terrane class implements their mutable and shared projected interfaces, calls required and
provided/default methods through interface values, passes a borrowed projected parameter, and
crosses an immediate generic bound, including a mutable member-expression argument.
`projected-interface-missing-member`, `projected-interface-receiver-mismatch`,
`projected-interface-signature-mismatch`, `projected-interface-throwable-mismatch`,
`projected-interface-provided-override-borrowed`, `projected-interface-provided-override-result`,
and `projected-generic-interface-argument` provide the matching conformance rejects. The former
`projected-generic-non-immediate-bound` decline becomes a call-site-closure acceptance witness in
milestone 30.3.

The projection artifact retains canonical trait identity, receiver authority, provided-member
metadata, and stable declines; the impl-shaped projection oracle gates interface admission with
complete witness implementations compiled against the resolved dependency graph.
### Milestone 28.2 — Owned, erased, and asynchronous dependency entry

Make projected conformance usable at framework and plugin boundaries after the registering call has
returned. An owned class passed into Rust follows ordinary Terrane copy, separation, move, resource,
reference, and lifecycle rules; the dependency-held representation owns that lineage until it is
returned or dropped. Extend argument-directed specialization to retained generic inputs, supported
`Box<dyn Trait>` inputs, and the exact generated Terrane interface wrapper when erased delegation is
coherent and oracle-proven. Other owning containers require their own projected construction path.

Milestone 28.2 also enforces projected interface `Send` and `Sync` obligations against the complete
field graph of each Terrane implementor before lowering.

Each retained method adapter is a later-entry boundary carrying only owned state. Check the actual
`'static`, `Send`, `Sync`, unwind, runtime, and destruction obligations and reject borrowed escape or
unavailable execution context. Canonical Rust `Drop` maps to Terrane `destruct` as a lifecycle
special case and shares the existing lineage-aware lowering; direct import of canonical `Drop` is
declined with source guidance, and no duplicate Rust `Drop` implementation may be emitted.

Async projected methods preserve Terrane cancellation and cleanup semantics when Rust drops their
future. Reuse the existing operation/cleanup split, allow post-drop cleanup only when its state can
be separated from any ended Rust receiver borrow, and keep an owning scope or runtime alive until
required cleanup finishes. Throwable results use the existing projected `Result` mapping; an
otherwise throwing implementation is rejected when the Rust result cannot carry the error.

Exit criterion: a controlled dependency accepts both a concrete generic implementor and a supported
boxed trait object, invokes them after registration on same-thread and `Send`/`Sync` paths, and
releases or returns their ownership with the correct one-lineage destruction behavior. Separate
async witnesses prove cancellation, nested `finally`, and destruction order for shared, mutable,
and consuming receivers. Rejections cover borrowed escape, missing lifetime/thread/runtime bounds,
incoherent erased wrappers, unavailable dyn dispatch, unrepresentable throwables, and cleanup that
cannot be separated safely.

Evidence: `rust-dependency-callbacks` retains concrete and erased generic implementations on local
and `Send + Sync` paths, preserves explicit boxed-object auto traits, maps canonical Rust `Drop`
through one Terrane destructor lineage, and has Rust poll then drop projected shared, mutable, and
consuming async futures without caller-side cleanup polling. Nested `finally` completes before
receiver destruction and generated executor shutdown drains detached cleanup.
`projected-interface-send-field` and `projected-interface-sync-field` exercise recursive, oracle-
backed field obligations. `projected-retained-bound`, `projected-drop-missing-destruct`,
`projected-async-resource-borrow`, `projected-async-runtime-context`,
`projected-async-nonsend`, `projected-dyn-declines`, `projected-box-non-interface`,
`projected-boxed-trait-result`, `projected-canonical-drop-import`, and
`projected-boxed-erased-auto-trait` cover the accepted-boundary rejection matrix.
`sync-main-later-async` preserves the small sync-main runtime path. Projection schema 40 records the
new foreign auto-trait and boxed-object evidence.

### Milestone 28.3 — Closed associated types and supertrait chains

Projected interfaces admit one associated slot when a Terrane author can close every remaining
obligation without source generics. `Interface of ConcreteType` supplies the explicit binding for
`implements`, annotations, interface dispatch, concrete generic calls, and coherent owning erased
crossings. `ConcreteType` is currently a closed boundary-representable scalar, aggregate, or
projected foreign type; source-class bindings remain deferred until they have an explicit Rust
boundary conversion contract. The applied interface has a canonical nominal identity containing
the foreign trait and concrete Terrane type. Projection retains the slot name and bounds; semantic
analysis substitutes the binding recursively through inherited method contracts, materializes its
reflected descriptor, validates the bound, and lowering emits the corresponding Rust associated
type.

Supertrait closure is admitted recursively when every member is independently projectable and
implementable. Import expansion brings the complete closure into the generated dependency source;
conformance composes inherited requirements, and lowering emits each required foreign
implementation once. Canonical `Drop` remains the lifecycle special case from milestone 28.2.
Bare applications, shape inference, source-class bindings, multiple associated slots, generic
associated types, failed bounds, unprojectable supertraits, and incoherent erased wrappers decline
before lowering.

Exit criterion: one associated-type dependency supports an explicit closed binding, Terrane
interface annotation and dispatch across two conforming classes with the same binding, concrete and
coherent erased Rust crossings, reflection, and deterministic warning-free generated Rust. A second
witness proves a complete supertrait chain. Focused rejects cover open or ambiguous application,
multiple or generic associated slots, failed associated bounds, mismatched substitution,
unprojectable supertraits, and an erased wrapper whose obligations cease to be coherent.

Evidence: `rust-dependency-associated-interface` closes `Sequence::Item` as `int`, a projected
foreign object, and `list of int`; implements and dispatches those applications through local
classes; accepts inherited conformance from a subclass; and crosses concrete, applied-interface,
and erased Rust inputs. `rust-dependency-supertrait-interface`
proves a recursive and diamond supertrait closure, including an inherited provided method, without
explicit source imports for the ancestors. `projected-associated-bare`,
`projected-associated-open-value`, `projected-associated-open-local`,
`projected-associated-mismatch`, `projected-associated-bound`,
`projected-associated-unprojectable`, `projected-associated-two-slots`,
`projected-associated-gat`, `projected-associated-erased-binding`, and
`projected-unprojectable-supertrait` cover the rejected boundary. Projection schema 45 records
structural call bindings, complete supertrait identities, final-admission bound filtering,
call-site generic templates, and validated dependency namespace overlays.
Projection schema 50 invalidates earlier caches for concrete nongeneric `Self` constructors,
input-selected static and consuming calls, structural `impl AsRef<Path>` inputs, canonical
`BoxFuture` unwrapping, concrete external-trait operations beneath their projected owners with
deterministic trait-qualified collision fallbacks, lifetime-bearing chain values confined to one
expression, and generated-module-wide canonical foreign imports.

### Milestone 28.4 — Payload enums, nested outcomes, and typed dependency failures

Projection must preserve enough shape to compose dependency protocols in Terrane rather than in
dependency-specific Rust helpers. A data-carrying Rust enum projects one nominal class with exact
unit and supported payload constructors, shared `variant-name` inspection, and consuming
`into-<Variant>` extraction. Single-field tuple payloads cross directly. Representable named-field
and multi-field tuple variants use synthesized owned payload classes, preserving named fields and
stable positional fields respectively. Construction and extraction move every field without
cloning. Stripped, borrowed, open-generic, or otherwise unrepresentable fields remain visible as
per-variant declines, and non-exhaustive inspection yields `unknown`.

The result projector must distinguish `Option<Result<T, E>>` from `Result<Option<T>, E>` even though
both expose `T|none throws E` to Terrane. Lowering preserves the native wrapper order: end/absence,
success, and failure remain three distinct outcomes. Each admitted `E` retains its canonical
projected object identity for catch dispatch and supplies display text only through the throwable
binding's explicit `message` property. Error display text is never a classifier.

Evidence requires an independent payload-enum fixture, both nested-result orders, exact typed catch
selection, Markdown's direct options/rendering boundary, and a real WebSocket scenario covering
text, binary, ping, pong, close, orderly end, and transport/protocol failure. Only helpers whose
complete behavior is replaced may be removed; Axum serving/callback bridges remain until their
separate milestone.

Implemented on `dependency-call-specialization` on 2026-09-18. Projection schema 52 records
constructible/inspectable payload enum variants, native wrapper order for nested outcomes,
canonical typed projected failures, displayability, cross-dependency payload conversions, and
native future transfer evidence. Typed failure preservation currently means canonical projected
identity plus `message`; arbitrary fields and the native Rust error value do not cross the
throwable boundary. The independent payload and nested-outcome witnesses, direct Markdown
rendering, and peer-driven WebSocket protocol scenario cover the required outcomes. The bounded
protocol witness originally constructed and sent Axum's optional-foreign-payload
`Message::Close`, observed it from the peer, and kept the close decision in Terrane.
The Markdown HTML bridge, PDF bridge, and Axum callback/server bridges have been removed.
Ordinary compiler regressions now use local `projected-document-bytes` and
`projected-websocket-protocol` witnesses, alongside `projected-into-future-output`.
The document case checks owned UTF-8 byte output and demand-limited cyclic member metadata,
not PDF rendering. The socket case exchanges real bounded short RFC 6455 frames over loopback
and covers the same enum/outcome transitions, not HTTP upgrade or Axum compatibility.
Actual library compatibility is separate native-survey/application evidence.

### Milestone 28 — Exact callable and object contracts for projected conformance

Projected Rust traits must enter Terrane through its existing object model rather than importing
Rust's vocabulary as a parallel source model. An admissible Rust trait therefore projects as a
Terrane `interface`: it has nominal identity, may be used as a type, and is satisfied explicitly
through `implements`. Terrane `trait` remains source implementation composition through `uses`, and
an unnamed structural `protocol` remains implicitly satisfied from a descriptor's operation shape.
The detailed rationale and implementation inventory remain in
`docs/dump/trait-projection.md`; this milestone family is the authoritative delivery contract.

Before emitting a foreign implementation, make those boundaries exact throughout the language and
give callable receivers the source contract that projected methods need:

- normalize the full and concise specifications, surface documents, scoreboard, and manual around
  four distinct terms: structural protocol, nominal interface, implementation-composing trait, and
  compiler-owned descriptor operation. Remove prose implying a source `protocol` declaration or a
  structural named interface; no user-declared protocol feature is added;
- support shared, mutable, and consuming invocation modes wherever a function declaration or type
  appears. Plain `function` remains the shared form; `mutable function` and `consuming function`
  state exclusive-repeatable and one-shot invocation respectively, and compose with `async` and
  `throws`;
- retain the written invocation mode separately from the exact mode inferred from the body and
  captures. Enforce it through receiver checking, capture analysis, callable compatibility,
  storage, invocation, interface conformance, trait composition, ownership, and reflection;
- normalize projected `Fn`, `FnMut`, and `FnOnce` callback contracts onto those three ordinary
  Terrane modes, removing their separate semantic multiplicity path while retaining the existing
  call-site adapters and boundary conversions; and
- make `destruct` a fixed consuming lifecycle operation without changing the established
  one-lineage destruction contract.

Exit criterion: either language specification answers the protocol/interface/trait distinction
without inference; Terrane source declares, stores, invokes, and reflects all three callable modes
without a Rust dependency; all compatibility directions, mutation and move restrictions,
use-after-consumption, async/throwable composition, and receiver modes have focused accepted and
rejected evidence; and every existing projected callback maps to the common callable model without
weakening its retention, transfer, or thread contracts.

Evidence: `callable-invocation-modes`, `mutable-async-overlap-serialization`,
`callable-mode-fields-only`, `callable-mode-throwable-composition`, and
`interface-invocation-mode-widening` exercise storage, invocation, active async separation,
serialized same-value mutable bound-method and anonymous-closure invocation, written-versus-exact
reflection, orthogonal throwable effects, defaulted interface parameters, field layout, and every
legal interface receiver-mode widening.
`callable-qualifier-order`, `static-function-invocation-mode`,
`callable-mutable-to-shared`, `callable-consuming-to-mutable`,
`shared-closure-assigns-capture`, `shared-method-calls-mutable-member`,
`mutable-closure-calls-consuming-capture`, `consuming-callable-field-reuse`, and
`consuming-callable-argument-reuse` cover syntax, authority, compatibility, and ownership
rejections. `rust-dependency-callbacks` and `projected-callback-mutable-state` retain the projected
`Fn`/`FnMut`/`FnOnce` boundary evidence.

### Milestone 26.2 — Throwable contracts for function types

Function types now accept postfix `throws T`, with the clause binding to the callable introduced by
the nearest `function` or `async function`; nested result callables consume their own clause before
an outer callable clause. The written upper bound and exact inferred escaping set remain distinct
metadata on source declarations and callable values. Omitting `throws` declares an infallible
callable type. Named functions, closures, bound methods, and inferred callable bindings retain the
exact set the compiler proves; an explicitly typed binding also retains its written storage ABI.

Callable compatibility is covariant in failure: infallible and narrower implementations satisfy a
broader destination, while broader or unrelated throwables fail at binding, argument, return,
class-field initializer, and member-assignment boundaries. Invocation through an exact callable
contributes its inferred set, while invocation through explicitly typed storage contributes its
written bound. ABI selection independently follows that written bound, so widening an exact
infallible implementation still receives a result-bearing representation without falsifying its
empty reflected escaping set. Synchronous and asynchronous callables use the same rule.

Evidence: `callable-throwable-contracts` runs exact and written-bound storage, infallible, nested,
closure, bound-method, class-method, class-field invocation and reassignment, custom throwable, and
successful and failing async paths with canonical generated Rust and reflection output.
`callable-throwable-broad-to-narrow`, `callable-throwable-argument-broad-to-narrow`,
`callable-throwable-return-broad-to-narrow`, `callable-throwable-field-broad-to-narrow`,
`callable-throwable-field-assignment`, and `callable-throwable-to-unbounded` preserve source-oriented
compatibility diagnostics. The pre-existing scalar form is independently pinned by
`member-assignment-type-mismatch`, so all writable class-field assignments cross the same typed
destination boundary. `callable-throws-missing-bound`, `callable-throws-nonthrowable`, and
`callable-throws-repeated-bound` cover malformed contracts, including a dedicated repeated-bound
diagnostic.

### Milestone 17 — Complete references, provenance, and lowering

Every ordinary reference now has a compiler-owned `ReferenceProvenance` record containing its
originating owner, external-lender parameter, ordered field/element/call-result projections, and
first lifetime-ending operation. That proof flows through parentheses, reference bindings,
parameters, calls and returns, member and supported list/map/unordered-map index derivation,
borrowed collection iteration, closure captures, and async liveness. Reference-return lender
contracts are inferred from actual return flow to exactly one reference parameter and propagated
to a fixed point through calls; parameter arity never selects a lender. Local or by-value parameter
return, ambiguous lender flow, unsupported indexed borrow, owner invalidation followed by observer
use, and non-owning-to-shared promotion are rejected in source terms.

Native lowering emits a proved bounded reference as a Rust borrow. Selected lender contracts become
explicit Rust lifetimes on reference-returning functions. Field and element derivation and borrowed
list iteration preserve that borrow, so ordinary reads do not upgrade, lock, or clone the owner.
Explicit `shared ref` continues to use synchronized reference-counted ownership, with a weak
non-owning observer only when an ordinary reference intentionally observes that shared identity.
The native target rejects statically provable strong `shared ref` cycles in descriptor field graphs,
including through collection element types, while admitting acyclic shared fields. Ordinary
reference back-edges do not create ownership edges; later mutation-created cycles outside the
descriptor proof are non-collecting and must be broken explicitly.

Evidence: `references-derived-provenance` covers direct field, element, capture, returned-call-
result, and borrowed-iteration paths; `reference-return-selected-lender` proves a two-hop selected
lender and its generated Rust lifetime; `reference-group-map` covers grouped list, map, and
unordered-map element borrows; and `reference-shared-acyclic` proves an admitted acyclic shared
field. Rejection cases cover call-result and same-type owner invalidation, map mutation, by-value
parameter escape, unsupported indexing, non-owning promotion, and a descriptor-level shared cycle.
Every accepted case carries canonical generated Rust.

### Milestone 15 — Caller-supplied conversion callbacks

Bare `value.coerce; Destination, converter` now admits an otherwise undeclared pair through one
ordinary synchronous callable value with the exact source parameter and destination result.
Named functions, closures, stored bound methods, and throwing function values share the existing
typed callable ABI; the receiver and callback each evaluate once. Callback throwables participate
in the same fixed-point inference as an ordinary call, so an undeclared `wrap` function that calls
a throwing converter lowers to the raised-result ABI and its caller can catch the error.
Semantic rejection assigns distinct diagnostics to arity, policy-child use, named arguments,
non-callable values, asynchronous callbacks, source mismatch, and result mismatch.

Evidence: `coercion-callback` runs named, closure, stored-bound-method, inferred-throwing wrapper,
and single-evaluation paths with canonical generated Rust. The `coercion-callback-*` rejection
cases cover every callback boundary above, including named and non-callable arguments.

### Milestone 0 — Toolchain skeleton and executable corpus

Deliver:

- Rust workspace, `terrane` CLI executable, and compiler library;
- compiler version reporting and structured exit codes;
- isolated temporary/build directories;
- conformance harness supporting accept, reject, Rust golden, compile, and run cases;
- automatic Rust toolchain prerequisite check;
- initial `hello` accepted fixture and several rejected placeholders that fail with an explicit unsupported-stage diagnostic;
- CI commands that run compiler tests without traversing `demos/`.

End-to-end proof:

```text
terrane rust tests/conformance/run/hello/case.trn
terrane build tests/conformance/run/hello/case.trn
<generated executable>
```

At this milestone the frontend may support only the exact constructs needed by `hello`, but the source must travel through the real token, syntax, semantic, lowering, Cargo, and execution boundaries. Do not implement `hello` by source-text substitution.

Exit criterion: one purpose-built Terrane file produces a real executable and exact expected output; malformed input fails through the diagnostic framework.

Implementation note: milestone zero names the intended pipeline boundaries, but its bootstrap frontend is deliberately not yet structurally separated. Its `lex` stage records logical lines rather than tokens, import and binding forms are recognized as exact supported lines, unresolved-object detection remains parser-local, and the current resolve/lower boundaries mostly transfer fields. Milestone one therefore builds the real tokenizing lexer rather than extending a complete lexer, and later milestones make resolution and typed lowering substantive.

Follow-on executable-script support keeps this pipeline singular: a byte-zero shebang lets only an
implicit single-file package omit its authored namespace, in which case the compiler supplies an
implementation-owned identity outside the authored namespace grammar for that unit. Manifest
sources retain namespace correspondence, and every executable retains the parameterless top-level
`main` contract.
The CLI treats a bare source path as `run`, forwards its remaining arguments, and reuses ordinary
build caching. `executable-shebang-script`, `shebang-script-without-main`,
`manifest-shebang-missing-namespace`, CLI dispatch tests, and a Unix test that executes a chmodded
`#!/usr/bin/env terrane` file provide end-to-end evidence.

### Milestone 1 — Lexer and indentation correctness

Deliver:

- UTF-8 source validation with an explicitly versioned ASCII-only identifier character policy for the first compiler;
- tokens with exact spans and retained trivia;
- `NEWLINE`, `INDENT`, and `DEDENT` generation;
- blank lines and comment-only lines that do not perturb indentation;
- `#`, `//`, and `/* ... */` comments;
- quoted, tail, and indented block strings plus numeric literals;
- identifiers with operator-bearing joiners, including `<` and `>`, while a terminal joiner followed by a digits-only unit is rejected;
- comparison and shift operators using `<`, `>`, `<<`, and `>>`, with `>` and `>>` additionally opening tail and block strings in expression-start position, including after a value-bearing `return` that starts a logical statement but never after a `.return` member name or `throw`; these tokens never delimit generic arguments;
- structural punctuation and spacing-sensitive operator attachment, including `++`/`--` as declared postfix tokens;
- lexical diagnostics for mixed tab/space indentation styles, invalid characters, unterminated strings/comments, inconsistent dedents, illegal attached operators, and attached joiner-plus-digits forms such as `count-1` with a spaced-expression fix.

Required conformance boundaries include:

```terrane
ipv4/ipv6
ipv4 / ipv6
a+b
a + b
a+ b
a +b
print.concat
print .concat
count-1
-einval
list<string>
list<string>= x
value===other
```

The lexer must tokenize `value === other` and `value===other` consistently as `==` followed by structural `=`, and must tokenize `list<string>` without treating angle brackets as generic delimiters. Both angle spellings must tokenize deterministically even though they produce different trailing tokens: a bare trailing `>` where whitespace or a delimiter follows, and a single `>=` token where `=` follows immediately. Milestone 2 owns the contextual rejection and fixes for every one of these spellings.

Indentation cases must cover consistently space-indented and consistently tab-indented files, a mixture within one indentation prefix, and a style change between different code lines in one file.

Exit criterion: lexer corpus covers every token class and malformed boundary; all diagnostics point to the originating bytes and remain correct for multibyte UTF-8.

Implementation status (completed on the `indentation-lexer` capability branch):

- the shared compiler pipeline uses compiler-owned tokens, trivia, byte spans, and lexical diagnostics before the bootstrap parser;
- the lexer emits structural newline and indentation transitions, retains whitespace and all three comment forms, and decides text markers, comparisons, and shifts from the preceding token rather than from line text;
- tokens, trivia, and indentation transitions cover every source byte exactly once: a block string token spans its marker and body, and one terminator ends the statement it completes;
- only lines carrying source outside comments participate in indentation, so blank lines, comment-only lines, and multiline comment terminators never open or close a block; physical newlines and indentation inside a parenthesized continuation are non-structural until its matching `)`;
- §6.8 numeric literals, `&`/`^`/`~`, and the identifier joiner set are lexed as declared, and a malformed literal is reported across its whole run instead of splitting into a name;
- lexer contracts cover every token class, each required boundary spelling, return-position tail and block strings, all four indentation cases, and byte-accurate diagnostics including multibyte input;
- the milestone-zero logical-line parser remains only as a temporary semantic projection for the runnable hello slice; milestone 2 replaces it as the authoritative syntax parser.

Lexical diagnostics own the `L` code range and are the sole reporter of every condition listed here; the bootstrap parser keeps the `S` range for the value-level rules it still owns:

```text
L0001 invalid source character
L0002 unterminated block comment
L0003 indentation style
L0004 inconsistent dedent
L0005 joiner-introduced digit unit
L0006 invalid attached operator
L0007 malformed string literal
L0008 block string marker not final
L0009 invalid numeric literal
L0010 comment delimiter inside namespace path
L0011 whitespace around namespace separator
```

The parser now owns grammar-defined continuation and recovery decisions. Blank and comment-only lines continue to emit terminators as part of the lossless lexical contract.

### Milestone 2 — Lossless parser and formatter-ready tree

Deliver:

- namespace declarations;
- namespace-local bindings, typed bindings with and without initializers, visibility modifiers, `global`, and `constant`;
- function declarations and parameter lists;
- block statements and legal empty blocks;
- literals, names, object-form lookup, member access, calls, unary/binary expressions, assignment, grouping, and postfix `++`/`--` as an update *statement* rather than an expression, so a value-position use fails to parse;
- `if`/`else`, `while`, collection and three-clause `for`, `return`, `break`, and `continue` syntax;
- parser recovery at newline and dedent boundaries;
- normalized parse-tree serializer for goldens;
- explicit unsupported-feature nodes or diagnostics for reserved/deferred constructs, including source-declared type parameters, `===` with an explicit equality/type-identity fix, and angle-bracket generic intent in type position with a canonical `list of string` fix, recognized from both the bare trailing `>` and the `>=` spelling.

Highest-risk ambiguities must receive dedicated tests before broad grammar work:

- `print.concat` versus invalid `print .concat` adjacency;
- `.thing` versus the explicit zero-argument call `.thing;`;
- tail-string markers versus comparison and shift operators;
- operator-bearing identifiers, prefix negation, postfix `++`/`--`, and spaced operators;
- namespace `/` separators versus division, and namespace segments versus identifiers;
- call semicolon precedence, named arguments, and grouping of nested calls;
- grouping calls inside the clauses of a three-clause `for`;
- `is a` as identity against an ordinary binding versus type membership when `a` is followed by a complete type expression.

The delivered tree must also preserve sufficient type-expression structure for later resolution of core names, explicitly imported descriptor bindings, union members, constructors, and finite descriptor alternatives without treating fixed-width names as parser keywords.

Invalid adjacency and missing grouping must produce source-oriented diagnostics with valid explicit-semicolon and parenthesized-call fixes; the parser must never repair them silently.

The parser must implement the normative §34 precedence and associativity table, including non-associative comparisons, and mechanically expand the call-free-expression variant used by argument grammar rather than maintaining a second expression grammar.

Exit criterion: every first-version construct has accepted and rejected parse cases; no semantic decision is required merely to recover the intended tree shape.

Implementation status (completed on the `lossless-parser` capability branch):

- the shared `check`, `rust`, `build`, and `run` pipeline now parses authoritative lexer output through one recursive-descent parser before the temporary hello semantic projection;
- compiler-owned syntax nodes retain byte spans, token ranges, child structure, the complete token stream, and trivia, with a deterministic normalized serializer suitable for reviewed goldens;
- declarations, imports, bindings, functions, parameters, legal empty blocks, control flow, assignment clauses, names, object lookup, literals, member/index/postfix expressions, calls, grouping, and the normative unary/binary precedence ladder have dedicated tree shapes;
- the same expression parser implements call-permitted and call-free contexts, including named arguments and grouped nested calls, without a second grammar;
- type nodes preserve unions, prefix forms, constructor application, function types, and ordinary descriptor names for later semantic resolution;
- newline and dedent recovery keeps subsequent statements structurally available, while invalid member adjacency, chained comparisons, ungrouped nested calls, `===`, and angle-bracket generic intent produce source-oriented `S` diagnostics;
- focused accepted and rejected cases cover the milestone grammar, highest-risk ambiguities, structural imports, malformed declarations, recovery boundaries, and exact normalized output; the full workspace suite and a real CLI hello run verify the shared pipeline.

The temporary semantic projection below the syntax tree remains deliberately limited to the milestone-zero runnable hello program. It does not parse independently or bypass syntax diagnostics, and milestone 3 replaces it while adding package, namespace, import, and scope semantics.

Parser diagnostics own the stable `S1xxx` range:

```text
S1001 unexpected layout token             S1017 receiverless member access
S1002 malformed namespace declaration     S1018 unclosed grouped expression
S1003 missing binding name                S1019 missing expression
S1004 missing binding initializer         S1020 malformed function type
S1005 missing `function` keyword          S1021 unclosed grouped type
S1006 invalid function header content     S1022 missing type expression
S1007 malformed parameter                 S1023 missing block newline
S1008 malformed three-clause `for`        S1024 unterminated indented block
S1009 malformed collection `for`          S1025 trailing statement content
S1011 value on a value-free statement     S1026 malformed `from` import
S1012 chained non-associative test        S1027 malformed importer selection
S1013 invalid member adjacency            S1028 malformed collection target
S1014 missing member name                 S1029 invalid declaration prefix
S1015 unclosed index expression           S1030 expression after `try`
S1016 unparenthesized nested call         S1032 missing `catch as` binding
S1033 `try` without `catch`/`finally`     S1034 missing object declaration name
S1035 malformed object clause             S1036 multiple object bases
S1037 assignment in condition             S1038 missing function parameter marker
S1039 missing or repeated throwable bound  S1040 unclosed function parameter list
S1041 missing object clause name          S1090 reserved unsupported syntax
S1091 unsupported `===`                   S1092 unsupported angle generic
```

`S1010` and `S1031` are intentionally unassigned. Diagnostics whose correction is
not fully expressed by the primary message carry structured help; CLI rendering
prints that help separately from the stable code and message.

Language work must introduce its accepted and rejected cases in the same
vertical work unit as the behavior.

The type-analysis additions through milestones 15–19 reserve and register these
stable diagnostics:

```text
T0052 untyped stored-function parameter   T0061 field type has no canonical default
T0053 missing object declaration name     T0062 missing interface member
T0054 invalid object-clause target         T0063 conflicting reused trait member
T0055 unknown object member               T0064 invalid non-owning ref source
T0058 use after move                      T0065 uninferable object field type
T0059 reference used after replacement     T0066 field missing type and initializer
T0067 incompatible interface signature    T0068 escaping non-owning reference
T0070 reflection unavailable in profile     T0074 invalid task-core operation
T0071 unavailable reflected member
T0072 read-only member assignment            T0076 unconsumed task
T0073 value live across suspension           T0077 incompatible member assignment
T0078 parameterized program entrypoint      T0133 invalid constant time quantity

`T0056`, `T0057`, `T0060`, and `T0069` are intentionally unassigned.

### Milestone 3 — Namespaces, scopes, and bootstrap environment

Deliver:

- a minimal package manifest contract and loader that enumerate the complete source-unit set and select whether the default prelude is enabled;
- a single-file CLI input modeled as an implicit one-unit package with a stable package identity and the default prelude, without filename-to-namespace inference or on-demand namespace search (**superseded by milestone 4.7**, which introduces checked namespace-to-directory correspondence; on-demand search remains excluded);
- namespace tree assembled from the complete manifest-enumerated set of package source units before resolution;
- deterministic multi-file discovery and source-unit assembly order;
- exact root `/` and parent `..` anchoring;
- separate ordinary and object-form symbol tables, with lexical object-form lookup;
- namespace-local, function-local, parameter, and program-global scopes needed by the first version;
- explicit `global` handling for program-global creation/replacement and rejection of plain top-level assignment where a global operation is required;
- duplicate, shadowing, visibility/inaccessibility, unresolved-name, and same-scope object-form collision diagnostics;
- idempotent reimport of the same object-form export, with aliases required for distinct colliding exports;
- fixed bootstrap importer whose milestone-3 module table registers versioned `/core/output`, `/core/types`, `/core/errors`, and `/core/collections` namespaces as structural compiler-owned modules rather than runtime calls; milestone 3 populates the first three, including all fixed-width numeric descriptor objects under `/core/types`, while `/core/collections` remains an empty reserved namespace until the iterator protocol and collections ship in milestones 13 and 14;
- the initial milestone default bindings, superseded by the current contract in which every `/core/types` descriptor is implicit construct vocabulary and the seven ordinary prelude bindings are `print`, `task-scope`, and the five encoding objects;
- import resolution that does not create an ordinary binding automatically, and proof that an ordinary binding named `import` cannot alter structural import syntax or importer selection.

Defer custom importer execution and package acquisition. The initial bootstrap environment may resolve compiler-owned modules from a fixed, versioned table.

Exit criterion: a purpose-built manifest-enumerated multi-file test proves manifest loading, complete source-unit assembly, implicit single-file package identity, symmetric namespace declaration/import resolution, explicit object-to-ordinary binding, lexical object-form lookup, collision and idempotent-reimport rules, prelude enablement and disablement, `global` versus namespace-local assignment, visibility, shadowing, root/parent lookup, and structural import independence from ordinary bindings.

Implemented evidence: package input now uses the authored `package.toml` contract and
deterministically loads its complete enumerated source set before analysis. The shared
semantic pass assembles symmetric namespace declarations, resolves exact root and parent
imports, keeps ordinary and object-form namespaces separate, and records lexical scopes
for parameters, local bindings, assignments, and function-local imports. Import discovery walks the
complete syntax tree, so selective and namespace-wide imports at every lexical depth load bundled
core packages and contribute their capability requirements without widening lexical scope. Its
fixed bootstrap table and exact default prelude are versioned compiler-owned data. Every
`/core/types` descriptor also resolves as an implicit construct independently of prelude selection.
`import /namespace` binds all public function-body objects in source order. It checks the full visible
lookup chain, including enclosing lexical scopes, namespace parents, globals, `/core/types`, and the
prelude, and reports `W4004` before shadowing a different object. A top-level declaration in the
importing namespace always retains its name; a conflicting namespace-wide object is skipped with
`W4004`. Namespace-wide imports otherwise replace one another in normalized relative source-path
order, with the warning attributed to an earlier import binding when that binding is invalidated.
Identical reimports remain idempotent, unsupported public namespace variables are diagnosed
deterministically, and `/deps/*` stays selective until dependency projection supports namespace-wide
imports. Selective import collisions remain `S2011`, and an alias established before a
namespace-wide import retains the earlier object.
Focused accepted and rejected cases cover explicit and namespace-wide binding, declaration
precedence, deterministic cross-file replacement and diagnostic attribution, complete root and
lexical visible-chain warnings, imported core-package replacement, alias preservation, nested import
loading and capability enforcement, visibility, selective collision rules, idempotent reimports,
`global` assignment, legal namespace-local shadowing of program globals, unresolved references,
and ordinary bindings named `import`; manifest-driven multi-source contract tests exercise package
assembly and cross-unit resolution. Semantic phases report the first failure in
deterministic package and source order because subsequent resolution failures can depend
on declarations or imports that the first failure prevented from assembling; manifest
loading instead accumulates its independently discoverable diagnostics.

Semantic diagnostics own the stable `S2xxx` range:

```text
S2001 package or manifest load failure       S2014 retired; do not reuse
S2002 invalid namespace declaration count    S2015 missing package `main`
S2003 anchored namespace declaration         S2016 multiple package `main` functions
S2004 declaration without a name             S2017 compiler-owned namespace declaration
S2005 duplicate namespace declaration        S2018 invalid source identifier
S2006 malformed import                       S2019 reserved namespace segment
S2007 namespace path above root              S2020 namespace-directory mismatch
S2008 import without a name                  S2021 invalid namespace replacement
S2009 unresolved imported name               S2022 constant reassignment
S2010 inaccessible imported name             S2023 initializer self-reference
S2011 import collision                       S2024 namespace initialization cycle
S2012 duplicate lexical binding              S2025 public namespace variable
S2013 unresolved source name                 S2026 namespace-variable confinement
S2027 undeclared Rust dependency             S2029 projected member absent or declined
S2028 Rust dependency projection failure     S2030 retired; do not reuse
S2031 projected member removed by version change
S2032 forbidden capability import
S2033 unsupported namespace-wide dependency import
```

Retired codes remain unavailable so a stable code never acquires a second meaning.

Terrane source warnings own the stable `W4xxx` range:

```text
W4001 initialized local binding is never read
W4002 initial or later store cannot reach a read before definite replacement
W4003 duplicate semantic union arm
W4004 namespace-wide import shadows, replaces, or is skipped for a different visible object
W4005 authored top-level function is never referenced
W4006 underscore-prefixed binding marked intentionally unused is read
```

Warnings are non-blocking diagnostics. Their codes have the same stability rule as error
codes: retired warning codes remain unavailable and are never reassigned.

`W4005` is an explicit higher-noise lint rather than a normal compiler warning. Ordinary
compilation remains silent for unreferenced authored functions; `--lint-unused-functions` requests
the package-wide reference inventory when it is useful. This avoids treating public package
surface, callbacks, or staged functions as routine problems.

### Milestone 4 — Types, calls, and control-flow semantics

Deliver:

- direct native lowering types for `bool`, fixed-width signed and unsigned integers through 128 bits, `float`, the explicit widths `float32` and `float64`, `string`, and `none`, where the Rust representation preserves the complete Terrane contract;
- core `int` as an exact signed integer with adaptive `i64`, `i128`, and arbitrary-precision tiers, including normalization to the smallest exact tier;
- the initial integer support component and lowering hooks for checked tier promotion, exact wide operations, normalization, and capability rejection where arbitrary-precision promotion is unavailable;
- explicit `/core/types` resolution for fixed-width descriptor objects: programs import dot-object descriptors and bind ordinary type names, while the exact default prelude remains unchanged;
- typed literals and inferred local bindings, with destination-range checking applied to every compile-time constant expression and signed fixed-width minima accepted without first rejecting their positive magnitude;
- typed parameters, optional parameters with defaults, and return contracts;
- initialized and uninitialized typed bindings, with definite-assignment analysis rejecting reads before assignment across control flow;
- assignment compatibility without implicit cross-type coercion;
- explicit throwing integer coercion plus checked, wrapping, and saturating policies for `int` and fixed-width integer sources and fixed-width integer destinations, now exposed through the canonical `.coerce`, `.coerce.checked`, `.coerce.wrap`, and `.coerce.saturate` callable family; floating-point and `string` destinations remain rejected with an explicit unsupported-destination diagnostic rather than partially implemented, so `.integer-conversion-overflow` remains the only conversion failure version one can raise.
- unary, arithmetic, shift, bitwise, comparison, Boolean, equality, identity/type-membership, and type-appropriate operator checking;
- exact `int` arithmetic, infinite two's-complement bitwise behavior, exact/arithmetic shifts, and Euclidean division/remainder without inheriting Rust overflow, shift, or signed division behavior;
- fixed-width checked ordinary arithmetic and explicit checked, wrapping, saturating, and overflowing operation families without host debug/release dependence; fixed-width shift counts receive an explicit source-language operation contract rather than inheriting host behavior;
- an interim uncaught-runtime-failure contract for division by zero, fixed-width overflow, integer-conversion overflow, and invalid shifts: preserve the normative error identity and source location, render it deterministically, and exit nonzero while source `throw`/`try`/`catch` remains deferred;
- positional and named argument binding, arity and default checks, explicit zero-argument `;`, and duplicate-argument errors;
- semantic distinction among calls, member access, and dot-objects passed explicitly as ordinary argument values;
- strict left-to-right operand and argument evaluation, receiver-before-selection, exactly-once assignment receiver/index evaluation, `and`/`or` short-circuiting, and call-site defaults after supplied arguments in parameter order;
- truth and core text-display protocols implemented for the supported core types, with `print` consuming canonical scalar display left to right and appending a newline; arbitrary `bytes`, unsupported values, and locale/styled formatting are not guessed; float display must explicitly normalize non-finite spellings to `inf`, `-inf`, and `nan` rather than inherit Rust's `NaN`, while preserving negative zero and shortest round-trippable finite output;
- branch and loop checking, postfix-update placement and integer-family semantics, loop-control placement, unreachable-code facts, and definite return analysis;
- default `string.length` measured in grapheme clusters, either backed by the required segmentation capability or rejected with a capability diagnostic suggesting explicit implemented `bytes`, `scalars`, or `graphemes` views; another unit must never be substituted silently;
- an explicit minimal collection subset for iteration, with mutation accepted only where ordinary assignment cannot expose aliasing that violates deferred universal COW semantics;
- version-one identity restricted to canonical compiler-owned descriptor objects, including type descriptors exposed by `.type`; ordinary scalars, strings, and collections are identity-less, so even `x is x` is false for them, while `===` is rejected with the explicit `left == right and left.type is right.type` spelling;
- canonical type descriptors as source-observable values with stable identity, while version-one type expressions and coercion destinations must resolve to finite compiler-known descriptor alternatives and may be erased only when source behavior is preserved;
- explicit unsupported-feature diagnostics for source-declared type parameters rather than accidental parser or type-checker failures;
- finite dynamic bindings only where all alternatives lower soundly without a universal box; because version one knows every alternative in such a binding, protocol availability and typed-boundary compatibility are checked statically, so unsupported text display or argument compatibility is rejected at compile time rather than entering the interim runtime-failure contract.

Core text display and receiver-based text behavior must be exercised through the canonical object model, including integer output:

```terrane
message = ': '.join; project-name, build-target, build-status
print; message
print; completed-count
```

Exit criterion: semantic and lowering conformance for a program that exercises the same contracts as `fizz-buzz` and `build-report` proves the specified integer, canonical scalar text-display, type-descriptor, call, evaluation-order, and control-flow behavior; generated crates compile and run through the existing pipeline, while plausible type, call, definite-assignment, arithmetic-failure, shift/bitwise, display, descriptor-resolution, and capability mistakes fail at Terrane source spans. If the text-display protocol is not yet implemented when milestone 4 begins, the initial executable fixture may print literal strings only, but integer-rendering conformance is required before the milestone exits.

Implemented evidence: the compiler now resolves compiler-owned and imported scalar
descriptors, infers and checks typed bindings, parameters, defaults, returns, calls,
operators, assignments, branches, loops, updates, and finite descriptor alternatives.
Native fixed-width values lower directly to Rust with checked default arithmetic and
shift operations; adaptive `int` operations use the dedicated exact-integer support
crate. Deterministic source-oriented failures cover unsupported or invalid arithmetic and
coercion paths. Canonical scalar display, grapheme-counted string length, descriptor identity,
and value-type identity are checked before lowering. Collection values remain deferred until
the iterator protocol and collections ship in milestones 13 and 14; the only iterable
implemented today is `string`, whose `for` loop visits grapheme clusters. Manifest-driven
accepted cases and focused rejected cases exercise these semantic boundaries, while semantic
unit tests cover the broader diagnostic set. The conformance
corpus includes adaptive logical comparisons, destination-aware returns, assignments, and
lengths, fixed-width overflow, invalid member receivers, compound membership and identity,
and identity operand evaluation order. The `fizz-buzz`, `build-report`,
`grouped-precedence`, and focused regression run cases compile generated crates with
warnings denied and verify their observable output, stderr, and exit status.

### Milestone 4.5 — Canonical coercion object model

Milestone 4 delivered the integer contracts but its flat `checked-coerce`,
`wrapping-coerce`, and `saturating-coerce` spellings contradict the canonical callable
family specified by `docs/surface-v1.md`. This is release-blocking semantic debt, not a
compatibility layer or a deferred additive feature.

Deliver:

- a compiler-owned, statically resolved `.coerce` callable family with throwing default,
  `.checked`, `.wrap`, and `.saturate` policies, using the complete
  `(source type, destination type, policy)` lookup table;
- member-chain resolution that evaluates the receiver exactly once and checks availability
  only after the statically known destination is supplied;
- clean migration of every integer coercion callsite, fixture, diagnostic, and golden to
  `value.coerce; T`, `value.coerce.checked; T`, `value.coerce.wrap; T`, or
  `value.coerce.saturate; T`; the flat spellings are rejected, with no aliases;
- source-oriented rejections for unsupported policy/type pairs and for extracting a
  coercion family as a value before bound-method values exist;
- deterministic lowering that erases the statically resolved family while preserving the
  distinct throwing, partial, wrapping, and saturating result contracts;
- accepted and rejected conformance cases covering every integer policy, receiver
  single-evaluation, canonical generated Rust, and the absence of the obsolete spellings.

Exit criterion: canonical grouped coercion cases compile and run with warnings denied,
flat spellings fail at Terrane source spans, and no compiler-facing documentation or
fixture presents them as valid syntax.

Implemented evidence: the compiler resolves the canonical `.coerce` callable family and
its `.checked`, `.wrap`, and `.saturate` children through one typed policy resolver shared
by semantic analysis and lowering. This is compiler-owned semantic object metadata rather
than four independent direct-invocation paths: lowering erases the resolved family and
policy to backend support calls without exposing those helper names as Terrane members.
Availability is keyed by source type, destination type, and policy; unsupported pairs,
unknown policy chains, escaped family values, and obsolete flat spellings fail at Terrane
source spans. Accepted conformance cases cover every policy, including both absent and
present membership for checked results, a package-level adaptive integer receiver,
parameter-sourced coercion inside a typed function, and a side-effecting function-call
receiver proving exactly-once evaluation. Reviewed generated-Rust goldens preserve the
throwing, partial, wrapping, and saturating result contracts without redundant references,
and every accepted generated crate compiles with warnings denied.

### Milestone 4.6 — Reconcile shipped behavior with the settled decisions

Milestones 3 and 4 shipped against contracts that have since changed. This milestone
closes the gap between what the compiler does and what the specification now says, so that
later work is not built on top of superseded behavior. It adds no new language surface:
every item here is a divergence in something already implemented.

Deliver:

- rename the compiler-owned collection namespace from `/collections` to `/core/collections`
  in the bootstrap module table, the namespace registry, and every diagnostic and fixture
  that names it. The empty placeholder is removed rather than aliased, per the clean-cutover
  rule;
- record descriptor constructs as available without import, a category distinct from the seven
  prelude ordinary bindings, which are unchanged. `value int8 = 42` needs no import today and
  should not start needing one; the specification text stating that fixed widths require
  explicit import and binding predates the construct model and is what changes here. Explicit
  import and aliasing remain available and are still how a name is rebound or shadowed;
- implement descriptors as language constructs backed by canonical objects rather than as
  independently instantiated values. A descriptor binding such as `d = int8` names the
  construct and is a compile-time alias, so a statically resolved use needs no runtime storage
  and lowers to nothing. Today `d = int` passes `terrane check` and emits `d = int;` into
  generated Rust, handing the user a projected rustc `E0425` instead of a Terrane diagnostic —
  the exact failure milestone 6 forbids. The defect is emitting a plain Rust binding as if the
  descriptor were an ordinary value; a descriptor may still be materialised as its canonical
  object where reflection or dynamic descriptor use requires it (milestone 18);
- accept a descriptor alias everywhere the construct is valid — annotation position, a
  coercion destination, and the right side of `is a` — which fixes the currently rejected
  `target-type = float` followed by `x.coerce; target-type` that the specification documents;
- reject a descriptor alias at its source span wherever a runtime value is required, including
  `print; d`, arithmetic, and value parameters, since a descriptor has no display or value
  protocol in version one;
- fix `.concat` lowering when its result is bound. `m = sep.concat; 'a', 'b'` emits
  `m = format!(...)` with no `let`, so the generated Rust does not compile and the user
  receives a projected rustc `E0425`. Binding a `.length` or `.coerce` result emits `let`
  correctly, so the defect is specific to `concat`. The conformance corpus never binds a
  concat result — every fixture passes it straight to `print` — which is why it was not
  caught, so the fix ships with a fixture that binds one;

- align the `/core/errors` object set and its diagnostic text with the structural `error`
  interface now specified — stable `kind`, human-readable `message`, optional `cause`, and a
  source-context chain — even though construction and catching remain later work. Reserved
  names must not imply a shape the specification has since replaced;
- re-check every rejection message written against a superseded spelling. Diagnostics that
  suggest a flat coercion spelling, a `/collections` path, or an operation name the arithmetic
  family decision renamed must be corrected, since a diagnostic is a contract surface;
- refresh `docs/surface-today.md` so each entry matches the reconciled behavior, and
  re-verify the status labels rather than assuming they carried over.

Exit criterion: no compiler-owned name, diagnostic, fixture, or golden refers to a
superseded contract; a descriptor alias is accepted in every construct position and rejected
with a Terrane diagnostic in every value position, never reaching rustc; and
`docs/surface-today.md` agrees with the pipeline entry for entry.

Note on scope: the arithmetic families, abstract category descriptors, structured errors,
and float/string coercion destinations are **not** part of this milestone. They are new
surface rather than corrections, and they arrive with milestones 7 onward.

Implemented evidence: the collection namespace is registered as `/core/collections`. Type
descriptors behave as constructs — a descriptor in value position fails with a Terrane
diagnostic rather than reaching rustc, while construct positions including a coercion
destination accept a descriptor bound under another name. Binding a `.concat` result emits a
correct Rust binding. `/core/errors` exposes `error` as an interface symbol. `surface-today.md`
was refreshed with the rest of the corpus.

### Milestone 4.7 — Namespace path syntax, name casing, and directory correspondence

Milestone 3 shipped whitespace-separated namespace paths with no relationship between a
namespace and its location on disk. Both decisions have been reversed. This milestone
implements the replacement and migrates everything already built on the old form.

Deliver:

- `/` as the single namespace boundary marker, anchoring the root and separating every
  segment: `namespace my-app/http/handlers`, `from /core/output import .print`,
  `from ../shared/config import .settings`. Repeated parents nest as ordinary path
  components, replacing the `.. ..` form, which does not scale and reads as a typo;
- removal of `/` from the identifier-joiner set. A character cannot be both a joiner and the
  namespace separator without making `namespace foo/bar` ambiguous between one segment and
  two, and context-sensitive lexing would contradict the rule that a compact joiner sequence
  is always an identifier. `ipv4/ipv6` becomes `ipv4-ipv6`; update the Rust-name encoding,
  which currently escapes the slash;
- the segment grammar `[a-z]([a-z0-9]|-[a-z0-9])*`, enforced as an allowlist so that every
  filesystem-hazardous character is unformable rather than blocklisted, plus the reserved
  whole-name set `con`, `prn`, `aux`, `nul`, `com1`–`com9`, `lpt1`–`lpt9`, which is made of
  legal characters and therefore invisible to the allowlist. Reserve them now even though
  version one targets Linux first, because adding the restriction later breaks existing names;
- lowercase enforcement for every user-declared name, with uppercase parsing and then failing
  semantically with a diagnostic naming the lowercase form and a formatter fixit. Never fold
  silently: that is the silent repair principle 5 forbids. Type parameters remain uppercase;
- namespace-to-directory correspondence, with a declaration that disagrees with its location
  rejected unless the manifest declares that mapping; manifest namespace-root to
  directory-root mappings resolved by longest prefix; two roots mapped to one directory
  rejected at manifest load;
- bounded discovery over declared roots with sorted expansion, a dependency's namespaces read
  from its own manifest rather than by scanning its tree, and the resolved source set recorded
  in build metadata so a build stays auditable once the manifest no longer enumerates files;
- migration of every fixture, golden, example, and document to the new path syntax.

Also in scope, because it is the same migration:

- implement `string.join`, whose receiver is the separator and whose arguments are the parts,
  distinct from the existing `concat`, which appends without one. It is scheduled here rather
  than with the string families because it depends on nothing: `concat` already lowers
  correctly, and `join` is the same shape with a separator interleaved. It needs no descriptor
  model, callable-family machinery, error propagation, or byte views. Two things make it
  release-blocking earlier than its neighbours — milestone 4 is already delivered and its own
  text-composition example uses `': '.join`, and the specification's representative program,
  the first code any reader meets, uses it too. A flagship example that cannot run is the same
  defect class as the redundant imports removed below. Specify the boundary cases from the
  string-composition section: an empty call yields the empty string, a single argument yields
  that argument with no separator, and the separator never precedes the first or follows the
  last part;
- remove the redundant prelude imports from the conformance corpus. Fixtures currently open
  with `from /core/output import .print` and `print = .print`, but the prelude and descriptor
  constructs already make those unnecessary — `tests/conformance/run/fixed-overflow/case.trn`
  behaves identically with no import lines at all, including its expected `.arithmetic-overflow`
  failure. No compiler change is required; the fixtures teach a pattern the language does not
  need, and every reader copies it. Keep explicit imports only in cases that are specifically
  about importing, aliasing, or shadowing.

Scope warning: the specification and both surface maps already describe the settled version-one
design, which includes the single-lookup-view model that milestone 4.8 delivers. Every import
example in those documents is therefore written without the dot-prefixed form. That form is
still valid until 4.8 lands, so an implementer of this milestone migrates namespace *paths* and
leaves name *forms* alone:

```text
from /core output import .print     ->  from /core/output import .print
```

The path gains its separator; the dot-prefixed name and the `print = .print` binding that
follows it both stay until 4.8. Reading the specification alone will suggest more change than
this milestone authorises.

Exit criterion: no document, fixture, golden, or example uses a whitespace-separated namespace
path; a slash in an identifier is a lexical error; an uppercase or reserved segment fails with
a source-span diagnostic naming the correction; a misplaced source file fails the correspondence
check unless the manifest maps it; the conformance corpus contains no redundant prelude import;
and the specification's representative program compiles and runs, producing its documented
output exactly.

Implemented evidence: namespace declarations and imports now use `/` between every segment,
and declared names are checked for canonical lowercase spelling and reserved namespace
segments. Authored manifests map namespace roots to distinct relative directories; package
loading recursively discovers `.trn` files within those bounded roots in sorted path order,
assigns each declaration its longest-prefix expected namespace, and rejects duplicate,
missing, or mismatched roots before semantic resolution. `string.join` validates and lowers
through the shared call pipeline with empty, singleton, and multi-part conformance coverage.
The migrated corpus has no redundant default-prelude imports, and the representative
program runs with the documented output.

### Milestone 4.8 — Collapse the two-namespace lookup model

Milestone 3 shipped separate ordinary and object-form symbol tables, so an import made
`.print` available and the program then wrote `print = .print` to bind the ordinary name.
That second view is removed. There is one lookup view, and `.` appears only between a
receiver and its member.

Deliver:

- one symbol table and one lookup chain. The `object_form` discriminator on symbols and
  declarations, and the paired table selection it drives, are removed rather than left
  defaulted;
- `from path import name` binding an ordinary name directly in the scope containing the
  import, with `as` renaming it. The declare-then-bind step disappears, and with it every
  `print = .print` line in the corpus;
- a leading `.` in expression position rejected at its source span. This is the diagnostic
  that replaces object-form lookup, so it must name the receiver form rather than reporting an
  unresolved name;
- collision, shadowing, visibility, and idempotent-reimport rules restated over the single
  view. The two-view versions of those rules go away, not merely one of their branches;
- `import with selector` resolving its operand through ordinary lexical scope;
- migration of the reject fixtures that currently encode the two-view model:
  `import-collision` and `private-import` import `.item` and `.secret` and must keep failing
  for the same reasons under the new spelling, while `unresolved-object` currently binds
  `print = .missing` and needs a form that still exercises an unresolved import;
- collapse `float` and `float64` to one descriptor. They are separate `ScalarType` variants
  today, so a value declared `float` answers `false` to `is a float64`. Point float-literal
  inference and the `float` name at `Float64` and drop the variant; the value contract is
  identical, so diagnostics name `float64` for either spelling and nothing downstream changes.
  `float32` is untouched;
- restrict the namespace tiers of the lookup chain to what may cross a function boundary. A body
  resolves constants, descriptor constructs, imported names, functions, and types from the
  namespace tiers, and never a namespace variable. A variable's value depends on when it is read,
  so a body that can name one takes execution order as an implicit input, which is what parameters
  and returns exist to express. The namespace tier is where a variable composes a value; `constant`,
  `global`, a parameter, or a return is how one leaves. Today the tier is unrestricted and
  `run/declarations` reads a namespace variable inside `main`, so this inverts a shipped behaviour
  and the fixture becomes the test of the new rule;
- confine a namespace variable to its own namespace: not a descendant namespace, not an importer.
  `public` on one is meaningless rather than redundant and is rejected, unlike every other
  declaration where the marker is permitted as documentation;
- reject renaming by ordinary binding. A construct is renamed where it enters the scope, so
  `from /core/types import int8 as byte` stands and `byte = int8` does not — milestone 4.6 accepted
  the binding form, and `checked-coercion` (`tiny = .int8`) and `numeric-literals`
  (`signed`, `unsigned`) use it. One spelling per name in a scope is worth more than a second
  aliasing mechanism, and holding a type in a value to dispatch or instantiate through it is a
  distinct capability that arrives with reflection in milestone 18 rather than borrowing assignment
  syntax now;
- allow a declaration to replace an earlier binding of the same name in the same lexical scope, with
  the initializer reading the earlier binding: `a int8 = 12` followed by `a int = a.coerce; int`.
  `S2012` rejects this today, and `S2023` rejects the initializer's read, so both change. An
  identical type is an assignment with a redundant annotation; every replacement evaluates the
  initializer, releases the previous owned identity, and installs the replacement. A changed type
  also changes the binding's type. The rule is lexical: `S2005` continues to reject a replacement at
  namespace top level, where initialization is ordered by dependency rather than source position.
  Reference invalidation and continued shared ownership belong with milestone 17;
- rewrite the assignment and visibility diagnostics so none of them advertises `global`. A fixit is
  read when the author is most willing to be told what to do, so it should teach the value path —
  a parameter, a return, or `constant` where the value never varies. `S2021` currently says
  `use 'global counter = ...'`, which routes an author from a caught error toward program-wide
  mutable state as the shortcut rather than the exception. `global` stays documented in the
  specification for the cases that need it;
- migration of every remaining fixture, golden, example, and document.

Exit criterion: no source anywhere in the repository contains a leading `.` outside member
position; a program that writes one fails with a diagnostic naming the receiver form; the
collision, visibility, and shadowing cases fail for their original reasons under single-view
lookup; no compiler type carries an object-form discriminator; a value declared `float`
answers `true` to `is a float64`, with one descriptor reported by `.type` and by diagnostics; a
function body that names a namespace variable fails at its source span, while a `constant`, a
construct, an imported name, and a `global` all resolve there; `public` on a namespace variable
fails; `byte = int8` fails while `from /core/types import int8 as byte` succeeds; `a int8 = 12` followed by
`a int = a.coerce; int` compiles and runs in a function body while the same pair at namespace top
level still fails; and no diagnostic in the compiler names `global` as a suggested fix.

Sequencing note: milestone 4.7 changes namespace *paths* and this milestone changes *name
forms*. Both migrate the whole corpus, so running them back to back keeps the fixture churn
to two passes rather than interleaving it through later work. They are separate milestones
because they are separate language changes with separate exit criteria, not because the
migrations are independent.

Implemented evidence: the compiler now assembles one symbol table per namespace and resolves
imports, lexical names, namespace names, program globals, and prelude names through one lookup
view. Leading-dot receiverless expressions fail with `S1017`; member dots remain receiver-only.
Collision, visibility, shadowing, construct-import, and descriptor-import cases exercise the
single view. `float` resolves to the canonical `float64` descriptor. Function bodies reject
namespace-local variables and accept explicit globals, constants, constructs, and imports;
namespace variables reject `public`. Plain assignment no longer aliases compile-time constructs,
while same-scope local replacement is source-ordered, initializer-safe, and lowered as Rust
shadowing. The conformance corpus, unit fixtures, generated-Rust goldens, and exploratory demos
use the canonical spellings.

### Milestone 4.9 — Numeric destination conversion and contextual constant arithmetic

The specification previously required an explicit `coerce` at every numeric type crossing and
confined contextual constant typing to fixed-width binding initializers. Both have been replaced by
one rule: a numeric value reaching a declared numeric destination arrives exactly or throws, and a
constant expression is evaluated in the arithmetic its destination or typed operand selects. This
milestone implements that rule across semantics and lowering, and migrates the corpus that was
written against the old one.

Deliver:

- constant-expression evaluation in destination context. An integer destination folds the whole
  expression exactly with unbounded intermediates, including Euclidean `/`, and checks only the final
  value; a floating destination folds operation by operation at destination precision so the result
  matches runtime arithmetic. Admission tests the value a constant denotes rather than its spelling,
  so `count int = 4.0` is `4`, `count int = 4.2` is rejected, and `ratio float = 1 / 3` performs
  floating division. The existing single-literal parser and `T0003` range check generalise into this;
  parenthesised and folded constant expressions are specified today and not implemented;
- the destination-context set: typed binding initialization and assignment, parameter default,
  argument matched to a declared parameter, return against a declared return type, and declared
  element or field. Arguments and returns currently reject admissible constants at `T0012` and
  `T0015`;
- operand context. A constant takes the type of a statically typed numeric operand, with shift counts
  exempt and governed by §17.6. Two integer values of different concrete types promote to the
  smallest integer type containing both source ranges, or `int` where no fixed width does. Integer
  and floating value mixtures, and unrelated categories, stay rejected;
- numeric destination conversion as one predicate over source and destination ranges: exact widening
  lowers to a representation change with no check and no failure path; every other pair is admitted
  with a check that throws `integer-conversion-overflow`. This covers integer narrowing, integer to
  floating where the value must be exactly representable, and floating to integer where it must be
  finite, integral, and in range. Acceptance is decided by declared types and constant evaluation
  alone — range knowledge may delete a check and must never decide validity;
- the floating rounding members `round`, `floor`, `ceiling`, and `truncate`, each yielding an
  integer, with `round` pinned to ties-to-even. No floating-to-integer pair is declared on `coerce`,
  because selecting an integer for a fractional value requires a mode and `coerce` takes none;
- union destination selection: exact type match first, otherwise the unique admitting arm, otherwise
  a compile-time ambiguity naming the candidates. Arm order never decides;
- `is a` against a numeric constant answers whether the constant can become that type, returning
  `false` for an inadmissible one rather than raising the constant-range error a destination would.
  A typed operand keeps type membership. Independently of that rule, `is a` must resolve its
  right-hand side: an unresolvable name currently answers `false` instead of failing at its span,
  which is a resolution defect rather than the absent category descriptors of milestone 7;
- numeric lowering that matches the source contract. A contextual constant materialises directly in
  its destination representation; an exact widening selects the `int` tier from the source range and
  emits no check; a checked conversion narrows, widens back, compares, and branches. An implicit
  narrowing and an equivalent written `coerce` emit equivalent code, and neither routes a statically
  known fixed-width source through the generic support-crate conversion behind `unwrap_or_fail`. A
  statically known `int` binding in the Small tier lowers to a machine word rather than constructing
  the erased wrapper and cloning it per operand;
- migration of every fixture, golden, example, and demo written against required coercion, including
  the coercions the new rule makes unnecessary.

Exit criterion: a function declaring a fixed-width return compiles `return 1` and lowers it to a
bare literal with no support-crate call; the Mandelbrot demo compiles without a companion binding
per literal and without a written coercion; `a int8 = 12` followed by `a int = a` compiles and runs,
and the written form still compiles; `wide int32 = small` emits no check while `narrow; 128` through
an `int8` contract throws `integer-conversion-overflow` naming the value and destination;
`total float = count` runs for an `int32` count with no check, and throws at `2^53 + 1` while
succeeding at `2^54`; `count int = ratio` yields `4` from `4.0` and throws from `4.2`, `nan`, and
both infinities, while `ratio.round;` yields `4` from `4.2`; `count int = (1 / 3)` and
`ratio float = (1 / 3)` print `0` and the floating quotient in one program; `limit int8 = (1000 -
900)` compiles; a constant out of range reports `T0003` at the constant's span in argument, return,
and operand position; `flags int8 = 1` with `flags << 200` reports an out-of-width shift count rather
than a constant-range error; `left int8 + right int` computes in `int` while `counter int8 = 127`
with `counter + 1` throws `arithmetic-overflow`; a fixed-width value in an `int|none` destination
widens while the constant `5` in `int8|int32` is rejected as ambiguous; and `is a` fails at its span
on an unresolvable right-hand name.

Implemented evidence: semantic analysis now evaluates numeric constants in destination and typed-operand context, including exact integer folding, destination-precision floating folding, Euclidean division, shifts, and bitwise operators. Typed bindings, assignments, parameter defaults, declared call arguments, and declared returns share one exact-arrival validation path. Lowering materialises contextual constants directly, uses representation-only fixed-width widening, emits checked integer/floating crossings with source-oriented `integer-conversion-overflow` details, and keeps statically proven Small `int` locals as machine words. Numeric union bindings retain compiler-owned arm metadata, reject ambiguous constants independently of arm order, preserve the selected runtime arm across assignment, and answer `is a` from that arm. Focused conformance cases cover exact and inexact float narrowing, contextual floating literals, ambiguous union initialization and reassignment, conversion boundaries, operand promotion, and runtime failures.

Checked fixed-width integer-to-floating crossings now stay in their native Rust representations:
the support path decides exactness from magnitude, bit length, and discarded low bits, then performs
one primitive cast. Boundary conformance covers signed and unsigned sources through 128 bits for
both floating widths, including caught inexact arrivals; only adaptive `int` uses the arbitrary-
precision conversion path.

Implemented follow-up: the written coercion family now covers every declared numeric-to-floating
pair. Integer sources of every width, including adaptive `int` and 128-bit fixed integers, use
IEEE round-to-nearest with ties to even; `float32` to `float64` is exact and `float64` to `float32`
uses the same rounding rule. The bare child reports finite-range failure as `coercion-error`, while
`checked` returns `none`; `wrap` and `saturate` remain fixed-integer-only, and floating-to-integer
written pairs remain absent in favor of the named rounding methods. `explicit-numeric-coercions`
exercises inexact successful conversions, adaptive and 128-bit sources, floating widening and
narrowing, IEEE non-finite categories, checked overflow, and catchable default failure. Focused
rejections preserve the undeclared floating-to-integer and floating-policy boundaries, and the
reviewed generated Rust keeps fixed-width total conversions allocation-free.

Milestone 5 must preserve the Small-tier proof for an unnecessary written `coerce; int`, so it
lowers identically to the equivalent implicit conversion instead of materialising the erased
adaptive-integer wrapper.

Deferred out of this milestone and recorded in specification §40.9: the exact-arrival predicate for a
typed value, proposed as `value.fits; Destination`; the statically false `is a` lint and the lossy
constant-division lint; whether `integer-conversion-overflow` keeps a name that now covers neither
only integers nor only overflow. Abstract category descriptors remain milestone 7, so `is a integer`
is not answered here.

Sequencing note: this is semantic and lowering work inside the existing pipeline, not the Rust IR
rework. It precedes milestone 5 so that the IR is built against the settled numeric contract rather
than being retrofitted to it, and so the corpus migrates once.

### Milestone 5 — Rust IR, readable emission, and Cargo builds

Deliver:

- explicit Rust-oriented lowering IR;
- deterministic module and item ordering;
- injective source-name-to-Rust-name encoding;
- direct fixed-width scalar and function lowering where Rust preserves the source contract;
- integration of the adaptive core-`int` support component into the explicit Rust IR, preserving checked tier promotion, exact wide operations, result normalization, normative runtime failures, and target capability diagnostics;
- structured expression/block emission with a pinned formatter policy, including the nesting threshold at which the formatter reports a call better bound to a named intermediate;
- generated `Cargo.toml`, source tree, compiler metadata, and entrypoint;
- deterministic inclusion of the integer support crate by copying compiler-bundled, content-addressed source into the generated build directory and referring to it by a generated-project-relative Cargo path, without registry, network, or install-location paths; the bundled source content identity enters the build key, and the same vendoring mechanism applies to any authored third-party dependency admitted later;
- content-addressed build directory keyed by compiler version, source inputs, target, and relevant options;
- package-level artifact caching, keyed the same way, so a package compiles once per identity rather than once per dependent build. Delivery principle 9 makes this load-bearing rather than an optimisation: a Terrane-source standard library is recompiled by every build without it;
- `cargo check`, build, and run process wrappers with captured structured output;
- `terrane rust` output or path display suitable for inspection, clearly distinguishing authored generated modules from vendored support source.

Generated artifacts should be organized under a project-local ignored directory or a user cache, never mixed with authored source. A `--keep-generated` or stable development path may expose them intentionally.

Exit criterion: identical inputs produce byte-identical generated files; all accepted compile cases
pass Cargo; the generated Rust for representative fixtures is readable and has reviewed goldens.
Goldens pin canonical float display at both `float32` and `float64` width for `nan`, `inf`, `-inf`,
negative zero, and shortest round-trippable finite values; they pin one multi-argument `print` call
proving that arguments render adjacently with no inserted separator and exactly one trailing
newline, alongside adjacent `print` calls proving record separation; and generated-project coverage
pins the authored entrypoint, its compiler-support sidecar, and the vendored support copies.

Implemented evidence: lowering now produces one deterministic rendered-program artifact with
separate compiler-support and authored-application bodies, uses injective source-name encoding, and
renders either a complete standalone translation unit or a caller-named split entrypoint. Named
output derives one sibling `<entrypoint-stem>.support.rs`; the entrypoint contains a relative
`include!`, source and namespace associations, and user-authored package lowering, while
compiler-owned prelude, runtime, structured-error and source-site infrastructure, selectively
included bundled `/core` implementations, and projected `/deps` lowering stay in the support file.
The sidecar is emitted even when empty so every named lowering has one stable two-file
shape. The compiler does not invent a named output path: `check`, `build`, and `run` explicitly
request `src/main.rs`, which derives `src/main.support.rs`, through the same renderer. `terrane rust`
streams the complete
standalone form by default and accepts `--output`/`-o` to write the split form.
Every lowered item is parsed into a compiler-owned `syn` syntax tree before entering the rendered
model. A structural normalization pass removes redundant expression parentheses both from ordinary
Rust syntax and from macro bodies that parse as comma-separated expression lists; `prettyplease`
reconstructs only parentheses required by Rust precedence, while normalized borrow tokens retain
conventional compact spelling inside otherwise opaque macro input. Generated module-association
comments survive that canonicalization wherever they occur in the combined entrypoint.
The renderer and the default-off `--require-canonical-rust` development check share that exact
normalization and pinned formatting path. The check reports a generated mismatch as compiler defect
`S9004` and never repairs or replaces generator output. Invalid syntax in authored Rust modules is
reported at the source as `S1133`; the check does not reformat those modules. Generated projects
contain copied content-addressed support crates, manifests, compiler/source metadata, and a build
identity covering compiler version,
source and support content, target, profile, and command-relevant environment. Successful checks
and native executables are retained under that identity; stale generated identities are bounded by
last use. `build --release` and `run --release` select Cargo's optimized release profile, with
development and release executables cached separately. Generated release manifests explicitly
enable ThinLTO with Cargo's default codegen-unit count; this is a toolchain policy for every
generated crate rather than benchmark-specific source tuning. `check`, `build`, and `run` share
captured Cargo execution when an artifact is absent. Pipeline and CLI tests pin standalone byte
identity, custom output naming and disk writes, support/error separation, source associations,
generated-crate compilation, artifact reuse and eviction, and strict canonical-format rejection;
compile/run conformance cases validate the generated crates with warnings denied.


Longer-term cache consolidation should separate generated-program identity from Cargo dependency
artifact reuse. Move generated builds into one bounded, content-addressed target pool shared by CLI
commands and the conformance harness. The pool key must cover the Rust toolchain, target triple,
profile and panic policy, relevant rustflags, bundled-support identities, and the complete external
dependency closure. Generated packages and binaries need collision-free identity-derived names;
concurrent builders must coordinate target mutation and capture the exact emitted executable before
releasing that coordination, rather than racing on Cargo's conventional `target/debug/<name>` path.
Final package executables remain cached under the existing full source identity, while dependency
artifacts may be reused across different programs with the same pool key. A size-bounded,
last-used eviction policy must retain active entries, expose inspection and pruning commands, and
never turn a partial or merely similar key into a cache hit. Conformance and ordinary CLI builds
should exercise the same pool so focused fixture runs do not recreate the runtime and dependency
graph hundreds of times.

Until that design is implemented, focused conformance work uses
`TERRANE_CONFORMANCE_FILTER=<case-name>` with the canonical harness and its shared target rather
than invoking `terrane run` inside tracked fixture directories. Workspace development and test
profiles retain incremental compilation but emit line-table-only debug information to bound future
artifact growth.

Remaining milestone-5 work: lowering still initially constructs item bodies as Rust text before the
mandatory parse and structural normalization boundary. A fully structural expression/statement
builder and a named-intermediate nesting policy therefore remain assigned to this milestone. The
parsed item model prevents further raw rendered-text expansion, but does not by itself satisfy that
complete deliverable.

### Milestone 6 — Source diagnostics across Rust

Deliver:

- basic source associations from semantic nodes to generated Rust spans;
- JSON-formatted Cargo/rustc diagnostic ingestion;
- projection of backend errors to the most relevant Terrane span;
- raw Rust diagnostic retained as a note or opt-in detail;
- stable diagnostic codes and CLI rendering with color policy;
- distinction among source errors, uncaught source-language runtime failures, compiler defects, Rust toolchain failures, and ordinary user-program exits; normative runtime failures render Terrane namespace/function frames and source spans, retain generated Rust frames only as expandable detail, and never surface as raw Rust panics or backtraces;
- internal-error reports that preserve generated artifacts and reproduction metadata.

The frontend should prevent ordinary type/name errors from reaching rustc. Backend translation exists for missed constraints, target failures, generated-code defects, and handwritten/toolchain boundaries—not as a substitute for semantic analysis.

Exit criterion: at least one deliberately induced backend error is mapped to its Terrane source location, and raw rustc information remains available.

Implemented evidence: authored Rust items retain Terrane spans through lowering, Cargo is consumed as
JSON, and the CLI projects the primary backend span back to the associated Terrane source location
while retaining raw rustc output as a note. Stable backend, toolchain, and compiler-defect codes are
rendered through the same diagnostic type; compiler defects preserve the generated project and
report its reproduction path. CLI tests induce a backend failure and verify source projection.

### Milestone 7 — Semantic descriptor, protocol, and category model

Deliver:

- compiler-owned abstract category descriptors `number`, `integer`, `fixed-integer`, `signed-fixed-integer`, `unsigned-fixed-integer`, and `floating`, beneath the `value` and `object` identity roots, exported from `/core/types` and never prelude names;
- declared conformance on every concrete scalar descriptor, replacing the enumerated match arms and "is integer" predicates that currently encode category membership;
- category-driven member attachment, compatibility, and finite-union reasoning, so a member set is derived from declared contracts rather than from a per-type list;
- the declared-conversion protocol behind `coerce`, with `coerce` fixed as option-free; the `parse` member taking a required, statically resolvable callback and typed by that callback's declared return, including its `checked` child; and the `radix` pair interpreting base-N text to `int` and rendering `int` to `string`;
- explicit rejection of fixed-width integers as assignment-compatible subtypes of `int`, preserving explicit coercion and the differing arithmetic contracts;
- a compiler-owned descriptor schema carrying bounds, bit width, signedness, and declared protocols, kept separate from generated-Rust representation metadata.

Exit criterion: category membership drives at least one real decision the compiler previously made by enumeration, `is a` answers abstract descriptors correctly, and no scalar is boxed merely to model source conformance.

Implemented evidence: compiler-owned descriptor schemas declare category membership, which drives
`is a` and numeric classification without runtime boxing. Scalar representation facts such as
bounds, widths, and signedness remain canonical `ScalarType` contracts rather than being duplicated
in the category schema. `/core/types` exports category descriptors as explicit-only names. Accepted
and rejected conformance cases cover abstract membership and descriptor misuse.

Phase D extended that same semantic descriptor model with one trailing class-field metadata clause.
Resolved instance fields retain semantic and external names, canonical-or-explicit default status,
`T|none` optionality, and a secrecy bit in one extensible record. Descriptor reflection exposes the
same ordered facts; duplicate, malformed, static-field, and colliding external-name declarations
fail at source spans. `class-field-metadata` proves the complete reflected contract without adding
facility-specific annotations or generated-Rust field identities.

### Milestone 8 — Callable signatures and bound-method families

Milestone 4.5 delivered the `.coerce` family as a special case. This generalises that machinery so later families reuse it instead of adding parallel special cases.

Deliver:

- general member-family, bound-method, callable-signature, and member-availability semantic forms, with the coercion family re-expressed in terms of them;
- typed child lookup and explicit default invocation in the model rather than in name matching;
- one call-checking path shared by ordinary function calls and member calls;
- member lookup returning typed candidates and availability constraints instead of a boolean "known member", with destination narrowing applied before call validation;
- the version-one restriction that a family selection must be invoked in the same expression, diagnosed at its source span.

Exit criterion: adding a new member family requires no new parser or lowering route, proven by re-expressing coercion and adding one further family through the shared path only.

Implemented evidence: semantic analysis represents member families and bound methods explicitly.
Coercion, parse, and radix share family binding, immediate-invocation validation, receiver and
argument checks, and child selection; lowering consumes the same bound-method result for all three
families. Their result rules intentionally remain in two semantic helpers: numeric destination
coercion is destination-driven, while parse/radix typing is callback- or receiver-driven. Converge
those helpers only when milestone 15 introduces first-class function values and a common callable
candidate model. Conformance cases exercise default and checked children, callback-derived return
types, radix in both directions, and source diagnostics for invalid receivers, callback signatures,
and arguments.

### Milestone 9 — Structured errors and typed propagation

Deliver:

- the structural `error` interface with stable `kind`, human-readable `message`, optional `cause`, and a source-context chain;
- `throw`, `try`, `catch`, and `finally` over a compiler-owned result propagation representation rather than native unwinding;
- catch matching in source order, with a compile-time diagnostic for a clause made unreachable by an earlier one;
- `finally` semantics that always run and may replace a pending outcome only by explicitly returning or throwing;
- construction and catchability for the reserved `/core/errors` objects, converting the existing deterministic arithmetic and coercion failures onto this path;
- deterministic uncaught rendering of the cause and source chain, preserving the current outermost reporting policy and exit code.

Exit criterion: an arithmetic overflow and a failed coercion are catchable, a rethrow preserves the cause chain, uncaught output is unchanged from the current normative text, and generated Rust contains no panic-based control flow for recoverable failures.

Implemented evidence at milestone completion: `throw`, ordered typed and catch-all `catch`, `try`,
bare rethrow, and `finally` lowered through compiler-owned completion and `Result` flow rather than
unwinding. The first implementation used a closed compiler-owned error kind and a prefix `throws`
declaration. Milestone 18 deliberately replaces those provisional restrictions with ordinary
throwable classes, inferred escaping sets, and optional postfix upper-bound contracts. Arithmetic
and exact-conversion failures already enter the shared recoverable propagation path. Conformance
cases catch overflow and failed conversion, exercise checked callback failure, bare rethrow,
catch-all ordering, and unconditional finally execution. A CLI runtime case observes a chained
uncaught throwable with Terrane frames and the established exit status; reviewed Rust goldens
contain no panic-based recoverable control flow.

### Milestone 10 — Named bounded-arithmetic families

Deliver:

- the `add`, `subtract`, `multiply`, `divide`, `remainder`, `div-rem`, `negate`, `shift-left`, and `shift-right` families attached to `integer`, with operators selecting each default child;
- `checked`, `wrap`, `saturate`, and `overflowing` children attached to `fixed-integer` only, absent from adaptive `int` rather than present as runtime no-ops;
- `int` exposing its throwing default always and `checked` only where genuinely fallible;
- `overflow-result of T` and `div-rem-result of T` as named compiler-supplied result types, with `div-rem` lowering to one backend operation;
- shift-count policy per receiver class, and postfix `++`/`--` restricted to the default child.

Exit criterion: every family and child has accepted, rejected, and runtime cases; `div-rem` divides once in reviewed generated Rust; and absent children fail at the source span rather than at runtime.
Implemented evidence: all nine integer member families lower through one semantic and
backend route. Fixed-width policy children produce typed optional or overflow-result
objects; adaptive unavailable children fail during semantic analysis. Runtime conformance
covers default, checked, wrap, saturate, overflowing, shift, `div-rem`, and postfix update
paths, and the reviewed `div-rem` golden contains one combined support operation.

### Completed portion of Milestone 11 — Bytes, string views, and encoding objects

Bytes literals preserve arbitrary byte values, expose byte length, iterate as `uint8`, and deliberately lack scalar display. Explicit UTF-8 byte, scalar, and grapheme views produce distinct counts for a multi-scalar grapheme. Compiler-owned UTF-8, UTF-16 little-/big-endian, and UTF-32 little-/big-endian encoding objects round-trip through generated crates, while invalid input exits through a typed `decode-error` carrying its byte offset.

### Milestone 11 — Finish byte indexing and pin Unicode data

The byte-sequence, string-view, and encoding-object slices are complete. Two contracts remain.

Deliver:

- settle and implement byte indexing and slicing against the collection range/index contract, including bounds failures and the exact slice result type; and
- pin one Unicode data version through the compiler toolchain profile so grapheme segmentation and every other Unicode-dependent support component cannot drift independently through Cargo resolution.

Do not silently assign string-index semantics to bytes, and do not treat the package lock as the compiler-wide Unicode contract.

Exit criterion: byte indexing and slicing have accepted, boundary, and rejected conformance cases with source-oriented failures; a toolchain-profile change deterministically selects the Unicode data contract used by every affected support component; and generated crates remain reproducible under that pin.

Status: implemented on `byte-indexing-source-iterators-collection-identity`. Evidence:
`byte-index-and-slice` and `byte-index-type` cover scalar byte results, stepped and inclusive
`bytes` slices, valid empty boundaries, positive and authored-negative runtime bounds failures, and
source type diagnostics. Compiler and generated support manifests pin the single Unicode 18.0.0
profile independently of the selected Rust installation. Compiler tests mechanically compare that
profile with the public string- and collection-support versions and verify their exact ICU4X
provider dependencies against the coordinated compiler pin. ICU4X exposes no compiled-data
Unicode version constant; changing its pin requires re-deriving the Unicode data version.

### Milestone 12 — String transformation and search families

Deliver:

- the `trim` family with `start` and `end` children, where a child with no argument removes the whitespace run and a child with a literal removes that literal when present;
- the `contains` family with `start` and `end` children, all boolean, plus the separate `find` family returning `text-range|none` with `find.all` and `find.count`;
- `upper` and `lower` with their specified children, `normalise.nfc/nfd/nfkc/nfkd`, and locale-independent `case-fold` as explicitly named Unicode operations;
- literal `split` and `replace` with the settled empty-pattern and non-overlapping-advance rules;
- `text-range` with checked byte, scalar, and grapheme views over an immutable input.

Exit criterion: the specified empty-pattern, position-child, and Unicode-property behaviors each have cases, including a right-to-left sample proving the position children act on logical order.
Implemented evidence: trim and logical position children, non-overlapping find/count and
replace, normalization, full Unicode case folding, explicit case operations, and split
lower through compiler-owned typed calls into the pinned text runtime. Runtime conformance
covers a decomposed normalization sample, right-to-left start/end behavior, and every
empty-pattern grapheme-boundary rule: `find.all` includes both ends, `split` emits the
graphemes without synthetic empties, and `replace` inserts at each boundary. Text ranges
retain immutable source text and expose byte, scalar, and grapheme boundary views.

### Milestone 13 — Source-defined iterator protocol

Built-in strings, bytes, ranges, and collections already use the compiler-owned iterator protocol. The remaining work is to let source objects satisfy the same structural protocol.

Deliver:

- semantic recognition of a source-defined advancing operation returning `iteration-step of Item`;
- stateful, linear source iterator ownership with sticky `end`;
- `for` dispatch through the same protocol path used by built-in iterables, without a parallel class-only lowering; and
- source diagnostics for malformed result shape, incompatible item type, reuse after transfer, and invalid iterator state contracts.

Exit criterion: a user-defined iterator drives `for`, a yielded `none` remains distinct from exhaustion, advancing after `end` does not consult the source again, and accepted and rejected cases exercise the shared semantic and lowering path.

Status: implemented on `byte-indexing-source-iterators-collection-identity`. Evidence:
`source-defined-iterator` drives `for` through authored structural methods, yields `none` as an
item, and directly observes repeated sticky exhaustion; `iterator-protocol` directly advances a
built-in iterator repeatedly after end, and `package-source-iterator` proves the source protocol
across namespace files. `iteration-end-is-not-none` and `source-iterator-none-item-type` prove the
dedicated end sentinel is distinct from a genuine `none` item. Targeted malformed-protocol cases
distinguish a missing, parameterized, or wrongly typed `next` and a mutating iterator constructor;
`method-fallthrough` extends source control-flow diagnostics to ordinary methods, while
`ordinary-method-wrong-return` validates their returned values before lowering and
`optional-member-post-if-return` pins the conservative initialized-static-member proof needed by
the existing singleton pattern. `source-iterator-reuse` and `builtin-iterator-reuse` reject linear
iterator reuse after transfer. Their reviewed lowerings use the same loop protocol path as
compiler-owned iterables.

### Milestone 14 — Complete collection lifetime and identity semantics

Collection construction, mutation, lookup, ordering, iteration, ranges, copy-on-write separation, and deterministic unordered storage are complete. The remaining work is the observable lifetime and identity boundary.

Deliver:

- deterministic release order for owned values held by collections, including replacement, removal, clearing, copy-on-write separation, and collection destruction;
- type metadata that states whether a value is inherently identity-bearing;
- the settled `is` behavior for ordinary collections: representation sharing is never source identity, ordinary collection values are identity-less, and only an explicit reference can create or preserve a source-visible identity; and
- generated lowering that preserves those contracts without exposing Rust allocation or pointer identity.

Exit criterion: executable cases observe deterministic release through collection-held values and prove collection `is` behavior before and after explicit references; descriptor/reflection evidence reports the identity-bearing contract; generated Rust remains deterministic and warning-free.

Status: implemented on `byte-indexing-source-iterators-collection-identity`. Evidence:
`collection-identity-lifetime` observes replacement, removal, list clear, copy-on-write separation,
and ordered destruction release points; reads both the preserved original and mutated copy; proves
identity-less collection/value behavior and same- versus different-referent `ref` behavior; and
reflects qualified semantic identity plus `inherently-identity-bearing` on materialized type
descriptors. `descriptor-runtime-value` exercises inline `.type` materialization, and
`type-named-field` proves declared object members take precedence over universal reflection. Their
canonical generated crates compile and run with warnings denied.


### Milestone 16 — Canonical descriptor unification

Built-ins and source-declared classes, interfaces, and traits now inhabit `DescriptorContract`.
The package shares one immutable canonical scalar, numeric-category, string, collection, result,
and generic built-in template registry; semantic units retain only their mutable source contracts.
Those contracts own canonical identity, kind, category conformance, member inventory, stable
operation IDs, and reflection metadata.
Descriptor aliases retain canonical identities rather than a second scalar-only representation.

Member availability, numeric compatibility, string and collection operation selection, built-in
truth and iteration protocols, and descriptor reflection query that model. Operation-specific
semantic and lowering matches remain only after the descriptor has selected an operation; the
former receiver-family availability tables and switches no longer decide dispatch. Materialized
built-in descriptors read identity, name, kind, and fields from the selected canonical contract,
including instantiated collection-family names. `builtin-descriptor-contracts` exercises scalar,
string, and parameterized collection reflection; `string-result-list-iteration` and
`string-result-list-mutation` prove the iterable, read-only contract of compiler-produced string
operation results. The numeric, text, collection, truth, and iterator conformance corpus guards
descriptor-driven availability and signature constraints.

Canonical class and trait field defaults share the same model. Scalar, optional, bytes, and
collection fields may omit redundant initializers; tuple, plain-`none`, source-object, reference,
callable, and resource fields remain nondefaultable. Fully composed class fields are validated
before lowering, including inherited and trait-contributed defaults. The
`implicit-class-field-defaults`, `trait-field-defaults`, and
`cross-unit-inherited-initializer` cases cover runtime values, overrides, static storage,
collections, reflection, trait reuse, and cross-unit inheritance. The matching rejected cases
preserve T0061 at every effective class boundary.

### Milestone 18 — Callable contracts, errors, and reflection

Deliver:

- exact transitive throwable-set inference for public and private callables, after catch handling and
  `finally` replacement; optional postfix `throws T` is an upper-bound compatibility contract rather
  than required effect narration;
- ordinary user-declared classes implementing `/core/errors::throwable`, with standard errors
  migrated to compiler-owned implementing classes and arbitrary non-throwable values rejected;
- reflection that exposes a callable's optional declared throwable bound separately from its
  inferred escaping throwable set, and reports the retained source-declared callable contracts
  currently represented by `.contracts`;
- descriptor materialisation: reflection is the case that requires a canonical descriptor object
  at runtime, so this milestone supplies what milestone 4.6 deliberately does not. A statically
  resolved descriptor still lowers to nothing; a profile that strips reflection metadata removes
  the materialisation, not the identity;
- retained descriptor identity and public callable/type metadata in ordinary profiles, stripped
  private bodies and unrequested inventories, and a compile-time failure when code requests
  metadata a profile does not retain.

Exit criterion: exact escaping throwable contracts survive catch and `finally`, callable reflection
reports independently meaningful contracts without claiming authority over ordinary operations, and
a minimal profile rejects an unavailable reflection request at compile time.

Implemented evidence: typed escaping throwables are computed from explicit throws, propagated calls,
fallible explicit integer-coercion calls, and fallible implicit numeric destination conversions
after catches and `finally`; checked against optional postfix `throws T` bounds; and exposed
separately from those declared bounds. Standard and user-declared `throwable` implementations share
the structured-error pipeline.
Descriptor values materialise only when observed, and minimal reflection profiles reject unavailable
metadata access. `awaits`, `mutating`, `mutates`, and bare `foreign` have been removed as callable
qualifiers; suspension and receiver mutation are inferred, while foreign transitions belong to
concrete adapter or ABI constructs. Typed and catch-all clauses may bind the caught runtime
`throwable` envelope and inspect its `message`, optional `cause`, and non-throwing `render`; throwing
that bound value preserves its kind and cause chain. Accepted and rejected conformance covers
catch/finally throwable sets, scalar and collection-contained coercion failures propagated across
callable boundaries, custom throwables, executable typed catch bindings, incompatible bounds
including inferred explicit and implicit coercion failures, callable-contract reflection,
descriptor materialisation, profile denial, stripped reflection, and rejection of removed
qualifiers. This satisfies the milestone exit criterion.

### Milestone 19 — Async core: tasks, scope, cancellation, and deadlines

This milestone precedes the timer, stream, and network milestones because their contracts are defined against it.

Deliver:

- the async callable type, `await`, and task objects, with sync and async callables incompatible without an explicit adapter;
- the structured-concurrency scope: creation, child spawn, join, and defined behavior for a child that throws while siblings run;
- cooperative cancellation with defined cancellation points, reporting completed work rather than silently discarding partial progress;
- deadlines as explicit values that additionally propagate down scope boundaries, where a child may shorten but never extend a parent's deadline;
- the executor boundary the language fixes versus the profile selects, with no hard-coded executor;
- borrow and linear-resource rules across suspension.

Exit criterion: a cancelled scope joins its children and reports partial progress; a nested deadline cannot be extended; and no borrow crosses suspension without a proven lifetime.

Implemented evidence: async callables, postfix `await`, linear task values, task-scope
creation/spawn/join, partial-progress outcome observations, threaded and cooperative executor
profiles, effective-deadline clamping, and suspension ownership checks run through the shared
parser, semantic model, and Rust lowering. Presence comparisons on optional task results lower to
`is_some`/`is_none`, so observing a task result never imposes an equality contract on its value
type. Runtime and dependency inclusion is selected by lowering metadata rather than rendered-source
scanning.

The first async-execution-foundations increment also lowers projected Rust `async fn` members
through the ordinary task path. Generated async dependency shims construct the Rust future at the
Terrane call, await it inside the shim, and then apply the same conversion, `Result`, receiver, and
panic boundary used for synchronous members. A controlled local fixture supplies a genuinely
pending self-waking future plus typed success and failure results; accepted execution and the
existing async-context and linear-task rejections cover the source contract without claiming a
reactor-backed dependency runtime.

Concrete non-`async` results implementing canonical
`core::future::into_future::IntoFuture` use the same task path. Projection substitutes the concrete
owner arguments into the associated `Output`, preserves ordinary `Result` success/failure mapping,
and records an exact conversion bit on the callable. On the Terrane task's first poll, both
generated wrappers and direct specialized calls evaluate the Rust operation once, invoke
`IntoFuture::into_future` once, and then enter the existing async panic/cancellation/executor
boundary; constructing the task alone performs neither step. Exact canonical trait identity, not a
suffix match, selects this behavior; unresolved generic, borrowed, lifetime-escaping, and otherwise
unrepresentable outputs are declined.

The cancellation contract for the wake-driven replacement is now fixed before runtime selection:
when cancellation is observed during suspension, the in-flight operation is dropped promptly, while
compiler-separated `finally` state is retained and driven exactly once in innermost-first order.
Cleanup is shielded from the initiating request and may suspend; deadlines do not hard-kill it, so a
foreign cleanup future that never wakes can keep join pending. Lowering must reject captures that
cannot split exclusive operation state from cleanup-owned state. Rust `Drop` runs for operation-only
foreign values before Terrane cleanup, and cleanup-owned values survive through that cleanup. If
cleanup fails, its error replaces pending cancellation in that child's outcome: `error` is present
and `cancelled` is false for the child, while the scope's cancellation request remains in force and
observable to its other children.

Task representation now carries compiler-owned local-versus-transferable metadata through async
callables, ordinary tasks, and scoped tasks. Authored task mobility is inferred conservatively from
parameters and values live across suspension; projected Rust async members remain local until an
admitted contract or exact probe proves their future transferable. Threaded scope spawn rejects a
local callable in source terms, while the cooperative strategy admits it. Direct async calls retain
their concrete Rust future type; boxing and pinning remain only at erased task/callable ABI
boundaries, whose Rust `Send` bound is selected from the semantic transfer contract.

The two source executor profiles now map through a compiler-owned execution-strategy model rather
than selecting runtime templates directly throughout lowering. Semantic analysis aggregates generic
requirements for runtime context, wake support, local or transferable work, and blocking delegation;
projected async contracts request wake support and local execution while retaining `unknown` for
runtime-context and transfer evidence the artifact does not establish. Entry, task-scope support,
and transfer validation route through the strategy seam. The representation contains no Tokio or
other runtime-specific name, preserving one place to select or replace the concrete executor in the
following work unit.

Wake-driven runtime integration now wraps an async entrypoint in exactly one generated selected
runtime, constructs projected Rust futures when their Terrane task is first polled inside that
context, and tears the runtime down deterministically after linearly owned scopes finish. The
runtime Cargo dependency is exact and emitted only when semantic analysis requires async support.
Cancellable legacy scope polling now parks on a real waker with bounded cancellation/deadline
observation instead of busy-yielding. A controlled dependency witness awaits both a one-second Tokio
timer and a loopback Tokio socket operation: each wakes correctly, the timer future is polled twice,
and cached-executable timing records `0.02 s` user plus `0.04 s` system CPU over `1.02 s` elapsed.
Generated lowering has no catch-and-block fallback for missing runtime context. Hover and completion
surface the compiler-owned runtime-context, wake-support, and transfer requirement knowledge for
projected async functions.

Every lowered Terrane `await` yields to the executor before polling its operand and again after the
operand completes. Native scopes now publish cancellation through a wakeable compiler-owned signal;
no fixed-interval timer polls scope state. A generated finalization guard keeps the cancellation
boundary outside every active `finally`; the innermost guard first drops the pending operation, runs
its cleanup, and then exposes the request to the next enclosing guard. Asynchronous cleanup remains
protected from the initiating request until the outermost guard releases it to the task boundary.

The `cancelled-foreign-await-runs-finally` witness holds a projected Rust future permanently
pending, waits until it has actually started, cancels its scope, and proves that the future's
operation-only owner is dropped before separately retained Terrane cleanup runs. Join does not
complete until the cleanup's projected asynchronous yield finishes. The same single-worker runtime
then completes a newly spawned task, proving cancellation released the executor rather than leaving
the pending operation or a polling loop resident. `cancelled-nested-finally-order` holds the same
foreign operation pending beneath two asynchronous `finally` blocks and proves inner cleanup,
outer cleanup, cancelled join, and one operation drop in that order.
`cancelled-finally-error-wins` proves that an ordinary cleanup failure replaces pending cancellation
in the affected child's outcome without clearing the scope's cancellation request.
`borrow-parameter-in-async-finally` retains the source rejection for cleanup state whose lender
cannot survive the suspension.

Native scope lowering now turns `spawn` into a task scheduled on the selected local or parallel
runtime, rather than an OS thread that waits on a future. `join` is itself asynchronous and source
uses `await scope.join; child`; the statically non-copyable child transfers into `join` without
source-level move ceremony. Lowering still passes the generated Rust task by value. Direct
interleaving evidence runs two projected child futures that must signal one another before either
can be joined. Scope failure retains the typed error and requests sibling cancellation. Legacy
synchronous scope fixtures retain their cancellable waker-polling implementation until their source
path is migrated.

The first B7 migration made `/core/streams` byte and text `read-async` await a generated
`spawn_blocking` delegation rather than call the synchronous read on an executor task. Standard
input remains an explicitly delegated blocking host interface; its observable read result is
unchanged.

TCP connect/accept/read/write and UDP send/receive now register nonblocking socket descriptors with
the package's selected Tokio runtime and suspend on readiness. Host-name connection delegates only
the resolver operation to the blocking pool, then races the returned socket candidates
asynchronously. DNS lookup remains an explicit blocking-delegation requirement. Task-scope `spawn`
can accept an already-constructed unpolled task so owned listener state moves safely into a
concurrent server child. TCP, UDP, cancelled-DNS, deadline, and cancellation conformance retain
their established result contracts.

TLS client handshake, encrypted read/write, and shutdown now use `tokio-rustls` over the same
readiness-native socket transport and selected runtime. Certificate-chain and hostname validation
remain mandatory on the ordinary connector; this migration changes scheduling rather than trust
semantics.

The TCP loopback witness runs with `TOKIO_WORKER_THREADS=1` while one scoped standard-input read and
one listener accept are both pending. The client still connects, writes, reads the reply, and prints
before the harness releases standard input. A platform-support saturation witness configures one
executor worker and one blocking worker, then completes 32 concurrent accepts and connections,
wakes a pending accept by cancellation, and observes a pending accept deadline. The corresponding
TLS witness completes handshake, encrypted bidirectional I/O, and close-notify on the same
single-worker runtime. These operations therefore cannot be universal `spawn_blocking` offloads.

The blocking pool remains a bounded compatibility bridge for genuinely blocking platform APIs,
such as standard streams, the current resolver, and file operations. Readiness-native socket and
TLS transport is the required foundation for Phase C async sequence and sink load; new host
surfaces must not route readiness-capable I/O back through universal blocking delegation.

Phase C callback projection now admits concrete monomorphic Rust `Fn`, `FnMut`, `FnOnce`, and
future-returning callback bounds at projected free-function and method boundaries. The transferable
artifact records callable inputs/results, multiplicity, retention, and `Send`/`Sync`; generated
shims construct the exact Rust closure and perform scalar conversion at invocation and result
boundaries. `FnMut` is callable multiplicity only: version-one anonymous functions capture
ordinary values by value, do not gain mutable capture cells, and continue to reject aliased mutable
state. Semantic validation rejects mismatched sync/async signatures, wrong parameters or results,
retained borrowed references and object receivers, local-only captures at transferable boundaries,
escaping throwables, aliased mutable callback state, one-shot reuse, and conflicting or
uninferable generic callback signatures. `rust-dependency-callbacks` exercises all three call
traits, a projected method callback, and a retained future callback whose active invocation is
cancelled and observed to release fixture state; milestone 30.3 adds concrete call-site closure.

Phase C async-sequence projection recognizes concrete owned producers with an asynchronous
borrowed `next` returning `Result<Option<Item>, E>` and a consuming `close`. The projected
`async-iteration-step of Item` keeps item, end, dependency failure, and task cancellation distinct;
generated calls construct a reborrowed native future before the async wrapper so repeated
suspending reads do not move the producer. Borrowed operations must be awaited directly rather than
retained as tasks. Producer objects are resource-owning and linear, consuming close participates in
source ownership diagnostics, and borrowed or open-associated item shapes remain explicit
declines. `rust-dependency-async-sequences` drives both a Tokio producer and a dissimilar queue
producer through observable payloads, normal end, protocol failure, explicit close, and task
cancellation; its TCP producer additionally proves readiness-backed network delivery. Focused
rejects cover borrowed and open item shapes, duplicate transfer, use after close, and retained next
tasks.

Phase C async-sink projection recognizes concrete owned endpoints with an asynchronous borrowed
`send(Item)` returning `Result<bool, E>`. The compiler-owned `async-sink-outcome` keeps accepted,
remote-closed, dependency-failure, cancellation, and deadline outcomes distinct. Borrowed sends
must be awaited directly and use the same native-future-before-wrapper reborrow boundary as
sequences. Synchronous and asynchronous `flush` preserve their projected failure contracts;
consuming `close` performs graceful protocol close, while Drop remains emergency release. A
consuming `split` transfers a duplex endpoint into independently owned source and sink halves.
`rust-dependency-async-sinks` observes every accepted payload at the consumer, distinguishes
flush/close results, and exercises bounded backpressure, remote closure, cancellation, split
ownership, and a dissimilar synchronous queue sink whose close returns its exact collected payload.
Focused rejects cover use after split, use after close, duplicate ownership, and retaining a
borrowed send across suspension.

Phase C typed channels replace the integer-only channel object with
`channel; Item, capacity, overflow-policy`, a compiler-owned generic pair of independently owned
sender and receiver endpoints. Capacity remains a compile-time source constant in version one.
Positive capacities use a bounded concrete Rust queue. A zero-capacity block channel instead uses a
rendezvous whose send completes when receive accepts that value; an accepted handoff remains a
completed send when cancellation is simultaneously ready on sender resumption. Fail-send and drop
policies require positive capacity. Send and receive operations are local tasks whose registered
wakers are removed on completion or cancellation. Consuming sender close permits a drain. Consuming
receiver close returns every already-accepted buffered value as `list of Item`, rejects pending
sends as closed, and leaves destructive cleanup to emergency Drop. The source ownership pass
rejects duplicate endpoints and use after close while reinitializing declarations made inside a
loop body at each back-edge. `typed-channels` observes exact values for every policy, deterministic
rendezvous completion/cancellation precedence, bounded backpressure, concurrent delivery, sender
drain, receiver-close preservation, cancellation under pressure, and a 10,000-send bounded-capacity
stress loop. `loop-local-channel-resources` consumes a newly declared pair and both endpoints on
each iteration. Focused rejects cover item mismatch, capacity and zero-capacity policy, ownership,
and post-close use.

Phase C records the version-one shared-state boundary as an intentional refusal rather than a
missing generic-cell implementation. Mutable application state has one owner task; peers send
typed commands and receive typed results over the bounded channels above. The existing
`int-mutex`, `int-read-write-lock`, `atomic-int64`, and `thread-local-int` remain concrete low-level
facilities. Compiler-owned names `mutex`, `read-write-lock`, and `shared-cell` emit `T0111` with the
owner-task/channel guidance instead of falling through to an unresolved import or suggesting a
universal boxed cell. `shared-state-owner` proves two scoped tasks coordinating around one mutable
class through typed command and result channels; three focused rejects fix the guided diagnostic.

Phase C chain-only projection now admits concrete lifetime-bearing builder values that can retain a
borrow from a named input and complete within one nested Terrane expression. Projection schema 20
introduced the root, continuing, and terminal roles retained by later schemas; only
receiver-position intermediates are legal, while binding, return, capture, and suspension emit
`T0112`. Lowering leaves roots and continuing calls
inside one Rust expression and applies conversion, panic/error containment, and async awaiting only
at the owned terminal. Language-server projection details expose the non-escaping constraint.
`rust-dependency-chain-only` retains the independent formatting and concrete-adapter witnesses.

The native-analysis extraction and resolved-graph survey are complete. The shared Rustdoc
decoder/public-path index, Cargo process policy, exact bound/call/impl/macro probes, probe cache,
and enforceable containment live in `terrane-rust-analysis`; Terrane admission and lowering remain
compiler owned. Compiler projection and surveys share the format-57 JSON arguments and public-path
index. Compiler projection requests public Rustdoc only; `terrane-rust-survey` additionally retains
hidden definitions so public reexports from hidden modules keep their signatures. The index rejects
direct `#[doc(hidden)]` bindings. Ordinary private modules that Rustdoc marks `is_stripped` remain
valid implementation owners for visible glob reexports and do not trigger `definition_hidden`;
only a declaration or canonical ancestor carrying `#[doc(hidden)]` does. Reports identify this
survey policy as `public-bindings-with-hidden-definitions`. The survey reports portable
package/source/checksum/feature identities and explicitly classified external-crate reexports, and
compiles requested exact probes without executing package code. Semantic reports exclude timing
telemetry.
`tools/run-native-survey.py` materializes a versioned, containment-declared corpus profile and
combines its native reports with a typed named-conformance outcome. Enforced profiles require
Linux bubblewrap and never silently downgrade; when a dedicated runtime environment is unavailable,
the runner still gathers offline native evidence and skips only the runtime fixture. The initial
corpus contains required Markdown, SQLx and PDF profiles, separately classified Godot
compile/runtime profiles that survey both `godot` and its `godot-core` reexport owner, one
adversarial reexport/path-identity witness, and selected popular-package evidence. Remaining
generic, lifetime, enum, callback, async and failure-boundary adversarial families and wider
top20/top100/deep/domain selection remain dedicated-infrastructure expansion rather than ordinary
compiler gates. A dependency-boundary test continues to guard the analysis crate against compiler
or CLI dependencies.
Projection schema 55 additionally admits open generic/lifetime state for expression-local roots
and records the removal of trait-name-based borrowing from unspecialized projected parameters:
The original SQLx query-chain case ran query, bind, execute, fetch-all, fetch-one, and row
access directly. Its structural successor, `projected-query-chain`, uses a small local
generic executor/query/row API. Both row fixtures retain `Row::try_get` as a provided method
on an external trait, including its receiver lifetime, associated database type, input-selected
column index, and correlated destination-selected decode/type bounds. `projected-row-destination`
checks byte results and missing-column/wrong-value-type failures; `projected-connection-lifecycle`
retains consuming async connection closure and builder state. These are compiler regressions,
not SQLx runtime checks.
The query value remains unbindable and non-escaping. Per-call oracle evidence
selects direct, shared, or mutable argument representation against the concrete executor type;
lowering consumes that recorded specialization rather than matching trait names. Compilation of
the exact emitted call validates the closed Rust application. Four focused rejects continue to fix
binding, return, capture, and suspension boundaries. Completion and typed-error paths are covered;
side-effecting-root exactly-once evaluation and cancellation across a chain await remain deferred
evidence.

Projection schema 61 makes projected source materialization owner-specific without narrowing the
stored completion/catalog surface, admits closed defaulted aliases at their canonical owner, and
records concrete `IntoFuture` conversion plus substituted output semantics. Structurally resolved
receiver identities select demanded members; unrelated same-named user members cannot pull foreign
operations into the source graph. Mutually referential generated dependency namespaces are now
staged together; the former `projection/mutually-referential-namespace-sources` limitation is closed. The compiler
invokes canonical `IntoFuture::into_future` exactly once before the existing generated async panic
boundary rather than hiding executor behavior in a host helper. Direct PDF generation and direct
Axum response/callback/server operation have replaced their adapter features.

Accepted and rejected conformance covers async/sync type incompatibility, task consumption,
successful, throwing, cancelled, and sibling-cancelling children, statically resolvable nested
deadline extension, a non-owning reference whose unchanged local owner is proven to remain in the
task frame across suspension, and rejection when a parameter-sourced owner lifetime cannot be
proven.

### Milestone 20 — Byte and text streams and process standard streams

Written in Terrane over the minimal Rust core, per delivery principle 9. Each layer implemented in Rust states which of the four justifications applies; everything above it is Terrane.

The synchronous standard-stream fast path must consider retained bundled consumers as
well as application source before omitting IO/time declarations. The minimized native
test-report fixture exposed `core/testing::test-deadline` referring to an omitted `duration`;
advanced-demand classification now includes every emitted unit except the three fast-path
modules themselves, preserving the declarations required by their consumers.


Deliver:

- byte reader and writer protocols with partial-operation and EOF contracts;
- text reader and writer adapters carrying explicit encodings and performing no implicit newline translation;
- typed stdin, stdout, and stderr over the same protocols;
- explicit idempotent close with observable close and flush failures, and `flush` distinguished from `sync-data` and `sync-all` on both byte and text writers;
- inferred resource ownership, deferred here from milestone 17 because a stream handle is the first genuinely noncopyable field: the enclosing class becomes resource-owning transitively without a declaration qualifier, assignment and ordinary resource-accepting calls transfer it automatically, release uses the milestone 14 drop pipeline, and use after transfer or release is a compile-time failure rather than a runtime one; the current generated representation uses a host-handle reference count only to coordinate exactly one host release after transfer into an adapter;
- async variants sharing the same contracts with cancellation reported by the enclosing task outcome.

Exit criterion: partial reads and writes, EOF, and use-after-close each have cases; a cancelled stream operation reports what it completed; and a released resource cannot be used again.

Implemented on `byte-text-streams`. Import-driven bundled source infrastructure recursively includes
registered Terrane namespaces only when selected by an ordinary import, preserves every included
source for diagnostics and generated-source associations, and lowers the bundled source beside the
application rather than pre-lowering it. `/core/streams` uses that path for result objects,
inferred resource-owning stream classes, partial/exact/all loops, explicit encoding adapters,
process factories, newline policy, and async wrappers. Rust is limited to the process-I/O
syscall/ABI layer: an
opaque handle registry and one host read, write, flush, durability-sync, or idempotent-close
operation.

Accepted conformance exercises partial reads and writes, explicit EOF including a zero-length read,
distinct exact and bounded-all reads, byte and text resumption from incomplete writes, repeated
resume semantics, byte-exact UTF-8 data, text adaptation without implicit newline translation,
typed standard error, malformed decode failure, distinct flush and sync operations on both writer
adapters, observable idempotent close, and both outcomes of cancellation racing an async stream
operation. Rejected conformance covers resource transfer through assignment, ordinary calls, and
method arguments followed by use, use after close, double close, resource-owning inheritance,
the removed `/core/platform-streams` spelling, and the removed `linear class` declaration
qualifier. Accepted cases compile their generated
crates with warnings denied; canonical-Rust validation is enabled for
the accepted cases that pass untouched structural validation. Milestone evidence:
`cargo test -p terrane-compiler --tests` with `RUSTFLAGS=-D warnings`, plus piped executions of the
byte, text, decode-failure, and cancelled-operation cases through `terrane run`.

### Milestone 21 — Paths, filesystem, and process facilities

Written in Terrane over the minimal Rust core, per delivery principle 9. Each layer implemented in Rust states which of the four justifications applies; everything above it is Terrane.


Deliver:

- lexical `path` values with platform-neutral components and normalization that resolves `..` lexically without crossing a root;
- the capability-gated `filesystem` object with metadata, symlink metadata, canonicalization, and permissions as a portable subset plus profile detail;
- race-resistant directory-handle-relative traversal with no-follow by default and explicit beneath and cross-filesystem policies;
- file handles as linear resources, bounded whole-file operations, and atomic replacement that renames without following links;
- environment and argument access over a lossless native-string type, the schema-driven CLI parser, and `exit-status` with the `0..=255` code range.

Exit criterion: lexical resolution and filesystem canonicalization are separately observable, a traversal escape attempt is refused, and the CLI parser returns structured diagnostics without calling process exit itself.

Implemented on `filesystem-process-facilities`. Import-driven bundled Terrane packages keep
`/core/filesystem/paths`, `/core/filesystem`, and `/core/process` visible through semantic
analysis and lowering. Rust is limited to host filesystem, descriptor, environment, argument, and
process-exit boundaries. Paths normalize and resolve lexically in Terrane;
`filesystem-canonical` is the distinct native host-resolution operation, with
`filesystem-realpath` retained as its deliberate POSIX spelling alias. The unforgeable
filesystem capability gates metadata, symlink metadata, native resolution, read-link, bounded
reads, atomic replacement, rename, removal, file handles, and directory-relative no-follow
traversal with beneath and cross-filesystem policy. Portable metadata has a structured host result
carrying kind, size, read-only state, platform permission detail, and failure detail; existence
checks likewise preserve lookup failures rather than collapsing them to `false`.

The filesystem surface also supports bounded directory listings, single and recursive directory creation, empty and recursive removal, symbolic and hard links, exclusive file creation, and host append mode. Portable error kinds supplement the host diagnostic text. Path-based directory and link operations do not inherit the confinement policy of directory-handle opens.

Process facilities expose lossless text-or-raw platform strings, explicit argument and environment
snapshots, a schema-driven parser that returns option names, values, positionals, and structured
diagnostics without terminating, and validated `exit-status` values in `0..=255`. Accepted
conformance distinguishes lexical resolution from canonicalization, rejects a traversal escape,
and executes flush, sync-data, and sync-all against a real file descriptor alongside atomic
replacement and rename; passes text and non-Unicode process arguments; checks parser diagnostics
and invalid exit-status construction; and observes process exit status 7. Compiler-supplied host
operations are public objects in purpose-named `/core` namespaces; bundled packages import those
namespaces explicitly. Runtime templates are split by selected core or standard facility so
stream-only, filesystem-only, and process-only programs emit no unrelated host shims.
Resource-owning collection types were rejected before lowering at this milestone; that historical
restriction was later removed for lists and ordered/unordered maps, which now use move-only storage (see the
collection rules in `docs/language-spec-concise.md` and the feature evidence below). Stream
operations release the global registry lock before per-handle blocking I/O. Untouched generated
Rust passes warnings-denied compilation and canonical-Rust validation. Milestone evidence:
`RUSTFLAGS='-D warnings' cargo test --workspace --all-targets` and
`cargo clippy --workspace --all-targets -- -D warnings`.

### Move-only resource collections — implemented feature evidence

Lists and ordered/unordered maps admit resource-owning elements using move-only storage.
Insertion and removal transfer ownership; element borrows and list reference iteration retain
the owner’s storage/lifetime constraints. Mutable-reference removal operates on the caller’s
collection. Sets and tuples continue to reject resource-owning elements, and map reference-entry
iteration and copy-requiring lookup/value views remain unsupported.
Named call arguments participate in ownership transfer tracking just like positional arguments;
this is general call move tracking rather than a collection-specific rule.

Evidence: `tests/fixtures/conformance-suites/object-protocols/tests/integration/resource-owning-collections/case.trn`
covers list/map insertion and removal by transfer, reference iteration/borrowing, and
`mutable ref` removal on caller-owned storage. It is subsequent to milestone 21, not a
retroactive change to that milestone’s acceptance history.

### Milestone 22 — Document values, JSON, YAML, and URLs

Written in Terrane over the minimal Rust core, per delivery principle 9. Each layer implemented in Rust states which of the four justifications applies; everything above it is Terrane.


Deliver:

- the shared document-value model with exact `document-integer` and `document-decimal`, never routed through `float`;
- JSON parse and write with JCS UTF-16 key ordering and escaping, exact duplicate-key rejection,
  and ECMAScript-shaped exact number serialization; exact document numbers deliberately retain
  precision rather than applying RFC 8785's binary64 rounding;
- YAML restricted to a JSON-shaped safe scalar subset with no executable tags and enforced depth,
  size, and alias-expanded-node limits; its safe writer emits JSON, which is valid YAML 1.2;
- descriptor-driven `serializable` and `deserializable` mapping with field names, optional and default fields, unknown-field policy, and full data-path diagnostics;
- parsed `url` values following the pinned WHATWG standard with UTS #46 processing, ordered query entries, and credentials never displayed by default.
- adversarial-key handling for document maps: the core collection contract uses a deterministic
  fixed-seed hash, which is reproducible but not collision-resistant, so parsers must not expose
  untrusted chosen keys to an algorithmically unbounded hash-table path.

Exit criterion: a decode failure reports its document path and expected descriptor; canonical output is byte-identical across runs; a YAML alias bomb is refused by limit.

Status: implemented on the `document-json-yaml-urls` branch. The shared exact document model,
`serializable` / `deserializable` mappings, live exact integer and decimal constructors, JSON/YAML
policy, and URL/query objects are bundled Terrane sources selected by imports and remain Terrane
until application lowering. Rust owns opaque parser/URL result ABIs, externally reviewed scanners
and WHATWG URL machinery, and the YAML event-stream policy that must reject tags, duplicate keys,
excessive depth, and excessive alias-expanded nodes before materialization. Each boundary module
records its delivery-principle justification. JSON refuses requested depth above 512 and YAML
refuses requested depth above `yaml-rust2`'s reachable limit of 255, so both report Terrane resource
diagnostics instead of leaking parser-library limits. Accepted conformance covers exact and
kind-stable JSON/YAML numbers, unconditional duplicate-key rejection, deterministic JCS key
ordering with exact number serialization, serializing and deserializing descriptor interfaces,
document paths and unknown fields, JSON/YAML depth and size limits, YAML alias-node limits and safe
scalar behavior, URL credential-safe display, duplicate ordered query entries, relative resolution,
and generated-Rust compilation and execution with warnings denied. Rejection cases prove that the
old `/core/documents/json::platform-parse` implementation spelling is not exported.

Phase D added explicit `document-decodable` opt-in and compiler-derived fieldwise conversion from
the existing safe JSON/YAML document trees into statically known class values. Nested opted-in
classes, lists including lists of classes, string-keyed maps, homogeneous tuples, defaults,
optionals, external field names, strict/open unknown-field policy, and post-decode validation share
one generated decoder contract. Integer fields remain exact and range checked; floating fields use
ordinary IEEE round-to-nearest, ties-to-even destination semantics. `typed-document-decoding`
exercises two structurally different class trees and accumulates deterministic source-mapped
diagnostics, while focused rejected cases pin opt-in, construction, and unsupported-field rules.

### Milestone 23 — Randomness, codecs, digests, and compression

Written in Terrane over the minimal Rust core, per delivery principle 9. Each layer implemented in Rust states which of the four justifications applies; everything above it is Terrane.


Deliver:

- incompatible `secure-random` and `pseudo-random of Algorithm` types, with rejection sampling for bounded generation;
- SHA-256 and SHA-512 digests and HMAC, with secret buffers, best-effort zeroisation, and constant-time digest comparison;
- strict hex and distinct standard and URL-safe base64 codecs with explicit padding policy;
- UUID parsing plus v4 and v7 generation;
- `gzip`, `zlib`, `deflate-raw`, and `zstd` codecs with no auto-detect default, deterministic mode, and mandatory output, ratio, and work limits on decompression.

Exit criterion: a pseudo-random source cannot satisfy a secure-random parameter; a decompression bomb is refused with a distinct resource-limit error rather than truncated success.

Implemented on `randomness-networking-tls`. Import-driven bundled Terrane packages retain the
public random-source, explicitly selected pseudo-random algorithm, secret-buffer, distinct digest
and signature values, codec, UUID, and compression policy until application lowering. Secret
buffers support explicit destruction as well as best-effort zeroisation on final release. One
generated support crate supplies only operating-system entropy, opaque capability storage,
constant-time/zeroising primitives, and audited codec/compression implementations. Accepted
execution covers deterministic ChaCha20 generation and splitting, secure and bounded generation,
SHA-256 and SHA-512 digests and HMAC, destroyed-key and unsupported-algorithm failures, strict codec
padding policies, UUID parsing and v4/v7 generation, all four compression formats, explicit
single-layer decompression, and distinct limit refusal. Rejected cases prove that pseudo-random
values cannot satisfy secure-random parameters and that core tools remain unavailable until their
owning namespace or object is imported.

### Milestone 24 — Networking and TLS

Written in Terrane over the minimal Rust core, per delivery principle 9. Each layer implemented in Rust states which of the four justifications applies; everything above it is Terrane.


Deliver:

- parsed `ip-address`, `socket-address`, and a distinct `network-host-name` type, serialising IPv6 per RFC 5952;
- `tcp-listener`, `tcp-stream`, and `udp-socket` type objects owning their factories and returning distinct linear resource instances;
- explicit `dns` lookup returning ordered candidates with TTL, leaving caching to an explicit resolver and connection racing to `connect`;
- deadline and cancellation on every blocking operation, typed socket options, and explicit UDP truncation reporting;
- TLS over the shared stream protocol, defaulting to TLS 1.3 with supported 1.2, performing chain and hostname validation, with any insecure connector requiring a separately imported unsafe capability and remaining visibly typed as insecure.

Exit criterion: a loopback client and server exchange data under a deadline; certificate validation cannot be disabled through an ordinary option; a truncated datagram is reported rather than silently shortened.

Implemented on `randomness-networking-tls`. Bundled Terrane packages own validated address and host
values, typed socket options, shared cancellation tokens, positive per-operation deadlines, and
structured results. Generated host support owns only DNS and socket/TLS resources crossing the OS
and audited-protocol boundaries. TCP host connection races ordered DNS candidates concurrently; DNS
returns candidates in a deterministic address sort rather than resolver preference order, includes
TTL, and is itself deadline- and cancellation-aware. TCP, UDP, DNS, and TLS operations carry the
same observable cancellation capability and deadline contract; the distinct resource-owning TCP
and TLS stream types expose the same read/write/close method shape, and UDP receive results preserve
truncation. TLS consumes the TCP resource during upgrade, applies each operation's deadline, uses
the bundled Mozilla root set, validates certificate chains and host names, negotiates TLS 1.3 or
supported TLS 1.2, sends close-notify on explicit shutdown, and exposes no ordinary option for
disabling validation. Host-boundary tests exercise deadline-bounded loopback TCP exchange,
concurrent accepts without listener-lock serialization, UDP truncation, deterministic DNS candidate
ordering and TTL projection, trusted local TLS 1.3 and TLS 1.2 negotiation, close-notify, and local
untrusted-certificate validation failure. Accepted Terrane cases exercise address and host parsing,
cancellation, socket options, loopback TCP and UDP exchange, and resource-producing factories.

### Milestone 25 — Rust dependencies, projection, and editor integration

Design detail, rationale, and the full action list are in `docs/rust-deps.md`; this milestone is
its delivery contract. Terrane lowers to Rust, so generated code calling a dependency is Rust calling
Rust inside one crate. There is no adapter layer and no marshalling: the boundary is exactly the set
of places where a guarantee Terrane makes does not hold on the crate's side.

Nothing in this milestone may be crate-specific. `reqwest` is the proving case, not the target.

Deliver:

- the governing dependency principle, which this milestone implements for Rust and later milestones
  specialise elsewhere: declarations name ecosystems and packages rather than APIs, the build
  generates only the machinery Terrane source actually crosses, and the surface offered to editors is
  derived from the resolved package rather than owned by the compiler;
- **manifest-only declaration.** The project manifest carries crate, version, features, default-feature
  policy, and target conditions. There is no source-level dependency declaration; `/deps` is a
  reserved root namespace segment, and a `from /deps/...` import naming an undeclared crate is
  a Terrane diagnostic;
- **the projector**, one artifact computed from the lock-resolved package, features, target, and
  rustdoc JSON, consumed by both the compiler and the language server so hints and lowering cannot
  disagree: module paths to namespaces, verbatim third-party names, `async fn` to async, bound-driven
  monomorphisation where a bound has a closed impl set, inherent methods as members, trait methods
  into the trait's own namespace as receiver-first functions, data-free and data-carrying enums as
  opaque values, and a recorded reason for every item it declines to project;
- **boundary lowering.** A general foreign value type keyed by crate and Rust path, replacing the
  per-support-crate platform value types; generated shims for crossed members only; `Result<T, E>` as a
  return of `T` under a `throws` contract naming the projected error class, and `Option<T>` as
  `T|none`; receivers projected faithfully, with `&self` as a shared receiver, `&mut self` recorded as
  receiver mutability on the projected contract, and `self` requiring `move` under the existing
  foreign-resource rule. Mutable receivers use ordinary Terrane member-call syntax; the contract
  drives mutable binding and borrowing in generated Rust. Panic is contained at the crossing and
  converted to `dependency-panic` on unwinding profiles, and not contained on aborting profiles;
- **diagnostics in Terrane terms** for moves, drops, `Send`/`Sync` at task boundaries, and escaping
  borrows, per the existing translation contract. A removed crossed member is diagnosed as missing at
  its Terrane import or use site rather than surfacing as a rustc error against generated source;
  local projection-cache history distinguishes removals from members never present and can name
  the version transition while the cache remains; clearing it or checking out fresh loses this
  historical context, not dependency identity;
- **capability and containment.** The manifest declaration is the grant, transitively, with the build
  report identifying what executed; a profile forbidding an effect rejects the dependency at manifest
  resolution rather than at a call site. Builds fetch online and then compile `--offline --frozen`
  with the filesystem scoped to project, cargo home, and target, and no process execution outside the
  toolchain, with an allowlist tier for crates needing system discovery. Containment is at the cargo
  invocation, since proc macros expand inside rustc, and a platform that cannot enforce it says so.
  The projection pass runs under the same capability and the same policy as a build script;
- **cache identity and retention** covering manifest, lock checksum, features, default-feature policy,
  target triple, toolchain version, package source checksums, and sandbox tier, so a build that reached
  further is not cache-equivalent to one that did not. The project-local cache retains the current
  projection plus disposable local projection/history data for ordinary rollback and editor churn;
  removal diagnostics use that local history only while present;
- **the specification amendments this requires**, which are language changes and not editorial: making
  uppercase and underscore legal identifier characters so verbatim projected names are writable, with
  kebab-case kept mandatory for compiler-owned and standard-library names and every documentation
  example and available as an opt-in lint elsewhere; removing the tooling-execution prohibition from
  Rust inspection because it is compilation; removing the source-level dependency declaration form;
  adding `dependency-panic` to the standard throwables; and confirming
  the foreign-resource ownership rule covers Rust values;
- **language-server integration** rendering the projector's model for completion, signature help, and
  hover, showing the verbatim Rust path and the recorded reason for declined items, advisory
  throughout with Cargo and rustc the authority on what compiles.

Exit criterion: a warning-free local loopback `reqwest` build and run, using `default-features = false`
with explicit `blocking` and `rustls-tls` and a chosen roots variant, called from Terrane through the
projection with no authored wrapper; **and a second, deliberately dissimilar crate** — synchronous,
non-network, data-shaped, a different API idiom — projected and called through the same machinery with
no special casing, since one witness cannot distinguish a general rule from a tuned one. Accepted and
rejected dependency fixtures, lock and feature mismatch diagnostics, deterministic generated Cargo and
Rust goldens, and conformance cases for an uppercase identifier, an underscored identifier, and a
verbatim projected name. External-network tests do not prove the contract.

Implemented on `rust-dependency-projection`. Manifest-declared Rust packages resolve through one
lock-derived rustdoc projection shared by compilation and editor tooling. The compiler projects
verbatim functions, inherent methods, receiver ownership, opaque foreign values, enums, and
`Result`. Later work delivered arbitrary foreign-object `Option<T>` values, receiver-first trait
namespaces, static associated members, and the wider primitive and alias surface originally staged
for milestone 25.2. It generates only
crossed shims, pins generated Cargo dependencies to the projected versions, and translates dependency
failures and unwinding panics into distinct Terrane throwable completion. A projected mutable-borrow
method makes the receiver binding mutable; while object identity remains name-only, conflicting
receiver contracts on same-named projected types are rejected as `S2030` rather than selected by
import or artifact order. Rust dependency projection requires the Linux `bwrap` containment tier and fails explicitly
when it is unavailable; dependency-free programs do not probe containment, rustdoc, or the pinned
nightly toolchain. Profile-based dependency-effect rejection, unwind/abort distinctions,
and generated-crate containment have implemented evidence below. Authorizing projection
through a shared build-capability grant remains the outstanding Milestone 25.2 contract.
Accepted execution covers a loopback `reqwest` request and the dissimilar `httpdate` crate through
the same machinery, including caught dependency errors, a fixture-owned generated-Rust panic
boundary preserving payload and crate/member context, uppercase and underscored identifiers, and
verbatim projected names. Package tests cover aliasing, selected features, and loopback execution;
generated Rust and Cargo output remain deterministic and warning free. Target-specific dependency
tables, recorded projection declines, and asynchronous namespace-aware completion, hover, and
signature help cover the corresponding resolution and editor contracts.

Three small items are carried out of milestone 25 rather than blocking it. None changes an observable
contract, and each is cheap to take whenever its file is next open:

- **`cargo_manifest_table` is a stringly-typed discriminator.** It returns a `String`, and six call
  sites in `terrane-cli/src/main.rs`, `terrane-compiler/src/rust_interop/projection.rs`, and
  `terrane-compiler/tests/conformance.rs` compare it against the literal `"dependencies"` to decide
  whether an entry belongs in the default Cargo table — over information `RustDependency::target`
  already carries as an `Option`. Returning `Option<String>`, with `None` meaning the default table,
  removes all six literals;
- **the language server resolves an imported name by its first matching import line.**
  `imported_dependency_namespace` scans the document for a `from /deps/... import ...` naming the
  symbol, so a name imported from two dependency namespaces in one file resolves to whichever line
  comes first. The surface is advisory and the compiler is unaffected, but hover and signature help
  can name the wrong namespace where completion would not;
- **`S2030` has no conformance case, and the corpus cannot supply one.** No same-named projected type
  pair in any declared crate disagrees on a receiver kind, so the ambiguity is unreachable from source
  and is covered by a semantics test over a synthetic projection instead. If a later dependency makes
  the case reachable, it earns a fixture; until then the absence should be recorded in
  `docs/rust-deps.md` §6.2 the way §6.3 records the equivalent gap for a Terrane-level
  `dependency-panic` catch.

### Milestone 25.1 — Namespace-qualified object identity

Milestone 3 gave an object type the shape `ValueType::Object(String)`, holding the declared name and
nothing else. Every namespace tier since has been resolved by that bare name, and the whole corpus has
stayed inside packages where names happen not to repeat. Milestone 25 removed that condition: a
projected crate surfaces its own module structure verbatim, and a crate of any size names the same type
in sibling modules. `reqwest` alone projects `Action`, `Body`, `Client`, `ClientBuilder`, `Request`,
`RequestBuilder`, and `Response` into two module namespaces each. Object identity is now
under-determined in ordinary use rather than in a contrived one.

Two shipped behaviours follow from the bare name, and both are wrong in the same way:

- **type identity ignores the namespace.** `value_types_compatible` compares
  `ValueType::Object(expected)` to `ValueType::Object(actual)` by string equality, then resolves
  interfaces and bases with `objects.iter().find(|object| object.name == *actual)`. A
  `/deps/reqwest/blocking::Response` is therefore accepted where `/deps/reqwest/async-impl/response::Response`
  is declared. The program compiles, and the mistake reaches rustc rather than the author;
- **generated Rust names ignore the namespace.** Terrane-declared objects collide because
  `rust_object_name` maps each bare declared name to the same Rust type name (`E0428`), while projected
  foreign types collide because same-named types from sibling namespaces become duplicate re-exports
  in one Rust module scope (`E0252`). Both are failures against generated source — the failure mode
  §29.3 exists to prevent, and the one this milestone's predecessor spent its diagnostic work
  eliminating everywhere else.

Neither is specific to dependency projection. Two Terrane packages, or two namespaces in one package,
declaring the same class name hit the identical pair. Projection is what made it reachable without
trying.

The fix is to make the declaring namespace part of the identity rather than to add ambiguity checks
around a name that cannot carry one.

Deliver:

- **`ValueType::Object` carries the declaring namespace alongside the declared name**, and the pair is
  the identity. The name alone stops being a key anywhere in semantics: construction sites at
  declaration, inference, parameter and return contracts, field types, thrown-type bounds, and the
  bootstrap error objects all supply the namespace that declared the object. `ValueType::Descriptor`
  is the same shape and the same problem; decide whether it moves with this change or is explicitly
  left for a later one, and record which;
- **object equality, interface satisfaction, and base-chain resolution keyed on the qualified
  identity.** `value_types_compatible`'s object arm compares both halves, and its `objects` lookup
  finds the object declared by that namespace rather than the first with a matching name. The same
  applies to every other `objects.iter().find(|object| object.name == …)` in the semantic pass;
- **namespace-qualified generated Rust type names.** Two same-named objects in two namespaces emit two
  distinct Rust items. Generated Rust remains a readable debugging surface, so the qualification is
  legible and deterministic rather than a hash: the unqualified name stays where nothing collides, and
  the encoding is stated once rather than discovered per case. Whatever form it takes must survive the
  existing canonical-Rust check;
- **diagnostics that name the short form and qualify only when it is ambiguous.** An author reading
  `expected Response, found Response` learns nothing. When two candidates share a name, the diagnostic
  names both namespaces; when they do not, it stays as it reads today. The type-mismatch,
  interface-satisfaction, and unresolved-type diagnostics all go through this;
- **retire the by-name fallbacks the missing namespace forced.** `Projection::foreign_rust_path`
  currently falls back to a prefix-less search across every dependency, resolved by shortest Rust path;
  `Projection::method_mutability` exists only to reject when same-named projected types disagree; and
  `object_method_mutates` ends in a call to it. With a qualified receiver type all three become
  unnecessary. They are removed rather than left as unreachable paths, and the milestone-25
  `S2030` receiver-mutability diagnostic added in their place is removed with them;
- **the language-document statement of object identity.** §16 describes objects by declared name;
  identity is the namespace-qualified pair, two identically named objects in two namespaces are two
  types, and no aliasing or structural rule relates them. `docs/language-spec-concise.md` and
  `docs/surface-today.md` follow in the same work unit.

Exit criterion: two namespaces in one package declare a class of the same name; both are usable, a
value of one is rejected where the other is declared, and the diagnostic names both namespaces. Two
same-named types projected from sibling modules of one crate — the `reqwest` `Response` pair is the
witness already in the corpus — are simultaneously imported, both crossed, and the generated crate
compiles warning-free with two distinct Rust types. Accepted and rejected conformance cases cover the
Terrane-declared pair and the projected pair, and no case relies on a package whose object names
happen to be unique.

Delivered on `namespace-qualified-object-identity`. `ValueType::Object` and object contracts now carry
the declaring namespace and declared name as one identity through resolution, compatibility,
inheritance, projected receiver lookup, diagnostics, and lowering. `ValueType::Descriptor` remains
unchanged: descriptors already resolve to canonical compiler-owned identities, so two imported
spellings intentionally denote the same descriptor rather than namespace-local declarations.
Generated Rust retains the short type name when unique; collisions use
`TerraneNs<segment-byte-length><Segment>...<Type>`, a deterministic CamelCase encoding that remains
warning-free under canonical Rust validation. Conformance cases cover accepted and rejected
Terrane-declared collisions, inherited `this` return lowering across a colliding type name, imported
methods on aliased classes, canonical projected-source re-export resolution, and authored function
boundaries carrying both the async and blocking `reqwest::Response` types.
Projection schema 24 completes that canonicalization for associated functions, convenience
preludes, and default generic instantiations: associated functions are static members of their
owning projected class, substantive public paths outrank paths beneath `prelude`, a single admitted
generic instantiation keeps its readable type name, and one discovered public-path graph is reused
for cross-dependency identities and item projection. Durable history and the representative
classification now cover instance/static members, concrete canonical names, recorded decline
reasons, and aggregate counts.

### Milestone 25.2 — Dependency build-capability grant

The deferred projection surface originally staged here has shipped: arbitrary foreign-object
`Option<T>`, receiver-first trait namespaces, data-free enum variants and comparison, wider
primitives and aliases, profile-aware panic containment, portable containment reporting, residual
foreign aliases, and local member-level projection-cache history all have implemented evidence below.
Generics that cannot be closed consistently from a destination or call-site inputs, and other
unrepresentable shapes, remain explicit declines governed by the projection rules rather than
pending deliverables of this milestone.

This milestone now owns one remaining contract:

- **the build-capability grant and profile-based rejection.** §23.1 and `docs/rust-deps.md` A6a
  require projection to run under the same explicit build capability as a build script. Manifest
  profiles and dependency effects are validated, but `dependency_projection` is still invoked
  unconditionally from semantic analysis rather than being authorized by a shared capability
  grant. Milestone 26 applies that capability model to the remaining standard and system
  facilities; both paths must use one model rather than growing parallel checks.

Exit criterion: a profile that does not grant dependency build execution rejects projection before
rustdoc, Cargo, or a fetched projection artifact can execute, with a Terrane diagnostic naming the
profile and missing capability. A granting profile reaches the existing contained projection
pipeline unchanged.

Implemented evidence: arbitrary foreign-object optionals are semantic values and lower recursively;
receiver-first trait methods, data-free enum variants, wider primitives, `char`, and transparent
concrete aliases are projected without narrowing. `[profile]` and dependency `effects` are validated
at manifest load; abort profiles omit unwind conversion and configure generated Cargo accordingly.
Receiver crossings retain an explicit logical-invariant unwind assertion while receiver-free
crossings use Rust's `UnwindSafe` proof. The complete rustdoc document is traversed through the
version-matched typed `rustdoc-types` schema; malformed documents and format drift fail explicitly.
Rustdoc and generated-crate compilation run offline/frozen inside `bwrap` where available, with the
unavailable host tier reported instead of rejected.
An optional trusted HTTPS projection-artifact lookup verifies the complete dependency, target,
toolchain, rustdoc-format, projection-schema, and SHA-256 payload identity before admission.
Verified results enter the ordinary offline cache. Every current cache, published, bundled, and
local attempt reports its hit, miss, rejection, skip, generation, or fallback reason and final
outcome. Projection-cache format 4 groups projected member names by namespace while persisting
stable content-origin provenance and reasons, rustdoc format, projection schema, cache identity,
content hash, and any exact bound-owner dependency added to the generated graph; an exact cache hit does not
rewrite that origin. Bundled artifacts are explicitly deferred until Terrane has a release artifact
channel and appear as a recorded skipped source rather than an accidentally absent branch.
`tests/fixtures/projection-history/format-3.lock` retains deliberate compatibility data;
an executing history test migrates it to the current cache format. It is not package state.
The projection layer owns infrastructure for deterministic contained compile-time questions that
typed metadata cannot answer. Bound and exact-call probes require positive compiler-artifact
evidence for `yes`, preserve probe-local bound errors as `no`, classify every other failure as
`unknown`, clear stale targets between batches, and cache exact reports. Macro probes recover
expanded public API through rustdoc. No production projector path creates questions yet, so current
transferable artifacts honestly retain empty evidence and zero wall time rather than claiming an
unused report was recorded.
Concrete generic arguments and Rust type-alias substitutions now participate in projected foreign
identity. A generic declaration with one admitted concrete instantiation retains its readable Rust
type name; additional distinct instantiations use the readable short name plus the full SHA-256 of
the canonical instantiated path. Collision handling therefore remains deterministic and
projection-order independent without forcing the ordinary single-instantiation import through a
hash-suffixed spelling. Lowering emits instantiated Rust spellings as deterministic type aliases so
distinct instantiations cannot collapse onto one semantic object. Generic declarations whose type
parameters all have defaults project their default concrete identity, including `Self`
substitution in methods. Standard sequence, map, set, optional, and homogeneous-tuple shapes
project recursively; map keys and set items are scalar-only. Lowering elides identity-element
vector mapping and moves uniquely owned tuple elements without cloning or panic, while retaining
explicit conversion where representations differ. Signature types owned by undeclared transitive
crates decline with the owner and lock-resolved version; declaring a unique unifying owner makes
its canonical identity reachable. After Cargo lock resolution, projection validation rejects
crossed owners with multiple versions before semantic import resolution and Rust lowering, and
reports every resolved version.
The exact dependency probe leaves destination-directed generic results and non-escaping projected
temporary chains deferred rather than admitting speculative success paths. A compiled exact-call
probe proves that `sqlx::Row::try_get::<String, _>` is valid against SQLx 0.8.6, including its
lifetime-parameterized `Decode` and `Type` obligations. Destination-driven projection remains
deferred because no exact application witness requires the direct generic surface and the owned
narrow facade is the cheaper boundary. The exact `query(...).bind(...).execute(...)` chain
terminates in an async operation and therefore cannot become executable before the Phase B
lowering contract. The probe inventory records both decisions and their exact witnesses.
The ignored `.trn/projection-cache.json` holds local projection history, provenance, and content
identity; it migrates supported older cache formats on write and rejects same-input replay drift
with both hashes. Matching removal history can produce `S2031` with the resolved version transition
while the cache remains. Clearing the cache or using a fresh checkout regenerates current projection
state and loses historical removal context; `terrane-dependencies.lock` retains the exact dependency
graph independently.
The keys `removed-rust-dependency-member` and `removed-rust-dependency-instance-member` pin import-time
and receiver-member lookup respectively.
Declared projected members still resolve before history, while never-present object members retain
the ordinary `T0055` diagnostic. The accepted `rust-dependency-deferred-surface` execution case
crosses a `bytes` receiver-first trait method and uses `serde_json`'s `Option<Number>`, `u128` edge
coercion, data-free enum variants, and enum comparison; focused package, projection, semantic,
generated-Rust, and rejection checks cover the remaining contracts.

### Milestone 25.4 — Destination-directed specialization of closed generic results

Milestone 25.2 widened the representable projected surface and milestone 25.1 gave projected objects
namespace-qualified identity. Neither admits a dependency operation whose result type is chosen by the
caller. Such an operation is declined today with an open-generic reason, so a Terrane program cannot
extract an owned value from a projected container, select a concrete item type where a Rust type
parameter is otherwise unconstrained, or construct a concrete collection argument for a projected call.

The dependency-projection foundations work established that this is a cost decision rather than a
representability one. The projection oracle compiles a generated probe against the resolved dependency
graph and asks `rustc` whether a concrete type satisfies a bound, so bound proof does not require
enumerating implementations from metadata and is not defeated by blanket implementations. An exact
lifetime-parameterized accessor — a database row accessor whose decoded type is bounded over the row
borrow and over a driver associated type — was probed against a real driver and compiles. The shape
this plan declines as unprojectable is therefore narrower than previously recorded, and the remaining
question is which destinations the language admits, not whether the compiler can prove them.

This milestone is the general capability. It is deliberately not scoped to any application: an
application that finds a narrow owned facade cheaper may continue to use one, and that choice must not
determine whether the language has the capability at all.

It also retires `docs/rust-deps.md` §7.1, which states the caller-chosen type-argument rule and defers
object destinations because generating a struct carrying a deserialization derive "makes `serde` a
structural dependency of the projector itself". That reasoning no longer holds: the compiler emits a
derive as text, the derive is requested through the author's manifest, the package consumes the
generated implementation, and the projector learns nothing about the serialization crate. Whether
object destinations are admitted is therefore a scope decision for this milestone rather than a
structural obstacle, and §7.1's deferral note is removed rather than reworded when it lands.

Deliver:

- **destination-directed inference.** An expected result type carried into projected call selection
  from exactly one written Terrane destination — an explicitly typed binding, an explicitly typed
  argument, a class field assignment, or a declared function return. An unconstrained call remains an
  error naming the absent destination. This is not source-declared generic programming, and it must not
  become bidirectional inference outside a projected call result;
- **oracle-backed bound proof.** One exact monomorphization admitted by asking the projection oracle
  whether the destination type satisfies the projected parameter's bounds, including bounds satisfied
  only through blanket implementations and bounds carrying higher-ranked lifetimes or associated types.
  An oracle answer of `unknown` declines; it is never read as satisfied;
- **the closed destination set**, built recursively from the identity and aggregate surfaces already
  delivered: scalars, strings, bytes, foreign instantiations, `T|none`, and representable sequences,
  maps, sets, and homogeneous tuples. Each shape enters when an exercised dependency requires it;
- **ownership and escape rules.** The chosen type's Rust representation is owned; no borrow escapes the
  emitted expression or its monomorphic shim; a destination that would require a borrowed result is
  declined against the owned form rather than silently cloned;
- **projection and tooling parity.** The selected result, its errors, its ownership, and its available
  members are exposed identically to semantic checking, completion, hover, definitions, and
  diagnostics, from the one projection artifact;
- **lowering.** Readable generated Rust naming the concrete type argument, with representation
  conversion where the two statically known shapes differ, and no universal boxed value introduced to
  adapt types already known at compile time;
- **a settled position on object destinations**, per the §7.1 note above: either admit a declared
  Terrane class as a destination by emitting the derive its bound requires and proving the bound
  through the oracle, or decline object destinations with a stated reason that is not the retired
  structural-dependency one;
- **an explicit source-level descriptor argument only if destination context proves inadequate.**
  Rust-style angle-bracket type arguments are not added to the language.

Exit criterion: an accepted program selects owned scalar, optional, bytes, and aggregate results from
explicit Terrane destinations and retains them beyond the source object's immediate borrow. Rejected
cases prove unconstrained results, borrowed results, unsatisfied bounds, conflicting destinations, an
oracle `unknown`, and a value crossing suspension with a live borrow. Two dissimilar dependencies
witness the same destination-directed rule, one of them carrying a lifetime-parameterized bound, so
neither crate shape defines the implementation. Generated Rust names every concrete type argument
explicitly, compiles with warnings denied, and passes canonical validation where untouched lowering
already does.

Status: implemented on `destination-directed-projected-results` and generalized on
`feature/projection-gap-census`. Projection metadata retains a correlated set of result-only
generic parameters, one recursive result template, and complete per-parameter rendered bounds;
semantic analysis structurally selects the complete substitution only from a written binding,
argument, field, or return destination and records exact cached oracle evidence.
Projection-history format 4 also records any exact, lock-resolved crates.io bound-owner dependency
added to the generated graph and groups member names by namespace to bound lock-file size and churn.
`projected-serde-json-result` exercises `serde_json::from_str` with an
argument-bearing `int64` destination and a lock-pinned transitive `serde_core` bound.
`projected-destination-results` exercises a renamed higher-ranked lifetime-bound owner, a nested
`BTreeMap<String, T>` template, and nonempty scalar, optional, bytes, list, map, and set conversion
with canonical generated Rust. `projected-correlated-destination-results` executes a
three-parameter nested aggregate result and proves that generated wrapper declarations, native
turbofish arguments, semantic substitutions, and result conversion preserve one jointly selected
parameter order. `projected-result-without-destination`,
`projected-result-incompatible-template`, `projected-result-conflicting-destinations`,
`projected-result-unsatisfied-bound`, `projected-result-unknown-bound`, and
`projected-result-borrowed` cover the destination, proof, and ownership declines;
`projected-result-source-object` fixes the source-object decision, while the existing
`projected-async-sink-suspended-borrow` case retains the suspension borrow boundary.
Source-declared object destinations are explicitly declined because no dependency-authored
conversion contract exists; this decision has no structural dependency on a serialization crate.
Rust-style source generic arguments remain absent.

### Milestone 25.3 — Foundational floating-point surface

Both floating widths expose the complete non-scientific scalar surface: roots and powers; cancellation-resistant exponentials and logarithms; direct and inverse trigonometry; sign, clamp, fractional, classification, adjacent-value, decomposition, and exact binary-scaling utilities; and canonical descriptor constants. Floating results preserve receiver precision. Direct target operations and compiler-owned bit-exact scalar support implement the settled NaN-selection, signed-zero, infinity, domain, overflow, underflow, rounding, accuracy, and target-reproducibility contracts without a scientific dependency. Canonical, warning-free accepted conformance exercises every member and representative IEEE boundaries on `float32` and `float64`; rejected cases cover receiver, property/method kind, arity, and inadmissible argument types, while the accepted case proves cross-width and integral-parameter coercion.

Performance boundary (not an approved implementation plan): `multiply-add` currently
delegates to Rust `mul_add` and must retain fused rounding. The portable benchmark
build does not enable a host-specific CPU or FMA feature; on targets without enabled
hardware FMA, this can require an out-of-line `fma` implementation. The gamma
benchmark's local profile observed that native path, and replacing explicit fused
operations with ordinary multiply/add reduced elapsed time, but this is not isolated
proof of the call's cost. The benchmark's tolerated non-fused arithmetic is not a
compiler fix and must not become a silent rewrite of `multiply-add`.

Revisit if fused operations remain a material hotspot: compare exact generated
instructions/call paths with and without supported FMA target features, retain a
portable baseline, and measure identical workloads in both lane orders. Any future
target-CPU opt-in needs an explicit deployment/portability contract; any alternative
lowering must preserve fused-rounding and IEEE exceptional-value behavior on targets
without FMA. Neither a new target-selection option nor a software-FMA optimization
is committed work by this note.

### Milestone 26 — Remaining concurrency and system adapters

Milestone 25.2 already established the package `[profile]` model, validates declared dependency
effects against it, and gives projected Rust crossings explicit receiver, error, and panic contracts.
This milestone applies that shared capability model to the remaining standard and system surfaces;
it does not reopen the dependency-projection contracts or the explicitly deferred embedded targets.

Deliver:

- channels, mutexes, read/write locks, atomics, and thread-local objects as library objects over the milestone 19 core;
  These objects synchronise tasks or host threads supplied by the milestone 19 executor/runtime
  boundary; they do not add thread creation, joining, grouping, affinity, or system lifecycle;
- capability enforcement for standard and system facilities under the existing package profile;
- the remaining authored Rust and system adapters, excluding dependency-projection crossings already
  delivered by milestone 25.2, with explicit ABI, lifetime, ownership, and error-translation contracts.

Exit criterion: each new surface enters under the selected capability profile with typed objects and
explicit operational contracts, deterministic lowering, and compiled and run evidence. A forbidden
standard or system capability is rejected with a Terrane diagnostic. No surface is represented as an
empty compiler-owned name to make the map look complete.

Implemented evidence: `/core/concurrency` provides integer mutex and read/write-lock cells, typed
`atomic-int64` memory ordering, and per-existing-host-thread local integers over opaque shared host
identities. Generated Rust delegates synchronization and defensive operation-specific ordering
validation to the support crate without exposing host handles. This is the host-synchronization ABI
boundary permitted by delivery principle 9. Terrane retains the object model and error translation
above that boundary. Arbitrary guard-scoped critical sections and non-integer generic cells remain
deferred rather than being implied by these names. The milestone's earlier integer-only host
channel has been removed and superseded by the compiler-owned typed async channel contract recorded
under milestone 19 Phase C.

Bundled core imports are checked against `[profile]`; `S2032` names the profile, forbidden
capability, imported namespace, and importing namespace. The complete gate map is recorded in the
language specification and concise reference. `/core/process::process-host-name` demonstrates the
remaining owned system crossing: its host ABI returns no borrowed value or handle, translates host failures,
and preserves non-Unicode platform names in the existing `native-string` representation. Rust's
standard library has no portable host-name query, so its maintained layer uses the audited
`hostname` crate only for host retrieval and non-Unicode OS-string conversion.
Accepted canonical-Rust package cases compile and run both restricted-profile surfaces, focused
rejected cases prove both gates and message metadata, and support tests exercise cross-thread shared
state, every atomic ordering class, and thread-local isolation plus stale-owner cleanup.

### Milestone 26.1 — Structured error sites and compact values

Deliver:

- compiler-owned, deterministic per-program `TerraneSite` allocation with logical-file,
  enclosing-callable, and exact source-range tables;
- readable generated-Rust comments at every site use and table row, preserved by canonical-Rust
  formatting;
- a 16-byte error header containing kind, immutable origin, and optional boxed detail, with lazy
  built-in messages and detail allocation only for message, cause, or propagation frames;
- type-distinct helpers for fresh failure attribution and existing-error propagation;
- namespace-qualified descriptor identity for user throwables and dependency failures;
- accepted runtime coverage for origin/frame ordering and same-name cross-namespace catch identity,
  plus existing rejected throwable-contract coverage and compile-time representation assertions;
- rejection of tagged-pointer packing until binary size is a hard target constraint or profiling
  shows that its changed calling convention matters.

Exit criterion: every accepted throwing program compiles with warnings denied; fresh built-in
failures resolve to the exact raising range without allocating frame storage; propagation retains
that origin and appends caller frames in order; custom catches match semantic descriptor identity;
and an alignment-controlled before/after sci-maths run shows no unexplained runtime change.

Implemented evidence: generated Rust carries dense site tables with logical paths and range ends,
uses site comments that survive canonical formatting, and compile-time asserts both
`TerraneError` and `Result<i64, TerraneError>` at 16 bytes on the supported x86-64 target. The
`structured-error-origin-and-frames`, `uncaught-detailed-coercion`, and
`namespace-qualified-throwable-identity` exercise table-based rendering, preservation of structured
built-in detail, propagation order, and distinct same-name throwable descriptors.
The follow-up `structured-legacy-failures` case closes the remaining legacy failure path: implicit
fixed-width and float narrowing, including conversion at callable arguments, unbounded-integer
division, and float-to-integer rounding are catchable at their raising callable and propagate
through the same structured site helpers. Effect inference derives failures from destination
contexts rather than only explicit `.coerce` syntax. Generated run fixtures contain no
`unwrap_or_fail` emissions; uncaught legacy cases now render their exact raising range.
Tier 3 remains deliberately unimplemented: its generated `unsafe`, manual ownership, and custom
trait implementations are not justified by the measured code-size benefit alone.
The required sci-maths validation used
`-C llvm-args=-align-all-nofallthru-blocks=6` for both compilers, two warmups, and seven measured
runs. A first baseline-then-implementation sequence showed an apparent 6.2–12.5% improvement;
repeating the baseline after the implementation reduced the comparison to -3.7–+1.0%, with every
before/after range overlapping. The reversed control therefore identifies the first result as
ordering/environment noise, not a performance benefit of this work.

### Milestone 27 — Structured logging

Written in Terrane over the minimal Rust core, per delivery principle 9. Each layer implemented in Rust states which of the four justifications applies; everything above it is Terrane.


Deliver:

- an imported, capability-gated `logging` package with named and default loggers and `debug`, `info`, `warning`, and `error` operations;
- immutable field and context enrichment, with fields retaining keys, values, source context, and severity rather than being flattened to text;
- an explicit `log-value` protocol, descriptor-driven redaction, and dot-separated logger hierarchies with filtering before expensive rendering;
- host- or profile-supplied sinks, bounded buffers with an explicit backpressure policy, and a fallback diagnostic sink that does not recursively log;
- an in-memory deterministic test sink with logical sequence numbers and controlled timestamps.

Exit criterion: structured fields survive to the sink unflattened, a secret-typed field is redacted by policy, and captured test output is byte-identical across runs.

Implemented policy, sink, typed-transport, and dependency-observability slice: `/core/logging` is
bundled behind the `logging` capability and supplies explicit logger construction, named
severities, immutable enrichment, hierarchical pre-render filtering, lazy `log-value` conversion,
secret-field redaction, compiler-injected event and field sources, controlled clocks, monotonic
sequence numbers, bounded deterministic memory storage, host console output, and an explicit
failing sink with nonrecursive fallback capture. Dropping policies expose their cumulative
`discarded-count`. `/core/logging/async` requires `threads`; `send-event` and `consume-events`
connect existing typed channel backpressure to an explicit sink consumer without adding a queue.
`structured-logging` proves rejected lazy values are not rendered, fields remain structured,
secrets are redacted before rendering, target and severity filters are independent, context copies
do not contaminate one another, memory drains are stable, and asynchronous sink backpressure and
failure terminate without recursive logging. `logging-bounds` proves observable drop-oldest and
reject policy plus logger field-count and encoded-byte bounds. The main case additionally proves
console selection is explicit.

`dependency-observability` projects a representative Rust crate that emits through both `log` and
`tracing`, installs their process-global bridge only through an explicit Terrane logger, and
captures both events in that sink. Direct `log` key-value visitation prevents facade field loss;
the tracing layer retains active span names and projected span fields; both retain dependency
target, module, file, line, and origin without claiming a Terrane source. The bridge subscriber is
available before global registration so an optional remote-reporting layer can share it, while an
absent integration adds no layer or work. The generated crate names only the exact projected
adapter dependency it calls directly. `logging-capability` proves profile denial.

### Completed portion of Milestone 32.1 — Projection artifact foundation

Projection artifacts have an exact identity envelope, SHA-256 payload validation, exact-match acceptance, and a resolution chain covering cache, optional trusted-HTTPS publication, bundled-source skip, and local rustdoc fallback. Every source attempt and result is recorded in the ignored `.trn/projection-cache.json` with stable origin, rustdoc format, projection schema, cache identity, content hash, and explicit failure reasons. Local rustdoc remains the ground-truth fallback.

### Milestone 29.0 — Efficient removal and ordered collection traversal

Stateful services need to delete keyed state and traverse scalar values in
value order without rebuilding whole collections or moving policy into a Rust adapter. Extend the
existing value-semantic collection surface rather than introducing another collection family.

#### Source contract

Add map removal to both `map of Key, Value` and `unordered-map of Key, Value`:

```terrane
removed Value = values.remove; key
maybe-removed Value|none = values.remove.checked; key
```

The default child removes and returns the stored value or throws `missing-key` without mutating the
map. The `checked` child removes and returns the value when present and returns `none` without
mutation when absent. Neither form performs a separate source-visible lookup. A successful removal
transfers the removed value to the caller; discarding the result releases it at that site.

Resource-owning map values use move-only storage, so removal transfers the sole owner
of the stored resource under the same collection release rules. Copyable map values
retain the existing copy-on-write semantics.

An ordered `map` retains the relative insertion order of every remaining entry. Removing and later
reinserting the same key is a new insertion at the end. An `unordered-map` retains its existing
deterministic-unordered contract. A miss must not trigger copy-on-write separation. A successful
mutation separates shared backing storage exactly once, while a uniquely held map mutates its
existing backing storage. Removal is admitted only when the borrow checker can prove that every
outstanding element reference remains valid; otherwise it rejects the call. The language does not
declare that removal invalidates all element references merely because one backing representation
might move unrelated entries. An initial conservative proof may reject when it cannot establish
stability, but must leave room for more precise disjoint-key/path reasoning without a language
change.

Add stable in-place scalar ordering to `list`:

```terrane
values.sort;
values.sort.descending;
```

Both methods mutate and return the resulting list, matching existing copy-on-write list mutators.
Returning the receiver's resulting value is deliberate: it follows the language-wide collection
mutator rule rather than making sort a one-off in-place exception. In
`other = values.sort;`, `values` is mutated and `other` receives the same logical sorted value;
neither binding aliases source-visible collection identity, and a later mutation separates them
under ordinary copy-on-write semantics. The result is not the pre-sort value and sort does not
return `none`.
The default child orders ascending and `descending` orders descending. The admitted item
descriptors are exactly:

```text
int
int8, int16, int32, int64, int128
uint8, uint16, uint32, uint64, uint128
float32, float64
string
```

`float` is accepted because it resolves to the canonical `float64` descriptor; it is not an
additional admitted type. Even when every arm is numeric, optional and finite-union item types
reject. `bool`, collections, objects, references, resources, and caller-supplied comparator
callbacks also reject statically. This is an intentionally closed first contract, not permission
to route unsupported values through dynamic comparison.

Sorting is stable: values equal under the selected ordering retain their prior relative order.
Strings compare lexicographically by Unicode scalar sequence without normalization, locale, or case
folding; canonically equivalent strings with different scalar sequences may therefore sort
differently. Integers compare by mathematical value. Floating values use this explicit
deterministic policy:

- negative infinity, finite values, and positive infinity retain their numeric order;
- negative and positive zero compare equal, so stability preserves their input order;
- every NaN compares as one equivalent unordered category and is placed after all non-NaN values
  in both ascending and descending results; and
- NaN sign and payload never affect ordering because those details are not source contracts.

This policy must be shared by constant evaluation, semantic documentation, runtime support, and
generated Rust. It must not inherit host `partial_cmp` failure or expose Rust's NaN payload order.

`sort.descending` applies the descending comparison directly. It must not sort ascending and then
reverse: reversal would invert stable equal-value groups and move the NaN bucket to the front.
No non-mutating `.sorted` alias, map-by-key sorting method, ordered-tree collection, custom
comparator, collation object, or generalized ordering protocol belongs to this milestone.

#### Compiler and lowering work

Deliver:

- canonical `DescriptorContract` members and operation identities for `remove`,
  `remove.checked`, `sort`, and `sort.descending`; do not add a parallel collection-member table;
- receiver-, key-, item-, result-, and throwable-aware semantic checking, including static
  rejection of sorting unsupported item types and ordinary optional refinement of checked removal;
- effect summaries in which default removal can throw `missing-key`, checked removal is
  non-throwing, and sorting is non-throwing under the total policy above;
- borrow/reference validity proof, copy-on-write separation, move/release, reflection, and generated
  member metadata consistent with existing list removal and map mutation, without making one
  backing representation's blanket reference invalidation a source contract;
- ordered-map lowering that performs exactly one structural removal from the separated backing
  container while preserving the remaining insertion order, and unordered-map lowering with
  expected amortized constant-time removal;
- stable list sorting that mutates unique backing storage directly, separates shared storage once,
  performs no per-comparison allocation, cloning, formatting, boxing, or dynamic dispatch, and
  compares adaptive integers directly in their adaptive representation without narrowing or
  stringifying them; and
- readable source-mapped Rust whose helper selection is monomorphic for each admitted item type.

“One structural removal” does not mean one physical hash probe across the complete copy-on-write
path. Shared storage may be probed for presence before separation so a miss avoids cloning, then
removed once from the separated container. That internal probe is not a second source-visible
lookup or removal. Unique storage should proceed directly to the one removal.

Preserving ordered-map insertion order may require shifting the suffix after removal; that cost is
part of the ordered representation contract. It must not be implemented by reconstructing and
rehashing the whole map. Sorting may use linear temporary storage required by a stable
$O(n \log n)$ algorithm, but must not clone logical items per comparison or silently select an
unstable algorithm.

#### Evidence and boundaries

Add focused accepted cases for:

- present and absent default/checked removal on ordered and unordered maps;
- removal followed by reinsertion, ordered map views, iteration, and entry destructuring;
- removed destructor-bearing copyable values, observable destruction, copy-on-write aliases, and a
  unique map;
- ascending and descending integer, adaptive-integer, string, and floating lists;
- duplicate/equal values, signed zero, infinities, multiple NaNs, empty lists, and one-item lists,
  including a regression proving descending comparison is direct rather than ascending-plus-reverse;
- sorting a separated list without changing its preserved pre-sort alias, assigning the returned
  sorted value to another binding, and proving a later mutation separates the two sorted values; and
- using sorted map keys to drive deterministic ascending and descending lookup traversal.

Add focused rejected cases for unsupported sort item types—including all optional and union item
types—unknown sort children or arguments, wrong removal keys/destinations, resource-owning map
values under the existing collection restriction, removal when the compiler cannot prove
outstanding element references remain valid, and default removal without an admitted `missing-key`
effect. Retain the current diagnostics that tuples cannot mutate and maps do not expose list-only
members.

Record a reproducible performance witness over representative small and large maps/lists. It must
show that an absent removal performs no full collection clone, unique unordered removal is expected
amortized $O(1)$, ordered removal preserves order without rebuilding the whole map, and stable sort
scales as $O(n \log n)$ without per-comparison allocation. The witness establishes algorithmic and
allocation behavior, not a machine-specific latency threshold.

Exit criterion: source check, lowering, canonical generated Rust, runtime conformance, reflection,
documentation/reference synchronization, strict Clippy, the complete conformance matrix, and the
measured workspace suite all agree on the removal, ordering, lifetime, and performance contracts.


Implemented evidence: compiler-owned descriptors, inference, effect validation, ownership
diagnostics, and canonical Rust lowering now cover `map`/`unordered-map` `.remove` and
`.remove.checked`, plus stable `list.sort` and `list.sort.descending`. The collection runtime checks
a shared miss before copy-on-write separation, uses ordered `shift_remove`, stores unordered
map/set iteration positions beside their values, appends new unordered items, and repairs one moved
position after `swap_remove` for expected amortized constant-time insertion and deletion. List
ordering calls Rust's stable slice sort with monomorphic scalar comparators.

The `map-key-removal`, `stable-list-sorting`, and `collection-property-method-calls` run cases cover
returned and discarded values, checked and throwing absence, ordered reinsertion and views,
deterministic unordered traversal, calls through entry properties, copy-on-write aliases,
destructor-bearing values, every admitted scalar family, infinities, signed zeroes, multiple NaNs,
empty and singleton lists, expression results, and sorting map-key views.
Focused rejected fixtures cover argument and key errors, wrong destinations, missing throwable
admission, outstanding references, resource-owning maps, unsupported list items, unknown
collection-member children, and discarded mutations through temporary collection snapshots. The
removal-clone, unordered-removal-hash, unordered-insertion/set-removal-hash, and stable-sort
performance witnesses compare small and large collections while asserting absent shared removal
does not separate, unique removal does not clone values, unordered insertion and removal have
size-independent hash work, and stable sorting has bounded $O(n \log n)$ comparisons with no item
clones. The adaptive-integer
unit witness additionally asserts that a mixed `Small`/`Wide`/`Big` sort performs no
allocation-producing `as_big` materializations.

Compatibility note: Milestone 29.0 changes unordered traversal from the earlier stable-hash order to
append plus swap-fill order so both insertion and removal meet the expected amortized constant-time
contract. Programs must not treat prior unordered rendering or traversal order as stable; the
`collections-value-semantics` golden records the intentional transition.

Discarded temporary mutations use `T0128` with help directing callers to bind the returned
collection and explicitly store it back. Implicit element-place mutation is not part of this
milestone. The generated conformance workspace uses the same line-table-only debug profile as the
workspace so its shared target does not retain full-debuginfo copies of every generated binary and
runtime dependency.

### Milestone 29.1 — Heterogeneous asynchronous selection
**Status:** completed on `heterogeneous-async-selection`.

Implemented structured static `select` cases, typed heterogeneous result bindings, deterministic
activation-local rotating priority, transactional source-order construction, wake-driven polling,
reverse-order loser cancellation and draining, cleanup shielding and error replacement, resource
release, external cancellation, channel waiter removal, ownership/definite-assignment joins, borrow
collision diagnostics, and cooperative/native runtime integration. Focused accepted evidence lives
in `heterogeneous-select`, `select-pending-wakeup`, `select-terminal-cursor`,
`select-concurrent-activations`, `select-task-outcomes`, `select-async-closure`,
`select-case-control-flow`, `select-exclusive-case-move`, `select-definite-assignment`,
`select-loser-cleanup`, `select-cleanup-shield`, `select-resource-release`,
`select-error-propagation`, `select-external-cancellation`, `select-post-borrow-use`, and
`rust-dependency-async-function`; focused rejected fixtures cover the remaining syntax,
task-consumption, scope, ownership, assignment, and borrow boundaries.


Terrane async code needs to wait efficiently for the first of several differently typed operations
without polling, erasing results into a universal value, or hiding an application event loop in
Rust. Add a structured `select` statement whose cases retain their own result types and lexical
scopes.

#### Source contract

The initial syntax is:

```terrane
select
  case value int = await integer-task
    print; value
  case message = await receiver.receive;
    print; message.available
  case await shutdown-task
    return
```

`select` is a statement and contains at least two `case` clauses. Each case header contains exactly
one top-level `await` in one of two forms: `case await expression` or
`case binding = await expression`, where `binding` uses the ordinary binding grammar and may carry
an explicit type. Forms such as `case value = prefix + await operation` are not case headers. The
optional binding is initialized only in that case body and has the awaited result type; cases
therefore need no common result type or synthesized union. Omitting the binding explicitly
discards that case's successful value.
`select` is permitted only in an async function. Guards, an `else`/immediate
default, nested boolean combinations of awaits, priority annotations, and select-as-expression are
outside this milestone. Timeouts and process signals participate as ordinary task-producing APIs,
not special syntax.

All case awaitables and their ordinary argument effects are constructed exactly once in source
order before polling begins. On a construction-time failure, transition every already constructed
operation into cancellation before awaiting any cleanup, then drain those operations in reverse
source order; later cases are not constructed. If cleanup succeeds, the construction failure
propagates. If cleanup throws, its error replaces the construction failure under the ordinary
`finally` rule, while every constructed operation is still drained. A task binding moved into a
case is consumed when the select is constructed, regardless of which case wins.
Receiver/argument borrows and mutations retain their existing contracts; cases whose simultaneously
live futures require overlapping incompatible borrows or duplicate a linear value are rejected
before lowering.

Selection is wake-driven and deterministic. Each dynamic select site owns a cursor in its enclosing
function activation. The cursor is initialized to case zero. The first execution therefore begins
polling in source order. When a case is selected, the cursor immediately advances to the following
case and wraps; it advances before loser cleanup begins and remains advanced even if that cleanup
later fails. Construction failure, enclosing cancellation before selection, and a poll in which
every case remains pending do not advance it. Recursion and concurrent calls have independent
cursors.

During one selection poll, cases are visited from the cursor in wrapped source order. The compiler
supplies the same current task `Context` and waker to every case it polls. A conforming Rust future
that returns `Pending` remains responsible for arranging an appropriate wake; Terrane does not
claim that an opaque future registered one. The first ready case wins and later cases are not
polled. If every case is pending, the select remains pending without spinning. The rotated order is
the documented simultaneous-ready tie break and provides deterministic branch-selection fairness
among repeatedly ready cases at that one dynamic select site. It does not promise fairness between
executor tasks or make externally driven readiness deterministic. A loop that repeatedly selects
an immediately ready case need not suspend; executor scheduling and cooperative yielding retain
their existing runtime contracts.

A terminal successful, throwing, cancelled, or deadline outcome makes a case ready and advances the
cursor. Before awaiting any loser cleanup, transition every losing operation into cancellation so
one loser's finalizer cannot wait forever for another loser whose cancellation was never requested.
The transition step is non-throwing and does not await. After every loser has received that request,
drain them in reverse source order. Cleanup continues through every loser even after a
failure so no operation remains detached. A failure from losing cleanup replaces the pending winner
completion under the ordinary `finally` replacement rule. If multiple loser cleanups fail, each
later failure in reverse-source drain order replaces the prior pending completion; the final
replacement propagates deterministically and the winning case body is not entered.

The winning completion remains owned by select state until loser draining resolves. If cleanup
failure supersedes a successful resource-owning result, the case binding is never initialized and
the pending result is released exactly once. Any projected asynchronous finalization attached to
that release joins the same structured drain; its failure participates in the ordinary deterministic
replacement order rather than being dropped or detached.

Loser draining is shielded from repeated cancellation. An enclosing cancellation request arriving
after a winner was selected is recorded but cannot interrupt or re-enter the drain and does not
replace the already selected winner merely by arriving in this interval. If cleanup succeeds, a
successful winner enters its case body with the selected value intact; a throwing, cancelled, or
deadline winner propagates through the same path as ordinary `await`. The recorded request becomes
observable at the next ordinary cancellation point under the existing cooperative-execution
contract. If a successful body reaches terminal completion without another cancellation point, the
existing completed-plus-cancelled task outcome rule applies. If loser cleanup fails, that failure
replaces the winner while the cancellation request remains recorded. The cursor remains advanced
in every case.

If loser cleanup succeeds, the winning case otherwise uses exactly the result, error, cancellation,
deadline, and source traceback semantics of an ordinary `await` of that expression. Cancellation
of the enclosing select before any case wins does not advance the cursor: transition every case
into cancellation before awaiting cleanup, then drain them in reverse source order before
propagating. Cleanup failure applies the existing ordinary cancellation/`finally` replacement rule.
Cleanup is structured: no losing future, waiter registration, child, or projected finalizer may
remain detached after the statement resolves.

Structured cleanup is not transaction rollback. Selection preserves each operation's existing
cancellation contract and does not undo application or I/O effects performed before that operation
returned `Pending`. Compiler-owned operations document consumption and waiter behavior individually.
Projected operations reuse Milestone 28.2's operation/cleanup split and post-drop finalizer rules;
a shape that requires asynchronous post-drop cleanup but cannot separate its cleanup state or retain
the required runtime is declined before selection lowering. A plain Rust `Future` contract alone
does not imply rollback or asynchronous finalization.

Only the selected case body executes. Its binding and declarations are case-local. `return`,
`throw`, `break`, and `continue` have their ordinary meaning. Definite assignment after the select
uses the same all-reachable-branches rule as other branching control flow; assignment in only some
cases does not initialize an outer binding. An empty case body is valid.

#### Compiler and lowering work

Deliver:

- lexer/parser/formatter support for the structural `select` and `case` form, preserving exact
  indentation, source spans, and stable source-oriented diagnostics;
- semantic case result typing, case-local scopes, effect propagation, control-flow/reachability,
  definite assignment, ownership transfer, borrow overlap, and task/runtime requirement analysis;
- one semantic selection IR node containing ordered cases, each case's await expression, optional
  binding, body, source sites, result type, exact throwable set, and cleanup obligations;
- runtime-neutral lowering over `Future::poll`/`poll_fn` or an equivalently direct primitive rather
  than hard-coding Tokio syntax into semantic IR;
- monomorphic generated branch-result storage, stack pinning where the concrete future permits it,
  and no universal boxed value, heterogeneous result vector, serialization, random choice, busy
  loop, blocking thread, or avoidable heap allocation;
- one waker path and an explicit per-activation round-robin cursor initialized to zero, advanced
  immediately after selection only, and retained across repeated execution of the same select site
  without becoming program-global;
- two-phase cancellation lowering that first transitions every affected operation into cancellation
  without awaiting, then drains cleanup in deterministic reverse source order;
- pending-completion state that owns a selected result through loser draining, releases a
  superseded result exactly once, and applies deterministic ordinary-`finally` replacement for
  construction, winner, cancellation, and cleanup failures;
- shielded loser draining that records repeated/enclosing cancellation without re-entry and exposes
  a post-selection request only at the next ordinary cancellation point after the winning body
  begins;
- explicit per-operation cancellation semantics rather than a false selection-wide rollback
  guarantee, reusing Milestone 28.2's projected operation/cleanup separation and admission rules;
- deterministic loser cancellation and finalizer draining integrated with the existing
  cancellation context, task scopes, channel waiter removal, deadlines, dependency futures, and
  projected async finalizers; and
- source maps and trace frames that identify the selected await and failing cleanup/release sites
  and preserve failures from construction, polling, cleanup, result release, and the winning body.

The compiler may generate a local enum whose variants carry each case's concrete success value, but
that enum is lowering-only and never becomes a Terrane union or reflection-visible type. Polling
must stop at the first ready case so a losing receive cannot consume data in the same poll after a
winner is known.

#### Evidence and boundaries

Use controlled Terrane and projected-Rust fixture operations rather than depending on wall-clock
timing. Add accepted runtime cases for:

- every constructed operation receiving cancellation before the first drain after construction
  failure, and every case receiving it before the first drain after pre-selection enclosing
  cancellation;
- differently typed success results with case-local bindings;
- channel receive versus task completion, including a genuinely pending wakeup;
- first-run source-order ties and repeated always-ready cases proving branch-selection rotation,
  without claiming executor-task fairness;
- cursor advancement immediately on successful/error/cancelled/deadline selection, including when
  later cleanup fails;
- no cursor advancement on construction failure, all-pending polls, or enclosing cancellation
  before selection;
- exactly-once case construction, the same supplied poll `Context`/waker, and no polling of later
  cases after a winner;
- every loser receiving cancellation before the first loser drain, including a finalizer that waits
  for a sibling to observe cancellation;
- cancellation and reverse-order cleanup of losers before the winner body;
- one and multiple throwing loser cleanups proving replacement order, continued draining, skipped
  winner bodies, and retained cursor advancement;
- cancellation arriving after selection while loser cleanup is pending, proving shielded drain,
  intact winner delivery, and observation at the next ordinary cancellation point;
- a resource-owning winning result followed by loser-cleanup failure, proving the uninitialized
  binding and exactly-once release/finalization of the superseded result;
- a cancellation-unsafe fixture that performs visible partial work before `Pending`, proving that
  structured drain does not promise rollback;
- a throwing winner, a cancelled winner, a deadline winner, and cancellation of the enclosing
  select while every case is pending;
- projected futures with asynchronous finalizers and no finalizer/runtime shutdown race;
- branch-local `return`, `throw`, `break`, and `continue`, plus outer definite assignment only when
  every reachable case initializes the binding; and
- nested selects and independent cursors across recursion and concurrent function activations.

Add rejected cases for fewer than two cases, use outside async code, a case without exactly one
top-level await in either permitted header form, invalid binding destinations, incompatible
simultaneous borrows, duplicated linear inputs, post-select use of moved task bindings, unsupported
guards/defaults, and attempts to use `select` as an expression.
Diagnostics must point to the case and the conflicting declaration/use rather than
to generated runtime support.

The runtime witness must prove zero progress without a wakeup, bounded poll counts under repeated
wakes, removal of losing channel/socket waiters, deterministic tie behavior, and completion of all
cleanup before executor shutdown. Exercise the feature under both the dependency-free cooperative
path and the selected native runtime when projected futures require it.

Exit criterion: heterogeneous cases execute through one structured source construct with exact
typing, deterministic fair wake-driven selection, complete ownership/cancellation/finalizer
behavior, readable canonical generated Rust, focused accepted/rejected coverage, synchronized
specification and manual reference material, strict Clippy, the complete conformance matrix, and
the measured workspace suite.

### Milestone 29.2 — Runtime-independent lowering goldens
**Status:** completed on `runtime-independent-lowering-goldens`.

`Compilation::review_rust` now renders ordered runtime-source and vendored-support manifests followed
by program-owned lowering, while standalone Rust, split generated files, canonical validation, and
source associations retain their prior contract. The current conformance harness persists split
lowering artifacts on ordinary focused or corpus-wide runs, with Git diffs as the review signal.
Projection histories are disposable caches, not tracked goldens; no golden-update flag is needed.

The initial migration reduced 271 `lower.rs` files from 167,829 lines to 65,605. Review correction
then restored generated reflection and error-site tables, producing a final 133,526-line corpus;
257 goldens changed, 165 again pin `pub static SITES`, and the churn summarizer reported 135 unique
changed-line hunks. A comment-only `runtime/async_native.rs` probe followed by corpus-wide
regeneration changed zero goldens. `docs/summarize-golden-churn.py` emits YAML containing each
unique hunk once with its affected file count and paths.


Before this milestone, every accepted conformance case pinned standalone generated Rust in
`lower.rs`: the program lowering concatenated with every runtime support module the program
selected (`src/runtime/*.rs`, included verbatim through `pipeline.rs`). Roughly half of a
typical golden is therefore a copy of tracked compiler source. A one-line change to
`runtime/async_native.rs` regenerates every fixture that selects the native async runtime, the
regeneration commit shows the same hunk dozens of times, and a reviewer cannot tell from the diff
whether a lowering shape changed or only the shared runtime did. Over three hundred commits have
touched `lower.rs` files; most of that churn carries no review information. The goldens exist so
that lowering shape is reviewed output, not snapshots accepted blindly (§5.1); this milestone makes
them assert only what the program's own lowering decides.

Moving the goldens to another repository is rejected: it breaks atomic commits between a lowering
change and its evidence, and it moves the churn rather than removing it.

#### Golden contract

`RenderedProgram` already renders the support modules and the application as separate fragments.
The conformance golden becomes the program-owned rendering plus a runtime manifest:

```rust
// Generated deterministically by Terrane <version>.
// Runtime support: async_native.rs, executor_local.rs, channels.rs, tasks_native_local.rs
// Vendored support crates: terrane-int-support, terrane-scalar-support
<generated reflection and error-site tables, then source-module lowering>
```

The manifest names the runtime source files in the order the pipeline concatenates them, so a
program that starts or stops selecting a runtime module still changes its golden, while an edit
inside a runtime module changes only that tracked source file. Runtime modules are never copied
into a golden again. The standalone rendering that `terrane rust` writes and that canonical-Rust
validation compiles is unchanged; the distinction is between the review rendering and the
split files persisted by the current harness. The compiler exposes the review rendering on `Compilation`
rather than the harness pattern-matching support text, so formatting of the concatenated file
cannot drift from the fragments.

Existing goldens are migrated by one regeneration commit that contains nothing else; its body
records the line count before and after.

#### Regeneration discipline

- Use a conformance filter for focused regeneration and select the whole corpus deliberately
  for broad verification. Projection caches are regenerated in disposable staged packages,
  not compared against tracked package inventories.
- Add `docs/summarize-golden-churn.py <git range>`: it collapses identical hunks across all changed
  `lower.rs` files and prints each unique hunk once with the number of files it appears in, so a
  regeneration is auditable as "1 unique hunk × 25 files" rather than by reading 25 diffs. Its
  output belongs in the body of the commit that regenerates the goldens.
- Goldens are regenerated in the same commit as the lowering change that caused them, never in a
  separate refresh commit, and that commit's body states the cause. The scoreboard-refresh commit
  described in `docs/MEMORY.md` records the summarizer output for the branch.

#### Evidence and boundaries

- A fixture that only exercises behaviour still keeps its golden; the point is to make goldens
  cheap, not fewer, because the unrelated fixtures are the ones that catch an unintended shape
  change.
- A comment-only edit to `runtime/async_native.rs` followed by the full conformance suite
  regenerates zero goldens in a corpus-wide run; a change that adds a runtime module
  to a program's selection changes exactly that program's manifest line.
- The `select` block-scoping change on `heterogeneous-async-selection` (`1790be1c`) is the
  reference example of churn that must survive: rerunning it against the migrated goldens still
  regenerates every select fixture, and the summarizer reports one unique hunk.
- Source associations for debugging and diagnostics (§6.5, Milestone 30.2) keep their offsets into
  the standalone rendering; the review rendering is not used for anything but comparison.

Exit criterion: no `lower.rs` contains runtime support text; each golden carries a runtime manifest
line; a runtime-only edit regenerates no goldens; the summarizer reproduces the `1790be1c` churn as
one hunk; and the full suite, canonical-Rust validation, and strict Clippy pass at the migration
commit with the scoreboard refreshed there.

### Milestone 29.3 — Native clocks, timers, tickers, and process signals
**Status:** completed on `native-time-and-process-signals`.

Terrane needs one portable service-time surface whose public values, policies, cancellation, and
diagnostics belong to the language rather than to whichever Rust runtime an application happens to
project. Implement `/core/time` and `/core/process-signals` as bundled Terrane packages over the
smallest irreducible clock, timer-registration, signal-registration, and wakeup host boundary.
This is language infrastructure in its own right, not an adapter for one application.

Milestone 29.1 supplies composition: sleeps, ticker waits, and signal waits are ordinary typed tasks
which participate in `select` without timer-, timeout-, or signal-specific control-flow syntax.

#### Exact time values

Deliver three distinct identity-less values:

- `duration`: an exact non-negative elapsed quantity stored canonically as arbitrary-precision whole
  seconds plus a nanosecond component in `0..999_999_999`;
- `monotonic-instant`: an opaque, comparable point in the current program runtime's monotonic clock
  domain, never serializable or interpretable as civil time; and
- `instant`: a UTC wall-clock point represented as signed Unix seconds plus a canonical nanosecond
  component, suitable for persistence and structured output but never for scheduling.

The initial duration construction surface is:

```terrane
one-second duration = duration::seconds; 1
quarter-second duration = duration::milliseconds; 250
precise duration = duration::microseconds; 50
minimum duration = duration::nanoseconds; 1
```

Each factory takes one exact `int`. A negative input rejects statically when constant and otherwise
throws `invalid-duration`; no factory accepts floating values or silently rounds. Duration exposes
whole `.seconds`, canonical `.nanoseconds`, exact `.total-nanoseconds`, `.add; other`,
`.subtract.checked; other`, and `.multiply; non-negative-int`. A negative multiplier follows the
same rule: reject when statically known and otherwise throw `invalid-duration` without producing a
value. Addition and non-negative multiplication remain exact. Checked subtraction returns `none`
rather than constructing a negative duration. Zero is a valid duration, sleep input, and multiplier,
but not a valid ticker period.

Monotonic instants compare and support `.duration-until; later -> duration`; reversed dynamic
operands throw `invalid-duration`. Wall instants compare and expose signed Unix seconds plus a
canonical nanosecond component.
Wall and monotonic instants never compare, subtract, or convert to one another. Monotonic values are
valid only within the runtime activation that produced them. Ordinary in-memory calls and returns
between Terrane packages in that same activation may carry them, as may compiler-owned core/runtime
support. Persistence, document encoding, arbitrary foreign projection/ABI crossing, and use by
another program/runtime activation reject.

No calendar date, local time, time zone, daylight-saving rule, leap-second presentation, parsing, or
formatting belongs to this milestone. Those remain the separate civil-time surface anticipated by
`docs/surface-v1.md`.

#### Clock, sleep, and deadline contract

`/core/time` exports an explicit imported `clock` object:

```text
clock::wall;                           -> instant
clock::monotonic;                      -> monotonic-instant
clock::sleep; duration                 -> async none
clock::sleep-until; monotonic-instant  -> async none
clock::interval; duration              -> ticker throws invalid-duration
clock::deadline; duration              -> deadline
deadline::at; monotonic-instant        -> deadline
```

A `deadline` is an identity-less, copyable, reusable value containing one exact
`monotonic-instant` target in the same runtime domain:

```text
deadline.expires-at -> monotonic-instant
deadline.remaining; -> duration|none
deadline.expired    -> bool
```

`clock::deadline; duration` reads the monotonic clock and captures its exact target immediately when
called; later use never recomputes `now + duration`. `deadline::at` retains the supplied target after
proving the runtime domain. A past or exactly current target is valid, reports `expired` true
and no remaining duration, and makes an attached operation immediately eligible to observe its
deadline. Deadline values inherit monotonic instants' runtime-domain, persistence, document, and
foreign-ABI restrictions.

The deadline stores its exact semantic target independently of any bounded host `Instant`.
Comparison, `.remaining`, child-deadline combination, ticker `scheduled-at`, and expiration checks
operate on that exact target. Only the next wake registration converts a bounded chunk to a host
timer, so chunking cannot overflow the semantic deadline or alter ordering.

A sleep deadline is captured when its async task is constructed, before first poll. Zero-duration
sleep becomes ready on its first poll without registering a timer or spinning. A positive pending
sleep registers one wake-driven timer operation. Cancellation removes that registration before
ordinary Terrane `finally` processing; a ready sleep selected before cancellation is completed
work. `sleep-until` completes immediately when its authored monotonic instant is not later than the
current monotonic time.

Every timer and deadline uses monotonic time. Moving the wall clock backward or forward cannot
alter its readiness. The runtime may break a duration larger than one host registration range into
chunks, but may not narrow, wrap, clamp, poll periodically, or surface target-dependent maximum
durations. No sleep receives one blocking thread.

Replace provisional integer-millisecond deadline parameters throughout compiler-owned APIs with
`duration` or `deadline`, including task-scope/child-scope construction and network/process
operation options. This is a clean cutover: migrate every caller, fixture, descriptor, reflection
record, and manual entry and remove the integer aliases. A child's effective deadline remains the
earlier of its inherited and requested monotonic deadlines.

#### Ticker contract

`clock::interval; period` constructs a linear `ticker`, anchored at construction time. Its first tick
is scheduled one period after that anchor:

```text
ticker.next;     -> async tick
ticker.destruct; -> none

tick.scheduled -> monotonic-instant
tick.observed  -> monotonic-instant
tick.count     -> int
```

The first contract has one fixed missed-tick policy: coalesce missed emissions while retaining the
original schedule. When observation is late by one or more periods, `.next` returns the most recent
tick not later than observation and the exact number of expirations represented by that delivery,
then schedules the following tick from the original anchor. It never emits an immediate burst merely
to replay every missed period.
Ticker index and schedule arithmetic remain exact even when an interval spans more than one bounded host
timer registration: lowering registers successive wake chunks toward the exact scheduled instant
without narrowing the period, accumulating repeated-addition drift, or changing which tick is due.

Only one `.next` may borrow one ticker at a time. Cancelling a pending `.next` unregisters its waiter
without advancing the schedule or consuming a not-yet-ready tick. Once `.next` is ready and selected,
that tick is completed work. `destruct` consumes the ticker, removes its registration, and runs no
detached cleanup. Drop is a non-graceful resource release that still unregisters; authored orderly
shutdown also consumes the linear ticker with `destruct`.

Burst, delay-from-observation, cron, wall-clock alignment, jitter, retry, and backoff policies are
outside this milestone.

#### Process-signal contract

`/core/process-signals` exports selected, linear, single-consumer subscriptions:

```text
process-signals; selected-set -> process-signal-subscription throws process-signal-error
subscription.next;            -> async process-signal-event throws process-signal-error
subscription.close;           -> none

process-signal::interrupt; -> process-signal
process-signal::terminate; -> process-signal
process-signal::hangup;    -> process-signal
process-signal::quit;      -> process-signal

process-signal-event.signal      -> process-signal
process-signal-event.count       -> int
process-signal-event.sequence    -> int
process-signal-event.observed-at -> monotonic-instant
process-signal-event.overflowed  -> bool
```

Each event names exactly one selected kind. Arbitrary signal numbers, synchronous source callbacks,
and platform-specific signal-handler objects are not source surface. Supported target adapters map
the four public kinds to their corresponding `SIGINT`, `SIGTERM`, `SIGHUP`, and `SIGQUIT` events.

A subscription observes only later broker events. Operating systems may coalesce standard signals
before invoking Terrane's host handler, so neither the broker nor `count` claims to reconstruct how
many signals another process attempted to generate. Cross-kind order before host observation is
likewise unspecified.

The named counting boundary is admission into the host adapter's fixed-width, async-signal-safe
per-kind counter. Each successfully admitted handler notification contributes one. If that counter
saturates before the broker drains it, the handler performs no unbounded work: it retains the
saturated count, sets the corresponding overflow flag, and wakes the broker. `overflowed` therefore
means that at least one additional host-handler notification was not represented in `count`.

The broker fans each drained notification batch to every active subscription. Per subscription it
retains at most one pending event slot for each kind. Repeated admitted batches increment that
slot's arbitrary-precision Terrane `count`; this remains exact for notifications admitted at the
named boundary. The storage bound is four event slots plus counters whose byte size may grow
logarithmically with a delayed consumer—it is not a constant-byte promise.

The delivered count is the number of admitted notifications represented by that event.
`observed-at` is the monotonic time at which the broker first admitted a notification into that
pending subscription slot; later coalescing does not change it. Once `.next` successfully delivers
the event, that kind's count and overflow flag reset. A later notification starts a new pending
event and is never folded retroactively into the delivered one. `.next` chooses the kind with the
earlier first broker-observation time, using the broker's deterministic sequence to break an equal
timestamp. Host observation remains external input; controlled test adapters supply it
deterministically.

Adding the first subscription for a kind captures that kind's current host disposition and installs
Terrane's handler. Closing one subscription cannot affect another; when the last interested
subscription for a kind closes, the broker restores exactly the disposition captured when it took
ownership of that kind. Closing the final subscription also joins the broker worker. Foreign code
that mutates an owned disposition crosses an unsupported interoperation boundary: Terrane does not
promise to preserve or merge that later mutation. Such integration must be mediated through an
explicit future Terrane-managed facility. An upstream runtime signal stream whose drop leaves the
process disposition installed does not satisfy this contract; the selected adapter must
deliberately own capture, installation, and restoration.

Cancelling a pending `.next` removes only its waiter and does not consume its retained event. The
host handler itself may
only perform async-signal-safe notification; it never allocates, takes an ordinary lock, executes
Terrane code, runs cleanup, or decides application shutdown policy. The broker transfers notification
onto the selected runtime before constructing Terrane values or waking subscriptions.

Receipt never implicitly cancels a task scope and a repeated signal never hard-exits by language
policy. Programs decide whether the first event starts graceful shutdown and whether a later count
escalates. With no active subscription, the target's normal process behavior applies.

#### Capabilities, implementation, and lowering

`/core/time` requires the existing `clocks` target capability. `/core/process-signals` requires a
new narrow `process-signals` capability rather than the broader process-spawn capability.
Unsupported targets reject the import/use statically; they do not return fabricated time, create a
forever-pending task, or silently omit one signal kind.

Implement and commit this milestone in three evidence-bearing checkpoints: exact duration/instant
values plus typed deadlines and caller migration; wake-driven sleep plus ticker scheduling; then
the separately failure-prone process-signal broker. Do not hide an unfinished later checkpoint
behind a completed earlier surface or mark 29.3 done until all three share the final contracts.

Rust/platform support is justified only at the syscall/ABI and executor-wakeup boundary. It owns:

- reading wall and monotonic clocks;
- registering, cancelling, and waking runtime timers;
- async-signal-safe target handler installation and restoration;
- fixed-width saturating per-kind host notification counters plus overflow flags;
- funneling admitted process notifications onto the selected executor; and
- the four pending event slots and arbitrary-precision subscription counts whose update cannot
  safely live in a signal callback.

Bundled Terrane source owns constructors, checked arithmetic, ticker scheduling policy, signal
classification/coalescing policy, object interfaces, capability diagnostics, and integration with
tasks, scopes, `select`, structured errors, and logging. Core packages use the ordinary dependency
mechanism and receive no privileged projection path.

Semantic IR records generic requirements—clock access, wake support, local/transferable execution,
and process-signal support—without naming Tokio or another runtime. Native lowering selects exactly
one adapter already chosen for the program. Sleep, ticker, and signal tasks use one current
`Context`/waker, never a polling loop, one-thread-per-operation fallback, hidden second runtime, or
unbounded queue. All public types and members come from canonical descriptor contracts shared by
semantic checking, reflection, lowering, completion, and hover.

#### Deterministic evidence and boundaries

Milestone 29.3 provides a compiler-controlled platform clock hook proving wake-driven sleep and
no-early-completion behavior without production test-control entry points. Exposing explicit clock
advancement and signal injection through Terrane-level conformance is deferred to Milestone 30.1;
the current real-host sleep/ticker case is smoke coverage, not the primary semantic oracle. That
adapter completion must add accepted cases for:

- every duration factory, normalization boundary, exact arithmetic, checked negative subtraction,
  and constant/dynamic rejection of negative construction or multiplication;
- immediate deadline capture, reuse, expired/past targets, exact target comparison beyond one host
  registration range, same-runtime package passage, and rejected foreign/runtime-domain crossing;
- wall time moving backward and forward while monotonic sleep, deadlines, and tickers remain
  unaffected;
- zero, positive, already-expired, cancelled, and host-registration-spanning sleeps with no early
  completion;
- timer registration removal, no progress without a wake, bounded poll counts, and cleanup before
  executor shutdown;
- ticker first-fire alignment, late observation, multi-period skip, exact long-run alignment across
  bounded host wake chunks, cancellation, destruct, and drop;
- controlled interrupt and termination delivery, operating-system pre-handler coalescing,
  host-counter saturation/overflow, broker-admitted counts, first-observation timestamps,
  post-delivery count/overflow reset, cross-kind ordering, multiple subscriptions, cancellation,
  close, and exact restoration of the initially captured disposition after the last close;
- `select` across task completion, sleep, ticker, and signal cases, including simultaneous readiness
  and losing-operation cleanup;
- migration of task-scope, child-scope, networking, process, and test timeout callers from
  provisional integer milliseconds to `duration`/`deadline`; and
- compile-time capability rejection plus one real subprocess SIGINT/SIGTERM smoke scenario on each
  supported host family.

Add rejected cases for float or negative duration construction, zero ticker periods, mixed
wall/monotonic operations, cross-runtime or persisted monotonic instants, overlapping ticker or
subscription waits, use after destruct/move, unavailable capabilities, arbitrary signal numbers, and
attempts to use signal handlers as source callbacks.

The completed controlled adapter must expose explicit advancement and signal injection to compiler
and Milestone-30.1 test infrastructure without becoming an ambient production clock. Production
builds must not contain test-control entry points. The existing platform hook is the first half of
that adapter; Milestone 30.1 owns its Terrane test-harness exposure. A runtime witness must
demonstrate that the selected native timer and signal adapter introduces no busy polling, detached
tasks, leaked registrations, or shutdown race.

Exit criterion: exact time values, wake-driven sleeps, typed deadlines, aligned tickers, and semantic
interrupt/termination subscriptions compose with ordinary `await`, task scopes, cancellation,
`finally`, and Milestone-29.1 `select`; all provisional integer timeout callers are migrated; source
and full/concise specifications, implemented surface, manual reference, capability tables,
reflection, and tooling agree; focused conformance, real-host smoke coverage, strict Clippy, the
complete conformance matrix, and the measured workspace suite all pass.

### Milestone 30.0 — Compiler-backed source intelligence and structural tooling
**Status:** completed on `compiler-backed-source-intelligence`.

Terrane already owns recovered syntax, retained tokens/trivia and byte spans, canonical semantic
descriptors, generated-Rust source associations, and an initial language server. Turn that internal
foundation into one versioned source-intelligence service used by the compiler CLI, language
server, test discovery, editors, refactoring tools, and coding agents. Do not introduce a second
parser, resolver, formatter authority, or public serialization of internal Rust structs.

#### Public trees, snapshots, and identities

Expose two deliberately different read-only projections:

- a lossless syntax tree containing exact tokens, trivia, indentation, punctuation, named child
  fields, byte spans, and explicit complete/error/recovery state, available even when semantic
  analysis cannot complete; and
- a compact semantic tree containing resolved declarations/references, canonical symbol and
  descriptor identities, authored and inferred types/effects/invocation modes, ownership and
  capability facts, diagnostics, and optional build-bound generated-Rust associations.

Neither tree is lowering IR. Generated Rust remains the readable public realization, while the
public schemas remain independently versioned projections whose fields are chosen for consumers.
`SyntaxTree::normalized` remains a parser-golden representation and is not promoted accidentally
into the compatibility contract.

Every response carries compiler version, public schema version, immutable snapshot ID, logical
source URI, source content hash, and canonical UTF-8 byte offsets. A package-semantic snapshot also
identifies manifest and lock inputs, target, profile/capabilities, dependency projection artifacts,
and analysis options. Unsaved editor overlays are explicit snapshot inputs; a query never silently
substitutes disk contents for an open overlay.

Syntax-node IDs are deterministic only within one snapshot. Canonical semantic symbol and
descriptor identities are distinct from positional node IDs and retain namespace-qualified owners,
aliases, applied interfaces, and inherited/projected members. Generated spans carry a separate
build identity and are unavailable in parse-only snapshots. No public promise makes node IDs stable
through arbitrary edits.

Facts report `known`, `unresolved`, `invalid`, `not-yet-analyzed`, or `unsupported` availability.
Unavailable types, exact throwable sets, reference indexes, ownership facts, or generated spans are
never represented as empty/default values. Semantic queries reuse the compiler's canonical
`DescriptorContract` and package analysis rather than rebuilding member inventories from names.

#### Query protocol and language-server consolidation

Provide one shared in-process query engine plus:

- a versioned JSON-lines stdio service, initially invoked as `terrane tooling --stdio`, for
  long-lived external clients; and
- a one-shot `terrane query --request <json-file>` wrapper using the identical request/response
  schemas for scripts and agent harnesses.

Initial operations are: open/close snapshot, return syntax diagnostics/tree or one node, locate the
syntax/semantic object at a position, resolve declaration/definition/references, return type,
ownership, effect, capability and member facts, find syntax nodes by structured selector, map a
source node to generated Rust for an exact build, and propose validated source edits. Transport
request IDs, cancellation, schema negotiation, error envelopes, and snapshot expiry are explicit;
stdout carries protocol frames only and logs use stderr.

Start structural matching with bounded selectors for node kind, named child field, containing
span, text/token constraints, and canonical symbol/descriptor identity. Do not begin with a
second general pattern language or executable query DSL. Matching recovery nodes is opt-in, and
damaged syntax cannot produce successful semantic matches merely by spelling resemblance.

Results use deterministic logical-path/byte-offset ordering, bounded pages, explicit completeness,
and opaque continuation tokens tied to snapshot and query. Cancellation or a result limit is not
“no matches”. Expired tokens request a fresh query and never resume against changed source. Bound
retained snapshots by count/bytes and evict deterministically. Syntax-only queries never invoke
Cargo, fetch dependencies, or execute extensions; semantic dependency resolution is explicit and
uses the normal locked compiler pipeline.

Extend the existing language server to consume this shared snapshot/query engine. Preserve and
complete standard LSP diagnostics, synchronization, semantic tokens, completion, hover, signature
help, symbols, definitions, implementations, references, rename, formatting, and source/Rust
navigation. Code actions are intentionally disabled until the server can offer useful diagnostic
fixes. Use Format Document or edit directly in the meantime. LSP positions convert at the
negotiated encoding boundary while compiler spans remain UTF-8 bytes. The server and CLI must
not maintain independent parser or resolver state.

Preparation is serialized per package, not per dependency graph. Keep separate limits for
package preparation and interactive queries so a waiting consumer cannot starve navigation.
The source-worker cap is per operation, not a process-wide CPU budget. Concurrent large
graphs can oversubscribe the host. Revisit a shared compute budget if measurements show
contention delaying interactive queries; do not hold a compute permit across consumer I/O.

#### Structural edits and source formatting

The first mutation surface returns edits rather than a mutable public AST. An edit proposal records
its snapshot, every affected file hash, non-overlapping byte replacements, preview diagnostics, and
whether semantic reanalysis completed. Apply validates every precondition before writing.

The CLI owns disk edits; LSP returns a versioned workspace edit for the editor to apply. Reparse all
changed files in a candidate snapshot. Semantic refactors—especially rename, imports, and member
migration—use canonical identity, reanalyze affected packages, and reject capture or changed
targets. Already-invalid input reports remaining errors rather than claiming compilation success.
Preserve untouched bytes, comments, multiline text, and newline style.

Add the compiler-owned Terrane source formatter through the same lossless tree, exposed explicitly
through `terrane fmt` and LSP formatting. Formatting is idempotent, preserves meaning/comments
and malformed regions it cannot safely format, and never treats generated-Rust canonicalization as
a source formatter. `--check` reports drift without writing. Generated Rust and dependency/cache
source remain read-only by default.

Multi-file disk apply validates every file before its first write and uses same-directory temporary
replacement where supported. Do not promise crash-atomicity across filesystems; on partial host
failure report every committed/uncommitted file and retain recovery bytes rather than continuing
best-effort writes.

#### Implementation and evidence

Refactor existing source/lexer/token/syntax/parser, semantic-package, language-server, and
`rust_ir::SourceAssociation` data behind compiler-owned snapshot/query interfaces. Preserve the one
`check`/`rust`/`build`/`run` frontend. Extend generated associations only through final rendered
output; do not infer source identity from encoded Rust names. Public schema compatibility is
additive within a schema major version. Schema 1.0 rejects unknown request fields rather than
silently reinterpreting them; any future ignorable-field behavior requires explicit negotiation.

Prove the milestone with real external clients:

- parse valid, incomplete, and malformed Unicode/CRLF/multiline source and preserve exact spans,
  trivia, recovery state, and diagnostics;
- query aliases, shadowing, inheritance, applied projected interfaces, ownership, and exact
  throwable facts, distinguishing unavailable from empty;
- page and cancel corpus queries, expire snapshots, change dependencies and overlays, and reject
  stale continuations;
- propose/apply a local structural rewrite and multi-file semantic rename, proving comment
  preservation, capture rejection, full preflight, and stale-write refusal;
- format representative valid and recovered files twice with byte-identical second output;
- exercise the same analysis through CLI and LSP, including negotiated position encoding; and
- navigate one exact compiled snapshot to final generated application/support Rust while refusing a
  mismatched build.

The initial milestone excludes arbitrary executable query languages, a mutable AST, public compiler
Rust layouts, evaluation of extensions during syntax inspection, editing generated Rust, and a
Tree-sitter grammar as semantic authority. A secondary advisory grammar or generic-tool adapter may
follow only after the compiler-native contract is proven.

Exit criterion: the public syntax/semantic schemas, snapshot and build identities, bounded query
protocol, validated edits, source formatter, and shared LSP analysis work end to end through the
real compiler; no consumer reparses or re-resolves Terrane independently; the external-client
fixtures, focused Rust tests, strict Clippy, complete conformance matrix, and measured workspace
suite pass; and the tooling/manual reference documents describe only demonstrated capabilities.

Completion evidence after the fifth correctness review:

- `cargo clippy --workspace --all-targets -- -D warnings`;
- focused parser, compiler tooling, external CLI-client, language-server, and protocol suites passed;
  and
- `python3 docs/measure-test-times.py` passed the complete workspace suite and refreshed the
  scoreboard with 1,055 recorded timings for 1,068 tests.

### Milestone 30.1 — Terrane-native testing framework
**Status:** completed on `terrane-native-testing-framework`.

Terrane programs need a first-party way to test Terrane behavior without translating their
contracts into Rust tests or depending on Rust's `libtest` harness. This milestone builds one
`terrane test` path over the ordinary compiler pipeline. The public framework and case execution
logic are bundled Terrane source under `/core/testing`; Rust remains limited to the compiler CLI,
process isolation/capture, host filesystem operations, and Terrane-level exposure of the controlled
host-clock foundation introduced by Milestone 29.3.

Milestone 26.2 provides the exact callable throwable bounds needed by `assert-throws` and throwing
test callbacks. Milestones 19, 22, 26, 29.1, and 29.3 provide the async, filesystem, process,
profile, system, selection, controlled-time foundation, and signal facilities needed by deterministic
unit, isolated integration, and end-to-end tests.

Test discovery and execution consume the shared in-process snapshot/query service from Milestone
30.0; they do not serialize the public AST schema internally or create a test-only parser,
resolver, symbol identity, or source-location model.

#### Test discovery and tiers

Deliver:

- `terrane test [package-or-source]` using the same package loading, semantic analysis, Rust IR,
  Cargo generation, cache, warning policy, and source diagnostics as `check`, `build`, and `run`;
- conventional `tests/unit`, `tests/integration`, and `tests/end-to-end` roots, with optional
  manifest overrides that remain bounded package inputs and enter the build/cache identity;
- discovery of top-level zero-parameter `test-*` functions in those roots, including `async`
  functions, in deterministic tier, logical-path, source-order, and function-name order;
- a compiler-generated test registry and native runner entrypoint. Test units do not author a
  second `main`; ordinary programs and executable scripts retain their required parameterless
  top-level `main`;
- unit tests compiled with the package source set and namespace-private access only when they
  declare the namespace that owns that state; integration tests compiled as external consumers of
  public package surfaces; and end-to-end tests driving the built application artifact through an
  explicit process fixture;
- a source-oriented diagnostic for an invalid test signature, duplicate fully qualified test
  identity, test-only dependency leak into production, or inaccessible unit/integration boundary.

Discovery is compiler-owned metadata, not a new declaration grammar or annotation system. A test is
an ordinary Terrane function that can also be called by another Terrane function. Filtering changes
which valid tests execute, never which test sources are compiled and checked.

#### Terrane testing surface

Provide the main framework as bundled Terrane source in `/core/testing`:

- `test-failure` and `test-skip` throwable classes carrying message, assertion source, and bounded
  structured details;
- boolean `assert` and `deny`, explicit `fail`, equality/inequality assertions, optional
  present/none assertions, floating near-equality with an explicit tolerance, and
  `assert-throws` over a typed callback and expected throwable descriptor;
- assertion forms that evaluate every supplied expression exactly once and report the authored
  assertion site. Equality remains the language's typed equality rather than string comparison;
  concrete operand types stay statically known and must not be routed through a universal boxed
  value merely to make the API generic;
- useful failure rendering for values that implement ordinary display or the
  `/core/testing::test-value` protocol, with type and source information retained when a value is
  intentionally not renderable. Secret/redacted values must never be revealed by a failed assertion;
- `skip; reason`, per-test timeout/deadline access, a unique temporary directory, controlled
  environment and argument fixtures, and deterministic pseudo-random seed access;
- end-to-end process fixtures that take an artifact, lossless arguments/environment, optional
  standard input, and deadline, then return exact exit status plus captured stdout and stderr.
  The host spawn/capture primitive is a narrow audited adapter; orchestration and assertions remain
  Terrane;
- a named test profile selected through the manifest, defaulting to the package's ordinary profile
  without silently adding capabilities. Temporary directories and child-process fixtures require
  the same explicit filesystem/process grants as ordinary Terrane code;

Ordinary Terrane control flow supplies table-driven tests and local setup/cleanup. The initial
framework does not add parameterized-test syntax, decorators, automatic retries, snapshot rewriting,
mock generation, or a second matcher DSL. Those can be considered only after real suites show that
functions, loops, callbacks, `try`/`finally`, and the core assertions are insufficient.

Terrane currently lacks a concise expression for a short-lived heterogeneous object with named
members. While building the framework and its first real suites, record every case where a class is
introduced solely to bundle one-off fixture or intermediate values, along with why a tuple, map,
document value, or named class was inadequate. This is design evidence, not a commitment to
anonymous objects: the eventual answer may be anonymous compiler-generated classes, lightweight
named records, better fixture construction, or no new construct if the pressure is weak. Revisit the
question after the milestone's representative unit, integration, and end-to-end suites exist.

#### Isolation, reporting, and command behavior

Deliver:

- compile each tier once, then execute every selected case in an isolated process by default so an
  explicit exit, panic, timeout, leaked global state, or malformed end-to-end child cannot prevent
  later cases from running;
- a fresh working directory and test context per case, bounded stdout/stderr capture, deterministic
  ordering of the final report, and explicit cleanup even when a case fails or times out;
- bounded parallel execution through `--jobs`, stable substring filtering, `--list`, `--fail-fast`,
  and an explicit per-case timeout; scheduling may vary but report order and identities may not;
- concise human output by default, captured output on failure with an opt-in successful-output view,
  and a versioned machine-readable report containing case identity, tier, status, duration, source,
  structured failure/cause, stdout, and stderr;
- distinct passed, failed, skipped, timed-out, crashed, compile-failed, and infrastructure-failed
  states. Zero exit means every selected executable case passed or explicitly skipped; assertion,
  uncaught throwable, timeout, crash, and unexpected process result are test failures, while
  compiler and infrastructure failures retain their existing distinct CLI exit classes;
- no dependency on Cargo's test target model, Rust `#[test]`, or `libtest`. Generated Rust may use
  ordinary native functions and executables, but Rust testing infrastructure is not the semantic
  runner for Terrane code.

Exit criterion: one purpose-built package runs unit, integration, asynchronous, and end-to-end tests
written entirely in Terrane; demonstrates every initial assertion category, skip, failure, timeout,
temporary-directory isolation, argument/environment control, stdout/stderr capture, and deterministic
filter/report behavior; proves private unit access and public-only integration access; and shows that
one crashing or exiting test does not suppress later results. The framework's own behavioral suite
must be Terrane tests run by `terrane test`, while compiler discovery/lowering and the narrow host
adapter retain focused Rust implementation tests. Generated runners compile with warnings denied,
and accepted framework cases carry canonical generated-Rust evidence.

Completion evidence:

- the purpose-built `tests/native-testing` package exercises unit, integration, asynchronous,
  process-fixture, and end-to-end behavior entirely through `terrane test`, including isolation,
  filtering, deterministic reports, controlled test context, assertions, skip/failure/timeout, and
  continuation after failed, timed-out, and signal-killed cases;
- focused compiler package, native CLI, host-adapter, and canonical
  `native-testing-surface` conformance coverage passed, including a real process-level regression
  that sends `SIGKILL` to an isolated runner and verifies human and JSON crash reporting;
- generated runners and the workspace pass strict Clippy with warnings denied; and
- the bounded-parallel workspace scorecard at `74e1b06f` recorded 1,084 passed timings, zero
  failures, and zero ignored tests, with synchronized README, full/concise specifications,
  repository guidance, reference manual, and tutorial material.

### Milestone 30.2 — LLDB-backed Terrane source debugging
**Status:** completed on `lldb-backed-source-debugging`.

Provide source-level native debugging without teaching LLDB the Terrane language or replacing the
Rust lowering pipeline. A Terrane DAP/CLI translation layer owns source semantics and delegates
native process control, unwinding, registers, memory, and machine breakpoints to a selected
`lldb-dap`/LLDB backend.

Milestone 30.0 supplies snapshot, symbol/descriptor, query, and source-to-final-Rust identities.
Milestone 30.1 supplies repeatable executable fixtures, process isolation, and test discovery.
Existing runtime source sites and `rust_ir::SourceAssociation` ranges are inputs, not sufficient
debugger metadata: this milestone adds build identity, user-visible sequence points, lexical
scopes, binding recipes, and async/internal provenance roles.

#### Commands, build identity, and provenance

Deliver:

- `terrane debug <source-or-package> [-- program-arguments]` to build an unoptimized
  debug-information-bearing artifact and launch it through the translation engine;
- `terrane debug-adapter --stdio` for DAP clients, with protocol stdout isolated from debuggee
  stdout/stderr and adapter/backend logs;
- explicit attach support only on hosts where LLDB and permissions are exercised, with launch and
  attach termination policy reported rather than inferred; and
- transparent commands/views for generated Rust, unfiltered native frames, raw values, memory,
  registers, and backend LLDB requests.

CLI launch arguments cross LLDB DAP as exact UTF-8 JSON strings, not platform-specific
`OsString` serialization objects. Non-UTF-8 arguments are rejected explicitly. The shared
locals fixture exercises spaced Unicode arguments while reusing one native debug artifact.

Emit a versioned provenance manifest beside generated Rust and the executable. It identifies
compiler/schema and selected Rust toolchain versions, target and debug settings, manifest/lock and
projection inputs, logical source URIs and hashes, final formatted generated-file hashes, and the
native executable/module identity. Record relocation/path-prefix mappings separately from identity.
Native addresses are resolved by LLDB against the loaded module and load address, never stored as
portable addresses.

Extend final `RenderedFile` source associations so entries can represent one-to-many source/Rust
ranges, generated code with multiple source causes, source-free plumbing, stable snapshot-scoped
function/binding/type identities, lexical scopes, user-visible sequence points, and generated,
runtime, cleanup, or hidden roles. Associations must describe the final application and support
files compiled by rustc, not pre-format offsets.

On launch or attach, validate executable/module and generated-file identities before translation.
A missing or mismatched sidecar disables Terrane translation with a clear diagnostic while
preserving raw native debugging. Changed source is reported as stale or displayed from an
explicitly selected build-time snapshot; never place current-source breakpoints through an older
binary's plausible-looking map. Embedding source is opt-in because source and build paths may be
sensitive.

#### Breakpoints, frames, and stepping

Map one requested Terrane source breakpoint to every executable native location for its documented
sequence point. A non-executable line may adjust only to a declared nearby sequence point in the
same function/scope, reporting requested and resolved locations, or remain unverified with a useful
reason. Preserve unresolved breakpoints for later module loads. User breakpoints and fatal/native
stops are never hidden or removed by source-level stepping.

Translate stopped frames to logical Terrane source paths, spans, namespace-qualified function
identity, and inlining status. Generated/runtime-only frames are hidden by default but remain
inspectable. The first complete profile is unoptimized; optimized or stripped artifacts report
precise limitations instead of fabricating source frames.

`step over`, `step in`, and `step out` operate on executed sequence-point transitions and selected
thread/frame depth, not merely changed line numbers. Loop re-entry at the same source point may
therefore stop again. Temporary native breakpoints belong to one step request and are removed on
completion, interruption, exception, disconnect, or exit. Bound repeated raw stepping; if no
source progress is available, expose the native stop instead of hanging behind frame filtering.

Native frames are not logical Terrane task stacks. An `await` may resume in another poll frame or
executor thread. The initial debugger provides honest mapped stops in async code but does not
invent a logical continuation stack. Task-aware async stepping requires explicit compiler/runtime
task and continuation identities and a measured debug-profile cost before it is advertised.
Authored `finally`/`destruct` and projected finalizer code remains user-visible where sourced.
When Milestones 29.1 and 29.3 are implemented, `select` construction, winner, loser drain, deferred
cancellation, timer, and signal regions receive distinct provenance roles.

#### Variables, privacy, and DAP lifecycle

Begin with preserved scalar locals under Terrane names, then add adaptive integers, strings/bytes,
finite unions, value/COW collections, references, and projected values only as exact layouts are
proven. Compiler metadata maps canonical descriptor/binding identity to DWARF variables or bounded
layout recipes. Each value reports its actual state—live, optimized out, unavailable, unsupported,
truncated, or moved only when the selected backend proves an ownership transition. Never substitute
`none`, zero, or a guessed Rust temporary for unavailable state.

Value presentation is read-only by default and must not invoke source `render`, getters, coercions,
`truth`, destructors, or arbitrary expression evaluation. Use bounded depth/item/byte limits, cycle
detection, and lazy children. Honor secret metadata in ordinary summaries. Raw memory/native views
are an explicit privileged escape hatch, not a promise to conceal secrets from someone controlling
the debugger.

The DAP layer owns initialization order, request/response correlation, advertised capabilities,
cancellation, stopped/continued/terminated events, and lifetime of source/frame/variable handles.
Client disconnect never implicitly kills an attached process; launched-process policy is explicit.
Only operations exercised end to end with the selected backend are advertised. CLI and DAP share
one translation engine.

#### Delivery evidence and exclusions

Deliver in staged vertical slices:

1. prove final-file provenance and build/stale identity without changing program behavior;
2. launch one unoptimized fixture, hit a Terrane source breakpoint, inspect a scalar, and open the
   exact generated Rust;
3. prove multi-location/adjusted/unresolved breakpoints, mapped frames, loop/call stepping, fatal
   native stops, and temporary-breakpoint cleanup;
4. exercise shadowing, privacy, unavailable/optimized/truncated states, evidence-backed ownership
   transitions, and DAP lifecycle through disconnect/reconnect; and
5. add async continuation/task presentation only after explicit identity instrumentation exists.

Run the actual selected debugger against disposable compiled fixtures for each advertised
host/backend version. Cover wrong executable, stale sidecar/source, split support files, Unicode
and whitespace paths, shadowed locals, evidence-backed ownership transitions, large functions,
fatal signals, relocation, disconnect during a step, and debuggee output while DAP traffic remains
valid. At minimum the first slice must run on the release's Linux debugger host; macOS/Windows
support is advertised only after equivalent end-to-end evidence exists.

The milestone does not add a Terrane expression evaluator, rewrite or augment DWARF, patch generated
Rust, fork LLDB, expose arbitrary debuggee method calls as formatting, or introduce another native
backend. Conditional breakpoints/logpoints remain unavailable until their expression language and
side-effect contract are separately settled.

Exit criterion: source breakpoints, mapped stack frames, sequence-point stepping, honest bounded
value inspection, stale-artifact rejection, raw native escape hatches, and DAP/CLI lifecycle work
against the selected LLDB backend; the provenance manifest remains deterministic and build-bound;
debugger integration fixtures, strict Clippy, complete conformance matrix, and measured workspace
suite pass; and optimized/unsupported cases report limitations rather than false fidelity.

Completion evidence:

- compiler-owned schema `1.3` metadata binds shared logical source text/line indices without
  eager embedding, optional independently selected authored and generated snapshots, final
  formatted Rust, sequence points, multi-cause source associations, semantic
  function/scope/binding/object identities, privacy policy, exact Rust
  release/sysroot/toolchain-bound ABI recipe and shared named debug profile, build inputs,
  canonical relocation roots, and the native executable by deterministic hashes;
- `terrane debug` and `terrane debug-adapter --stdio` share one LLDB DAP translation engine with
  uncapped grouped user-breakpoint fan-out, invocation-directory-first relative paths, forward
  same-scope adjustment, pending breakpoint re-resolution, mapped frames,
  loop/caller/recursion-aware source stepping, batched and capped temporary sequence targets,
  untruncated bounded native fallback, exact ABI-gated adaptive integer tiers, raw fallback
  values, scope/shadow-aware bindings, bounded string/byte values, secret-field redaction,
  native/generated/register/memory escape hatches, source/native/inlining fidelity events,
  correlated and time-bounded backend responses including delayed launch failures, one standard
  initialized event, stop-local variable handles, serialized request ingress, and explicit
  launch/attach disconnect policy;
- thirty Linux x86-64 `lldb-dap` 22 integration scenarios exercise CLI and framed DAP launch,
  standard initialization, pre- and post-launch breakpoint ordering, more than 500 logical
  sequence points, grouped/pending/lifecycle-managed breakpoints, current-breakpoint suspension,
  explicit temporary-breakpoint cleanup, exact and adjusted locations, relative invocation paths,
  stack mapping, loop/call/recursion/async stepping, standard DAP step-in/step-out, fixed and
  adaptive values, shadowed locals, strings, Unicode paths, fatal native stops,
  stale/malformed/profile/ABI mismatches, copied exact-build relocation, split generated support,
  opt-in embedded generated sources, raw-native fallback, delayed launch failure, queued
  disconnect, exit propagation, fixture cleanup, and debugger-like debuggee output isolation;
- attach remains experimental because success depends on host ptrace/process policy; direct
  isolated test-case debugging remains excluded pending a separate runner ownership, selection,
  context, timeout, temporary-directory, and reporting contract;
- focused debugger/compiler tests and strict workspace Clippy are part of final verification; and
- the final workspace scorecard recorded 1,128 passed timings, zero failures, and zero ignored
  tests, including the complete conformance matrix.


### Milestone 30.3 — Real-application boundaries and lowering correctness

The WebSocket server experiment exercised enough of the implemented language to expose a narrow
set of remaining application-building gaps. Close those gaps at their general compiler, projection,
and standard-package boundaries rather than adding Axum-, SQLx-, or experiment-specific lowering.
The outcome is not a privileged web framework: ordinary Terrane code must be able to cross a
representative callback-heavy dependency, construct binary protocol data directly, and rely on
Terrane ownership and control-flow semantics without repairing generated Rust by hand.

#### Dependency projection and authored Rust boundaries

Extend destination-driven projection so a call site can close nested generic parameters from the
receiver, ordinary arguments, callback signature, declared result destination, and already selected
associated bindings. This includes concrete callback specialisation nested inside another generic
type and the closed service/router compositions needed by representative Axum handlers,
`WebSocketUpgrade::on_upgrade`, and server entry. Every admitted instantiation receives its full
canonical Rust identity and exact callback ownership, lifetime, `Send`/`Sync`, async, error, and
panic contracts. An unresolved, ambiguous, borrowed-escape, or genuinely open generic remains a
targeted decline; the compiler must not erase it, guess an instantiation, or carry an opaque
unnameable value outside the existing chain-only boundary.

Typed unsafe declaration support now preserves Rust's explicit safety obligations without turning
ordinary projected application code into an unchecked region. `unsafe function` and `unsafe
interface` participate in exact declaration identity; `unsafe` call syntax and `implements unsafe`
select only the matching safety class, with no cross-safety fallback. Generated Rust preserves
unsafe function and trait declarations, implementation obligations, and local unsafe call sites.
The explicit boundary relaxes only the selected operation's external obligation; Terrane definite
assignment, cleanup, lifetime, capability, ownership, effect, and type checks continue normally.
The maintained authored-`.rs` and concrete `unsafe rust` escape hatches remain available for native
contracts that still cannot be represented as typed projected declarations.

Raw SQLx `Query<'q, DB, A>` values remain unnameable as free-standing Terrane values. Generic
projection may nevertheless carry their database, argument, associated-output, and borrow state
through one expression-local chain. A terminal executor operation closes that state; its written
Terrane collection or row destination provides contextual associated-output identity, and the exact
emitted Rust call must compile. No SQLx package-name dispatch participates in this path.

##### Direct-first integration cutover

Milestone 30.3 kept ecosystem-specific bridges out of generic projection and lowering by introducing
one temporary, independently feature-gated `terrane-integration-adapters` crate. Its data-only
registry gave every bridged or known unbridged gap a stable tracking key and objective removal
criterion. Generic `package.metadata.terrane.namespace-overlays` let an enabled provider module
appear beneath another directly declared dependency namespace while retaining the operation's real
Rust owner. Undeclared, self, ambiguous, empty, overlapping, and colliding overlays were rejected,
and overlay declarations participated in projection cache identity.

Milestone 8 of the dependency-adaptation plan completed that temporary crate's cutover. Direct SQLx
projection covers connection lifecycle, query construction, byte binding, execution, fetch-all,
fetch-one, destination-selected row access, and typed errors. PDF construction and serialization,
plus Axum routing, retained upgrade callbacks, canonical response identity, WebSocket messaging,
listener binding, and `axum::serve` `IntoFuture` consumption, also project directly. Their
applications and fixtures use upstream dependency operations without regenerated convenience
helpers. The final `query_bytes` operation, its `sqlx-sqlite` feature, the registry, and the shared
adapter crate have been deleted. Namespace overlays remain a generic Cargo-metadata facility rather
than a reason to keep a shared provider.

Deleting the registry does not erase unresolved work:

- `collections/consume-non-clone-foreign-items` affects SQLx 0.8.x and other projected foreign
  resources. S1 closes it when consuming collection or stream iteration lets Terrane process every
  non-`Clone` row returned by fetch-all without adapter-owned conversion. Until then, iteration and
  indexing that would copy such an item decline as `T0135`.
- `native-interop/rust-proc-macro-extension-entry` affects Godot 0.5.x GDExtension registration. It
  closes when a generic native-extension contract can generate a `cdylib` entrypoint and registered
  host class without a maintained Rust module. Milestone 30.5 and the Godot manual own that work.

Godot's former `projection/godot-generated-reexport-surface` gap closed in the dedicated
generated-API milestone.
Its ordinary regression is now `run/projected-generated-api-reexport`: a minimal local
build-script-generated owner and facade exercise hidden definitions, external module/glob
reexports, constructors, scalar results, and borrowed class methods with native execution.
The real Godot graph and application remain separate native-survey profile evidence, not
a dependency of the ordinary conformance case.
The former `projection/mutually-referential-namespace-sources` gap is also closed:
generated dependency declarations are staged together even when their signatures form
a namespace cycle. `projected-demanded-member-cycle` now executes the round trip and
checks its returned value; authored namespace cycles remain invalid.

#### General variadic call contract

Implement the already specified source variadic parameter form instead of retaining isolated
built-in arity exceptions:

```terrane
function collect; values Item ...
```

Exactly one variadic parameter is permitted, it is final, has no default, and captures the
remaining positional arguments as an ordinary list-like value; zero remaining arguments produce
an empty capture. Named arguments may bind preceding fixed parameters but may not bind or follow
into the variadic capture. Argument expressions evaluate once from left to right, and each element
must satisfy the written element destination before the function begins. An untyped variadic
parameter follows the same finite type analysis as an ordinary untyped parameter and must not
introduce an unbounded universal runtime value merely to accept heterogeneous calls.

Represent the variadic tail in the canonical callable contract, function-value type, reflection,
descriptor metadata, tooling signature, and deterministic identity. Namespace functions, methods,
constructors, anonymous functions, closures, interface requirements, trait methods, overrides, and
bound callables use the same parameter binder and compatibility rules. Variadic versus fixed arity
is an observable callable-type distinction; an override or callback cannot silently add, remove,
or narrow a variadic tail. Rust `Fn` callbacks remain fixed-signature crossings, and C ABI
variadics remain part of the separately deferred foreign-runtime adapter work.

Lower one variadic capture with checked capacity and left-to-right element conversion, preserving
ordinary list value/COW and destruction semantics without repeatedly rebuilding prefixes. Move
compiler-owned variadic operations—including `print`, string `concat`/`join`, collection
constructors, forwarded timeout arguments, and bytes `concat`—onto this shared arity, destination,
effect, and ownership model wherever their declared contract has a variadic tail. Delete
operation-specific “accept any arguments” checks and first-argument-only lowering rather than
creating a second variadic convention.

Accepted cases cover zero, one, and several values; fixed required and optional parameters before
the tail; methods and closures; captured values used after the call; and a variadic callable passed
through its exact function type. Rejected cases cover multiple or non-final variadics, a defaulted
tail, named binding of the tail, incompatible elements, fixed/variadic callable mismatch, invalid
override/interface conformance, and unsupported foreign variadics. The formatter and
source-intelligence schema preserve the canonical `...` spelling.

#### Binary data and application-level protocol construction

Deliver:

- a direct, typed conversion from `list of uint8` to immutable `bytes`, with deterministic
  left-to-right contents, checked target-size/allocation limits, ordinary value semantics, and no
  text, hexadecimal, or Unicode round trip;
- `bytes.concat; parts...`, declared through that general variadic contract and restricted to bytes
  arguments, with checked total length and one result allocation rather than silently ignoring any
  argument or repeatedly copying prefixes;
- an explicitly imported legacy-digest package exposing at least SHA-1 and MD5 through the same
  algorithm-identified digest value and byte/reader input contracts as the ordinary digest surface;
  the package and algorithm descriptors are visibly named `legacy`, but use does not emit ambient
  warnings or pretend that compatibility, content identification, and protocol-mandated hashing are
  invalid applications.

The application witness uses the shared legacy SHA-1 implementation for the mandated
`Sec-WebSocket-Accept` transformation rather than carrying its own digest implementation. SHA-1 and
MD5 remain outside the default modern digest import so security-sensitive code cannot select them
by an unremarkable algorithm-name change, but Terrane does not prohibit their use or label every
use unsafe. The legacy package documentation distinguishes collision and
cryptographic-authentication limitations from valid compatibility, protocol, fixture, and
non-adversarial content-identity uses. Security-sensitive packages may accept a narrower
modern-digest protocol where their own contract requires collision or preimage resistance.
Application code must not convert computed octets through hexadecimal text merely to create bytes.

HTTP/1 framing and WebSocket protocol handling are ordinary library or application concerns, not
compiler-owned `/core` facilities. Do not add a privileged HTTP parser, WebSocket implementation,
or protocol-specific lowering. The end-to-end witness must instead prove that an application can
use a lock-pinned projected Rust package through the general dependency boundary or implement
bounded framing in ordinary Terrane. An application-local implementation must be able to loop over
partial byte-stream reads, retain excess bytes for the next message, distinguish incomplete input
from EOF and malformed framing, impose explicit header/body/frame limits, and implement the
advertised RFC 6455 handshake and frame subset without compiler support.

#### Control flow, ownership, and Rust lowering

Add reduced accepted and rejected cases from the experiment, then fix the semantic or lowering
source of each failure:

- an invocation whose result is an ordinary discardable value may occupy statement position even
  when the invocation has arguments and is awaited; task consumption, escaping throwables,
  resource-owning results, and `must-use`-style result contracts remain enforced rather than being
  silently discarded;
- same-spelled bindings created in disjoint lexical branches each lower to a declaration in their
  own Rust scope, while outer definite assignment still requires every reachable path to initialize
  the outer binding;
- a temporary iterable remains alive for the complete `for` traversal. Lowering may materialize one
  named intermediate when required, but must preserve single evaluation and destruction order; a
  form whose lifetime cannot be represented is rejected before generated-Rust validation;
- ordinary values passed to calls obey semantic value assignment across later uses and loop
  iterations. Liveness-guided lowering may borrow, move a final use, or clone/COW-separate only
  where representation requires it, but Rust moves must not leak through `bytes`, `path`,
  filesystem-capability, or other copyable Terrane contracts;
- consuming an owned resource in a branch that definitely returns does not poison later reachable
  sibling guards. A path that can fall through after consumption still receives the ordinary
  source-level use-after-consume diagnostic; and
- assignment-use analysis follows loop conditions, back edges, and subsequent iterations so a
  loop-carried update read by its next condition is not reported as an unread assignment.

No accepted source program may depend on rustc discovering these ownership, scope, or lifetime
errors after lowering. Conversely, do not hide generated-Rust failures by globally cloning values,
extending every temporary, suppressing warnings, or weakening linear-resource checks.

#### Documentation corrections for existing contracts

Update the dependency guide, reference manual, and application tutorial in the same milestone to:

- show the existing chain-only concrete-adapter pattern with a practical SQLx/SQLite recipe,
  distinguish it from unsupported free-standing open generic query values, and explain when a
  projected dependency adapter versus an authored Rust adapter is appropriate;
- state that ordinary `bytes`, `path`, and filesystem-capability values have Terrane value
  semantics, so `ref` is for observing an existing identity/lifetime rather than a workaround for
  generated Rust moves;
- explain that explicit stream `close` consumes the stream and exposes release failure, whereas
  deterministic destruction is a fallback that deliberately discards that failure;
- make partial TCP reads prominent in the networking guide, show bounded framing that loops and
  preserves unread bytes, and explicitly reject the assumption that one successful `read` is one
  HTTP or application message; and
- document the explicitly imported legacy-digest package, including SHA-1 and MD5, with concrete
  compatibility and non-security use cases, cryptographic limitations, and guidance for APIs that
  deliberately accept only modern digest descriptors.

Keep the documentation honest about the boundary: it must not imply that declaring Axum makes every
Rust generic expressible, that raw SQLx query builders can be stored in Terrane, that destruction
confirms a graceful close, or that TCP preserves writes as messages.

Deliver in reviewable vertical slices: the canonical variadic callable contract and migration of
existing variadic built-ins; reduced lowering regressions and semantic fixes; efficient bytes
construction and concatenation; the shared legacy-digest package and application witness;
call-site generic closure with non-Axum oracle fixtures; the Axum callback/service witness;
concrete authored Rust integration; application-level bounded HTTP/WebSocket framing; the SQLx
adapter recipe; and the complete application witness. Dependency fixtures must
use lock-pinned versions and prove both accepted concrete instantiations and stable declines. The
application witness must fragment network input deliberately, exercise more than one request and
WebSocket frame per connection, persist and retrieve SQLite data through the documented adapter
boundary, close both normally and on protocol failure, and compile with generated-Rust warnings
denied.

Exit criterion: source functions, methods, closures, callable values, and declared compiler-owned
operations share one typed variadic parameter and call-binding model with no first-argument-only or
operation-specific arity path; a package can build and run a bounded HTTP/WebSocket server without
a handwritten SHA-1 implementation, hexadecimal byte construction, unique-name branch workarounds,
pre-bound split temporaries, defensive `ref` arguments, or discarded-result bindings; a separate
lock-pinned Axum witness crosses generic handler, upgrade-callback, router/service, and serve
boundaries without crate-specific compiler code; a local concrete authored Rust adapter and the
documented chain-only route each demonstrate the supported SQLx boundary without claiming raw open
query projection; and focused variadic, scope, lifetime, value-ownership, branch-consumption,
concatenation, awaited-statement, and diagnostic regressions fail before the fixes and pass
afterward. The reference/manual/tutorial updates, strict Clippy, complete conformance matrix, and
measured workspace suite pass.

### Milestone 30.4 — Native profiling with compiler-owned source attribution
**Status:** completed on `native-cpu-profiling`.


The source debugger proves the identity path from authored Terrane through final generated Rust to
the exact native executable. Reuse that path to explain representative production performance
without turning the debugger into a profiler or inventing Terrane-only collectors. Existing native
tools own measurement; Terrane owns exact-build validation, semantic attribution, accounting, the
versioned artifact, and one source-first presentation layer.

`terrane profile` is the single user-facing tool and `.trnprof` is the single typed artifact family
for CPU, allocation, retention, and process-memory evidence. A flame graph is one shared view over
weighted stacks, not the stored evidence model and not a collector. Milestone 30.4 delivers the
first vertical slice—optimized CPU sampling on Linux x86-64—and establishes the common contracts;
milestone 30.6 adds allocation/retention and process-memory evidence without introducing another
profiling command, artifact, or attribution implementation. Later off-CPU samples, hardware
counters, and async runtime events must extend the same typed evidence envelope but are not
advertised until separately captured and exercised.

#### Command and collection boundary

Deliver:

- `terrane profile record --cpu [--output <profile.trnprof>] <source-or-package> [-- arguments]`
  builds a representative optimized artifact, runs it under the selected native sampler, preserves
  output and exit status, and writes a profile even when the workload exits unsuccessfully or is
  interrupted after usable evidence has been collected;
- `terrane profile show <profile.trnprof> [--focus <source>:<line>]` for progressive source-first
  inspection; `--generated` and `--native` expose lower layers, while `--format text|json` and
  `--limit <rows>` provide bounded human or machine-readable output for editor and CI consumers;
- one selected existing native CPU-sampling backend proven end to end on Linux x86-64, with
  explicit detection, version, permissions, unsupported-host diagnostics, and collection failure
  behavior; evaluate Linux `perf` first, but select it only after a measured fixture proves the
  required stack, module-relative address, inlining, loss-accounting, and process-lifecycle
  behavior; and
- explicit collection conditions in every report: compiler and sampler versions, host/target,
  optimized build profile, workload and arguments policy, included processes/threads, sample
  period/frequency, elapsed and active collection time, warmup if any, process exit, lost samples,
  and relevant backend settings.

Profiling must run the artifact whose identity is recorded. It may not rebuild between collection
and attribution, combine samples from merely similar binaries, or use an unoptimized debugger
artifact as representative performance evidence. Define a dedicated profiling build policy from
the release profile: preserve optimization, ThinLTO, panic policy, and codegen settings while
retaining only the native location and inlining information the selected backend demonstrably
needs. Measure and record any size, startup, or runtime effect of that retained information.

The profiler owns its launched process tree, signal forwarding, output draining, and cleanup. Reuse
the bounded process-supervision machinery where its ownership contract matches; do not route
profiling through the test runner or silently inherit test deadlines, temporary-directory policy,
or output truncation. Attaching to an existing process, system-wide profiling, elevated collection,
and remote hosts are separate capabilities and remain unsupported in this milestone.

#### Exact-build profile artifact

Factor the debugger's compiler-owned build identity into a shared provenance envelope rather than
parsing a debugger report or creating a second definition of source/build identity. A versioned
`.trnprof` artifact records:

- a declared evidence kind and unit whose schema is shared by CPU and later memory captures;
- compiler, schema, Rust toolchain, target, ABI recipe, optimization/codegen profile, manifest,
  local projection-cache, support component, generated-file, executable, and native module identities;
- source hashes and optional explicitly requested embedded snapshots, with path relocation kept
  separate from identity;
- the selected collector and its raw collection configuration;
- normalized native evidence as process/thread identity, module identity, load-relative instruction
  locations, and sampled stacks, retaining enough raw data to re-run attribution and inspect native
  frames; and
- the attribution schema/version used for any cached aggregates.

Captured samples are inherently nondeterministic; the artifact promises canonical encoding,
stable identities, bounded data, and reproducible re-attribution of the same capture, not
byte-identical profiles from repeated runs. Absolute process addresses are never portable profile
identity. Validate every loaded module and generated-file identity before source attribution.
Relocation of an identical artifact is allowed; changed source, executable, generated Rust,
toolchain, profile, or projection inputs produce an explicit reduced-fidelity result rather than a
plausible-looking source report. Usable raw native evidence remains available when source
translation is rejected.

Profile artifacts can disclose source paths, symbol names, arguments, and timing. Source embedding
is opt-in, secret values are never sampled or added by compiler metadata, arguments are retained
only under an explicit policy, and reports state which potentially sensitive fields they contain.

#### Attribution and accounting

Symbolize native instruction locations to final generated file/line and inline call-site records,
then join them to final-file provenance associations and semantic identities. Never infer Terrane
ownership from demangled Rust names, path similarity, display line alone, or a nearby association.
Default grouping uses the widest meaningful authored construct represented by a stable tuple such
as source identity, authored byte span, function identity, and semantic operation/association role.
One Terrane operation may own several generated Rust ranges; those ranges form one source-level
cost center rather than several unrelated hot lines.

Each captured event has exactly one exclusive accounting outcome:

- **exact authored attribution:** one most-specific valid Terrane association owns it;
- **shared or ambiguous attribution:** optimization leaves multiple valid authored owners;
- **runtime-associated:** generated support work has an explicit authored semantic parent;
- **generated-only:** generated/runtime work has no valid authored owner;
- **native-only:** native evidence cannot be joined to generated provenance; or
- **unavailable:** the event cannot be decoded or validated under the recorded profile.

Overlapping or one-to-many associations never multiply exclusive cost. Other contributing spans
remain related-cause links. Inclusive views may aggregate exclusive cost through semantic parents
and sampled call stacks, but must be labelled as overlapping and must never be presented as another
partition of the total. For every unfiltered profile:

```text
exact authored
+ shared or ambiguous
+ runtime-associated
+ generated-only
+ native-only
+ unavailable
= all captured events
```

Unreadable captured events belong in the unavailable bucket. Backend-reported lost events were
never captured and cannot be attributed; retain them as separate collection-loss accounting,
report them alongside the captured-event denominator, and never present the captured distribution
as all attempted observations. The primary CPU-sampling unit is event count and percentage of
captured events. Any derived CPU-time estimate must state the recorded sampling period and remain
labelled as an estimate; elapsed wall-clock time is context, not an interchangeable cost unit.
Filtering and focusing may change the displayed subset but not the recorded whole-profile totals.
Every source row can expand to its constituent generated ranges, native symbols/instructions,
attribution-quality labels, related causes, exclusive cost, and inclusive cost.

Inlining must not manufacture a source call that did not execute. Reconstruct an inline chain only
from validated native inline records joined to exact compiler provenance; otherwise attribute the
instruction to the most-specific supported association and mark the uncertain caller relationship.
Folded or eliminated operations may have no sampled identity. Async stacks are native task-poll
stacks unless compiler/runtime continuation identity explicitly proves a logical relationship;
generated future names alone are not Terrane task provenance.

#### Shared profile presentation

All evidence kinds use the same semantic frame identities, source/generated/native expansion,
quality labels, filtering, privacy policy, and bounded text/JSON response envelope. Tables and call
trees remain the default diagnostic views. A shared flame-graph renderer consumes typed weighted
stacks and labels the weight everywhere: CPU sample count in 30.4; allocated bytes, allocation
count, or retained bytes in 30.5. It must never compare unlike units on one width
scale or describe allocation volume as memory retained.

Flame graphs are derived views. The `.trnprof` artifact retains normalized events/stacks so a later
viewer can change semantic grouping, switch exclusive/inclusive cost, recalculate retained memory,
inspect ambiguity, or expand generated/native evidence without recollecting. A source frame may
collapse several generated/native frames by stable semantic identity and must expand back to those
constituents. Differential flame graphs require two separately valid exact-build captures and
preserve each capture's denominators, units, attribution quality, and statistical limitations.

#### Workflow, evidence, and exclusions

The default report answers source-level questions first: hottest authored spans/functions,
exclusive versus inclusive cost, attribution quality, and generated/runtime overhead. A focused
row then exposes generated Rust and native detail. Keep debugger and profiler roles explicit:
debugging validates selected live state in an intentionally unoptimized artifact; profiling
establishes where representative optimized execution spends time or resources.

Deliver in vertical slices:

1. select the native sampler with a disposable optimized fixture and prove exact executable,
   module, address, generated-location, and source-association joins;
2. define the shared provenance and `.trnprof` schemas, record a capture, and reject stale or
   mismatched inputs while retaining raw native evidence;
3. implement exclusive attribution, quality buckets, accounting invariants, and source/function
   aggregation before adding inclusive call-path views;
4. add progressive generated/native expansion, relocation, bounded machine-readable output, and
   honest inline/async presentation; and
5. run a before/after performance investigation where an intentionally excessive Terrane loop
   bound is dominant in the first optimized capture and the corrected exact build changes samples,
   runtime, executable identity, output, and attribution coherently.

Use deterministic synthetic native-event fixtures for exact aggregation, overlap, inlining,
relocation, stale identity, and accounting tests. Use the real selected sampler for end-to-end
evidence, but assert robust dominance/range properties rather than exact sample counts. Cover
multiple generated ranges for one source operation, ambiguous ownership, generated/runtime/native
only buckets, an external dependency frame, Unicode and relocated paths, an unsuccessful workload,
interruption and cleanup, backend unavailability, lost samples, and bounded large captures. Record
the profiling build's overhead and the backend's total-event reconciliation.

This milestone does not itself collect allocation, retention, or process-memory evidence; milestone
30.5 adds those evidence kinds through the same tool, artifact, attribution, and presentation
contracts. It also does not add hardware-counter interpretation, off-CPU or wall-clock attribution,
statistical comparison/regression policy, PGO, continuous or production telemetry, distributed
traces, logical async task reconstruction, system-wide/privileged collection, or another CPU
backend. Those capabilities must reuse the typed event and attribution model and earn separate
backend, overhead, privacy, and end-to-end evidence.

Exit criterion: one representative optimized Terrane workload can be captured with
`terrane profile record --cpu` through the selected Linux x86-64 native sampler, bound to its exact
compiler/toolchain/source/generated/executable identity, attributed without double counting into
source-first semantic groups plus explicit non-source and reduced-fidelity buckets, rendered as a
table, call tree, and correctly labelled CPU flame graph, expanded into generated and native
evidence, serialized and re-read through a bounded versioned profile artifact, and compared
before/after a source fix. Real-backend fixtures, deterministic attribution tests, strict Clippy,
the complete conformance matrix, and the measured workspace suite pass; documentation clearly
distinguishes debugger hypothesis validation from profiler measurement and does not advertise
deferred evidence kinds.

#### Completion evidence

- Linux x86-64 `perf` 7.2.6-1 captures the dedicated schema `1.1`
  `terrane-profile-cpu-v1` ThinLTO artifact, including real inline records, exact executable and
  loaded-module identity, process-tree/all-thread scope, signal forwarding, unsuccessful exits,
  usable interrupted captures, lost events, and independent dropped-sample/dropped-frame counts.
- Deterministic fixtures cover exact, shared, runtime-associated, generated-only, native-only, and
  unavailable attribution; multiple generated ranges and related causes; ambiguous generated paths;
  external modules; Unicode and relocation; weighted hierarchical call trees; bounded artifacts;
  missing and permission-denied collectors; and privacy choices.
- A recorded scalar-reduction capture stored 189 samples with zero collector loss or local drops.
  Its exclusive buckets reconciled exactly to 189 (1 exact-authored and 188 native-only); the
  source-first call tree retained the authored loop as an inclusive frame while the support/runtime
  leaves remained native evidence.
- Against the ordinary fat-LTO release artifact for the same scalar-reduction source and toolchain,
  the profiling artifact measured 3,018,736 bytes versus 491,368 bytes (+514.35%). Direct execution
  medians were 0.613 ms versus 0.543 ms for 20 one-iteration startup runs (+12.92%), and 476.394 ms
  versus 474.787 ms for seven 500,000,000-iteration runs (+0.34%). These are host-specific
  observations, not performance guarantees.
- The real sampler suite exercises before/after corrected builds, exact executable identity,
  unsuccessful exit, interruption/finalization, and raw-capture cleanup. Strict Clippy, targeted
  profiler/debugger suites, the complete workspace test suite, and the recorded clean scorecard
  passed at closeout.

### Milestone 30.5 — Issues Found in Reference Manual Review
**Status:** completed on `fix/global-effect-analysis`.


Resolve the implementation defects confirmed during the reference-record review.

Deliver:

- program-global initialization dependency analysis, including direct and function-mediated
  global reads, that rejects cycles deterministically before lowering rather than allowing
  recursive lazy initialization to hang at runtime; preserve the documented thread-safety
  boundary for mutable globals; and
- exact escaping-throwable inference through `try`/`catch`/`finally`, so a `return` or `throw`
  in `finally` replaces the pending outcome on that path instead of retaining superseded
  throwables in the callable's inferred contract; and

Add focused accepted and rejected conformance cases for each boundary: direct and mediated global
cycles; `finally` replacement in callable effect compatibility and reflection

### Milestone 30.6 — Allocation and process-memory profiling in the unified profiler
**Status:** completed on `feature/allocation-memory-profiling`.


Extend `terrane profile` and `.trnprof`; do not create a memory-specific command, artifact, source
mapper, or flame-graph implementation. CPU cost, allocation traffic, retained heap, and resident
process memory answer different questions, so they share identity and presentation machinery while
retaining distinct collectors, event schemas, units, accounting rules, and fidelity statements.

#### Collection and artifact boundary

Deliver:

- `terrane profile record --allocations <source-or-package> [-- arguments]`, with optional
  `--output <profile.trnprof>`, for allocation/free evidence and derived allocation, lifetime,
  live, retained, and peak-live metrics;
- `terrane profile record --memory-timeline <source-or-package> [-- arguments]`, with optional
  `--output <profile.trnprof>`, for bounded RSS/PSS and operating-system memory counters over time;
- exactly one primary evidence kind per version-one capture—`--cpu`, `--allocations`, or
  `--memory-timeline`—so units and collection overhead cannot be mixed accidentally; a CPU or
  allocation capture may include a clearly auxiliary process-memory timeline when the selected
  backend and sampling policy can do so without changing its primary accounting;
- one selected existing Linux x86-64 allocation collector, evaluated with `heaptrack` as the first
  candidate, plus the operating-system process-memory interface selected through a measured spike;
  report backend availability, permissions, interposition/instrumentation, allocator changes,
  sampling interval, event loss, stack quality, and workload overhead; and
- the existing `profile show`, source table, call tree, flame graph, generated/native expansion,
  filtering, bounded JSON, relocation, stale-artifact fallback, and privacy behavior for the new
  typed evidence.

Prefer an external collector that observes the representative optimized executable. If the selected
allocation backend interposes on or replaces the allocator, record that fact and every changed
module/build/runtime input, measure its effect, and describe the capture as instrumented rather than
production-identical. Do not add compiler allocator hooks merely to simplify collection. The
profiler retains the same process-tree, signal, output, unsuccessful-exit, interruption, and cleanup
ownership established by 30.4.

Extend `.trnprof` with versioned allocation events containing a capture-local allocation identity,
size, alignment when available, process/thread, monotonic ordering or timestamp, allocation stack,
and matched reallocation/free transition. Raw addresses are observations, not stable allocation
identity, because allocators reuse them. Preserve enough normalized transitions to recompute live
sets and selected snapshots. Process-memory samples record timestamp, process, RSS, PSS where
available, relevant private/shared/anonymous/file-backed counters, page faults where available,
sampling interval, missed intervals, and operating-system definitions. Keep unavailable fields
explicit rather than substituting a nearby metric.

#### Allocation, retention, and process-memory semantics

The allocation profile offers separately labelled metrics:

- **allocation count** and **allocated bytes** for traffic;
- **freed bytes** and allocation lifetime distributions for churn;
- **live bytes** at a selected point;
- **retained bytes** at normal exit or an explicit snapshot;
- **peak-live bytes** and the allocation sites contributing to the selected peak; and
- **unmatched/unavailable transitions** when collection loss prevents a valid lifetime.

Allocation-site stacks own allocated and retained bytes; a later reader or mutator does not become
the allocation owner without separately captured access evidence. Reallocation has one documented
transition rule and may not count the unchanged portion twice. An allocation still live at exit is
“retained at exit,” not automatically a leak; leak claims require a separate lifetime/root policy.
Zero-size allocations, allocator metadata, mappings, stacks, code pages, shared libraries, runtime
arenas, and fragmentation remain visible in their supported native/runtime/process buckets rather
than being forced onto authored source.

Apply the 30.4 exact-build join and attribution-quality buckets to allocation stacks. For each
complete allocation capture:

```text
tracked live bytes at point T
= allocated bytes through T
- freed bytes through T
+ documented reallocation adjustment
```

Reconcile allocation count and byte totals independently. Lost or unmatched events sit outside the
complete-transition invariant and make retained/peak results explicitly partial. Exclusive source
cost assigns each allocation event once; inclusive call-path and semantic-parent views overlap and
are labelled. Allocation-count, allocated-byte, live-byte, and retained-byte flame graphs are
different views with different widths even when they use the same stack topology.

RSS/PSS is a time series, not an allocation stack metric. Present current/peak RSS and PSS with
timestamps and sampling resolution. When an allocation capture also has a memory timeline, compare
tracked live bytes with process memory as separate series and expose the unattributed gap; never
force that gap into allocation sites or claim that a sampled RSS maximum is the exact instantaneous
peak. A timeline uses charts/tables rather than fabricating stack-shaped ownership, although its
selected time may choose the live-allocation snapshot rendered by the shared flame-graph viewer.

#### Evidence and exclusions

Use deterministic synthetic event streams for allocation/free/reallocation pairing, address reuse,
loss, snapshots, peak selection, lifetime buckets, source ambiguity, runtime/native allocations,
and every byte/count invariant. Real-backend scenarios distinguish:

- a high-allocation, low-retention workload from a low-allocation, high-retention workload;
- temporary allocation churn from the allocation sites responsible for peak-live memory;
- allocator-tracked live bytes from RSS/PSS and their honestly unattributed difference;
- Terrane-authored allocation sites from compiler runtime and external native-library sites; and
- an exact capture from relocated, stale-source, mismatched-executable, interrupted, unsuccessful,
  unsupported-host, and backend-unavailable cases.

Exercise multiple threads, nested/recursive allocation stacks, zero-size and reallocation behavior,
Unicode/relocated paths, bounded large captures, output/argument privacy, sampler loss, and cleanup.
Measure collector overhead and any allocator/interposition effect against the same optimized
workload without collection. The report and tutorial must teach which question each metric answers
and show the same semantic stack rendered under CPU samples, allocated bytes, and retained bytes
without implying that the widths are comparable.

This milestone does not add garbage-collector reachability, object/reference-graph retention,
use-after-free or leak diagnosis, memory-access attribution, cache/bandwidth/latency counters, heap
dump browsing, platform allocator replacement, Windows/macOS collectors, continuous production
telemetry, or simultaneous multi-backend recording. These remain separate evidence/backends rather
than hidden meanings of “memory usage.”

Exit criterion: the same `terrane profile` command and `.trnprof` reader can capture and present one
real optimized allocation workload and one process-memory timeline on Linux x86-64; distinguish
allocation traffic, churn, live/retained/peak-live bytes, and RSS/PSS; uphold event and byte
accounting or mark partial evidence; attribute supported allocation stacks through exact Terrane
provenance; render correctly labelled table, call-tree, timeline, and flame-graph views; retain
generated/native expansion and raw evidence; and demonstrate high-churn and high-retention programs
producing meaningfully different reports. Deterministic aggregation tests, real-backend fixtures,
overhead measurements, strict Clippy, the complete conformance matrix, and the measured workspace
suite pass.

