---
title: Stacks, queues and linked lists
section: collections
order: 40
roadmap: [Stack, Queue, LinkedList]
summary: Vec as a stack, VecDeque as a queue or ring buffer, and when LinkedList fits.
---

There is no separate stack or queue type. A `Vec` is a stack (push and pop at the end). `VecDeque` is a double-ended queue backed by a ring buffer, cheap at both ends. `LinkedList` exists, but it is almost always slower than `Vec` or `VecDeque`.

## Cheat sheet

| You want | Use | Add | Remove | Peek |
|---|---|---|---|---|
| A stack (LIFO) | `Vec<T>` | `push(x)` | `pop()` | `last()` |
| A queue (FIFO) | `VecDeque<T>` | `push_back(x)` | `pop_front()` | `front()` |
| Both ends | `VecDeque<T>` | `push_front`, `push_back` | `pop_front`, `pop_back` | `front()`, `back()` |
| A fixed-size window | `VecDeque<T>` | `push_back`, then `pop_front` when full | | |
| A priority queue | `BinaryHeap<T>` | see [BinaryHeap](#/binary-heap) | | |
| O(1) splicing of lists | `LinkedList<T>` | `push_back`, `append(&mut other)` | `pop_front` | `front()` |

`VecDeque` also supports indexing (`q[i]`), `rotate_left`, `make_contiguous` and iteration from front to back.

## Stack, queue and linked list

{{example deque_stack_queue}}

## Coming from Ruby or JavaScript

- Ruby's `push`/`pop` and `shift`/`unshift` on one Array map onto `Vec` for the end and `VecDeque` for the front. `Vec::remove(0)` works but shifts every element, O(n).
- JavaScript's `array.shift()` is the same trap: use `VecDeque::pop_front`.

## Common compiler errors

**E0599, no method named `push_front` found for `Vec`.** `Vec` only grows at the end. Use `VecDeque`.

**E0502 while iterating and pushing.** As with `Vec`, you cannot push into a queue while borrowing it. Use `while let Some(x) = q.pop_front()` and push new work inside the loop.

## Under the hood

`VecDeque` stores elements in one heap buffer with a head index that wraps around, so both ends are O(1) and memory stays contiguous in at most two slices (`as_slices()`). `LinkedList` allocates a node per element and follows pointers, which defeats the CPU cache; reach for it only when you splice large lists often.

## Links

- [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) and [`LinkedList`](https://doc.rust-lang.org/std/collections/struct.LinkedList.html) in std
- [Choosing a collection](https://doc.rust-lang.org/std/collections/index.html#when-should-you-use-which-collection)
