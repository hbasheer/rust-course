// src-tauri/src/main.rs in a project made with `npm create tauri-app@latest`
use std::sync::Mutex;
use tauri::State;

struct Visits(Mutex<u32>); // app state shared with every command

#[tauri::command]
fn greet(name: &str, visits: State<Visits>) -> String {
    let mut n = visits.0.lock().unwrap();
    *n += 1;
    format!("Hello, {name}! Visit number {n}.")
}

fn main() {
    tauri::Builder::default()
        .manage(Visits(Mutex::new(0)))
        .invoke_handler(tauri::generate_handler![greet]) // callable from JavaScript: invoke("greet", { name })
        .run(tauri::generate_context!()) // reads tauri.conf.json at compile time
        .expect("error while running tauri application");
}
