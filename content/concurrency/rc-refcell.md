---
title: Rc, RefCell and Cell
section: concurrency
order: 20
roadmap: [RC]
summary: Shared ownership in one thread, and interior mutability checked at run time.
---

`Rc<T>` lets several owners share one value in a single thread; it counts the owners and drops the value when the last one goes. It only gives shared access. To change a value through a shared reference, wrap it in `RefCell<T>`, which checks the borrow rules at run time, or `Cell<T>` for small `Copy` values. `Rc<RefCell<T>>` is the usual shared, mutable, single-threaded value.

## Cheat sheet

| You want to | Write |
|---|---|
| Share a value | `let a = Rc::new(x); let b = Rc::clone(&a);` |
| Count owners | `Rc::strong_count(&a)` |
| A link that does not keep it alive | `Rc::downgrade(&a)` gives `Weak<T>`, then `.upgrade()` returns `Option<Rc<T>>` |
| Change data behind `&` | `RefCell<T>`: `.borrow()`, `.borrow_mut()` |
| Without risking a panic | `.try_borrow()`, `.try_borrow_mut()` |
| A counter or flag behind `&` | `Cell<T>`: `.get()`, `.set(v)`, `.replace(v)` |
| Shared and mutable | `Rc<RefCell<T>>` |
| Initialize once, lazily | `std::cell::OnceCell<T>` |
| The same across threads | `Arc<Mutex<T>>`, see [Arc and Mutex](#/arc-mutex) |

## Rc, Weak, RefCell and Cell

{{example rc_refcell}}

## Coming from Ruby or JavaScript

- In Ruby and JavaScript every object can be shared and mutated freely. `Rc<RefCell<T>>` is how you opt into that in Rust, and the `RefCell` turns a data race on the same value into a clear panic instead of silent corruption.
- Graphs and trees with parent links are where you meet this most. Use `Weak` for the back links, or store nodes in a `Vec` and refer to them by index.

## Common compiler errors

**E0596, cannot borrow data in an `Rc` as mutable.** `Rc` gives shared access only. Wrap the inner value: `Rc<RefCell<Vec<i32>>>`.

{{example rc_mutate}}

**E0277, `Rc<T>` cannot be sent between threads safely.** `Rc` uses a non-atomic counter. Use `Arc` across threads.

**Runtime panic: already borrowed: BorrowMutError.** Two `borrow_mut()` calls (or a `borrow` and a `borrow_mut`) overlap. Drop the first borrow before the second, or use `try_borrow_mut`.

## Under the hood

`Rc::new` allocates one block holding the strong count, the weak count and the value. Cloning increments the strong count, dropping decrements it, and the value is dropped at zero. A cycle of `Rc`s never reaches zero and leaks, which is why back links use `Weak`. `RefCell` stores a borrow counter next to the value and checks it on every `borrow` call.

## Links

- [The Rust Book, 15.4: Rc<T>](https://doc.rust-lang.org/book/ch15-04-rc.html) and [15.5: RefCell<T>](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
- [`std::cell`](https://doc.rust-lang.org/std/cell/index.html)
