// No annotations needed: the elision rules fill them in.

fn trim_prefix(s: &str) -> &str {
    // one input reference: the output borrows from it
    s.trim_start_matches('#')
}

struct Config {
    name: String,
}

impl Config {
    fn name(&self) -> &str {
        // &self method: the output borrows from self
        &self.name
    }
}

fn pick(a: &str, b: &str) -> String {
    // two inputs and an owned output: nothing to elide
    format!("{a}{b}")
}

fn main() {
    println!("{}", trim_prefix("##title"));
    let c = Config { name: "prod".into() };
    println!("{}", c.name());
    println!("{}", pick("a", "b"));
}
