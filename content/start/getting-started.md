---
title: Getting started
section: start
order: 10
roadmap: [Introduction, What is Rust?, Why use Rust?, Installing Rust and Cargo, IDEs and Rust Toolchains, Rust REPL (Rust Playground)]
summary: What Rust is, installing it with rustup, editors, toolchains, editions and the Playground.
---

Rust is a compiled systems language with memory safety without a garbage collector: the compiler's ownership and borrowing rules rule out use-after-free, data races and null dereferences, while the output runs as fast as C or C++. It is used for web services, command-line tools, embedded devices, browsers, operating systems and WebAssembly.

## Why teams pick it

- **Speed and predictable memory use:** no garbage collector, no runtime pauses, small binaries.
- **Safety:** whole classes of crashes and security bugs do not compile.
- **Fearless concurrency:** the compiler rejects data races between threads.
- **Tooling:** one tool, Cargo, builds, tests, documents and publishes; formatting and linting are built in.
- **Errors as values:** `Option` and `Result` make failure visible in every signature.

The cost is a steeper start: the borrow checker takes a few weeks to feel natural, and compile times are longer than in interpreted languages.

## Installing

| You want to | Run |
|---|---|
| Install Rust (Linux, macOS) | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| Install on Windows | download `rustup-init.exe` from rustup.rs |
| Check it worked | `rustc --version`, `cargo --version` |
| Update | `rustup update` |
| Add lint and format tools | `rustup component add clippy rustfmt` (usually installed by default) |
| Try a nightly feature | `rustup toolchain install nightly`, then `cargo +nightly build` |
| Pin a project's version | a `rust-toolchain.toml` with `[toolchain] channel = "1.100.0"` |
| Build for another target | `rustup target add wasm32-unknown-unknown` |
| Offline docs | `rustup doc` (the book and std docs in your browser) |
| A new project | `cargo new hello && cd hello && cargo run` |

Toolchains come in three channels: **stable** (a new release every six weeks), **beta** and **nightly**. **Editions** (2015, 2018, 2021, 2024) are opt-in language changes set per crate in `Cargo.toml`; crates of different editions work together.

## Editors

| Editor | Setup |
|---|---|
| VS Code | the **rust-analyzer** extension (completion, types inline, go to definition, refactors) |
| RustRover (JetBrains) | built-in Rust support |
| Zed, Neovim, Helix, Emacs | rust-analyzer through the editor's language server support |
| Debugging | CodeLLDB in VS Code, or RustRover's debugger; see [debugging](#/debugging) |

Turn on "check on save" with clippy (`rust-analyzer.check.command = "clippy"`) to see lints as you type.

## Hello, world

{{example start_hello}}

## The Rust Playground

[play.rust-lang.org](https://play.rust-lang.org/) compiles and runs code in the browser, including the most used crates (tokio, serde, rand, regex and a few hundred more). It can also show the assembly, the LLVM IR and the MIR of your code, run clippy and rustfmt, and share a link. Every example on this site with a **Run** button opens there. There is no REPL in the standard toolchain; `evcxr` is a community REPL and Jupyter kernel.

## Coming from Ruby or JavaScript

- `rustup` is your `rbenv`/`nvm`, Cargo is `bundler` plus `rake` plus `gem`, and crates.io is RubyGems or npm.
- There is no interpreter: `cargo run` compiles first. `cargo check` gives the fastest feedback while editing.

## Links

- [rustup.rs](https://rustup.rs/), [The Rust Programming Language (the book)](https://doc.rust-lang.org/book/), [Rust by Example](https://doc.rust-lang.org/rust-by-example/), [rust-analyzer](https://rust-analyzer.github.io/)
