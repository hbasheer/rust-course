---
title: How async works
section: internals
order: 20
roadmap: [Futures and Async/Await Paradigm]
summary: Futures, poll, wakers, Pin, state machines, and a tiny executor built from std.
---

A future is a value with one method, `poll`. Polling either finishes (`Poll::Ready(value)`) or reports `Poll::Pending` after arranging, through the `Waker` in its `Context`, to be polled again when progress is possible. `async fn` compiles into a state machine that implements `Future`, with one state per `.await`. An executor (tokio, smol) is the loop that polls futures and sleeps until a waker fires.

## Cheat sheet

| Piece | What it is |
|---|---|
| `trait Future { type Output; fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output>; }` | the whole interface |
| `Poll::Ready(v)` / `Poll::Pending` | finished, or "not yet, I will wake you" |
| `Context` | carries the `Waker` for the current task |
| `Waker` | `wake()` tells the executor to poll this task again |
| `Pin<&mut T>` | a promise that the future will not move in memory once polled |
| `std::pin::pin!(fut)` | pin a future on the stack |
| `Box::pin(fut)` | pin it on the heap, for example to store different futures together |
| `async fn` / `async {}` | build an anonymous type implementing `Future` |
| `.await` | poll the inner future; while it is pending, return `Pending` from the outer one |
| `std::task::Wake` | the easy way to build a `Waker` from an `Arc` |
| `Waker::noop()` | a waker that does nothing, for futures that never wait |

## Futures are lazy

Calling an `async fn` only builds the future. Nothing in its body runs until something polls it.

{{example async_lazy}}

## A hand-written future and a tiny executor

`CountDown` is pending twice before it is ready. `block_on` polls it, and between polls sleeps on a condition variable until the waker is called. This is, in miniature, what `#[tokio::main]` does.

{{example async_future_manual}}

## What async fn compiles into

`two_steps` above becomes roughly this enum, with the variables that must survive across each `.await` stored in the variant:

```rust
enum TwoSteps {
    Start,
    WaitingFirst { fut: CountDown },
    WaitingSecond { a: &'static str, fut: CountDown },
    Done,
}
```

Each `poll` resumes from the current variant, polls the inner future, and either moves to the next variant or returns `Pending`. That is why a future's size is the size of its largest state (32 bytes here), and why holding a big array across an `.await` makes the future big.

## Why Pin exists

A state machine may store a reference to one of its own fields, for example a borrow of a local variable that lives across an `.await`. If the future moved in memory after being polled, that reference would dangle. `Pin` guarantees it will not move. Types that do not care, which is most types, implement `Unpin` and can be moved freely even when pinned.

## Coming from Ruby or JavaScript

- A JavaScript promise starts running when created and is driven by the event loop. A Rust future does nothing until polled, has no built-in runtime, and can be cancelled simply by dropping it.

## Common errors

**"future cannot be sent between threads safely".** Some value held across an `.await` is not `Send`, so the state machine is not `Send`. Drop it before the `.await`.

**"`T` cannot be unpinned".** An API needs `Unpin` (such as calling `.poll` on `&mut fut`). Pin it first with `std::pin::pin!` or `Box::pin`.

**A future that never completes.** A hand-written future returned `Pending` without arranging a wake-up, so nothing polls it again.

## Under the hood

The compiler lowers `async` bodies to coroutines and then to the state-machine enum, which is why futures need no heap allocation unless you box them. Executors keep a queue of tasks; a waker usually pushes its task back on that queue. I/O futures register the waker with the reactor (epoll or kqueue) and are woken when the socket is ready.

## Links

- [std::future](https://doc.rust-lang.org/std/future/index.html), [std::task](https://doc.rust-lang.org/std/task/index.html), [std::pin](https://doc.rust-lang.org/std/pin/index.html)
- [Asynchronous Programming in Rust: under the hood](https://rust-lang.github.io/async-book/)
