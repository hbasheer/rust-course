---
title: Tauri
section: platforms
order: 10
roadmap: [tauri, GUI Development]
summary: Desktop and mobile apps with a web frontend and a Rust backend, using the system webview. Version 2.
---

Tauri builds desktop (Windows, macOS, Linux) and mobile (iOS, Android) apps whose interface is HTML, CSS and JavaScript (any framework) and whose backend is Rust. It uses the operating system's own webview instead of bundling a browser, so apps are small. The frontend calls Rust functions marked `#[tauri::command]`. This page uses Tauri 2.13.

## Cheat sheet

| You want to | Write or run |
|---|---|
| A new app | `npm create tauri-app@latest` (or `cargo create-tauri-app`) |
| Run in development | `npm run tauri dev` (hot reload for the frontend) |
| Build installers | `npm run tauri build` |
| A command | `#[tauri::command] fn greet(name: &str) -> String` |
| Register commands | `.invoke_handler(tauri::generate_handler![greet, save])` |
| Call it from JavaScript | `import { invoke } from "@tauri-apps/api/core"; await invoke("greet", { name: "Ana" })` |
| Async commands | `#[tauri::command] async fn load() -> Result<Data, String>` |
| Shared state | `.manage(MyState(..))`, then `state: State<MyState>` in a command |
| Send events to the frontend | `app.emit("progress", 42)?`, listen with `listen("progress", ..)` |
| Files, dialogs, notifications | plugins: `tauri-plugin-fs`, `-dialog`, `-notification` |
| Permissions | capabilities in `src-tauri/capabilities/*.json` |

## A command with state

Not checked here: Tauri needs a webview and a generated project with `tauri.conf.json`. The code follows the Tauri 2 documentation.

{{example tauri_main}}

## Coming from Ruby or JavaScript

- Tauri is the Electron model with a Rust backend instead of Node.js, and the system webview instead of a bundled Chromium. Commands replace Electron's IPC handlers.
- Your existing web frontend (React, Vue, Svelte, plain HTML) works as is.

## Common errors

**"command greet not found" in the browser console.** The command is not in `generate_handler![]`, or its name differs. JavaScript argument names are camelCase versions of the Rust parameter names.

**"... not allowed. Permissions associated with this command: ..."** Tauri 2 denies plugin APIs by default. Add the permission to a capability file.

**Build fails on Linux with missing `webkit2gtk`.** Install the system packages listed in the Tauri prerequisites.

## Under the hood

`generate_context!` embeds `tauri.conf.json` and the built frontend assets into the binary at compile time. The webview library is `wry`, the window and event loop come from `tao`, and calls between JavaScript and Rust are serialized as JSON through serde.

## Links

- [Tauri 2 guides](https://v2.tauri.app/) and [docs.rs](https://docs.rs/tauri/2.13.0/tauri/)
