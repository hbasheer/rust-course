---
title: Integers, floats, bool and char
section: language
order: 20
roadmap: [Integers, Floats, Boolean, Character]
summary: The scalar types, overflow, and converting between numbers.
---

Rust has fixed-size integers, two float sizes, `bool` and a 4-byte Unicode `char`. Numbers never convert implicitly: mixing `i32` and `i64` is an error until you convert one side.

## Cheat sheet

| Type | Size | Notes |
|---|---|---|
| `i8` `i16` `i32` `i64` `i128` | 1 to 16 bytes | signed, `i32` is the default |
| `u8` `u16` `u32` `u64` `u128` | 1 to 16 bytes | unsigned |
| `isize` `usize` | pointer size | `usize` indexes collections |
| `f32` `f64` | 4, 8 bytes | `f64` is the default |
| `bool` | 1 byte | `true`, `false` |
| `char` | 4 bytes | one Unicode scalar value, `'a'`, `'ج'` |

| You want to | Write |
|---|---|
| Readable literals | `1_000_000`, `0xff`, `0o17`, `0b1010`, `5u8`, `2.0f32` |
| Overflow on purpose | `x.wrapping_add(1)` |
| Detect overflow | `x.checked_add(1)` returns `Option` |
| Clamp at the limit | `x.saturating_sub(1)` |
| Convert, may lose data | `x as u8` |
| Convert, checked | `u8::try_from(x)` returns `Result` |
| Convert, lossless | `i64::from(x)` or `x.into()` |
| Parse a string | `"42".parse::<i32>()` |

## Integers and overflow

In a debug build, arithmetic that overflows panics. In a release build it wraps. Use the `checked_`, `wrapping_` and `saturating_` methods when overflow is possible, so the behaviour is the same in both.

{{example types_integers}}

## Floats, bool and char

{{example types_floats_bool_char}}

## Converting between numbers

`as` never fails: it truncates or wraps. Prefer `from` for lossless conversions and `try_from` when the value might not fit.

{{example types_casting}}

## Coming from Ruby or JavaScript

- JavaScript has one number type (a 64-bit float) and Ruby integers grow without limit. Rust integers have a fixed size and overflow.
- Integer division truncates toward zero: `7 / 2` is `3` and `-7 / 2` is `-3`.
- There is no truthiness. `if count` does not compile; write `if count > 0`.

## Common compiler errors

**E0308, mismatched types.** An `i32` is not passed where an `i64` is expected. Convert it with `i64::from(price)` or `price.into()`.

{{example types_mixed}}

**E0277, cannot add a float to an integer.** Write the literal as a float (`1.0 + 2.0`) or convert with `as f64`.

{{example types_int_float}}

## Under the hood

Integers are stored in two's complement. Floats follow IEEE 754, so `NaN` is not equal to itself (`partial_cmp` returns `None`) and floats only implement `PartialEq` and `PartialOrd`, which is why `f64` cannot be a `HashMap` key or be sorted with `sort()`: use `sort_by(|a, b| a.total_cmp(b))`. A `char` is 4 bytes, but inside a `String` the same character takes 1 to 4 bytes of UTF-8.

## Links

- [The Rust Book, 3.2: Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [Primitive types in std](https://doc.rust-lang.org/std/index.html#primitives)
