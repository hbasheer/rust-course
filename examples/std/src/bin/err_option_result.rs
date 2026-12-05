use std::num::ParseIntError;

fn parse_port(s: &str) -> Result<u16, ParseIntError> {
    s.trim().parse::<u16>()
}

fn main() {
    match parse_port("8080") {
        Ok(port) => println!("port {port}"),
        Err(e) => println!("bad port: {e}"),
    }
    match parse_port("http") {
        Ok(port) => println!("port {port}"),
        Err(e) => println!("bad port: {e}"),
    }

    println!("unwrap_or: {}", parse_port("x").unwrap_or(80));
    println!("unwrap_or_else: {}", parse_port("x").unwrap_or_else(|e| if e.to_string().contains("invalid") { 443 } else { 0 }));
    println!("map: {:?}", parse_port("22").map(|p| p + 1));
    println!("is_ok: {} is_err: {}", parse_port("1").is_ok(), parse_port("").is_err());
    println!("ok(): {:?}", parse_port("x").ok()); // Result -> Option

    let maybe: Option<&str> = Some("42");
    println!("ok_or: {:?}", maybe.ok_or("missing")); // Option -> Result
    println!("and_then: {:?}", maybe.and_then(|s| s.parse::<i32>().ok()));
    println!("filter: {:?}", Some(5).filter(|n| n % 2 == 0));
    println!("zip: {:?}", Some(1).zip(Some("a")));
    println!("expect: {}", parse_port("9000").expect("port must be a number"));
}
