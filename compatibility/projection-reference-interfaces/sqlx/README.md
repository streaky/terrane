# SQLx: expected and actual Terrane interfaces

This handwritten reference follows a SQLx operation from pool configuration through checkout, transactions, query execution, row decoding and shutdown. It is one package surface, not one binding per driver. The declarations preserve native SQLx names, results, errors and ownership in Terrane; they do not provide a new database library or claim agreement with the current projector.

Compare [expected.trn](expected.trn), the handwritten contract for the reviewed surface, with [actual.trn](actual.trn), the full generated SQLx snapshot. Both belong in version control. Review changes to the generated file when the projector or the pin changes; do not refresh the handwritten file to silence a diff.

| Reviewed area | Declarations and decisions |
|---|---|
| Configuring and opening a pool, checking out a lease, and shutting down | [PoolOptions](notes/pool-options.md), [Pool](notes/pool.md), [PoolConnection](notes/pool-connection.md) |
| Starting a transaction, committing or rolling it back | [Pool](notes/pool.md), [Transaction](notes/transaction.md) |
| Binding a query, executing a command, fetching one, optional or all rows | [Query](notes/query.md), [driver-specific query results](notes/query-result.md) |
| Reading a row | [Row](notes/row.md) |
| Inspecting native database errors without losing their lender | [Error and DatabaseError](notes/error.md) |

The `.trn` declarations are interface notation, not authored implementation files. Bodies are deliberately absent. A name in a parameter or bound identifies a native dependency of that declaration; it does not approve the entire referenced type’s API or authorize implementing a native trait in Terrane. Read each declaration with its companion contract, especially for native associated types, lifetime relationships and conditional uses. The snippets under `uses/` describe expected behavior against that interface. They are not build targets for the present compiler. Items outside the stated review decisions are **unreviewed**, not automatically excluded.

The handwritten declarations and their SQLx imports use `/projection/expected/sqlx`. The companion notes and usage witnesses name the public `/deps/sqlx` API. A generated comparison snapshot should use `/projection/actual/sqlx` **after** normal resolution, preserving every submodule and native identity. For example, the lease belongs under `sqlx/pool` on both sides; neither comparison namespace is a substitute for the real package.

## Generate the actual surface

From the repository root, run `python3 tools/export-projection-reference.py sqlx`. Use `--terrane /path/to/terrane` to select a specific compiler build. Use the pinned Linux toolchains and have the locked Cargo dependencies available offline.

The command writes this package’s `actual.trn` only after normal full projection succeeds. Capture-specific metadata stays under `target/projection-reference-interfaces/sqlx/`: see `provenance.json` for hashes and `package/.trn/terrane-projection.generated.trn` for the original inventory. Neither the handwritten declarations nor the usage witnesses are inputs. A failed run leaves the previous snapshot in place.

Read the two files by namespace, ignoring only the `expected` versus `actual` prefix. An actual-only declaration is **unreviewed** unless the notes explicitly exclude it. A displayed declaration is not proof that a call lowers successfully: use the witnesses for ownership, lifetime and error behavior.

## Pinned subject

[Resolver input](subject.toml) and [exact Cargo-format lock](terrane-dependencies.lock): crates.io `sqlx = 0.9.0`, default features disabled; `runtime-tokio`, `sqlite`, `postgres`, `mysql`, `tls-rustls-ring-native-roots` enabled together. SQLx is the sole direct dependency; internal definitions are identified through its public re-exports, not through invented `/deps/sqlx-core` imports. The native source is the published registry tarball at the checksum in the lock. Pin source and comparison to Linux `x86_64-unknown-linux-gnu`, stable Rust 1.100.0 and projection Rustdoc nightly-2026-10-02. Intended comparison: full (not editor demand-filtered) projection, enforced containment, no local patches or custom bindings. A future comparison should identify the Terrane revision it actually used.

To verify the dependency pin without invoking the projector, copy `subject.toml` as `Cargo.toml` and `terrane-dependencies.lock` as `Cargo.lock` into an empty temporary directory, supply an empty `src/lib.rs` to give the resolver a target, and run `cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-unknown-linux-gnu` there with the pinned toolchain and cached dependencies. No database or credentials are part of this reference.
