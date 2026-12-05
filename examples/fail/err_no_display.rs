#[derive(Debug)]
struct MyError;

impl std::error::Error for MyError {} // error[E0277]: `MyError` doesn't implement `std::fmt::Display`

fn main() {
    println!("{:?}", MyError);
}
