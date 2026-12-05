struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        Some(self.n + 1)
    }
}

fn main() {
    let c = Countdown { n: 3 };
    let collected: Vec<u32> = c.collect();
    println!("{collected:?}");

    let doubled: Vec<u32> = Countdown { n: 4 }.map(|x| x * 2).collect();
    println!("{doubled:?}");

    let mut it = Countdown { n: 2 };
    println!("{:?} {:?} {:?}", it.next(), it.next(), it.next());

    let lazy = (1..).map(|x| x * x).filter(|x| x % 3 == 1); // infinite, nothing runs yet
    println!("{:?}", lazy.take(4).collect::<Vec<_>>());
}
