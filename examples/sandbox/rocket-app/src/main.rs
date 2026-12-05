#[macro_use]
extern crate rocket;

use std::sync::atomic::{AtomicUsize, Ordering};

use rocket::http::{ContentType, Status};
use rocket::local::asynchronous::Client;
use rocket::serde::json::Json;
use rocket::serde::{Deserialize, Serialize};
use rocket::{Build, Rocket, State};

#[derive(Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
struct Greeting {
    name: String,
    visits: usize,
}

struct Counter(AtomicUsize); // managed state

#[get("/")]
fn index() -> &'static str {
    "hello from rocket"
}

#[get("/hello/<name>?<loud>")] // a path segment and an optional query parameter
fn hello(name: &str, loud: Option<bool>, counter: &State<Counter>) -> Json<Greeting> {
    let visits = counter.0.fetch_add(1, Ordering::Relaxed) + 1;
    let name = if loud.unwrap_or(false) { name.to_uppercase() } else { name.to_string() };
    Json(Greeting { name, visits })
}

#[post("/echo", data = "<body>")]
fn echo(body: Json<Greeting>) -> (Status, Json<Greeting>) {
    (Status::Created, body)
}

fn app() -> Rocket<Build> {
    rocket::build().manage(Counter(AtomicUsize::new(0))).mount("/", routes![index, hello, echo])
}

#[rocket::main]
async fn main() -> Result<(), Box<rocket::Error>> { // boxed: rocket::Error is large
    if std::env::args().any(|a| a == "--serve") {
        let figment = rocket::Config::figment().merge(("address", "0.0.0.0")).merge(("port", 4653));
        app().configure(figment).launch().await?;
        return Ok(());
    }
    let quiet = rocket::Config::figment().merge(("log_level", "off")); // keep the output to our own lines
    let client = Client::tracked(app().configure(quiet)).await?; // drives the app in-process, no network
    for uri in ["/", "/hello/ana", "/hello/bo?loud=true", "/nope"] {
        let res = client.get(uri).dispatch().await;
        let status = res.status().code;
        let is_html = res.content_type() == Some(ContentType::HTML);
        let body = res.into_string().await.unwrap_or_default();
        println!("GET {uri} -> {status} {}", if is_html { "(Rocket's default HTML error page)".to_string() } else { body });
    }
    let res = client.post("/echo").header(ContentType::JSON).body(r#"{"name":"cy","visits":0}"#).dispatch().await;
    println!("POST /echo -> {} {}", res.status().code, res.into_string().await.unwrap_or_default());
    Ok(())
}
