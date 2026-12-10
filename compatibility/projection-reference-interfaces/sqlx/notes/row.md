# Checked row reads

[Row declaration](../expected.trn). This slice reviews named text reads on the three enabled drivers, not every way to index, inspect, or decode a row. Source references below are to the 0.9.0 packages.

## Expose

- **`/deps/sqlx::Row`, as a native bound.** The public name is `sqlx::Row` (`sqlx/src/lib.rs:32`), not the convenience re-export `sqlx::prelude::Row` (`:173`). The defining trait is `sqlx_core::row::Row` (`sqlx-core/src/row.rs:15–16`): `Unpin + Send + Sync + 'static`, with `Self::Database: Database<Row = Self>`. The reverse equality comes from `Database::Row: Row<Database = Self>` (`sqlx-core/src/database.rs:72–79`). In `R implements Row`, `R` retains its exact native identity and database; the associated slot is not independently selected by Terrane source. The declaration's `interface` notation describes the bound and its projected member, not permission for a Terrane class to implement `Row`, or a conversion to an erased `Row` value. Satisfying the bound requires a proven native implementation, not a same-shaped source method.
- **`Row.try_get`, with the native spelling and a shared receiver.** The member denotes `sqlx::Row::try_get`, defined by `sqlx_core::row::Row::try_get` (`sqlx-core/src/row.rs:112–134`). Native signature: `fn try_get<'r, T, I>(&'r self, index: I) -> Result<T, Error>` with `I: ColumnIndex<Self>` and `T: Decode<'r, Self::Database> + Type<Self::Database>`. In this slice, `index string` selects native `I = &str` for name lookup. The column-name loan is only needed during the call. Keep the proofs for the selected `I`, `T`, receiver, and database together; a decode for one database is not evidence for another. The public bound routes are `sqlx::ColumnIndex`, `sqlx::Type`, and `sqlx::Decode` (`sqlx/src/lib.rs:15,37,145–154`); their definitions are `sqlx_core::column::ColumnIndex` (`sqlx-core/src/column.rs:97–104`), `sqlx_core::types::Type` (`sqlx-core/src/types/mod.rs:211–233`), and `sqlx_core::decode::Decode` (`sqlx-core/src/decode.rs:65–68`).

`T` in the reference denotes the complete selected result mode, not an unconstrained owned source type parameter. The immediate written destination or return type distinguishes the two reviewed instantiations; an untyped result does not silently pick one:

| Terrane result | Native `T` | Contract |
| --- | --- | --- |
| `string` | `String` | Return the owned decode. The result can leave the row's scope; reading does not consume or clone the row. |
| `ref string` | `&'r str` | Return read-only text borrowed from the row, not from the name argument and not from a temporary Terrane string. Keep the row's shared loan while the view is live; the view cannot outlive the row or be implicitly promoted to an owned result. |

The `ref string` spelling specifies source-visible text and lender behavior, not a native `&String` ABI. It requires a borrowed text representation; eagerly copying an `&str` into an owned `string`, even if accepted for other projected scalar reads, would not implement this branch. The named text instantiations have the following native evidence:

| Public native row and Terrane application path | Native implementation and export | Text decoders and type evidence |
| --- | --- | --- |
| `sqlx::sqlite::SqliteRow` → `/deps/sqlx/sqlite::SqliteRow` | `sqlx/src/lib.rs:61–66`, `sqlx-sqlite/src/lib.rs:92`; `Sqlite::Row = SqliteRow` in `sqlx-sqlite/src/database.rs:18`; `Row<Database = Sqlite>` and `ColumnIndex<SqliteRow> for &str` in `sqlx-sqlite/src/row.rs:55–79` | `sqlx-sqlite/src/types/str.rs:13–30,47–70`; uses `text_borrowed` or `text_owned` (`sqlx-sqlite/src/value.rs:178–192`). |
| `sqlx::postgres::PgRow` → `/deps/sqlx/postgres::PgRow` | `sqlx/src/lib.rs:54–59`, `sqlx-postgres/src/lib.rs:61`; `Postgres::Row = PgRow` in `sqlx-postgres/src/database.rs:19`; `Row<Database = Postgres>` and `ColumnIndex<PgRow> for &str` in `sqlx-postgres/src/row.rs:18–51` | `sqlx-postgres/src/types/str.rs:11–36,87–97`; the borrowed decode uses `as_str`, the owned decode copies that text into `String`. |
| `sqlx::mysql::MySqlRow` → `/deps/sqlx/mysql::MySqlRow` | `sqlx/src/lib.rs:47–52`, `sqlx-mysql/src/lib.rs:47`; `MySql::Row = MySqlRow` in `sqlx-mysql/src/database.rs:17`; `Row<Database = MySql>` and `ColumnIndex<MySqlRow> for &str` in `sqlx-mysql/src/row.rs:19–51` | `sqlx-mysql/src/types/str.rs:14–45,55–74`; the borrowed decode uses `as_str`, the owned decode uses `ToOwned::to_owned` on that text. |

The `Type` implementation for `&str` follows the core forwarding implementation for `&T` (`sqlx-core/src/types/mod.rs:235–244`). The row names in the table denote existing native values, not Terrane constructors or independent backend interfaces.

The acceptance examples deliberately use a concrete `SqliteRow`. A function accepting an arbitrary `R implements Row` would also need proof that this index and these text decoders are valid for `R.Database`; the row bound alone does not establish that.

### Failure and optionality

`try_get` throws the projected `Error` from `/deps/sqlx`, the public `sqlx::Error` re-export (`sqlx/src/lib.rs:41–42`) of `sqlx_core::error::Error` (`sqlx-core/src/error.rs:31–32,71–84`). A missing name propagates `ColumnNotFound`. The default implementation obtains the raw value first, checks `T::compatible` unless the value or type info is null, and wraps incompatible types and decoder failures in `ColumnDecode`. Preserve SQLx's driver-specific decoding behavior, including for SQL NULL; do not add a universal null or missing-column fallback. The projected throwable retains the `Error` identity; this is not an expectation that individual Rust error variants become Terrane throwable classes. A native panic is not an `Err(Error)`.

Cross-cut: `sqlx::query::Query::fetch_optional` returns `Result<Option<DB::Row>, Error>` (`sqlx/src/lib.rs:156–159`; `sqlx-core/src/query.rs:291–298`). `none` denotes no row, not a missing column or a failed decode; narrow a present `DB::Row` before reading. This row contract does not depend on a Query declaration or witness.

## Exclude from the reviewed surface

| Native item or use | Reason |
| --- | --- |
| `Row::get` (`sqlx-core/src/row.rs:57–75`) | Calls `try_get(...).unwrap()`, turning ordinary lookup/decode errors into panics. Do not expose it as a second spelling of the checked throwing operation. |
| `Row::try_get_unchecked` (`sqlx-core/src/row.rs:136–164`) | Still returns errors but drops the `Type` bound and skips the SQL type-compatibility check. The reviewed operation requires the check. |
| `Row::get_unchecked` (`sqlx-core/src/row.rs:77–95`) | Both skips compatibility checking and unwraps errors. Neither unchecked method is a Rust `unsafe fn`; the exclusion is about its different decoding contract. |
| `Row::try_get_raw` as a row-read alternative (`sqlx-core/src/row.rs:166–178`) | Returns the backend's lifetime-indexed `ValueRef<'_>`, not decoded text. No raw-value spelling is part of this contract; in particular, do not project that result as an owned value. |
| Returning a `ref string` decoded from a row owned by the current function | The loan would outlive its lender at function return, and the binding's `ref` selects the borrowed decode rather than an implicit owned conversion. |

Positional and custom indexes, other decode destinations (including `Option<T>`), column metadata, other raw-value APIs, and drivers outside the pinned features are unreviewed, not ruled out. The native positional form uses `usize` and checks `index >= len` (`sqlx-core/src/column.rs:113–128` and the macro invocations in `sqlx-sqlite/src/lib.rs:151`, `sqlx-postgres/src/lib.rs:83`, `sqlx-mysql/src/lib.rs:69`); index conversion policy is not part of this named-read slice.

## Witnesses

- [Accept](../uses/accept/row-read.trn): return an owned decode from a by-value row; return a borrowed decode through a caller-owned row reference even though the column name is a separate by-value parameter; consume the borrowed text in scope and catch the projected `Error`; handle an optional SQLite row without treating a read error as absence.
- [Reject](../uses/reject/row-escape.trn): the typed local borrow itself is valid, but returning it would outlive the by-value `SqliteRow` parameter. The rejection should be for the lender escape, not for missing call selection, an unhandled throw, or a type mismatch between owned and borrowed text.
