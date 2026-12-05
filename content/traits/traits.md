---
title: Traits
section: traits
order: 10
roadmap: [Traits, Traits & Generics, Trait Definitions & Implementations]
summary: Shared behaviour: required and default methods, associated items, supertraits.
---

A trait is a set of methods a type promises to provide, like an interface. Types implement traits with `impl Trait for Type`. Traits can have default method bodies, associated constants and types, and functions without `self`. Generic code then works with any type that implements the trait.

## Cheat sheet

| You want to | Write |
|---|---|
| Define | `trait Speak { fn speak(&self) -> String; }` |
| A default method | `fn hello(&self) -> String { format!("hi, {}", self.speak()) }` inside the trait |
| Implement | `impl Speak for Dog { fn speak(&self) -> String { .. } }` |
| Call | `dog.speak()`, or `Speak::speak(&dog)` |
| A constructor in a trait | `fn new() -> Self;` called as `T::new()` |
| A constant in a trait | `const MAX: u32;` |
| Require another trait | `trait Loud: Named { .. }` |
| Implement for a foreign type | `impl MyTrait for i32` (allowed: your trait) |
| Use it in a function | `fn f(x: &impl Speak)`, see [generics](#/generics) |
| Mix types in one list | `Vec<Box<dyn Speak>>`, see [dyn and impl Trait](#/dyn-impl) |
| Get common traits for free | `#[derive(Debug, Clone, PartialEq)]`, see [standard traits](#/std-traits) |

## Required and default methods

{{example trait_basics}}

## Associated functions, constants and supertraits

{{example trait_static}}

## Coming from Ruby or JavaScript

- A trait is like a TypeScript interface that can also carry default method bodies, or a Ruby module mixed in, except the compiler checks that every required method exists.
- There is no inheritance between structs. Shared behaviour goes in a trait, shared data goes in a field.
- You can add methods to existing types, including `i32` or `String`, by implementing your own trait for them. Unlike Ruby monkey patching, the methods only exist where the trait is in scope.

## Common compiler errors

**E0046, not all trait items implemented.** Write every required method; only methods with a default body may be left out.

{{example trait_missing_method}}

**E0599, no method named `x` found.** The trait is not in scope. Add `use path::to::Trait;`.

**E0117, only traits defined in the current crate can be implemented for types defined outside of the crate.** This is the orphan rule: either the trait or the type must be yours. Wrap the foreign type in a newtype (`struct MyVec(Vec<i32>)`).

## Under the hood

Calling a trait method on a concrete type, or through a generic, is resolved at compile time and can be inlined, so traits cost nothing by default. Only `dyn Trait` uses a vtable, a table of function pointers looked up at run time. The orphan rule exists so that two crates can never provide conflicting implementations of the same trait for the same type.

## Links

- [The Rust Book, 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Reference: traits](https://doc.rust-lang.org/reference/items/traits.html)
