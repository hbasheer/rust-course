fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("") // the result borrows from s
}

fn largest(values: &[i32]) -> &i32 {
    let mut best = &values[0];
    for v in values {
        if v > best {
            best = v;
        }
    }
    best
}

fn main() {
    let text = String::from("hello brave world");
    let word = first_word(&text);
    println!("first word: {word}");

    let v = vec![3, 9, 2];
    println!("largest: {}", largest(&v));

    let mut arr = [5, 4, 3, 2, 1];
    let tail = &mut arr[2..];
    tail.sort();
    println!("{arr:?}");

    let (a, b) = arr.split_at_mut(2); // two non-overlapping mutable borrows
    a[0] += b[0];
    println!("{arr:?}");
}
