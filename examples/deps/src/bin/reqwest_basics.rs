use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::time::Duration;

#[derive(Serialize)]
struct NewUser<'a> {
    name: &'a str,
}

#[derive(Debug, Deserialize)]
struct User {
    id: u32,
    name: String,
}

fn tiny_server() -> String {
    // a minimal local HTTP server so the example needs no internet
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut request_line = String::new();
            reader.read_line(&mut request_line).unwrap();
            let mut length = 0;
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                if header == "\r\n" {
                    break;
                }
                if let Some(v) = header.to_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let text = String::from_utf8(body).unwrap();
            let (status, reply) = match request_line.split_whitespace().nth(1).unwrap() {
                "/users/1" => ("200 OK", r#"{"id":1,"name":"ana"}"#.to_string()),
                "/users" => ("201 Created", format!(r#"{{"id":2,"name":{}}}"#, text[8..].trim_end_matches('}'))),
                _ => ("404 Not Found", r#"{"error":"not found"}"#.to_string()),
            };
            write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len()).unwrap();
        }
    });
    format!("http://{addr}")
}

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let base = tiny_server();
    let client = reqwest::Client::builder().timeout(Duration::from_secs(5)).build()?; // reuse one client

    let user: User = client.get(format!("{base}/users/1")).send().await?.json().await?;
    println!("GET  -> {user:?} (id {}, name {})", user.id, user.name);

    let created = client.post(format!("{base}/users")).json(&NewUser { name: "bo" }).send().await?;
    println!("POST -> {} {:?}", created.status(), created.json::<User>().await?);

    let missing = client.get(format!("{base}/nope")).header("x-request-id", "42").send().await?;
    println!("GET  -> {}", missing.status());
    match missing.error_for_status() {
        Ok(_) => println!("unexpected success"),
        Err(e) => println!("error_for_status: {:?}", e.status()),
    }
    Ok(())
}
