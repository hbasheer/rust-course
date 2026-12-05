---
title: String and &str
section: language
order: 40
roadmap: [String]
summary: The owned string and the borrowed string slice, and how to move between them.
---

`String` is an owned, growable UTF-8 buffer on the heap. `&str` is a borrowed view into UTF-8 bytes that live somewhere else: in the binary, in a `String`, or in another buffer. Take `&str` in parameters, store `String` in structs.

## Cheat sheet

| You want to | Write |
|---|---|
| A literal | `let s: &str = "hi";` |
| An owned string | `String::from("hi")`, `"hi".to_string()`, `"hi".to_owned()` |
| An empty string | `String::new()`, `String::with_capacity(64)` |
| Borrow a `String` as `&str` | `&owned`, `owned.as_str()` |
| Append | `s.push_str("abc")`, `s.push('x')`, `s += "abc"` |
| Build from parts | `format!("{a}-{b}")` |
| Length in bytes | `s.len()` |
| Length in characters | `s.chars().count()` |
| Slice by byte range | `&s[0..3]` (panics off a char boundary), `s.get(0..3)` (returns `Option`) |
| Compare | `a == b` works across `String` and `&str` |
| Split, trim, search | `s.split(',')`, `s.trim()`, `s.contains("x")`, `s.starts_with("x")` |
| Parse | `"42".parse::<i32>()` returns `Result` |

## Owned strings

{{example strings_basics}}

## Borrowing as &str

A function that takes `&str` accepts a `String` (through `&`), a literal and a slice. `&String` turns into `&str` automatically, which is called deref coercion.

{{example strings_borrow}}

## UTF-8, bytes and chars

`len()` counts bytes, not characters. Each Arabic letter below takes two bytes. Indexing with `s[i]` does not compile, because a byte position is not a character. Use `chars()`, `char_indices()` or `get()`.

{{example strings_utf8}}

## Coming from Ruby or JavaScript

- Ruby strings are mutable objects and every literal makes a new one. In Rust a literal is a `&str` that cannot change. Call `.to_string()` when you need to own or change it.
- JavaScript strings are immutable UTF-16, so `"😀".length` is 2. Rust uses UTF-8 and `"😀".len()` is 4, while `"😀".chars().count()` is 1.
- There is no implicit conversion to a string. Use `format!` or `.to_string()`, which works on anything that implements `Display`.

## Common compiler errors

**E0382, borrow of moved value.** Passing a `String` by value moves it, so the caller cannot use it afterwards. Pass `&name` and make the function take `&str`, or `.clone()` it if you really need two copies.

{{example strings_moved}}

**E0308, mismatched types.** A field or parameter typed `String` does not accept a literal. Write `"ferris".to_string()` or `String::from("ferris")`.

{{example strings_mismatch}}

## Under the hood

A `String` is three words on the stack: a pointer to the heap buffer, its capacity and its length. `&str` is two words: a pointer and a length, so slicing never copies. `String` is a `Vec<u8>` that is guaranteed to be valid UTF-8.

{{example strings_layout}}

## Links

- [`String`](https://doc.rust-lang.org/std/string/struct.String.html) and [`str`](https://doc.rust-lang.org/std/primitive.str.html) in the standard library docs
- [The Rust Book, 8.2: Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html)
