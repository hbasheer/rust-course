---
title: Testing
section: tooling
order: 10
roadmap: [Testing, Unit & Integration Testing]
summary: Unit tests, integration tests, doc tests, should_panic, ignored tests and cargo test options.
---

Tests are built in. Unit tests live next to the code in a `#[cfg(test)]` module and can reach private items. Integration tests live in `tests/` and use only the public API, as another crate would. Code blocks in doc comments run as tests too. `cargo test` builds and runs all of them, in parallel.

## Cheat sheet

| You want to | Write or run |
|---|---|
| A unit test | `#[cfg(test)] mod tests { use super::*; #[test] fn works() { .. } }` |
| Assertions | `assert!(x)`, `assert_eq!(a, b)`, `assert_ne!(a, b)`, each with an optional message |
| Expect a panic | `#[test] #[should_panic(expected = "over 100%")]` |
| Return a `Result` | `#[test] fn t() -> Result<(), String> { ..; Ok(()) }` |
| Skip by default | `#[ignore = "slow"]`, run with `cargo test -- --ignored` |
| An integration test | a file in `tests/`, for example `tests/cart.rs` |
| Shared test helpers | `tests/common/mod.rs`, then `mod common;` in each test file |
| A doc test | a fenced code block in a `///` comment |
| Async tests | `#[tokio::test] async fn t() { .. }` |
| Run some tests | `cargo test discount` (name filter), `cargo test --test cart` (one file) |
| See `println!` output | `cargo test -- --nocapture` |
| One thread | `cargo test -- --test-threads=1` (for tests sharing a resource) |
| Only doc tests | `cargo test --doc` |
| Snapshot tests | the `insta` crate |
| Coverage | `cargo llvm-cov` |

## A library with unit tests and doc tests

{{example testing_lib}}

## An integration test

{{example testing_integration}}

## What cargo test prints

The output of `cargo test -q` for this crate. The sections are the unit tests, each integration test file (`cart`, `mocking`, `props`), and the doc tests. `i` is an ignored test. Timings vary, so the checker compares this output by pattern.

{{example testing_run}}

## Coming from Ruby or JavaScript

- It covers what RSpec or Minitest, and Jest or Vitest, do, with no extra library: `assert_eq!` is `expect(a).toEqual(b)`.
- Tests run in parallel threads by default, so tests that share a file, port or database need unique names or `--test-threads=1`.

## Common errors

**"cannot find function `x` in this scope" inside the test module.** Add `use super::*;` at the top of `mod tests`.

**An integration test cannot see a function.** Integration tests are a separate crate; only `pub` items of the library are visible. Binaries (`main.rs` only) cannot be integration-tested; move the logic into `lib.rs`.

**Doc test fails with "use of undeclared crate".** Doc tests are compiled as external code: refer to items by the crate name, `use my_crate::thing;`.

## Under the hood

`#[test]` functions are collected by the compiler into a generated `main` that the test harness (libtest) runs, one thread per test by default. `#[cfg(test)]` code is compiled only for `cargo test`, so test helpers never reach the release binary. Doc tests are extracted by rustdoc and compiled as small separate programs.

## Links

- [The Rust Book, 11: Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [The Cargo Book: cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html)
