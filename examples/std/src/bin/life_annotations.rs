fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    // the result lives as long as the shorter of a and b
    if a.len() >= b.len() { a } else { b }
}

struct Excerpt<'a> {
    part: &'a str, // the struct cannot outlive the text it borrows
}

impl<'a> Excerpt<'a> {
    fn first_word(&self) -> &'a str {
        self.part.split(' ').next().unwrap_or("")
    }
}

fn first<'a>(x: &'a str, _y: &str) -> &'a str {
    x // only tied to x, so y may be shorter lived
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago");
    let excerpt = Excerpt { part: novel.split('.').next().unwrap() };
    println!("{} / {}", excerpt.part, excerpt.first_word());

    let a = String::from("long string");
    let result;
    {
        let b = String::from("short");
        result = longest(&a, &b);
        println!("longest inside: {result}");
    }
    let kept = first(&a, "temporary");
    println!("first: {kept}");

    let forever: &'static str = "string literals live for the whole program";
    println!("{forever}");
}
