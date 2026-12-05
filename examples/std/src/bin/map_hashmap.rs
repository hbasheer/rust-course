use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert("apple".to_string(), 3);
    stock.insert("pear".to_string(), 0);

    println!("apple: {:?}", stock.get("apple")); // Option<&u32>
    println!("kiwi: {:?}", stock.get("kiwi"));
    println!("has pear: {}", stock.contains_key("pear"));

    if let Some(n) = stock.get_mut("apple") {
        *n += 10;
    }
    let old = stock.insert("pear".to_string(), 5); // returns the previous value
    println!("pear was {old:?}");
    stock.remove("pear");

    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1; // insert if missing, then update
    }

    let mut sorted: Vec<_> = counts.iter().collect(); // HashMap order is random
    sorted.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{sorted:?}");

    let from_pairs: HashMap<&str, i32> = [("a", 1), ("b", 2)].into_iter().collect();
    println!("len {} sum of values {}", from_pairs.len(), from_pairs.values().sum::<i32>());
    println!("apple now {}", stock["apple"]);
}
