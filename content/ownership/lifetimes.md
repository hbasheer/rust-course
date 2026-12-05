---
title: Lifetimes
section: ownership
order: 40
roadmap: [Lifetimes & Borrow Checker, Explicit Lifetime Annotations, Lifetime Elision Rules]
summary: What 'a means, when you must write it, and the elision rules.
---

A lifetime is the region of code where a reference is valid. The compiler infers almost all of them. You write one (`'a`) only when a function returns a reference or a struct holds one, and the compiler cannot tell which input it borrows from. A lifetime annotation never changes how long anything lives; it only describes how references relate.

## Cheat sheet

| You want to | Write |
|---|---|
| Output borrows from both inputs | `fn f<'a>(x: &'a str, y: &'a str) -> &'a str` |
| Output borrows from one input | `fn f<'a>(x: &'a str, y: &str) -> &'a str` |
| A struct holding a reference | `struct S<'a> { part: &'a str }` |
| Its impl block | `impl<'a> S<'a> { .. }` |
| Let the compiler name it | `impl S<'_> { .. }`, `fn f(x: &str) -> Thing<'_>` |
| Lives for the whole program | `&'static str` (string literals, leaked or constant data) |
| A generic that must not borrow short-lived data | `T: 'static` (common for threads and `tokio::spawn`) |
| One lifetime outlives another | `'a: 'b` |

## The elision rules

You can leave lifetimes out when these rules decide them:

1. Each input reference gets its own lifetime.
2. If there is exactly one input lifetime, it is given to every output reference.
3. If one of the inputs is `&self` or `&mut self`, its lifetime is given to every output reference.

If the output lifetime is still unknown after these rules, you must annotate.

{{example life_elision}}

## Explicit annotations

{{example life_annotations}}

## Coming from Ruby or JavaScript

- There is no equivalent, because a garbage collector keeps anything referenced alive. In Rust, a reference cannot outlive its owner, and lifetimes are how the compiler proves that.
- The usual way out of lifetime trouble is to own the data: store a `String` instead of a `&str` in your struct. Borrowing in structs is an optimization, not the default.

## Common compiler errors

**E0106, missing lifetime specifier.** The output reference could come from more than one input. Add `'a` to say which.

{{example life_missing}}

**E0597, borrowed value does not live long enough.** The value is dropped while a reference to it is still used. Keep the owner alive longer, or return an owned value.

{{example life_too_short}}

**E0716, temporary value dropped while borrowed.** You borrowed from a temporary, such as `&String::from("x")` stored in a variable. Bind the owned value to a variable first.

**E0621 or "lifetime may not live long enough".** A function promises a longer lifetime than one of its inputs has. Tie the output to the right input.

## Under the hood

Lifetimes exist only at compile time; they are erased before code generation. The borrow checker (NLL, non-lexical lifetimes) computes, for each reference, the set of program points where it is still used, and checks that the owner is alive and not mutably borrowed at those points.

## Links

- [The Rust Book, 10.3: Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Reference: lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)
