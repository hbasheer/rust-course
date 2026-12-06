---
title: Send and Sync
section: internals
order: 30
roadmap: [Concurrency & Parallelism]
summary: The two marker traits behind thread safety, which types have them, and why.
---

`Send` means a value can be moved to another thread. `Sync` means a value can be shared between threads by reference, that is, `&T` is `Send`. They are auto traits: the compiler implements them for a type when all of its fields have them. `thread::spawn` and `tokio::spawn` require `Send`, which is how data races become compile errors.

## Cheat sheet

| Type | Send | Sync | Why |
|---|---|---|---|
| `i32`, `String`, `Vec<T>` (of Send/Sync `T`) | yes | yes | plain owned data |
| `Rc<T>` | no | no | its counter is not atomic |
| `Arc<T>` | if `T: Send + Sync` | if `T: Send + Sync` | atomic counter |
| `Cell<T>`, `RefCell<T>` | if `T: Send` | no | unsynchronized interior mutability |
| `Mutex<T>` | if `T: Send` | if `T: Send` | access is locked |
| `RwLock<T>` | if `T: Send` | if `T: Send + Sync` | readers share `&T` |
| `MutexGuard<'_, T>` | no | if `T: Sync` | must be unlocked on the thread that locked it |
| `&T` | if `T: Sync` | if `T: Sync` | |
| `*const T`, `*mut T` | no | no | the compiler cannot know |

| You want to | Write |
|---|---|
| Check a type at compile time | `fn assert_send<T: Send>() {}`, then `assert_send::<MyType>();` |
| Share mutable data across threads | `Arc<Mutex<T>>`, `Arc<RwLock<T>>`, atomics |
| Opt a type out | a field such as `PhantomData<*const ()>` |
| Opt in (when you guarantee it) | `unsafe impl Send for MyType {}` |
| Require it in generics | `T: Send + 'static`, `Box<dyn Fn() + Send + Sync>` |

## Checking and using them

{{example send_sync_demo}}

## The errors they produce

`Rc` cannot cross threads:

{{example send_rc_thread}}

`Cell` cannot be shared between threads, even inside an `Arc`:

{{example sync_cell_shared}}

## Coming from Ruby or JavaScript

- Neither language has an equivalent, because neither lets two threads mutate the same object freely (JavaScript has one thread, Ruby has the GVL). These traits are what let Rust run threads truly in parallel while still ruling out races.

## Common errors

**E0277, `X` cannot be sent between threads safely.** Swap the single-threaded type for its thread-safe counterpart: `Rc` to `Arc`, `RefCell` to `Mutex`, `Cell` to an atomic.

**E0277, `X` cannot be shared between threads safely.** The value is reachable from several threads through `&` or `Arc`, so it must be `Sync`. Wrap it in a `Mutex`.

**"future cannot be sent between threads safely".** An async task holds a non-`Send` value across an `.await`; see [how async works](#/async-internals).

## Under the hood

`Send` and `Sync` have no methods and cost nothing at run time; they are facts the compiler tracks through generics. Their implementations for primitives and standard types are written once in the standard library, many as `unsafe impl` backed by careful reasoning, and every other type inherits them structurally from its fields.

## Links

- [The Rust Book, 16.4: Send and Sync](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html) and [the Rustonomicon](https://doc.rust-lang.org/nomicon/send-and-sync.html)
