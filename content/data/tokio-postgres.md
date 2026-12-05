---
title: tokio-postgres
section: data
order: 60
roadmap: [Database and ORM]
summary: The async Postgres driver: a client plus a connection task, prepared statements and typed rows. Version 0.7.
---

tokio-postgres is a pure-Rust, async PostgreSQL driver. `connect` returns two things: a `Client` you send queries with, and a `Connection` future that performs the actual I/O and must be spawned. It has no pool of its own; add `deadpool-postgres` or `bb8-postgres`. The synchronous `postgres` crate wraps it. This page uses tokio-postgres 0.7.19.

## Cheat sheet

| You want to | Write |
|---|---|
| Connect | `let (client, conn) = tokio_postgres::connect(&url, NoTls).await?;` |
| Drive the connection | `tokio::spawn(async move { if let Err(e) = conn.await { .. } });` |
| Run several statements | `client.batch_execute("CREATE ..; INSERT ..;").await?` |
| Execute with values | `client.execute("UPDATE .. WHERE id = $1", &[&id]).await?` (returns rows affected) |
| Rows | `client.query(sql, &[&a, &b]).await?` returns `Vec<Row>` |
| Exactly one row | `client.query_one(..)`, or `query_opt` for zero or one |
| Read a column | `let v: i64 = row.get("cents");` or `row.get(0)` |
| Prepare once | `let stmt = client.prepare(sql).await?;` then pass `&stmt` instead of the SQL |
| Transactions | `let tx = client.transaction().await?; ..; tx.commit().await?` (needs `&mut client`) |
| TLS | `postgres-native-tls` or `tokio-postgres-rustls` instead of `NoTls` |
| Dates and JSON | features `with-chrono-0_4`, `with-serde_json-1`, `with-uuid-1` |

## Queries against Postgres

This example runs in the sandbox against the `rsx-postgres` container.

{{example tokio_postgres_basics}}

## Coming from Ruby or JavaScript

- It is the counterpart of the `pg` gem or `node-postgres`, with the same `$1` placeholders.
- The separate `Connection` future surprises people: until it is spawned, every query waits forever.

## Common errors

**Queries hang.** The `Connection` was never spawned or awaited.

**"error serializing parameter 0" or "cannot convert between the Rust type `i32` and the Postgres type `int8`".** Rust and SQL types must match exactly: `BIGINT` is `i64`, `INTEGER` and `SERIAL` are `i32`, `TEXT` is `String` or `&str`. Cast in SQL (`$1::BIGINT`) when needed.

**`SUM()` returns NUMERIC.** `SUM` of a `BIGINT` is `NUMERIC` in Postgres. Cast it (`SUM(cents)::BIGINT`) to read it as `i64`.

## Under the hood

The client and the connection talk over a channel, so a `Client` can be shared behind an `Arc` and queries from several tasks are pipelined over one connection. The wire protocol, authentication (including SCRAM) and type conversions are implemented in Rust in the `postgres-protocol` and `postgres-types` crates.

## Links

- [tokio-postgres on docs.rs](https://docs.rs/tokio-postgres/0.7.19/tokio_postgres/)
