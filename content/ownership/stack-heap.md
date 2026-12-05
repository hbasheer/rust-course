---
title: Stack and heap
section: ownership
order: 30
roadmap: ["Deep Dive: Stack vs Heap"]
summary: Where values live, what that costs, and how to tell from the type.
---

Local variables live on the stack: fast, fixed size, freed automatically when the function returns. Data whose size changes or is only known at run time lives on the heap, and a small handle on the stack (a pointer, often with a length and capacity) owns it. In Rust you can tell from the type which is which.

## Cheat sheet

| Type | Where the data is | Size of the stack part (64-bit) |
|---|---|---|
| `i32`, `f64`, `bool`, `char` | stack | 4, 8, 1, 4 |
| `struct`, tuple, `[T; N]` | inline, wherever the value is | sum of the fields, plus padding |
| `Box<T>` | heap | 8 (one pointer) |
| `String`, `Vec<T>` | heap buffer | 24 (pointer, capacity, length) |
| `&T`, `&mut T` | points elsewhere | 8 |
| `&str`, `&[T]` | points elsewhere | 16 (pointer, length) |
| `Rc<T>`, `Arc<T>` | heap, with counters | 8 |
| `HashMap`, `BTreeMap` | heap | 48 and 24 |

| You want to | Write |
|---|---|
| Put a value on the heap | `Box::new(x)` |
| See a type's stack size | `std::mem::size_of::<T>()` |
| Avoid repeated allocations | `Vec::with_capacity(n)`, reuse buffers with `clear()` |

## Sizes in practice

{{example stack_heap}}

## Coming from Ruby or JavaScript

- In Ruby and JavaScript nearly everything is a heap object behind a pointer, managed by a garbage collector. In Rust a struct or array is stored inline unless you box it, so a `Vec<Point>` is one contiguous block of points, not a list of pointers.
- Heap memory is freed exactly when its owner is dropped, so memory use is predictable and there are no GC pauses.

## Common compiler errors

**E0072, recursive type has infinite size.** A type that contains itself directly, such as a tree node holding a node, has no fixed size. Put the recursive part behind a pointer: `Box<Node>`, `Vec<Node>` or `Option<Box<Node>>`.

**E0277, the size for values of type `str` or `dyn Trait` cannot be known at compile time.** Unsized types must sit behind a pointer: `&str`, `Box<str>`, `&dyn Trait`, `Box<dyn Trait>`.

## Under the hood

Each thread has its own stack, 8 MiB for the main thread on Linux and 2 MiB by default for threads spawned by Rust; very deep recursion overflows it. The heap is managed by the system allocator, and you can swap in another one with `#[global_allocator]`. Moving a value copies only its stack part, so moving a `Vec` of a million elements copies 24 bytes.

## Links

- [The Rust Book, 4.1: the stack and the heap](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#the-stack-and-the-heap)
- [`std::mem::size_of`](https://doc.rust-lang.org/std/mem/fn.size_of.html)
