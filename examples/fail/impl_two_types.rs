fn pick(flag: bool) -> impl std::fmt::Display {
    if flag {
        1
    } else {
        "one" // error[E0308]: `if` and `else` have incompatible types
    }
}

fn main() {
    println!("{}", pick(true));
}
