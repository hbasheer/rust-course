---
title: Box
section: concurrency
order: 10
roadmap: [Box]
summary: An owned pointer to a value on the heap, for recursive types and trait objects.
---

`Box<T>` puts a value on the heap and owns it. When the box is dropped, the value is too. It is the simplest smart pointer: one owner, no counting, no locking. You need it for recursive types, for trait objects (`Box<dyn Trait>`), and to move large values without copying them.

## Cheat sheet

| You want to | Write |
|---|---|
| Put a value on the heap | `let b = Box::new(x);` |
| Use the value | `*b`, or call methods directly: `b.len()` |
| A recursive type | `enum Tree { Leaf, Node(Box<Tree>, Box<Tree>) }` |
| A trait object | `Box<dyn Trait>`, `Vec<Box<dyn Trait>>` |
| Any error | `Box<dyn std::error::Error>` |
| A fixed string or slice | `Box<str>`, `Box<[T]>` (no spare capacity) |
| Take the value back out | `let x = *b;` |
| Leak it for a `'static` reference | `Box::leak(b)` (never freed) |

## Using Box

{{example box_basics}}

## Coming from Ruby or JavaScript

- Every object in Ruby and JavaScript is already behind a pointer on the heap. In Rust you choose: values are inline by default, and `Box` is the explicit way to put one on the heap.
- You rarely need `Box` for plain data. `Vec`, `String` and `HashMap` already keep their contents on the heap.

## Common compiler errors

**E0072, recursive type has infinite size.** Put the recursive field in a `Box`, so the type holds a pointer instead of itself.

{{example box_recursive}}

**E0277, the size cannot be known at compile time.** `dyn Trait` and `str` have no fixed size. Use `Box<dyn Trait>` or `Box<str>`.

## Under the hood

A `Box<T>` is one pointer, the same size as `&T`. `Box::new` allocates with the global allocator, and the compiler frees the memory when the box goes out of scope. `Box<dyn Trait>` is two words, the pointer and a vtable pointer. Note that `Box::new([0u8; N])` builds the array on the stack first in debug builds; for very large buffers prefer `vec![0u8; N]`.

## Links

- [The Rust Book, 15.1: Using Box<T>](https://doc.rust-lang.org/book/ch15-01-box.html)
- [`Box` in std](https://doc.rust-lang.org/std/boxed/struct.Box.html)
