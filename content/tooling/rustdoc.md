---
title: Documentation with rustdoc
section: tooling
order: 30
roadmap: [Documenting with `rustdoc`]
summary: Doc comments, Markdown, intra-doc links, doc tests, cargo doc and docs.rs.
---

rustdoc turns doc comments into HTML documentation, like the pages on docs.rs. `///` documents the item below it, `//!` documents the enclosing module or crate. The comments are Markdown, links between items are checked, and code examples run as tests, so documentation does not drift from the code.

## Cheat sheet

| You want to | Write or run |
|---|---|
| Document an item | `/// Adds up the cart.` above a `fn`, `struct`, field or variant |
| Document a crate or module | `//! ..` at the top of `lib.rs` or the module file |
| Standard sections | `# Examples`, `# Errors`, `# Panics`, `# Safety` |
| Link to another item | ``[`total`]``, ``[`Line::sku`]``, ``[`std::fmt::Display`]`` (checked) |
| A tested example | a fenced code block; it runs with `cargo test` |
| Hide setup lines | start them with `# ` inside the block |
| An example that must not run | `` ```no_run `` (compiled), `` ```ignore `` (skipped), `` ```should_panic `` |
| Build and open docs | `cargo doc --open`, `cargo doc --no-deps` |
| Docs for dependencies too | `cargo doc` (default), useful offline |
| Fail on missing docs | `#![warn(missing_docs)]` in `lib.rs` |
| Fail on broken links | `RUSTDOCFLAGS="-D warnings" cargo doc` |
| Hide an item | `#[doc(hidden)]` |
| Show feature requirements on docs.rs | `#[cfg_attr(docsrs, doc(cfg(feature = "x")))]` |

## A documented library

The doc comments here produce the crate's documentation, and the two code blocks run as doc tests (the last section of the [testing](#/testing) output).

{{example testing_lib}}

## docs.rs

Every crate published to crates.io gets its documentation built on docs.rs. Configure features or targets for that build in `Cargo.toml` under `[package.metadata.docs.rs]`, for example `all-features = true`.

## Coming from Ruby or JavaScript

- `///` comments play the role of YARD or JSDoc, with Markdown instead of tags: types come from the signature, so there are no `@param` or `@return` lines.
- Doc tests are like Python's doctest: examples in documentation are executed.

## Common errors

**"unresolved link to `x`".** An intra-doc link names something that is not in scope. Use the full path, ``[`crate::cart::total`]``.

**A doc test fails but the code is right.** Doc tests run as an external crate: add the `use my_crate::..;` line (hidden with `# ` if you like).

## Under the hood

Doc comments are attributes: `/// text` is sugar for `#[doc = " text"]`. rustdoc uses the compiler to resolve types and links, then renders static HTML with a search index. Doc tests are extracted and compiled as separate programs, which is why they see only the public API.

## Links

- [The rustdoc book](https://doc.rust-lang.org/rustdoc/) and [API guidelines: documentation](https://rust-lang.github.io/api-guidelines/documentation.html)
