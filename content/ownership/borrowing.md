---
title: Borrowing and references
section: ownership
order: 20
roadmap: ["Borrowing, References and Slices"]
summary: Shared and mutable references, the borrow rules, and slices.
---

A reference lets you use a value without taking ownership of it. `&T` is a shared reference: read only, and you may have many. `&mut T` is a mutable reference: you may change the value, and you may have only one at a time. The compiler checks these rules, so data races and dangling pointers do not compile.

## The borrow rules

1. At any moment you can have either one `&mut T` or any number of `&T`, but not both.
2. A reference must never outlive the value it points to.

A borrow lasts until its last use, not until the end of the block.

## Cheat sheet

| You want to | Write |
|---|---|
| Lend read access | `f(&x)`, parameter `x: &T` |
| Lend write access | `f(&mut x)`, parameter `x: &mut T` (needs `let mut x`) |
| Read the value behind a reference | `*r` (often automatic, for example `r.len()`) |
| Write through a reference | `*r = 5;`, `*r += 1;` |
| Borrow part of a collection | `&v[1..3]`, `&s[..5]` |
| Two mutable halves of a slice | `let (a, b) = v.split_at_mut(i);` |
| Borrow a field and another field | allowed: `let a = &mut s.x; let b = &mut s.y;` |
| Take a value out from behind `&mut` | `std::mem::take(r)`, `std::mem::replace(r, new)`, `opt.take()` |

## Shared and mutable references

{{example borrow_basics}}

## Returning references and slices

A function can return a reference that points into one of its arguments. It cannot return a reference to a value it created, because that value is dropped when the function returns.

{{example borrow_slices}}

## Coming from Ruby or JavaScript

- Every object variable in Ruby or JavaScript is effectively a shared, mutable reference. Rust splits that into "many readers" or "one writer", which is what rules out a whole class of bugs, such as changing a list while iterating over it.
- When you would pass an object to a method that only reads it, pass `&x`. When the method changes it, pass `&mut x`.

## Common compiler errors

**E0499, cannot borrow as mutable more than once.** Use one mutable reference at a time, or split the data (`split_at_mut`, separate fields).

{{example borrow_two_mut}}

**E0502, cannot borrow as mutable because it is also borrowed as immutable.** A shared reference is still used after the mutable borrow starts. Move the last read earlier, or clone what you need.

**E0106, missing lifetime specifier, or E0515, cannot return reference to local variable.** You are returning a reference to something created inside the function. Return the owned value (`String`, `Vec`) instead.

{{example borrow_dangling}}

**E0596, cannot borrow as mutable.** The variable is not `mut`, or you only have `&T`. Add `mut` or take `&mut T`.

## Under the hood

A reference is a plain pointer, the same size as a C pointer (two words for slices and `&str`). The rules are checked entirely at compile time and leave nothing in the binary. Because `&mut T` is guaranteed unique, the compiler can optimize more aggressively than C, which has to assume pointers may alias.

## Links

- [The Rust Book, 4.2: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [The Rust Book, 4.3: The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
