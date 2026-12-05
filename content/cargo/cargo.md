---
title: Cargo and dependencies
section: cargo
order: 20
roadmap: [Dependency Management with Cargo]
summary: Cargo commands, Cargo.toml, versions, features, profiles and workspaces.
---

Cargo builds, tests, runs and documents your code, and downloads dependencies from crates.io. `Cargo.toml` describes the package and its dependencies, and `Cargo.lock` records the exact versions used. Commit `Cargo.lock` for applications and binaries.

## Commands

| You want to | Run |
|---|---|
| A new binary or library | `cargo new app`, `cargo new --lib util` |
| Build, run | `cargo build`, `cargo run`, `cargo run -- --flag` |
| An optimized build | `cargo build --release` (output in `target/release/`) |
| Check without building | `cargo check` (fastest feedback) |
| Tests | `cargo test`, `cargo test name_filter`, `cargo test -- --nocapture` |
| Lint and format | `cargo clippy`, `cargo fmt` |
| Docs, opened in a browser | `cargo doc --open` |
| Add or remove a dependency | `cargo add serde --features derive`, `cargo remove serde` |
| Update within allowed versions | `cargo update`, `cargo update -p serde` |
| Show the dependency tree | `cargo tree`, `cargo tree -i some_crate` (who pulls it in) |
| Run another binary or example | `cargo run --bin admin`, `cargo run --example demo` |
| Install a tool | `cargo install ripgrep` |

## Cargo.toml

```toml
[package]
name = "my_app"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"           # the oldest compiler you support

[dependencies]
serde = { version = "1", features = ["derive"] }
tokio = { version = "1.54", features = ["macros", "rt-multi-thread"] }
anyhow = "1"
my_util = { path = "../my_util" }                   # a local crate
fancy = { git = "https://github.com/org/fancy", tag = "v2.0.0" }
chrono = { version = "0.4", default-features = false, features = ["clock"] }

[dev-dependencies]              # only for tests, examples and benchmarks
pretty_assertions = "1"

[features]
default = ["sqlite"]
sqlite = []
postgres = ["dep:tokio-postgres"]   # an optional dependency behind a feature

[profile.release]
lto = true
codegen-units = 1
strip = true
```

## Version requirements

| Written | Means | Allows |
|---|---|---|
| `"1.2.3"` or `"^1.2.3"` | compatible with 1.2.3 | `>=1.2.3, <2.0.0` |
| `"0.13"` | compatible with 0.13 | `>=0.13.0, <0.14.0` (for 0.x, the minor number is the breaking one) |
| `"~1.2"` | patch updates only | `>=1.2.0, <1.3.0` |
| `"=1.2.3"` | exactly | `1.2.3` |
| `">=1.2, <1.5"` | a range | as written |

## Workspaces

Several crates in one repository share one `Cargo.lock` and one `target/` directory:

```toml
# Cargo.toml at the root
[workspace]
resolver = "3"
members = ["api", "core", "cli"]

[workspace.dependencies]        # declare versions once
serde = { version = "1", features = ["derive"] }

# api/Cargo.toml then writes:  serde = { workspace = true }
```

## What Cargo tells the compiler

{{example cargo_env}}

## Coming from Ruby or JavaScript

- `Cargo.toml` and `Cargo.lock` play the roles of `Gemfile` and `Gemfile.lock`, or `package.json` and `package-lock.json`. crates.io is the registry, like RubyGems or npm.
- Features are compile-time switches that add code and optional dependencies. They are additive: if any crate in the tree enables a feature, everyone gets it.
- Versions use the same caret rules as npm, including the special case for `0.x`.

## Common compiler errors

**E0432 or E0433, unresolved import of a crate.** The crate is not in `[dependencies]`, or the feature that provides the item is off. Check `cargo add` and the crate's feature list on docs.rs.

**Two versions of the same crate.** A trait from `serde 1.x` and one from another copy count as different traits, giving "trait bound not satisfied" errors that look impossible. `cargo tree -d` lists duplicates.

## Under the hood

`cargo build` resolves versions into `Cargo.lock`, downloads sources into `~/.cargo/registry`, then calls `rustc` once per crate, in dependency order and in parallel where possible. Build scripts (`build.rs`) run before the crate compiles, to generate code or link C libraries. Debug builds favour compile speed; release builds turn on optimizations.

## Links

- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [Specifying dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) and [features](https://doc.rust-lang.org/cargo/reference/features.html)
