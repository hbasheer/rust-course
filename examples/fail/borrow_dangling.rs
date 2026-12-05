fn make() -> &String { // error[E0106]: missing lifetime specifier
    let s = String::from("temp");
    &s
}

fn main() {
    println!("{}", make());
}
