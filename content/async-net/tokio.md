---
title: tokio
section: async-net
order: 10
roadmap: [Tokio, Asynchronous Programming]
summary: The runtime, tasks, timers, async TCP, and channels and locks for tasks. Version 1.54.
---

tokio is the async runtime most of the ecosystem builds on: it schedules tasks over a thread pool and provides async versions of TCP, UDP, files, timers, processes and signals, plus channels and locks designed for tasks. The [async and await](#/async-await) page covers the language side; this page covers tokio itself.

## Cheat sheet

| You want to | Write |
|---|---|
| A runtime for `main` | `#[tokio::main]` (multi-threaded), `#[tokio::main(flavor = "current_thread")]` |
| Build one by hand | `tokio::runtime::Builder::new_multi_thread().enable_all().build()?` then `rt.block_on(fut)` |
| Tests | `#[tokio::test] async fn t() { .. }` |
| Spawn a task | `tokio::spawn(async move { .. })` returns a `JoinHandle` |
| Blocking or CPU work | `tokio::task::spawn_blocking(\|\| ..)` |
| Sleep, intervals, timeouts | `time::sleep(d)`, `time::interval(d)`, `time::timeout(d, fut)` |
| TCP server | `TcpListener::bind(addr).await?`, `listener.accept().await?` |
| Read and write | `AsyncReadExt` / `AsyncWriteExt`, `BufReader::new(r).lines()` |
| Files | `tokio::fs::read_to_string(path).await?` |
| Processes | `tokio::process::Command::new("ls").output().await?` |
| Ctrl+C for graceful shutdown | `tokio::signal::ctrl_c().await?` |
| Channels | `mpsc` (queue), `oneshot` (one reply), `broadcast` (fan-out), `watch` (latest value) |
| Locks and limits | `Mutex`, `RwLock`, `Semaphore`, `Notify`, `Barrier` in `tokio::sync` |
| Cancel on shutdown | `tokio_util::sync::CancellationToken` |

Cargo features: `full` enables everything; a smaller set is `["macros", "rt-multi-thread", "net", "time", "sync", "signal"]`.

## Runtime, TCP and timers

{{example tokio_runtime}}

## Channels and a semaphore

{{example tokio_sync}}

## Coming from Ruby or JavaScript

- tokio is the event loop that Node.js has built in, except it runs tasks on several threads. Ruby's closest equivalent is the `async` gem.
- A `JoinHandle` is like a promise you can await later. Dropping it does not cancel the task; call `abort()` for that.

## Common compiler errors

**"future cannot be sent between threads safely".** A spawned future holds something that is not `Send` (an `Rc`, a `std::sync::MutexGuard`) across an `.await`. Drop it before awaiting, or use `Arc` and `tokio::sync::Mutex`.

**"there is no reactor running, must be called from the context of a Tokio 1.x runtime".** A tokio function was called outside a runtime, often from a plain `fn main` or from another runtime such as smol. Use `#[tokio::main]` or `rt.block_on`.

**"Cannot start a runtime from within a runtime".** You called `block_on` inside async code. Use `.await`, or `spawn_blocking` for the blocking part.

## Under the hood

The multi-threaded scheduler gives each worker thread a local queue and lets idle workers steal tasks from busy ones. I/O uses epoll on Linux (kqueue on macOS): a task waiting on a socket costs no thread. Each task gets a budget of operations before it is forced to yield, so one busy task cannot starve the others.

## Links

- [Tokio tutorial](https://tokio.rs/tokio/tutorial) and [docs.rs](https://docs.rs/tokio/1.54.1/tokio/)
