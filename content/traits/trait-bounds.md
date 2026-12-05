---
title: Trait bounds and associated types
section: traits
order: 30
roadmap: [Trait Bounds and Associated Types]
summary: Constraining generics, associated types like Item and Output, and operator traits.
---

A trait bound restricts a generic to types that implement certain traits. An associated type is a type that each implementation chooses once, such as `Iterator::Item` or `Add::Output`. You read and write them all the time in library signatures like `I: IntoIterator<Item = String>`.

## Cheat sheet

| You want to | Write |
|---|---|
| Require traits | `T: Clone + Debug` |
| Require them on an associated type | `where I: Iterator, I::Item: Display` |
| Fix an associated type | `I: Iterator<Item = u32>`, `F: Fn(i32) -> bool` |
| Declare one in your trait | `trait Container { type Item; fn get(&self) -> &Self::Item; }` |
| Choose it in an impl | `impl Container for Stack { type Item = String; .. }` |
| Accept anything iterable | `fn f(items: impl IntoIterator<Item = T>)` |
| Overload an operator | `impl Add for Vec2 { type Output = Vec2; fn add(..) }` |
| A bound that depends on lifetimes | `T: 'static`, `for<'a> F: Fn(&'a str)` |
| Only when the bound holds | `impl<T: Display> ToString for T` |

Associated type or generic parameter? Use an associated type when each implementing type has exactly one natural choice (an iterator yields one kind of item). Use a generic parameter when a type may implement the trait several times with different types, like `From<u8>` and `From<u16>`.

## Associated types and where clauses

{{example bounds_assoc}}

## Operator traits

`+`, `*`, `==`, `<`, `[]` and the others are traits in `std::ops` and `std::cmp`. Implementing them makes the operator work for your type.

{{example bounds_operators}}

## Coming from Ruby or JavaScript

- Ruby lets you define `+` on any class. Rust does too, through `Add`, and the compiler checks the types on both sides and the result.
- A signature like `fn f<I: IntoIterator<Item = String>>(i: I)` means "anything I can loop over that yields `String`s": a `Vec<String>`, a `HashSet<String>`, or an iterator chain.

## Common compiler errors

**E0277, the trait bound `T: X` is not satisfied.** The type does not implement a required trait. Derive or implement it, or pick a type that has it.

{{example bounds_unsatisfied}}

**E0191, the value of the associated type must be specified.** When using `dyn Iterator`, write `dyn Iterator<Item = u32>`.

**E0220, associated type not found.** You wrote `T::Item` without a bound that provides `Item`. Add `T: Iterator`.

## Under the hood

Bounds are checked when the generic is defined and when it is used, never at run time. Associated types are resolved during type checking, so `<Vec<u8> as IntoIterator>::Item` is simply `u8` in the compiled code. Operators are sugar: `a + b` calls `Add::add(a, b)`.

## Links

- [The Rust Book, 10.2: trait bounds](https://doc.rust-lang.org/book/ch10-02-traits.html#trait-bound-syntax)
- [The Rust Book, 20.2: associated types](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)
- [`std::ops`](https://doc.rust-lang.org/std/ops/index.html)
