fn shorter<'a>(x: &'a str, _y: &'a str) -> &'a str {
    x
}

fn takes_any_slice(words: &[&str]) -> usize {
    words.len()
}

fn main() {
    let forever: &'static str = "static";
    let local = String::from("local");

    // &'static str is accepted where a shorter &'a str is expected:
    // shared references are covariant in their lifetime.
    println!("{}", shorter(forever, &local));

    // Vec<&'static str> works as a slice of shorter-lived &str too.
    let v: Vec<&'static str> = vec!["a", "b"];
    let local_ref: &str = &local;
    let mut mixed: Vec<&str> = v.clone(); // the element lifetime shrinks to fit
    mixed.push(local_ref);
    println!("{} {}", takes_any_slice(&v), takes_any_slice(&mixed));
}
