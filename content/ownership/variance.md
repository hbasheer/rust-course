---
title: Variance
section: ownership
order: 50
roadmap: [Covariant & Contravariant Lifetimes]
summary: Why a longer lifetime can stand in for a shorter one, and when it cannot.
---

Variance decides when a type with one lifetime can be used where another lifetime is expected. Because `'static` outlives every other lifetime, a `&'static str` can go wherever a `&'a str` is wanted: shared references are covariant. Behind `&mut`, that substitution is forbidden, because it would let you store a short-lived reference into a long-lived slot: `&mut T` is invariant in `T`.

## Cheat sheet

| Type | Variance in `'a` or `T` | Meaning |
|---|---|---|
| `&'a T` | covariant in `'a` and `T` | a longer lifetime may be used as a shorter one |
| `&'a mut T` | covariant in `'a`, invariant in `T` | the pointee type must match exactly |
| `Box<T>`, `Vec<T>`, `Option<T>` | covariant in `T` | like owning a `T` |
| `Cell<T>`, `RefCell<T>`, `UnsafeCell<T>` | invariant in `T` | interior mutability acts like `&mut` |
| `fn(T) -> U` | contravariant in `T`, covariant in `U` | a function accepting any lifetime can stand in for one accepting a specific lifetime |
| `PhantomData<T>` | as `T` | marks variance for raw-pointer types |

You rarely write variance yourself. It explains certain E0597 and "lifetime may not live long enough" errors that appear only when `&mut` or `Cell` is involved.

## Covariance in practice

{{example variance_demo}}

## Coming from Ruby or JavaScript

- The idea matches TypeScript's assignability of arrays and function parameters, but here it applies to lifetimes. TypeScript allows unsound covariance for mutable arrays; Rust forbids it.

## Common compiler errors

**E0597 through a `&mut`.** Writing a short-lived reference into a slot typed with a longer lifetime would leave the slot dangling once the value is dropped. Make the slot own its data (`String`), or keep the value alive as long as the slot.

{{example variance_invariant}}

## Under the hood

The compiler computes each type parameter's variance from how it is used in the type's fields. Raw pointers `*const T` are covariant and `*mut T` invariant, and types built on them, such as `Vec`, declare the intended variance with `PhantomData`. Like everything about lifetimes, variance is checked at compile time and leaves no trace in the binary.

## Links

- [The Rustonomicon: Subtyping and Variance](https://doc.rust-lang.org/nomicon/subtyping.html)
- [Reference: subtyping and variance](https://doc.rust-lang.org/reference/subtyping.html)
