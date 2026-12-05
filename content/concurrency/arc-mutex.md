---
title: Arc, Mutex and RwLock
section: concurrency
order: 30
roadmap: [Arc, Mutex, RwLock]
summary: Sharing data between threads safely.
---

`Arc<T>` is `Rc` with an atomic counter, so several threads can own one value. Like `Rc`, it only gives shared access. To change the value from several threads, put it in a `Mutex<T>` (one thread at a time) or an `RwLock<T>` (many readers or one writer). `Arc<Mutex<T>>` is the standard shared, mutable, thread-safe value.

## Cheat sheet

| You want to | Write |
|---|---|
| Share across threads | `let a = Arc::new(x); let b = Arc::clone(&a);` |
| Change it from many threads | `Arc<Mutex<T>>`, then `*m.lock().unwrap() += 1` |
| Many readers, rare writers | `Arc<RwLock<T>>`, `.read().unwrap()`, `.write().unwrap()` |
| Avoid blocking | `m.try_lock()` |
| A counter or flag | an atomic, see [atomics](#/atomics) |
| Initialize a global once | `static CONFIG: OnceLock<T>`, `LazyLock<T>` |
| Keep the lock short | lock in a small block, or take what you need and drop the guard |
| In async code | `tokio::sync::Mutex` when holding the lock across `.await` |

## Arc, Mutex and RwLock in threads

{{example arc_mutex}}

## Coming from Ruby or JavaScript

- JavaScript has no shared-memory threads in normal code, and Ruby's GVL hides many races. In Rust, threads really run in parallel, and the compiler refuses to compile code that shares unprotected mutable data between them.
- `Mutex::lock()` returns a guard. There is no `unlock()`: the lock is released when the guard is dropped.

## Common compiler errors

**E0277, `Rc<T>` cannot be sent between threads safely.** Use `Arc` instead of `Rc`, and `Mutex` instead of `RefCell`.

{{example arc_rc_thread}}

**E0373, closure may outlive the current function.** The thread borrows a local. Add `move` and clone the `Arc` into the closure.

**E0596, cannot borrow data in an `Arc` as mutable.** `Arc` is shared. Put a `Mutex` or `RwLock` inside.

**Deadlock (no error, the program hangs).** Two threads lock two mutexes in opposite orders, or one thread locks the same mutex twice. Always lock in the same order and keep guards short.

## Under the hood

`Arc` uses atomic increments and decrements, slightly slower than `Rc`. `Mutex` in std is a futex-based lock on Linux. If a thread panics while holding the lock, the mutex becomes poisoned and `lock()` returns `Err`; `unwrap()` passes that panic along, which is usually what you want. Thread safety is tracked by the `Send` and `Sync` traits: `Send` types may move to another thread, `Sync` types may be shared between threads by reference.

## Links

- [The Rust Book, 16.3: Shared-State Concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html)
- [`std::sync`](https://doc.rust-lang.org/std/sync/index.html)
