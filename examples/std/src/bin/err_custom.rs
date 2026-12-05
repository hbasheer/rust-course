use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Missing(&'static str),
    BadNumber { key: &'static str, source: ParseIntError },
    OutOfRange(u32),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Missing(key) => write!(f, "{key} is missing"),
            ConfigError::BadNumber { key, .. } => write!(f, "{key} is not a number"),
            ConfigError::OutOfRange(n) => write!(f, "{n} is out of range 1..=65535"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::BadNumber { source, .. } => Some(source), // the underlying cause
            _ => None,
        }
    }
}

fn port(raw: Option<&str>) -> Result<u16, ConfigError> {
    let raw = raw.ok_or(ConfigError::Missing("PORT"))?;
    let n: u32 = raw.parse().map_err(|source| ConfigError::BadNumber { key: "PORT", source })?;
    u16::try_from(n).ok().filter(|p| *p > 0).ok_or(ConfigError::OutOfRange(n))
}

fn main() {
    for input in [Some("8080"), None, Some("eighty"), Some("70000")] {
        match port(input) {
            Ok(p) => println!("ok: {p}"),
            Err(e) => {
                let cause = std::error::Error::source(&e).map(|c| c.to_string());
                println!("error: {e} (cause: {cause:?})");
            }
        }
    }
}
