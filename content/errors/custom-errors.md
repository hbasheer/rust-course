---
title: Custom error types
section: errors
order: 30
roadmap: [Custom Error Types and Traits]
summary: An error enum, Display, the Error trait, source chains and From for ?.
---

A library usually defines one error enum with a variant per failure, implements `Display` for the message and `std::error::Error` so it works with other error tools, and implements `From` for the errors it wraps so `?` converts them. The `thiserror` crate writes all of that from attributes, see [anyhow and thiserror](#/anyhow-thiserror).

## Cheat sheet

| You want to | Write |
|---|---|
| One type for your failures | `enum MyError { NotFound(String), Io(std::io::Error) }` |
| A message for users | `impl fmt::Display for MyError` |
| Debug output | `#[derive(Debug)]` |
| Mark it as an error | `impl std::error::Error for MyError {}` |
| Keep the underlying cause | a field with the inner error, returned from `fn source(&self)` |
| Let `?` convert other errors | `impl From<io::Error> for MyError` |
| Errors from anywhere, in an app | `Box<dyn Error>` or `anyhow::Result<T>` |
| A library error with less code | `#[derive(thiserror::Error)]` |
| Library or app | libraries: a precise enum; apps: `anyhow` plus context |

## An error enum with a source

{{example err_custom}}

## From and ?

{{example err_from}}

## Coming from Ruby or JavaScript

- Instead of a class hierarchy of exceptions, you write one enum per module or crate. Callers `match` on its variants the way they would `rescue` specific classes.
- `source()` is the cause chain, like Ruby's `cause` or JavaScript's `error.cause`.

## Common compiler errors

**E0277, `MyError` doesn't implement `Display`.** The `Error` trait requires both `Debug` and `Display`.

{{example err_no_display}}

**E0277, `?` couldn't convert the error.** Add the matching `From` implementation or use `map_err`.

## Under the hood

`std::error::Error` is a trait with `Debug + Display` as supertraits and optional methods such as `source`. Because `Box<dyn Error + Send + Sync>` can hold any error, it is the common type for errors that cross threads or async tasks. Keep error enums small: a variant holding a large value makes every `Result` that carries the enum large too.

## Links

- [The Rust Book, 9.2: recoverable errors](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html)
