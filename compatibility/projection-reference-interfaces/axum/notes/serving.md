# Serve a router, then await it

Read the [0.8.9 serving implementation](https://docs.rs/axum/0.8.9/src/axum/serve/mod.rs.html), [listener contract](https://docs.rs/axum/0.8.9/src/axum/serve/listener.rs.html) and [crate-root re-export](https://docs.rs/axum/0.8.9/src/axum/lib.rs.html) together. The two public `serve` paths are the **same** operation. This slice is enabled by `tokio` and at least one of `http1`/`http2`. No HTTP-server package helper belongs in this interface.

| Operation | Expected caller-visible contract |
|---|---|
| `serve(listener, make_service)` | Move both values into a `serve::Serve<L,M,S>`. No bind, I/O, spawn or synchronous failure. Infer `S` from the make-service response. A plain ready router and its connect-info make-service are both legitimate, not the only admissible services. |
| `local_addr()` on either server | Read the listener's address without consuming or starting the server. The owned result is `L::Addr`, not always a TCP address; the native `io::Error` can escape. `dependency-error` denotes the generic native error channel in this review profile. |
| `with_graceful_shutdown(signal)` | Consume `Serve` and an owned future, not a callback which the projector may invoke eagerly. Return `WithGracefulShutdown`. `F: Future<Output=()> + Send + 'static`. Preparing shutdown does not start serving. |
| `await` on either server value | Consume via the applicable `IntoFuture` implementation, **not** an implementation of `Future` on the server itself. Result is `io::Result<()>`: unit success and the native error channel at await, not at construction. Plain serving normally runs indefinitely; graceful serving completes after the signal and connection drain. |

The declaration text and the obligations below form **one contract**. A bare generic in `expected.trn` is not permission to accept every instantiation. In particular, construction and await have different evidence requirements:

- Construction: `L: Listener`; for **every** `'a`, `M: Service<IncomingStream<'a,L>, Error=Infallible, Response=S>`; `S: Service<Request, Response=Response, Error=Infallible> + Clone + Send + 'static` and `S::Future: Send`. The stream lifetime belongs to the invocation, not to the caller or the returned server.
- Await additionally requires `L::Addr: Debug`, `M: Send + 'static`, and for every `'a`, `<M as Service<IncomingStream<'a,L>>>::Future: Send`. Graceful await also requires the signal bound. Never mark the generic server unconditionally awaitable, and never require all await bounds merely to obtain `local_addr()`.
- `Listener` itself is `Send + 'static`, its `Io` is `AsyncRead + AsyncWrite + Unpin + Send + 'static`, and its `Addr` is `Send`. Tokio TCP is the positive witness; the upstream Linux Unix listener has a *different* address type. This partial descriptor is not a contract for implementing new native listeners in Terrane. In particular `accept(&mut self)` and its borrowed future are unreviewed, not declared absent.

**Intentionally excluded:** private server fields, an invented public constructor for either server, and the private boxed `ServeFuture` implementation type. Excluding that type does not exclude `await`. No synthetic `run()`, `start()` or shutdown helper. Custom listener implementation, streams as storable values, middleware, extractors, WebSockets and the wider crate are not decided by this slice.

The usage witnesses use real `/deps` paths and describe intended behavior, not passing compiler tests. The accept witness is expected to *check*, not terminate as a test. The reject witness changes only router readiness: `Router<S>` still missing `S` cannot serve a request just because `Router<()>` can.
