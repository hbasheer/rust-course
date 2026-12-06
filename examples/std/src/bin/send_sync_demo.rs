use std::cell::Cell;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

fn assert_send<T: Send>() {} // compiles only if T is Send
fn assert_sync<T: Sync>() {} // compiles only if T is Sync

#[allow(dead_code)]
struct NotSend {
    _marker: PhantomData<*const ()>, // raw pointers are neither Send nor Sync, so this type is not either
}

fn main() {
    assert_send::<String>();
    assert_sync::<String>();
    assert_send::<Arc<Mutex<i32>>>();
    assert_sync::<Arc<Mutex<i32>>>();
    assert_send::<Cell<i32>>(); // Cell can move to another thread, but not be shared: no assert_sync
    assert_send::<&i32>(); // &T is Send because T is Sync
    println!("String, Arc<Mutex<i32>>: Send and Sync; Cell<i32>: Send only; &i32: Send");

    let shared = Arc::new(Mutex::new(vec![1, 2]));
    let handle = {
        let shared = Arc::clone(&shared);
        thread::spawn(move || shared.lock().unwrap().push(3)) // compiles: Arc<Mutex<_>> is Send
    };
    handle.join().unwrap();
    println!("{:?}", shared.lock().unwrap());

    let local = Rc::new(5); // fine on one thread
    println!("Rc on one thread: {}", local);
}
