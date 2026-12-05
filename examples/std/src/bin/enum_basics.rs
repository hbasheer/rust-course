use std::f64::consts::PI;

#[derive(Debug)]
enum Shape {
    Circle { radius: f64 }, // struct-like variant
    Rect(f64, f64), // tuple-like variant
    Empty, // no data
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => PI * radius * radius,
            Shape::Rect(w, h) => w * h,
            Shape::Empty => 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Status {
    Active = 1,
    Banned = 9,
}

fn main() {
    let shapes = [Shape::Circle { radius: 1.0 }, Shape::Rect(2.0, 3.0), Shape::Empty];
    for s in &shapes {
        println!("{s:?} area {:.2}", s.area());
    }
    println!("{:?} as number: {}", Status::Banned, Status::Banned as i32);
    let current = Status::Active;
    println!("is banned: {}", current == Status::Banned);
}
