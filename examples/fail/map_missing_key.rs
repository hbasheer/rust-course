use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert("ana", 31);
    let age: i32 = ages.get("ana"); // error[E0308]: mismatched types, expected `i32`, found `Option<&{integer}>`
    println!("{age}");
}
