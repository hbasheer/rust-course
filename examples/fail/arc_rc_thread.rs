use std::rc::Rc;
use std::thread;

fn main() {
    let shared = Rc::new(5);
    let handle = thread::spawn(move || { // error[E0277]: `Rc<i32>` cannot be sent between threads safely
        println!("{shared}");
    });
    handle.join().unwrap();
}
