---
title: Memory layout
section: internals
order: 10
roadmap: ["Deep Dive: Stack vs Heap"]
summary: Size, alignment, padding, field order, repr(C), enum tags, niches and zero-sized types.
---

Every type has a size and an alignment known at compile time (except `str`, slices and `dyn Trait`, which live behind pointers). Fields are padded so each starts at a multiple of its alignment. By default Rust may reorder fields to reduce padding; `#[repr(C)]` keeps the declared order for C interop. Enums store a tag, unless a niche (an impossible value such as a null pointer) can encode the variant for free.

## Cheat sheet

| You want to | Write |
|---|---|
| Size and alignment | `std::mem::size_of::<T>()`, `align_of::<T>()`, `size_of_val(&x)` |
| A field's offset | `std::mem::offset_of!(Header, flags)` |
| C-compatible layout | `#[repr(C)]` |
| The same layout as the single field | `#[repr(transparent)]` (newtypes passed to C or used in unsafe code) |
| A fixed tag type for an enum | `#[repr(u8)]`, `#[repr(i32)]` |
| No padding (unaligned fields) | `#[repr(packed)]`, rarely needed, and references to fields become unsafe |
| More alignment | `#[repr(align(64))]` (for example to avoid false sharing between threads) |
| Free `None` for numbers | `NonZeroU32` and friends make `Option<NonZeroU32>` 4 bytes |
| Bytes of a number | `n.to_le_bytes()`, `u32::from_be_bytes(bytes)` |

## Sizes, padding and niches

{{example layout_sizes}}

## Field offsets and repr

{{example layout_offsets}}

## Rules of thumb

- A struct is at least the sum of its fields, rounded up to its largest alignment.
- An enum is its largest variant plus a tag, unless a niche absorbs the tag.
- `Option<&T>`, `Option<Box<T>>`, `Option<NonZero*>` and `Option<fn()>` are the same size as the inner type.
- Zero-sized types (unit structs, `()`, `PhantomData`) take no space, so `HashSet<T>` is a `HashMap<T, ()>` at no cost.
- Pointers to unsized data are fat: `&str`, `&[T]` and `&dyn Trait` are two words.

## Coming from Ruby or JavaScript

- In Ruby and JavaScript every object has a header and fields are references to more objects. Rust structs are plain bytes laid out inline, so a `Vec<Point>` of a million points is one block of 16 MB, not a million allocations.

## Common errors

**E0072, recursive type has infinite size.** A type containing itself has no fixed size; put the recursive field behind `Box`, `Vec` or `Rc`.

**Relying on field order without `repr(C)`.** The default layout is unspecified and can change between compiler versions. Anything that reads raw bytes (FFI, file formats, `transmute`) needs `#[repr(C)]` or explicit parsing.

## Under the hood

The compiler computes layouts during type checking. Niche optimization uses invalid bit patterns of a field (a null pointer, a `bool` value of 2, a `char` above `0x10FFFF`) to encode enum variants. Alignment exists because CPUs load aligned values faster, and some architectures cannot load unaligned ones at all.

## Links

- [Reference: type layout](https://doc.rust-lang.org/reference/type-layout.html) and [the Rustonomicon: data layout](https://doc.rust-lang.org/nomicon/data.html)
