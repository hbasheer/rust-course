fn add(a: i32, b: i32) -> i32 {
    a + b // no semicolon: this is the return value
}

fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        return None; // early return
    }
    Some(a / b)
}

fn log(message: &str) {
    // no return type means it returns ()
    println!("[log] {message}");
}

fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x) // functions are values too
}

fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    println!("{}", add(2, 3));
    println!("{:?} {:?}", divide(1.0, 4.0), divide(1.0, 0.0));
    log("started");
    println!("{}", apply(double, 21));
}
