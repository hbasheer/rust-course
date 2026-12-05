use std::collections::HashMap;

type BinOp = Box<dyn Fn(f64, f64) -> f64>; // a type alias keeps signatures short

fn main() {
    let mut ops: HashMap<&str, BinOp> = HashMap::new();
    ops.insert("add", Box::new(|a, b| a + b));
    ops.insert("mul", Box::new(|a, b| a * b));
    let factor = 10.0;
    ops.insert("scaled", Box::new(move |a, b| (a + b) * factor));

    let mut names: Vec<_> = ops.keys().copied().collect();
    names.sort();
    for name in names {
        println!("{name}: {}", ops[name](2.0, 3.0));
    }

    let mut log: Vec<String> = Vec::new();
    let mut push = |msg: &str| log.push(msg.to_uppercase());
    push("start");
    push("stop");
    println!("{log:?}");
}
