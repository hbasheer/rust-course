---
title: Variables and constants
section: language
order: 10
roadmap: ["Variables, DataTypes and Constants", Language Basics]
summary: let, mut, shadowing, const and static.
---

Variables are immutable unless you write `mut`. Types are inferred from use, and you add them when the compiler cannot tell or when you want to be explicit.

## Cheat sheet

| You want to | Write |
|---|---|
| An immutable variable | `let x = 5;` |
| A mutable one | `let mut x = 5;` |
| State the type | `let x: u64 = 5;` |
| Reuse a name with a new value or type | `let x = x.trim();` (shadowing) |
| Unpack a tuple or struct | `let (a, b) = pair;` |
| Ignore a value | `let _ = f();`, `let _unused = 1;` |
| A compile-time constant | `const MAX: u32 = 10;` (type required, UPPER_CASE) |
| A global with a fixed address | `static NAME: &str = "x";` |
| Declare now, assign later | `let x: i32; x = 1;` (exactly once before use) |

## let, mut and shadowing

{{example vars_basics}}

## Blocks are expressions

A block `{ ... }` evaluates to its last expression, written without a semicolon. Names declared inside a block end with it.

{{example vars_blocks}}

## Coming from Ruby or JavaScript

- `let` is like JavaScript's `const` by default. `let mut` is like `let`.
- Shadowing with a second `let` is allowed and common, for example to turn a `String` into a parsed number under the same name. It creates a new variable, so the old one is untouched.
- There is no `nil` or `undefined`. A variable must be assigned before it is read, and "maybe a value" is `Option<T>`.

## Common compiler errors

**E0384, cannot assign twice to an immutable variable.** Add `mut` to the `let`.

{{example vars_immutable}}

**E0381, used binding isn't initialized.** A `let x: i32;` was read before every path assigned it.

## Under the hood

`const` values are inlined wherever they are used, like a named literal. A `static` lives at one address for the whole run. `static mut` exists but every access is `unsafe`; use an atomic, a `Mutex` or `OnceLock` instead. Shadowing costs nothing at run time: it is only a new name for the compiler.

## Links

- [The Rust Book, 3.1: Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [Reference: constant items](https://doc.rust-lang.org/reference/items/constant-items.html) and [static items](https://doc.rust-lang.org/reference/items/static-items.html)
