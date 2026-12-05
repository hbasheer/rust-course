use describe_derive::Describe;

#[derive(Describe)]
#[allow(dead_code)]
struct User {
    id: u64,
    email: String,
    active: bool,
}

fn main() {
    println!("{}", User::describe()); // a function written by the derive macro
}
