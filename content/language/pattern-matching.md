---
title: Pattern matching
section: language
order: 90
roadmap: [Pattern Matching & Destructuring]
summary: match, if let, let else, guards, ranges, bindings and destructuring.
---

Patterns describe the shape of a value and pull pieces out of it. They appear in `match`, `if let`, `while let`, `let`, function parameters and `for` loops. A `match` must cover every possible value.

## Cheat sheet

| Pattern | Matches |
|---|---|
| `5` | the literal 5 |
| `1 \| 2` | either value |
| `1..=9` | an inclusive range (also `'a'..='z'`) |
| `x` | anything, and binds it to `x` |
| `_` | anything, binds nothing |
| `n if n > 0` | anything, when the guard is true |
| `n @ 1..=9` | the range, and binds the value to `n` |
| `Some(v)`, `Err(e)` | an enum variant, binding its data |
| `Point { x, y: 0 }` | a struct, with `y` equal to 0 |
| `Point { x, .. }` | a struct, ignoring the other fields |
| `(a, _, c)` | a tuple |
| `[first, .., last]` | an array or slice |
| `[head, rest @ ..]` | a slice, with the tail bound to `rest` |
| `&x` | a reference, binding the value |

| You want to | Write |
|---|---|
| Handle all cases | `match v { .. }` |
| Handle one case | `if let Some(x) = v { .. } else { .. }` |
| Bind or leave the function | `let Some(x) = v else { return; };` |
| Loop while it matches | `while let Some(x) = stack.pop() { .. }` |
| A bool from a pattern | `matches!(v, Some(1..=5))` |

## match, guards and ranges

Arms are tried from top to bottom, and the first match wins.

{{example match_patterns}}

## Destructuring

{{example match_destructure}}

## Coming from Ruby or JavaScript

- `match` is a far stronger `case` or `switch`: no fall-through, it returns a value, and it checks that you covered every case.
- Destructuring works like JavaScript's `const { x, y } = p` and `const [a, ...rest] = arr`, and it nests.
- Ruby 3's `case ... in` pattern matching is the closest relative.

## Common compiler errors

**E0004, non-exhaustive patterns.** Add the missing case or a final `_` arm. See [enums](#/enums).

**E0308, mismatched types in a pattern.** The pattern must have the type of the value being matched.

{{example match_unreachable_type}}

**Unreachable pattern warning.** An arm after a catch-all `_` or `x` never runs. Move the catch-all to the end.

## Under the hood

The compiler turns a `match` into jump tables or comparison trees, often as fast as a hand-written `if` chain. When matching on a reference, Rust's binding modes bind fields as references automatically, which is why `match &event` gives `x: &i32` without writing `&` in the pattern.

## Links

- [The Rust Book, 19: Patterns and Matching](https://doc.rust-lang.org/book/ch19-00-patterns.html)
- [Reference: patterns](https://doc.rust-lang.org/reference/patterns.html)
