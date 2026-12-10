# Prepared-query execution results

[query-result.trn](query-result.trn) records the association on native `/deps/sqlx::Database` (`sqlx::Database`, defined in `sqlx-core/src/database.rs:72–104`, re-exported in `sqlx/src/lib.rs:18`). `QueryResult` is an ordinary associated type, not a separate SQLx trait. Its native bound is `'static + Sized + Send + Sync + Default + Extend<Self::QueryResult>`. `Arguments` and `Row` are listed to support [Query](query.md); they respectively satisfy `Arguments<Database = Self>` and `Row<Database = Self>`. This is a partial declaration; the other `Database` members are unreviewed here.

The `DB.QueryResult` returned by `Query.execute` resolves to the exact concrete result below, not a wrapper, common interface, or `uint64`. The default native `Executor::execute` collects query results, not rows (`sqlx-core/src/executor.rs:56–85`); the pinned results implement `Extend` by summing affected counts. On each concrete type the inherent `rows_affected(&self) -> u64` takes a shared borrow and returns a `uint64` by value. It does not consume or mutate the result, borrow the executor, or throw.

| Database identity | Desired Terrane result path | Native source and accessor |
| --- | --- | --- |
| `/deps/sqlx::Postgres` | `/deps/sqlx/postgres::PgQueryResult` | `sqlx::postgres::PgQueryResult`; `sqlx-postgres/src/database.rs:14–21`, `src/query_result.rs:3–20`, re-export in `src/lib.rs:60` |
| `/deps/sqlx::MySql` | `/deps/sqlx/mysql::MySqlQueryResult` | `sqlx::mysql::MySqlQueryResult`; `sqlx-mysql/src/database.rs:12–19`, `src/query_result.rs:3–26`, re-export in `src/lib.rs:46` |
| `/deps/sqlx::Sqlite` | `/deps/sqlx/sqlite::SqliteQueryResult` | `sqlx::sqlite::SqliteQueryResult`; `sqlx-sqlite/src/database.rs:13–20`, `src/query_result.rs:3–26`, re-export in `src/lib.rs:91` |

The SQLx facade exposes the driver modules through `sqlx/src/lib.rs:47–66`. In [query-execute.trn](../uses/accept/query-execute.trn), each written query type selects the driver's own arguments (`sqlx-{postgres,mysql,sqlite}/src/database.rs:30,28,29` and `src/lib.rs:50,81;40,67;77,150`, respectively). Each awaited result has the concrete type declared above before the accessor is called. With an existing plain `projection_witness` table and permission to delete, the predicate matches no rows and a successful call returns a result with count zero. The witness assumes that table; it does not require a table-creation or connection-opening API.

**Exclude** implicit count extraction or result-type erasure, and do not expose `rows_affected` on an arbitrary `DB.QueryResult` based only on `DB: Database`: the native bound contains no such member. Driver-specific metadata accessors, fields, constructors, conversions, and the public projection of the Rust collection traits used to aggregate results are unreviewed.
