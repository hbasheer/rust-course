---
title: macro_rules!
section: macros
order: 10
roadmap: [Macros & Metaprogramming, Declarative Macros with macro_rules!]
summary: Declarative macros: matchers, fragment types, repetition and hygiene.
---

A declarative macro matches the tokens it is called with against patterns and expands to code. Macros run at compile time, can take a variable number of arguments, and can generate items such as functions and impl blocks. `println!`, `vec!` and `format!` are macros. Write a function first; reach for a macro when a function cannot do it.

## Cheat sheet

| You want to | Write |
|---|---|
| Define | `macro_rules! name { (pattern) => { expansion }; }` |
| Call | `name!(..)`, `name![..]` or `name! { .. }` (all equivalent) |
| Several rules | `(..) => {..}; (..) => {..};` tried top to bottom |
| Repeat zero or more | `$($x:expr),*` then `$( .. $x .. )*` in the expansion |
| Repeat one or more | `$($x:expr),+` |
| Allow a trailing comma | `$(,)?` |
| Expand to an expression with statements | double braces: `=> {{ let a = ..; a }}` |
| Use it in other modules | define it before use, or `#[macro_export]` to export from the crate |
| Refer to your crate inside it | `$crate::path::item` |
| See the expansion | `cargo expand` (a cargo plugin) |

| Fragment | Matches |
|---|---|
| `expr` | an expression: `1 + 2`, `f(x)` |
| `ident` | a name: `foo`, `User` |
| `ty` | a type: `Vec<u8>`, `&str` |
| `pat` | a pattern: `Some(x)`, `1..=5` |
| `block` | a block: `{ .. }` |
| `stmt`, `item` | a statement, an item such as a `fn` or `struct` |
| `literal` | a literal: `5`, `"x"` |
| `tt` | any single token tree, the most flexible |
| `path`, `lifetime`, `vis`, `meta` | a path, `'a`, `pub`, attribute contents |

## Rules, repetition and generated items

{{example macro_rules_basics}}

## Coming from Ruby or JavaScript

- Ruby's metaprogramming (`define_method`, `method_missing`) happens at run time. Rust macros expand at compile time, so the generated code is type checked like any other code and costs nothing to run.
- JavaScript has no macros. Babel plugins are the nearest idea.

## Common compiler errors

**E0425, cannot find value in this scope.** Macros are hygienic: a variable a macro defines is invisible to the caller, and the other way round. Pass the name in as an `$name:ident` argument to share it.

{{example macro_hygiene}}

**"no rules expected this token in macro call".** The call does not match any rule. Check the separators and the number of arguments. This error has no code.

**"cannot find macro in this scope".** `macro_rules!` macros must be defined above their first use in the file, or exported with `#[macro_export]` and imported.

## Under the hood

Macros expand during parsing, before type checking, so they work on tokens and know nothing about types. Each expansion is checked as if you had written the code by hand, and error messages point into the macro. Hygiene is implemented by giving every identifier a syntax context that records which expansion created it.

## Links

- [The Rust Book, 20.5: Macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [The Little Book of Rust Macros](https://veykril.github.io/tlborm/)
- [Reference: macros by example](https://doc.rust-lang.org/reference/macros-by-example.html)
