fn main() {
    let n = 3;
    let label = if n > 2 { "big" } else { 0 }; // error[E0308]: `if` and `else` have incompatible types
    println!("{label}");
}
