use std::error::Error;
use std::fs;

fn read_config(path: &str) -> Result<String, Box<dyn Error>> {
    let text = fs::read_to_string(path)?; // io::Error converted into Box<dyn Error>
    let first = text.lines().next().ok_or("empty file")?; // &str converted too
    Ok(first.to_string())
}

fn main() -> Result<(), Box<dyn Error>> {
    match read_config("/definitely/missing.toml") {
        Ok(line) => println!("first line: {line}"),
        Err(e) => println!("could not read config: {e}"),
    }
    let n: i32 = "41".parse()?; // main can use ? when it returns Result
    println!("answer {}", n + 1);
    Ok(())
}
