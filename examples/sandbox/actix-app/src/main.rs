use std::sync::Mutex;

use actix_web::{App, HttpResponse, HttpServer, Responder, get, post, test, web};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
struct Note {
    id: usize,
    text: String,
}

#[derive(Deserialize)]
struct NewNote {
    text: String,
}

struct AppState {
    notes: Mutex<Vec<Note>>, // web::Data wraps this in an Arc
}

#[get("/notes/{id}")]
async fn show(state: web::Data<AppState>, path: web::Path<usize>) -> impl Responder {
    let id = path.into_inner();
    match state.notes.lock().unwrap().iter().find(|n| n.id == id) {
        Some(note) => HttpResponse::Ok().json(note),
        None => HttpResponse::NotFound().body(format!("note {id} not found")),
    }
}

#[post("/notes")]
async fn create(state: web::Data<AppState>, input: web::Json<NewNote>) -> impl Responder {
    let mut notes = state.notes.lock().unwrap();
    let note = Note { id: notes.len() + 1, text: input.into_inner().text };
    notes.push(note.clone());
    HttpResponse::Created().json(note)
}

fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(show).service(create).route("/", web::get().to(|| async { "notes api" }));
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let state = web::Data::new(AppState { notes: Mutex::new(Vec::new()) });

    if std::env::args().any(|a| a == "--serve") {
        println!("listening on http://127.0.0.1:4652");
        return HttpServer::new(move || App::new().app_data(state.clone()).configure(configure)).bind(("0.0.0.0", 4652))?.run().await;
    }

    let app = test::init_service(App::new().app_data(state.clone()).configure(configure)).await; // no network needed
    let requests = [
        test::TestRequest::get().uri("/").to_request(),
        test::TestRequest::post().uri("/notes").set_json(serde_json_like("buy tea")).to_request(),
        test::TestRequest::get().uri("/notes/1").to_request(),
        test::TestRequest::get().uri("/notes/7").to_request(),
    ];
    for req in requests {
        let line = format!("{} {}", req.method(), req.path());
        let res = test::call_service(&app, req).await;
        let status = res.status();
        let body = test::read_body(res).await;
        println!("{line} -> {} {}", status.as_u16(), String::from_utf8_lossy(&body));
    }
    Ok(())
}

fn serde_json_like(text: &str) -> NewNoteBody {
    NewNoteBody { text: text.to_string() }
}

#[derive(Serialize)]
struct NewNoteBody {
    text: String,
}
