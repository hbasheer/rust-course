---
title: actix-web
section: web
order: 30
roadmap: [Actix]
summary: A mature, fast web framework with attribute routes, extractors and a test client. Version 4.21.
---

actix-web is one of the oldest and fastest Rust web frameworks. Handlers are async functions with extractor arguments, much like axum, and routes are usually declared with attributes such as `#[get("/path")]`. It runs on its own runtime built on tokio, with one single-threaded runtime per worker. This page uses actix-web 4.21.0.

## Cheat sheet

| You want to | Write |
|---|---|
| A route | `#[get("/notes/{id}")] async fn show(path: web::Path<usize>) -> impl Responder` |
| Register it | `App::new().service(show)` |
| Without attributes | `.route("/", web::get().to(handler))` |
| Path, query, JSON, form | `web::Path<T>`, `web::Query<T>`, `web::Json<T>`, `web::Form<T>` |
| Shared state | `App::new().app_data(web::Data::new(state))`, then `state: web::Data<AppState>` |
| A response | `HttpResponse::Ok().json(v)`, `HttpResponse::NotFound().body("..")` |
| Group routes | `web::scope("/api").service(..)` |
| Split configuration | `.configure(fn(&mut web::ServiceConfig))` |
| Middleware | `.wrap(middleware::Logger::default())`, `.wrap(middleware::Compress::default())` |
| Run | `HttpServer::new(\|\| App::new()..).bind(("0.0.0.0", 8080))?.run().await` |
| Test | `test::init_service(app).await`, `test::call_service(&app, req).await` |

## A small notes API

`./rsx run actix-app` exercises the routes through actix's test client. `./rsx run actix-app -- --serve` listens on port 4652.

{{example actix_app}}

## actix-web or axum?

Both are fast and production ready. axum is built on tokio, hyper and tower, so it shares middleware with the rest of that ecosystem, and it is what Loco uses. actix-web has its own middleware system and a long track record. For a new service that already uses tokio-based crates such as sqlx and reqwest, axum is the more common choice today.

## Coming from Ruby or JavaScript

- Attribute routes like `#[get("/")]` read like Sinatra's `get "/" do` or decorators in NestJS.
- `HttpServer::new` takes a closure that builds the `App`, because each worker thread builds its own copy. Shared state therefore has to be created outside the closure and cloned in, as `web::Data`.

## Common errors

**State is empty or requests fail with 500 "app data is not configured".** A handler asks for `web::Data<T>` that was never registered with `.app_data(..)`, or the type differs (`Data<Mutex<T>>` versus `Data<T>`).

**A counter or cache that does not add up across requests.** State created inside the `HttpServer::new` closure exists once per worker. Create it outside and pass a clone.

## Under the hood

`HttpServer` starts one worker per CPU core, each running a single-threaded runtime, so handlers do not need to be `Send`. `web::Data<T>` is an `Arc<T>`. Extractors implement `FromRequest`, and `Responder` turns return values into `HttpResponse`.

## Links

- [actix-web documentation](https://actix.rs/docs/) and [docs.rs](https://docs.rs/actix-web/4.21.0/actix_web/)
