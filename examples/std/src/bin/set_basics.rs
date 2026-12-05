use std::collections::{BTreeSet, HashSet};

fn main() {
    let mut seen = HashSet::new();
    for word in ["a", "b", "a", "c", "b"] {
        if !seen.insert(word) {
            // insert returns false when the value was already there
            println!("duplicate: {word}");
        }
    }
    println!("unique count {}, has c: {}", seen.len(), seen.contains("c"));

    let rust: BTreeSet<&str> = ["ana", "bo", "cy"].into(); // BTreeSet prints in order
    let go: BTreeSet<&str> = ["bo", "cy", "dee"].into();

    println!("both: {:?}", rust.intersection(&go).collect::<Vec<_>>());
    println!("either: {:?}", rust.union(&go).collect::<Vec<_>>());
    println!("rust only: {:?}", rust.difference(&go).collect::<Vec<_>>());
    println!("one but not both: {:?}", rust.symmetric_difference(&go).collect::<Vec<_>>());
    println!("subset: {}", BTreeSet::from(["bo"]).is_subset(&rust));

    let mut nums = vec![3, 1, 3, 2, 1];
    let unique: BTreeSet<_> = nums.drain(..).collect();
    println!("sorted unique: {unique:?}, smallest {:?}", unique.first());
}
