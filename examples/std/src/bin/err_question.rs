use std::collections::HashMap;
use std::num::ParseIntError;

fn sum_pair(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?; // on Err, return it right away
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn first_char_upper(s: &str) -> Option<char> {
    let c = s.chars().next()?; // works with Option too
    c.to_uppercase().next()
}

fn lookup(env: &HashMap<&str, &str>) -> Result<u16, String> {
    let raw = env.get("PORT").ok_or("PORT is not set")?; // Option -> Result, then ?
    raw.parse::<u16>().map_err(|e| format!("PORT is not a number: {e}"))
}

fn main() {
    println!("{:?}", sum_pair("2", "3"));
    println!("{:?}", sum_pair("2", "x"));
    println!("{:?} {:?}", first_char_upper("rust"), first_char_upper(""));

    let mut env = HashMap::new();
    println!("{:?}", lookup(&env));
    env.insert("PORT", "eighty");
    println!("{:?}", lookup(&env));
    env.insert("PORT", "8080");
    println!("{:?}", lookup(&env));
}
