fn describe(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 => "one or two", // several values
        3..=9 => "a few", // a range
        x if x < 0 => "negative", // a guard
        _ => "many", // everything else
    }
}

struct Point {
    x: i32,
    y: i32,
}

fn main() {
    for n in [0, 2, 5, -4, 50] {
        println!("{n}: {}", describe(n));
    }

    let p = Point { x: 0, y: 7 };
    match p {
        Point { x: 0, y } => println!("on the y axis at {y}"),
        Point { x, y: 0 } => println!("on the x axis at {x}"),
        Point { x, y } => println!("at {x},{y}"),
    }

    let pair = (3, -3);
    match pair {
        (a, b) if a + b == 0 => println!("opposites"),
        (a, _) => println!("first is {a}"),
    }

    let msg = Some(42);
    if let Some(n @ 40..=50) = msg {
        println!("bound {n} with @");
    }
}
