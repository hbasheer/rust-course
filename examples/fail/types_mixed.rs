fn charge(cents: i64) -> i64 {
    cents * 2
}

fn main() {
    let price: i32 = 500;
    println!("{}", charge(price)); // error[E0308]: mismatched types, expected `i64`, found `i32`
}
