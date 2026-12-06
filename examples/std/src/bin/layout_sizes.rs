use std::mem::{align_of, size_of};
use std::num::NonZeroU32;

#[allow(dead_code)]
struct Padded {
    a: u8,
    b: u32,
    c: u8,
} // Rust may reorder fields: b, a, c -> 4 + 1 + 1, rounded up to the alignment of 4

#[allow(dead_code)]
#[repr(C)]
struct PaddedC {
    a: u8,
    b: u32,
    c: u8,
} // C layout keeps the order: 1 + 3 padding + 4 + 1 + 3 padding

#[allow(dead_code)]
enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Empty,
}

struct Marker; // zero-sized

fn main() {
    println!("u8 {} u32 {} u64 {} u128 {}", size_of::<u8>(), size_of::<u32>(), size_of::<u64>(), size_of::<u128>());
    println!("align of u64: {}", align_of::<u64>());
    println!("Padded (Rust layout): {}", size_of::<Padded>());
    println!("PaddedC (repr(C)): {}", size_of::<PaddedC>());
    println!("Shape (tag + largest variant): {}", size_of::<Shape>());
    println!("Marker and (): {} {}", size_of::<Marker>(), size_of::<()>());
    println!("Vec<Marker> stores nothing per item: {}", size_of::<Vec<Marker>>());
    println!("Option<u32>: {} but Option<NonZeroU32>: {}", size_of::<Option<u32>>(), size_of::<Option<NonZeroU32>>());
    println!("Option<Box<u8>> uses null as None: {}", size_of::<Option<Box<u8>>>());
    println!("&[u8] and &str: {} {}", size_of::<&[u8]>(), size_of::<&str>());
    println!("Box<dyn Fn()>: {}", size_of::<Box<dyn Fn()>>());
    println!("char: {}, bool: {}", size_of::<char>(), size_of::<bool>());
}
