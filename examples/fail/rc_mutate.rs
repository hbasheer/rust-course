use std::rc::Rc;

fn main() {
    let shared = Rc::new(vec![1, 2]);
    shared.push(3); // error[E0596]: cannot borrow data in an `Rc` as mutable
    println!("{shared:?}");
}
