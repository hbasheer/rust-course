fn min_max(values: &[i32]) -> (i32, i32) {
    let mut lo = values[0];
    let mut hi = values[0];
    for &v in values {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    (lo, hi) // return several values as a tuple
}

fn main() {
    let point: (i32, f64, &str) = (3, 4.5, "p");
    println!("{} {} {}", point.0, point.1, point.2);
    let (lo, hi) = min_max(&[4, -2, 9]);
    println!("lo={lo} hi={hi}");

    let unit = (); // the empty tuple: "no value"
    println!("{unit:?}");

    let days = ["mon", "tue", "wed"]; // [&str; 3], fixed length
    let zeros = [0u8; 4]; // four zeros
    println!("{} {:?} len={}", days[1], zeros, days.len());

    let grid = [[1, 2], [3, 4]];
    println!("grid[1][0] = {}", grid[1][0]);
    println!("get(10): {:?}", days.get(10)); // None instead of a panic
}
