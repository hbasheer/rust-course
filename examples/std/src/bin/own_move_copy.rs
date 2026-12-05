fn take(s: String) -> usize {
    s.len() // s is dropped at the end of this function
}

fn give_back(s: String) -> String {
    s // ownership moves back to the caller
}

fn main() {
    let a = String::from("hello");
    let b = a; // move: a can no longer be used
    println!("b = {b}");

    let n = take(b.clone()); // clone: a deep copy, b still valid
    println!("took {n}, b still {b}");

    let c = give_back(b);
    println!("c = {c}");

    let x = 5;
    let y = x; // i32 is Copy: both stay usable
    println!("x={x} y={y}");

    let pair = (1, 2.0); // tuples of Copy types are Copy
    let other = pair;
    println!("{pair:?} {other:?}");
}
