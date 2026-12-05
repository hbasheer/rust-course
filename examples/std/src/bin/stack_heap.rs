use std::collections::{BTreeMap, HashMap};
use std::mem::size_of;

#[allow(dead_code)]
struct Point {
    x: f64,
    y: f64,
}

fn main() {
    println!("i32: {}", size_of::<i32>());
    println!("Point (inline fields): {}", size_of::<Point>());
    println!("[u8; 100] (inline array): {}", size_of::<[u8; 100]>());
    println!("Box<[u8; 100]> (pointer): {}", size_of::<Box<[u8; 100]>>());
    println!("String / Vec<u8>: {} / {}", size_of::<String>(), size_of::<Vec<u8>>());
    println!("&str / &[u8] (fat pointers): {} / {}", size_of::<&str>(), size_of::<&[u8]>());
    println!("HashMap / BTreeMap: {} / {}", size_of::<HashMap<u32, u32>>(), size_of::<BTreeMap<u32, u32>>());
    println!("&u8 / Option<&u8>: {} / {}", size_of::<&u8>(), size_of::<Option<&u8>>());

    let on_stack = [0u8; 4];
    let mut on_heap = vec![0u8; 4];
    on_heap.push(1); // a Vec can grow, so its buffer is on the heap
    let boxed = Box::new(7);
    println!("stack array {:?}, heap vec len {}, boxed {}", on_stack, on_heap.len(), *boxed);
}
