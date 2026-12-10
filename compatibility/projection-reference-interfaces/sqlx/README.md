# SQLx: expected Terrane interface

This handwritten reference follows a SQLx operation from pool configuration through checkout, transactions, query execution, row decoding and shutdown. It is one package surface, not one binding per driver. The declarations preserve native SQLx names, results, errors and ownership in Terrane; they do not provide a new database library or claim agreement with the current projector.

| Reviewed area | Declarations and decisions |
|---|---|
| Configuring and opening a pool, checking out a lease, and shutting down | [PoolOptions](expected/pool-options.md), [Pool](expected/pool.md), [PoolConnection](expected/pool-connection.md) |
| Starting a transaction, committing or rolling it back | [Pool](expected/pool.md), [Transaction](expected/transaction.md) |
| Binding a query, executing a command, fetching one, optional or all rows | [Query](expected/query.md), [driver-specific query results](expected/query-result.md) |
| Reading a row | [Row](expected/row.md) |
| Inspecting native database errors without losing their lender | [Error and DatabaseError](expected/error.md) |

The `.trn` declarations are interface notation, not authored implementation files. Bodies are deliberately absent. A name in a parameter or bound identifies a native dependency of that declaration; it does not approve the entire referenced type’s API or authorize implementing a native trait in Terrane. Read each declaration with its companion contract, especially for native associated types, lifetime relationships and conditional uses. The snippets under `uses/` describe expected behavior against that interface. They are not build targets for the present compiler. Items outside the stated review decisions are **unreviewed**, not automatically excluded.

The handwritten declarations and their SQLx imports use `/projection/expected/sqlx`. The companion notes and usage witnesses name the public `/deps/sqlx` API. A generated comparison snapshot should use `/projection/actual/sqlx` **after** normal resolution, preserving every submodule and native identity. For example, the lease belongs under `sqlx/pool` on both sides; neither comparison namespace is a substitute for the real package.

## Pinned subject

[Resolver input](subject.toml) and [exact Cargo-format lock](terrane-dependencies.lock): crates.io `sqlx = 0.9.0`, default features disabled; `runtime-tokio`, `sqlite`, `postgres`, `mysql`, `tls-rustls-ring-native-roots` enabled together. SQLx is the sole direct dependency; internal definitions are identified through its public re-exports, not through invented `/deps/sqlx-core` imports. The native source is the published registry tarball at the checksum in the lock. Pin source and comparison to Linux `x86_64-unknown-linux-gnu`, stable Rust 1.100.0 and projection Rustdoc nightly-2026-10-02. Intended comparison: full (not editor demand-filtered) projection, enforced containment, no local patches or custom bindings. A future comparison should identify the Terrane revision it actually used.

To verify the dependency pin without invoking the projector, copy `subject.toml` as `Cargo.toml` and `terrane-dependencies.lock` as `Cargo.lock` into an empty temporary directory, supply an empty `src/lib.rs` to give the resolver a target, and run `cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-unknown-linux-gnu` there with the pinned toolchain and cached dependencies. No database or credentials are part of this reference.
