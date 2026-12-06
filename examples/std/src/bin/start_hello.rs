fn main() {
    let name = "Rust";
    let editions = [2015, 2018, 2021, 2024];
    println!("Hello, {name}!");
    println!("editions so far: {editions:?}, latest {}", editions[editions.len() - 1]);
}
