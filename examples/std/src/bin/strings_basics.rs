fn main() {
    let literal: &str = "hello"; // borrowed, baked into the binary
    let mut owned = String::from(literal); // owned, on the heap
    owned.push_str(", world");
    owned.push('!');

    let name = "Rust";
    let greeting = format!("{owned} from {name}");

    println!("{greeting}");
    println!("len = {}", greeting.len());
    println!("room to grow: {}", greeting.capacity() >= greeting.len());
    println!("is_empty = {}", String::new().is_empty());
}
