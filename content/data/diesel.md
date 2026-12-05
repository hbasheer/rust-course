---
title: Diesel
section: data
order: 40
roadmap: [Diesel]
summary: A synchronous ORM and query builder whose queries are checked against the schema at compile time. Version 2.4.
---

Diesel describes your tables in Rust with the `table!` macro (usually generated from the database), then builds queries with methods like `filter`, `order` and `select`. Because columns are types, a query that names a missing column or compares a number with text does not compile. Diesel is synchronous; `diesel-async` provides async connections. This page uses Diesel 2.4.1 with SQLite.

## Cheat sheet

| You want to | Write |
|---|---|
| Set up | `cargo install diesel_cli`, `diesel setup`, `diesel migration generate create_posts` |
| Apply migrations | `diesel migration run` (writes `src/schema.rs`) |
| Connect | `SqliteConnection::establish("app.db")`, `PgConnection::establish(&url)` |
| A row type | `#[derive(Queryable, Selectable)] #[diesel(table_name = posts)]` |
| An insert type | `#[derive(Insertable)]` |
| Insert | `diesel::insert_into(posts::table).values(&new).execute(conn)?` |
| Insert and return the row | `.returning(Post::as_returning()).get_result(conn)?` |
| Query | `posts::table.filter(posts::published.eq(true)).order(posts::id.desc()).load::<Post>(conn)?` |
| Select columns | `.select(posts::title)` or `.select(Post::as_select())` |
| Update | `diesel::update(posts::table.find(id)).set(posts::title.eq("x")).execute(conn)?` |
| Delete | `diesel::delete(posts::table.filter(..)).execute(conn)?` |
| Count | `.count().get_result::<i64>(conn)?` |
| Raw SQL | `diesel::sql_query("..").execute(conn)?` |
| Transactions | `conn.transaction(\|conn\| { ..; Ok(()) })` |
| Connection pool | `diesel::r2d2` with the `r2d2` feature |

## Inserts, queries, updates and deletes

The schema is written inline here; a real project generates `src/schema.rs` from its migrations.

{{example diesel_app}}

## Diesel, sqlx or SeaORM?

Diesel gives the strongest compile-time checks through its query builder and is synchronous. sqlx keeps plain SQL and is async, which fits axum services. SeaORM, used by Loco, is an async ORM with Active Record style models built on sqlx.

## Coming from Ruby or JavaScript

- It feels like Arel or Knex query builders, but typed: `posts::views.eq("ten")` is a compile error.
- There are no lazy associations or callbacks as in Active Record. Joins are explicit (`inner_join`, `belongs_to` with `belonging_to`).

## Common compiler errors

**"the trait bound `(Integer, Text, ..): CompatibleType<Post, Sqlite>` is not satisfied".** The struct's fields do not match the selected columns in order and type. Add `#[derive(Selectable)]` and use `.select(Post::as_select())`, which gives a clear error naming the field.

**"cannot find type `posts` in module `schema`".** `src/schema.rs` is out of date. Run `diesel migration run` or `diesel print-schema`.

## Under the hood

`table!` generates a module with a zero-sized type per column. Query builder methods return new types that encode the whole query, and the `QueryFragment` trait turns them into SQL for the backend. Most type errors therefore surface as trait bounds, which is why Diesel errors are long but precise.

## Links

- [Diesel guides](https://diesel.rs/guides/) and [docs.rs](https://docs.rs/diesel/2.4.1/diesel/)
