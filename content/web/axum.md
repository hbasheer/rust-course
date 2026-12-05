---
title: axum
section: web
order: 10
roadmap: [Axum, Web Development]
summary: Routers, handlers, extractors, shared state, errors and middleware. Version 0.8.
---

axum is a web framework from the tokio team. A handler is a plain `async fn` whose arguments are extractors (path, query, JSON body, state) and whose return value implements `IntoResponse`. Routing is a `Router`, and middleware comes from tower, so any tower layer works. This page uses axum 0.8.9.

## Cheat sheet

| You want to | Write |
|---|---|
| A router | `Router::new().route("/todos", get(list).post(create))` |
| A path parameter | `.route("/todos/{id}", get(show))`, then `Path(id): Path<u64>` |
| Several path parameters | `"/users/{uid}/posts/{pid}"`, `Path((uid, pid)): Path<(u64, u64)>` |
| Query string | `Query(f): Query<Filter>` with `#[derive(Deserialize)] struct Filter` |
| JSON body | `Json(input): Json<NewTodo>` (must be the last argument) |
| Headers | `headers: HeaderMap`, or `TypedHeader` from `axum-extra` |
| Shared state | `.with_state(state)`, then `State(s): State<AppState>`; state must be `Clone` |
| Return JSON | `Json(value)` |
| Status and body | `(StatusCode::CREATED, Json(todo))` |
| Errors | return `Result<T, AppError>` with `impl IntoResponse for AppError` |
| Nest routers | `Router::new().nest("/api", api_router)` |
| Static files | `tower_http::services::ServeDir` |
| Middleware | `.layer(CorsLayer::permissive())`, `.layer(TraceLayer::new_for_http())` |
| Your own middleware | `axum::middleware::from_fn(my_fn)` |
| Run it | `axum::serve(TcpListener::bind(addr).await?, app).await?` |
| Test without a network | `app.oneshot(request).await` with `tower::ServiceExt` |

## A small JSON API

`./rsx run axum-app` calls each route in-process and prints the replies. `./rsx run axum-app -- --serve` listens on port 4651, so `curl 127.0.0.1:4651/todos` works from your machine.

{{example axum_app}}

## Errors as responses

Implementing `IntoResponse` for your error type lets handlers use `?` and still send a proper status code and JSON body.

{{example axum_error}}

## Coming from Ruby or JavaScript

- A `Router` with handlers is close to Express or Sinatra routes. Extractors replace reading `req.params`, `req.query` and `req.body`: you declare what you need in the signature and axum parses and validates it, returning 400 or 422 when it does not fit.
- Shared state (a database pool, config) goes in `with_state`, the role of Rails' app-wide objects or Express's `app.locals`.
- Middleware is tower layers rather than `app.use`.

## Common compiler errors

**"the trait `Handler<_, _>` is not implemented for fn item".** The most common axum error. Usually one argument is not an extractor, the body extractor (`Json`, `String`, `Form`) is not last, the return type does not implement `IntoResponse`, or the future is not `Send` because a `MutexGuard` or `Rc` is held across an `.await`. Adding `#[axum::debug_handler]` above the handler gives a precise message.

**Path syntax from axum 0.7.** `"/:id"` and `"/*rest"` became `"/{id}"` and `"/{*rest}"` in 0.8; the old form panics at startup.

**E0277, `State` type mismatch.** The router's `with_state` type and the handler's `State<T>` must match. Use `FromRef` to extract part of the state.

## Under the hood

A `Router` is a tower `Service<Request>`. Each handler is converted into a service by the `Handler` trait, which is implemented for async functions of up to 16 extractor arguments; that macro-generated trait is why errors mention `Handler<_, _>`. `axum::serve` runs a hyper server on tokio. Extractors implement `FromRequestParts` (headers, path, state) or `FromRequest` (consumes the body, so only one and only last).

## Links

- [axum on docs.rs](https://docs.rs/axum/0.8.9/axum/) and [examples in the axum repo](https://github.com/tokio-rs/axum/tree/main/examples)
- [tower-http middleware](https://docs.rs/tower-http)
