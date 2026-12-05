---
title: WebAssembly
section: platforms
order: 60
roadmap: [WebAssembly (WASM), wasm-bindgen, wasm-pack, wasmer]
summary: Rust in the browser with wasm-bindgen and wasm-pack, and running WebAssembly modules from Rust with wasmer.
---

Rust compiles to WebAssembly in two directions. **wasm-bindgen** generates the glue between Rust and JavaScript so a Rust library can be called from a web page (and call browser APIs back), and **wasm-pack** builds and packages it as an npm module. **wasmer** goes the other way: it runs WebAssembly modules inside a Rust program, for plugins or sandboxed code.

## Cheat sheet

| You want to | Write or run |
|---|---|
| Add the target | `rustup target add wasm32-unknown-unknown` |
| A library for the browser | `crate-type = ["cdylib", "rlib"]` and `wasm-bindgen` |
| Export a function | `#[wasm_bindgen] pub fn greet(name: &str) -> String` |
| Export a class | `#[wasm_bindgen] pub struct Counter`, with `#[wasm_bindgen(constructor)]` |
| Call JavaScript | `#[wasm_bindgen] extern "C" { fn alert(s: &str); }` |
| Browser APIs | `web-sys` (DOM, fetch, canvas) and `js-sys` (JavaScript built-ins) |
| Build a package | `cargo install wasm-pack`, then `wasm-pack build --target web` |
| Use it from JavaScript | `import init, { greet } from "./pkg/wasm_demo.js"; await init(); greet("Ana");` |
| Async in the browser | `wasm-bindgen-futures` |
| Run a module from Rust | `wasmer`: `Module::new(&store, bytes)?`, `Instance::new(..)?`, `exports.get_function(..)` |
| Server-side WASI programs | `cargo build --target wasm32-wasip2`, run with wasmtime or wasmer |

## A library for the browser

Compiled for `wasm32-unknown-unknown` by the checker. `wasm-pack build` turns it into a `.wasm` file plus JavaScript bindings.

{{example wasm_bindgen_lib}}

## Running WebAssembly from Rust with wasmer

{{example wasmer_run}}

## Coming from Ruby or JavaScript

- From JavaScript, a wasm-pack package is just an npm module with async initialization. Good uses are CPU-heavy work (image processing, parsing, crypto) next to normal JavaScript.
- wasmer and wasmtime let a Rust (or Ruby, through bindings) program run untrusted plugins safely, each in its own sandbox with only the imports you give it.

## Common errors

**"the trait `IntoWasmAbi` is not implemented".** Only some types cross the boundary directly: numbers, `String` and `&str`, `Vec<u8>`, `JsValue`, and types marked `#[wasm_bindgen]`. Serialize other data with `serde-wasm-bindgen`.

**A `getrandom` or `std::time` error when building for the browser.** Some crates need a feature to work on `wasm32-unknown-unknown`, for example `getrandom` with its `wasm_js` backend.

**wasmer: "Error while importing ...".** The module expects imports (functions, memory) that were not provided in `imports! { .. }`.

## Under the hood

WebAssembly is a stack-based bytecode with linear memory. wasm-bindgen copies strings and byte arrays into that memory and generates JavaScript wrappers that convert values on each call. wasmer compiles modules to native code (here with its default Cranelift backend) and runs them with their memory isolated from the host.

## Links

- [Rust and WebAssembly book](https://rustwasm.github.io/docs/book/), [wasm-bindgen guide](https://rustwasm.github.io/docs/wasm-bindgen/), [wasmer on docs.rs](https://docs.rs/wasmer/7.6.0/wasmer/)
