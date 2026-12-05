fn main() {
    let v = vec![1, 2, 3];
    let doubled = v.iter().map(|x| x * 2).collect(); // error[E0283]: type annotations needed
    println!("{doubled:?}");
}
