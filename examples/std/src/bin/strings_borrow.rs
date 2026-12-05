fn shout(text: &str) -> String {
    text.to_uppercase()
}

fn main() {
    let owned = String::from("owned string");
    let literal = "string literal";

    println!("{}", shout(&owned)); // &String coerces to &str
    println!("{}", shout(literal));
    println!("{}", shout(&owned[0..5])); // a slice of the String

    let back: String = literal.to_string(); // &str -> String (allocates)
    let view: &str = owned.as_str(); // String -> &str (free)
    println!("{back} / {view}");
}
