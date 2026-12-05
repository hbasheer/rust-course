struct User {
    name: String,
}

fn main() {
    let user = User { name: "ferris" }; // error[E0308]: expected `String`, found `&str`
    println!("{}", user.name);
}
