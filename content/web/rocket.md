---
title: Rocket
section: web
order: 40
roadmap: [Rocket]
summary: A framework built around attribute macros, typed routes, request guards and fairings. Version 0.5.
---

Rocket puts the route, its parameters and its body format into one attribute, and checks at compile time that the function signature matches. Managed state, request guards (types that validate a request before the handler runs) and fairings (middleware) are its core ideas. This page uses Rocket 0.5.4.

## Cheat sheet

| You want to | Write |
|---|---|
| A route | `#[get("/hello/<name>")] fn hello(name: &str) -> String` |
| Query parameters | `#[get("/search?<q>&<page>")] fn search(q: &str, page: Option<u32>)` |
| A JSON body | `#[post("/notes", data = "<note>")] fn create(note: Json<Note>)` (feature `json`) |
| Return JSON | `Json(value)`; status and body: `(Status::Created, Json(v))` |
| Mount routes | `rocket::build().mount("/", routes![hello, create])` |
| Managed state | `.manage(Counter(..))`, then `counter: &State<Counter>` |
| A request guard | implement `FromRequest` for a type, such as `User` from a session cookie |
| Error pages | `#[catch(404)] fn not_found() -> ..` and `.register("/", catchers![not_found])` |
| Middleware | a type implementing `Fairing`, attached with `.attach(..)` |
| Config | `Rocket.toml`, `ROCKET_PORT=8080` env vars, or `Config::figment().merge(..)` |
| Test | `rocket::local::asynchronous::Client::tracked(app).await?` (or `blocking::Client`) |

## A small API

Logging is switched off in the example so only its own lines are printed. `./rsx run rocket-app -- --serve` listens on port 4653.

{{example rocket_app}}

## Coming from Ruby or JavaScript

- Rocket feels closest to Sinatra or Flask: routes are declared where the function is, and parameters arrive typed.
- Request guards replace `before_action` filters: a handler that takes a `User` argument only runs when a `User` can be extracted from the request.

## Common errors

**"route URI contains a parameter that is not a function argument", or the reverse.** The `<name>` placeholders in the attribute must match the function parameters by name.

**"Rocket failed to launch due to a configuration error".** Usually a port in use or a bad `Rocket.toml`; the log above the error names the key.

**A JSON route returns 422.** The body did not match the target type. With `Json<T>` Rocket checks the content type and the shape.

## Under the hood

The route attributes generate a handler type for each function plus code that parses and validates each parameter, which is how mismatches become compile errors. Rocket 0.5 runs on tokio and hyper. `routes![]` collects the generated route descriptors into a `Vec<Route>`.

## Links

- [Rocket guide](https://rocket.rs/guide/v0.5/) and [docs.rs](https://docs.rs/rocket/0.5.4/rocket/)
