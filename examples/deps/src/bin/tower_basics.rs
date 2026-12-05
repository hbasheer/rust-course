use std::time::Duration;
use tower::{BoxError, Service, ServiceBuilder, ServiceExt, service_fn};

async fn greet(name: String) -> Result<String, BoxError> {
    if name == "slow" {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    Ok(format!("hello {name}"))
}

#[tokio::main]
async fn main() {
    let svc = ServiceBuilder::new()
        .map_request(|name: String| name.trim().to_lowercase()) // runs first, on the way in
        .timeout(Duration::from_millis(50)) // fails requests that take too long
        .concurrency_limit(2) // at most 2 requests in flight
        .map_response(|reply: String| reply.to_uppercase()) // runs last, on the way out
        .service(service_fn(greet));

    println!("{:?}", svc.clone().oneshot("  Ana ".to_string()).await); // oneshot: wait until ready, then call
    match svc.clone().oneshot("slow".to_string()).await {
        Ok(reply) => println!("{reply}"),
        Err(e) => println!("error: {e}"),
    }

    let mut manual = service_fn(greet);
    let ready = manual.ready().await.unwrap(); // poll_ready, then call
    println!("{:?}", ready.call("bo".to_string()).await);
}
