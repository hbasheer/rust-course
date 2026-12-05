---
title: HashSet and BTreeSet
section: collections
order: 30
roadmap: [Hashset, BTreeSet]
summary: Collections of unique values, and set operations.
---

A set holds each value at most once. `HashSet<T>` has O(1) membership checks and no order. `BTreeSet<T>` keeps values sorted. Both support union, intersection and difference.

## Cheat sheet

| You want to | Write |
|---|---|
| Create | `HashSet::new()`, `HashSet::from([1, 2])`, `iter.collect::<HashSet<_>>()` |
| Add | `s.insert(x)` returns `false` if it was already there |
| Check | `s.contains(&x)` |
| Remove | `s.remove(&x)` returns whether it was there |
| Both sets | `a.intersection(&b)` or `&a & &b` |
| Either set | `a.union(&b)` or `&a \| &b` |
| In `a` only | `a.difference(&b)` or `&a - &b` |
| In one but not both | `a.symmetric_difference(&b)` or `&a ^ &b` |
| Compare | `a.is_subset(&b)`, `a.is_superset(&b)`, `a.is_disjoint(&b)` |
| Remove duplicates from a Vec | `v.into_iter().collect::<HashSet<_>>()`, or `v.sort(); v.dedup();` |
| Sorted, with a range | `BTreeSet`, `s.range(a..b)`, `s.first()`, `s.last()` |

## Sets and set operations

{{example set_basics}}

## Coming from Ruby or JavaScript

- `HashSet` is Ruby's `Set` or JavaScript's `Set`.
- The operations return lazy iterators. Collect them when you need a new set.
- Elements need `Eq + Hash` for `HashSet` and `Ord` for `BTreeSet`, the same rules as map keys.

## Common compiler errors

**E0277, the trait `Hash` is not implemented.** Derive `PartialEq, Eq, Hash` on the element type, or use `BTreeSet` with `Ord`.

**E0599, no method `intersection` on `Vec`.** Set operations need sets. Collect into a `HashSet` first.

## Under the hood

`HashSet<T>` is a `HashMap<T, ()>`, and `BTreeSet<T>` is a `BTreeMap<T, ()>`. The empty value takes no space, so a set costs the same as a map without values.

## Links

- [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html) and [`BTreeSet`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html) in std
- [Choosing a collection](https://doc.rust-lang.org/std/collections/index.html#when-should-you-use-which-collection)
