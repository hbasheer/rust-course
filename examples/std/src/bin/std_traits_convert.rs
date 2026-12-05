struct Email(String);

impl AsRef<str> for Email {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

fn domain(addr: impl AsRef<str>) -> String {
    // accepts &str, String, Email...
    addr.as_ref().split('@').nth(1).unwrap_or("").to_string()
}

fn greet(name: impl Into<String>) -> String {
    let owned: String = name.into(); // &str or String
    format!("hello {owned}")
}

#[derive(Debug)]
struct Celsius(f64);

impl TryFrom<f64> for Celsius {
    type Error = String;
    fn try_from(v: f64) -> Result<Self, Self::Error> {
        if v < -273.15 { Err(format!("{v} is below absolute zero")) } else { Ok(Celsius(v)) }
    }
}

fn main() {
    println!("{} {} {}", domain("a@x.io"), domain(String::from("b@y.dev")), domain(Email("c@z.org".into())));
    println!("{} / {}", greet("ana"), greet(String::from("bo")));
    println!("{:?}", Celsius::try_from(21.5));
    println!("{:?}", Celsius::try_from(-300.0));
    let t: Result<Celsius, _> = 5.0.try_into();
    println!("{:?}", t.map(|c| c.0)); // read the inner value
}
