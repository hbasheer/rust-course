fn longest(a: &str, b: &str) -> &str { // error[E0106]: missing lifetime specifier
    if a.len() > b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("ab", "c"));
}
