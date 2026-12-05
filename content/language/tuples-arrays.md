---
title: Tuples, arrays and slices
section: language
order: 30
roadmap: [Tuple, Array]
summary: Fixed groups of values, fixed-length arrays, and slices that view them.
---

A tuple groups a fixed number of values of different types. An array holds a fixed number of values of one type, and its length is part of the type. A slice `&[T]` is a view into a run of elements from an array, a `Vec` or another slice. Use `Vec<T>` when the length changes.

## Cheat sheet

| You want to | Write |
|---|---|
| A tuple | `let t = (1, "a", 2.0);` then `t.0`, `t.1` |
| Unpack it | `let (n, s, f) = t;` |
| Return several values | `fn f() -> (i32, bool)` |
| The unit value | `()`, what a function without a return value returns |
| An array | `let a = [1, 2, 3];` type `[i32; 3]` |
| Repeat a value | `[0; 100]` |
| Index | `a[0]` (panics when out of range), `a.get(9)` (returns `Option`) |
| A slice of it | `&a[1..]`, `&a[..2]`, `&a[1..3]` |
| Take any run of elements | parameter type `&[T]` |
| Mutate through a slice | `&mut [T]`, for example `a.sort()` |

## Tuples and arrays

{{example tuples_arrays}}

## Slices

A function that takes `&[T]` accepts arrays, vectors and parts of them. Slices bring the shared methods: `len`, `iter`, `contains`, `split_at`, `windows`, `chunks`, `sort`, `binary_search` and more.

{{example slices_basics}}

## Coming from Ruby or JavaScript

- An array literal in Ruby or JavaScript is a growable list. In Rust that is `vec![...]`. A Rust array never grows.
- Out-of-range indexing panics instead of returning `nil` or `undefined`. Use `.get(i)` when the index may be out of range.
- Tuples replace small ad hoc objects for returning several values.

## Common compiler errors

**E0308, mismatched types on an array.** The length is part of the type, so `[u8; 3]` cannot hold four elements.

{{example array_length}}

## Under the hood

An array is stored inline: `[u8; 4]` is 4 bytes on the stack, with no pointer. A slice reference `&[T]` is a fat pointer of two words, address and length, just like `&str`. Indexing checks the bounds at run time; iterators usually let the compiler remove that check.

## Links

- [The Rust Book, 3.2: compound types](https://doc.rust-lang.org/book/ch03-02-data-types.html#compound-types)
- [Slice methods in std](https://doc.rust-lang.org/std/primitive.slice.html)
