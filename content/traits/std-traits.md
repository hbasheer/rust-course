---
title: Standard traits
section: traits
order: 50
roadmap: [Trait Definitions & Implementations]
summary: Debug, Display, Clone, Copy, PartialEq, Ord, Hash, Default, From, FromStr, AsRef.
---

A handful of standard traits decide how a type prints, compares, copies, hashes and converts. Most can be derived. Knowing them explains most "the trait bound is not satisfied" errors.

## Cheat sheet

| Trait | Gives you | Derive? |
|---|---|---|
| `Debug` | `{:?}` and `{:#?}` output | yes |
| `Display` | `{}` output and `.to_string()` | no, implement `fmt` |
| `Clone` | `.clone()` | yes |
| `Copy` | implicit copies instead of moves | yes, if all fields are `Copy` |
| `PartialEq`, `Eq` | `==` and `!=` (`Eq`: equality is total, no `NaN`) | yes |
| `PartialOrd`, `Ord` | `<`, `>`, `.cmp()`, `.sort()`, `.max()` | yes, fields compared in order |
| `Hash` | use as a `HashMap` key or `HashSet` value (with `Eq`) | yes |
| `Default` | `T::default()`, `..Default::default()`, `unwrap_or_default()` | yes |
| `From<T>` / `Into<T>` | infallible conversion, `Into` comes free | no |
| `TryFrom<T>` / `TryInto<T>` | conversion that may fail | no |
| `FromStr` | `"..".parse::<T>()` | no |
| `AsRef<T>` | cheap borrowed view, for flexible parameters | no |
| `Deref` | `*x` and method calls pass through to an inner value | no, for smart pointers |
| `Drop` | code run when a value is destroyed | no |
| `Iterator`, `IntoIterator` | `for` loops and adapters | no |

A common starting set for a data type: `#[derive(Debug, Clone, PartialEq)]`, adding `Eq, Hash` for keys, `PartialOrd, Ord` for sorting, `Default` for configs, and `Copy` for small plain values.

## Derived and hand-written traits

{{example std_traits}}

## Conversion traits for flexible APIs

`impl Into<String>` and `impl AsRef<str>` let a function accept both `&str` and `String`. Implement `From`, never `Into`: the standard library derives `Into` from it.

{{example std_traits_convert}}

## Coming from Ruby or JavaScript

- `Display` is `to_s` or `toString`, and `Debug` is `inspect`.
- `PartialEq` is `==`, `Ord` is the spaceship operator `<=>` or a sort comparator, and `Hash` plus `Eq` replaces Ruby's `hash` and `eql?`.
- `FromStr` is the type's own `parse` constructor.

## Common compiler errors

**E0277, `Point` doesn't implement `Debug`.** Add `#[derive(Debug)]`.

{{example std_traits_no_debug}}

**E0277, `Point` doesn't implement `Display`.** `{}` needs a hand-written `impl fmt::Display`. Use `{:?}` while debugging.

**E0204, the trait `Copy` cannot be implemented for this type.** A field is not `Copy`, such as a `String`. Derive only `Clone`.

## Under the hood

`#[derive]` is a procedural macro that writes the `impl` block for you, field by field; see [macros](#/proc-macros). Derived `PartialOrd` and `Ord` compare fields in declaration order, and enum variants by their order. `to_string()` comes from a blanket `impl<T: Display> ToString for T`.

## Links

- [The Rust Book, Appendix C: Derivable Traits](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)
- [`std::convert`](https://doc.rust-lang.org/std/convert/index.html), [`std::fmt`](https://doc.rust-lang.org/std/fmt/index.html), [`std::cmp`](https://doc.rust-lang.org/std/cmp/index.html)
