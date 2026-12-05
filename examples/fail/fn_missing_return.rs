fn square(x: i32) -> i32 {
    x * x; // error[E0308]: mismatched types, the semicolon turns the value into ()
}

fn main() {
    println!("{}", square(4));
}
