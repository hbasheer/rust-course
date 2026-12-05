---
title: Threads and channels
section: concurrency
order: 40
roadmap: ["Threads, Channels and Message Passing", Channels, Concurrency & Parallelism]
summary: Spawning OS threads, scoped threads, and passing messages through channels.
---

`std::thread::spawn` starts an OS thread and returns a handle; `join` waits for it and returns its value. The closure must own what it uses (`move`), unless you use scoped threads, which may borrow local data. Channels (`std::sync::mpsc`) pass values between threads, so they share data by sending it instead of locking it.

## Cheat sheet

| You want to | Write |
|---|---|
| Start a thread | `let h = thread::spawn(move \|\| work());` |
| Wait and get its result | `h.join().unwrap()` |
| Borrow locals in threads | `thread::scope(\|s\| { s.spawn(\|\| ..); })` |
| Name a thread or set its stack | `thread::Builder::new().name("w".into()).stack_size(n).spawn(..)` |
| Sleep | `thread::sleep(Duration::from_millis(10))` |
| A channel | `let (tx, rx) = mpsc::channel();` |
| A bounded channel | `mpsc::sync_channel(n)` (`send` blocks when full) |
| More senders | `let tx2 = tx.clone();` |
| Send, receive | `tx.send(v)`, `rx.recv()`, `rx.try_recv()`, `rx.recv_timeout(d)` |
| Receive until all senders are gone | `for v in rx { .. }` |
| How many threads to use | `thread::available_parallelism()` |
| Data parallelism | the `rayon` crate: `v.par_iter().map(..)` |

## Spawning and scoped threads

{{example thread_spawn}}

## Channels

The receiver's loop ends when every sender has been dropped, so drop the original `tx` after cloning it for the workers.

{{example thread_channels}}

## Coming from Ruby or JavaScript

- JavaScript runs your code on one thread; Web Workers and worker threads communicate by messages, much like channels. Ruby threads are limited by the GVL. Rust threads run truly in parallel.
- For waiting on network or disk rather than computing, async is usually a better fit than many threads, see [async and await](#/async-await).

## Common compiler errors

**E0373, closure may outlive the current function.** A spawned thread can outlive the function, so it may not borrow locals. Add `move`, or use `thread::scope`.

{{example thread_borrow}}

**E0382, use of moved value after `move`.** The value was moved into the first thread. Clone it (or an `Arc`) for each thread.

**The program never ends.** A receiver loop waits forever because a sender is still alive somewhere. Drop every `tx` you do not need.

## Under the hood

Each `thread::spawn` creates an OS thread with its own stack (2 MiB by default). `JoinHandle::join` returns `Err` if the thread panicked. `mpsc` channels have been backed by the crossbeam implementation since Rust 1.67. Thread safety is enforced by the `Send` bound on `spawn`: only values that may move between threads are accepted.

## Links

- [The Rust Book, 16.1: Threads](https://doc.rust-lang.org/book/ch16-01-threads.html) and [16.2: Message Passing](https://doc.rust-lang.org/book/ch16-02-message-passing.html)
- [`std::thread`](https://doc.rust-lang.org/std/thread/index.html), [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html)
