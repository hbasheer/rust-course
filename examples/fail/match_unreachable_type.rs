fn main() {
    let n: i32 = 5;
    match n {
        "five" => println!("five"), // error[E0308]: mismatched types, expected `i32`, found `&str`
        _ => println!("other"),
    }
}
