---
title: rusqlite
section: data
order: 50
roadmap: [rusqlite]
summary: Synchronous SQLite bindings: statements, params, rows, transactions. Version 0.43.
---

rusqlite is a thin, synchronous wrapper around SQLite. It suits command-line tools, desktop apps and tests, where an async runtime would be overkill. With the `bundled` feature it compiles SQLite into your binary, so nothing needs to be installed. This page uses rusqlite 0.43.0.

## Cheat sheet

| You want to | Write |
|---|---|
| Open | `Connection::open("app.db")?`, `Connection::open_in_memory()?` |
| Run several statements | `conn.execute_batch("CREATE ..; CREATE ..;")?` |
| One statement with values | `conn.execute("INSERT .. VALUES (?1, ?2)", params![a, b])?` |
| Named parameters | `named_params! { ":name": name }` with `:name` in the SQL |
| The new row id | `conn.last_insert_rowid()` |
| Many rows | `stmt.query_map([], \|row\| ..)?.collect::<Result<Vec<_>>>()?` |
| One row | `conn.query_row(sql, params, \|row\| row.get(0))?` |
| One row or none | add `.optional()?` (trait `OptionalExtension`) |
| Read a column | `row.get::<_, String>(1)?` or `row.get("title")?` |
| NULL | `Option<T>` both in params and in `row.get` |
| Transactions | `let tx = conn.transaction()?; ..; tx.commit()?` (dropped without commit rolls back) |
| Reuse a statement | `conn.prepare_cached(sql)?` |
| Use in async code | `tokio::task::spawn_blocking`, or sqlx instead |

## Tables, inserts, transactions and queries

{{example rusqlite_basics}}

## Coming from Ruby or JavaScript

- It is the equivalent of the `sqlite3` gem or `better-sqlite3` in Node: synchronous, simple, and fast for local data.
- `?1`, `?2` are positional placeholders. Never format values into the SQL string.

## Common errors

**Linker errors mentioning `sqlite3`.** No system SQLite library is installed. Enable `features = ["bundled"]`.

**"failed to select a version for `libsqlite3-sys`" or a `links` conflict.** rusqlite and sqlx (or Diesel) in the same build want different versions of the SQLite bindings. Only one can be linked; pick one database library per binary.

**"database is locked".** Another connection holds a write lock. Keep transactions short, or enable WAL mode with `PRAGMA journal_mode=WAL`.

## Under the hood

`Connection` wraps a `sqlite3*` handle and is `Send` but not `Sync`: move it between threads, do not share it. Statements are compiled once by SQLite and stepped row by row; `query_map` pulls rows lazily as you iterate.

## Links

- [rusqlite on docs.rs](https://docs.rs/rusqlite/0.43.0/rusqlite/)
