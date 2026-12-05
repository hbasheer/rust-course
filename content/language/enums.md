---
title: Enums
section: language
order: 80
roadmap: [Enums]
summary: Types that are one of several variants, each with its own data, and Option.
---

An enum value is exactly one of its variants, and each variant can carry its own data. With `match`, the compiler checks that every variant is handled. `Option<T>` and `Result<T, E>` are ordinary enums from the standard library.

## Cheat sheet

| You want to | Write |
|---|---|
| Define | `enum Dir { Up, Down }` |
| Variants with data | `enum Msg { Quit, Move { x: i32 }, Write(String) }` |
| Create | `Dir::Up`, `Msg::Move { x: 1 }`, `Msg::Write(s)` |
| Handle every case | `match m { Msg::Quit => .., Msg::Move { x } => .., Msg::Write(s) => .. }` |
| One case only | `if let Msg::Write(s) = m { .. }` |
| Test a variant | `matches!(m, Msg::Quit)` |
| Methods | `impl Msg { .. }` |
| Number per variant | `enum Code { Ok = 200, NotFound = 404 }`, then `Code::Ok as i32` |
| Maybe a value | `Option<T>`: `Some(v)` or `None` |
| Success or error | `Result<T, E>`: `Ok(v)` or `Err(e)`, see [errors](#/option-result) |
| Shorter names in a match | `use Dir::*;` |

## Variants with data

{{example enum_basics}}

## Option

`Option<T>` replaces null. You cannot use the inner value until you have handled `None`, with `match`, `if let`, `let ... else` or a method like `unwrap_or`.

{{example enum_option}}

## Coming from Ruby or JavaScript

- Where you would use a string or symbol tag (`"circle"`, `:rect`) plus optional fields, use an enum. Typos become compile errors and each variant carries only its own fields.
- `None` is the closest thing to `nil` or `null`, but it only exists where the type says `Option`.
- TypeScript's discriminated unions are the nearest equivalent.

## Common compiler errors

**E0004, non-exhaustive patterns.** A `match` must cover every variant. Add the missing arm, or `_ => ..` when the rest share one answer.

{{example enum_non_exhaustive}}

**E0599, no method named `x` found for `Option<T>`.** You called a method of the inner type on the `Option`. Handle `None` first.

## Under the hood

An enum is stored as a tag plus enough space for its largest variant. For types that can never be zero, such as references and `Box`, `Option<T>` uses the zero value as `None`, so `Option<&T>` is the same size as `&T`. This is called the niche optimization.

## Links

- [The Rust Book, 6: Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
- [`Option` in std](https://doc.rust-lang.org/std/option/enum.Option.html)
