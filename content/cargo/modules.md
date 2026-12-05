---
title: Modules and visibility
section: cargo
order: 10
roadmap: [Modules & Crates, Code Organization & Namespacing]
summary: mod, pub, use, paths, and how files map to modules.
---

A crate is a compilation unit: a library or a binary. Inside it, modules (`mod`) group code into namespaces. Everything is private to its module unless marked `pub`. `use` brings paths into scope. Each file is a module, and its place in the tree comes from a `mod` declaration in its parent.

## Cheat sheet

| You want to | Write |
|---|---|
| A module in the same file | `mod util { pub fn f() {} }` |
| A module in its own file | `mod util;` in `main.rs` or `lib.rs`, code in `src/util.rs` |
| A nested module in files | `mod db;` in `util.rs`, code in `src/util/db.rs` |
| Make an item public | `pub fn`, `pub struct`, `pub enum` (variants follow the enum) |
| Make a field public | `pub name: String` (fields are private by default) |
| Public only in this crate | `pub(crate) fn` |
| Public to the parent module | `pub(super) fn` |
| Bring a path into scope | `use crate::util::f;` |
| Several from one place | `use std::collections::{HashMap, HashSet};` |
| Rename | `use std::io::Result as IoResult;` |
| Re-export | `pub use self::inner::Thing;` |
| Paths | `crate::` (crate root), `super::` (parent), `self::` (this module) |
| Everything from a module | `use super::*;` (common in tests) |

## A typical layout

```text
my_app/
├── Cargo.toml
└── src/
    ├── main.rs        // mod config; mod db;
    ├── config.rs      // mod config
    ├── db.rs          // mod db; and `pub mod models;`
    └── db/
        └── models.rs  // mod db::models
```

A crate can have both `src/lib.rs` (the library, with most of the code) and `src/main.rs` (a thin binary that calls it, as `my_app::run()`). Extra binaries go in `src/bin/name.rs`.

## Modules, paths and privacy

{{example modules_basics}}

## Coming from Ruby or JavaScript

- A module is like a Ruby module used as a namespace, or an ES module, but the tree is declared explicitly with `mod` instead of being found from `require` paths.
- Privacy is per module, not per class: code in the same module can see private fields. There is no `protected`.
- `use` only shortens names. Unlike `require` or `import`, it loads nothing; the `mod` declarations decide what is compiled.

## Common compiler errors

**E0616, field is private, or E0603, function is private.** Add `pub` (or `pub(crate)`), or expose a method.

{{example modules_private}}

**E0433, failed to resolve: use of undeclared crate or module.** The module is not declared with `mod`, or the path is wrong. Start from `crate::` when in doubt.

**E0583, file not found for module.** `mod util;` expects `src/util.rs` or `src/util/mod.rs` next to the declaring file.

## Under the hood

Modules exist only at compile time; they become symbol name prefixes in the binary. The whole crate is compiled as one unit, which is why privacy is checked at module level and why moving code between modules costs nothing at run time. Large crates compile faster when split into several crates in a workspace, see [Cargo and dependencies](#/cargo).

## Links

- [The Rust Book, 7: Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [Reference: visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)
