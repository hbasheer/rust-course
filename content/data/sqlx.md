---
title: sqlx
section: data
order: 30
roadmap: [sqlx, Database and ORM]
summary: Async SQL for SQLite, Postgres and MySQL: pools, binds, typed rows, transactions and migrations. Version 0.9.
---

sqlx runs plain SQL asynchronously and maps rows into Rust types. It is not an ORM: you write the SQL, bind the values, and derive `FromRow` for the result. It has connection pools, transactions and embedded migrations, and optional macros that check queries against a real database at compile time. This page uses sqlx 0.9.1.

## Cheat sheet

| You want to | Write |
|---|---|
| A pool | `SqlitePoolOptions::new().max_connections(5).connect("sqlite://app.db").await?` |
| Postgres pool | `PgPoolOptions::new().connect(&database_url).await?` |
| Run a statement | `sqlx::query("UPDATE .. WHERE id = ?").bind(id).execute(&pool).await?` |
| Rows into a struct | `#[derive(FromRow)]`, then `sqlx::query_as::<_, User>("SELECT ..").fetch_all(&pool)` |
| One row, maybe none | `.fetch_one(&pool)`, `.fetch_optional(&pool)` |
| A single value | `sqlx::query_scalar("SELECT COUNT(*) ..").fetch_one(&pool)` |
| Rows as a stream | `.fetch(&pool)` with `futures::TryStreamExt` |
| Placeholders | SQLite and MySQL `?`, Postgres `$1, $2` |
| Transactions | `let mut tx = pool.begin().await?; .. .execute(&mut *tx) ..; tx.commit().await?` |
| Migrations | files in `migrations/`, then `sqlx::migrate!("./migrations").run(&pool).await?` |
| Unique violation | `if let sqlx::Error::Database(e) = &err { e.is_unique_violation() }` |
| Checked queries | `sqlx::query_as!(User, "SELECT ..", id)` needs `DATABASE_URL` or `cargo sqlx prepare` data |
| CLI | `cargo install sqlx-cli`, then `sqlx migrate add name`, `sqlx migrate run` |

Features: `default-features = false, features = ["runtime-tokio", "sqlite", "migrate", "macros"]`; swap `sqlite` for `postgres` or `mysql`.

## SQLite: pool, migrations, rows and a transaction

{{example sqlx_app}}

The migration it runs, embedded into the binary at compile time:

{{example sqlx_migration}}

## Postgres

`./rsx start` also starts a Postgres container; this example connects to it through `DATABASE_URL`.

{{example sqlx_pg}}

## Version notes

- **0.8 and 0.9:** the SQLite example on this page also builds and gives the same output with sqlx 0.8.6; the calls used here (`query`, `query_as`, `query_scalar`, `FromRow`, `begin`, `migrate!`) work the same in both. Read the sqlx changelog before upgrading a project from 0.8, especially if it uses features not shown here.

## Coming from Ruby or JavaScript

- sqlx is closer to writing SQL with a driver (like `pg` in Node or `Sequel` raw queries) than to Active Record. The struct you derive `FromRow` on is your model.
- Always `.bind()` values. Building SQL with `format!` invites SQL injection exactly as string interpolation does in any language.

## Common errors

**"error returned from database: no such table".** With `sqlite::memory:`, every new connection gets a new empty database. Use one connection (`max_connections(1)`) or a file.

**"set `DATABASE_URL` to use query macros online".** The `query!` macros check SQL at compile time. Set `DATABASE_URL`, or commit offline data from `cargo sqlx prepare` and build with `SQLX_OFFLINE=true`.

**"mismatched types; Rust type `i32` is not compatible with SQL type `INT8`".** Use the Rust type that matches the column: Postgres `BIGINT` is `i64`, `INTEGER` is `i32`, `SERIAL` is `i32`.

## Under the hood

Each database has a native async driver written in Rust (SQLite goes through the bundled C library on a background thread). The pool hands out connections and returns them when the borrow ends. `migrate!` reads the `migrations/` folder at compile time and records applied versions in a `_sqlx_migrations` table.

## Links

- [sqlx on docs.rs](https://docs.rs/sqlx/0.9.1/sqlx/) and [the changelog](https://github.com/launchbadge/sqlx/blob/main/CHANGELOG.md)
