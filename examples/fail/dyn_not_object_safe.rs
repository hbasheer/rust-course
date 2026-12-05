trait Cloner {
    fn duplicate(&self) -> Self;
}

struct A;
impl Cloner for A {
    fn duplicate(&self) -> Self {
        A
    }
}

fn main() {
    let items: Vec<Box<dyn Cloner>> = vec![Box::new(A)]; // error[E0038]: the trait `Cloner` is not dyn compatible
    println!("{}", items.len());
}
