---
title: Debugging
section: tooling
order: 40
roadmap: [Debugging, rust-gdb, rust-lldb]
summary: dbg!, Debug output, backtraces, track_caller, and stepping through code with rust-gdb and rust-lldb.
---

Most bugs are found with `dbg!` and a backtrace. When you need to stop and look around, Rust's debug builds work with gdb and lldb; the `rust-gdb` and `rust-lldb` wrappers, shipped with the toolchain, load pretty printers so that `Vec`, `String`, `Option` and `HashMap` display readably.

## Cheat sheet

| You want to | Write or run |
|---|---|
| Print a value and keep going | `dbg!(expr)` prints file, line, expression and value to stderr, and returns the value |
| Readable struct output | `#[derive(Debug)]`, then `{:?}` or pretty `{:#?}` |
| A backtrace on panic | `RUST_BACKTRACE=1 cargo run` (`full` for every frame) |
| A backtrace in code | `std::backtrace::Backtrace::capture()` |
| Point a panic at the caller | `#[track_caller]` on the function |
| Debug with gdb | `cargo build`, then `rust-gdb target/debug/app` |
| Debug with lldb | `rust-lldb target/debug/app` (macOS default) |
| Break, run, step | `break file.rs:12` or `break crate::func`, `run`, `next`, `step`, `finish`, `continue` |
| Look at values | `print x`, `print *ptr`, `info locals`, `info args`, `bt` |
| In an editor | VS Code with CodeLLDB, or RustRover: click in the gutter to set breakpoints |
| Debug info in release | `[profile.release] debug = true` |
| Log instead of print | [tracing](#/tracing) with `RUST_LOG=debug` |
| Find memory errors in unsafe code | `cargo +nightly miri test` |

## dbg!, Debug and track_caller

`dbg!` writes to stderr, so it is not in the output below; it prints `[src/main.rs:25:17] checkout(&cart) = 1845`.

{{example gdb_program}}

## A rust-gdb session

The checker runs this script against the program above. gdb stops in `checkout`, prints the cart, steps two lines, shows the local variables and the return value.

{{example gdb_session}}

## Coming from Ruby or JavaScript

- `dbg!` is `p` in Ruby or `console.log` that also returns the value, so it can wrap an expression in place.
- gdb and lldb are what `byebug` or the Chrome DevTools debugger are for those languages, with the same break, step and inspect loop.

## Common errors

**"value has been optimized out" or jumping lines.** You are debugging a release build. Debug a debug build, or set `opt-level = 1` and `debug = true`.

**Values print as raw structs (`buf: RawVec {..}`).** Plain `gdb` or `lldb` was used without the Rust pretty printers. Start the session with `rust-gdb` or `rust-lldb`.

**"ptrace: Operation not permitted" in a container.** Run the container with `--cap-add=SYS_PTRACE`, or debug outside it.

## Under the hood

Debug builds include DWARF debug information that maps machine code back to source lines and variables. The pretty printers are Python (gdb) or lldb scripts that know the layout of standard types, such as a `Vec` being a pointer, a capacity and a length.

## Links

- [rustc book: debugging](https://doc.rust-lang.org/rustc/codegen-options/index.html#debuginfo) and [std::backtrace](https://doc.rust-lang.org/std/backtrace/index.html)
- [CodeLLDB](https://github.com/vadimcn/codelldb) and [Miri](https://github.com/rust-lang/miri)
