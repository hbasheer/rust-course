struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("inner scope ends");
    } // b dropped here
    let c = Noisy("c");
    drop(c); // drop early, by moving it into drop()
    let _d = Noisy("d");
    println!("main ends");
} // d then a: dropped in reverse order of creation
