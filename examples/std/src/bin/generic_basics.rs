use std::fmt::Display;

fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    best
}

#[derive(Debug)]
struct Pair<T> {
    a: T,
    b: T,
}

impl<T: PartialOrd + Display> Pair<T> {
    fn bigger(&self) -> &T {
        if self.a >= self.b { &self.a } else { &self.b }
    }
}

impl Pair<f64> {
    // methods only for one concrete type
    fn average(&self) -> f64 {
        (self.a + self.b) / 2.0
    }
}

fn show_all<T>(items: &[T]) -> String
where
    T: Display, // a where clause reads better with many bounds
{
    items.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")
}

fn main() {
    println!("{} {} {}", largest(&[3, 9, 2]), largest(&[1.5, 0.2]), largest(&['x', 'b']));
    let p = Pair { a: 4, b: 7 };
    println!("{:?} bigger {}", p, p.bigger());
    println!("average {}", Pair { a: 1.0, b: 2.0 }.average());
    println!("{}", show_all(&["a", "b", "c"]));
    let parsed = "12".parse::<u8>(); // turbofish: give the type parameter explicitly
    println!("{parsed:?}");
}
