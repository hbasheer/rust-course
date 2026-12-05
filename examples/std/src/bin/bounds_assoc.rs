use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

trait Container {
    type Item; // associated type: chosen once by each implementer
    fn get(&self, i: usize) -> Option<&Self::Item>;
    fn first(&self) -> Option<&Self::Item> {
        self.get(0)
    }
}

struct Stack {
    items: Vec<String>,
}

impl Container for Stack {
    type Item = String;
    fn get(&self, i: usize) -> Option<&String> {
        self.items.get(i)
    }
}

fn print_first<C>(c: &C)
where
    C: Container,
    C::Item: Debug, // a bound on the associated type
{
    println!("first: {:?}", c.first());
}

fn count<T, I>(items: I) -> HashMap<T, usize>
where
    I: IntoIterator<Item = T>, // fix the associated type with Item = T
    T: Eq + Hash,
{
    let mut map = HashMap::new();
    for item in items {
        *map.entry(item).or_insert(0) += 1;
    }
    map
}

fn main() {
    let s = Stack { items: vec!["a".into(), "b".into()] };
    print_first(&s);
    let counts = count("hello".chars());
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort();
    println!("{pairs:?}");
}
