fn main() {
    let result = std::panic::catch_unwind(|| {
        let v: Vec<i32> = Vec::new();
        v[3] // index out of bounds: panics
    });
    println!("caught a panic: {}", result.is_err());

    let checked = [1, 2, 3].get(9);
    println!("get instead of indexing: {checked:?}");

    let n: Result<i32, _> = "abc".parse::<i32>();
    if let Err(e) = &n {
        println!("handled error instead of unwrap: {e}");
    }
}
