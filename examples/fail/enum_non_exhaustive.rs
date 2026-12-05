enum Light {
    Red,
    Yellow,
    Green,
}

fn action(l: Light) -> &'static str {
    match l { // error[E0004]: non-exhaustive patterns: `Light::Green` not covered
        Light::Red => "stop",
        Light::Yellow => "slow",
    }
}

fn main() {
    println!("{}", action(Light::Red));
}
