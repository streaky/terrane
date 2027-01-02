# Terrane AI language and compiler reference

SOURCE_OF_TRUTH: canonical records under `manual/reference/`; executable conformance defines implemented behavior.
ROLE: lossy retrieval/index layer for AI agents; not an independent specification.
SYNC_RULE: semantic/grammar/architecture changes MUST update this index and their canonical manual records in the same work unit.
IMPLEMENTATION_TRUTH: executable conformance cases define implemented behavior; explicitly marked planned sections are not current language.
SELF_HEAL_RULE: when this reference is missing or unclear, consult the canonical manual and update the smallest durable rule/index pointer.

## Retrieval map

| Need | Read here | Full spec |
|---|---|---|
| write/parse source | `LEX`, `GRAMMAR`, `CALL`, `DECL`, `CONTROL` | §§6, 9, 13–14, 34 |
| names/imports | `NAMESPACE`, `IMPORT`, `PRELUDE` | §§7–8 |
| types/numbers | `TYPE`, `INTEGER`, `OPERATOR`, `COERCION` | §§11, 17 |
| display/printing | `TEXT DISPLAY` | §9.6 |
| namespace initialization | `NAMESPACE-INITIALIZATION` | §20 |
| ownership | `VALUE`, `REF`, `MOVE`, `LIFETIME` | §12 |
| errors/callable contracts | `ERROR`, `CALLABLE` | §§15, 19 |
| collections/text | `COLLECTION`, `TEXT` | §16 |
| classes/protocols | `OBJECT_MODEL` | §§9, 18 |
| packages/interop | `PACKAGE`, `RUST`, `FOREIGN` | §§23–24 |
| async/targets | `ASYNC`, `TARGET` | §§21–22 |
| application testing | `TESTING` | §31.5 |
| build-time tools and source generation | `BUILD_TIME_TOOLS` | Explicit package tools, consumers, freshness, and editor preparation; manual `tool.build-time-tools` |
| declaration annotations/documentation metadata | `ANNOTATIONS` | Declaration annotations and documentation metadata; manual `lang.declarations.annotations`, milestone 31.0 |
| compiler work | `COMPILER` | §§26–33, 36, 38 |
| call/chain layout | `CALL` | Argument and fluent-chain layout; canonical authority: `lang.functions.call-layout`; lexer/parser mechanics: `internals.parser.call-layout` |
| unsettled/deferred | `OPEN`, `DEFERRED` | §§40, 42 |
| constitutional rules | `INVARIANT` | §41 |

## STATUS

- Normative design specification; implemented surface is tracked separately, and inclusion does not imply implementation.
- Rust is canonical lowering; no bespoke production VM required.
- Generated Rust is deterministic, readable, inspectable, source-mapped.
- Everything is semantically an object; representation may specialize when behavior is identical.
- Compiler owns source files/spans/tokens/syntax/semantic IR/diagnostics.
- Never silently repair unsupported/ambiguous source.

## LEX

```yaml
encoding: UTF-8
layout: indentation-delimited; NEWLINE/INDENT/DEDENT
empty_block: indented bodies legal (no pass/no-op statement); structured assignment blocks require at least one field assignment
comments: ['# line', '// line', '/* first terminator closes */']
declaration_documentation: 'raw @[doc; text] or indented @[doc; ... ] block; see ANNOTATIONS'
identifier_case:
  legality: uppercase and underscore are legal; user declarations may use any case
  verbatim_projection: third-party member/type names retain their Rust spelling and are exempt from Terrane naming lint
  convention: kebab-case remains mandatory for compiler-owned and standard-library names and every documentation example
  lint: kebab-case is advisory, opt-in, and off by default for user code
  namespace_segments: unchanged lowercase ASCII with hyphens; Rust module `_` maps to `-`
charset:
  v1: ASCII only, per the version-one identifier policy
  namespaces: ASCII PERMANENTLY - non-ASCII segments hit the filesystem, where macOS NFD and Linux NFC produce different bytes for one identifier
  post_v1_extension: non-ASCII permitted in non-namespace identifiers only, and only with UAX #31 for the character set, NFC for equality, UTS #39 mixed-script confusable linting, and bidi control characters rejected outright (CVE-2021-42574, Trojan Source)
  ordering: widening an identifier set is backward compatible, narrowing is not; ship ASCII and extend later
identifier:
  version_1_characters: ASCII letters, digits, underscore, and normative joiners
  start: ASCII letter|underscore
  continuation: ASCII letters|digits|underscore|joiners
  joiners: punctuation admitted by normative grammar
  exact_identity: punctuation retained; no normalization
  examples_valid: [http2, sha256, ipv4-ipv6, foo+bar, sha3-256sum, ClientBuilder, parse_json, parse_json_]
  declaration_reserved_names: [function, instance, self, this]
  permanent_identifier: compact letter-joiner-letter, e.g. total-count
  lexical_error: terminal joiner + digits-only unit, e.g. count-1, x+4
  slash_excluded: '/' is the namespace separator, NOT an identifier joiner; a character cannot be both without making 'namespace foo/bar' ambiguous
  fix: insert operator spaces, e.g. count - 1
operators:
  spaced_infix: 'a + b'
  compact_letter_form: 'a+b' is identifier
  left_attached: 'a+ b' requires declared postfix behavior, otherwise error
  right_attached: 'a +b' is infix because preceding whitespace starts operator
numeric_literal:
  forms: [decimal digits, one optional '.' fraction, '0x' hex run]
  separator: "'_' between digits only; never leading, trailing, doubled, or beside '.'"
  absent_in_v1: [exponent, radix prefixes other than 0x, type suffix]
  lexical_error: digit run followed by identifier characters, e.g. 1e9, 0b101, 123abc, 0x
  dot_rule: "'.' joins a literal only before a digit; 1.type stays member access"
member_dot: no whitespace: value.member; '.' has NO other role in the language
invalid_adjacency: 'value member'
structural_statement_start_words: [if, for, while, select, switch, match, try, throw, return, break, continue]
structural_word_resolution: a structural word at statement start does not resolve an ordinary binding of the same name
newline: normally ends statement; grammar-defined continuation only
```

Text literals:

```terrane
'single quoted default'
>rest of physical line is literal text
>>
  indentation-delimited multiline text
  common structural indentation removed
```

`>`/`>>` text is valid only in expression-start position, including directly after a value-bearing `return` whose keyword starts a logical line/block statement. Member names such as `.return` and `throw` do not trigger text lexing. Tail/block text cannot be a non-final ungrouped subexpression. Preserve content exactly per full spec §6.7.

## NAMESPACE

```yaml
separator: '/' - one delimiter for every boundary, including the root anchor
namespace_declaration: 'namespace my-output/formatters'
root_anchor: '/leading' - same character as the separator
relative_parent: '../tier', '../../tier'; repeated parents nest as ordinary path components
relative_current: unanchored path
segment_grammar: '[a-z]([a-z0-9]|-[a-z0-9])*' - lowercase ASCII letter, then letters, digits, internal hyphens
segment_vs_identifier: DISTINCT production and a strict subset; identifier admits joiners + * % < >, a segment admits only '-'; 'foo+bar' is a legal identifier and an illegal segment; never reuse the identifier production for segments
segment_allowlist_rationale: excludes / \ : * ? " < > | NUL, control chars, leading/trailing space, dot, '.', '..' BY CONSTRUCTION; no blocklist needed
segment_reserved: con prn aux nul com1..com9 lpt1..lpt9 (Windows devices, reserved with any extension); empty segment
segment_reserved_rationale: made of legal characters, so the allowlist cannot exclude them; reserved now because adding later breaks existing names
uppercase: parses, then REJECTED semantically with a fixit; never silently lowercased (principle 5, no silent repair)
identity: exact source spelling
package_sources: manifest declares namespace-root to directory-root mappings; discovery is bounded to declared roots
filename_mapping: namespace tree corresponds to directory tree; a declaration that disagrees with its location is an ERROR unless the manifest declares that mapping
root_mapping: 'foo/bar -> ./some/path' makes foo/bar/dave resolve under ./some/path/dave
overlap: longest matching namespace prefix wins; two roots mapped to one directory is a manifest-load error
unmapped_file: a .trn file no mapping reaches is not part of the package; it is neither compiled nor reported
third_party: a dependency's namespaces come from ITS manifest and are never discovered by scanning its tree
determinism: the resolved source set is recorded in build metadata; sorted expansion, ambiguity is an error
lookup: ONE view; a name resolves through lexical scope, namespace, /core/types, then prelude
lookup_from_a_function_body: namespace tiers yield constants, constructs, imports, functions, types - NEVER a namespace variable; mutable state crosses as a parameter or return
dot_rule: '.' appears only between a receiver and its member, never as a name prefix
dot_exception: NONE - the dot has no other role anywhere in the language
scope: lexical + namespace
namespace_variable_scope: the namespace tier ONLY - not its own function bodies, not descendant namespaces, not importers; its role is composition at the tier
leaving_the_tier: a value that must leave is a 'constant' or a function result
collision: selective import introduces different object under same name in same scope => S2011
shadowing: nearer binding shadows farther binding
reimport_same_export: idempotent, including namespace-wide reimport; no warning
namespace_wide_visible_chain: lexical scopes -> current/parent namespaces -> /core/types -> prelude; shadow different object => W4004
namespace_declaration_precedence: top-level declaration in importing namespace always keeps its name; conflicting namespace-wide object skipped => W4004
namespace_wide_order: otherwise last import wins; multi-file order is normalized relative source path; replacement warning points to invalidated earlier import
retain_both: establish selective alias before namespace-wide import
```

Top-level plain assignment is namespace-local, including root namespace; duplicate top-level declarations are rejected. A namespace variable is readable and writable only by namespace-level declarations in that namespace, so `public` on one is rejected. Namespace constants are public by default and visible to descendant namespaces without imports; private constants are confined to their declaring namespace. Function constants are lexical.

Namespace scope has no implicit startup statements: standalone calls, bare expressions, discards and control flow such as `if` and `while` report `S2034`. Delete a trailing bare `main`: an executable runs its entry point automatically. Move executable work into a function such as `main`, or use a function result as an initializer. Namespace and import forms, declarations, and direct plain-name assignments folded into initialization remain legal under ordinary lookup and assignment rules.

```terrane
namespace application/commands
private cache-size int = 10
```

## IMPORT

```terrane
use (system) sqlite
from /image/codec import resize
from /core/collections import map as ordered-map
import /core/filesystem
from ../shared/config import settings
```

Rules:

- `use` declares a build dependency; it does not automatically bind supplied names.
- `from ... import x` binds ordinary `x` in the scope containing the import; `as` renames it. No declare-then-bind step.
- Selective imports may be single-line (`from path import x, y as z`) or grouped: end the header line immediately after `import`, then indent the complete comma-separated list using normal Terrane indentation. Grouped lines may contain multiple names and `as` aliases; a dedent or EOF ends the list. Do not mix inline names with continuation lines, split an item or alias across lines, omit separators between lines, or put a trailing comma after the last item (`S1026`).
- An explicit alias must differ from the imported spelling: `from ... import x as x` is rejected with `S2063`; omit the alias to retain the original name.
- `import /namespace` binds every public function-body object under its declared name; identities stay in the source namespace and private objects remain hidden. It checks the complete visible chain (lexical parents, namespace parents, implicit `/core/types`, then prelude) and emits `W4004` before shadowing a different object. An authored top-level declaration in the importing namespace always retains its name, so the conflicting imported object is skipped with `W4004`.
- Namespace-wide imports otherwise replace one another in source order; multi-file packages use normalized relative source-path order, and a replacement warning identifies the earlier import binding it invalidates. Identical reimports are silent. Namespace-wide imports have no alias clause. Retain both objects by establishing a selective `from ... import ... as ...` alias before the namespace-wide import. Selective same-scope collisions remain `S2011`. `/deps/*` remains selective-only until dependency projection supports namespace-wide imports.
- Imports at every lexical depth load their bundled core package and contribute its capability requirements; discovery never leaks their names out of the declaring scope.
- Prelude names and descriptor constructs need NO import: `print; value` and `value int8 = 42` are complete programs. Importing `print` or `int8` is redundant, not required, and should not appear in examples or fixtures unless the case is specifically about importing.

- Imports use structural compile-time syntax; an ordinary binding named `import` cannot change that syntax.
- Custom importer execution is deferred; `global import with` is not supported, and `global` is an ordinary identifier.
- Import plans/inputs enter deterministic cache keys.

## PRELUDE

Version-one default ordinary prelude bindings EXACTLY:

```text
print task-scope task-group utf8 utf16-le utf16-be utf32-le utf32-be
```

- These eight need no import. `print; value` is a complete statement, `scope = task-scope;` creates a structured-concurrency scope, and `group = task-group; int` creates a typed structured task group without import lines.
- Prelude may be disabled.
- Explicit `/core` object imports still work and may shadow/replace defaults deliberately.
- Library facilities such as `map`, `list`, `range`, and filesystem tools are NOT implicit prelude bindings; import them.
- Every `/core/types` descriptor — scalar, fixed-width, abstract category, `string`, `bytes`, and `none` — is construct vocabulary available without import independently of prelude selection.

```yaml
prelude_bindings: the eight ordinary prelude bindings listed above
descriptor_constructs: every descriptor registered under /core/types
construct_availability: usable in construct position without import ('value int8 = 42')
construct_value_use: still rejected in value position; a construct is not a runtime value
explicit_import: remains available for rebinding, aliasing, and shadowing ('from /core/types import int64 as word')
```

## CALL

```terrane
thing;                         # explicit zero-arg default call
print; message                 # positional arg
connect; host, port, timeout = 10
buffer.clear;                  # zero-arg instance-member call
widget::default;               # zero-arg static-member call
instance widget;               # zero-arg class construction
print; (render; report)        # inline nested call is grouped
outer;
  inner;                       # nested call at argument-line root
    'first', label = 'second'
  final = 3
result = message
  .with-text;
    'ready'
  .after;
    (milliseconds; 1)
  .wait;
```

Rules:

```yaml
call_marker: semicolon
zero_arg: semicolon required
member: receiver.member (no whitespace before dot) selects an instance member
static_member: class::member selects a class/static member; '.' and '::' are never interchangeable
construction: ordinary class construction is `instance class; arguments`; `throw throwable-class; arguments` and `throw throwable-class` are specialized constructor-and-throw forms. An optional nonempty `{ field = expression ... }` block follows constructor arguments and applies ordinary field writes in source order. The semicolon is always required for ordinary construction, including with zero arguments and a block. Field operations are newline-separated, with an optional single-field inline form. Initialization blocks are part of the construction expression, including in return values and arguments.
member_kind: semantic, never inferred from arity; property selection yields receiver state/classification, method selection yields a callable object and requires ';' even with zero parameters
adjacency: 'receiver object' invalid; NEVER invocation
arguments: comma-separated in inline, grouped, and layout calls; active-block newlines/indentation are whitespace, and a nested call-argument/chain dedent can implicitly end its containing argument
argument_order: evaluate receiver, then supplied arguments with their conversions in written order (including named arguments), then defaults in parameter order; a failure skips later operands
argument_layout: deeper call-marker continuation activates a block; commas belong to that block and cannot be followed by dedent, ')', endstatement, or EOF (S1122 at comma); trailing commas are banned for every call form, not parameter lists; missing separator => S1122
argument_calls: ordinary inline nested calls remain S1016; a nested inline call at argument-line root owns same-line arguments and deeper continuation lines, but is sealed before a following substantive line whose indentation is <= its call line. Its end-of-call-line comma belongs to the outer list if that line is not deeper. Thus `wrap;\n    opt; 'a',\n    'b'` means `wrap(opt('a'), 'b')`; same-line or deeper `b` stays inside `opt`. Outer parentheses around an active layout call preserve that ownership; only parentheses opened within it, around a nested call/list or operand, suppress sealing for their contents. A dangling binary operator cannot take a same-column or shallower operand after an inline nested call: one S1122, with help to indent more deeply or parenthesize, no separator cascade. Structural argument-block commas cannot cross dedent; remove a comma before deeper inline continuation dedents because dedent already ends the list.
call_extent: within a parenthesized call, an argument continues until ',' or the matching ')'; ordinary unparenthesized calls end at the statement/layout boundary. Nested inline calls inside argument layout are additionally sealed by the column boundary above. Outer grouping around active layout preserves its ownership; internal grouping suppresses that column rule only within its contents.
parameter_inlays: editor parameter hints qualify every label by owning callee (for example `opt.value:`); signature help binds named arguments and selects the separator owner when the cursor is after a separator
formatter_calls: formatting preserves call structure and ownership
chain_layout: first deeper line begins '.' and continues the receiver result; inside parentheses it must also be deeper than the preceding substantive line, then sibling stages align after argument dedent; call stages still require ';'; never an operator or implicit conjunction
layout_trivia: blank/comment-only lines are neutral; > and >> text remains opaque; indentation follows consistent file prefix style, not editor tab stops
layout_headers: block-bearing if/while/for/switch/match/select headers reserve following indentation for statement bodies; parameter layout is suppressed only for the '(' immediately following the header semicolon of a function declaration or anonymous-function header, not a function type in an annotation; use explicit parentheses for layout calls/chains inside statement headers
three_clause_for: its semicolons belong to for; calls in clauses parenthesized
evaluation: left-to-right
receiver: evaluated before selection
and_or: short-circuit
other_binary: both operands evaluated
default_args: call site, after supplied args, parameter order
call_arguments_error: missing commas and any trailing comma => S1122; comma followed by dedent/close/end boundaries reports at comma
local_functions: named declarations are visible throughout their enclosing function scope, supporting later-sibling calls and mutual recursion; their names cannot be reassigned or replaced by same-function bindings, but may shadow outer declarations. Control-flow bodies add no scopes. Calls retain their own parameter/result contracts; returns are checked against the current callable. Enclosing callable bindings and instance receiver state cannot be captured (S2062); use an anonymous closure. Class-level self::member access needs no instance capture
```

## GRAMMAR

Compact precedence, high -> low:

```text
postfix member/index/call   (NOTE: '++'/'--' are NOT here - they are update STATEMENTS)
prefix: not - ~ ; shared ref / ref / move / await consume postfix operand
* / %
+ -
<< >>
&
^
|
comparisons (non-associative)
is / is a
and
or
```

- Arithmetic/shift/bitwise/`and`/`or` associate left.
- Binary `+` concatenates when either operand has type `string` and the other supports text display; otherwise numeric `+` retains ordinary arithmetic. The rule is pairwise and left-associated: `2 + 3 + ' items'` is `'5 items'`, while `'items: ' + 2 + 3` is `'items: 23'`. Neither a later string nor a string destination reinterprets earlier arithmetic; string contents are never parsed as numbers.
- Prefix operators associate right.
- Comparisons do not chain: use `a < b and b < c`.
- Unary `+` absent.
- `shared ref` is one compound type/value prefix; bare prefix `shared`, `ref ref value`, `shared ref ref value`, and `move move value` rejected.
- Parentheses override precedence and re-enable nested calls.
- Assignment target: a mutable name or assignable member/index path, optionally parenthesized. Receiver/indices evaluate exactly once left-to-right before value.
- Plain `name = expr`, `(name) = expr` and `((name)) = expr` are semantically equivalent: parentheses only group the target and change no declaration/replacement, binding identity, type, scope, availability or ownership rule. Within a function, all forms introduce or update the same function-local variable; a branch creates no narrower local scope.
- Qualified/uninitialized declarations use explicit binding grammar.
- Structured assignment block: `target = { field = expression ... }` updates the existing simple binding in place; it neither copies nor replaces nor constructs the target, and omitted fields are unchanged. A simple local/parameter binding or `this` in a mutable instance method may be the target; member/index targets are not supported. Fields use ordinary member-write type, visibility, ownership, and closed-class rules; a later RHS failure does not roll back earlier writes.
- Structured construction: `instance Type; constructor-args { field = expression ... }` constructs first, then applies field writes in source order. The normal construction semicolon is mandatory. Construction and update blocks must contain at least one field assignment (`S1121` for an empty block); omit the block when constructing without field writes, and omit an update with nothing to change. Blocks accept field assignments only, not arbitrary statements or nested update blocks. Right-hand sides retain ordinary lexical lookup, not an implicit receiver. Semicolon remains the invocation marker, not a statement separator.
- `unset` is not supported; assigning `none` is an ordinary assignment, not field removal.

Canonical statement inventory (some not version-one implementation scope):

```terrane
namespace, use, from/import
binding/declaration, assignment, expression
function, class, interface, trait
if/else, while, for-in, three-clause for
return, break, continue
goto/label
try/catch/finally, throw
yield
rust block
```

Compound clauses align with owner. Empty bodies legal. `return` expression optional; `throw`/`yield` expression required; version-one `break`/`continue` have no value. `try` requires catch or finally.

## DECL

```terrane
name = value
name int = 42
name string
constant max-size int = 1024
private cache = map;

function main;

function add int; left int, right int
  return left + right

function connect connection; host string, port int, timeout int = 10
  ...
```

- Type expression follows binding/parameter name.
- A typed binding may omit its initializer (`name string`). A local variable belongs to its function; control flow determines availability at each read, reference, member access, argument pass, or capture. Only uncertain variables represent uncertainty at runtime, checked at uncertain uses; a provably unavailable use is a source error. Proven uses need no source-level availability check, though native lowering may safely assert the compiler invariant when that variable needs uncertainty storage elsewhere.
- A later loop-body declaration can reach an earlier body use through a reachable back-edge. The first iteration still requires an availability check when that use executes before assignment. Without an assignment path back to the use, a forward read remains a source error.
- Bare `_ = expression` and `_ T = expression` are discard bindings. They require an initializer, accept no declaration qualifiers, evaluate the expression exactly once with the optional destination type, create no readable binding, suppress binding/store warnings, and release the result at statement end. A longer name beginning with `_` remains an ordinary lexical binding and retains its value to the normal scope endpoint; it suppresses `W4001`, but its first read emits `W4006`.
- [binding-initialization-dependencies] An initializer resolves against the scope as it stands immediately BEFORE its declaration, so the declared name is not in scope from its own initializer. Where nothing else binds that name, reading it — directly or through a called function — is a compile-time error naming the absent binding. Namespace initializer dependencies, including later namespace-level assignments folded into initialization, must be statically acyclic and rejected before lowering when they form a cycle.
- [redeclaration] Where the name is already bound in the SAME LEXICAL scope, the initializer reads the earlier binding and the declaration REPLACES it: `a int8 = 12` then `a int = a`. One name means one thing at each point in a scope, read top to bottom. Lexical only — a namespace top-level declaration may not replace another, because namespace initialization is ordered by dependency, not source position.
- [redeclaration-identity] after evaluating the initializer, replacement releases the old owned value and installs a new identity; identical type is an assignment with a redundant annotation, not identity preservation. Existing `ref` becomes unusable at release; `shared ref` continues owning the old identity and is never retargeted.
- [redeclaration-retype] type changes => the binding's type changes. Release remains deterministic and occurs at replacement rather than scope exit, so an unreachable resource is not retained.
- Plain assignment retains its destination type, including nullable and fixed-width numeric types. A flow refinement changes the type available at a use, not the variable's physical storage type.
- An inferred binding does not widen when a later unannotated assignment has a different type; that assignment reports `T0002`. Independently typed branch declarations can form local flow unions. This is distinct from runtime uncertainty about whether a binding has a value.
- [function-scope] Named and anonymous function bodies create lexical scopes; explicit `with scoped-access` regions additionally bound acquisition and body-local declarations. Ordinary `if`/`else`, `select`, `while`, and `for` share their enclosing function's scope: each executed declaration, identical-type assignment, and new-type replacement behaves exactly as the same lines written straight through. A `for` target is an ordinary function variable, added if absent and visible afterward. Release occurs on replacement or function exit, not ordinary control-block exit. At joins, the type is the ordinary union of every reaching type, including loop-entry and back-edge types; the join itself is valid, while each use must accept all alternatives or narrow them. Availability is a separate flow fact: only uncertain variables need runtime uncertainty, and only uncertain uses check it.
- A declaration initializer's expected type and contextual element type apply in every control-flow location. Collection builders belong to the owning function's storage plan, not to a loop-body iteration; each execution must still create an independent logical value.
- Function result type follows the function name. The complete header ends with a mandatory semicolon, followed by the parameter list; `function main;` declares no parameters. The same marker is required for methods, interface requirements, lifecycle methods, and anonymous functions. For multiline parameters, `(` must be the first non-trivia token after the semicolon on the declaration line; newlines and indentation are non-structural until its matching `)`, commas alone divide parameters, and `)` may share the final parameter's line. Preferred form: one parameter per line with `)` on its own line; other layouts inside the delimiters remain legal. A function declaration may use a loop body.
- Named and anonymous callable bodies, including async closures, validate their own reachable returns and fall-through against their declared result (`T0015`). Nested callable returns do not satisfy an outer result contract; loop control cannot cross a callable boundary.
- A final `name T ...` parameter captures zero or more remaining positional arguments as an ordinary `list of T`; it cannot have a default or be bound by name. Fixed required and optional parameters may precede it. Calls evaluate and convert arguments left-to-right, and fixed versus variadic arity is part of callable types (`function from T ... to R`), interface/trait conformance, and deterministic identity. An omitted `T` follows ordinary finite inference/defaulting and never creates an unbounded universal value. Rust `Fn` projection remains fixed arity; C ABI variadics require an explicit foreign adapter.
- Named arguments require stable exposed parameter names.
- `constant`, not `const`.
- Default visibility public; strict visibility mode can require explicit qualifiers.
- Classes, functions, interfaces, and enums declare lexical type parameters with `of (T, U)`; a binder may require one nominal interface with `T implements describable`. Applications use `of int` or `of (int, string)` and remain invariant. Explicit arguments, ordinary inputs, callable contracts, and the immediate written destination/return select one consistent closed application; later statements, absence alone, or interface/union widening do not select it. Generic bodies are checked against declared bounds, without hidden copying or defaults. See `manual/reference/records/language/types/generics.yaml`.
- An enclosing function/class type parameter may forward its declared interface bound to another generic call; selected method arguments substitute throughout nested results. Declared bounded members take precedence over numeric built-in names. Consuming calls cannot move through `ref T` or `mutable ref T`; owned list iteration over bare `T` rejects with `T0135`, while borrowed iteration remains supported.
- Static calls and callable references on a generic source class retain their applied owner independently of method type arguments; an unapplied generic owner reports a source diagnostic. Native projected constructors keep their own inference/default rules.
- Authored interfaces declare supplied type slots with `associated type Name`; classes bind them with `associated type Name = Type`. Method signatures, inheritance and closed interface applications retain those bindings; bare `type` remains an ordinary field name. Missing/duplicate bindings and incompatible implementations reject before lowering. Ordinary typed bodies map native calls, whose exact input-selected associated result and equality obligations must be proven.
- An `enum` declares a closed nominal family of scoped variants, optionally with named payload parameters. Construct with `instance State::variant; field = value`; evaluate arguments once in written order. Exhaustive `match`/`case` handles each variant or a final `case else`; optional enums also require `case none`. `match ref` borrows payloads and `match move` transfers them, including cleanup. A native payload requiring conversion to unbounded `int` becomes an independent value; fixed-width integer payloads retain their native references. See `manual/reference/records/language/types/unions.yaml`.

## TYPE

Core:

```yaml
int: exact arbitrary-precision signed semantic value; adaptive representation
float: a SPELLING of float64, not a separate type; one canonical descriptor, so '.type', 'is a', reflection, and diagnostics all report float64
float_meaning: 'float' denotes THE DEFAULT PRECISION whatever that currently is; 'float64' denotes binary64 PINNED. Same descriptor this version, different meaning over time - which is what makes the default repointable
float_intent: code in 'float' moves with the language; code in 'float64' stays pinned because it must (wire format, foreign ABI, binary layout, beside float32)
float_default_reason: failure modes are asymmetric - wanting float32 and getting float64 wastes memory (found by profiling, fixed locally); wanting float64 and getting float32 computes wrong answers (integers stop round-tripping above 2^24: timestamps, byte counts, money in minor units)
float_future: may be repointed at a VERSION boundary, never by target or profile - the same source computing different results per build is what 'int' avoids by being semantically fixed
bool: true|false
string: Unicode text, UTF-8 standard representation
bytes: arbitrary binary
none: singleton absence value
void: no produced value; not storage/type erasure
opaque: hidden representation type; not void
fixed_signed: int8,int16,int32,int64,int128
fixed_unsigned: uint8,uint16,uint32,uint64,uint128
fixed_float: float32,float64
abstract: number, integer, fixed-integer, signed-fixed-integer, unsigned-fixed-integer, floating
abstract_roots: value, object (identity/ownership categories; carry no numeric members)
union: 'T|U'; none is ordinary union member
constructor: 'list of string'; arguments classified semantically as type or compile-time value
function_type: 'function from A, B to R [throws T]' | 'async function from A, B to R [throws T]'; associates right, and each postfix throws clause binds to the nearest function type
```

- Values always have types; an unconstrained binding may be dynamic without weakening values. Numeric constant expressions are the exception before context: their spelling denotes a mathematical constant but a destination or typed operand selects its numeric type and arithmetic.
- Numeric values cross a single declared destination exactly or throw; mixed integer values promote exactly. Arithmetic across integer/floating values or unrelated categories remains rejected without an explicit policy conversion.
- Written coercion is object-driven and selects a different conversion policy; it is not permission merely to satisfy a numeric destination.
- Abstract descriptors are interface/category contracts exported from `/core/types`, never prelude names. `int` implements `integer` and `number`; fixed widths add `fixed-integer` plus their signedness contract; `float`/`float32`/`float64` implement `floating` and `number`. Conformance drives member attachment and finite-union reasoning; it creates no storage supertype.
- Type violations compile-time when provable.
- Conditions invoke truth protocol.
- `==` value equality; `is` source-visible identity; `is a` type membership, not numeric destination convertibility. A typed `int8` value is not an `int`; a numeric constant uses the queried type as context, so `42 is a int8` is true and an inadmissible constant answers false rather than failing. `===` invalid.
- `c is a` is identity against binding `a`; `c is a widget` is membership when complete type follows.
- Ordinary scalars/strings/collections are identity-less: `is` is false even for `x is x` and `42 is 42`. Explicit refs, linear resources, and canonical descriptors carry identity; ref/shared-ref pairs compare true exactly when both denote the same referent. Descriptor metadata exposes the boolean `inherently-identity-bearing`; it is true for ref types/resources/descriptors and false for ordinary values and collections. Exact-type-and-value comparison is `left == right and left.type is right.type`.
- Type descriptors are language constructs backed by canonical compiler-owned objects, not independently instantiated values.
- Class, interface, and trait identity is nominal and namespace-qualified: `(declaring namespace, declared name)`. Import aliases change spelling, not identity; same-named declarations in different namespaces are unrelated types, and diagnostics qualify them when the short form is ambiguous.
- Named built-in descriptor identity is namespace-qualified: scalar descriptors use `/core/types::<name>` and instantiated collection descriptors use `/core/collections::<family> of <arguments>`. Synthesized composed descriptors such as references, callables, optionals, and unions retain their canonical source-shaped spelling unless the language assigns their family a named namespace identity. Alias spellings never replace canonical identity.

```yaml
binding: REJECTED - 'd = int8' would store a type in a value slot; a construct is not a value to bind
rename: at the IMPORT only - 'from /core/types import int8 as byte'; one spelling per name in a scope, renamed where the name enters it
rename_use: the renamed construct is legal in annotation position, coercion destination, and 'is a' right side
type_in_a_value: holding a type to dispatch or instantiate through it is a DISTINCT capability belonging with reflection; it needs its own construct, not assignment syntax
value_use: REJECTED at the source span - no display or value protocol in v1 (print; d, arithmetic, value parameter)
lowering: a statically resolved descriptor needs NO runtime storage and lowers to nothing
materialisation: reflection or dynamic descriptor use may require the canonical descriptor object at runtime; 'not an ordinary value' does NOT mean 'never has a runtime representation'
defect: emitting a plain Rust binding for a descriptor, as if it were an ordinary value, is a compiler defect
backing_object: real - type returns it, 'is a' compares it, identity survives rebinding, reflection exposes it later
```

- Type descriptors are semantic objects with stable canonical identity, not ordinary values. Version-one type expressions/coercion destinations must resolve to finite compiler-known descriptor alternatives; lowering may erase the descriptor only when source behavior is unchanged.
- Version-one descriptor contract: built-ins and source-declared classes/interfaces/traits must share one compiler-owned model. It answers member lookup, nominal relations, interface conformance, dispatch metadata, reflection, and general structural-protocol satisfaction. Iteration and `truth` are protocol-member queries, not parallel hardcoded class tables. Current delivery status is tracked in the compiler plan and scoreboard, not by this normative requirement.

- Union destinations choose an exact type match first, otherwise the unique arm admitted by contextual constant typing or numeric destination conversion. Multiple admitted arms are a compile-time ambiguity; arm order never decides. Repeated arms normalize by canonical semantic identity and each authored duplicate reports `W4003`; aliases of one descriptor are duplicates.
- `T|none` is a declared type anywhere a source type is accepted: bindings, parameters, and returns. A direct guard `value != none`, `none != value`, or `not (value is a none)` narrows that named binding to `T` in the guarded block; `and`/`or` combinations do not, and assignment invalidates the fact. Member/index/call expressions are not narrowing subjects because repeated evaluation may change; bind once, then guard and use the stable name.
- Heterogeneous scalar unions in declared parameters, results, fields and enum payloads (including nested occurrences) currently report `T0012`: the general declared runtime carrier is not implemented. Use an explicit enum. Local flow unions, ordinary optionals and aliases normalizing to one arm remain supported; incompatible scalar, generic and collection-element uses of a local union are diagnosed before lowering.
- A local declared union retains its alternative set across reassignment, while boundary checks use the proven reaching arm. Narrowed or otherwise proven single-arm reads may satisfy scalar/generic contracts; unresolved mixed-carrier conversions remain diagnosed. Optional `is a none` checks use optional storage, including the present continuation after an absent branch returns.
- Returning a narrowed generic optional payload may transfer ownership from inside a loop; return is not a back edge. Reads in catch/finally, after a throwing return's try, or in later owned arguments of the same returned call require preserving the value. Concrete Clone preservation is supported; non-Clone/unconstrained transfers that need preservation report `T0135`.
- Call arguments and borrowed receivers retain their loans through invocation, including nested argument evaluation: an earlier read-only borrow and later owned read of the same place require one proven Clone conversion (`T0135` without that proof); an explicit overlapping move reports `T0058`, and an earlier exclusive borrow reports `T0149`. Function-value/alias calls follow the same rule; unrelated owners transfer normally, and consuming receivers introduce no borrow loan.
- Send/Sync proofs on interface-bounded generic captures do not imply `'static`. Escaping owned callable environments require a separate lifetime proof (`T0084` when unavailable); local shared callable aliases and collections may retain shorter inferred lifetimes. Capturing a non-Clone binding transfers it, so a later closure cannot capture it again (`T0058`); repeated invocation of the first shared closure remains valid.
- Collection stores through caller-owned references (including aliases and nested destinations), and stores into collection parameters or class fields with a declared owned callable ABI, require the escaping capture lifetime proof. An independent local collection copy may infer a shorter lifetime without changing caller storage.
- Loop element bindings retain callable capture provenance from their iterable; extraction and aliasing do not prove an escaping generic environment static.
- A direct presence guard on a named optional callable selects its callable signature for argument checks and shared/mutable/consuming/async/throwing invocation. Invalidated or unproven calls report `T0039`; consuming payloads transfer once and reuse reports `T0058`.
- A stable read-only `ref (T|none)` observer supports `observer != none` narrowing to a read of the original `T`, including checked shared-backed observers. This does not copy the lender, grant mutation, or change its physical nullable reference carrier at a branch join.
- Static optional return postcondition (distinct from block narrowing): a concrete `T`-returning function or method may return an exact static `T|none` member after a preceding sibling `if member == none` / `if none == member` with no `else`, exactly one direct compatible assignment to the same textual member in that body, no other body write, and no intervening write. Every unmet condition leaves the return expression `T|none`; instance members and other member expressions never receive this proof.

## INTEGER

```yaml
int_semantics: mathematical exact signed integer
runtime_tiers: i64 -> i128 -> arbitrary precision limbs
overflow: representation promotion, NOT source throw
normalization: after every operation choose smallest exact tier
fixed_width: distinct types; retain width; ordinary arithmetic checked
signed_division: Euclidean quotient/remainder
host_lowering: direct Rust operators only if complete semantics match
capability: target without arbitrary promotion must prove bounds or reject; never silently bound int
bitwise_int: infinite two's-complement
right_shift: arithmetic/flooring
left_shift: exact
left_shift_resource_limit: 1048576  # inclusive count for one nonzero int shift; larger throws resource-error
negative_shift: throws negative-shift-count
```

- Small multiplication computes exact `i128` intermediate; wider operations preserve exactness.
- Division by zero throws `division-by-zero`.
- Fixed widths require explicit `checked`/`wrap`/`saturate`/`overflowing` family children, never host build-mode behavior; fixed-width shift counts need their own source-language contract rather than inherited host behavior.


- A constant expression is a literal, unary-negated literal, parenthesised constant, or compile-time arithmetic combination. Its whole-number/decimal spelling does not fix a type. Typed binding initialization or assignment, a parameter default, a declared argument or return, a declared element or field, and a typed numeric operand supply context.
- Integer constant folding uses exact arithmetic with unbounded intermediates and checks only the final destination value. Floating folding performs each operation at destination precision, matching runtime arithmetic rather than rounding an exact result once; finite decimal/non-integral results may round normally, but an integral whole-number value must be exactly representable. An admitted constant materialises directly with no conversion/check. Outside context, whole-number constants are `int` and decimal constants are `float`.
- With one typed numeric operand, a constant takes that type; shift counts are exempt. Two differently typed integer values promote to the smallest integer type containing both source ranges, or `int`. Integer/floating value mixtures remain rejected.
- Numeric destinations admit every numeric source exactly or throw: range-contained widening has no representability check or conversion-error path; narrowing checks; integer-to-float requires exact representability; float-to-integer requires finite, integral, in-range input. Declared types and constant evaluation decide acceptance; range analysis may remove checks, never decide it.
- Named arithmetic families attach to `integer`: `add`, `subtract`, `multiply`, `divide`, `remainder`, `div-rem`, `negate`, `shift-left`, `shift-right`. Operators invoke each family's default child.

```yaml
policy_children: checked | wrap | saturate | overflowing
policy_receiver: wrap/saturate/overflowing attach to fixed-integer ONLY; int has no bounds to wrap or clamp
int_children: default on every family; checked variants only for divide, remainder, div-rem (zero divisor)
overflowing: returns 'overflow-result of T' with value T and overflowed bool
div_rem: returns 'div-rem-result of T' with quotient T and remainder T; default and checked only, never wrap/saturate
div_rem_reason: a wrapped quotient breaks the quotient/remainder identity the result object exists to guarantee
shift_fixed: default and checked reject counts outside the width; wrap reduces count modulo width; saturate absent
shift_int: exact left shift with no integer width bound, but a per-operation count limit for nonzero values (resource-error); zero is exempt for nonnegative counts; right shift is arithmetic with no count limit; both reject negative counts and have no count-policy children
postfix: '++' and '--' are STATEMENTS, never expressions; they produce no value
postfix_rationale: expression-valued increment is the source of C read-modify-write sequencing problems and buys nothing; write the two operations
postfix_policy: they select the default add/subtract child only; other policies need explicit assignment
```
## FLOATING-MATH

```yaml
receivers: float32 | float64
method_shape: computational members are methods; floating results preserve receiver type
properties:
  finite: neither infinity nor NaN
  infinite: either infinity
  not-a-number: NaN
  negative-sign: IEEE sign bit, including negative zero and signed NaN
  zero: either signed zero
  normal: finite non-zero value with a full-precision significand
  subnormal: finite non-zero value below minimum-positive-normal
roots_powers:
  square-root: 'value.square-root;'
  cube-root: 'value.cube-root;'
  hypotenuse: 'value.hypotenuse; other'
  power: 'value.power; exponent' -> same floating type
  integer-power: 'value.integer-power; exponent int32'
exponentials_logs:
  exponential: base e
  binary-exponential: base 2
  exponential-minus-one: exp(value)-1 without near-zero cancellation
  natural-log: base e
  natural-log-one-plus: ln(1+value) without near-zero cancellation
  binary-log: base 2
  decimal-log: base 10
  logarithm: 'value.logarithm; base'
trigonometry:
  sine: radians
  cosine: radians
  sine-cosine: tuple [sine, cosine], combined target operation when available
  tangent: radians
  arc-sine: radians
  arc-cosine: radians
  arc-tangent: radians
  arc-tangent-two: 'y.arc-tangent-two; x' -> quadrant-aware angle
scalar:
  absolute: clears the sign bit
  copy-sign: 'magnitude.copy-sign; sign-source' -> magnitude bits with source sign bit
  minimum: number-preferring minimum; -0 precedes +0
  maximum: number-preferring maximum; +0 follows -0
  clamp: 'value.clamp; lower, upper' -> ordered minimum/maximum; NaN bound or lower > upper produces canonical NaN
  fractional-part: value minus truncation; signed zero follows receiver
  multiply-add: 'value.multiply-add; multiplier, addend' -> one fused final rounding
algorithm:
  next-up: next representable value toward +infinity
  next-down: next representable value toward -infinity
  decompose: 'value.decompose;' -> object with mantissa Receiver and exponent int32; finite non-zero value = mantissa * 2^exponent and 0.5 <= abs(mantissa) < 1
  scale-binary: 'value.scale-binary; exponent int32' -> value * 2^exponent with one destination-precision rounding
descriptor_constants:
  radix: int value 2
  significand-digits: int value 24 for float32, 53 for float64
  epsilon: distance from 1 to the next larger value
  minimum-positive-normal: least positive normal
  minimum-positive-subnormal: least positive representable value
  minimum: least finite value
  maximum: greatest finite value
edge_contracts:
  no_throw: floating domain/range conditions produce IEEE NaN, infinity, signed zero, overflow, or underflow
  nan: unary target operations preserve NaN category; payload/sign are unspecified except copy-sign, next-up/down, decompose, and receiver-NaN clamp retain the input bits
  hypotenuse: infinity wins over NaN
  clamp: receiver NaN is retained; an invalid bound pair produces canonical NaN
  fractional-part: NaN or either infinity produces NaN
  next: NaN and the outward infinity are unchanged; moving inward from infinity yields the corresponding finite extreme
  decompose: signed zero and non-finite receivers are returned unchanged with exponent zero
rounding: every operation runs at receiver precision; scale-binary has one ties-to-even rounding; only multiply-add is fused
accuracy: exact bit operations and classification are exact; elementary/transcendental operations use the target primitive's documented result with no portable ULP guarantee
reproducibility: deterministic for one compiler version, target, standard library, and float mode; cross-target bit identity is not required
lowering: direct target primitive or smallest compiler-owned scalar support routine; no scientific dependency
excluded: Bessel, incomplete gamma, distributions, linear algebra, arrays
```

- Classification and `negative-sign` are properties and cannot be invoked. Every other member above is a method, including zero-argument methods.
- Same-floating arguments must admit the receiver type. `integer-power` and `scale-binary` require an `int32` destination-compatible argument. `decompose.exponent` is `int32`.
- `minimum` and `maximum` return the numeric operand when exactly one input is NaN and return NaN when both are NaN.
- `power`, logarithms, inverse trigonometry, roots, and exponentials inherit the stated target primitive's IEEE special-value selection. A negative finite base with a non-integral floating exponent and an out-of-domain logarithm or inverse trigonometric input produce NaN.
- Compile-time evaluation, if provided, must match the runtime contract and approximation policy.

## COERCION

```yaml
form: receiver family/policy; 'value.coerce; destination-type' | 'value.coerce.checked; destination-type' | 'value.coerce.lossy; destination-type' | 'value.coerce; destination-type, converter'
family: invocation is the throwing default | coerce.checked | coerce.lossy | coerce.wrap | coerce.saturate
default_child: 'default' exists in compiler metadata for reflection only; source lookup of 'default' is rejected
implicit_numeric_destination: assignment/argument/return/element/field accepts exactly or throws; no written coerce required
exact_widening: source range contained by destination exact values; representation change, no representability check/conversion-error path
checked_narrowing: direct representability check; integer destination failure throws integer-conversion-overflow
float_to_integer: succeeds only for finite, integral, in-range values; otherwise integer-conversion-overflow
integer_to_float_implicit: succeeds only when this integer is exactly representable; otherwise throws
integer_to_float_written: 'value.coerce; float-type' requests IEEE round-to-nearest, ties-to-even; inexact result is ordinary
float_narrowing: exact finite values, signed zero, and signed infinity arrive with sign preserved; rounded finite values and every NaN throw integer-conversion-overflow
float_to_integer_written: NO declared coerce pair - choosing an integer for a fractional value needs a rounding mode and coerce never takes one; 'ratio.coerce; int' is absent while 'count int = ratio' is admitted
float_rounding_methods: round (ties-to-even) | floor | ceiling | truncate; each is invoked with ';' and yields an integer before destination conversion
float_out_of_range: written coerce throws coercion-error; never yields an infinity
float_nonfinite_written: floating-to-floating coerce preserves signed infinity and NaN category; these are not finite-overflow failures
lossy_float_narrowing: 'float64.coerce.lossy; float32' is the sole declared lossy pair; it is infallible IEEE round-to-nearest, ties-to-even, preserving signed zero/infinity and NaN category, allowing underflow to signed zero and overflow to signed infinity; NaN payload preservation is not portable
string_parse: accepts exactly the destination's canonical text-display spelling
coerce_options: NONE - compiler-declared coerce takes only its destination; the optional second positional argument on bare coerce is the complete caller-supplied converter, never a radix or format option
parse_family: 'value.parse; callback' - the callback is REQUIRED; there is no built-in destination-owned parse
parse_result: result type comes from the callback's declared return, not from a destination descriptor
parse_checked: 'parse.checked; callback' catches a throwing callback and yields absence
parse_v1: callback must be a statically resolvable function name, not an arbitrary expression; resolved and inlined like a coercion destination
parse_union: a union return is checked at the destination by ordinary union rules; no parse-specific recheck
radix: third distinct operation - 'text.radix; 16' -> int (interpret), 'value.radix; 16' -> string (render)
radix_narrowing: ordinary coercion, grouped per call extent: '(text.radix; 16).coerce; int8'
declared: conversions are declared per source/destination pair; an undeclared pair is absent from the type, not a runtime failure
bool_to_int: declared, total, lossless (false 0, true 1)
int_to_bool: NOT a conversion; use an explicit comparison
failure_value: default child throws, checked returns none; neither substitutes a value
lenient_child: a total 'substitute on failure' conversion (PHP intval style, 0 for unparseable) is allowed ONLY as a separately named child, never as plain coerce; optional and unspecified in v1
callback: "'value.coerce; Destination, converter' admits an otherwise undeclared pair; converter is an ordinary synchronous 'function from Source to Destination', both arguments must be positional, exactly one callback is invoked exactly once, and ordinary declared throws propagate"
locale_parse: imported formatting facilities only, never coerce
universality: no guarantee any type coerces to any other
destination: version-one destinations resolve to finite compiler-known descriptors
lowering: contextual constants materialise directly; widening changes representation; checked conversion narrows/widens-back/compares; equivalent implicit and written integer narrowing emit equivalent checks
```

- The receiver evaluates once before policy selection and destination arguments. The whole call resolves policy availability statically; a selected family is not a storable bound-method value in version one.
- `checked` returns `T|none`; `wrap` and `saturate` exist only for supported fixed-width destinations. Flat `checked-coerce`, `wrapping-coerce`, and `saturating-coerce` spellings are invalid.

## TEXT DISPLAY

- Core text display returns `string`; version one implements it for strings, all integer types, all float types, booleans, and `none`, but not arbitrary `bytes`.
- Integers render base ten without grouping; floats use shortest round-trippable decimal text and preserve negative zero; booleans/absence render `true`, `false`, `none`.
- Core `print` displays arguments left-to-right and appends a newline. Unsupported display is a typed error; locale, styling, width, and precision require imported formatting facilities. Float lowering must normalize Rust's `NaN` spelling to canonical `nan` while also pinning `inf`, `-inf`, negative zero, and shortest round-trippable finite output.
- Version-one dynamic alternatives are finite and compiler-known, so protocol availability and typed-boundary compatibility are checked across all alternatives statically. Runtime display type errors are reserved for later or foreign erased dynamic values.

## VALUE / REF / MOVE / LIFETIME

```yaml
ordinary_assignment: copyable values use value semantics; resource-owning values transfer automatically
implementation: COW/share storage allowed if mutation cannot leak
mutation: separates backing storage before observable change
observation: read-only builtin operands and storage-preserving native borrowed inputs lend existing places; neither explicit ref nor an owned input snapshot is required merely to read
native_boundary: preserve &str versus &String and identity-element collection backing through direct calls and synchronous provided-interface facades; owned inputs and representation conversions retain their actual ABI
read_lifetimes: scoped mutation/evaluation-order conflicts retain snapshots; immediate text/byte loops traverse lazily and release iterators at loop exit; direct awaits may lend stable inputs, retained native tasks own value inputs (moving or sharing COW backing where possible), and shared guards do not span await
ref: explicit non-owning source-visible identity; does not extend lifetime
mutable_ref: explicit non-owning mutation authority; noncopyable exclusive loan with bounded reborrows, no implicit ownership, synchronization or read-only upgrade
shared_ref: explicit shared identity plus shared ownership; extends lifetime
shared_ref_copy: copies the owning handle, not the referent; shared references to resource-shaped or non-Clone native values remain copyable in class/enum fields and collection indexing/iteration
reference_provenance: compiler-tracked; derived references may narrow, never widen lifetime
interior_ref: separates COW, pins path, cannot escape/replace/remove while live
reference_provenance_shape: owner source span + external-lender parameter span + ordered Field/Element/CallResult projections + first mutation/move/replacement lifetime end; parentheses preserve it and bindings, arguments/results, captures, and borrowed iteration copy or narrow it
reference_reassignment: ordinary read-only references retain provenance per reaching write and preserve earlier reads; aliases retain branch alternatives; retargeted returns select the new single parameter lender, while distinct-lender joins remain T0068; eligible independent reaching stores avoid coupling unrelated native lifetimes
reference_lender_inference: a reference-returning callable must select exactly one reference parameter by return-flow analysis, including fixed-point propagation through calls; parameter count never chooses, and by-value/local/ambiguous origins reject
reference_contract_identity: function inventories are namespace-wide; return-lender inference and containing-function selection must match the defining source file before comparing byte offsets
reference_callable_environment: an anonymous callable returning an ordinary reference into its captured environment rejects with T0145 before native lowering; borrow from an explicit reference parameter or return an owned result instead; local-owner and ambiguous parameter results remain T0068
reference_elements: list/map/unordered-map element borrows are supported; owner mutation that can invalidate storage ends the element path; indexed element removal through a mutable ref mutates the caller's collection; unsupported index owners reject before lowering
reference_indexed_read: `items[index].name` borrows the item and copies only `name`, even when a generic item cannot be copied. Synchronous non-retaining shared methods and read-only callable arguments can observe an indexed item or resource-loop item directly. Use `ref items[index]` for an explicit element reference.
reference_lowering: a provenance-bounded ordinary ref lowers to a target borrow and reads without owner upgrade/lock/clone; selected reference-return lenders become explicit Rust lifetimes; shared ref alone keeps Arc<TerraneSharedCell<T>> checked synchronized ownership, while an ordinary observer of the same explicitly shared owner uses a non-owning weak handle
reference_field_payloads: ref owner.field borrows the declared field payload, including inherited/wrapped required fields; internal proven-initialization Option slots do not appear in the reference type
callable_field_payloads: direct invocation calls the initialized field payload rather than synthesizing a bound method; local aliases use ordinary callable value separation; mutable field calls update stored environment state while an independent copied callable keeps its own state; required async/throwing fields retain their declared ABI
callable_field_consumption: implicit consuming instance-field calls and owned snapshots (including unused aliases, returns and nullable/async fields) report T0135; explicitly move an instance field when ownership permits; static consuming-field reads, presence checks and moves currently report T0135 (no static take/borrowed-presence lowering); static declarations and owned-callable assignments remain supported; real consuming-method references retain bound-callable construction
static_field_assignment: bare RHS names are value operands, never local declarations; validate against the complete declared destination type, including optional callable erasure; missing/instance-only members report T0105 and read-only static methods T0072; grouped targets remain writes; RHS evaluates once before slot acquisition; storing an owned consuming closure transfers it and later local reuse reports T0058
static_callable_invocation: shared/mutable static fields invoke an owned snapshot after releasing the slot guard, preserving async/throwing ABI in expressions and discarded-result statements; repeated direct mutable calls use independent state, while repeated calls of one local snapshot retain its state; real static methods retain method dispatch
transparent_grouping: parenthesized assignment places retain namespace permissions (S2021), constant protection (S2022), availability and ownership; grouped call statements execute once with ordinary mutation, await, throwing and callable-release behavior
field_method_names: fields and real methods cannot share an effective instance/static member name (T0063), including inheritance/trait composition; static and instance namespaces remain distinct; field-initializer function metadata is not a real method
reference_argument_contracts: borrowing is selected by the source or projected declaration; callers pass ordinary expressions; explicit ref at any call argument or return expression rejects with T0146 ("remove `ref`"); projected Rust borrowed arguments and invocation-scoped native views retain their declared conversion contracts
reference_argument_places: source ref parameters borrow compatible places implicitly; a computed value may supply a read through a synchronous call or direct await when it cannot escape in the result or a store. An owned call result can be read directly, but borrowing its field requires binding the result or the field value first (T0064). A temporary cannot supply a mutable loan, retained task or selection case (T0064). Local ref bindings remain explicit; referent representation is invariant (exact referent type only), so subtype/interface-to-ref-base borrowing is currently unsupported; future assignability support is undecided
reference_type_precedence: ref binds tighter than union |; ref holder|none means (ref holder)|none; use ref (holder|none) to borrow the union
reference_owner_storage: canonical owner-binding facts include implicit ref arguments, so scalar lenders use the declared referent representation rather than incompatible compact storage
reference_writes: plain ref is read-only for source and native values; mutable ref authorizes writes to the original referent, including scalar/whole-value write-through assignment rather than binding retargeting; forwarding, captures, returns and native conversion preserve declared authority and exclusivity; explicit shared storage retains its checked mutation model
generic_reference_return: returning a reference parameter as an owned generic T rejects with T0015, not a lifetime error; declare a ref T result to return a borrow
shared_observer_bindings: inferred and explicitly typed ordinary observers preserve owner provenance and use the same weak carrier; copying an observer copies its non-owning handle
shared_observer_arguments: passing an ordinary observer of explicitly shared storage to a plain ref parameter rejects with T0141; pass the owning shared reference to a shared ref parameter instead; no implicit lock-scoped borrow or snapshot changes reference identity
shared_observer_reassignment: an inferred or typed ordinary observer retains its initial owner's storage kind; reassigning between plain and shared-backed storage rejects with T0142 in either direction; use a separate observer binding; same-kind reassignment retains ordinary lifetime rules
shared_read_guards: standalone field reads through owning handles, weak observers and original shared owners materialize bounded owned results; builtin/native observations may coalesce borrowed-place operands from one canonical binding only when selectors require no guarded reads; snapshot before effectful operands, guarded selectors, or potentially aliased competing guards, and release snapshot guards before subsequent reads/effects, including Copy scalars and inherited getters
shared_write_guards: assignments, required slots and nested collection mutations target live storage, not read snapshots; capture receiver identity before evaluating RHS/arguments and acquire the mutation guard afterward
shared_method_arguments: synchronous guarded source and native calls evaluate explicit arguments in written order and defaults before taking the invocation guard; bounded read snapshots and live write places retain their ordering
shared_method_reentry: runtime checked exclusive shared storage rejects same-thread reacquisition immediately with a shared-reference borrow-conflict panic, including read/read reentry, independent of alias shape; different threads wait normally; guards do not survive await or migrate threads; poison semantics retained; no per-access allocation, recursive mutex or referent snapshot fallback; T0143 remains an early compile-time error for direct aliases and local straight-line copy/reassignment identities (owning/weak/original owner); loop proofs, return-identity inference in this check and transitive helper summaries are removed; cross-thread lock-order cycles and native locks remain application responsibilities, not a deadlock-freedom guarantee
shared_async_methods: source async methods invoked through shared storage own a receiver handle; each field access and synchronous method call acquires its own bounded guard, no borrowed guard spans await and no whole-referent snapshot is mutated; accesses may interleave on a threaded executor even without await, so this.total = this.total + 1 is not atomic, nor are await-free statements or segments or whole async methods transactions; put read-modify-write in a synchronous mutable helper invoked through this, whose body runs under one receiver guard
shared_async_field_lenders: a non-consuming async method cannot invoke another shared/mutable async source method on an inline object field of this or create a plain reference into it without a scoped lender (T0135); the outer handle is not a child handle and no implicit snapshot changes receiver identity; a copyable field may be explicitly bound to an owned snapshot, while a field containing an explicit shared ref retains its supported owning-handle path
source_method_dispatch: source methods keep their identity through plain/ref/shared-ref receivers, including inherited methods whose names match builtin families such as add, multiply, encode, parse or radix; source signatures are validated instead of builtin arity/policy rules; normal invocation authority still applies
reference_escape: returns are accepted only when provenance reaches the selected external lender; ambiguous call-result lender paths, local or by-value-parameter return, post-lifetime-end use, and ref-to-shared-ref promotion are source errors
resource_ownership: inferred transitively from compiler-known noncopyable fields; no 'linear class' qualifier
resource_assignment: transfers identity and makes source unavailable; no 'move' ceremony required; loop-body declarations and for targets initialize a fresh binding value on every iteration, so their consumed state does not cross the back-edge, while moved bindings originating outside the loop remain unavailable on later iterations until explicitly rebound
owning_interfaces: explicit owning interface declarations and interfaces declaring a consuming instance method are noncopyable; erasure transfers the concrete owner, assignment/calls transfer the interface value, and use after transfer or consuming invocation is rejected; ordinary copyable interfaces retain value semantics
resource_argument: a statically non-copyable value passed by value transfers automatically; lowering may use a target-language move
move: explicit transfer request for a value ordinary assignment would copy; optional emphasis for an already-required non-copyable transfer
constants: cannot rebind
constant_scope: rejects reassignment regardless of lexical or namespace-local identity tier
parameter_and_for_target_reassignment: allowed within lexical scope; value semantics preserve caller arguments and iterated collections
lowering_mutability: emit mutable target storage only when resolver-backed write analysis finds a reassignment
cleanup: deterministic lexical destruction; each independently owned source value has one lifecycle lineage and invokes each applicable `destruct` once when that lineage ends, ordered most-derived class to root base; value separation copies state into a fresh lineage, compiler representation clones cannot multiply the hook, transfer moves it, and `ref` never delays it
consuming_receiver: a consuming method on an owned source-object binding transfers its existing lifecycle lineage rather than separating a copy, including parenthesized receivers and bindings stored across try/finally; projected copyable native receivers retain their separately proven clone-conversion contract
cycles: only `shared ref` forms ownership edges; the native target rejects statically provable strong cycles in descriptor fields, including through collection element types, while acyclic shared fields remain valid; later mutation-created cycles not visible in that graph are not collected and must be broken explicitly; ordinary `ref` back-edges are excluded
```

Reference choice, in expected order of frequency:

```yaml
ordinary_value: default; independent value semantics
ref_T: normal non-owning observer; preserves identity and requires proven lifetime
shared_ref_T: uncommon shared owner; preserves identity and keeps the value alive
```

Ordinary value assignment may share copy-on-write backing storage while no copy is mutated, making
read-only passing, returning, and assignment reference-cheap without shared source-level identity.
Mutation separates the value before it becomes observable elsewhere. Do not introduce a reference
merely to avoid a copy; use it only when aliases must observe the same identity and mutations.

Use `ref` when an alias observes an identity owned elsewhere, such as a bounded local alias,
child-to-parent back-pointer, subscriber, or cache entry. Direct access is accepted only while the
originating owner is proven alive; escape or use after its lifetime ends is rejected. Use
`shared ref` only when the alias must also extend the identity's lifetime. Lowering may optimize
representation but must never silently promote `ref` to `shared ref` or discard authored ownership.

[reference-async-suspension] A non-owning `ref` may cross `await` only when its originating owner is
proven alive throughout the suspended state. `shared ref` may cross by carrying ownership, subject
to the referenced value's thread-safety contract. Neither form changes ownership implicitly.

[reference-observation-transparency] A valid `ref T` or `shared ref T` exposes `T`'s ordinary
members, methods, and value consumers: `ref bytes` may call `decode`, and printing `ref int`
observes the integer. This is receiver/read transparency, not type conversion. Assignment,
parameter, and return boundaries retain the authored reference contract; neither `T`, `ref T`, nor
`shared ref T` silently becomes another.

Distinct contracts: `ref T`, `shared ref T`, `user-ref of T`, `raw-address of T`, `array-ref of T`,
`c-pointer of T`, callable ABI addresses. Never silently convert or weaken.

## CONTROL

```terrane
if condition
  ...
else
  ...

while condition
  ...

for item in things
  ...

for i = 0; i < limit; i++
  ...
```

- Three-clause calls require grouping: `for i = (start-at; limit); ...`.
- `++`/`--` are statement/update operations on compatible mutable numeric bindings. They produce NO value and cannot appear in expression position; grammar places them in `update-statement`, not `postfix-expression`, and they are permitted in a three-clause `for` clause.
- `switch selector` evaluates its selector once, then compares each case's comma-separated alternatives with ordinary equality in source order; only the first matching case executes.
- Bare `switch` uses one ordinary truth-protocol predicate per case, evaluating cases lazily in source order. Predicate bodies retain ordinary conditional narrowing.
- Both switch forms require at least one case and permit a unique final `case else`; no fallthrough. Bodies belong to the surrounding function, with ordinary availability/type/effect/ownership joins including the unmatched path when no default exists.
- `match` is closed enum statement decomposition with checked variant coverage and payload binding, not arbitrary value or predicate dispatch. Value-producing and finite-union matches remain unsupported.
- `label` and `goto` remain reserved and unsupported.

## ERROR / CALLABLE

```terrane
from /core/errors import throwable

class config-error implements throwable
  message string = ''
  path string = ''
  function construct; path string, message string
    this.path = path
    this.message = message
  function render string;
    return this.message

// Executable coverage: tests/conformance/run/custom-throwable/case.trn.
function load string throws config-error; path string
  throw config-error; path, >configuration is invalid
```

- Every thrown value MUST statically conform to structural `throwable`; arbitrary dynamic values are
  never throwable.
- `throw expression` throws an existing instance. For a throwable class designator, `throw class` and `throw class;` construct with no arguments; `throw class; args` constructs with supplied arguments. These forms throw the resulting instance using ordinary constructor arity and type checks. User-defined throwables need no separate `instance` expression, just like built-in throwables.
- `throwable` surface: class-provided `message string` and synchronous, non-throwing, zero-argument
  `render string`; compiler-supplied `cause throwable|none`, defaulting to `none`, in the runtime
  envelope. Runtime also retains the concrete descriptor and deterministic source-context chain.
  Descriptor identity, never message text, drives matching.
- The envelope preserves the source class's `message` separately from its `render` result, captured once at the throw. Envelope `render` produces a full diagnostic using that display text plus descriptor, cause, and source context; rethrows preserve both texts. Catch bindings remain envelope-only: arbitrary source-instance fields and methods are not retained or exposed.
- Generic throwable applications use the canonical base class descriptor for conformance, inferred escaping sets, throwable bounds, and runtime catch matching. `catch boxed-error` handles a thrown `boxed-error of int`; ordinary generic constructor type checks still apply. Import aliases retain the same identity. Executable coverage: `tests/conformance/run/generic-throwable/`.
- `/core/errors` implements `throwable` for the following numeric and conversion errors (see [the full surface](surface-today.md) for other built-ins):

```text
arithmetic-overflow          checked fixed-width result outside receiver range, incl. signed MIN / -1
division-by-zero             zero divisor for / % div-rem, every integer type and mode
integer-conversion-overflow  exact-or-throw numeric arrival cannot preserve the source value: integer out of range, fractional/NaN/infinite float into an integer, or an integer not exactly representable by a float. Name is broader than 'integer'/'overflow'; see OPEN
negative-shift-count         negative count in a named or infix integer shift
resource-error               left shift of nonzero int by more than 1,048,576 bits
coercion-error               coercion has no compatible result outside the overflow case above
```

- `catch A, B, C as error` matches any listed throwable descriptor with one shared body; `as error` is optional and remains an envelope-only `throwable` binding. The descriptor list is single-line, has no trailing comma, and validates every entry. Clauses are tried in source order; duplicate or unreachable descriptors within or across clauses are compile-time diagnostics. Handler-thrown errors escape the entire `try`, never enter later catches.
- Catch class alternatives match exact canonical class identity; only the `throwable` interface is accepted as a catch-all descriptor. Other interface alternatives are currently unsupported. `throw error` for a catch binding preserves runtime kind/cause but statically escapes as `throwable`, not the matching class or grouped set; a narrower `throws` bound can fail with `T0027`.
- `finally` always runs and may replace a pending outcome only by explicitly returning or throwing.
- After moving a local or parameter in `try`, restore it before every reachable read. A failing or cancelled replacement does not count. Cancellation at `await` skips `catch` and enters `finally`; cleanup itself is shielded. A guaranteed inner `finally` rewrite is visible to outer handlers. Nested callable bodies have independent return and loop-control state.
- Each core throwable carries `message`, `cause`, context, and structured operation/type detail;
  other throwable classes are declared by packages/adapters, never implicitly synthesized.
- Recoverable throws lower through compiler-owned Rust `Result`-like flow; panic is separate and
  fatal.
- Generated errors use a 16-byte `kind + origin TerraneSite + optional boxed detail` header.
  Built-in messages derivable from `kind` stay lazy; message/cause/propagation frames allocate detail
  only when present. Fresh failures set origin once; propagation only appends frames, through
  type-distinct lowering helpers.
- `TerraneSite` is a compiler-owned, dense, deterministic per-program semantic-site ID. Emitted
  tables map it to file, enclosing callable, and exact source range; comments preserve local
  generated-Rust readability. Numeric IDs are golden-level lowering details, not cross-build keys.
- Tagged-pointer error packing is rejected absent a hard binary-size or measured calling-convention
  requirement: it trades derived safe ownership for generated `unsafe` without a throughput gain.
- Compiler infers the exact escaping throwable set transitively for every callable, public or
  private, after catches and `finally` replacement.
- Optional postfix `function name Return throws T; parameters` is an upper-bound contract, NOT
  effect narration: every escaping throwable must conform to T or compilation fails. Omission means
  inference, not `nothrow`.
- Reflection separately exposes `throwable-contract` (written upper bound, if any) and
  `escaping-throwables` (current inferred concrete set), even when private bodies are stripped.
- Callable compatibility admits fewer compatible throwables, never an incompatible one.
- Shared-reference callable storage rejects native-reference mutators with T0140, including collection constructors, element/value method arguments, and indexed assignment. Direct calls, inferred aliases, shared observers, and native-selected mutable callbacks remain supported.
- A written callable type with `throws T` admits only implementations whose exact escaping set
  conforms to `T`. An implementation may be infallible or narrower. Omitting `throws` declares an
  infallible callable type. Every source callable has either exact inferred metadata or an explicit
  written storage contract; no implicit broad fallback is introduced.
- Nested callable results associate right. In
  `function from A to function from B to R throws Inner throws Outer`, `Inner` constrains the result
  callable and `Outer` constrains the outer callable. `async function` uses the same postfix rule.
- Exact named-function, closure, bound-method, and inferred-binding metadata survives callable
  conversion. An explicitly typed binding retains both that exact initializer summary for reflection
  and its written contract as the storage ABI and invocation bound. ABI selection follows the written
  bound independently, so widening a proven-empty implementation does not falsify its exact escaping
  set even though storage becomes result-bearing.
- Callable contracts are orthogonal, not one permission-like effect algebra:

```yaml
invocation:
  written: function = shared; mutable function; consuming function
  exact: inferred authority used by the body; may be weaker than written, never stronger
  substitution: shared -> shared|mutable|consuming; mutable -> mutable|consuming; consuming -> consuming
  environment: shared observes; mutable owns repeatable receiver/captures exclusively for the full call and serializes overlapping invocations of the same value; consuming transfers and is one-shot; separated mutable values have independent environments and serialization boundaries
  composition: invocation prefix precedes async; throws remains a postfix upper bound
throws: exact inferred escaping set plus optional written upper bound
async: invocation produces a task; `await` consumes a task and marks a possible suspension point
unsafe_declaration: "`unsafe function` and `unsafe interface` make safety part of declaration identity; safe and unsafe same-name declarations may coexist"
unsafe_invocation: "`unsafe operation; ...` selects only an unsafe declaration and relaxes only that operation's external safety obligation; ordinary calls select only safe declarations"
unsafe_acknowledgement: declaration and invocation are independent acknowledgements by API author and caller; neither can infer or manufacture the other, so call-site `unsafe` cannot reinterpret a safe declaration and declaration-site `unsafe` cannot authorize an ordinary call
unsafe_construction: "`construct` cannot be unsafe because `instance` has no independent unsafe acknowledgement; use an explicitly named unsafe factory when construction carries an external obligation"
unsafe_conformance: "`implements unsafe Interface` selects an unsafe interface; interface safety is independent of each method's own safe/unsafe call contract"
interface_transfer: authored interface dispatch values are Send and Sync by contract and satisfy containing-field obligations compositionally; every implementing class, including a subclass inheriting the interface, separately proves both obligations from its complete effective instance-field set; projected interfaces retain separately proven native Send/Sync capabilities
unsafe_function_values: unsafe-only declarations cannot become first-class function values; bare references select a coexisting safe declaration or are rejected
unsafe_boundary: typed unsafe declarations, concrete adapters, and `unsafe rust`; never an untyped generic unsafe block
inline_rust_destination: value-producing rust/unsafe rust binding declarations require an explicit destination type; inferred names and untyped _ discards reject with T0006; standalone statement blocks and declared return destinations remain supported
inline_rust_raw_bodies: standalone rust/unsafe rust, typed native binding initializers, and return rust/return unsafe rust introduce raw Rust bodies; native strings, macros and operator spacing are not lexed as Terrane
inline_rust_native_mutation: explicit `&mut` borrows of free native values in parsed Rust blocks contribute to binding/reference-parameter mutation inference; named and anonymous callable signatures and forwarding reborrows preserve optional native carriers; read-only refs remain shared; Rust-local shadowing does not widen source authority, and opaque Rust method-call mutability is not inferred from method names
inline_rust_binding_resolution: free native value references select the innermost visible Terrane binding; reference parameters may shadow enclosing owned values without capturing or cloning them; actual non-copyable owned access still rejects with T0134
inline_rust_namespace_initializers: free value reads resolve visible same-namespace variables as well as constants and participate in initialization dependencies, cycle and availability checks; Rust-local shadowing and the function boundary remain in force
inline_rust_closure_captures: outer values read only inside a closure's rust/unsafe rust body still participate in ordinary capture semantics; establish capture snapshots before constructing the closure, not solely inside its invoked body
derived_facts: suspension points, exact receiver/capture authority, unsafe declarations or `unsafe rust` use, I/O, allocation, blocking, shared mutation, and foreign transitions MAY be inferred for validation/tooling but are not interchangeable contracts
foreign_boundary: expressed by a concrete runtime/import/adapter/ABI construct; never transitive to ordinary callers
purity: no `pure` qualifier; a future contract requires independently defined observable guarantees
```
- Reflection may group retained contracts and derived facts for inspection, but compatibility and
  validation apply each contract's own rules. Ordinary I/O requires no compiler-issued authority
  token.
- Reflection is ordinary value access: invoking a consuming callable consumes that value, so its
  contract metadata must be inspected before invocation or through a separate owning value.
- Uncaught throwables render deterministic cause/source chains; foreign failures preserve native
  traceback/details after translation to a declared throwable class.

## COLLECTION / TEXT

Core environment provides object protocols/facilities for list, map, set, tuple, range, and entry; import them explicitly from `/core/collections` unless prelude changes normatively.

- List construction uses ordinary invocation; maps use named construction arguments; sets/tuples likewise object facilities.
- Empty collection constructors use a matching declared destination from bindings, assignments, returns, fields, or call parameters (including constructors); grouping preserves that context. Optional destinations provide their collection payload type, while `none` and mismatched optional values retain ordinary compatibility checks. Without an item-type destination, an empty constructor still requires an explicit type.
- Generic collection arguments substitute explicit callable/owner selections before contextual validation; unresolved filled literals infer normally, while unresolved empty literals remain source errors. Declared/inferred native-view lists and tuples preserve native lifetime metadata and lenders through aliases and appends; Copy views remain independently reusable. Value/reference loops retain native member demand and borrow mode; local-lender collection escapes report `T0240`.
- Value iteration over native-view collections preserves their storage for later reuse; bodies that mutate the collection iterate an independent element snapshot. Shared-reference loops reject collection mutation. Nested loop binders retain element demand and separate declaration identities without losing live function-owned post-loop joins.
- Mutable-reference iteration retains exclusive owner access throughout the body, even with an unused binder; conflicting owner access reports `T0149`. Ordered/unordered map entry iteration supports local native lifetimes, including nested maps, without a static-lender requirement.
- Non-Clone scoped native elements remain unsupported in maps (`T0101`); sets retain their scalar-element restriction (`T0001`). Lists support non-Clone native transfer and per-iteration append. Fluent/nested list transfers retain the true lenders, not the moved-from view slot; actual receiver borrows still pin that slot. Unordered maps retain value-lender protection through entry iteration and later uses.
- A mutable-reference collection parameter denotes caller-owned storage, even through a local alias. Inserting a local-lender native view into it reports `T0240`, including nested ordered/unordered maps; local collection storage within the lender's region remains valid.
- Lists and ordered/unordered maps can own resources. Reading `items[index].name` observes the element and copies only the copyable field. `for item in items` observes each resource-list item without taking it; `for item in ref items` remains available for explicit references. The owner cannot be invalidated during traversal. Copyable lists keep value snapshots. Resource maps expose `.keys`; observe values by key instead of iterating entries. Owned indexing, `.get`, `.get.checked`, `.iterator`, and map `.values`/`.entries` cannot copy resources.
- Tuple type application is `tuple of Item`; tuples are homogeneous and fixed-length after construction, but runtime length is not part of the type.
- Indexing: `value[index]`; slices/ranges are objects.
- `for x in y` invokes the iteration protocol; comma-separated targets destructure a matching tuple/object item, including `for key, value in mapping` for copyable maps.
- `string` is Unicode text/UTF-8; default length is grapheme count and requires capability.
- Explicit scalar and byte views avoid ambiguity.
- `bytes` distinct from `string`; encode/decode explicit.

```yaml
lookup: default child THROWS (missing-key for map, index-error for sequence); checked returns V|none
lookup_rule: absence is always the checked spelling; no operation returns absence by default
map_removal: remove; key -> Value or throws missing-key; remove.checked; key -> Value|none without mutation on absence
map_removal_order: ordered map preserves remaining insertion order; reinserting a removed key appends it; an absent removal does not separate COW storage
unordered_iteration: deterministic for the same operation history; new items append, removal may fill the removed position with the prior final item, and content-equal values reached through different histories may iterate differently
list_sort: sort and sort.descending stably mutate and return the resulting list; supported items are int, fixed integers, float32/float64 (including float alias), and string only
list_sort_order: strings use Unicode scalar sequence; integers use mathematical value; floating NaNs remain a stable final bucket in both directions, signed zeros compare equal, and descending compares directly rather than reversing
byte_index: integer index -> uint8; negative/unrepresentable/out-of-bounds throws index-error
byte_slice: range index -> new bytes; visits authored half-open/inclusive range and step in order; any invalid selected index throws index-error; valid empty boundary -> empty bytes; never text-decodes
mutators: append/set/clear return the resulting copyable collection; for resource collections they are statement-only. Removal returns the displaced value by transfer, including through a mutable ref parameter.
collection_argument_names: built-in get/get.checked accept index for lists and tuples or key for maps; append/add accept value or item; set uses index or key, then value; remove uses index, key, or value/item for a set; remove.checked uses key. Names, when supplied, must match their written argument positions.
discarded_mutation: statement-form collection mutators require a retained binding receiver; temporary entry/index snapshots are rejected, with explicit expression-result writeback such as nested.set; index, (nested[index].append; value)
release_replacement: displaced logical element released before mutation returns once no owner retains it; COW separation preserves unmutated collection without creating shared source identity
release_removal: removed element transferred to caller; released when returned value is released (immediately if discarded)
resource_collection_transfer: resource-owning lists and ordered/unordered maps use move-only storage; insertion, whole-collection calls, and removal transfer ownership, including named arguments; sets and tuples reject resource elements
release_clearing: elements released in collection iteration order before clear returns
release_destruction: ordered collection releases remaining elements in iteration order
collection_identity: collection remains identity-less even when COW storage is shared or elements carry identity
stored_reference_identity: ref/shared-ref operands compare true iff same referent (including weak/strong pair); releasing stored shared ref destroys referent only after final owner
order: map and set preserve insertion order as an observable contract
unordered_variant: a separate unordered map/set type exists for layout cost; it is DETERMINISTIC (fixed hash seed), not merely unordered
unordered_rule: the performance option must never be the nondeterministic option; it is a distinct type, not a flag
source_iterable: structural; nonthrowing nonasync zero-arg nonmutating iterator -> iterator of Item OR object whose nonthrowing nonasync zero-arg next -> iteration-step of Item; no interface annotation required
iteration_step_construct: iteration-step; value -> item; iteration-step.end; -> end
iteration_end: dedicated end, never none (none may be an item); source iterator retains exhaustion and post-end next does not consult source
iterator_transfer: iterator objects are stateful linear values; transferring a named iterator into for makes its binding unavailable
source_iterator_lowering: for calls authored iterator then next; compiler does not synthesize a collection-specific loop
sequential_pipeline: `with pipeline-sequential result = source` plus filter/map/take fluent stages and final `.collect;`; import modifier from /core/modifiers; local binding/assignment only; list or ref-list input, ordered fused traversal, no intermediate collections; source then callback/count expressions evaluated once in written order before traversal
pipeline_stages: filter takes a bool-returning callback; map changes element type; callbacks are synchronous repeatable one-argument shared/mutable callables accepting exact element or ref element; take accepts integer count at its position; all nonpositive limits suppress callbacks but not source/stage-argument evaluation; terminal collect returns ordinary list
pipeline_ownership: stable input borrowed, guarded/potentially mutated input snapshotted under COW; ref callbacks borrow elements; by-value copies require Clone; mapped owned values transfer; direct borrowed/invocation-scoped map results and consuming/variadic/mutable-ref callbacks reject; callback throws retain inferred effects and catch/finally semantics; no parallel/SIMD strategy implemented
range: half-open by default; explicit 'through' constructor for inclusive ends
range_step: defaults to 1, must be non-zero; direction inconsistent with endpoints yields an empty range
inference: homogeneous literals infer the narrowest common declared type; heterogeneous require explicit union or annotation
cow: separation at first mutation visible through a non-unique value handle
hash_keys: mutable values and identity-bearing resources cannot be hash keys
```

Quoted strings:

```yaml
single_quotes: raw Unicode; only \' and \\ escapes are interpreted; all other backslash sequences remain literal
double_quotes: interpolation plus \\, \', \", \n, \r, \t, \0, \u{1F600}; unknown escapes error
literal_braces: {{ and }} produce { and } only in double-quoted strings; a lone } is an error
interpolation: {ordinary Terrane expression}; inline calls and inner strings use ordinary expression and quote rules; at most two active interpolating levels; non-interpolating inner strings do not count; ordinary expression nesting is unrestricted
selector: whitespace-separated `expr !: key`, only at interpolation-expression top level; `!:` inside nested expressions is rejected
interpolation_renderer: `with (interpolation-renderer; key = 'overview') renderer function from T to string = f`; explicit inventory of keys; function-local callable slot is initialized then ordinarily reassigned; one registration per key/function; registered key overrides interface dispatch; registration slot shadowing is rejected with T0250; no global callable storage
interpolation_protocol: explicit `/core/display::interpolatable`; synchronous `interpolate string; key string`, with `''` for plain interpolation; no default parameter
interpolation_values: built-in scalar types conform; plain unregistered interpolation uses canonical scalar text; direct statically primitive keyed interpolation without registration rejects; primitives through a generic `interpolatable` bound return canonical text for any key; every union/optional arm must conform including `none`; bytes and catch envelopes reject; throwable classes may separately implement the interface
interpolation_effects: ordinary interface calls retain effects, including throws; evaluate the value before loading the selected callback slot; invoke and append before evaluating the next interpolation; no whole-string handler snapshot
```

Single-quoted backslashes other than `\'` and `\\` are preserved, including sequences
such as `\n`; use double quotes for escapes that represent control characters. This intentional
change has no compatibility warning: every other backslash sequence is valid raw text.


String members follow the same callable-family shape:

```yaml
concat: 'a.concat; b, c' -> 'abc'; appends arguments to the receiver, NO separator
join: "': '.join; a, b, c" -> 'a: b: c'; the RECEIVER is the separator
join_bounds: zero args -> ''; one arg -> that arg with no separator; separator never precedes the first or follows the last part
composition_display: every argument converts through canonical text display; no display protocol is a typed error, never a silent rendering
explicit_display: non-bytes builtin scalars expose parameterless `.to-string;`; source classes opt in via safe sync non-static shared parameterless nongeneric `to-string` returning string; inherited/trait methods participate and ordinary throwable inference/catching applies
composition_purity: neither member mutates the receiver; both return a new string
concat_vs_join: distinct operations sharing a subject, not modes of one; two members, not a family
trim: 'text.trim;' both ends | trim.start | trim.end
trim_argument: 'trim.start; "foo"' removes that literal when present, returns unchanged when absent; no separate strip-prefix member
position_children: start means logical index 0 and end the logical last scalar, for every string regardless of script
position_reason: writing direction is a display property; a string stores none, so left/right belong to a directional text type
contains: 'text.contains;' anywhere (default) | contains.start | contains.end; all boolean
contains_v1: exactly start and end; any/all await variadics or collections; 'at' awaits an index-unit decision
find: separate family; default -> text-range|none, find.all -> list of text-range, find.count -> int
empty_search: contains empty -> true; find empty -> first zero-width grapheme boundary; find.all empty -> every grapheme boundary including both ends; count = graphemes + 1
literal_search_boundary: non-empty find/contains operate on scalar sequences, not only grapheme boundaries; a match may end inside a grapheme
trim_modes: default Unicode whitespace; literal argument removes exactly one matching selected prefix/suffix
case_mapping: upper/lower default, .first, and upper.words are locale-independent Unicode operations; case-fold is explicit and locale-independent; upper.words uses default Unicode word boundaries without dictionary segmentation
normalise: explicit nfc/nfd/nfkc/nfkd children
unicode_profile: version one pins Unicode 18.0.0 through ICU4X 2.4.0; case mapping/folding, whitespace, normalization, default word and grapheme segmentation use that data; generated manifest records version; pinned/system Rust choice does not alter it
split_replace: literal, left-to-right, non-overlapping; empty split -> grapheme list without synthetic empties; empty replace -> insert at every grapheme boundary including ends
multi_replace: list of string searches plus paired list of strings or one broadcast string; original-input, left-to-right, non-overlapping, earliest-list priority, never reprocess inserted text; empty list is no-op; unequal paired lengths throw replace-error
multi_replace_empty: empty patterns compete in ordinary list priority only at unconsumed original grapheme boundaries; an empty winner inserts and advances one original scalar unchanged; nonempty matches skip interior boundaries
family_rule: a family is modes of ONE operation, not a bucket of related operations; group by subject uses a namespace instead
case_search: no case-insensitive child; apply explicit case-fold to both operands
regex: /core/regex compiles reusable Unicode text patterns with lookaround and backreferences; matches/match/captures throw regex-match-error on execution failure; compile throws regex-error; contains and find stay literal; no string member dispatches on whether its argument is a pattern object
regex_unicode: matching is scalar-based, does not normalize, and uses the regex engine's simple case folding and Unicode data (regex-syntax tables are Unicode 16.0.0 in the workspace lock), outside unicode_profile; an ICU4X upgrade affects grapheme views of ranges, not regex matching
string_views: length defaults to graphemes; bytes/scalars/graphemes explicit; text-range is a writable type name for an immutable source-backed range with checked byte/scalar/grapheme views
bytes: immutable octets, distinct from string; b'...' literals; only \\, \', \n, \r, \t, \0, \xHH escapes; iteration -> uint8
bytes_append_utf8_ranges: fold delimiter-separated byte ranges into a supplied string; require a synchronous infallible uint8 predicate; skip rejected or invalid UTF-8 ranges independently; write the separator only after nonempty output; snapshot shared byte storage before invoking the predicate
encoding: explicit utf8/utf16-le/utf16-be/utf32-le/utf32-be; encode total; decode validates all input and throws decode-error, never replacement text
```

## OBJECT_MODEL

- Objects expose unnamed structural protocols rather than compiler-special-cased runtime species.
- `name` resolves through one lookup view; `value.name` selects an instance member; `class::name`
  selects a static/class member; calls are explicit with `;`. The `class` designator is a simple
  visible name (including an imported local name), or late-bound `self` inside a class method.
- Ordinary class-value construction uses `instance class; arguments`; `instance` means semantic instantiation, not allocation. Specialized `throw throwable-class; arguments` invokes the same constructor and throws its result; `throw throwable-class` and `throw throwable-class;` supply zero arguments. Classes are not generally callable outside that throw form.
- `this` is the current instance and exists only in instance methods. `self` is the effective,
  late-bound class receiver, exists in instance and static methods, and may be used by
  `instance self;`.
  Direct `throw self; arguments` uses that same late-bound class receiver and constructor path; `throw self` and `throw self;` supply no arguments.
- Function/class/namespace/type objects are reflectable semantic objects.
- `construct` is the conventional constructor method invoked by `instance`.
- Protocol: unnamed structural operation shape; not a declaration, nominal type, or dispatch object.
- Interface: named nominal contract/type and dispatch boundary adopted with `implements`.
- Trait: source field/method implementation composed with `uses`; not a type, subtyping relation, or
  Rust-style foreign contract. Composition is transitive and acyclic (`T0054`). Distinct trait
  declarations of the same member require an explicit replacement in a composing trait or the
  using class (`T0063`); multiple paths to one declaration do not conflict.
- Compiler descriptor operations are internal lookup/reflection machinery, not another public
  source construct.
- Class: single inheritance initially; assignment to a Terrane base preserves the dynamic value (no slicing).
- A source subclass can read a projected Rust base's associated constants, including text as
  `string`. Rust methods remain callable on the projected type, not inherited source bodies.
  A subclass instance cannot substitute for a value of the projected Rust class.
- A derived class may replace an inherited field's initializer, not its resolved type
  (`T0063`). Compare the final field after trait composition in the same instance or
  static namespace. A trait alone does not impose a base-class field contract.
- Overloading by implicit same-name signature dispatch is not initial behavior.
- Mutation visible by default; immutable behavior explicit via `constant`/contracts.
- Mutable static fields share lazily initialized slots per effective class. Object-valued
  slots hold shared object handles; receiver capture selects the current object before
  arguments/future polling, and replacement never retargets an existing invocation.
  Reads copy requested values; mutable calls/nested writes use live storage. Scalar slots
  use direct checked cells without an object-handle allocation. Same-object reentry fails
  with a borrow conflict; other threads wait normally. Slot guards do not span calls,
  suspension or dropping old objects. Separate operations are not transactions; explicit
  concurrency objects retain their own contracts.
- A typed class or trait field may omit its initializer when its declared type has a canonical
  default: `bool` -> `false`; numeric -> typed zero; `string` -> `''`; `bytes` -> empty bytes;
  `T|none` -> `none`; `list`/`map`/`set`/`unordered-map`/`unordered-set` -> empty collection.
  A nondefaultable field without an explicit initializer is required construction storage:
  every successful constructor exit must have initialized it exactly once, before reads
  or incomplete-receiver escape. Moving out cannot leave it empty at completion.
  Partial failure drops initialized fields without running the incomplete user destructor.
  A trait may supply an initializer or the using class may override its field; inherited
  initializers retain their declaring source/object context. No hidden optional value or
  fabricated type-parameter value is observable.
- Field metadata has one trailing clause:
  `field T = value metadata (external-name = 'wireName', secret = true)`.
  It is valid only on instance fields. `external-name` is a string, `secret` is a boolean, names
  cannot repeat, and effective external names are unique per class. Canonical or explicit defaults,
  including trait/base contributions, plus `T|none` optionality derive the resolved field
  descriptor's `defaulted` and `optional` flags rather than duplicating either policy.
- Class descriptor reflection exposes parallel declaration-ordered `field-names`,
  `field-external-names`, `field-defaulted`, `field-optional`, and `field-secret` lists plus
  `field-count`. Document mapping and redaction consume this same metadata; no facility-specific
  annotation or generated-Rust field name participates.

## NAMESPACE-INITIALIZATION

- Namespace initialization follows direct and function-mediated dependencies; cycles report `S2024` and self-reference reports `S2023`.
- Namespace constants require an initializer. An ordinary namespace variable may receive its first value from a later assignment in the same file. Missing constant initializers and reads without a value report `T0007`. A closure reads a namespace constant directly; nearer parameters and locals shadow it.
- Namespace storage supports scalars only. Callable values report `T0012`; object/composite data reports `T0226`. Use locals or parameters. Named function declarations and descriptor aliases do not need value storage. See `lang.declarations.namespace-initialization`.

## ASYNC

- `async function` has a distinct async callable type; `await` is valid only in async context, and sync/async callable types require an explicit adapter.
- Async invocation returns a linear `task of T`; `await` consumes it exactly once. Scope `spawn` accepts an async callable or an unpolled task transferred automatically by its non-copyable contract and returns a linear `scoped-task of T`; `join` consumes that scoped task by value and creates `task of task-outcome of T`, so `await scope.join; child` consumes the child at the call boundary and the join task at `await`. Neither transfer requires source-level `move`; unconsumed tasks are compile-time errors, never implicit detach/cancel.
- `task of T` above denotes an inferred semantic type, not writable source syntax: `task` is not currently a parameter/return annotation constructor. Stored tasks infer their types; APIs receiving deferred work can use an async callable.
- Current limitation: an ordinary synchronous wrapper returning a task-constructing expression does not expose a task-typed result to callers. It is not a supported task factory; expose an async function returning the eventual value and await inside its body, or pass an async callable.
- Every async callable/task carries inferred `local` or `transferable` execution metadata from parameters, captures, live-across-suspension values, and invoked async boundaries. Projected Rust futures are local unless their admitted contract or an exact probe proves transfer. Callable compatibility preserves the distinction; a threaded spawn rejects local work.
- Direct calls, local bindings, and immediate await keep concrete Rust future types. Pin/box erasure appears only at heterogeneous storage or callable ABI boundaries, and only transferable erased futures receive the strategy's transfer bound. A task may move before first poll; after advancement it is pinned in executor-owned state.
- Task aliases, including explicit `move` and parenthesized transfers, preserve the single-use value and deferred errors. Reassignment and branch assignment use reaching construction effects at each await; heterogeneous storage shares one native result ABI without adding semantic errors to known-safe writes. Awaiting a reassigned task reads that write and does not produce an unused-assignment warning.
- `select` is an async-only statement with at least two static `case` clauses. Each case header is
  either `await expression` or one ordinary function-local binding initialized by exactly one
  top-level `await`; only the winning case assigns its variable. Function visibility, definite
  assignment, and ordinary finite union joins govern uses afterward. Case result types need not agree.
- A selection consumes every task named by its headers, constructs each operation exactly once in
  source order, and polls wakefully from a per-statement cursor local to the current callable
  activation. Every invocation (including an async closure, recursion, or concurrent activation)
  owns a distinct cursor initialized to the first case. Simultaneously ready cases therefore use
  deterministic rotating priority without cross-activation interference.
- The cursor advances to one past the winner for either a ready value or terminal error, before
  cleanup starts. It does not advance on an all-pending poll, construction failure, or
  cancellation/deadline observation before a winner is fixed.
- After a winner is fixed, every loser receives cancellation before any loser is drained. Draining
  and release occur in reverse source order, projected async cleanup is included, and the selected
  body cannot begin early. Cleanup errors do not stop later cleanup; the later cleanup failure
  replaces the earlier result or error. A retained winning value is released if cleanup replaces it.
- External task cancellation or a deadline observed before winner selection takes the same cleanup
  path without advancing the cursor. After a winner is fixed, loser cleanup is shielded from later
  cancellation until the complete drain transaction finishes.
- Selection storage is fixed-size and stack-local: one pinned future and typed result slot per case
  plus the cursor, with no helper task, universal payload box, busy polling, or private event loop.
  Source-only cases retain the dependency-free cooperative runtime; requirements already needing
  native cancellation or projected async support select that runtime through the ordinary
  execution-requirement pipeline.
- Case guards, default cases, dynamic case lists, and expression-position `select` are unsupported.
  A linear task may appear in only one case. Exclusive move state is merged after all possible
  winning branches, and incompatible mutable/shared receiver borrows across simultaneously live
  cases are rejected before lowering. Case-operation borrows end with the `select` statement after
  loser cleanup, so a receiver may be read or mutated by the following statement.
- Source executor profiles map to compiler-owned execution strategies. Semantic lowering records generic requirements—runtime context, wake support, local/transferable work, blocking delegation—and chooses a runtime later; language contracts never name a runtime crate.
- The native backend enters exactly one selected wake-driven runtime around async `main`; projected futures are constructed on first poll inside it. Pending dependency futures and timers sleep until their waker fires. No failed runtime requirement silently falls back to blocking; cancellable legacy scope polling parks on its waker while scope scheduling remains a separate contract.
- Projected async metadata records runtime-context, wake-support, and transfer knowledge independently as `required`, `not required`, or `unknown`; Rust `async fn` currently requires wake support while context and transfer remain unknown absent exact evidence. Completion and hover show these Terrane requirements, not Rust future internals.
- A non-async Rust callable whose concrete result implements canonical `core::future::into_future::IntoFuture` returns a Terrane task. Concrete owner arguments substitute into the associated output; `Result<T,E>` retains ordinary projected success/failure mapping. Constructing the task is inert. Its first poll evaluates the Rust call once, invokes `IntoFuture::into_future` once, and polls through the ordinary async panic/cancellation/executor boundary. Same-named traits and unresolved, borrowed, lifetime-escaping, or otherwise unrepresentable outputs decline.
- `task-outcome of T`: `completed bool`, `cancelled bool`, `value T|none` present exactly on completion, `error throwable|none` present exactly on failure.
- Cancellation is cooperative at defined points, but observation while suspended promptly drops the in-flight operation. A wakeable compiler-owned signal—not timer polling—drives native observation. Lowered async `try` regions install nested finalization guards: the innermost active guard drops its operation, runs compiler-separated `finally` state exactly once, and then exposes the request to its parent. Async cleanup remains protected until the outermost guard releases cancellation to the task boundary. Guard state is non-catchable and uses no Rust panic/unwind control flow. Owned foreign operation state runs Rust `Drop`; cleanup-owned state survives until cleanup. Reject overlapping exclusive ownership, insufficient-lifetime borrows, or other captures that cannot split operation and cleanup state.
- Failure requests sibling cancellation; the scope still joins cleanup and retains outcomes. Completed work is never erased, so completed+cancelled may both be true. A cleanup error replaces pending cancellation under ordinary `finally` rules while cancellation remains observable.
- `task-group; T` owns a flat collection of typed child tasks. `group.spawn; (work; args)` transfers a matching unpolled task into the group without exposing a linear child handle; a matching zero-argument async callable is also accepted. `await group.drain;` consumes the group and returns spawn-ordered `task-outcome of T` values; an empty group returns an empty list. `group.cancel;` requests cancellation without joining or consuming: an awaited drain is still required. Failure cancels siblings, and parent cancellation waits for every child's finalizers. Every exit path, including propagated exceptions from throwing calls/awaits, must drain; protect potentially throwing work with a draining `finally`. Aliases, escapes, missing/unawaited drains (T0076), and incompatible/untransferable child types (T0074) are rejected.
- `/core/io` supplies shared operation options with optional deadlines and cancellation tokens. TCP, TLS, and asynchronous byte-stream operations accept omitted or `none` options without creating a cancellation token. `/core/streams` supplies owning `async-byte-reader` and `async-byte-writer` protocols with `read-async`, `read-exact-async`, `read-into-async`, `write-async`, `write-all-async`, and consuming close. Exact reads preserve partial progress and fail on premature EOF; zero-length reads are not EOF. Read-into transfers and returns an `owned-read-buffer`, appending within its capacity; clear resets contents without discarding storage.
- The neutral IO names are `/core/io::io-operation-options`, `cancellation-token`, `cancel-operation`, and `io-operation-result`; byte streams and TCP/TLS share these contracts without network-prefixed aliases.
- TCP creation accepts optional `tcp-options`. TCP transport registration lasts for the resource lifetime; synchronously bound listeners register lazily on first asynchronous use.
- Listener binding accepts optional `tcp-listener-options`: `backlog = -1` selects automatic capacity. Each Linux bind reads `/proc/sys/net/core/somaxconn`; unavailable or invalid settings and other targets fall back to 128. Discovered values above 2147483647 clamp to that maximum. Explicit 0..2147483647 overrides bypass discovery, subject to OS limits; values below -1 or above the maximum fail. Use the constructor or `.backlog` field; reset to -1 for automatic. Address reuse and accepted-socket no-delay default to false, accepted TTL to -1 (unchanged).
- Backlog absorbs admission bursts, not sustained overload or active-connection concurrency; larger host-selected queues may retain more pending connections and add waiting time.
- TCP defaults intentionally use Nagle's algorithm (`no-delay = false`) and leave TTL unchanged (`ttl = -1`) instead of the former forced no-delay and TTL 64. Applications needing the former policy must supply explicit creation settings.
- `listen-tcp; address, options` asynchronously resolves a textual host/port and returns a bound core `tcp-listener`, throwing `network-error`; `local-address` reports the actual binding. `bind-tcp` retains its parsed-address/result contract.
- TCP listeners and streams expose consuming `into-native` methods throwing `network-error`. `/core/networking/native` names the non-cloneable `native-tcp-listener` and `native-tcp-stream` transports and the standard-library `native-socket-address`. Handoff transfers the existing socket/registration, preserves listener and accepted-socket policy, and leaves shutdown/cleanup with the native recipient. It requires an active runtime and no retained in-flight IO; the receiver is unavailable even on failure. Tokio remains compiler-owned: projected consumers need no authored Tokio dependency solely for these types. Multiple resolved Tokio owners are currently rejected for this boundary.
- `listen-tcp` binds only the first resolved address that succeeds, not every IPv4/IPv6 address of a hostname. It has no operation-specific deadline/token; enclosing-task cancellation stops waiting, but an already-started resolver job may continue. `network-error` has a message only, with no stable cause discriminator. Native listener-option inheritance is verified on Linux, not guaranteed on unverified targets; TTL is IPv4 `IP_TTL`, not an IPv6 hop-limit setting.
- Standard-stream asynchronous adapters delegate blocking process IO. Options are checked before delegation: an already-canceled token or expired deadline fails without starting IO. Uncancelled tokens and future deadlines are accepted, but they cannot interrupt an in-progress blocking operation; this is a preflight-only deadline contract for these adapters. Parent cancellation still joins the blocking operation before returning, rather than abandoning a worker that owns stream or buffer state.
- Deadlines use the same cancellation transition and are not hard kills. Cleanup may suspend beyond a deadline; join remains pending, and no liveness is promised for a foreign cleanup future that never wakes.
- `/core/time` requires `clocks`. `duration` is an exact non-negative value with canonical
  `seconds`, `nanoseconds`, and arbitrary-precision `total-nanoseconds`; factories reject known
  negative constants statically and dynamic negatives with `invalid-duration`. Addition,
  multiplication by a non-negative integer, and `subtract.checked` preserve exactness.
- `clock::wall` returns a UTC Unix `instant`; `clock::monotonic` returns a comparable point in the
  current runtime activation's monotonic domain. Monotonic points and deadlines cannot cross a
  persistence, foreign, or runtime boundary. Wall-clock adjustment never changes elapsed-time,
  deadline, sleep, or ticker behavior.
- `clock::sleep` captures its absolute monotonic target when the task is constructed, before first
  poll. `clock::sleep-until` uses an existing monotonic target. Both suspend through wake-driven
  host timers, re-check the exact target after every wake, chunk only at the host boundary when a
  timer range is bounded, and drop timer registration promptly on cancellation or `select` loss.
- `clock::deadline` creates a typed absolute deadline from a duration and `deadline::at` wraps a
  same-runtime monotonic point. `deadline.remaining` returns `duration|none`; `deadline.expired`
  is true once the target is eligible. `task-scope` and child scopes accept only typed deadlines;
  children clamp to the earlier parent/requested target. Networking and TLS operation options
  likewise carry typed deadlines; integer millisecond timeout aliases do not exist.
- `clock::interval` rejects a zero period and returns a linear ticker anchored once at construction.
  Each `ticker.next` schedules `anchor + period * index`, so handler latency does not accumulate
  drift. A `tick` reports scheduled/observed monotonic points and an exact coalesced count; a
  cancelled `next` does not advance the index and no ticker helper task is detached.
- `/core/process-signals` requires `process-signals`. It exposes typed `process-signal` values for
  interrupt, terminate, hangup, and quit; `process-signals; selected-set` creates a linear
  subscription whose async `next` participates normally in `await` and `select`. Each event carries
  signal, exact count, deterministic broker sequence, host-observation monotonic point, and explicit
  overflow status. One process-wide broker fans every observation out to all interested live
  subscriptions and coalesces repeated pending observations without silent loss.
- Process-signal ownership is explicit: `close`/`destruct` unregisters the subscription; closing the
  last subscription stops and joins the broker worker, removes wake registrations, and restores the
  exact prior host dispositions. Supported Unix hosts with lock-free 64-bit atomics use the audited
  signal ABI boundary; selecting this package on an unsupported host family is a build error rather
  than a runtime fallback.
- Compiler-owned async stream, TCP, UDP, and DNS operations use the selected runtime. Blocking standard-handle/socket ABIs are explicitly delegated to its blocking pool, never run on executor workers or through a second runtime.
- No borrow crosses suspension unless its owner lifetime and executor transfer requirements are proven.
- Runtime remains profile-selected; concurrency objects synchronize existing executor/runtime host threads and expose no thread lifecycle.
- `/core/concurrency` requires `threads`. `channel; Item, compile-time-capacity, policy` creates compiler-owned typed linear sender/receiver endpoints without boxed value erasure; capacity 0 is supported only with channel-block and is a rendezvous whose send completes after receive accepts the exact value; accepted rendezvous delivery is completed work and wins if cancellation is simultaneously ready when the sender resumes, while the cancellation request remains independently observable; other policies require positive capacity; policies: channel-block suspends, channel-fail-send => unaccepted/open/undropped + rejected-value, channel-drop-newest => submitted dropped-value, channel-drop-oldest => accepted + evicted dropped-value outcome; send local task => accepted/closed/dropped plus rejected/dropped item outcome; receive local task => available/closed/optional value; sender close drains buffered values before closed; consuming receiver close returns all already accepted buffered values and wakes blocked sends closed; cancellation/deadline unregister pending waiter; duplicate/use-after-close rejected
- [shared-state-owner-task] v1 deliberately has no generic shared mutable cell: one task owns and mutates application state, peers exchange typed commands/results through bounded channels; compiler-owned diagnostic names `mutex`, `read-write-lock`, `shared-cell` reject construction with this guidance; avoids guard lifetimes, suspendable critical sections, and a second shared-ownership model
- `int-mutex` and `int-read-write-lock`: low-level integer-specialized synchronized load/store/update cells with shared opaque identity; no guard-scoped arbitrary critical section and no promised generic element form
- `atomic-int64`: typed `memory-order`; load allows relaxed/acquire/seq-cst, store relaxed/release/seq-cst, increase all five; host validates mutable authored order objects defensively.
- `thread-local-int`: one value per existing host thread and shared object identity; dropping last owner makes entries stale and later accesses sweep them.
- Unavailable target capability rejects async or concurrency facilities statically.

## DOCUMENTS

```yaml
typed_opt_in: document-encodable derives class encoding; document-decodable derives class decoding; scalar/optional/collection fallback values also supported; no implicit class serialization
entrypoints: /core/documents/json::encode-typed-json | decode-typed-json; /core/documents/yaml::encode-typed-yaml | decode-typed-yaml
fields: public instance fields using canonical external names; supported scalars, optionals, lists, homogeneous tuples, string-key maps/unorderedmaps, nested opted-in classes
unsupported: derived encoding rejects secret/private fields; inheritance, resources, callables unsupported; derived decoding rejects custom constructors recursively; explicit serializable/deserializable codecs for custom representations
numeric: exact mathematical dynamic values, not spelling/signed zero; exact/range-checked integers; ties-to-even float conversion with underflow to zero; non-finite encode rejected; 4096 mantissa/expanded-integer digits and absolute input/normalized exponent <= 100000
absence: initialized defaults retained when missing; explicit null clears optional; missing field without default diagnoses
unknowns: rejected by default; explicit allow-unknown bool opts into ignoring
json_bounds: stringify-json honors max-depth and max-bytes; canonical-json is separate
yaml_bounds: parse depth/bytes/alias-nodes; stringify-yaml(value,options) and encode-yaml(value,options) honor explicit depth/byte budgets and emit JSON-compatible YAML
yaml_syntax: /core/documents/yaml:scan-yaml(ref bytes, max-depth, max-bytes, max-events, max-lines) -> yaml-event-stream; Unicode scalar spans, decoded text and style, duplicate keys and unexpanded aliases; check failed before consuming events
native: from_document<T> borrowed direct Serde deserializer; to_document<T:Serialize> direct exact Serde tree serializer; JsonDocument(&Document) explicit JSON raw lexical adapter; Document has no generic Serialize
native_value: explicit serde_json::Value conversions fail on exactness/range loss; json_value_to_document/serialize_json_value handle feature-private exact numbers; generic Serialize cannot distinguish private-number maps from ordinary maps
parser: bounded lexical event stream; no arbitrary_precision/unbounded_depth feature contribution; coexistence with external arbitrary_precision supported, but not a universal feature-private native-value adapter
boundary: typed encoding streams borrowed fields to bounded JsonWriter; explicit custom codecs use Document; no public CDP API
```

## LOGGING

```yaml
package: /core/logging; profile capability logging; /core/logging/async also requires threads
levels: trace | debug | info | warning | error | critical
logger: explicit sink + minimum severity + hierarchical target prefix + target + immutable fields/spans + field/byte bounds
constructors: default-logger(sink) | named-logger(sink,target) | make-logger(sink,options); no ambient application logger
event: controlled timestamp + per-sink sequence + severity + target + message + ordered fields + emission source + spans + origin
field: key + log-value protocol renderer + field-call source + secret bit; field/secret-field call sites compiler-injected
filter: severity/target policy runs in Terrane before renderer and sink; debug/info/warning/error operations preserve caller source
value: log-value.render -> bounded document-value; scalar/document/error-chain/user wrappers; no universal debug formatter
redaction: without explicit sink reveal permission, secret renderer is not called and sink receives only structured '<redacted>'
sinks: explicit memory | console | failing; bounded capacity + named overflow + observable discarded-count; deterministic memory clock/drain; nonrecursive fallback
async: send-event + consume-events reuse typed channel endpoints and their overflow/backpressure; no logging-specific queue
dependency_bridge: explicit install into sink; preserve foreign event/log-kv/span fields (unsupported values become `<field>.debug`) plus target/module/file/line; normalize absolute Cargo files to stable crate-relative paths; no Terrane source claim; bridge layer separately composable, absent optional remote layer does no work
rust_boundary: sink ID/synchronization/storage/clock/console I/O + foreign callback bridge only; policy/enrichment/filter/redaction/event API in Terrane
```

## STREAMS

```yaml
package: /core/streams; ordinary bundled Terrane source included recursively only when imported
resource_objects: byte-reader | byte-writer | text-reader | text-writer; inferred from stored process handle; no copy, use after transfer/consume, or double release
process_factories: stdin -> byte-reader; stdout/stderr -> byte-writer
text_adapter: 'byte-endpoint.text; encoding' transfers endpoint; adapter carries explicit encoding
read_result: data bytes, completed byte count, end bool, failed bool, message string
text_read_result: text string plus the same byte-count/status fields; malformed input throws decode-error
write_result: incomplete result retains encoded data bytes for resume; completed result releases data; completed byte count, failed bool, message string
partial_policy: read/write/resume may complete partially; resume performs one host write and may be repeated; read-exact fails on short EOF, bounded read-all accepts EOF, write-all loops until complete/failure/no progress
bounded_read_all: explicit limit REQUIRED
newline: no implicit translation; text-writer.line explicitly appends "\n" and its completed count includes the encoded newline; single-quoted '\n' means literal backslash+n
close: explicit, consuming, idempotent host release with observable failure; destruction explicitly discards release failure
writer_durability: byte/text writer flush, sync-data, and sync-all are distinct; unsupported/failure never silently weakens
async: read-async/write-async preserve synchronous result contracts; cancellation is task-outcome state and never fabricates stream progress
rust_boundary: process-I/O syscall/ABI handle registry and one partial operation only
terrane_layers: public protocols/results, loops, adapters, policy, factories, async wrappers
generated_ownership: transfers/use-after-consume/double-release checked statically; current handle refcount only coordinates one host release after adapter transfer
```

## CRYPTOGRAPHIC_ALGORITHM_IDENTITY

```yaml
hash_descriptor: selects SHA-256 or SHA-512 for both unkeyed digest and corresponding HMAC
hmac_mapping: SHA-256 -> HMAC-SHA-256; SHA-512 -> HMAC-SHA-512
independence: HMAC consumes descriptor/key/message, never a prior digest; no cross-algorithm pairing is inferred
value_types: digest and MAC are distinct and retain algorithm identity; constant-time equality requires matching value kind and algorithm
unsupported: structured operation failure; never fallback substitution
```

## PATHS_FILESYSTEM_PROCESS

```yaml
packages: /core/filesystem/paths | /core/filesystem | /core/process; ordinary import-driven Terrane source
path: platform-neutral lexical value with canonical '/' separator; no host lookup or existence implication
path_normalise: discard empty/'.'; resolve '..' lexically; rooted paths never cross root; unrooted unresolved leading parents remain
path_join: absolute child replaces base; otherwise concatenate then normalise
canonicalisation: `filesystem-canonical` is the capability-mediated native host resolution operation; follows filesystem and may fail; `filesystem-realpath` is its deliberate POSIX spelling alias with the same implementation; lexical path operations remain Terrane
filesystem_authority: unforgeable value acquired only through `filesystem-capability`; ordinary filesystem operations require it, and temporary path creation grants its owner authority to delete that entry
metadata: metadata follows final link; symlink-metadata inspects it; portable kind/size/read-only plus platform permission detail
bounded_read: explicit limit; excess fails, never truncates
atomic_replace: sibling temporary then rename over destination without following destination link
directory_management: create one directory or all missing parents; list bounded, unsorted immediate UTF-8 names; remove empty directory or explicitly remove a tree without following encountered symlinks; ordinary paths, not confined operations
temporary_paths: filesystem-create-temporary-file/directory create private unique entries under an existing parent or the host temp directory; move-only owner deletes on drop, reports explicit delete failures, or transfers cleanup with keep
links: capability-gated symbolic and hard link creation; relative symlink targets are stored verbatim, relative to the link's parent
error_kinds: filesystem results and handles expose portable `error-kind` strings alongside `failed` and `message`; `none` on success, `other` for unclassified failures
directory_relative: resource-owning directory handle; final anchor component and all beneath operations are no-follow; intermediate components of the caller-supplied anchor path use ordinary host resolution; beneath rejects escape; cross-filesystem requires explicit permission
handles: linear resource transfer and idempotent host release shared with streams; partial file write exposes completed offset for resume
file_open_modes: `exclusive` creates only if absent; `append` writes at end via the host open mode; both require write access; available on path opens and confined opens
platform_string: exactly one host component; is-text selects lossless Unicode text or lossless raw bytes; NEVER replacement decoding
snapshots: arguments and environment are explicit; environment returns paired native-string names/values
process_identity: current-process-id and current-process-group-id return integer snapshots; current-executable returns a lossless native-string path or throws process-identity-error
host_name: /core/process process-host-name returns process-host-name-result with failed/available/message plus a lossless native-string value; requires process capability; Rust std has no portable host-name query, so audited hostname crate owns host ABI retrieval and non-Unicode conversion; boundary returns owned data and exposes no host handle
cli_schema: exact flag:/value: long-option spellings; parser returns flags/options/positionals plus diagnostic argument indices/messages; NEVER exits
cli_v1_limits: no --option=value, -- separator, or short clustering; undeclared short spellings remain positional
exit_status: exact int 0..=255 valid; invalid construction yields valid=false and sentinel 255 without terminating; exit alone terminates
child_process: /core/process/child requires process; executable and separate argv values, no shell; optional cwd and environment policy; children inherit the caller's group unless process-options.new-process-group is true
child_io: spawn returns an owning process with independent async stdin/stdout/stderr; poll, wait with timeout, terminate, or await child.send-signal to signal only the owned direct child; wait observes completion; dropping the owner requests termination
child_capture: synchronous run-process and async run-process-async drain both byte streams concurrently with independent bounds and a deadline; nonzero exits are observations, not launch errors
build_consumer_helpers: /core/build/consumer requires process; /core/build/consumer/cache requires filesystem and process
rust_boundary: filesystem/descriptor syscalls, lossless OS argument/environment access, process exit
terrane_layers: paths, filesystem objects/policy/results, native-string model, CLI parser, exit validation
```

## TARGET

- Build selects target profile/capabilities.
- Missing required capability => source diagnostic naming construct and requirement; never silently change semantics.
- Dynamic/static lowering choices may differ only with identical source behavior.
- `no_std` uses minimal support + target capabilities.
- Minimal support includes adaptive exact `int` and its normative failures when that feature lands; constrained targets prove supported bounds or reject by capability rather than changing semantics.
- Hosted convenience must not preclude allocator-free/embedded/kernel realization where capabilities permit.
- Low-level representation/ABI/pointer/volatile/atomic operations require explicit contracts and concrete unsafe adapters or `unsafe rust`.

## PACKAGE

```yaml
origins: terrane packages | Rust crates | system/C libraries
use: declares dependency
from_import: binds exported objects into the containing scope via namespace/importer
lockfile: reproducible exact graph
cargo: compiler owns generated Cargo manifest/source tree
build_scripts: declarative metadata preferred; arbitrary scripts capability-gated and reported
```
```toml
package = "example.tools" # required non-empty identity
prelude = true            # optional; defaults true
artifact = "executable"   # executable | dynamic-library | library

[namespaces]               # required non-empty mapping table
"example/tools" = "src"
"example/generated" = "generated"

[terrane-dependencies.example.library]
path = "../example-library" # package declares "example/library"

# Other, distinct illustrative dependencies:
[terrane-dependencies.example.git-library]
git = "https://example.invalid/git-library.git"
tag = "v1.2.3"
hash = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

[terrane-dependencies.example.release-library]
archive = "https://github.com/example/release-library/releases/download/v1.2.3/library-source.tar.gz"
hash = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
```
- Optional `[profile]`: `name` defaults to `default`; `capabilities` is an effect allowlist drawn from `build | entropy | filesystem | networking | process | threads | tls`; `panic` is `unwind` (default) or `abort`. Rust dependency effects and gated bundled core imports must be allowed. Missing capability is source diagnostic S2032 naming profile, capability, imported namespace, and importer. Gates: `/core/streams` + `/core/process` -> `process`; `/core/filesystem` -> `filesystem`; `/core/random` + `/core/random/uuid` -> `entropy`; `/core/networking` -> `networking`; `/core/networking/tls` -> `networking` + `tls`; `/core/concurrency` -> `threads`.
- Optional `[testing]`: `unit`, `integration`, and `end-to-end` override the conventional relative roots. `[testing.profile]` selects a named test profile with the same `capabilities` and `panic` fields as `[profile]`; omitted fields inherit the ordinary profile, so test compilation cannot acquire an undeclared capability implicitly.
- Alternatively, `[testing] suite = "tests/suite/package.toml"` selects a nested package for testing only. Ordinary package loads validate the setting's syntax without resolving its target. Test loading selects the suite from the outer manifest before loading sources or dependencies. The suite owns the test roots, profile, consumers, fixture base, and end-to-end artifact; it cannot select another suite.
- Authored manifest filename: `package.toml`; syntax is TOML; unknown fields rejected. Optional `artifact` is `executable` (default), `dynamic-library`, or `library`. A dynamic library emits a Cargo `cdylib`; a Terrane library is source-composed with its consuming application and may be checked or rendered as Rust directly but is never built, run, debugged, or profiled as a standalone artifact. Terrane declarations do not yet export host-visible symbols automatically; a maintained authored Rust module supplies a dynamic-library host entrypoint and may call lowered Terrane functions within the generated crate.
- A library has no `main`; its namespace roots must equal or descend from its package identity. An application still has exactly one `main`, independent of its libraries. Each library source unit retains its library manifest's `prelude` setting when composed; the application does not silently enable or disable its prelude. The consuming application owns reflection, executor, capability/panic profile, build toolchain, and testing policy for the final artifact; corresponding library manifest values do not replace those application settings. Library sources otherwise join the application's semantic and lowering pipeline, so ordinary imports and source-intelligence operations cross the package boundary without an ABI or generated wrapper.
- `[terrane-dependencies.<owner>.<package>]` identifies a dependency by canonical `owner/package` identity, not an alias. Dotted TOML keys such as `[terrane-dependencies.example.library]` identify `example/library`; `[terrane-dependencies."example/library"]` is equivalent, and normalized duplicates are rejected. Ownerless entries are reserved for core dependencies; none are enabled. The resolved manifest must declare the same identity. Choose exactly one locator: relative `path`, `git` with exact `tag`, or explicit HTTP(S) `archive`; there is no central registry or identity-only lookup. Git branches and untagged revisions are rejected.
- Git and archive sources require `sha256:` plus 64 lowercase hexadecimal digits for the deterministic extracted source tree; `path` may include the same hash and may omit it during development. The digest is not a Git object ID or compressed-archive hash. Archive accepts ZIP and gzip-compressed tar, including release assets and GitHub `archive/refs/tags/<tag>.zip` and `archive/refs/tags/<tag>.tar.gz` source URLs. The archive may contain `package.toml` at its root or exactly one wrapper directory containing it; there is no arbitrary recursive search. Extraction accepts only regular files/directories and rejects links, devices, traversal and conflicting paths. Limits: 128 MiB download, 512 MiB expanded data, 10,000 entries.
- `terrane package hash <directory>`, `terrane package hash --git <url> --tag <tag>`, and `terrane package hash --archive <url>` print the tree hash. `terrane package install` accepts each source form, requires `package.toml` in the current directory, validates a library, and writes the dotted table from the source's canonical identity without replacing existing identities. Local installs remain unpinned; Git records `git`, exact `tag`, and tree hash; archive records `archive` URL and tree hash. Projected Rust dependency alias behavior is unchanged.
- `terrane toolchain install` provisions pinned Rust tools; `terrane toolchain check` verifies them offline. `terrane fetch <package>` downloads locked Rust projection dependencies for the package and its build-time consumers without compiling, running consumers, or updating locks. It does not provision dependencies introduced only by generated Rust.
- Empty dependency owner tables are rejected. Installation refuses malformed existing owner entries without changing the manifest. Archive extraction consumes global PAX metadata from `git archive` without creating files, counts it toward the entry limit, and omits unhashed `.git`/`.trn` directories. The 512 MiB tar limit covers the complete decompressed stream, including metadata, headers and padding; skipped ZIP contents also count toward expanded data limits. Cache validation/replacement/publication is serialized per digest by a filesystem lock outside the entry, and staging directories are unique per call.
- Dependent packages must declare `artifact = "library"`. Their own Terrane dependencies, `[rust-dependencies]`, and `[rust-modules]` compose transitively into the application. One package graph cannot contain distinct source roots with the same library identity. Conflicting Rust dependency aliases or authored Rust module names are rejected, and every dependency effect must remain allowed by the consuming application's capability profile.
- `namespaces`: canonical namespace-root keys mapped to distinct, relative directory roots; no absolute/parent paths. Source discovery recursively includes `.trn` files only, resolves overlapping mappings by longest namespace prefix, and assigns stable file IDs in sorted package-relative path order.
- Every discovered declaration must equal the namespace derived from its mapping and relative parent directory. Duplicate mapped directories and mapped roots containing no `.trn` files are manifest-load errors.
- A direct source CLI input (an existing non-manifest file or a path ending in `.trn`) is implicit package `single-file`, one unit, default prelude, and exempt from directory correspondence. If byte zero begins `#!`, the shebang is comment trivia and the script may omit an authored namespace; the compiler supplies an implementation-owned identity outside the authored namespace grammar, making source collision impossible. Manifest-discovered application sources never receive this exemption. `terrane <file-or-manifest>` is implicit `terrane run <file-or-manifest>`, forwards remaining arguments (with an optional leading `--`), and uses the same compilation/cache/execution pipeline.
- Linux run and shebang invocations replace the CLI with the generated executable.
- Compiler-bundled support source is copied into stable generated builds, fingerprinted with their native-artifact inputs, and referenced only by generated-project-relative Cargo paths; no registry, network, or installation absolute path enters reproducible output. Apply the same vendoring mechanism to admitted authored third-party dependencies.

- Package import does not imply runtime mutation.
- Dependency graph/order deterministic.
- Separate compilation honors published representation/ABI; downstream cannot silently respecialize upstream public layout.

## TESTING

```yaml
command: terrane test [--list] [--filter TEXT|--exact IDENTITY|--glob PATTERN|--regex PATTERN] [--tier unit|integration|end-to-end] [--jobs N] [--timeout Nms|Ns] [--argument VALUE] [--fail-fast] [--show-output] [--report FILE] [PACKAGE]
default_package: current directory when PACKAGE is omitted; testing.suite may select a nested manifest
implementation: public framework/case execution/reporting in bundled Terrane /core/testing; process fixtures in capability-gated /core/testing/process; compiler owns discovery, typed registry generation, shared lowering, and narrow host isolation/capture
discovery: conventional tests/unit | tests/integration | tests/end-to-end roots; bounded manifest overrides; top-level zero-parameter test-* functions returning none; sync/async/throwing
order: explicit unit -> integration -> end-to-end tier order, then logical path, source order, and function name; substring/exact/glob/regex filters are mutually exclusive; semantic analysis covers production sources and every populated test root, while only tiers containing selected cases are lowered and backend-validated
unit: production source set plus unit source set; ordinary namespace-private access only in the declaring namespace
integration: independently compiled external consumer view; public package surface only
end_to_end: independently compiled tests drive the actual production artifact exposed as string|none; /core/testing/process process-fixture carries lossless encoded args/environment, byte-exact input/output, exit/crash/deadline state, bounded incremental stdout/stderr capture, and independent truncation flags; it requires process capability
test_profile: [testing.profile] explicitly selects name/capabilities/panic; omitted fields inherit the ordinary package profile; no capability appears unless it is declared by one of those profiles
entrypoint: one compiler-owned generated runner main per selected populated tier; --list and an empty selection perform semantic discovery without runner lowering or native compilation; ordinary programs/scripts still require authored parameterless main
isolation: one fresh working directory and process per selected case by default; crash/exit/timeout cannot suppress later cases; normal completion removes the invocation's run directory, but an interrupted invocation can leave local .trn/test/run state; parent-side process and pipe closure waits are bounded
assertions: assert | deny | fail | fail-values for caller-owned typed comparisons with test-value rendering | concrete scalar/bytes equal/not-equal | concrete scalar/bytes optional present/none | float near with tolerance | throwable callback assert-throws with expected descriptor identity | skip
assertion_invariants: operands evaluated once; structured causes retain source frames and bounded useful values; concrete types stay static; no universal boxed test value; rendering honors explicit display/test-value and secrecy contracts
context: stable identity/tier/seed/temporary-directory, typed deadline duration, repeatable controlled process arguments, checked explicit monotonic-time advancement, and test-clock sleeps that advance immediately to their target when awaited; reading this runner-supplied context is intentionally ungated, while operations such as process spawning remain capability-gated
fixture_root: test-package-root returns the absolute selected package directory as string|none, independently of the case working directory
compiler_context: testing.compiler = true supplies test-compiler (the invoking CLI path as string|none) and forwards only PATH, HOME, CARGO_HOME, RUSTUP_HOME, and RUSTUP_TOOLCHAIN from the host for toolchain discovery; spawning still requires process capability
reporting: deterministic human counts distinguish pass/fail/skip/timeout/crash/infrastructure outcomes; schema 1.2.0 JSON has effective run metadata, numeric timeout milliseconds, per-tier compilation status/diagnostics, structured causes, and bounded byte-array streams with independent truncation flags
timeout_units: bare CLI values are seconds; ms and s suffixes are accepted; --timeout overrides the positive testing.timeout-ms manifest default, otherwise 30 seconds
non_goals_initial: new test declaration grammar, decorators, parameterized-test syntax, automatic retry, snapshot rewriting, mock generation, matcher DSL
host_boundary: no Cargo test target, Rust #[test], or libtest semantics; Rust only for compiler CLI and irreducible process/filesystem/clock ABI
```

The compiler's own conformance, compile-fail, lowering-golden, diagnostic, and host implementation
tests remain distinct. `/core/testing` is the first-party framework for code authored in Terrane.

## DEBUGGING

```yaml
commands: terrane debug [--build-only] [--embed-sources] [--embed-generated-sources] FILE-OR-MANIFEST [-- ARGUMENTS] | terrane debug-adapter --stdio; debug --release is rejected; --build-only forbids program arguments and writes JSON {program, terraneProvenance} with absolute artifact paths without launching LLDB or the program
backend: one selected lldb-dap/LLDB implementation owns process control, unwind, registers, memory, and machine breakpoints; Terrane owns source translation
vscode: Terrane extension supplies F5 launch and .trn gutter breakpoints; program selects a source file or manifest, args is a string array, stopOnEntry defaults false; trusted launches rebuild on-disk sources and respect debug.saveBeforeStart; terrane.debugger.path uses PATH for bare names and resolves relative paths against workspace/source directory for both build and adapter; cancel/disposal stops active build groups on POSIX
source_view: in a trusted VS Code window, Show Lowered Rust opens the generated Rust beside the Terrane editor. Show Assembly / Hide Assembly toggles instructions for the current line without rebuilding. Each new view starts with assembly off; hidden assembly is not requested. Outside debugging the view builds without launching; during debugging it uses the session artifact and selected frame. Static addresses are not runtime instruction pointers.
source_view_context: outside a debug session, `terrane debug --view-build` finds the nearest owning manifest up to the workspace root (eight ancestors without a workspace), or builds a standalone script. For a library it inspects the library's own Rust and object code without linking or launching a consumer application; addresses in a relocatable object are section-relative.
source_view_reuse: switching saved sources reuses the static artifact when its validated query serves the selection. Moving the cursor or toggling assembly does not retry a failed build; save a Terrane file or run Show Lowered Rust again to retry.
working_directory: explicit launch cwd is honored in source/native fidelity; VS Code resolves relative cwd against workspace/source directory and supplies no suggested default; omitted or null DAP cwd uses the provenance source root for exact-build source launch, otherwise the native backend inherits its working directory
build: named terrane-debug-v1 profile shared by Cargo emission and provenance; full debug information, optimization 0, no stripping, compiler-default inlining at that optimization; optional --embed-sources and --embed-generated-sources independently record authored and generated build-time snapshots
provenance: schema 1.4 sidecar beside generated Rust and artifact; source identities retain logical URIs, with separately recorded dependency checkout roots and per-source owner/path; relocation may override dependency roots by canonical package identity without relaxing hash checks
identity: compiler/toolchain/exact rustc release/sysroot/target/toolchain-bound ABI recipe/profile, manifest/projection-cache/source/final-Rust hashes, executable identity, final-file associations, sequence points, functions, lexical scopes, bindings, object fields/privacy, and explicit source/build relocation roots
validation: translation requires matching sidecar, executable, generated files, source bytes, compiler/schema, selected target/toolchain-bound ABI recipe, and every named debug-profile property; mismatch reports native fidelity without disabling raw native debugging
breakpoints: every final-Rust location for an authored sequence point; relative paths resolve from the debugger invocation directory before the package root; non-executable lines adjust only forward within the same exact lexical scope; requested and resolved Terrane/generated locations are reported; unresolved requests remain pending
frames: stable session-local mapped-frame indices, explicit frame selection, Terrane namespace/function identities, logical source positions, and bounded source context; generated source rendering uses an explicitly embedded snapshot when its exact build-tree file is unavailable; generated/runtime/native frames remain available through explicit escape hatches
stepping: next targets a different authored sequence point in the same frame or its caller, including loop re-entry; step-out requires an exact depth decrease; a current-location user breakpoint is suspended while leaving that point, all other user breakpoints remain active, bounded temporary targets are installed and removed in batches, and oversized sets fall back to bounded native stepping without truncation
values: lexical binding selection uses the selected stop, scope ancestry, visibility range, and innermost shadow; raw values remain authoritative without a matching ABI recipe; exact adaptive integers use the recorded x86-64 Linux recipe; bounded strings/bytes, recursive focused-value expansion, lazy structured children, and explicit optimized-out/unavailable/truncated states; a distinct moved-value state is not claimed because current LLDB data does not prove source ownership transitions
privacy: secret object fields are redacted and stripped of child, memory, and evaluation references before ordinary frontend exposure; explicit raw native inspection is a separate opt-in path
limits: 100 variables plus an explicit continuation marker, 4096 display bytes, focused depth/cycle/count bounds, context radius up to 20, at most 512 temporary source targets per step, and at most 64 native fallback steps
protocol: standard framed DAP only on stdout; exactly one initialized event; correlated backend responses, including delayed launch/attach results, are retained and validated; variable handles are stop-local; cancel and terminate requests are not advertised; VS Code Stop uses disconnect, terminating launched debuggees and detaching attached processes by default; launched debuggee exit status becomes CLI exit status
rust_formatters: imported only from the exact recorded Rust sysroot before client init commands; formatter absence is non-fatal
fidelity: terrane/fidelity reports source/native mode, target, toolchain-bound ABI recipe, artifact profile, exact rustc release, inlining state, and a reason for degradation
supported_host: Linux x86-64 LLDB 22 integration scenarios exercise CLI/DAP launch, pre- and post-launch breakpoint ordering, source stepping, fatal native stops, relocated exact-build source maps, split generated support, shadowed locals, debugger-like debuggee output isolation, temporary-breakpoint cleanup, delayed launch failures, relative invocation paths, and more than 500 sequence points; attach reports the selected host policy outcome
experimental: CLI/DAP/provenance schema in 0.1; other hosts, attach regimes, optimized/stripped source fidelity, and unsupported layouts report limitations
excluded: direct isolated test-runner debugging pending a separate process-ownership/context/timeout/temp-directory/reporting contract; conditional breakpoints, logpoints, restart, Terrane expression evaluation, arbitrary debuggee formatting calls, DWARF rewriting, alternate native backends, time travel
```

## PROFILING

```yaml
commands: terrane profile record --cpu [--memory-timeline] [--embed-sources] [--retain-arguments] [--output FILE] FILE-OR-MANIFEST [-- ARGUMENTS] | terrane profile record --allocations [--memory-timeline] [--embed-sources] [--retain-arguments] [--output FILE] FILE-OR-MANIFEST [-- ARGUMENTS] | terrane profile record --memory-timeline [--embed-sources] [--retain-arguments] [--output FILE] FILE-OR-MANIFEST [-- ARGUMENTS] | terrane profile show FILE.trnprof [--focus PATH:LINE] [--generated] [--native] [--format text|json] [--limit N] [--compare BASELINE.trnprof] [--max-allocated-bytes N] [--max-retained-bytes N] [--source-root PATH] [--build-root PATH]
backend: Linux x86-64 perf CPU sampling; Heaptrack allocation/free interposition with normalized capture-local lifetimes; Linux procfs bounded process-memory sampling. CPU or allocations plus memory-timeline retains one primary unit and emits a separate auxiliary byte timeline.
build: named terrane-profile-cpu-v1 profile; optimization 3, line tables, no stripping, compiler-default optimized inlining, ThinLTO, one code-generation unit, package panic policy
artifact: bounded schema 1.2 typed .trnprof evidence; exact compiler/Rust/target/profile/input/executable/module identity; normalized CPU frames; allocation identities, sizes, collector timestamps, trace identities, matched frees, traffic/live/retained/peak accounting, and explicit process-memory interval/missed-sample/RSS fields
attribution: CPU samples use exclusive exact-authored|shared-or-ambiguous|runtime-associated|generated-only|native-only|unavailable buckets; allocation stacks preserve Heaptrack native/generated frames and separately weighted allocation-count, retained-byte, and peak-live-byte views
presentation: CPU source table/call tree/folded stacks; allocation traffic, churn, retained-at-exit and peak-live totals with folded allocation sites; process-memory timeline tables; bounded text and JSON. Allocation comparisons use aggregate evidence independent of inlining, and byte thresholds return status 1 after rendering the report.
relocation: copied-but-identical source and build roots remain attributable; changed, missing, or ambiguous identities preserve native evidence with explicit reduced fidelity
privacy: generated Rust and compiler-bundled source are retained for exact attribution; other authored source requires --embed-sources; workload arguments require --retain-arguments
unit: CPU captures use sample count; allocation captures use bytes and independent event counts; process-memory timelines use bytes and do not claim allocation ownership or deterministic wall time
unsupported: garbage-collector reachability, heap dumps, memory-access attribution, off-CPU/hardware counters, continuous-service capture, and non-Linux collectors
```

## CORE LIBRARY PRINCIPLE

```yaml
rule: public core facilities are written in TERRANE over a deliberately minimal Rust substrate
namespace_layers:
  /core: one public normative compiler-supplied surface; /core/types descriptors are implicit constructs, operational namespaces require explicit object or namespace-wide import
implementation_boundary: implementation language creates no public namespace layer
host_binding_rule: compiler seeds each bundled core package with only its own private host-* bindings; other packages cannot import them
protected_bridge_rule: protected declarations permit deliberate parent-to-child core package composition and remain absent from authored and namespace-wide imports
identity_rule: public wrappers retain /core/<facility>::<name> semantic identities; private host bindings carry separate compiler-only lowering keys
rust_visibility: generated Rust shims and ABI types may be public for split-module calls without publishing Terrane objects
no_internal_root: /internal does not exist as a language-owned namespace; /core/platform-* aliases do not exist
why_decisive: a Rust support crate is permanently opaque to the compiler - implementing a facility in Rust forecloses inlining, specialisation, and whole-program analysis for it forever
why_also: exercises lowering against real code; builds a corpus before a public one exists; failures surface as readable Terrane frames, which a Rust crate can never give
boundary: PER LAYER, not per facility - Rust owns the irreducible or audited layer, Terrane owns object model, policy, diagnostics, integration
example_json: Rust byte scanner beneath Terrane document model, descriptor mapping, data-path diagnostics, canonical output
example_tls: audited protocol implementation beneath Terrane stream integration, trust store, ALPN, connector policy, capability gating; NEVER reimplement TLS
rust_justified_only_if:
  - syscall/ABI boundary (fds, sockets, clocks, process control)
  - a guarantee the optimiser would destroy (constant-time compare, memory ordering, zeroisation) - not a perf judgement
  - large externally-audited security-critical implementation
  - data rather than code (Unicode tables, tz database), generated
rust_layer_rule: a layer claiming to be Rust states WHICH of the four applies
dependency_path: core facilities use the ordinary §23 manifest declaration and generated crossed-member projection; no privileged path
profiles: core facilities declare Rust dependencies explicitly so a profile may exclude them
consequence_build: package-level artifact caching becomes load-bearing, not an optimisation
consequence_profile: capabilities become which bundled core packages are present, not which support crates were compiled in
```

## DEPENDENCY PRINCIPLE

```yaml
rule: declarations name ECOSYSTEMS and PACKAGES, never APIs
truth: resolved manifest/lock/features/default-features/target/toolchain define the interface; nothing in the language predefines it
rust_declaration: package.toml [rust-dependencies] only; no source dependency declaration
rust_import: /deps/<manifest-name>/<rust-modules>; undeclared root is S2027
bridging: generated Rust shims for closed projected members; call-site-closed projected generics use one direct Rust call with the same conversion/panic/error boundary; no marshalling/runtime adapter
projection: one lock-resolved rustdoc artifact shared by compiler and LSP; verbatim names; module namespaces; functions, instance methods, associated functions as Class::function static members, concrete trait operations, opaque types, and enums; associated functions are never independent namespace functions; an operation supplied by a concrete Rust trait implementation is a namespace function beneath its concrete projected owner, with its receiver as the first parameter; a unique owner-local method keeps its name; owner-local collisions move every candidate beneath a deterministic `trait/<canonical-trait-path>` namespace, including normalized concrete trait arguments when one owner has several implementations of the same generic trait; only a collision that remains after owner and trait qualification declines; exact qualified Rust paths and reasons remain in projection artifacts
projection_schema: full rustdoc document deserialized through version-matched rustdoc-types; toolchain pin + FORMAT_VERSION + schema crate + cache schema 191 are one unit; malformed/mismatched input fails explicitly, representability limits are recorded declines
projected_generic_identity: full concrete Rust spelling including generic args is canonical identity; distinct instantiations stay distinct; aliases substitute before projection; an all-default declaration projects its default identity and resolves method Self; one admitted concrete instantiation keeps the readable Rust constructor name; closed generic references and multiple admitted instantiations use concise deterministic source names derived from canonical argument paths, such as `RangeInclusive-of-iced-Degrees`; opaque bound identities retain the trait and associated value names, such as `Application-of-Program-State-Message-Theme`; a digest is reserved for an identity with no complete unambiguous source description; any duplicate (namespace,name) for distinct concrete identities fails projection explicitly; generated modules emit instantiated paths as Rust type aliases; lifetime/open generics remain explicit declines unless selected by the destination-directed rule or closed consistently from a projected call site
projection_artifacts: source order exact cache -> optional TERRANE_PROJECTION_ARTIFACT_URL trusted HTTPS -> local rustdoc; bundled source explicitly skipped pending a release artifact channel; published envelope requires exact dependency/features/defaults/target/build pin/rustdoc pin+format/projection-schema plus matching SHA-256 payload hash; every current attempt has an event/outcome; disposable local .trn/projection-cache.json format 4 groups projected member names by namespace and persists injected exact bound-owner dependencies plus stable content-origin provenance/format/schema/cache identity/content hash without cache-hit churn; formats 1-3 remain readable and migrate on write; verified published result enters ordinary offline cache; removal context disappears when cache is cleared or a fresh checkout regenerates it, while terrane-dependencies.lock preserves exact dependency identity
projection_oracle: deterministic contained minimal crate; production destination-result questions are batched after written destination types are known; yes requires a compiler artifact for the exact concrete type/bound pair, only probe-local rustc bound failure is no, and all other failures are unknown; exact reports cache under projection identity and their evidence/wall time enter the shared projection artifact; transitive crates.io packages that own public bound traits are pinned from the resolved lock, recorded in local projection-cache history, and added as featureless default-disabled direct generated-crate dependencies so the rustdoc spelling is nameable without widening the resolved feature set
projection_bound_scope: a type parameter appearing only in a Rust bound may be inferred, but the assertion must hold throughout the declared lifetime scope; matching names share a lifetime and distinct names are independent except for declared constraints
projection_destination_results: correlated Rust generic parameters used only by a projected result may be selected jointly from exactly one explicit binding, argument, class-field, or declared-return destination; one recursive template match must select every parameter and agree at every repeated occurrence; supported closed owned shapes are scalars, string, bytes, optional, sequence, mapping, set, homogeneous tuple, and projected foreign object; missing, incompatible, conflicting, borrowed, source-object, no, unknown, and missing-oracle-answer cases are compile-time diagnostics; lowering preserves native generic order in its explicit concrete turbofish and applies recursive owned result conversion; Terrane source never writes Rust generic arguments
projection_call_site_generics: schema 46 retains generic templates and Rust bounds; every input-selected occurrence is unified across ordinary inputs, nested owned collections, and callback parameter/result shapes; each generic must resolve to one concrete projected type, fully concrete bounds are batch-checked by the projection oracle, and lowering specializes parameter/result conversions before one direct dependency call; Rust infers callback/future implementation parameters and bound-only parameters from the direct dependency call; static, consuming instance, and concrete external-trait calls use the same selection contract; Rust `AsRef` adaptation is restricted to canonical `str` and `std::path::Path`, and asynchronous alias unwrapping to canonical `futures_core::future::BoxFuture`
projection_written_native_selections: public projected native nominals use ordinary of arguments independently of construction recipes; exposed binders preserve declaration order and dependent defaults; exact selections survive fields, callable signatures, borrowed graphs and owned aggregates; import closure retains the generic declaration root even when selected/default object arguments occur through ordinary language application rather than native-argument metadata, normalizing declaration keys while preserving selected native identity in signatures; private-field results remain nameable/passable without field construction; generic free/static/instance callables may select exposed binders; value/destination deductions must agree and unsafe calls require explicit unsafe; malformed arity/conflicts reject before lowering
projection_native_alias_selections: selectable Rust aliases resolve to public named structs; exposed type parameters retain declaration order/defaults, omitted defaults substitute into resolved identity, unsupported kinds/unprojectable defaults decline; explicit callable selection specifies exposed binders while callback implementation parameters remain inferred
projection_signature_lowering: nested projected values in signatures and async callable Future::Output bounds use their canonical native Rust representation, never source-class collision names; declaration-root imports preserve binders/defaults without closed-application alias shims; destination-selected native wrappers preserve every ordered Rust type-parameter slot, using inference for callback implementations; explicit native callable applications retain metadata-selected physical results and async effects during initial typing, keyed to their actual declaration identity, never an invented void return from erased source binders
projection_static_operation_owners: inherent Self binds to the actual impl type including omitted native defaults, not an open nominal declaration; static helpers call the exact native operation owner and bind its implementation parameters/bounds separately from method parameters even when nominal and method binders have identical spellings; owner selection cannot capture an explicitly selected method argument; imported callable contracts reuse the declaration-owned wrapper
projection_concrete_capabilities: Clone, Send and Sync obligations are proven for the exact selected Rust representation, never inherited optimistically from an open generic declaration; exact native Clone proof overrides a nominal open-resource marker; reusing a receiver after a consuming native call requires the selected-source native clone conversion; unknown proof is unavailable; borrowed source-storage bridges retain their separate owned ABI and lifetime contract
projection_pointer_receivers: ordinary smart-pointer and custom Deref access preserves exact owner identity; canonical targets and exact Deref/DerefMut/consuming-move proofs select the receiver path, without copying the pointee or author-written dereference syntax; an owner's own Clone operation takes precedence over a pointee Clone
scoped_access: with scoped-access guard = (acquisition;) ( statements ) evaluates acquisition once, creates region-local bindings, releases successful acquisitions in reverse nesting order on every exit, permits independently owned results to leave but rejects guard/dependent-view escape; actual native lender lifetimes and suspension/transfer obligations remain authoritative; ordinary references and pointer calls need no explicit region
with_modifiers: lexical compile-time typed modifier contracts retain arguments, target validation, ordered composition and repetition rules; scoped-access and pipeline-sequential are implemented structural operations; unsupported realization operations reject rather than act as no-ops
provider_http_server_surface_external_evidence: the separately maintained, gitignored `packages/http-server` package exposes Terrane route/static-directory composition, async string handlers, WebSocket sessions, network allowlists and `serve`; parsing, policy and composition use projected Axum/Tokio/ipnet/standard-library APIs with no authored Rust transport crate; package tests and live allowed/denied/forwarded-client requests are external integration evidence, not tracked compiler conformance or reproducible evidence supplied by this checkout
projection_native_input_obligations: a representable value-style Rust `impl Trait` input remains a caller-selected projected generic rather than forcing one concrete implementation or a user-visible Terrane interface; projection retains every canonical Rust bound, call analysis infers the exact projected Rust representation from the Terrane argument and substitutes all related generic parameters, the projection oracle proves the complete bound conjunction against the resolved graph, and lowering emits one specialized direct native call; no/unknown proof rejects that call with T0119; this uniformly covers contracts such as `Into<T>`, `Borrow<T>`, `TryInto<T>`, `IntoIterator<Item=T>`, auto traits, and their combinations without package- or operation-specific dispatch; canonical string/path `AsRef` keeps its established structural adapter
projection_associated_results: persist symbolic canonical trait/member/owner-pattern equations; select exact input representations including reference versus value ownership, normalize associated outputs recursively, and prove the resulting equality tied to the original input binder; preserve aliases, non-Clone payload ownership and source interface applications; unknown/conflicting/cyclic equations reject, with no GAT or arbitrary equality solver
projection_deferred_callback_templates: direct Rust `Fn`/`FnMut`/`FnOnce` inputs may retain projected generic types recursively inside callback parameters and their exact result; dependency projection does not require those nested types to be concrete, while call analysis jointly binds them from the written callable, ordinary arguments, and destination before validating the callable and emitting its native adapter; a parameterized native callback-adapter trait emits no misleading Terrane interface and may select one unique blanket implementation whose generic `Self` has exactly one parenthesized `Fn`/`FnMut`/`FnOnce` bound; projection substitutes adapter trait arguments and retains every implementation-local result bound, including higher-ranked `OwnedResult: Into<ScopedTerminal<'a, ...>>`; call analysis infers and oracle-proves the complete correlated contract for every binder, rewriting owner paths inside bounds to declared manifest aliases; lowering supplies a fresh concrete closure and lets the native blanket implementation construct the invocation-scoped terminal, which never becomes a Terrane-storable value; nested projected calls, helpers, branches, and ordinary owned child collections form the callback's operation graph under normal exact-once source-order and ownership rules, every branch converges to one owned result type, and that type must satisfy the higher-ranked terminal bound before lowering; direct lifetime-bearing source results without such a blanket recipe remain unavailable
projection_opaque_results: a producer-selected return-position `impl Trait` is retained as an owned opaque witness with its canonical bounds and associated-type equalities recursively nested in the named outer result; it has stable projected identity but deliberately no explicit Rust source spelling; Terrane admits it only as expression-local chain state ending in a terminal operation, and lowering emits the producer/member expression directly so rustc selects the hidden concrete type; generated aliases, explicit signatures, bindings, returns, fields, collections, captures, and suspension of that intermediate are forbidden
projection_namespace_overlays: a directly declared provider package may use package.metadata.terrane.namespace-overlays to attach one explicitly enabled projected module beneath another directly declared dependency namespace; presentation namespace changes but exact Rust owner/path and dependency provenance remain; declarations enter cache identity; undeclared, self, ambiguous, empty, overlapping, and colliding overlays fail projection; no upstream shadowing or crate-specific compiler dispatch
projected_reexports: prefer reachable non-prelude public Rust paths, then shortest path, then lexical order at equal depth; a prelude path is valid only when no substantive path exists; assign namespace-qualified identity from that canonical path; re-export and definition are one type; distinct same-named sibling items remain distinct; output ordering and generated imports are deterministic
projected_versioned_owners: when a facade's signatures mention the same type path from different locked versions, import the intended type from its defining dependency's declared /deps alias; an explicit unambiguous facade re-export remains valid, but a signature alone cannot choose a version
projection_item_namespaces: Rust modules are structural namespace segments rather than projected values or unavailable declarations, so one segment may simultaneously name a module for `/deps/.../segment` traversal and a function or constant imported from its parent; value demand resolves the Rust value declaration, opaque result owners include retained witness bounds in their internal identity, owner import closure matches that exact identity rather than a same-base candidate, and public output aliases are expanded before Option/Result classification
projection_aggregates: Option<T> in parameters/results => T|none; Vec<T>, HashMap/BTreeMap, HashSet/BTreeSet, and homogeneous tuples recursively cross as matching Terrane collections when every component is representable; map keys/set items must be scalar (never optional/collection/tuple/foreign); shims elide identity-element Vec mapping and move uniquely-owned tuple items without clone/panic; Vec<u8> remains bytes; heterogeneous tuples decline
projection_payload_enums: a payload-bearing Rust enum remains one nominal projected class; each public unit variant is a zero-argument static constructor and each public single-field tuple variant whose payload has an owned boundary representation is a one-argument static constructor, both retaining the exact Rust variant name; a representable named-field or multi-field tuple variant receives an ordinary owned payload class, with normalized Rust field names or stable `item-n0`, `item-n1`, ... positional fields, and its static constructor accepts one instance of that class; every such enum has shared `variant-name` returning the exact public Rust variant name and a consuming `into-<Variant>` for each supported payload variant returning payload|none; construction and extraction move every field through the exact Rust variant without cloning; stripped or unrepresentable fields decline only that variant and non-exhaustive inspection returns `unknown`
projection_nested_outcomes: Rust Option<Result<T,E>> => T|none throws projected-E; None returns none, Some(Ok(value)) returns value, and Some(Err(error)) throws E; Result<Option<T>,E> has the same Terrane signature but records a distinct Rust wrapper order and lowers accordingly; no Result value is silently stringified or exposed as an optional sentinel
projection_typed_errors: each admitted Rust E in a projected Result has its canonical projected object identity and is catchable by that imported class; a catch binding uses the ordinary throwable protocol and `error.message` is the sole implicit boundary display supplied by projection, populated by Rust Display when E implements it; matching is identity-based, never display-text-based; arbitrary fields and the native Rust E payload are not preserved after constructing the throwable; a non-standard unprojectable E declines the call rather than collapsing to dependency-error, while an external std/core error that rustdoc does not expose as a projectable public identity retains the established dependency-error boundary
projection_callbacks: concrete or call-site-closable Fn/FnMut/FnOnce parenthesized bounds => shared/mutable/consuming Terrane function type at free-function and projected-method calls; generic value occurrences unify with surrounding projected inputs, including nested owned aggregates; Future<Output=T> return => async function; artifact records invocation mode, retained/'static, Send, Sync; lowering performs argument/result conversion in the exact Rust closure; retained callback rejects borrowed receiver/ref capture, transferable callback rejects local capture, mutable callables preserve repeatable owned state and separate by copying their current environment, consuming callables transfer once, throwable mismatch rejects unless Rust result represents it; conflicting/uninferable/HRTB/lifetime-generic shapes decline; Rust traits project toward Terrane interfaces because both are named contracts, while closures and functions remain structural callables
projection_callback_loans: a synchronous, isolated shared Fn parameter with owned callback result can borrow a local callable environment for one native call. Do not infer permission from the absence of 'static alone; ordinary typed Terrane callable slots, retaining and transferring operations keep their own capture requirements.
projection_raw_callable_blankets: raw generic callable entrypoints with owned results reuse the native blanket implementation even with auxiliary methods, associated items or supertraits; the generated closure retains the complete native operation bounds; methodless marker traits keep ordinary generic inference, while owning adapters and invocation-scoped results retain stricter structural admission
projection_scoped_results: a named synchronous callback or helper can omit its result type for an invocation-scoped native result; explicit value returns and the selected callback contract must resolve one exact producer per function, including through recursion and homogeneous child lists; a borrowed input may lend to the result, a local may not; a bare return or final call statement does not return a value; ordinary owned results remain explicit and retained callbacks still cannot capture a loan
projection_into_future: exact canonical core::future::into_future::IntoFuture on a concrete non-async return => task of substituted associated Output; owner arguments close generic Output before call specialization; Result output retains projected success/failure; task construction is inert and first poll evaluates the Rust call once then converts once before ordinary async polling; similarly named traits and unresolved/borrowed/lifetime-escaping/unrepresentable outputs decline
projection_interfaces: eligible fixed-signature Rust traits => nominal Terrane interfaces; plain &self/&mut self/self => shared/mutable/consuming requirements; self: Box<Self> is a consuming native requirement whose adapter may forward to shared, mutable, or consuming source methods; Arc<Self>/Pin<&mut Self> and other unadmitted wrapped receivers decline; required members demand class implementations; provided members supply callable defaults but Terrane overrides currently require owned non-Result signatures; required borrowed parameters and required Result methods decline; local classes adopt projected identities with implements and lower to foreign impls; projected error metadata contributes ordinary throwable protocol eligibility/conformance; owned concrete generic and impl-Trait inputs retain written lifetime/Send/Sync bounds and specialize from the written class argument; only owning Box<dyn Interface + Send/Sync> parameters project, retain every auto-trait bound, admit a conforming concrete class or an applied generated wrapper for that interface or a projected subinterface, and box in the shim; bare/borrowed dyn, Box<T>, multiple principal traits, boxed dyn results, and wrappers lacking the requested auto traits decline; the oracle records closed foreign Send and Sync independently and semantic checks recursively traverse the complete effective local-class field graph; canonical Drop direct imports decline with consuming-destruct guidance, while a projected Drop supertrait requires consuming destruct and reuses one lineage-aware Rust Drop; projected async methods require a Send interface and async main context, resource classes require consuming receivers, dropped Rust futures detach cancellation cleanup, nested finally completes before receiver release, and executor shutdown drains outstanding cleanup; exactly one non-generic associated slot may be closed explicitly with Interface of ConcreteType, where ConcreteType is currently a closed boundary-representable scalar, aggregate, or projected foreign type and source-class arguments remain deferred pending an explicit Rust boundary conversion contract; the applied nominal identity is recursively substituted through annotations, reflected descriptors, inherited methods, concrete and erased Rust crossings, and generated associated-type declarations; unapplied identities are rejected recursively even when nested inside an aggregate or callable annotation; independently projectable supertraits form a complete recursive, diamond-safe conformance and foreign-implementation closure; final oracle admission removes every generic function whose projected interface bound was declined; bare/inferred applications, source-class arguments, multiple or generic associated slots, failed associated bounds, incoherent erased bindings, static or generic methods, higher-ranked lifetimes, unsupported owning containers, and unprojectable members or supertraits decline with stable reasons; Rust traits project to Terrane interfaces, never Terrane traits, because the latter are source implementation composition through uses
projection_rust_unions: public Rust unions with representable type parameters cross as opaque native values with exact arguments; no source union constructor or field access
projection_interface_cycles: direct or mutual recursion during interface admission declines a required member's whole interface, but only the affected provided method when another receiver method remains; a direct borrowed dyn input independently fails the ownership rule
applied_type_annotations: constructor arguments are recursively resolved type expressions, so a closed projected interface may appear inside lists, tuples, map/entry values, channels and other aggregate positions that admit object elements; ordinary scalar-key and scalar-set restrictions remain; `|` belongs to the current `of` argument, while grouping makes the completed application optional, as in `(sequence of int)|none`
projected_interface_inheritance: a subclass inherits the complete effective projected-interface set of every base; semantic generic-bound selection and lowering consume that same closure, including its closed associated binding
projection_foreign_ownership: projected foreign types record Rust Clone plus separately oracle-proven Send and Sync support; a Rust struct with a complete public, non-hidden, exhaustive, named field set projects representable fields as ordinary Terrane class fields, and owned native structs construct directly; a lifetime-parameterized struct is admitted only when every field has an exact owned conversion recipe; recursive optional/tuple/map/vector composition includes borrowed text, OS-string views, and slices where representable, stored as owned Terrane values and reconstructed as temporary native views around supported free, static, and instance calls; shared conversions require Rust Clone on native owned leaves to preserve reusable source values, while consuming conversions transfer owned leaves without Clone; Terrane values expose no Rust lifetime, temporary native references cannot escape, mutable borrowed inputs are currently declined without write-back, and results borrowing from temporary views are declined because their lifetimes cannot be represented; descriptor and plain native record conversion failures retain their original ordinary throwable effects, including through source helpers; descriptor runtime tuple-shape errors are catchable dependency-errors, while fixed-length native tuple parameters and plain record fields recursively require a statically known matching source length and diagnostics distinguish required and unknown lengths; native method and expression-macro conversions likewise preserve error identity separately from native panics; these are current conversion limits, not permanent prohibitions; private, hidden, tuple, non-exhaustive, or incompletely convertible non-lifetime structs remain opaque, while equivalent lifetime-bearing structs decline; a source class containing a non-Clone foreign field becomes resource-owning, transfers on assignment, and never receives an invalid generated Clone implementation; projected interface and retained-bound obligations recurse through the complete effective source-class field graph and closed foreign auto-trait facts; persistent-list iteration or indexing that would copy an item containing a non-Clone projected foreign value is rejected with T0135 and tracking key `collections/consume-non-clone-foreign-items`
projection_pointer_sized_fields: native usize/isize record fields expose adaptive int recursively through optional and collection carriers, including owned slots of borrowed descriptors; reads preserve the value and writes check the native platform range, throwing integer-conversion-overflow with destination native usize/native isize; fixed-width fields retain their fixed-width source facade, and no pointer-sized Terrane source type is introduced
projection_field_transfers: extracting a non-Clone foreign field requires explicit move; moving a required source field or a native field marks that path unavailable (T0101 on repeated move/read or whole-owner reuse), while disjoint fields remain usable and replacement restores the written path; optional source-field takes leave none and may repeat; explicit/implicit field borrows from non-consuming shared or mutable async this require an unsupported scoped lender (T0135), with synchronous this helpers or permitted optional-field takes as alternatives
projection_transitive_owners: terrane-dependencies.lock preserves the complete exact resolved Rust graph; a public signature exposed through a declared package may privately name one unique recursive registry owner through an exact generated Cargo edge with no feature widening, while Terrane source visibility remains restricted to declared /deps aliases; multiple locked versions or an unrepresentable source decline explicitly rather than selecting heuristically; direct declaration remains the explicit unification mechanism
projection_inventory: ordinary package analysis refreshes the ignored .trn/terrane-projection.generated.trn rooted at the package; package.toml and terrane-dependencies.lock remain at package root, while ignored .trn/projection-cache.json stores disposable projection/history state; it orders currently required unavailable declarations plus the required-admitted index first, active projected source units second, and unreachable unavailable declarations last; report comments retain exact paths/reasons/demand sites, partial function/callback contracts, and transitive requirements; deterministic Generated source unit markers delimit one-namespace Terrane units, allowing multiple and cyclic /deps namespaces in the physical artifact without weakening S2002 or producing S0005 for the container in editor diagnostics; projection screens candidate declarations for syntax in the report, while semantic checking consumes published typed declarations rather than reparsing the report; native identity and Terrane source naming are separate: canonical public re-exports and repeated observations of one exact Rust type share one readable Terrane nominal declaration, unique closed generics use their constructor name, and only actual collisions gain deterministic path-derived qualifiers/digests
types: Option<T> => T|none; Result<T,E> => T throws projected-E; &self => shared receiver; &mut self => mutable-receiver contract; self => move. Borrowed receivers use ordinary member-call syntax; the contract drives Rust borrowing and mutable binding
projection_native_receivers: concrete native self: Box<Self> consumes the source value and reconstructs the required native Box allocation; arbitrary wrapped receivers are not reinterpreted; mutable calls through ref parameters reborrow the pointee, preserving the lender reference while invalidating dependent borrows as required
projection_native_trait_defaults: cross-crate defaults and explicit override recovery use the defining trait's indexed Rustdoc signature and associated substitutions; external error aliases expand structurally in that document, never by alias spelling; provider owner normalization includes attached UFCS paths
projection_borrowed_slices: shared &[T] accepts admitted lists; compatible &[T] and &Vec<T> lend backing through an immediate call or await, converted elements use checked native conversion, and a retained read owns its input; &mut [T] and &mut Vec<T> require an exclusive writable place with matching elements (bytes for mutable u8 buffers), separating shared value storage before mutation; await a mutable sequence call immediately; borrowed non-Clone list iteration lends elements without copying
projection_native_slice_map_collect: consume an immediate borrowed slice of concrete nongeneric native objects with a synchronous visitor; lend each element in order and collect only owned outputs
projection_borrowed_scalar_results: admitted synchronous Rust &str and &[u8] results become owned string and bytes; optional results preserve absence and admitted Rust Result wrappers preserve their error channel; conversion completes while the native lender is live
projection_guarded_native_chains: a native result borrowing from a shared-reference receiver may only feed a synchronous receiver chain ending in an owned result (T0119 otherwise); it may not escape to storage, an argument, or a suspension; lifetime-bearing results from guard-backed fields are not admitted
projection_native_iterator_terminal: admitted scoped Iterator<Item = &T> over native objects supports find_map (stop at first present result), map_collect, filter_map_collect (skip none), and fold (owned accumulator); fold also admits pairs of native references and lends them as separate arguments; no snapshot of the iterator items
projection_native_sum_slice: an admitted optional native enum exposes select_<variant> to lend a single-field shared slice, then get_cloned with a checked uint64 index in the same expression; only the selected cloneable item becomes owned
projection_static_text: a direct projected &'static str input accepts a string literal (including a grouped literal), never a runtime string or first-class operation
projection_checked_pointer_ordinal: for an admitted synchronous shared-receiver call with one independent generic int input, prefer i64; if bounds reject i64 and prove exactly one of isize and usize, check that conversion before native invocation; explicit generic selection is unchanged
projection_rpit_future: canonical direct impl Future<Output=T> projects as an async task of admitted T with ordinary error, panic, and lender boundaries, not as a storable opaque future value
projection_scoped_receiver: await a receiver-borrowing projected method immediately on a stable local or a fresh, non-suspending owned call result. Evaluate the owner before the arguments; do not extend a managed guard, a field loan or an unfinished native chain across suspension.
projection_generic_interface_inputs: immediate trait-bounded parameters preserve source-class interface adapters and their associated-type/auto-trait checks separately from concrete native ABI inference; source classes do not require dependency-graph Rust identities and erased interfaces are not native Rust types
projection_static_trait_calls: admitted borrowed trait operations support instance calls and associated calls with an explicit receiver; both use native UFCS, propagate native errors, and preserve concrete dependency/member panic labels
projection_native_from: a direct call NativeType::from; value on a closed projected owned nominal selects the canonical Rust From implementation for the concrete input ABI; a ref string lends &str and an owned string uses String; a projected inherent static from takes precedence; no Into fallback or implicit conversion; unproven trait obligations reject in Terrane; hover shows the proven native target
panic: unwinding profile converts a crossing projected-call panic, including native future construction, IntoFuture conversion and polling, to dependency-panic without repeating that universal effect on every generated declaration; abort profile emits no catch boundary and generated Cargo uses panic=abort
async_projection: Rust async fn => async Terrane callable returning a task; generated async shim awaits before result conversion and Result/panic mapping; arguments and the Rust future are constructed at call evaluation; Terrane-driven projected interface calls run in the generated async-entry runtime, while an arbitrary Rust caller must poll the returned method future on a thread entered into that runtime because bare-thread polling is outside the projected contract
async_sequence_projection: concrete owned producer with async borrowed next()->Result<Option<Item>,E> plus consuming close() => resource-owning linear endpoint; await next => async-iteration-step of Item with item/end/value, Rust Err => dependency throwable, cancellation => enclosing task outcome; borrowed operation must be awaited immediately and future is constructed before wrapper so its mutable borrow spans one suspension; close consumes; Drop releases but is not graceful close; borrowed/open-associated/lifetime-dependent items decline
async_sink_projection: concrete owned endpoint with async borrowed send(Item)->Result<bool,E> => resource-owning linear sink; await send => async-sink-outcome with accepted=bool and closed=!bool, Rust Err => dependency throwable, cancellation/deadline => enclosing task outcome; borrowed operation must be awaited immediately so its mutable borrow spans one suspension; sync/async flush retains failure contract; close and split consume; split transfers whole duplex endpoint into independent halves; Drop releases but is not graceful close; borrowed/open-associated/lifetime-dependent payloads decline
chain_only_projection: introduced in schema 20; root/continue/terminal roles for concrete otherwise-unnameable Rust intermediates, including one retaining a borrow from a named input that outlives the expression; intermediate may exist only as receiver subtree inside one nested Terrane expression, never binding/store/return/capture/Terrane argument/await; terminal output must be owned/projectable; lowering emits one Rust chain and applies argument conversion plus panic/error/async/result boundaries only at terminal; tooling visibly says chain-only/non-escaping; non-continuing or non-owned-terminal members decline; concrete adapters may execute open generic APIs such as SQLx Query internally, but the open generic itself remains declined
async_closure: 'value = async function R; args' => async function value; each invocation owns a fresh future and invocation-local copies of captured shareable state; transferable closure captures only transferable values
tooling: completion/signature/hover and declined reasons are ADVISORY; Cargo/rustc remain authoritative
execution: Rust inspection and generated-crate compilation use the build capability policy; fetch may be online, then compilation is offline/frozen; injecting exact bound-owner edges rewrites only the generated projection manifest and resolves offline without `--locked`, with graph integrity supplied by the pre-injection manifest+lock identity and content-hashed exact dependency list
cache_identity: manifest + lock checksum + features/default-feature policy + effective target (CARGO_BUILD_TARGET, then Cargo build.target, then pinned-stable host) + toolchain + package source checksums + sandbox tier; <cache> is the configured user cache (default ~/.terrane/cache)
projection_cache: for full generated projections the CLI and editor keep .trn/dependencies/projection.ref and store the payload at <cache>/terrane-v1/projections/<hash>/projection.bin. Reuse requires matching identity, checksum, semantic content hash and native binding identity; the reference alone cannot establish freshness or prevent eviction. Verified HTTPS downloads, demand-filtered projections and unmanaged runs use .trn/dependencies/projection.json instead.
proof_cache: declaration bound, call and implementation answers use <cache>/terrane-v1/proofs/<hash>/oracle.json; caller answers use program-oracle.json in a separate slot. Both maps are private to the canonical dependency workspace and keyed by question within one proof graph. A separate bounded bounds.json can supply decisive closed assertions to contained checks after role, graph, environment and current Cargo dependency artifacts agree. Inconclusive results remain retryable. Unmanaged analysis keeps its maps in its workspace. Malformed or obsolete records regenerate even under the same identity; failed atomic writes remove their temporary files and preserve the old target.
rustdoc_cache: the CLI and editor store documents at <cache>/terrane-v1/rustdoc/<hash>/{owner,dependency}/<slot>/<crate>.json. Unmanaged runs use .trn/dependencies/target/terrane-rustdoc-cache/{owner,dependency}/<slot>/<crate>.json; managed runs still take rustdoc.lock under that local cache root. Each package-ID/crate/target slot checks build inputs and the selected Cargo units or resolved closure. Registry archives (registry+/sparse+ with .cargo-ok) use resolved nodes and lock checksums, so archive-only closures ignore local source edits. Path, git, vendored and path-override closures include mutable package trees and the aggregate local-source identity.
rustdoc_plans: a managed <cache>/terrane-v1/rustdoc/<hash>/<selection>.plan can avoid repeating an observed Cargo unit-plan query on an identical frozen registry resolution and execution context; metadata alone does not establish document equivalence.
compilation_reuse: CLI and explicit with_compilation_cache clients use the configured user cache (default ~/.terrane/cache) for successful source/options/compiler/native-input snapshots and consumer metadata. Consumers rerun and generated output is keyed. Native reconciliation reuses span-free concrete selections and retains only current-pass queries. Malformed/incompatible/checksum-mismatched records miss; disk inputs bracket analysis/publication. Editors and conformance workers share eligible source and dependency preparation without reusing completed package compilations. Library batches use with_check_batch for memory-only preparation or with_shared_check_batch for shared preparation.
local_dependency_identity: content of transitive local Cargo path/patch package trees (except target/.git/.trn bookkeeping) plus effective configuration reaches projection, supplemental Rustdoc, compilation and native artifact fingerprints; same-version body edits invalidate native executables even when generated Rust is unchanged
generated_artifacts: stable .trn/build/application, application-debug (debugger/profiler source markers), and test-<tier> workspaces replace sources in place and remove obsolete generated files; per-artifact .terrane-identity files and artifacts/check-success independently fingerprint generated inputs/compiler/environment; debug/release/terrane-debug/terrane-profile slots can retain earlier outputs, but reuse requires a matching fingerprint; cache info --project reports publication, not freshness, and cache clean --project preserves published artifacts; distinct Cargo package/native target names prevent role collisions; public executable basenames normalize to terrane_program but dynamic-library and import-library basenames retain role-specific loader identities; Cargo intermediates live in the managed user cache
build_toolchain: each Terrane version selects one stable Rust release (currently 1.100.1), shared by the compiler workspace rust-toolchain.toml/rust-version and BUILD_TOOLCHAIN/generated-crate rust-version/rust-toolchain.toml; package rust-toolchain = "system" uses a compatible ambient compiler and is recorded
rustdoc_toolchain: projection and surveys validate nightly-2026-10-02 Rustdoc with rustdoc-types 0.61.0/JSON format 61 before extracting facts; identity-based caches remain strict. Optional complete-surface rendering uses pinned public-api 0.52.2 and its lenient rustdoc-types 0.59 decoder after format-61 validation; it can omit newer metadata, render the never primitive as `never` rather than `!`, or reject newer shapes and is not projection-admission evidence
projection_c_variadics: native C/C-unwind variable-argument functions are explicitly unavailable, including partial callable signatures; Terrane typed final variadic parameters remain ordinary lists and are not C ABI varargs
lint_policy: user builds inherit RUSTFLAGS; generated manifests forbid compiler-guaranteed unsafe_code, while packages containing maintained authored Rust modules use deny so only an explicitly annotated module can own a required unsafe boundary; conformance denies all warnings
cargo_cache_wrapper: sccache only when TERRANE_SCCACHE=1; choice participates in generated-crate cache identity
toolchain_report: terrane toolchains lists only stable pins Terrane requested; reports current/not-current use, never removes or says safe
containment: bwrap-capable hosts contain compilation; other hosts report the unavailable tier and continue under declared host policy
projection_history: ignored .trn/projection-cache.json retains removal and same-input replay evidence only while present; S2031 can report a matching removed top-level, static Type::member, or instance Type.member with the resolved version transition; clearing the cache or using a fresh checkout regenerates current projection and loses historical removal context, while terrane-dependencies.lock independently preserves the exact dependency graph
```

## RUST

- Rust is native lowering, not foreign runtime.
- Generated identifiers use exact deterministic injective encoding; punctuation never normalized away.
- Source name, generated Rust name, native/link symbol are independent reflected identities.
- Inline Rust block/expression and maintained `.rs` files are first-class escape hatches with explicit safety/source mapping.
- Generated/handwritten Rust may call each other within one Rust crate graph.
- Rust errors/diagnostics map back to Terrane spans without hiding originals.
- Ejection tooling can produce maintainable generated Rust/Cargo artifacts.
- Lowering itself emits canonical Rust. A bundled pinned formatter may validate an untouched
  generated artefact, but its formatted copy is discarded; mismatch is a compiler defect, never a
  silent rewrite.
- Artifact layout: streamed Rust is one complete standalone unit; named-file output and Cargo builds
  share a split renderer in which the requested entrypoint contains authored lowering plus one
  relative include, while `<entrypoint-stem>.support.rs` contains compiler prelude, runtime,
  structured-error and source-site infrastructure, selectively included bundled `/core`
  implementation code, and projected `/deps` lowering; user-authored package modules remain in the
  entrypoint. A nonempty support sidecar lists the generated program's vendored support crates.
  When support is empty, no sidecar or relative include is emitted; regeneration removes an
  obsolete generated support sidecar.

## NATIVE INTEROP

- System/C crosses an explicit ABI boundary.
- Rust remains native lowering rather than a foreign runtime transition.
- Foreign-runtime adapters are deferred until after version one.
- Any later adapter must define conversion, ownership, lifetime, thread, exception, deployment, and tooling contracts without weakening Terrane semantics.
- C++ initially crosses through C-compatible shims or Rust bridges; arbitrary C++ ABI integration is deferred.

## SOURCE INTELLIGENCE

```yaml
authority: one compiler-owned immutable snapshot/query engine; no public internal Rust structs and no second parser/resolver
schema: version 1.0 additive public projection; canonical UTF-8 half-open byte spans
identity: compiler version + schema version + content-derived snapshot ID + logical URI/source hash; semantic options include manifest/lock hashes, target, profile and capabilities; generated spans require exact build ID
syntax: exact tokens/trivia + snapshot-local node IDs + named child fields + complete/error/recovery/unsupported state; remains available after syntax errors
semantics: compiler resolution supplies canonical symbol/descriptor identity, definition/references, type, ownership and capability facts; availability is known|unresolved|invalid|not-yet-analyzed|unsupported
query: locate | definition | references | bounded structural find | exact-build generated association; deterministic URI/byte ordering, bounded pages, opaque snapshot/query-bound continuations, recovery matching opt-in
transport: terrane tooling --stdio JSON-lines; terrane query --request <json-file> one-shot; request IDs, schema errors, cancellation and expiry explicit; protocol frames only on stdout
edits: proposals carry snapshot + all affected hashes + non-overlapping byte replacements + preview diagnostics + semantic reanalysis state; apply preflights every hash and uses same-directory temporary replacement; rename follows canonical identity and rejects capture
import_rename: introducing as x on an unaliased import is not rename; existing alias x or its bound use can rename to y with scoped uses updated and export preserved; aliased import export token including its end offset rejects with import-export-rename; as and internal clause gaps select alias; no silent alias-creation fallback
import_alias_removal: rename an existing alias to its original exported spelling; remove the as clause and rewrite its bound uses, preserving comments and rejecting capture; use an ordinary non-empty name, not null or an empty string; explicit x as x is S2063
export_rename: initiating at exporting declaration updates selective import source tokens and unaliased uses by canonical identity; preserve explicit alias spellings and uses; remove alias clause if new export spelling equals it; import source tokens resolve canonically for navigation/references
format: compiler lossless tree; terrane fmt [--check] and LSP formatting; canonical parser-proven assignment/infix spacing, safe trailing whitespace, idempotence, comments/multiline/newline style and malformed-region preservation
lsp: shared snapshot IDs for diagnostics, semantic hover, definitions, references, rename, symbols and formatting; versioned workspace edits; negotiated UTF-8/UTF-16/UTF-32 boundary
vscode_server: install terrane-language-server on the extension host; empty terrane.server.path searches absolute PATH directories; explicit relative paths require a trusted single-folder workspace
reference: docs/tooling-schema.md
```

## COMPILER

Pipeline:

```text
manifest/source set
-> UTF-8 source files + stable file IDs/spans
-> lossless tokens/trivia/layout
-> lossless CST
-> compact semantic AST
-> namespace assembly/import resolution
-> names/types/callable contracts/ownership/control-flow
-> typed semantic IR
-> checked executable program (ordinary builds and test tiers)
-> Rust-oriented lowering IR
-> deterministic Rust + Cargo
-> rustc/Cargo
-> source-mapped diagnostics/artifacts
```

Contracts:

- `check`, `rust`, `build`, `run` share pipeline.
- `build --release` and `run --release` select Cargo's optimized release profile; development and release artifacts are cached separately.
- Parse recovery never promotes recovered invalid nodes to lowering.
- Diagnostic: stable code, primary source span, labels/notes/help; originating bytes including UTF-8.
- Optional compilation flags: `--lint-name-style` emits authored-only `S2018` warnings once in each declaration's defining file (not projected names or synthesized anonymous labels); `--lint-unused-functions` emits `W4005` for unreferenced authored top-level functions, excluding `main` and methods. Both are opt-in advisories. `--require-canonical-rust` fails with compiler defect `S9004` on noncanonical generated Rust or with source error `S1133` at invalid syntax in an authored Rust module. It does not reformat authored Rust. See manual `tool.diagnostics#opt-in-checks`.
- Generated output deterministic for compiler version, target, declared inputs.
- No universal boxed `Value` shortcut; finite dynamic alternatives use closed representations when sound.
- Direct native lowering only when Rust operation exactly matches complete Terrane semantics.
- Reflection exposes semantic descriptors, source/generated/native identities, compilation artifacts subject to profile.
- Development compilation explains lowering/cost/copies/COW/ref/move/foreign transitions.
- Cache keys include source set, compiler version, target, dependencies, import/modifier plans, build selections, relevant options.
- Conformance cases are implementation truth. Accepted compile cases compile generated crates; runtime changes execute; generated-Rust goldens reviewed.
- Source warnings do not fail `check`/`rust`/`build`/`run`; generated/compiler Rust warnings remain denied. Warning conformance files match code, source-relative span, severity, message, order, and multiplicity exactly.
- Binding and function usage is resolved by declaration identity. `W4001`: initialized local value is never read; suppressed for a name beginning with `_`. `W4002`: initial/later store cannot reach a read before definite replacement; conditional stores do not kill incoming values. Bare `_` creates no binding and receives neither warning. `W4006`: the first read of an underscore-prefixed retained binding reports that its intentionally-unused name is stale and suggests removing the leading underscore. Parameters and loop targets are excluded from `W4001`; parameter-name linting is deferred to an explicit policy. Lowering consumes warning-only locals so generated Rust stays warning-free. `W4003`: authored union arm repeats an earlier canonical semantic identity; lowering normalizes it away. `W4004`: namespace-wide import shadows, replaces, or is skipped for a different visible object. `W4005`: authored top-level function is never referenced.
- Namespace reads count regardless of declaration or file order; an import alone is not a read. Public library constants are exempt from `W4001`. Private bindings, locals and test declarations retain the usual checks. Package builds, test discovery and compiled test reports omit warnings located in source dependencies, not errors.
- Unreferenced authored functions are silent by default because they may be package surface, callbacks, or staged work. `--lint-unused-functions` opt-in reports `W4005` using resolved declaration identity.
- See `docs/compiler-plan.md` for milestone sequencing; do not infer implementation status from this design reference.

## DIAGNOSTIC HOTSPOTS

Must reject with source-oriented help:

```text
print render             -> adjacency is not invocation; suggest member attachment or `print; render`
count-1                   -> lexical attached digits-only suffix; suggest `count - 1`
a+ b                      -> undeclared left-attached/postfix operator
nested; other; value      -> inline nested call must be grouped; argument-line-root calls may use layout
for x=(call; a);...       -> calls in for clauses grouped
foo                       -> unresolved name when not imported or declared
value .member             -> invalid; whitespace before a member dot
list<string>              -> angle generic spelling invalid; canonical `list of string`
function f of T ...       -> source type parameters unsupported
===                       -> invalid; choose `==`, `is`, or `is a`
const                     -> invalid declaration word; use `constant`
```

## INVARIANT

Priority: these override examples/lowering sketches/plans. Condensed from full spec §41:

1. Everything semantic is object; representation can specialize invisibly.
2. Values are typed once context fixes them; dynamic != weak coercion; constraints optional/local/real. Numeric constants take destination/operand arithmetic, numeric destinations preserve the exact value or throw, and written coercion selects alternative object-driven policies.
3. Assignment value-semantic; COW allowed; `ref` shared identity; `move` ownership transfer.
4. One lookup view; imports bind ordinary names scoped to the containing block, function, or namespace.
5. Namespace segments `/`-separated, lowercase `[a-z]([a-z0-9]|-[a-z0-9])*`; `/` is both root anchor and separator, and is never an identifier character.
6. Compact operator-bearing names differ lexically from spaced operators.
7. `foo.bar` member; `.bar` object; `foo; bar` explicit argument; adjacency never call.
8. Compile-time structural slots never depend on same-spelled ordinary bindings.
9. Empty blocks legal; conventional control flow.
10. Public/dynamic permissive defaults; explicit private/protected/strict available.
11. Rust canonical; output deterministic/readable/source-mapped; name encoding injective.
12. Native/Rust/system/foreign dependencies share inspectable graph; foreign boundaries explicit.
13. Reflection/debugging/performance explanation compiler contracts.
14. Missing target capabilities diagnose; never silently weaken semantics.
15. Equality, identity, membership distinct.
16. Non-owning reference/shared owner/address/ABI contracts are distinct; never silently convert or weaken.
17. `void` no value; `opaque` hidden representation.
18. Derived reference provenance never widens.
19. Source/generated/native names independent.
20. Destruction is deterministic only for lexical ownership and acyclic final shared-owner release.
21. `int` exact arbitrary precision with adaptive promotion/normalization; fixed widths expose arithmetic bounds/overflow policy; numeric destination conversion is exact-or-throw.

## ANNOTATIONS

General declaration annotations and documentation metadata are implemented and verified in milestone **31.0**. Reference: `manual/reference/records/language/declarations/annotations.yaml`. This is typed immutable metadata, not executable decorators or the separately deferred `with` realization modifiers.

- Application syntax is `@[name; positional, named = value]`; the semicolon is required even with no arguments. Imported identities, schema, targets, and repeatability are checked.
- Targets are classes, functions/methods, parameters, and fields. Named local functions retain enclosing callable identities; interface/trait methods retain owner identities. Parameter annotations precede parameters inside the parameter list. Source order is retained without execution precedence.
- Values are immutable compile-time metadata: literals, immutable constants, canonical aggregates, and explicitly typed descriptor/kind slots. Descriptor slots accept canonical descriptors such as builtin `int`, `none`, and named functions; they do not admit arbitrary runtime values or calls. No I/O or user constructors execute.
- `@[doc; text]` starts at the first non-indentation position; the last non-space/tab character must be `]`. Earlier brackets and all other payload syntax are raw. Remove one optional ASCII space after `;`, preserve remaining payload.
- Multiline: `@[doc;` alone, `]` alone at opener indentation (trailing spaces/tabs allowed). Nonblank body lines require the exact opener indentation plus four ASCII spaces for a space-indented opener, or one tab for a tab-indented opener. An unindented opener accepts either prefix on each body line without setting the file's code indentation style. A `]` after a valid body prefix is payload. Strip only the structural prefix, retain other whitespace, and normalize internal line endings to LF. The compiler does not parse Markdown.
- A single doc attaches in a contiguous prefix of a documentable declaration, before, between, or after annotations. Untyped assignments cannot carry documentation, even when assigning a function. Blank lines outside the doc and intervening ordinary comments detach it; detached, duplicate, and ineligible docs diagnose. Lossless syntax retains bytes; metadata exposes normalized `documentation` and the half-open raw `documentation_span`.
- `DeclarationInterface` format 1 provides `to_json`/`from_json`, package identity, metadata fingerprint, referenced-file-ID-to-path `sources`, and declarations without source bodies. Public interfaces omit bundled roots and private descendants, and redact non-public or secret defaults. Fingerprints include byte spans so moved origins invalidate them. Runtime-only defaults have tagged `kind: "unsupported"`, not an absent value. Aliases/overrides do not copy metadata; compile-time use needs no runtime reflection storage.
- Applying an annotation does not activate a tool or rewrite its declaration. Explicit tool execution and generation are documented separately under `BUILD_TIME_TOOLS`.

Evidence: `crates/terrane-compiler/src/parser/documentation.rs`, `crates/terrane-compiler/tests/annotations.rs`, and the annotation conformance cases. Full-workspace results are revision-specific in `docs/published/scoreboards/tests/runs.yaml`.

## BUILD_TIME_TOOLS

Build-time tool execution is a tooling capability, not an annotation effect. Consumers can use declaration metadata, external files, or both. Only an explicitly configured consumer runs. Reference: `manual/reference/records/tooling/build-time-tools.yaml` (`tool.build-time-tools`), including illustrative ORM/model, template, codec, RPC, and other source-generation use cases.

- Configure trusted tools under `[consumers.<id>]` with exactly one of `command` (an existing executable) or `tool` (`owner/package::name`, selecting a resolved dependency's `[consumer-tools]` export), optional string-array `args` and optional declaration `interfaces`. Exports map tool names to package-relative executable manifests. Terrane builds host-native tools recursively and diagnoses actual build-action cycles.
- A `[consumer-tools.<name>]` table declares `path` and optional `selection`: `exact` (default, also path strings and direct commands), `class-graph`, `annotated` or `files`. The first two require non-empty canonical `declarations`. On the latter two, supplying `declarations` means exact selection instead of discovery or file-only generation. Exact requests omit `roots`.
- `class-graph` sends configured class `roots` in manifest order, directly declared methods and effective fields. Only fields add classes, through optional values, lists and map keys/values. Inheritance and method signatures are not traversal edges. Field and callable parameter `type_shape` and callable `result_shape` use canonical class identities.
- Automatic `annotated` selection sends one application-owned class marked with `root-annotation` in `roots`. Use `root` only here to select a marked canonical identity; never combine it with `declarations`. Branch results must contain a class and select further routers. Branch and member parameters, member results and selected annotation descriptors identify models. Roles combine: follow public instance fields of models even when also routers, stopping at `opaque-types`. A marked effective branch or member inherited from a base or trait diagnoses; declare and annotate it on the receiver. For a public method from a private dependency owner, `S2060` names only the receiver. Overrides do not inherit markers. Regenerate source-free interfaces missing required shape or effective method metadata, including links from private owners.
- JSON format 1 goes to stdin; stdout returns complete `generated_sources` (each `identity` with `source` and optional `cache_metadata`, or with `reuse: true` for an offer in `preparation.reusable_sources`) and all reported diagnostics with optional declaration spans. The request's `preparation` supplies `state_directory` and executable-content `tool_identity`; consumers own freshness policy and are consulted on every preparation, including unchanged source. Generated files persist under `.trn/generated/<consumer>/<identity>.trn`, with a compiler-owned `manifest.json` for verified reuse and no rewrite of identical content. Reported errors use `S2061`, while selection, protocol and process failures use `S2060`. Inputs/outputs/interfaces are capped at 16 MiB. Execution is synchronous, with no wall-clock timeout.
- Successful manifest-package consumer preparation removes obsolete generated `.trn` files, including outputs of removed consumers and consumers returning no source. Implicit single-file compilation does not reconcile a neighboring package's consumer inventory. Failed execution or response validation preserves the previous inventory; cleanup never follows links outside the generated-source tree.
- Validate the configured selection modes before declaration analysis or consumer execution. If every consumer uses `files` without selectors, generation receives empty declaration lists before analysis, so authored signatures may name generated types. Otherwise prepare authored declarations before running any consumer. Full-package checking, including test discovery, sees the generated source.
- Semantic editor snapshots share preparation with current source overlays when `allow_consumer_execution` is true (default false); the language server exposes initialization option `allowConsumerExecution`, supplied by workspace trust in VS Code. Untrusted packages with configured consumers retain syntax tooling but lack semantic analysis for the whole package, reporting `S2060` without running tools. Editor output uses inspectable immutable `.trn/editor-generated/<session>/<source-hash>/` files and never reconciles the build inventory; editor/build `state_directory` values are separate, but editors may read verified build outputs and consumers must account for overlay declarations in freshness checks. Each engine collects its unchanged generated files after their last snapshot closes or is evicted, and on normal shutdown; modified/untracked files and other sessions are preserved. Edit previews do not publish generated files. Semantic LSP requests reuse a prepared document for up to one second, then refresh on the next request even without a source-document edit; authored changes prepare immediately.
- CLI accepts standalone safe, synchronous, non-throwing, non-variadic commands returning `int` with immutable `string`/`int` parameters. Explicit `--summary`, including `''`, overrides annotation summary and declaration docs. Codec accepts public non-derived classes with canonical default constructors; supported fields include string, bool, integer, nullable scalar, defaults, constraints, and unknown-field rejection; static/private/secret fields are skipped. Codec namespaces derive from full canonical class identities so multiple class consumers coexist.
- LSP `allowConsumerExecution` defaults to `false`. `true` trusts the session; `"workspace"` restricts execution to resolved package manifests beneath the initial local workspace folders (or `rootUri` without a folder list). Later folder changes do not alter this grant. This setting is separate from the boolean query option `allow_consumer_execution`.
- Import the bundled protocol and cache helpers directly from `/core/build/consumer` and `/core/build/consumer/cache`; neither needs a manifest dependency. The reference CLI/codec generators remain Terrane packages under `tools/annotation-consumers/`. Conformance `native-tools` declarations build and stage them from source without prebuilt artifacts or a Python consumer runtime.

## OPEN

Validation/prototype points, not permission to invent semantics:

- zero-argument invocation shorthand beyond the required explicit `;` remains a possible future ergonomic study; current grammar requires `;`;
- map literal syntax;
- exact COW split policy;
- conversion-declaration coherence: conflicting declarations for one source/destination pair, and whether a declaration may be added for a type the author does not own;
- numeric arrival diagnostics: final spelling of the typed-value exact-arrival predicate (proposed `value.fits; Destination`), wording/severity of the typed false-`is a` and lossy constant-division lints, stable `T00xx` codes for contextual-constant rejections, and whether `integer-conversion-overflow` keeps its name now that it covers every exact-or-throw arrival failure;
- dynamic finite-union representation;
- reference representation thresholds after source validation (borrow/stable handle for non-owning `ref`; Rc/Arc/custom owner for owning `shared ref`);
- public-by-default API lint/strict policy;
- reflection artifact embedding policy;
- importer composition/evaluation ergonomics.

## DEFERRED

Not version-one; no private incompatible syntax:

- core constructs supplied/replaced as scoped objects (including `function`); version one keeps core constructs structural;
- compact map literals;
- stateful hot-code replacement;
- arbitrary C++ ABI integration;
- multimethod/generic-function dispatch;
- foreign-runtime adapters;
- `when build` compile-time selection; its settled design is documented under future compiler internals and scheduled for Milestone 32;
- open package-supplied `with` decorative modifiers; version one defers custom declaration modifiers, while its settled design is documented under future compiler internals.

## AUTHORING CHECKLIST

Before writing Terrane:

1. Determine implemented subset from conformance cases, not this design.
2. Declare namespace segments with `/` separators, lowercase only; never whitespace tiers.
3. Import explicitly; `as` renames. Imports bind ordinary names directly.
4. Preserve compact punctuated identifiers; put spaces around infix operators.
5. Use `;` for every call, including zero args.
6. Prefer one call per statement when statements are independent. Use chain or argument layout for expressions that genuinely compose calls; avoid needless nesting and use named intermediates when their values are ordinary and storable.
6. Parenthesize nested calls written inline and calls in three-clause `for` clauses; a nested call at the root of an indented argument line is the layout exception.
7. Use indentation; empty block is legal.
8. Write type after name; use `T|none`; canonical constructors use `of`.
9. Let a single numeric destination perform its exact-or-throw conversion; write `coerce` or a rounding member when selecting a different policy. Never assume foreign conversion.
10. Choose value assignment vs `ref` vs `move` deliberately.
11. Use `constant`, not `const`; distinguish `void`/`opaque`.
12. Do not use Rust angle-bracket generic syntax, `===`, adjacency calls, or implicit object imports.

## MAINTENANCE CHECKLIST

When full spec changes:

1. Update affected keyed section(s) here in same work unit.
2. Update `Retrieval map` if a topic/key moved or was added.
3. Keep `INVARIANT` synchronized with full spec §41.
4. Keep `OPEN` synchronized with §40 and `DEFERRED` with §42.
5. Keep grammar/call precedence synchronized with §34.
6. Keep diagnostic hotspots synchronized with normative diagnostics/acceptance tests.
7. Never promote planned behavior to implemented; conformance remains implementation truth.
8. Search this file for superseded terms/decisions after editing.
9. Treat a forced fallback to the full spec as a retrieval defect when the answer can be captured compactly: repair the smallest relevant key/rule in the same work unit.
10. Keep size bounded: prefer replacing vague text, deduplicating, or adding a precise pointer over accumulating explanatory prose.
