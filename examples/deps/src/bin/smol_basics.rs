use std::time::Duration;

fn main() {
    smol::block_on(async {
        let task = smol::spawn(async {
            smol::Timer::after(Duration::from_millis(10)).await;
            "task done"
        });

        let (tx, rx) = smol::channel::bounded(4);
        let producer = smol::spawn(async move {
            for n in 1..=3 {
                tx.send(n * n).await.unwrap();
            }
        });

        let mut squares = Vec::new();
        while let Ok(v) = rx.recv().await {
            squares.push(v);
        }
        producer.await;
        println!("{} {squares:?}", task.await);

        let joined = futures_lite_join(async { 1 }, async { 2 }).await;
        println!("joined {joined:?}");
    });
}

async fn futures_lite_join(a: impl Future<Output = i32>, b: impl Future<Output = i32>) -> (i32, i32) {
    smol::future::zip(a, b).await // smol re-exports futures-lite
}
