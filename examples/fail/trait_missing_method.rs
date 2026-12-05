trait Speak {
    fn speak(&self) -> String;
}

struct Cat;

impl Speak for Cat {} // error[E0046]: not all trait items implemented, missing: `speak`

fn main() {
    println!("{}", Cat.speak());
}
