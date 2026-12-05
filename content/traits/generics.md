---
title: Generics
section: traits
order: 20
roadmap: [Generics & Type-Level Programming]
summary: Type parameters, bounds, where clauses, const generics and type-level tags.
---

Generics let one function or type work with many types. `T` is a placeholder, and trait bounds such as `T: Display` say what the code may do with it. The compiler makes a separate copy of the code for each concrete type used, so generics cost nothing at run time.

## Cheat sheet

| You want to | Write |
|---|---|
| A generic function | `fn first<T>(v: &[T]) -> &T` |
| With a bound | `fn show<T: Display>(x: T)` |
| Several bounds | `T: Display + Clone` |
| Bounds in a where clause | `fn f<T, U>(..) where T: Display, U: Clone + Debug` |
| Short form for arguments | `fn show(x: impl Display)` (same as a bound) |
| A generic struct or enum | `struct Pair<T> { a: T, b: T }`, `enum Option<T> { Some(T), None }` |
| Its impl block | `impl<T> Pair<T> { .. }` |
| Methods only when `T` allows | `impl<T: Display> Pair<T> { .. }` |
| Methods for one concrete type | `impl Pair<f64> { .. }` |
| Give the type explicitly | `"5".parse::<i32>()`, `Vec::<u8>::new()` (turbofish) |
| A number as a parameter | `struct Buf<const N: usize>([u8; N])` |
| A type used only as a tag | `PhantomData<Unit>` |
| Implement a trait for many types | `impl<T: Display> MyTrait for T { .. }` (blanket impl) |

## Functions, structs and bounds

{{example generic_basics}}

## Const generics and type-level tags

Const generics put a number in the type. `PhantomData` lets you put a type in a struct without storing it, which is how a `Length<Feet>` can be kept apart from a `Length<Meters>` at compile time.

{{example generic_const}}

## Coming from Ruby or JavaScript

- Ruby and JavaScript are duck typed: any object with the right method works. Generics with bounds are duck typing checked at compile time; the bound lists the methods you rely on.
- TypeScript generics are close in syntax, but TypeScript erases them, while Rust compiles a specialized version for each type.

## Common compiler errors

**E0369 or E0599, operation or method not available for `T`.** The code uses `>`, `+` or a method that `T` is not known to have. Add the bound, such as `T: PartialOrd` or `T: Display`.

{{example generic_missing_bound}}

**E0308, mismatched types between two instantiations.** `Length<Meters>` and `Length<Feet>` are different types. This is the point of type-level tags.

{{example generic_unit_mismatch}}

**E0282, type annotations needed.** The compiler cannot infer `T`. Annotate the variable or use the turbofish.

## Under the hood

Generic code is monomorphized: `largest::<i32>` and `largest::<f64>` become two separate functions in the binary, each optimized for its type. That makes calls fast and inlinable, at the cost of compile time and binary size. When size matters more, `dyn Trait` gives one shared copy with a vtable, see [dyn and impl Trait](#/dyn-impl). `PhantomData` and unit structs are zero-sized, so the type-level tag costs no memory.

## Links

- [The Rust Book, 10.1: Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [Reference: const generics](https://doc.rust-lang.org/reference/items/generics.html#const-generics)
