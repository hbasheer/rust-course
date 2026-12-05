fn largest<T>(items: &[T]) -> &T {
    let mut best = &items[0];
    for item in items {
        if item > best { // error[E0369]: binary operation `>` cannot be applied to type `&T`
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[1, 2]));
}
