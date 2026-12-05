use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel(); // many producers, one consumer
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            for n in 0..2 {
                tx.send((id, n * id)).unwrap();
            }
        }); // this clone of tx is dropped when the thread ends
    }
    drop(tx); // drop the original so the loop below can finish

    let mut results: Vec<(i32, i32)> = rx.iter().collect(); // ends when every sender is gone
    results.sort(); // arrival order varies between runs
    println!("{results:?}");

    let (tx, rx) = mpsc::sync_channel(1); // bounded: send blocks when full
    let producer = thread::spawn(move || {
        for job in ["parse", "build", "test"] {
            tx.send(job).unwrap();
        }
    });
    for job in rx {
        println!("worker got {job}");
    }
    producer.join().unwrap();

    let (tx, rx) = mpsc::channel::<i32>();
    drop(tx);
    println!("recv after senders gone: {:?}", rx.recv());
    println!("try_recv on empty: {}", mpsc::channel::<i32>().1.try_recv().is_err());
}
