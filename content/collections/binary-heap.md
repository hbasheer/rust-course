---
title: BinaryHeap
section: collections
order: 50
roadmap: [Binary Heap]
summary: A priority queue that always hands out the largest element.
---

`BinaryHeap<T>` is a priority queue: `pop` always returns the largest element. Wrap values in `std::cmp::Reverse` for a min-heap. Elements need `Ord`.

## Cheat sheet

| You want to | Write |
|---|---|
| Create | `BinaryHeap::new()`, `BinaryHeap::from(vec)` (O(n)) |
| Add | `h.push(x)` (O(log n)) |
| Take the largest | `h.pop()` returns `Option<T>` (O(log n)) |
| Look at the largest | `h.peek()` (O(1)) |
| Smallest first | push `Reverse(x)`, unwrap with `\|Reverse(x)\| x` |
| Order by a field | derive `Ord` with that field first, or implement `Ord` |
| All in sorted order | `h.into_sorted_vec()` (ascending) |
| Size | `h.len()`, `h.is_empty()` |

## Max-heap, min-heap and priorities

`#[derive(Ord)]` compares fields in the order they are declared, so putting `priority` first makes it the sort key.

{{example heap_basics}}

## Coming from Ruby or JavaScript

- Neither language has a built-in heap. Sorting an array each time is the usual workaround, at O(n log n) per insert.
- Typical uses: scheduling by priority, Dijkstra's shortest path (with `Reverse` on the distance), and keeping the top k items.

## Common compiler errors

**E0277, the trait `Ord` is not implemented for `f64`.** Floats are only `PartialOrd`. Wrap them in a type that implements `Ord` (for example with `total_cmp`), or store integers such as cents.

**E0277 for your own struct.** Add `#[derive(PartialEq, Eq, PartialOrd, Ord)]`, or implement `Ord` by hand to choose the ordering.

## Under the hood

The heap is a `Vec` arranged as an implicit binary tree: the children of index `i` are at `2i + 1` and `2i + 2`. `push` and `pop` swap an element up or down one path, which is why they are O(log n). Iterating with `.iter()` visits elements in heap order, not sorted order.

## Links

- [`BinaryHeap` in std](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html)
- [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)
