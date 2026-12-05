---
title: dyn Trait and impl Trait
section: traits
order: 40
roadmap: [Trait Definitions & Implementations]
summary: Static dispatch with generics and impl Trait, dynamic dispatch with dyn Trait.
---

There are two ways to write code that works with "some type implementing `Trait`". `impl Trait` and generics pick the concrete type at compile time (static dispatch): fast, and one compiled copy per type. `dyn Trait` picks it at run time through a vtable (dynamic dispatch): one copy, lets you mix different types in one collection, and must sit behind a pointer such as `&dyn Trait` or `Box<dyn Trait>`.

## Cheat sheet

| You want to | Write |
|---|---|
| Accept any implementer, static | `fn f(x: &impl Shape)` or `fn f<T: Shape>(x: &T)` |
| Accept any implementer, dynamic | `fn f(x: &dyn Shape)` |
| Return one hidden concrete type | `fn f() -> impl Iterator<Item = u32>` |
| Return different types | `fn f() -> Box<dyn Shape>` |
| A list of mixed types | `Vec<Box<dyn Shape>>` |
| Share across threads | `Box<dyn Shape + Send + Sync>`, `Arc<dyn Shape + Send + Sync>` |
| Store a callback | `Box<dyn Fn(i32) -> i32>` |

| | `impl Trait` / generics | `dyn Trait` |
|---|---|---|
| Chosen | at compile time | at run time |
| Call cost | direct, inlinable | indirect through a vtable |
| Code size | one copy per type | one copy |
| Mixed types in one collection | no | yes |
| Needs a pointer | no | yes (`&`, `Box`, `Arc`) |

## Static and dynamic dispatch

{{example dyn_vs_impl}}

## Coming from Ruby or JavaScript

- Every method call in Ruby and JavaScript is effectively dynamic dispatch. `dyn Trait` is the Rust equivalent, and you opt into it.
- Reach for `impl Trait` or generics by default, and for `dyn Trait` when you need a heterogeneous collection, a plugin-style registry, or smaller binaries.

## Common compiler errors

**E0038, the trait is not dyn compatible (object safe).** A trait cannot be used as `dyn` if a method returns `Self`, has generic type parameters, or has no `self` receiver. Add `where Self: Sized` to those methods, or redesign the trait.

{{example dyn_not_object_safe}}

**E0308 when returning `impl Trait` from different branches.** `impl Trait` stands for exactly one concrete type. Return `Box<dyn Trait>`, or use an enum.

{{example impl_two_types}}

**E0782, trait objects must include the `dyn` keyword.** Write `Box<dyn Shape>`, not `Box<Shape>`.

## Under the hood

`&dyn Shape` is a fat pointer of two words: the data pointer and a pointer to a vtable holding the size, alignment, `drop` function and each method of `Shape` for that concrete type. Dynamic calls cannot be inlined, which matters in hot loops and rarely elsewhere. `impl Trait` in return position is still one concrete type; the caller just cannot name it.

## Links

- [The Rust Book, 18.2: Using Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [Reference: dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
