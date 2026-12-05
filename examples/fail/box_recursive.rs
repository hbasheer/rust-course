#[derive(Debug)]
enum List { // error[E0072]: recursive type `List` has infinite size
    Node(i32, List),
    End,
}

fn main() {
    println!("{:?}", List::End);
}
