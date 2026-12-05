---
title: Vec
section: collections
order: 10
roadmap: [Vector]
summary: The growable array, and the one collection to reach for first.
---

`Vec<T>` is a growable array on the heap. It is the default collection: use it unless you need lookups by key (`HashMap`), uniqueness (`HashSet`) or cheap insertion at the front (`VecDeque`). Everything that works on slices, such as `sort`, `contains` and `iter`, works on a `Vec`.

## Cheat sheet

| You want to | Write |
|---|---|
| Create | `Vec::new()`, `vec![1, 2, 3]`, `vec![0; n]`, `Vec::with_capacity(n)` |
| Add at the end | `v.push(x)`, `v.extend(other)`, `v.append(&mut other)` |
| Remove from the end | `v.pop()` returns `Option<T>` |
| Insert or remove at an index | `v.insert(i, x)`, `v.remove(i)` (both shift, O(n)) |
| Remove fast, order not kept | `v.swap_remove(i)` |
| Read | `v[i]` (panics), `v.get(i)` (returns `Option`), `v.first()`, `v.last()` |
| Keep matching elements | `v.retain(\|x\| ..)` |
| Sort | `v.sort()`, `v.sort_by(\|a, b\| ..)`, `v.sort_by_key(\|x\| ..)`, `v.sort_unstable()` |
| Remove consecutive duplicates | `v.dedup()` (sort first for all duplicates) |
| Search a sorted Vec | `v.binary_search(&x)` |
| Take a range out | `v.drain(a..b)` |
| Split | `v.split_off(i)`, `v.chunks(n)`, `v.split_at(i)` |
| Empty it | `v.clear()`, `v.truncate(n)` |
| Pass it to a function | as `&[T]` or `&mut [T]`, not `&Vec<T>` |

## Common operations

{{example vec_basics}}

## Capacity and sorting

A `Vec` keeps spare capacity and doubles it when full, so `push` is O(1) on average. Reserve upfront with `with_capacity` when you know the size.

{{example vec_capacity}}

## Coming from Ruby or JavaScript

- `vec![..]` is the equivalent of `[...]` in Ruby or JavaScript. All elements must have one type; use an enum when they differ.
- `push`, `pop`, `insert`, `retain` (Ruby's `select!`, JavaScript's `filter` in place) and `sort` exist. `map` and friends are on the iterator: `v.iter().map(..)`.
- Indexing out of range panics. There is no negative index; use `v.last()` or `v[v.len() - 1]`.

## Common compiler errors

**E0502, cannot borrow as mutable because it is also borrowed as immutable.** A reference into the `Vec` is still in use while you push. Pushing may move the buffer, which would leave the reference dangling. Finish using the reference first, or store an index instead.

{{example vec_borrow_push}}

**E0277, the type `[T]` cannot be indexed by `i32`.** Indexes are `usize`. Convert with `i as usize`, or keep the counter as `usize`.

## Under the hood

A `Vec` is three words on the stack: a pointer to the heap buffer, the capacity and the length, the same layout as `String`. Growing allocates a new buffer and moves the elements, which is why references into a `Vec` cannot survive a `push`. `Vec::new()` does not allocate until the first push.

## Links

- [The Rust Book, 8.1: Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html)
- [`Vec` in std](https://doc.rust-lang.org/std/vec/struct.Vec.html)
