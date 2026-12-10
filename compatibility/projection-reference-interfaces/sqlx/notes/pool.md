# Pool lifecycle and checkout

[Expected declarations](../expected.trn). Public route `sqlx::Pool` → `sqlx_core::pool::Pool<DB>` ([re-export](https://docs.rs/crate/sqlx/0.9.0/source/src/lib.rs), [inherent methods](https://docs.rs/crate/sqlx-core/0.9.0/source/src/pool/mod.rs)). Each member here maps to the inherent Rust method of the same name, not a method on the `Acquire` trait. `Database` denotes the native bound, not permission to supply an arbitrary Terrane lookalike. The pool is a native handle; copying a handle, where allowed, shares the pool rather than duplicating its connections.

| Native selection | Expected Terrane behavior |
|---|---|
| `Pool::<DB>::connect(url: &str)` | Associated, async and fallible. Uses default pool options, validates the URL and opens a connection before success. The returned pool does not borrow the URL. |
| `Pool::<DB>::connect_lazy(url: &str)` | Associated and synchronous, but still fallible: the URL has to parse. Success does not establish reachability or authenticate to a server. |
| `size(&self) -> u32` | Read the connection count, **including idle connections**, as `uint32`. |
| `num_idle(&self) -> usize` | Read the idle count as `int`, not another spelling of `size`. No consistency between separate observations is promised. |
| `is_closed(&self) -> bool` | Observe whether closure has been initiated, not whether every outstanding lease has returned. |
| `try_acquire(&self) -> Option<PoolConnection<DB>>` | Synchronous, no wait. `none` means no immediately obtainable lease; it does not identify the pool as closed. A waiting task can prevent checkout even when a connection is idle. |
| `acquire(&self) -> impl Future<Output = Result<PoolConnection<DB>, Error>> + 'static` | Await for an owned lease or throw the native SQLx error. Not an optional result. The native future owns a shared pool handle; the lease is not borrowed from the caller’s pool variable. |
| `begin(&self)` | Await an owned [transaction](transaction.md) backed by a checked-out lease (`Transaction<'static, DB>`), or throw `Error`. Its lifetime is not tied to the caller’s pool handle. |
| `try_begin(&self)` | Await `Transaction` or `none`, or throw `Error`. Checkout itself does not queue: no immediately available lease gives `none`. If checkout succeeds, *starting* the transaction still takes asynchronous database work and can fail. |
| `close(&self)` | Permit `await pool.close;` with no success payload or SQLx error. Does not consume the pool. Graceful completion can wait for outstanding leases; waiting while holding the last unreleased lease can prevent completion. |

**Shutdown timing matters.** In the pinned [`PoolInner::close`](https://docs.rs/crate/sqlx-core/0.9.0/source/src/pool/inner.rs), the Rust call marks the shared pool closed *before* returning the future. Polling that future drains it. The declaration above specifies the immediately awaited use, **not** permission to store or return an inert Terrane task that delays marking the pool closed. Exclude that use unless construction preserves native timing and the borrow. Closing one lease, polling pool shutdown to completion, and dropping one pool handle are three different operations.

**Exclude:** a public `PoolInner`, access to the private inner `Arc`, construction from that field, or a named class for `acquire`’s anonymous future. **Unreviewed:** typed connect options, `close_event`, custom transaction-start statements, remaining inherent and trait operations, and the inventory of driver aliases.

[Checkout witness](../uses/accept/checkout.trn) uses one concrete native database to close the generic, not a driver-specific copy of this interface.

[Pool setup witness](../uses/accept/pool-setup.trn) distinguishes an async eager connection from synchronous lazy construction. Its URL is ordinary runtime text; unlike SQL statement text, it does not require `SqlSafeStr`.
