---
title: anyhow and thiserror
section: app-libs
order: 10
roadmap: [Custom Error Types and Traits]
summary: thiserror for library error enums, anyhow for application errors with context. anyhow 1.0, thiserror 2.0.
---

These two crates split error handling cleanly. **thiserror** derives `Display`, `Error` and `From` for your own error enum, which is what a library should expose so callers can match on variants. **anyhow** gives applications one error type, `anyhow::Error`, that holds any error plus a chain of context messages, which is what you want in `main`, handlers and scripts.

## Cheat sheet

| You want to | Write |
|---|---|
| A library error enum | `#[derive(Debug, thiserror::Error)] enum StoreError { .. }` |
| The message | `#[error("item {0} not found")]`, fields by name: `#[error("bad {qty}")]` |
| Convert with `?` | `Price(#[from] ParseFloatError)` (also sets `source()`) |
| Keep a cause without From | `#[source] inner: io::Error` |
| Pass through the inner message | `#[error(transparent)] Other(#[from] io::Error)` |
| An application result | `anyhow::Result<T>` |
| Add context | `.context("loading config")?`, `.with_context(\|\| format!("reading {path}"))?` |
| Return an error now | `bail!("unknown environment {env}")` |
| Check a condition | `ensure!(port >= 1024, "port {port} is reserved")` |
| Make an error value | `anyhow!("missing {key}")` |
| Print the whole chain | `{:#}` on one line, or loop over `err.chain()` |
| Get the original type back | `err.downcast_ref::<StoreError>()` |

## anyhow in an application

{{example anyhow_app}}

## thiserror in a library

{{example thiserror_lib}}

## Which one where

- A crate others call (including your own internal crates): **thiserror**, so callers can `match` and decide.
- Binaries, web handlers, CLI commands, tests: **anyhow**, adding context at each layer.
- In axum, convert `anyhow::Error` into a response with your own wrapper type that implements `IntoResponse`, see [axum](#/axum).

## Coming from Ruby or JavaScript

- thiserror is defining your own exception classes; anyhow is rescuing everything as `StandardError` but keeping a readable cause chain, like `raise ... from` or `new Error(msg, { cause })`.

## Common compiler errors

**E0277, `?` couldn't convert the error to `anyhow::Error`.** The error type does not implement `std::error::Error + Send + Sync + 'static`. Wrap it with `map_err(|e| anyhow!("{e}"))`.

**"`#[from]` conflicts".** Two variants have `#[from]` for the same source type, so `From` would be ambiguous. Keep `#[from]` on one and use `#[source]` with `map_err` for the other.

## Under the hood

`anyhow::Error` is one pointer wide: it boxes the error together with a vtable and the context messages, so `Result<T, anyhow::Error>` stays small. thiserror is a derive macro that writes the same `impl Display`, `impl Error` and `impl From` you would write by hand, see [custom error types](#/custom-errors); it adds nothing at run time.

## Links

- [anyhow](https://docs.rs/anyhow/1.0.105/anyhow/) and [thiserror](https://docs.rs/thiserror/2.0.21/thiserror/) on docs.rs
