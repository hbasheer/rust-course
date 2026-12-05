---
title: Iterators
section: language
order: 110
roadmap: [Functions and Method Syntax]
summary: iter, into_iter, map, filter, collect and the rest of the adapters.
---

An iterator produces values one at a time through `next()`. Adapters such as `map` and `filter` build a lazy pipeline, and a consumer such as `collect`, `sum` or a `for` loop runs it. Pipelines compile to the same code as a hand-written loop.

## Cheat sheet

| You want to | Write |
|---|---|
| Borrow each element | `v.iter()` gives `&T` |
| Change each element | `v.iter_mut()` gives `&mut T` |
| Take the elements | `v.into_iter()` gives `T` and consumes `v` |
| Transform | `.map(\|x\| ..)` |
| Keep some | `.filter(\|x\| ..)` |
| Transform and keep | `.filter_map(\|x\| ..)` returning `Option` |
| Into a collection | `.collect::<Vec<_>>()`, or annotate the variable |
| Totals | `.sum()`, `.product()`, `.count()`, `.min()`, `.max()` |
| Search | `.find(..)`, `.position(..)`, `.any(..)`, `.all(..)` |
| Reduce | `.fold(init, \|acc, x\| ..)`, `.reduce(..)` |
| With the index | `.enumerate()` |
| Pair two | `.zip(other)` |
| Flatten | `.flatten()`, `.flat_map(..)` |
| Part of it | `.take(n)`, `.skip(n)`, `.take_while(..)`, `.skip_while(..)`, `.step_by(n)` |
| Join two | `.chain(other)` |
| Backwards | `.rev()` |
| Split in two | `.partition(\|x\| ..)` |
| Peek ahead | `.peekable()` then `.peek()` |
| Collect, failing on the first error | `.collect::<Result<Vec<_>, _>>()` |

## Adapters and consumers

{{example iter_adapters}}

## zip, flatten, partition and friends

{{example iter_more}}

## Writing your own iterator

Implement `Iterator` with one method, `next`, and every adapter comes for free.

{{example iter_custom}}

## Coming from Ruby or JavaScript

- `map`, `filter`, `find`, `any?`, `all?`, `reduce` and `each_with_index` all exist, under similar names.
- Rust's adapters are lazy, like Ruby's `.lazy`. Nothing runs until a consumer pulls values, so `(1..).map(..)` on an infinite range is fine.
- `collect` must know the target type: `Vec`, `HashMap`, `String`, `HashSet` and more all work.

## Common compiler errors

**E0282 or E0283, type annotations needed.** `collect()` can build many types. Write `let v: Vec<i32> = ..` or `.collect::<Vec<_>>()`.

{{example iter_collect_type}}

**E0599, `map` is not an iterator.** You called an iterator method on a `Vec`. Add `.iter()` or `.into_iter()` first.

**Unused iterator warning.** `v.iter().map(..);` does nothing because no consumer pulls it. Use a `for` loop for side effects.

## Under the hood

Each adapter is a small struct wrapping the previous iterator, so `v.iter().map(f).filter(g)` is a nested type that the compiler inlines into one loop. Bounds checks usually disappear because the iterator knows where the data ends. `iter()` on a `Vec<T>` yields `&T`, which is why closures often see `&x` or `&&x`.

## Links

- [The Rust Book, 13.2: Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [`Iterator` in std](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
