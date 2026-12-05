fn main() {
    let n: i32 = "5".parse()?; // error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option`
    println!("{n}");
}
