use std::mem::size_of;

fn main() {
    // String = pointer + capacity + length; &str = pointer + length
    println!("String: {} bytes", size_of::<String>());
    println!("&str:   {} bytes", size_of::<&str>());

    let s = String::with_capacity(32);
    println!("empty with capacity 32: len {} cap {}", s.len(), s.capacity());
}
