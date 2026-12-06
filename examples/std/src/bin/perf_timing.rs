use std::hint::black_box;
use std::time::Instant;

fn sum_loop(n: u64) -> u64 {
    let mut total = 0;
    for i in 0..n {
        total += i;
    }
    total
}

fn sum_formula(n: u64) -> u64 {
    n * (n - 1) / 2
}

fn main() {
    let n = black_box(10_000_000); // black_box: the compiler cannot precompute the result
    let start = Instant::now();
    let a = sum_loop(n);
    let loop_time = start.elapsed();

    let start = Instant::now();
    let b = sum_formula(n);
    let formula_time = start.elapsed();

    println!("same result: {}", a == b);
    println!("loop:    {loop_time:?}"); // a rough single measurement; use criterion for real numbers
    println!("formula: {formula_time:?}");
}
