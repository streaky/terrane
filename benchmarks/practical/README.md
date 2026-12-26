# Practical benchmarks

Real-world-shaped workloads, using the same declarative adapters, correctness gates, execution measurements, and reports as `sci-maths`. The shared implementation lives in `../runner.py`; run it through a suite's `run.py` entrypoint.

## HTTP/1 workload

| Problem | Transport | Terrane | Go reference | Rust reference | C control |
|---|---|---|---|---|---|
| `http1-server` | HTTP/1.1, cleartext loopback TCP | Standalone core TCP/JSON implementation | fasthttp server, standard HTTP client | Axum server, Hyper client | libevent server and clients, yyjson |

For size `N`, a process starts its own server, launches concurrent client requests for `i = 1..N`, POSTs JSON `{"value":i}` to `/api`, decodes the returned decimal integer, and prints the sum `N*(N+1)/2`. Correctness uses 10 requests (55); performance uses 1,000 (500500).

The [C control](problems/http1-server/c/main.c) was written for this suite. A single libevent loop drives both the server and the clients. It queues all `N` POSTs on separate connections before waiting for replies. The handler uses yyjson to read an unsigned integer from the request object and returns decimal text. Each client parses its reply, checks the HTTP status and value, and contributes the decoded integer to the sum. Like Terrane, C closes each connection after one exchange and does not retry failed requests.

The Terrane implementation is authored entirely in Terrane: no `packages/http-server`, template engine, projected HTTP framework, Rust escape hatch, or authored Rust adapter. It uses core asynchronous TCP and `decode-typed-json` into a `document-decodable` payload with a `uint64` value, performing real JSON parsing and exact range checking. Unknown fields are ignored, as in the reference decoders. Typed core decoding borrows the parsed tree without canonical reserialization or subtree cloning. A flat accept loop spawns handlers into a typed structured task group; clients likewise use one group instead of recursive fork/join. Both groups drain and join every child. The threaded executor permits transferable work across runtime workers, core write-all handles partial writes, and owned read buffers accumulate fragmented input without reallocating receive storage. Omitted operation options install no cancellation token or timer.

Reusable buffer metadata is queried through the core `capacity;` and `completed;` accessors after ownership transfers; it is not cached in source-visible fields.

The Terrane source uses grouped imports, indented call/chain layout, and double-quoted
interpolation for JSON and HTTP messages. Doubled braces delimit literal JSON braces;
double quotes retain the required CRLF escapes. Refresh both lowered Rust receipts with
`lower` after compiler changes, and run `check` before interpreting new measurements.
See [Published evidence](#published-evidence) for the comparison including C.

The reader takes a declaration-directed `ref tcp-stream` from a local owner, rather
than borrowing an inline field of an async receiver across suspension. Callers retain
the stream for writing and explicit close; no shared connection wrapper is needed.

## Run it

Requires Python 3.11+, Go 1.25+, and the repository-selected Rust toolchain. The Terrane adapter builds the repository compiler automatically. First builds need network access for the pinned reference dependencies; Go sums and Cargo locks are checked in.

The C lane needs a C17 compiler available as `cc` with link-time optimization, plus the development headers and libraries for libevent 2.1 and yyjson on the compiler's search path. Reports record the compiler and both system library versions via `cc --version` and `pkg-config`. Allow at least 2,048 open file descriptors for the 1,000-request burst: the same process holds both ends of the connections.

The C control stops on libevent warnings and errors. In particular, if accepting a connection fails with `Too many open files`, raise the soft descriptor limit before measuring again. Retrying those accepts can change the timing even when the checksum is correct.

From the repository root:

```console
python3 benchmarks/practical/run.py list
python3 benchmarks/practical/run.py check
python3 benchmarks/practical/run.py --lane c check
python3 benchmarks/practical/run.py lower
python3 benchmarks/practical/run.py benchmark --runs 7 --warmups 2 \
  --output benchmarks/practical/results/local.json
python3 benchmarks/practical/run.py report
python3 benchmarks/practical/run.py --group http1 --lane terrane check
python3 benchmarks/practical/run.py --problem http1-server report
```

Selectors precede the command and can be repeated. `lower` writes inspectable Terrane application and support Rust beside its source. `report` produces Markdown and complete JSON records, including correctness, preparation, warm-ups, and measured runs. Defaults are two warm-ups and seven measured executions. Setup is limited to 600 seconds; each execution to 60 seconds. Reference retry loops are bounded externally by that process timeout.

Build/setup is outside execution timing. Each measurement includes process startup, server startup, request construction, networking, JSON work, response decoding, checksum accumulation, and process exit. Rust and generated Terrane programs use release optimization level 3, fat LTO, and one codegen unit. Go uses its standard optimized build. C uses `-O3 -flto` and links the system libraries. `--cold-builds` clears only adapter-declared suite-local build caches and reports preparation separately; it does not promise to clear external compiler caches.

Memory is measured with the existing delegated cgroup-v2 accounting, not a misleading RSS fallback. If delegation is unavailable, the runner leaves memory unavailable and prints a command to retry under a delegated systemd user scope.

## Interpretation

These compare complete implementations, not just handler throughput or isolated language overhead. C runs both ends on one event loop; the other lanes use multithreaded runtimes. All lanes use HTTP/1.1 over cleartext loopback TCP, but framework, connection pooling, scheduling, and startup policies differ.

Results are sorted by median wall time. `Rounds won` counts measured rounds in which a lane had the lowest unrounded wall time, with exact ties credited to each tied lane. Cases run in sequence, not simultaneously.

The minimal Terrane HTTP/1 implementation uses one request per connection and sends `Connection: close`. It handles partial writes and fragmented ASCII benchmark messages using bounded Content-Length framing, verifies the request/status line, performs actual JSON parsing, and checks every returned value. It is not a general HTTP server: no chunked encoding, keep-alive, pipelining, arbitrary Unicode streaming bodies, or general routing. The upstream clients retain their connection-pooling and retry behavior. All lanes bind OS-selected ephemeral loopback ports before launching clients; this removes the upstream randomized-port collision race without changing request work.

All four implementations explicitly select listener backlog 1024 for the default 1,000-request burst; the core default is automatic (`-1`): Linux reads `somaxconn` on each bind, while other targets or unavailable/invalid Linux settings fall back to 128. A smaller admission queue can overflow during that burst and introduce TCP retransmission delays. This explicit benchmark configuration is not a runtime optimization or a change to request concurrency or connection reuse. Go and C update their existing listeners through `listen` before starting clients; Rust gives Hyper a Tokio listener created with the explicit capacity. Go and Rust retain their pooling/retry policies, so matching backlog, HTTP/1, and request count does not imply identical connection lifecycles. The explicit-backlog setup is verified on Linux and remains subject to operating-system limits.

Before backlog alignment, Go inherited a backlog of 4096 from the measurement host's Linux `somaxconn` setting rather than choosing it explicitly in the snippet. Rust and Terrane initially used 128. The larger queue could give Go a burst-admission advantage in earlier comparisons, independently of language or handler performance. Setting all three to 1024 removes that configuration difference; the experiments did not establish that 4096 itself was faster than 1024.

Use the default repetitions and a controlled host for performance conclusions. A one-run report is a smoke check, not evidence that one language is inherently faster.

Shared runner regression checks: `python3 -m unittest discover -s benchmarks/tests -v`.

## Published evidence

The [2026-12-26 comparison](reports/added-c-2026-12-26.md) covers C, Terrane, Rust,
and Go. All four returned `500500` for 1,000 requests with zero warnings.
The [raw measurements](reports/added-c-2026-12-26.json) include seven timed runs
per lane after two warm-ups, with cgroup peak memory recorded for every run.

## Cancellation waiter investigation

The 2026-11-18 runtime change replaces a shared cancellation-waker vector with
future-owned Tokio notification registrations and retains the sticky request flag.
Pending waiters update or unlink their own registration; repeated polling no longer
linearly searches every registered task. Ready-result precedence, finalizer
shielding, deadlines, and the yields around source `await` remain unchanged.

The [archived paired release comparison](reports/cancellation-waiters-paired-2026-11-18.json)
at 1,000 requests measured medians of 75.07 ms before
and 72.45 ms after the change (two warm-ups and seven measured runs per executable,
alternating order, normalized `argv[0]`). All checksums were 500500. The 3.5%
elapsed-time reduction is small relative to the observed run-to-run spread, so it
is not evidence of a stable speedup on other hosts or workloads.

Supplementary, unarchived local CPU captures (six per version) found 47 of 245
pre-change samples in cancellation
polling, including 16 in `will_wake`. The post-change captures contained 200 samples
and no `will_wake` path; one sample had a named Tokio notification frame. Changed
inlining/attribution prevents treating those counts as a precise before/after
cancellation-cost percentage. Profiles use ThinLTO, unlike release's fat LTO.

The three-lane run, which predates the C control, is
[`cancellation-waiters-2026-11-18.md`](reports/cancellation-waiters-2026-11-18.md),
with adjacent raw JSON. It passed correctness with zero warnings and recorded
cgroup peak memory. The paired comparison's individual timings, checksums, launch
layout, and lane order are archived in the linked JSON. The CPU profiles are not
published with this report: their sample counts are local observations rather
than independently reviewable archived evidence.

## Upstream attribution

The Go and Rust references come from [hanabi1224/Programming-Language-Benchmarks](https://github.com/hanabi1224/Programming-Language-Benchmarks), under its MIT license. Each imported implementation includes the upstream copyright/license notice and a source URL pinned to its source commit.

| Reference | Pinned upstream source |
|---|---|
| HTTP/1 Go | [`2.go` at `71e9eb58`](https://github.com/hanabi1224/Programming-Language-Benchmarks/blob/71e9eb58cdbd6b3cb8568b1a135e0d75209ca318/bench/algorithm/http-server/2.go) |
| HTTP/1 Rust | [`1.rs` at `6aead359`](https://github.com/hanabi1224/Programming-Language-Benchmarks/blob/6aead3598958a3b310dc7ed3d33cc33c6f27382e/bench/algorithm/http-server/1.rs) |

Local adaptations are recorded in source headers: both references bind OS-assigned ports before starting clients instead of guessing a random free port and explicitly select backlog 1024; Go closes response bodies and targets `/api` instead of `/`. Rust retains the supplied HTTP algorithm and legacy framework APIs, with pinned dependencies. Random-number dependencies used solely for port selection are removed. The reference workload, concurrent requests, protocol, and checksum remain intact.
