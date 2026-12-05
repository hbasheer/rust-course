#[derive(Debug)]
enum List {
    Node(i32, Box<List>), // Box gives the recursive type a known size
    End,
}

use List::{End, Node};

fn sum(list: &List) -> i32 {
    match list {
        Node(v, rest) => v + sum(rest),
        End => 0,
    }
}

trait Animal {
    fn sound(&self) -> &'static str;
}
struct Cow;
impl Animal for Cow {
    fn sound(&self) -> &'static str {
        "moo"
    }
}

fn main() {
    let b = Box::new(5); // the 5 lives on the heap
    println!("boxed {} doubled {}", b, *b * 2); // * dereferences

    let list = Node(1, Box::new(Node(2, Box::new(Node(3, Box::new(End))))));
    println!("{list:?} sum {}", sum(&list));

    let animal: Box<dyn Animal> = Box::new(Cow); // a trait object
    println!("{}", animal.sound());

    let big = Box::new([0u8; 1_000_000]); // keep large data off the stack
    println!("big len {}", big.len());

    let s: Box<str> = "fixed".into(); // a string that will not grow
    println!("{s}");
}
