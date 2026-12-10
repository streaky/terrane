# A checked-out connection is an owned lease

[Expected declarations](pool-connection.trn). Public `sqlx::pool::PoolConnection` is re-exported by [`sqlx_core::pool`](https://docs.rs/crate/sqlx-core/0.9.0/source/src/pool/mod.rs); the definition, inherent methods and destructor are in [`pool/connection.rs`](https://docs.rs/crate/sqlx-core/0.9.0/source/src/pool/connection.rs). Preserve `DB` from the originating `Pool<DB>`. Do not replace the lease with a raw connection: pool accounting and destruction are part of the value’s meaning.

- **Expose `close_on_drop(&mut self)`** as a mutable, non-consuming operation. It changes what dropping *this* lease will do; it does not itself await a close or consume the handle.
- **Expose `close(self)`** as consuming and asynchronous. Its success value is empty and the error is `sqlx::Error`; the pool retains its permit for the duration of native close. This is not `Pool::close`. A second close on the same lease must be rejected at the second use, not reported at runtime.
- **Exclude** a callable `Drop::drop`, a synthetic public field constructor and direct access to the private `live`, `pool`, and `close_on_drop` fields. The same-named public *method* `close_on_drop` is intentional. Normal destruction retains SQLx’s own return-to-pool or close-on-drop behavior; it must not be implemented as an implicitly awaited `close`.
- **Unreviewed:** explicit detach/leak, raw-connection views, transaction operations, and the rest of the member inventory. Non-copying ownership is required for the reviewed lease; it does not imply all uses need an exclusive borrow.

[Accept: close an acquired lease](../uses/accept/checkout.trn). [Reject: close the same lease twice](../uses/reject/closed-lease.trn).
