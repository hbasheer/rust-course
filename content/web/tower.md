---
title: tower and tower-http
section: web
order: 20
roadmap: [Web Development]
summary: The Service trait, layers, ServiceBuilder and the HTTP middleware that axum uses. tower 0.5, tower-http 0.7.
---

tower defines one trait, `Service`: something that takes a request and returns a future of a response. Middleware is a `Layer` that wraps one service in another. axum, hyper, tonic and reqwest-middleware all speak tower, so timeouts, rate limits, retries, CORS, compression and tracing are written once and reused everywhere. `tower-http` adds HTTP-specific layers.

## Cheat sheet

| You want to | Write |
|---|---|
| A service from a function | `tower::service_fn(\|req\| async move { Ok::<_, BoxError>(..) })` |
| Stack layers | `ServiceBuilder::new().timeout(d).concurrency_limit(n).service(svc)` |
| Call once | `svc.oneshot(req).await` (`ServiceExt`) |
| Call repeatedly | `svc.ready().await?.call(req).await` |
| Change requests or responses | `.map_request(f)`, `.map_response(f)`, `.map_err(f)` |
| Rate limit | `.rate_limit(100, Duration::from_secs(1))` |
| In axum | `Router::layer(layer)`, or `ServiceBuilder` passed to `.layer(..)` |
| CORS | `tower_http::cors::CorsLayer::permissive()` or a configured `CorsLayer::new()` |
| Request logging | `tower_http::trace::TraceLayer::new_for_http()` (with `tracing`) |
| Compression | `tower_http::compression::CompressionLayer::new()` |
| Static files | `tower_http::services::ServeDir::new("assets")` |
| Request ids | `SetRequestIdLayer` and `PropagateRequestIdLayer` |
| Body size limit | `RequestBodyLimitLayer::new(1 << 20)` |

Each tower-http layer sits behind a Cargo feature of the same name: `features = ["cors", "trace", "fs"]`.

## Services and layers

Layers apply from the top of the `ServiceBuilder` down on the way in, and in reverse on the way out.

{{example tower_basics}}

## Coming from Ruby or JavaScript

- A `Layer` is Rack middleware or Express middleware, but typed: the compiler checks that each layer accepts what the previous one produces.
- `poll_ready` is backpressure: a service can say "not now", which is how `concurrency_limit` and `rate_limit` work without dropping requests.

## Common compiler errors

**"the trait bound `X: Service<Request>` is not satisfied" or a huge type in the message.** Layer stacks have long nested types. Check that your error type converts into the one the next layer expects (often `BoxError`), and that the response body types match. In axum, `HandleErrorLayer` turns middleware errors, such as a timeout, into responses.

**E0599, no method `timeout` on `ServiceBuilder`.** The method is behind a tower feature: `features = ["timeout", "limit", "util"]`.

## Under the hood

`Service::call` returns a future, and `poll_ready` lets callers wait for capacity first. `ServiceBuilder` composes layers at compile time into one nested type, so a request passes through plain function calls with no dynamic dispatch. `BoxCloneService` erases the type when you need to store services of different shapes.

## Links

- [tower on docs.rs](https://docs.rs/tower/0.5.3/tower/) and [tower-http](https://docs.rs/tower-http/0.7.1/tower_http/)
- [Inventing the Service trait](https://tokio.rs/blog/2021-05-14-inventing-the-service-trait)
