---
title: Ownership
section: ownership
order: 10
roadmap: [Ownership Rules & Memory Safety]
summary: Every value has one owner, moves, Copy, Clone and Drop.
---

Every value has exactly one owner. Assigning it or passing it to a function moves ownership, and the old name can no longer be used. When the owner goes out of scope, the value is dropped and its memory freed. Small plain values such as integers are `Copy`, so they are copied instead of moved.

## The three rules

1. Each value has one owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value is dropped.

## Cheat sheet

| You want to | Write |
|---|---|
| Hand a value over | `let b = a;` or `f(a)` (a move) |
| Keep using the original | `f(&a)` (borrow), or `f(a.clone())` (copy the data) |
| Get it back from a function | return it: `fn f(s: String) -> String` |
| Make your type copy implicitly | `#[derive(Clone, Copy)]` (all fields must be `Copy`) |
| Make it duplicable on request | `#[derive(Clone)]`, then `.clone()` |
| Run code when it is dropped | `impl Drop for T { fn drop(&mut self) { .. } }` |
| Drop it now | `drop(x)` |
| Share ownership | `Rc<T>` or `Arc<T>`, see [Rc and RefCell](#/rc-refcell) |

`Copy` types: all integers and floats, `bool`, `char`, shared references `&T`, and tuples or arrays made only of `Copy` types. `String`, `Vec`, `Box` and anything that owns heap memory are not `Copy`.

## Move, clone and Copy

{{example own_move_copy}}

## Drop order

Values are dropped at the end of their scope, in reverse order of creation. This is how files, locks and sockets close themselves: there is no `finally` and no garbage collector.

{{example own_drop}}

## Coming from Ruby or JavaScript

- In Ruby and JavaScript, `b = a` makes two names for one object, and a garbage collector frees it later. In Rust `let b = a;` transfers ownership and `a` is gone.
- `.clone()` is an explicit deep copy, like Ruby's `dup` or `structuredClone`, and it is visible in the code because it costs something.
- Instead of `ensure` or `finally`, cleanup goes in `Drop` and runs automatically.

## Common compiler errors

**E0382, borrow of moved value.** The value was moved earlier. Borrow it (`&names`), clone it, or restructure so the move happens last.

{{example own_use_after_move}}

**E0507, cannot move out of borrowed content.** You tried to take ownership of something you only borrowed, such as a field behind `&self`. Clone it, return a reference, or use `std::mem::take` with `&mut`.

**E0505, cannot move out of `x` because it is borrowed.** A reference to `x` is still in use when `x` is moved.

## Under the hood

A move copies the few bytes on the stack (for a `String`, the pointer, capacity and length) and the compiler then forbids the old name. No heap data is copied and nothing is reference counted, so moves are cheap. `Clone` copies the heap data too. The compiler inserts the `drop` calls itself, at the end of each scope, based on which names still own a value.

## Links

- [The Rust Book, 4.1: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [`Drop`](https://doc.rust-lang.org/std/ops/trait.Drop.html), [`Copy`](https://doc.rust-lang.org/std/marker/trait.Copy.html), [`Clone`](https://doc.rust-lang.org/std/clone/trait.Clone.html)
