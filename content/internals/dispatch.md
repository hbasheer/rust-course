---
title: Dispatch and monomorphization
section: internals
order: 40
roadmap: [Generics & Type-Level Programming]
summary: How generic code becomes one copy per type, how dyn Trait calls go through vtables, and the trade-offs.
---

Generic functions are compiled once for each concrete type they are used with (monomorphization), so calls are direct and can be inlined. `dyn Trait` keeps one copy of the code and finds methods at run time through a vtable, a table of function pointers stored next to the data pointer. Choosing between them is a trade of speed and inlining against code size and flexibility.

## Cheat sheet

| | Generics, `impl Trait` | `dyn Trait` |
|---|---|---|
| Resolved | at compile time | at run time, through a vtable |
| Code size | one copy per type used | one copy |
| Inlining | yes | no |
| Pointer size | normal | fat: data pointer plus vtable pointer |
| Mixed types in one collection | no | yes |
| Trait requirements | any trait | dyn-compatible traits only |

| You want to | Write |
|---|---|
| See which copy runs | `std::any::type_name::<T>()` |
| See the generated code | `cargo asm`, or the Playground's ASM view |
| Limit code bloat in a big generic function | make a thin generic wrapper that calls a non-generic inner function |
| Function pointers | `fn(i32) -> i32` (one word, no captures) |

## Static and dynamic dispatch side by side

{{example dispatch_mono}}

## What a vtable holds

For `&dyn Speak` pointing at a `Dog`, the vtable holds the `Dog`'s size, its alignment, a pointer to its `drop` function, and a pointer to `<Dog as Speak>::speak`. There is one vtable per (type, trait) pair, created at compile time; the fat pointer just carries its address. A call `animal.speak()` loads the function pointer from the vtable and calls it.

## Coming from Ruby or JavaScript

- Every Ruby and JavaScript method call is dynamic, found at run time by name and cached by the VM. Rust's default, generics, removes that lookup entirely; `dyn` brings back a cheaper, fixed-offset version of it when you ask for it.

## Common errors

**E0038, the trait is not dyn compatible.** Methods returning `Self` or taking generic parameters cannot go in a vtable. Add `where Self: Sized` to those methods, or use generics.

**Long compile times or large binaries.** Heavy generics are instantiated many times. Use `dyn` at boundaries where speed does not matter, or the thin-wrapper pattern above.

## Under the hood

The compiler collects every concrete instantiation it needs (a "mono item") and generates LLVM code for each. Identical copies can be merged by the linker. Calls through `dyn` cannot be inlined, but they cost only an indirect call, usually a few nanoseconds; inlining matters mostly in tight loops.

## Links

- [Reference: trait objects](https://doc.rust-lang.org/reference/types/trait-object.html) and [rustc dev guide: monomorphization](https://rustc-dev-guide.rust-lang.org/backend/monomorph.html)
