use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn answer(mut stream: TcpStream) -> std::io::Result<()> {
    let mut request_line = String::new();
    BufReader::new(&stream).read_line(&mut request_line)?;
    let body = format!("hello from the sandbox, you asked for {}\n", request_line.trim());
    write!(stream, "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:4650")?;
    let serve = std::env::args().any(|a| a == "--serve");

    if serve {
        println!("listening on http://127.0.0.1:4650 (Ctrl+C to stop)");
        for stream in listener.incoming() {
            answer(stream?)?;
        }
        return Ok(());
    }

    // Without --serve: answer one request from our own client, then exit.
    let server = thread::spawn(move || listener.accept().and_then(|(s, _)| answer(s)));
    let mut client = TcpStream::connect("127.0.0.1:4650")?;
    client.write_all(b"GET /ping HTTP/1.1\r\nhost: localhost\r\n\r\n")?;
    let mut response = String::new();
    client.read_to_string(&mut response)?;
    server.join().expect("server thread panicked")?;
    print!("{}", response.split("\r\n\r\n").nth(1).unwrap_or_default());
    Ok(())
}
