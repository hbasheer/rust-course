use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

async fn echo_server(listener: TcpListener) {
    loop {
        let (socket, _) = listener.accept().await.unwrap();
        tokio::spawn(async move {
            // one task per connection
            let (read, mut write) = socket.into_split();
            let mut lines = BufReader::new(read).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                write.write_all(format!("echo: {line}\n").as_bytes()).await.unwrap();
            }
        });
    }
}

fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    rt.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap(); // port 0: any free port
        let addr = listener.local_addr().unwrap();
        tokio::spawn(echo_server(listener));

        let stream = TcpStream::connect(addr).await.unwrap();
        let (read, mut write) = stream.into_split();
        let mut replies = BufReader::new(read).lines();
        for word in ["hi", "rust"] {
            write.write_all(format!("{word}\n").as_bytes()).await.unwrap();
            println!("{}", replies.next_line().await.unwrap().unwrap());
        }

        let mut ticks = tokio::time::interval(Duration::from_millis(10));
        for n in 1..=3 {
            ticks.tick().await; // the first tick completes immediately
            println!("tick {n}");
        }
    });
}
