---
title: smol and async-std
section: async-net
order: 20
roadmap: [smol, async-std]
summary: A small alternative runtime, and the discontinued async-std.
---

smol is a small async runtime made of independent crates (`async-executor`, `async-io`, `async-channel`, `futures-lite`). It suits small tools and libraries that want to avoid tokio's size. async-std, which mirrored the standard library's API in async form, was discontinued in 2025; its maintainers point to smol. Pick tokio for anything that uses axum, reqwest, sqlx or tonic, since those depend on tokio.

## Cheat sheet

| You want to | smol | tokio equivalent |
|---|---|---|
| Run a future | `smol::block_on(fut)` | `#[tokio::main]` |
| Spawn | `smol::spawn(fut)` (dropping the task cancels it) | `tokio::spawn(fut)` |
| Sleep | `smol::Timer::after(d).await` | `tokio::time::sleep(d).await` |
| Channel | `smol::channel::bounded(n)` | `tokio::sync::mpsc::channel(n)` |
| TCP | `smol::net::TcpListener` | `tokio::net::TcpListener` |
| Run blocking code | `smol::unblock(\|\| ..)` | `spawn_blocking` |
| Join two futures | `smol::future::zip(a, b)` | `tokio::join!(a, b)` |

Migrating from async-std: replace `async_std::task::block_on` with `smol::block_on`, `task::spawn` with `smol::spawn`, `async_std::net` with `smol::net`, and `async_std::fs` with `smol::fs`. A crate that uses tokio-only libraries needs tokio instead.

## smol in practice

{{example smol_basics}}

## Coming from Ruby or JavaScript

- Having several runtimes is unusual coming from Node.js, which has exactly one event loop. In Rust the runtime is a library, and libraries built on one runtime's I/O types do not run on another without an adapter such as `async-compat`.

## Common errors

**"there is no reactor running" when using a tokio-based crate under smol.** The crate needs tokio's reactor. Run it inside tokio, or wrap the future with `async_compat::Compat`.

**A spawned smol task never runs.** `smol::spawn` returns a `Task` that is cancelled when dropped. Await it, or call `.detach()`.

## Under the hood

`smol::spawn` puts the task on a global executor driven by a small thread pool; `block_on` runs the current future on the calling thread. `async-io` drives sockets and timers with a single reactor thread using epoll or kqueue, through the `polling` crate.

## Links

- [smol on docs.rs](https://docs.rs/smol/2.0.2/smol/)
- [async-std: discontinued, with migration notes](https://github.com/async-rs/async-std)
