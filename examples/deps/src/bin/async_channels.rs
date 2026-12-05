use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<u32>(8); // bounded async channel
    for id in 0..3 {
        let tx = tx.clone();
        tokio::spawn(async move {
            tx.send(id * 10).await.unwrap(); // waits if the channel is full
        });
    }
    drop(tx);
    let mut got = Vec::new();
    while let Some(v) = rx.recv().await {
        got.push(v);
    }
    got.sort();
    println!("received {got:?}");

    let total = Arc::new(Mutex::new(0)); // tokio's Mutex can be held across .await
    let mut handles = Vec::new();
    for n in 1..=4 {
        let total = Arc::clone(&total);
        handles.push(tokio::spawn(async move {
            let mut guard = total.lock().await;
            tokio::task::yield_now().await; // still holding the lock: fine with tokio's Mutex
            *guard += n;
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
    println!("total {}", *total.lock().await);

    let heavy = tokio::task::spawn_blocking(|| (1..=20u64).product::<u64>()).await.unwrap();
    println!("blocking work on its own thread: {heavy}");
}
