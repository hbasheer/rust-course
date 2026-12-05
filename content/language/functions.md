---
title: Functions and methods
section: language
order: 60
roadmap: [Functions and Method Syntax, Impl Blocks]
summary: fn, return values, impl blocks, self, &self and &mut self.
---

Functions declare the type of every parameter and of the return value. The last expression in the body, without a semicolon, is the return value. Methods live in `impl` blocks and take `self` in one of three forms, which decide whether the method reads, changes or consumes the value.

## Cheat sheet

| You want to | Write |
|---|---|
| A function | `fn add(a: i32, b: i32) -> i32 { a + b }` |
| No return value | `fn log(s: &str) { .. }` (returns `()`) |
| Return early | `return x;` |
| Never returns | `fn fail() -> ! { panic!("..") }` |
| Methods on a type | `impl Point { fn len(&self) -> f64 { .. } }` |
| A constructor | `fn new(..) -> Self` inside `impl`, called `Point::new(..)` |
| Read the value | `&self` |
| Change the value | `&mut self` |
| Consume the value | `self` |
| A function as a parameter | `f: fn(i32) -> i32`, or a closure with `impl Fn(i32) -> i32` |
| Several `impl` blocks | allowed, often one per trait |

## Functions

{{example fn_basics}}

## Methods and impl blocks

`c.bump()` is sugar for `Counter::bump(&mut c)`. The compiler adds the `&` or `&mut` for you when calling a method.

{{example fn_methods}}

## Coming from Ruby or JavaScript

- There are no default arguments, no named arguments and no overloading. Use a struct of options, a builder, or several functions with different names.
- The implicit return of the last expression is like Ruby's, but it only works without a trailing semicolon.
- `self` is explicit and its form matters: `&self` is a read-only method, `&mut self` a mutating one, `self` one that uses the value up.

## Common compiler errors

**E0308, mismatched types, expected `i32`, found `()`.** A trailing semicolon after the last expression turns it into a statement. Remove it.

{{example fn_missing_return}}

**E0596, cannot borrow as mutable.** Calling a `&mut self` method needs a `let mut` variable.

## Under the hood

Methods are plain functions with the receiver as the first argument, so they cost nothing extra. Calls are resolved at compile time unless you go through a `dyn Trait`. Small functions are often inlined. `fn(i32) -> i32` is a function pointer; closures each have their own anonymous type, which is why parameters accepting closures use `impl Fn` or generics.

## Links

- [The Rust Book, 3.3: Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [The Rust Book, 5.3: Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)
