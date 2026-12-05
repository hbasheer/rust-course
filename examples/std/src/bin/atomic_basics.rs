use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

static REQUESTS: AtomicUsize = AtomicUsize::new(0); // a global counter without a Mutex

fn main() {
    let handles: Vec<_> = (0..4)
        .map(|_| {
            thread::spawn(|| {
                for _ in 0..1000 {
                    REQUESTS.fetch_add(1, Ordering::Relaxed); // only the count matters
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("requests = {}", REQUESTS.load(Ordering::Relaxed));

    let ready = Arc::new(AtomicBool::new(false));
    let data = Arc::new(AtomicUsize::new(0));
    let producer = {
        let (ready, data) = (Arc::clone(&ready), Arc::clone(&data));
        thread::spawn(move || {
            data.store(42, Ordering::Relaxed);
            ready.store(true, Ordering::Release); // publish: writes above become visible
        })
    };
    while !ready.load(Ordering::Acquire) {
        // pairs with Release: once we see true, we also see 42
        std::hint::spin_loop();
    }
    println!("data = {}", data.load(Ordering::Relaxed));
    producer.join().unwrap();

    let slot = AtomicUsize::new(5);
    let swapped = slot.compare_exchange(5, 10, Ordering::AcqRel, Ordering::Acquire);
    let failed = slot.compare_exchange(5, 99, Ordering::AcqRel, Ordering::Acquire);
    println!("cas ok {swapped:?}, cas failed {failed:?}, now {}", slot.load(Ordering::Relaxed));
}
