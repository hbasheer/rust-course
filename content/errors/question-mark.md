---
title: The ? operator
section: errors
order: 20
roadmap: [Propagating Errors and `?` Operator]
summary: Passing errors up the call stack, converting them, and a main that returns Result.
---

`?` after a `Result` returns the error from the current function if there is one, and otherwise unwraps the value. After an `Option`, it returns `None` early. On the way out it converts the error with `From`, so one function can call several libraries with different error types.

## Cheat sheet

| You want to | Write |
|---|---|
| Pass an error up | `let v = may_fail()?;` |
| In a function returning | `Result<T, E>` (the error must convert into `E`) or `Option<T>` |
| Turn an `Option` into an error | `opt.ok_or("message")?`, `opt.ok_or_else(\|\| MyErr::Missing)?` |
| Change the error first | `x.map_err(\|e\| format!("context: {e}"))?` |
| Accept any error type | return `Result<T, Box<dyn std::error::Error>>` |
| Use `?` in `main` | `fn main() -> Result<(), Box<dyn Error>>` |
| Use `?` in tests | `#[test] fn t() -> Result<(), Box<dyn Error>> { ..; Ok(()) }` |
| Add context in apps | `anyhow`'s `.context("..")?`, see [anyhow and thiserror](#/anyhow-thiserror) |

## ? with Result and Option

{{example err_question}}

## A main that returns Result

When `main` returns `Err`, the program prints the error's `Debug` form and exits with code 1.

{{example err_main_result}}

## Coming from Ruby or JavaScript

- `?` does what an exception does when nobody catches it locally: it sends the failure to the caller. The difference is that it is visible at every call site, and the function signature says it can happen.
- `map_err` and `context` replace wrapping an exception in a new one with a better message.

## Common compiler errors

**E0277, the `?` operator can only be used in a function that returns `Result` or `Option`.** Change the return type, or handle the error with `match` or `unwrap_or`.

{{example err_question_in_unit}}

**E0277, `?` couldn't convert the error to `MyError`.** There is no `From<TheirError> for MyError`. Implement it, use `map_err`, or return `Box<dyn Error>`.

## Under the hood

`x?` expands to roughly `match x { Ok(v) => v, Err(e) => return Err(From::from(e)) }`. The real expansion goes through the `Try` trait, which is how the same operator works on `Option` and on `ControlFlow`. `Box<dyn Error>` works with any error because the standard library implements `From<E> for Box<dyn Error>` for every `E: Error`, and also for `&str` and `String`.

## Links

- [The Rust Book, 9.2: propagating errors](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#propagating-errors)
- [Reference: the question mark operator](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-question-mark-operator)
