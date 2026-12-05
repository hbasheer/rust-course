---
title: Closures
section: language
order: 100
roadmap: [Functions and Method Syntax]
summary: Anonymous functions that capture variables, Fn, FnMut, FnOnce and move.
---

A closure is an anonymous function that can use variables from the scope where it was written. Each closure has its own unnamed type, so functions accept them through the traits `Fn`, `FnMut` and `FnOnce`.

## Cheat sheet

| You want to | Write |
|---|---|
| A closure | `let add = \|a, b\| a + b;` |
| With types and a block | `\|x: i32\| -> i32 { x * 2 }` |
| No arguments | `\|\| println!("hi")` |
| Take ownership of captures | `move \|\| ..` (needed for threads and returned closures) |
| Accept a closure | `fn f(g: impl Fn(i32) -> i32)` or `fn f<G: Fn(i32) -> i32>(g: G)` |
| Return a closure | `fn f() -> impl Fn(i32) -> i32` |
| Store different closures | `Box<dyn Fn(i32) -> i32>` |
| A plain function works too | pass `double` where `impl Fn(i32) -> i32` is expected |

| Trait | The closure may | Can be called |
|---|---|---|
| `Fn` | read captured values | many times, even shared |
| `FnMut` | change captured values | many times, needs `mut` |
| `FnOnce` | move captured values out | once |

## Capturing and the Fn traits

The compiler picks the lightest capture that works: a shared borrow, then a mutable borrow, then a move. `move` forces moving everything the closure uses.

{{example closure_basics}}

## Storing closures

Two closures never have the same type, even with the same signature. To keep several in one collection, box them as `Box<dyn Fn(..)>`.

{{example closure_boxed}}

## Coming from Ruby or JavaScript

- Closures are like Ruby blocks and lambdas, or JavaScript arrow functions.
- The difference is ownership: a closure that outlives its scope, such as one passed to a thread or returned from a function, must `move` its captures.
- `Fn`, `FnMut` and `FnOnce` say what the closure does with what it captured, which JavaScript never tracks.

## Common compiler errors

**E0594 or E0596, cannot assign to a captured variable in an `Fn` closure.** The function asked for `Fn` but the closure changes its state. Make the parameter `impl FnMut()` and call it through a `mut` binding.

{{example closure_fnmut}}

**E0373, closure may outlive the current function.** Add `move` so the closure owns what it uses.

**E0525, expected a closure that implements `Fn`, but this closure only implements `FnOnce`.** The closure moves a captured value out. Clone it inside the closure, or accept `FnOnce`.

## Under the hood

A closure compiles to an anonymous struct holding its captures (references or owned values), with a `call` method. Passing it as `impl Fn` is monomorphized and usually inlined, so it costs the same as a hand-written loop. `Box<dyn Fn>` adds one heap allocation and a virtual call.

## Links

- [The Rust Book, 13.1: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [`Fn`](https://doc.rust-lang.org/std/ops/trait.Fn.html), [`FnMut`](https://doc.rust-lang.org/std/ops/trait.FnMut.html), [`FnOnce`](https://doc.rust-lang.org/std/ops/trait.FnOnce.html)
