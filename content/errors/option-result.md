---
title: Option and Result
section: errors
order: 10
roadmap: [Error Handling, Option and Result Enumerations]
summary: Absent values and recoverable errors as ordinary types, and when to panic.
---

Rust has no exceptions and no null. A value that may be absent is an `Option<T>`: `Some(v)` or `None`. An operation that may fail returns `Result<T, E>`: `Ok(v)` or `Err(e)`. The compiler makes you deal with both cases before you can use the value. `panic!` is for bugs, not for expected failures.

## Cheat sheet

| You want to | `Option<T>` | `Result<T, E>` |
|---|---|---|
| Handle both cases | `match`, `if let Some(v)` | `match`, `if let Ok(v)` |
| A default | `.unwrap_or(d)`, `.unwrap_or_default()` | same |
| A computed default | `.unwrap_or_else(\|\| ..)` | `.unwrap_or_else(\|e\| ..)` |
| Transform the value | `.map(\|v\| ..)` | `.map(\|v\| ..)` |
| Transform the error | | `.map_err(\|e\| ..)` |
| Chain a step that may fail | `.and_then(\|v\| ..)` | `.and_then(\|v\| ..)` |
| Try an alternative | `.or(other)`, `.or_else(\|\| ..)` | same |
| Convert | `.ok_or(err)` to a `Result` | `.ok()` to an `Option` |
| Test | `.is_some()`, `.is_none()`, `.is_some_and(\|v\| ..)` | `.is_ok()`, `.is_err()` |
| Pass the failure up | `?` in a function returning `Option` | `?` in a function returning `Result`, see [?](#/question-mark) |
| Crash with a message | `.expect("why this can't fail")` | same |
| Crash without a message | `.unwrap()` | same |

## Using Option and Result

{{example err_option_result}}

## Panics

`panic!`, `unwrap()` on `None` or `Err`, indexing out of range, integer overflow in debug builds and division by zero all panic. A panic unwinds the thread and, in `main`, ends the program with an error message. Prefer methods that return `Option` or `Result` when the input comes from outside.

{{example err_panic}}

## Coming from Ruby or JavaScript

- Instead of `begin/rescue` or `try/catch`, the error is part of the return type, so you see which calls can fail just by reading the signatures.
- Instead of checking for `nil` or `undefined`, you `match` on `Option` and the compiler reminds you of the empty case.
- `unwrap()` is the equivalent of assuming no error. It is fine in tests, examples and truly impossible cases; in application code prefer `?` or a default.

## Common compiler errors

**E0308, expected `u16`, found `Result`.** The call returns a `Result`. Handle it with `?`, `match`, `unwrap_or`, or `expect`.

{{example err_unhandled}}

**Unused `Result` warning (`must_use`).** Ignoring a `Result` silently drops the error. Use `?`, handle it, or write `let _ = ..` to ignore it on purpose.

**E0599, no method named `x` found for `Option<T>`.** You called a method of the inner type on the wrapper. Unwrap or map first.

## Under the hood

`Option` and `Result` are plain enums with no special runtime support. `Result<T, E>` is as large as the bigger of `T` and `E` plus a tag, so very large error types make every return slower; box them when needed. A panic either unwinds the stack, running `Drop` for every value, or aborts the process if the crate sets `panic = "abort"` in `Cargo.toml`.

## Links

- [The Rust Book, 9: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [`Option`](https://doc.rust-lang.org/std/option/enum.Option.html) and [`Result`](https://doc.rust-lang.org/std/result/enum.Result.html) in std
