---
title: Atomics and memory ordering
section: concurrency
order: 50
roadmap: [Atomic Operations & Memory Barriers]
summary: Lock-free counters and flags, and what Relaxed, Acquire and Release mean.
---

Atomic types such as `AtomicUsize` and `AtomicBool` can be read and changed from many threads without a lock. They suit counters, flags and simple state. Each operation takes an `Ordering`, which says how it orders other memory accesses around it. When in doubt, use a `Mutex`; it is easier to get right.

## Cheat sheet

| You want to | Write |
|---|---|
| A shared counter | `static N: AtomicUsize = AtomicUsize::new(0);` then `N.fetch_add(1, Ordering::Relaxed)` |
| Read, write | `a.load(ord)`, `a.store(v, ord)` |
| Read and update | `fetch_add`, `fetch_sub`, `fetch_or`, `fetch_max`, `swap` |
| Update only if unchanged | `a.compare_exchange(old, new, success_ord, failure_ord)` |
| Any update in a retry loop | `a.fetch_update(ord, ord, \|v\| Some(v * 2))` |
| A stop flag | `AtomicBool`, `store(true, Release)` / `load(Acquire)` |
| Share a non-static atomic | `Arc<AtomicUsize>` |

| `Ordering` | Use it for |
|---|---|
| `Relaxed` | counters and statistics, where only the value itself matters |
| `Release` (on store) | publishing: everything written before becomes visible to an `Acquire` load that sees the value |
| `Acquire` (on load) | consuming what a `Release` store published |
| `AcqRel` | read-modify-write operations that both consume and publish |
| `SeqCst` | one global order of all `SeqCst` operations; the safe default when unsure |

## Counters, flags and compare-and-swap

{{example atomic_basics}}

## Coming from Ruby or JavaScript

- JavaScript's `Atomics` on a `SharedArrayBuffer` are the closest equivalent. Ruby has `Concurrent::AtomicFixnum` in concurrent-ruby.
- Most application code never needs memory orderings. Use `Relaxed` for counters, `Mutex` or channels for anything that coordinates data.

## Common compiler errors

**E0596 or E0594, cannot assign to a static.** A plain `static` cannot be changed. Make it an atomic (or a `Mutex`) and use its methods, which only need `&self`.

**E0277, `Cell<i32>` cannot be shared between threads safely.** `Cell` and `RefCell` are for one thread. Use an atomic or a `Mutex`.

## Under the hood

On x86, loads and stores are already strongly ordered, so `Acquire` and `Release` cost the same as `Relaxed`, and only `SeqCst` stores need a fence. On ARM, the weaker orderings compile to cheaper instructions. The orderings also restrict what the compiler may reorder, so they matter on every platform. `Arc`, `Mutex` and channels are all built from these atomics.

## Links

- [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html)
- [Rust Atomics and Locks, by Mara Bos (free online)](https://marabos.nl/atomics/)
