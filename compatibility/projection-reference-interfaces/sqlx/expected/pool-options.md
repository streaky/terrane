# Configuring a pool

[`sqlx::pool::PoolOptions<DB>`](https://docs.rs/crate/sqlx-core/0.9.0/source/src/pool/options.rs) is defined in `sqlx_core::pool::options`, exported by `sqlx_core::pool`, and reaches application code at `/deps/sqlx/pool` via `sqlx`’s public `pool` module. The [declarations](pool-options.trn) describe inherent members and preserve the selected `DB` through setup, not a new Terrane configuration object.

- `new()` constructs default options. `max_connections(self, u32)` and `min_connections(self, u32)` consume and return the options. Their names are **not** mutable properties. `get_max_connections(&self)` and `get_min_connections(&self)` observe the configured values without moving the builder. Do not normalize the two numbers in the binding: SQLx distinguishes a configured minimum from the effective minimum it maintains.
- `connect(self, &str)` consumes the configuration. On success setup has obtained a connection; parsing or connecting may fail with the native `Error`. `connect_lazy(self, &str)` also consumes it, but returns synchronously after configuration, not proof of a working connection. A nonzero minimum can start background connection work. Neither pool result borrows the URL or the old builder.
- **Exclude** a constructor that exposes private configuration fields or an overload that silently clones options so a moved local can be reused. The native type being cloneable does not make a consuming call into a mutating call. **Unreviewed:** timeout, callback, logging, parent-pool and driver-specific connection options.

[Accept: create a configured pool and await shutdown](../uses/accept/pool-setup.trn). [Reject: read the moved builder instead of the returned one](../uses/reject/moved-pool-options.trn).
