fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n // move: the closure takes ownership of n
}

fn main() {
    let add_one = |x: i32| x + 1;
    let square = |x| x * x; // types inferred from first use
    println!("{} {}", add_one(4), square(5));
    println!("{}", apply_twice(add_one, 10));

    let add5 = make_adder(5);
    println!("{}", add5(1));

    let threshold = 3;
    let big: Vec<i32> = vec![1, 4, 2, 8].into_iter().filter(|&n| n > threshold).collect();
    println!("{big:?}"); // the closure borrowed threshold

    let mut hits = 0;
    let mut record = || hits += 1; // FnMut: changes captured state
    record();
    record();
    println!("hits = {hits}");

    let name = String::from("ana");
    let consume = move || name.len(); // name moved into the closure
    println!("len = {}", consume());
}
