---
title: async and await
section: concurrency
order: 60
roadmap: [Futures and Async/Await Paradigm]
summary: Futures, the tokio runtime, join, spawn, select, timeouts and async channels.
---

An `async fn` returns a future: a value that describes work but does nothing until it is awaited. `.await` runs the future, and while it waits on I/O or a timer, the runtime runs other tasks on the same threads. Rust has no built-in runtime; `tokio` is the standard choice and the one axum, reqwest and sqlx use.

## Cheat sheet

| You want to | Write (tokio) |
|---|---|
| An async function | `async fn get(id: u32) -> Result<User, Error> { .. }` |
| Run it and wait | `let user = get(1).await?;` |
| An async main | `#[tokio::main] async fn main() { .. }` |
| Several at once, wait for all | `tokio::join!(a(), b())`, `futures::future::join_all(v)` |
| A background task | `let h = tokio::spawn(async move { .. }); h.await?` |
| Many tasks, as they finish | `JoinSet`: `set.spawn(..)`, `set.join_next().await` |
| The first to finish | `tokio::select! { v = a() => .., v = b() => .. }` |
| A timeout | `tokio::time::timeout(dur, fut).await` |
| Sleep | `tokio::time::sleep(dur).await` (never `std::thread::sleep`) |
| CPU-heavy or blocking code | `tokio::task::spawn_blocking(\|\| ..).await` |
| Channels | `tokio::sync::mpsc`, `oneshot`, `broadcast`, `watch` |
| A lock held across `.await` | `tokio::sync::Mutex`, otherwise `std::sync::Mutex` is fine |
| An async block | `async { .. }`, `async move { .. }` |
| An async method in a trait | `trait Repo { async fn get(&self) -> User; }` (since Rust 1.75) |

## Futures, join, spawn and select

{{example async_basics}}

## Async channels, locks and blocking work

{{example async_channels}}

## Coming from Ruby or JavaScript

- It looks like JavaScript's `async`/`await`, with two big differences. Rust futures are lazy: calling an `async fn` without `.await` does nothing. And you pick the runtime, usually with `#[tokio::main]`.
- `tokio::join!` is `Promise.all`, `select!` is `Promise.race`, and `tokio::spawn` is like starting a promise you do not await right away.
- Never block inside async code (`std::thread::sleep`, heavy loops, blocking file or database calls): it stalls every task on that worker thread. Use the async version or `spawn_blocking`.

## Common compiler errors

**E0308, expected `u32`, found future.** You forgot `.await`.

{{example async_missing_await}}

**E0728, `await` is only allowed inside `async` functions and blocks.** Make the function `async`, or create a runtime and call `block_on`.

**Future cannot be sent between threads safely.** `tokio::spawn` needs a `Send` future, and you are holding something that is not `Send` (an `Rc`, a `RefCell` borrow, a `std::sync::MutexGuard`) across an `.await`. Drop it before the `.await`, or use `Arc` and `tokio::sync::Mutex`.

**E0373, async block may outlive the current function.** Add `move` to the `async` block given to `tokio::spawn`.

## Under the hood

The compiler turns each `async fn` into a state machine: an enum with one variant per `.await` point, holding the local variables alive at that point. The runtime calls the future's `poll` method; when the future is waiting, it returns `Pending` and registers a waker, and the runtime polls it again when the waker fires. Tokio's default runtime is multi-threaded and moves tasks between threads, which is why spawned futures must be `Send + 'static`.

## Links

- [The Rust Book, 17: Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html)
- [Tokio tutorial](https://tokio.rs/tokio/tutorial)
- [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/)
