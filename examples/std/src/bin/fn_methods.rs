#[derive(Debug)]
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Self {
        // associated function (no self): called as Counter::new()
        Counter { count: 0 }
    }

    fn get(&self) -> u32 {
        // &self: read only
        self.count
    }

    fn bump(&mut self) {
        // &mut self: may change the value
        self.count += 1;
    }

    fn finish(self) -> String {
        // self: takes ownership, the counter is gone after this
        format!("final count {}", self.count)
    }
}

fn main() {
    let mut c = Counter::new();
    c.bump();
    c.bump();
    println!("{} {:?}", c.get(), c);
    println!("{}", c.finish());
}
