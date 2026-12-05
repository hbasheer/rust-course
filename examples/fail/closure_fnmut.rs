fn call_twice(f: impl Fn()) {
    f();
    f();
}

fn main() {
    let mut count = 0;
    call_twice(|| count += 1); // error[E0594]: cannot assign to `count`, as it is a captured variable in a `Fn` closure
    println!("{count}");
}
