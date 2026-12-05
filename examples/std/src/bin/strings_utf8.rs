fn main() {
    let word = "مرحبا";

    println!("bytes: {}", word.len());
    println!("chars: {}", word.chars().count());
    println!("first char: {:?}", word.chars().next());
    println!("first two bytes: {:?}", word.get(0..2));
    println!("first byte alone: {:?}", word.get(0..1)); // not a char boundary

    for (i, c) in word.char_indices().take(2) {
        println!("char {c} starts at byte {i}");
    }
}
