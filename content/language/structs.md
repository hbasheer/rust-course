---
title: Structs
section: language
order: 70
roadmap: [Structs]
summary: Named fields, tuple structs, update syntax and derived traits.
---

A struct groups named fields into one type. Behaviour goes in `impl` blocks, see [functions and methods](#/functions). Common traits such as `Debug`, `Clone` and `PartialEq` are added with `#[derive]`.

## Cheat sheet

| You want to | Write |
|---|---|
| Define | `struct User { name: String, age: u32 }` |
| Create | `User { name: "a".into(), age: 3 }` |
| Field shorthand | `User { name, age }` when variables have the same names |
| Copy the other fields | `User { age: 4, ..other }` |
| Read or change a field | `u.age`, `u.age += 1` (needs `let mut u`) |
| A tuple struct | `struct Meters(f64);` then `m.0` |
| A unit struct | `struct Marker;` |
| Print it | `#[derive(Debug)]` then `{:?}` or pretty `{:#?}` |
| Compare, copy, default | `#[derive(PartialEq, Clone, Default)]` |
| Unpack it | `let User { name, age } = u;` |
| Make fields private | omit `pub`; fields are private to the module by default |

## Defining and creating structs

{{example struct_basics}}

## Methods on a struct

{{example struct_update}}

## Coming from Ruby or JavaScript

- A struct is like a class with fixed fields and no inheritance. Shared behaviour comes from traits instead.
- There is no constructor keyword. By convention a `new` function returns `Self`, and `Default` gives a value with every field at its default.
- Fields cannot be added at run time. When you need a bag of keys, use a `HashMap`.

## Common compiler errors

**E0063, missing field.** Every field must be given, or use `..Default::default()` for the rest.

{{example struct_missing_field}}

**E0382, use of moved value after `..other`.** The update syntax moves fields that are not `Copy` out of `other`. Write `..other.clone()` when you still need `other`.

**E0616, field is private.** The field belongs to another module and is not `pub`. Add a method or make it `pub`.

## Under the hood

Fields are stored inline, without a header or a hidden pointer, so `struct P { x: i32, y: i32 }` is 8 bytes. The compiler may reorder fields to reduce padding unless the struct is `#[repr(C)]`. A tuple struct with one field, the newtype pattern, has exactly the size of its field and costs nothing at run time.

## Links

- [The Rust Book, 5: Using Structs](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [Derivable traits](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)
