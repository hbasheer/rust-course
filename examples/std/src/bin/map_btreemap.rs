use std::collections::BTreeMap;

fn main() {
    let mut scores = BTreeMap::new(); // keys stay sorted
    scores.insert("cy", 70);
    scores.insert("ana", 90);
    scores.insert("bo", 85);

    for (name, score) in &scores {
        println!("{name}: {score}");
    }
    println!("first {:?} last {:?}", scores.first_key_value(), scores.last_key_value());

    let mut by_year = BTreeMap::new();
    for (year, event) in [(2015, "1.0"), (2018, "2018 edition"), (2021, "2021 edition"), (2024, "2024 edition")] {
        by_year.insert(year, event);
    }
    let recent: Vec<_> = by_year.range(2018..2024).collect(); // a key range
    println!("{recent:?}");

    let mut groups: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    for word in ["hi", "rust", "go", "zig", "java"] {
        groups.entry(word.len()).or_default().push(word);
    }
    println!("{groups:?}");
}
