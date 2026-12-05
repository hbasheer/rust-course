async fn answer() -> u32 {
    42
}

async fn run() {
    let n: u32 = answer(); // error[E0308]: mismatched types, expected `u32`, found future
    println!("{n}");
}

fn main() {
    let _ = run();
}
