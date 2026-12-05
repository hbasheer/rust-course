#[derive(Debug)]
enum Rule {
    Min(&'static str, usize),
    Contains(&'static str, char),
}

macro_rules! rules {
    // a tiny validation language, parsed one rule at a time ("tt munching")
    (@acc [$($out:expr),*]) => { vec![$($out),*] };
    (@acc [$($out:expr),*] $field:ident must be at least $n:literal; $($rest:tt)*) => {
        rules!(@acc [$($out,)* Rule::Min(stringify!($field), $n)] $($rest)*)
    };
    (@acc [$($out:expr),*] $field:ident must contain $c:literal; $($rest:tt)*) => {
        rules!(@acc [$($out,)* Rule::Contains(stringify!($field), $c)] $($rest)*)
    };
    ($($input:tt)*) => { rules!(@acc [] $($input)*) };
}

fn check(rules: &[Rule], name: &str, value: &str) -> Vec<String> {
    rules
        .iter()
        .filter_map(|r| match r {
            Rule::Min(f, n) if *f == name && value.chars().count() < *n => Some(format!("{f} must be at least {n} characters")),
            Rule::Contains(f, c) if *f == name && !value.contains(*c) => Some(format!("{f} must contain '{c}'")),
            _ => None,
        })
        .collect()
}

fn main() {
    let rules = rules! {
        password must be at least 8;
        email must contain '@';
        email must be at least 5;
    };
    println!("{rules:?}");
    println!("{:?}", check(&rules, "password", "hunter2"));
    println!("{:?}", check(&rules, "email", "ana.example.com"));
    println!("{:?}", check(&rules, "email", "ana@example.com"));
}
