# Rust cheat sheets

Short reference pages for the Rust language, its main libraries and frameworks, and how it works underneath. Each page is one topic: the syntax, short examples with their real output, the Ruby or JavaScript equivalent where it helps, the compiler errors you will meet, and a note on what happens under the hood.

The topics follow [roadmap.sh/rust](https://roadmap.sh/rust).

Live site: https://rust-cheatsheets.vercel.app

## Run the site

```sh
npm install
npm run dev      # http://127.0.0.1:5186
npm test
npm run build
```

## Examples

Every example is a real file under `examples/`, listed in `examples/manifest.json`. The pages include them with `{{example <id>}}`, so the code on the page is the code that was checked.

```sh
npm run check:examples                   # build, lint and run every example in Docker
npm run check:examples -- --write-missing  # record the output of examples whose .out file is empty
```

The check runs `cargo clippy -D warnings` and `cargo test`, runs each example and compares its output with `examples/expected/<id>.out`, and confirms that each compiler-error example fails with the error code its page names. Each example carries a badge:

| Badge | Meaning |
|---|---|
| run and checked | compiled, run, output compared |
| compiles | built for its target, not run (WebAssembly, embedded) |
| not checked | needs a window, a GPU or hardware (GUI and game crates) |
| compiler error E0000 | fails to compile with that error, on purpose |

Examples that use only the standard library or crates the Rust Playground ships get a **Run** button that opens them in the Playground. `npm run crates:playground` refreshes that crate list.

## The sandbox

Examples that need a server or a database run in a local Docker sandbox instead:

| Command | What it does |
|---|---|
| `./rsx start` | builds the images the first time and starts `rsx-sandbox` and `rsx-postgres` |
| `./rsx run <name>` | copies `examples/sandbox/<name>` to `/work/<name>` and runs it; arguments after `--` go to the program |
| `./rsx shell` | a bash shell in `/work` |
| `./rsx status` | running, stopped or not created |
| `./rsx stop` | stops the sandbox and keeps its files |
| `./rsx remove` | deletes everything the sandbox created |

The sandbox creates only objects named `rsx-` and labelled `rsx.managed=true`: the images `rsx-rust:1.100.0` (`rust:1.100.0` plus clippy, rustfmt, gdb and the `wasm32-unknown-unknown` and `thumbv7em-none-eabihf` targets) and `rsx-sandbox`, the containers `rsx-sandbox` and `rsx-postgres` (from the public `postgres:17-alpine` image), the network `rsx-net` and the volume `rsx-cargo-cache`. `remove` deletes only those and leaves the public images `rust:1.100.0` and `postgres:17-alpine` in place. Crates whose `Cargo.toml` mentions Postgres get `DATABASE_URL` pointing at `rsx-postgres`. Ports 4650 to 4659 are published on `127.0.0.1` only, so a server in the sandbox opens at `http://127.0.0.1:4650`.

Try it with `./rsx run hello-server`, or `./rsx run axum-app -- --serve` and then `curl 127.0.0.1:4651/todos`. The web framework apps listen on 4651 (axum), 4652 (actix-web) and 4653 (Rocket) with `--serve`.
