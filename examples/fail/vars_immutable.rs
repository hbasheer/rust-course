fn main() {
    let total = 10;
    total += 1; // error[E0384]: cannot assign twice to immutable variable `total`
    println!("{total}");
}
