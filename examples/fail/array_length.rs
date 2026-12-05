fn main() {
    let rgb: [u8; 3] = [255, 0, 0, 0]; // error[E0308]: mismatched types, expected 3 elements
    println!("{rgb:?}");
}
