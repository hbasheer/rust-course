use std::cell::Cell;
use std::sync::Arc;
use std::thread;

fn main() {
    let hits = Arc::new(Cell::new(0));
    let h = Arc::clone(&hits);
    thread::spawn(move || h.set(h.get() + 1)); // error[E0277]: `Cell<i32>` cannot be shared between threads safely
    println!("{}", hits.get());
}
