use std::cmp::Ordering;
use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Version {
    major: u32,
    minor: u32,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "v{}.{}", self.major, self.minor)
    }
}

impl FromStr for Version {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (a, b) = s.trim_start_matches('v').split_once('.').ok_or("expected major.minor")?;
        Ok(Version {
            major: a.parse().map_err(|_| "bad major")?,
            minor: b.parse().map_err(|_| "bad minor")?,
        })
    }
}

impl From<(u32, u32)> for Version {
    fn from((major, minor): (u32, u32)) -> Self {
        Version { major, minor }
    }
}

fn main() {
    let a: Version = "v1.4".parse().unwrap(); // FromStr
    let b = Version::from((1, 10)); // From
    let c: Version = (0, 9).into(); // Into comes free with From

    println!("Display {a}, Debug {a:?}, Default {}", Version::default());
    println!("Ord: {:?}, max {}", a.cmp(&b), a.max(b)); // derived Ord compares major, then minor
    println!("PartialEq: {}", a == Version { major: 1, minor: 4 });

    let mut all = [b, a, c];
    all.sort();
    println!("sorted: {}", all.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" < "));

    let unique: HashSet<Version> = [a, a, b].into_iter().collect(); // Hash + Eq
    println!("unique {}", unique.len());
    println!("parse error: {:?}", "1".parse::<Version>());
    println!("{:?}", 3.cmp(&5) == Ordering::Less);
}
