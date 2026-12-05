use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        thread::sleep(Duration::from_millis(10));
        21 * 2 // the thread's return value
    });
    println!("joined: {}", handle.join().unwrap()); // wait for it and take the value

    let words = vec!["alpha", "beta", "gamma"];
    let handles: Vec<_> = words
        .into_iter()
        .map(|w| thread::spawn(move || w.len())) // move: each thread owns its word
        .collect();
    let lengths: Vec<usize> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("lengths {lengths:?}");

    let mut data = vec![1, 2, 3, 4, 5, 6];
    thread::scope(|s| {
        // scoped threads may borrow local data, because they end before the scope does
        let (left, right) = data.split_at_mut(3);
        s.spawn(move || left.iter_mut().for_each(|x| *x *= 10));
        s.spawn(move || right.iter_mut().for_each(|x| *x += 1));
    });
    println!("after scope {data:?}");

    let worker = thread::Builder::new().name("worker-1".into()).spawn(|| thread::current().name().map(str::to_owned)).unwrap();
    println!("named: {:?}", worker.join().unwrap());
    println!("cores available: {}", thread::available_parallelism().map(|n| n.get() > 0).unwrap_or(false));
}
