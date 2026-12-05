---
title: HashMap and BTreeMap
section: collections
order: 20
roadmap: [Hashmap, BTreeMap]
summary: Key-value maps, the entry API, and sorted maps.
---

`HashMap<K, V>` maps keys to values with O(1) lookups and no order. `BTreeMap<K, V>` keeps keys sorted, supports range queries, and has O(log n) lookups. Lookups return `Option`, because the key may be missing.

## Cheat sheet

| You want to | Write |
|---|---|
| Create | `HashMap::new()`, `HashMap::from([("a", 1)])`, `pairs.into_iter().collect()` |
| Insert or replace | `m.insert(k, v)` returns the old value as `Option` |
| Read | `m.get(&k)` returns `Option<&V>`, `m[&k]` panics when missing |
| Change in place | `if let Some(v) = m.get_mut(&k) { *v += 1 }` |
| Insert if missing | `m.entry(k).or_insert(v)`, `.or_insert_with(\|\| ..)`, `.or_default()` |
| Count or group | `*m.entry(k).or_insert(0) += 1`, `m.entry(k).or_default().push(x)` |
| Check | `m.contains_key(&k)` |
| Remove | `m.remove(&k)` returns `Option<V>` |
| Iterate | `for (k, v) in &m`, `m.keys()`, `m.values()`, `m.values_mut()` |
| Sorted keys | use `BTreeMap`, or collect into a `Vec` and sort |
| A key range (BTreeMap) | `m.range(a..b)`, `m.first_key_value()`, `m.last_key_value()` |

## HashMap and the entry API

The order of a `HashMap` changes from run to run. Sort when you print or compare.

{{example map_hashmap}}

## BTreeMap: sorted keys

{{example map_btreemap}}

## Coming from Ruby or JavaScript

- `HashMap` is Ruby's `Hash` or JavaScript's `Map`, but every key has one type and every value has one type. Ruby hashes keep insertion order; `HashMap` does not.
- `m.get(k)` returns `Option`, the Rust version of a lookup that may give `nil` or `undefined`.
- `entry(k).or_insert(0)` replaces `h[k] ||= 0` and `Hash.new(0)`.

## Common compiler errors

**E0308, expected `i32`, found `Option<&i32>`.** `get` returns an `Option` of a reference. Use `copied().unwrap_or(0)`, a `match`, or `if let`.

{{example map_missing_key}}

**E0277, the trait `Hash` is not implemented.** Keys need `Eq + Hash` (`HashMap`) or `Ord` (`BTreeMap`). Add `#[derive(PartialEq, Eq, Hash)]` to your key type. `f64` cannot be a key.

**E0502 while iterating.** You cannot insert into a map while looping over it. Collect the changes first, then apply them.

## Under the hood

`HashMap` uses SwissTable open addressing and hashes with SipHash, which resists hash-flooding attacks but is slower than simpler hashes; crates such as `ahash` or `rustc-hash` swap in a faster hasher. The random seed is why the iteration order changes between runs. `BTreeMap` is a B-tree with several keys per node, which is cache friendly.

## Links

- [The Rust Book, 8.3: Hash Maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
- [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) and [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) in std
