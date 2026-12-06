---
title: What the sugar expands to
section: internals
order: 50
roadmap: [Procedural Macros & Custom Derive]
summary: The plain code behind derive, for loops, ?, format!, closures and method calls.
---

Much of Rust's convenient syntax is rewritten by the compiler into plain code using ordinary traits. Knowing the expansions explains many error messages: an error about `IntoIterator` comes from a `for` loop, one about `From` comes from `?`, one about `Debug` from `{:?}` or a derive.

## Cheat sheet

| You write | It becomes, roughly |
|---|---|
| `#[derive(Debug)]` | `impl fmt::Debug for T` using `f.debug_struct("T").field(..).finish()` |
| `#[derive(Clone, PartialEq)]` | impls that clone or compare each field in order |
| `for x in v { .. }` | `let mut it = IntoIterator::into_iter(v); while let Some(x) = it.next() { .. }` |
| `x?` | `match x { Ok(v) => v, Err(e) => return Err(From::from(e)) }` |
| `format!("hi {name}")` | `fmt::format(format_args!("hi {}", name))` |
| `println!(..)` | a locked write of `format_args!(..)` to stdout |
| `a + b`, `a == b`, `a[i]` | `Add::add(a, b)`, `PartialEq::eq(&a, &b)`, `*Index::index(&a, i)` |
| `x.method()` | `Type::method(&x)` or `(&mut x)`, with auto-referencing and deref chains |
| `\|n\| n + k` | a struct holding `k` (or `&k`) with an `Fn` impl |
| `async fn` | a function returning `impl Future`, built as a state machine |
| `vec![1, 2]` | a `Box<[i32]>` from an array, turned into a `Vec` |
| `if let Some(x) = o { .. }` | `match o { Some(x) => { .. }, _ => {} }` |
| `'label: loop { break 'label v; }` | a loop with a jump to its end carrying `v` |

## Hand-written versions next to the sugar

Each pair below prints the same thing.

{{example desugar}}

## Seeing expansions yourself

- `cargo expand` (install `cargo-expand`) prints a crate with every macro and derive expanded.
- The Playground's "Tools" menu has "Expand macros", and "Show HIR" and "MIR" views for the desugared forms.
- `rustc -Zunpretty=hir` on nightly shows the code after desugaring.

## Coming from Ruby or JavaScript

- Ruby's `each` and JavaScript's `for...of` are also protocols (`each`, `Symbol.iterator`). Rust's sugar is the same idea, resolved at compile time through traits.

## Common errors

**E0277, `X` is not an iterator.** A `for` loop over a type without `IntoIterator`. Iterate over `.iter()` or implement the trait.

**E0277, `?` couldn't convert the error.** The `From::from(e)` in the expansion has no matching impl.

**E0277, `X` doesn't implement `Debug`.** `{:?}` calls `Debug::fmt`. Derive it.

## Under the hood

Desugaring happens when the compiler lowers the syntax tree to HIR (the high-level intermediate representation), before type checking, which is why the errors mention the traits used by the expansion. Derive and attribute macros run even earlier, during macro expansion, see [procedural macros](#/proc-macros).

## Links

- [Reference: expressions](https://doc.rust-lang.org/reference/expressions.html) and [rustc dev guide: lowering](https://rustc-dev-guide.rust-lang.org/hir.html)
