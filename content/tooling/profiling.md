---
title: Performance and profiling
section: tooling
order: 50
roadmap: [Performance and Profiling, Criterion.rs]
summary: Release builds, measuring with Criterion, flamegraphs and perf, and common speedups. criterion 0.8.
---

Measure before optimizing. Always compare release builds (`cargo build --release`), since debug builds can be 10 to 100 times slower. Use Criterion for repeatable micro-benchmarks, and a sampling profiler (perf, flamegraphs, samply) to find where a real program spends its time.

## Cheat sheet

| You want to | Write or run |
|---|---|
| An optimized build | `cargo build --release`, `cargo run --release` |
| More optimization | `[profile.release] lto = true`, `codegen-units = 1` |
| Optimize for this CPU | `RUSTFLAGS="-C target-cpu=native" cargo build --release` |
| A benchmark | `benches/name.rs` with Criterion, `[[bench]] name = ".." harness = false` |
| Run benchmarks | `cargo bench`, `cargo bench -- total` (filter) |
| Stop the optimizer from deleting work | `std::hint::black_box(value)` |
| A flamegraph | `cargo install flamegraph`, then `cargo flamegraph --bin app` |
| Sample with perf (Linux) | `perf record -g target/release/app`, `perf report` |
| Interactive profiler | `samply record target/release/app` (opens the Firefox profiler) |
| Count allocations | `dhat` crate, or `heaptrack` |
| Check generated assembly | `cargo asm` (cargo-show-asm), or the Playground's "ASM" button |
| Time something quickly | `let t = Instant::now(); ..; t.elapsed()` |
| Profile symbols in release | `[profile.release] debug = true` |

## A Criterion benchmark

Compiled by the checker; `cargo bench` runs it and reports the time per iteration with confidence intervals, and the change since the last run.

{{example testing_bench}}

## A quick timing

A single `Instant` measurement is noisy, but enough to see orders of magnitude. The numbers differ on every run, so they are labelled as sample output.

{{example perf_timing}}

## Common speedups

- Avoid allocating in hot loops: reuse a `Vec` or `String` with `clear()`, and use `with_capacity`.
- Borrow instead of cloning: take `&str` and `&[T]`.
- Use iterators: they remove bounds checks that indexing keeps.
- Pick the right collection, and a faster hasher (`ahash`, `rustc-hash`) when keys are trusted.
- Buffer I/O: `BufReader`, `BufWriter`, and lock `stdout` once when printing a lot.
- For CPU-bound data parallelism, `rayon`'s `par_iter()`.

## Coming from Ruby or JavaScript

- The first speedup is usually just `--release`. After that, the same rules as anywhere apply: measure, find the hot spot, change one thing, measure again.

## Common errors

**A benchmark reports zero time.** The optimizer removed the work because the result was unused. Wrap inputs and outputs in `black_box`.

**Flamegraph shows only hex addresses.** The binary has no symbols. Set `debug = true` in the release profile.

## Under the hood

Criterion warms up, runs the closure many times, fits a linear model to the timings and stores the results in `target/criterion`, which is how it can say whether a change made things faster. Sampling profilers interrupt the program thousands of times per second and record the call stack, so the cost is spread evenly across where time is actually spent.

## Links

- [Criterion.rs book](https://bheisler.github.io/criterion.rs/book/), [The Rust Performance Book](https://nnethercote.github.io/perf-book/), [cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph), [samply](https://github.com/mstange/samply)
