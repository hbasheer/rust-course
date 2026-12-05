mod error;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::body::{Body, to_bytes};
use axum::extract::{Path, Query, State};
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use error::AppError;
use serde::{Deserialize, Serialize};
use tower::ServiceExt;
use tower_http::cors::CorsLayer;

#[derive(Clone, Serialize)]
struct Todo {
    id: u64,
    title: String,
    done: bool,
}

#[derive(Deserialize)]
struct NewTodo {
    title: String,
}

#[derive(Deserialize)]
struct Filter {
    done: Option<bool>,
}

#[derive(Clone, Default)]
struct AppState {
    todos: Arc<Mutex<BTreeMap<u64, Todo>>>, // shared by every request
}

async fn list(State(state): State<AppState>, Query(filter): Query<Filter>) -> Json<Vec<Todo>> {
    let todos = state.todos.lock().unwrap();
    Json(todos.values().filter(|t| filter.done.is_none_or(|d| t.done == d)).cloned().collect())
}

async fn create(State(state): State<AppState>, Json(input): Json<NewTodo>) -> Result<(StatusCode, Json<Todo>), AppError> {
    if input.title.trim().is_empty() {
        return Err(AppError::Invalid("title must not be empty"));
    }
    let mut todos = state.todos.lock().unwrap();
    let id = todos.len() as u64 + 1;
    let todo = Todo { id, title: input.title, done: false };
    todos.insert(id, todo.clone());
    Ok((StatusCode::CREATED, Json(todo)))
}

async fn show(State(state): State<AppState>, Path(id): Path<u64>) -> Result<Json<Todo>, AppError> {
    state.todos.lock().unwrap().get(&id).cloned().map(Json).ok_or(AppError::NotFound(id))
}

fn app() -> Router {
    Router::new()
        .route("/", get(|| async { "todo api" }))
        .route("/todos", get(list).post(create))
        .route("/todos/{id}", get(show)) // {id} is a path parameter
        .layer(CorsLayer::permissive()) // tower middleware works on any router
        .with_state(AppState::default())
}

async fn call(app: &Router, method: &str, uri: &str, body: &str) -> String {
    let request = Request::builder().method(method).uri(uri).header("content-type", "application/json").body(Body::from(body.to_owned())).unwrap();
    let response = app.clone().oneshot(request).await.unwrap(); // call the router without a network
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    format!("{method} {uri} -> {} {}", status.as_u16(), String::from_utf8_lossy(&bytes))
}

#[tokio::main]
async fn main() {
    let app = app();
    if std::env::args().any(|a| a == "--serve") {
        let listener = tokio::net::TcpListener::bind("0.0.0.0:4651").await.unwrap();
        println!("listening on http://127.0.0.1:4651");
        axum::serve(listener, app).await.unwrap();
        return;
    }
    for (method, uri, body) in [
        ("GET", "/", ""),
        ("POST", "/todos", r#"{"title":"write docs"}"#),
        ("POST", "/todos", r#"{"title":"  "}"#),
        ("GET", "/todos/1", ""),
        ("GET", "/todos/9", ""),
        ("GET", "/todos?done=false", ""),
    ] {
        println!("{}", call(&app, method, uri, body).await);
    }
}
