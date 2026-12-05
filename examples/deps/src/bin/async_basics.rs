use std::time::Duration;
use tokio::time::sleep;

async fn fetch(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await; // yields to other tasks while waiting
    format!("{name} done")
}

#[tokio::main]
async fn main() {
    let first = fetch("a", 20).await; // runs and waits, one after another
    println!("{first}");

    let (b, c) = tokio::join!(fetch("b", 30), fetch("c", 10)); // concurrently, wait for both
    println!("{b}, {c}");

    let handle = tokio::spawn(async { fetch("task", 5).await }); // a separate task
    println!("{}", handle.await.unwrap());

    let winner = tokio::select! {
        r = fetch("slow", 200) => r,
        r = fetch("fast", 10) => r, // the first to finish wins, the other is cancelled
    };
    println!("select: {winner}");

    let result = tokio::time::timeout(Duration::from_millis(10), fetch("late", 500)).await;
    println!("timeout: {}", result.is_err());

    let mut set = tokio::task::JoinSet::new();
    for (i, ms) in [30, 10, 20].into_iter().enumerate() {
        set.spawn(async move { (i, fetch("job", ms).await) });
    }
    let mut done = Vec::new();
    while let Some(res) = set.join_next().await {
        done.push(res.unwrap().0);
    }
    done.sort();
    println!("joinset finished jobs {done:?}");
}
