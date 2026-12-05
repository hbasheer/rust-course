struct Point {
    x: i32,
}

fn main() {
    let p = Point { x: 1 };
    println!("{:?}", p); // error[E0277]: `Point` doesn't implement `Debug`
    println!("{}", p.x);
}
