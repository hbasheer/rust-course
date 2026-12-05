---
title: Control flow
section: language
order: 50
roadmap: [Control Flow and Constructs]
summary: if, loop, while, for, ranges, labels, break with a value.
---

`if`, `match` and `loop` are expressions that produce values. `for` walks anything that can be turned into an iterator. There is no C-style `for (i = 0; ...)` and no `do while`.

## Cheat sheet

| You want to | Write |
|---|---|
| Branch | `if x > 0 { .. } else if x < 0 { .. } else { .. }` |
| Pick a value | `let s = if ok { "yes" } else { "no" };` |
| Loop forever | `loop { .. }` |
| Loop and return a value | `let v = loop { break 42; };` |
| Loop while true | `while n < 10 { .. }` |
| Loop over a range | `for i in 0..n` (excludes `n`), `for i in 0..=n` (includes it) |
| Backwards, or in steps | `(0..n).rev()`, `(0..n).step_by(2)` |
| With the index | `for (i, x) in v.iter().enumerate()` |
| Skip or stop | `continue`, `break` |
| Leave nested loops | `'outer: for .. { break 'outer; }` |
| Loop while a pattern matches | `while let Some(x) = stack.pop() { .. }` |
| Branch on a pattern | `if let Some(x) = opt { .. }` (see [pattern matching](#/pattern-matching)) |

## if and loops

{{example control_if_loops}}

## Iterating over collections

`for x in v` moves the elements out of `v`. `for x in &v` borrows them and `for x in &mut v` lets you change them.

{{example control_iterate}}

## Coming from Ruby or JavaScript

- Conditions must be `bool`. There is no truthiness, so `if list.len()` does not compile.
- No parentheses around the condition, braces are always required.
- `for x in &v` is like Ruby's `each` or JavaScript's `for...of`. Chains like `map` and `filter` are iterator methods, see [iterators](#/iterators).

## Common compiler errors

**E0308, `if` and `else` have incompatible types.** When `if` is used as a value, every branch must produce the same type.

{{example control_if_types}}

**E0382, use of moved value after a `for` loop.** `for x in v` consumed `v`. Loop over `&v` instead.

## Under the hood

`for x in v` is sugar for calling `IntoIterator::into_iter(v)` and then `next()` until it returns `None`. Ranges like `0..n` are iterators themselves, and the compiler turns these loops into the same machine code as a hand-written counter.

## Links

- [The Rust Book, 3.5: Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [Reference: loop expressions](https://doc.rust-lang.org/reference/expressions/loop-expr.html)
