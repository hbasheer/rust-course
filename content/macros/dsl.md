---
title: Domain-specific languages
section: macros
order: 30
roadmap: [Domain Specific Languages (DSLs)]
summary: Using macros to write small languages inside Rust, and the ones you already use.
---

A macro can accept syntax that is not Rust, as long as it is made of Rust tokens, and turn it into ordinary code. That lets libraries offer small languages: HTML templates, SQL checked at compile time, routing tables, test tables. The result is still compiled and type checked.

## DSLs you already use

| Macro | What it accepts |
|---|---|
| `vec![1, 2, 3]`, `format!("{x}")` | list literals, format strings |
| `maud::html! { p { "Hi " (name) } }` | HTML written as nested blocks |
| `sqlx::query!("SELECT id FROM users WHERE id = $1", id)` | SQL checked against the database at compile time |
| `serde_json::json!({ "id": 1, "tags": ["a"] })` | JSON literals |
| `tokio::select! { v = a => .., v = b => .. }` | a branch syntax over futures |
| `matches!(x, Some(1..=5))` | a pattern as a boolean |
| `assert_eq!(a, b, "msg {}", x)` | assertions with formatted messages |

## Cheat sheet for writing one

| Technique | Use |
|---|---|
| Literal words in the matcher | `($f:ident must be at least $n:literal)` reads like prose |
| Internal rules | `(@one ..) => ..` helper arms the user is not meant to call |
| `tt` munching | match `$($rest:tt)*` and recurse to process input piece by piece |
| `stringify!($x)` | turn tokens into a string, for names and error messages |
| A proc macro | when the language is too irregular for patterns, parse it with `syn` |

## A small validation DSL

{{example dsl_macro}}

## Coming from Ruby or JavaScript

- Ruby is famous for internal DSLs (RSpec, Rails routes) built from blocks and method calls at run time. Rust macros do the same at compile time, so mistakes in the DSL are compile errors.
- JSX is the closest JavaScript equivalent: a syntax extension compiled into function calls.

## Common compiler errors

**"no rules expected the token".** The DSL input does not match any arm. Read the arm patterns as the grammar of the language; the error points at the first token that did not fit.

**"recursion limit reached while expanding".** A recursive macro processes too many tokens. Add `#![recursion_limit = "256"]` to the crate, or simplify the grammar.

## Under the hood

The DSL exists only until macro expansion; afterwards the compiler sees the plain Rust it produced, here a `vec![..]` of `Rule` values. That is why DSL macros have no run-time cost, and why a type error in the generated code is reported with a note pointing back to the macro call.

## Links

- [The Little Book of Rust Macros: patterns](https://veykril.github.io/tlborm/decl-macros/patterns.html)
- [The Rust Book, 20.5: Macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
