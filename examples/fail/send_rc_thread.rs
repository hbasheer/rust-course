use std::rc::Rc;
use std::thread;

fn main() {
    let counter = Rc::new(0);
    thread::spawn(move || println!("{counter}")); // error[E0277]: `Rc<i32>` cannot be sent between threads safely
}
