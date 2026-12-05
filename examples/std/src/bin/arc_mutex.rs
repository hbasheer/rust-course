use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0)); // shared across threads, one writer at a time
    let mut handles = vec![];
    for _ in 0..8 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *counter.lock().unwrap() += 1; // the lock is released at the end of the statement
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {}", *counter.lock().unwrap());

    let config = Arc::new(RwLock::new(String::from("v1"))); // many readers or one writer
    let readers: Vec<_> = (0..3)
        .map(|i| {
            let config = Arc::clone(&config);
            thread::spawn(move || format!("reader {i} sees {}", config.read().unwrap()))
        })
        .collect();
    for r in readers {
        println!("{}", r.join().unwrap());
    }
    config.write().unwrap().push_str("-updated");
    println!("now {}", config.read().unwrap());

    let data = Mutex::new(vec![1, 2]);
    {
        let mut guard = data.lock().unwrap(); // guard derefs to the data
        guard.push(3);
    } // guard dropped: unlocked
    println!("{:?}, strong count of counter {}", data.lock().unwrap(), Arc::strong_count(&counter));
}
