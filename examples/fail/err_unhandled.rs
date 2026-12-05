fn main() {
    let port: u16 = "8080".parse(); // error[E0308]: mismatched types, expected `u16`, found `Result<_, _>`
    println!("{port}");
}
