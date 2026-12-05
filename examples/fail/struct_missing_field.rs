struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1 }; // error[E0063]: missing field `y` in initializer of `Point`
    println!("{}", p.x);
}
