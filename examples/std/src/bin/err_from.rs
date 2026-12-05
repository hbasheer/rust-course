use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    Negative(i64),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::Parse(e) => write!(f, "parse error: {e}"),
            AppError::Negative(n) => write!(f, "{n} is negative"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::Parse(e) // lets ? convert ParseIntError into AppError
    }
}

fn half(s: &str) -> Result<i64, AppError> {
    let n: i64 = s.parse()?; // ParseIntError -> AppError through From
    if n < 0 {
        return Err(AppError::Negative(n));
    }
    Ok(n / 2)
}

fn main() {
    for s in ["10", "x", "-4"] {
        match half(s) {
            Ok(v) => println!("{s} -> {v}"),
            Err(e) => println!("{s} -> {e}"),
        }
    }
}
