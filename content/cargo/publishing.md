---
title: Publishing a crate
section: cargo
order: 30
roadmap: [Publishing on Crates.io]
summary: Metadata, semver, docs, and the publish workflow for crates.io.
---

Publishing uploads a version of your crate to crates.io, where it stays forever: you can yank a version so new projects stop picking it, but you cannot delete it. Fill in the metadata, document the public API, follow semantic versioning, and do a dry run first.

## Cheat sheet

| You want to | Run or write |
|---|---|
| Log in once | `cargo login` with a token from crates.io |
| See what would be uploaded | `cargo package --list` |
| Test the upload | `cargo publish --dry-run` |
| Publish | `cargo publish` |
| Stop new use of a bad version | `cargo yank --version 1.2.3` (undo with `--undo`) |
| Add a co-owner | `cargo owner --add github:org:team` |
| Exclude files | `exclude = ["tests/fixtures/*"]` or `include = [..]` in `[package]` |
| Publish one workspace member | `cargo publish -p core` (publish dependencies first) |

## Required and useful metadata

```toml
[package]
name = "tiny_slug"
version = "0.2.0"
edition = "2024"
description = "Turn titles into URL slugs"
license = "MIT OR Apache-2.0"
repository = "https://github.com/you/tiny_slug"
documentation = "https://docs.rs/tiny_slug"
readme = "README.md"
keywords = ["slug", "url", "text"]       # up to 5
categories = ["text-processing"]
rust-version = "1.85"
```

`description` and `license` (or `license-file`) are required. Path dependencies need a version too, because crates.io cannot follow a path.

## Semantic versioning

| Change | Bump, for 1.x and later | Bump, for 0.x |
|---|---|---|
| Bug fix, no API change | patch: 1.2.3 to 1.2.4 | patch: 0.2.3 to 0.2.4 |
| New public items, nothing removed | minor: 1.2.3 to 1.3.0 | patch: 0.2.3 to 0.2.4 |
| Removing or changing public items | major: 1.2.3 to 2.0.0 | minor: 0.2.3 to 0.3.0 |

Breaking changes include adding a required field to a public struct with public fields, and adding a variant to a public enum that is not `#[non_exhaustive]`. The `cargo-semver-checks` tool catches many of them.

## Documentation

Doc comments (`///` on items, `//!` at the top of a module) become the docs on docs.rs, which builds every published version automatically. Code blocks inside doc comments run as tests with `cargo test`, see [rustdoc](#/rustdoc) and [testing](#/testing).

## Coming from Ruby or JavaScript

- It is the same flow as `gem push` or `npm publish`, with one strict difference: a published version can never be overwritten or removed.
- Crate names are first come, first served, and `-` and `_` are treated as the same name.

## Common errors

**"crate name is already taken".** Pick another name; names cannot be transferred automatically.

**"all dependencies must have a version specified when publishing".** Add `version = ".."` next to each `path` dependency.

**"manifest has no description, license".** Add the missing `[package]` fields.

## Under the hood

`cargo publish` builds a `.crate` file (a gzipped tarball of the package, with `Cargo.toml` normalized), verifies that it compiles on its own, and uploads it. The crates.io index records each version, its dependencies and features, which is what Cargo reads when resolving versions.

## Links

- [The Cargo Book: publishing on crates.io](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [The Cargo Book: SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html)
