trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str;
}

struct Circle(f64);
struct Square(f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn name(&self) -> &'static str {
        "circle"
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> &'static str {
        "square"
    }
}

fn print_static(s: &impl Shape) {
    // one copy of this function per concrete type
    println!("static: {} {:.2}", s.name(), s.area());
}

fn print_dynamic(s: &dyn Shape) {
    // one copy, method looked up in a vtable at run time
    println!("dynamic: {} {:.2}", s.name(), s.area());
}

fn make(kind: &str) -> Box<dyn Shape> {
    // the concrete type depends on run-time data: needs dyn
    if kind == "c" { Box::new(Circle(1.0)) } else { Box::new(Square(2.0)) }
}

fn evens(limit: u32) -> impl Iterator<Item = u32> {
    // one concrete hidden type: no box needed
    (0..limit).filter(|n| n % 2 == 0)
}

fn main() {
    print_static(&Circle(1.0));
    print_dynamic(&Square(3.0));

    let shapes: Vec<Box<dyn Shape>> = vec![make("c"), make("s"), Box::new(Circle(0.5))];
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    println!("{} shapes, total area {total:.2}", shapes.len());

    println!("{:?}", evens(9).collect::<Vec<_>>());
    println!("&dyn Shape is {} bytes, &Circle is {}", std::mem::size_of::<&dyn Shape>(), std::mem::size_of::<&Circle>());
}
