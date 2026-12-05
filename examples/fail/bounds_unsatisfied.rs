use std::collections::HashSet;

#[derive(PartialEq, Eq)]
struct Tag(String);

fn main() {
    let mut tags = HashSet::new();
    tags.insert(Tag("rust".into())); // error[E0277]: the trait bound `Tag: Hash` is not satisfied
    println!("{}", tags.len());
}
