use std::sync::Arc;
use tokio::sync::{Semaphore, broadcast, oneshot, watch};

#[tokio::main]
async fn main() {
    let (tx, rx) = oneshot::channel(); // one value, one time
    tokio::spawn(async move { tx.send("computed").unwrap() });
    println!("oneshot: {}", rx.await.unwrap());

    let (tx, mut a) = broadcast::channel(16); // every receiver gets every message
    let mut b = tx.subscribe();
    tx.send("deploy started").unwrap();
    println!("broadcast: {} / {}", a.recv().await.unwrap(), b.recv().await.unwrap());

    let (tx, mut rx) = watch::channel("v1"); // receivers see only the latest value
    tx.send("v2").unwrap();
    tx.send("v3").unwrap();
    rx.changed().await.unwrap();
    println!("watch: {}", *rx.borrow());

    let permits = Arc::new(Semaphore::new(2)); // limit concurrency to 2
    let mut handles = Vec::new();
    for job in 0..4 {
        let permits = Arc::clone(&permits);
        handles.push(tokio::spawn(async move {
            let _permit = permits.acquire().await.unwrap(); // released when dropped
            job * 10
        }));
    }
    let mut results = Vec::new();
    for h in handles {
        results.push(h.await.unwrap());
    }
    println!("semaphore results: {results:?}, permits free: {}", permits.available_permits());
}
