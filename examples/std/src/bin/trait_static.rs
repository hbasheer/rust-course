trait Shape {
    const SIDES: u32; // an associated constant
    fn new_unit() -> Self; // no self: called on the type
    fn area(&self) -> f64;
}

struct Square(f64);
struct Triangle(f64, f64);

impl Shape for Square {
    const SIDES: u32 = 4;
    fn new_unit() -> Self {
        Square(1.0)
    }
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Shape for Triangle {
    const SIDES: u32 = 3;
    fn new_unit() -> Self {
        Triangle(1.0, 1.0)
    }
    fn area(&self) -> f64 {
        0.5 * self.0 * self.1
    }
}

trait Named {
    fn label(&self) -> String;
}

trait Loud: Named {
    // supertrait: anything Loud must also be Named
    fn shout(&self) -> String {
        self.label().to_uppercase()
    }
}

struct Bell;
impl Named for Bell {
    fn label(&self) -> String {
        "ding".into()
    }
}
impl Loud for Bell {}

fn main() {
    println!("square: {} sides, unit area {}", Square::SIDES, Square::new_unit().area());
    println!("triangle: {} sides, unit area {}", Triangle::SIDES, Triangle::new_unit().area());
    println!("{}", Bell.shout());
}
