---
title: tracing
section: app-libs
order: 20
roadmap: [Debugging]
summary: Structured logs with fields and spans, instrumenting functions, and subscribers. tracing 0.1, tracing-subscriber 0.3.
---

tracing records events (log lines) and spans (periods of work, such as one HTTP request) with structured fields. Code emits events with macros like `info!`; a subscriber, usually `tracing-subscriber`, decides where they go and in what format. Because spans nest, every log line inside a request carries that request's fields, which is what makes async logs readable.

## Cheat sheet

| You want to | Write |
|---|---|
| Set up output | `tracing_subscriber::fmt().init();` early in `main` |
| Filter by `RUST_LOG` | `fmt().with_env_filter(EnvFilter::from_default_env())`, then `RUST_LOG=info,my_app=debug` |
| JSON logs | `fmt().json().init()` (feature `json`) |
| Log an event | `info!("started")`, `warn!(..)`, `error!(..)`, `debug!(..)`, `trace!(..)` |
| Structured fields | `info!(user_id = 7, path = %req.uri(), "request")` |
| Display or Debug a field | `%value` uses `Display`, `?value` uses `Debug` |
| Time a function in a span | `#[instrument]` on the function |
| Leave arguments out | `#[instrument(skip(password, db))]`, `#[instrument(skip_all, fields(id))]` |
| A manual span | `let span = info_span!("job", id); let _g = span.enter();` |
| Spans in async code | `fut.instrument(info_span!("job")).await` (never hold `enter()` across `.await`) |
| HTTP request logs in axum | `tower_http::trace::TraceLayer::new_for_http()` |
| Libraries using `log` | `tracing-log` bridges them; tracing-subscriber does it by default |

## Events, fields and spans

Timestamps are turned off in this example so the output is stable.

{{example tracing_basics}}

## Coming from Ruby or JavaScript

- It replaces `Rails.logger` or `console.log` and pino with structured logs by default: `info!(user_id = 7, "login")` produces a field you can query, not text to parse.
- A span is like adding tagged context (Rails `logger.tagged`, pino child loggers) automatically for everything that happens inside it.

## Common errors

**Nothing is printed.** No subscriber was installed, or the level is filtered out. Call `tracing_subscriber::fmt().init()` and check `RUST_LOG`.

**"a global default trace dispatcher has already been set".** `init()` was called twice, often in tests. Use `try_init()` in tests.

**Span fields missing in async code.** `span.enter()` was held across an `.await`, which attaches the span to the wrong task. Use `.instrument(span)` on the future.

## Under the hood

The macros check a cached "is anyone interested?" flag first, so disabled levels cost almost nothing. Field values are passed to the subscriber through a visitor, without formatting, so a JSON subscriber gets typed values. tracing-subscriber's `Registry` stores span data, and layers such as `fmt`, `EnvFilter` and OpenTelemetry exporters stack on top of it.

## Links

- [tracing](https://docs.rs/tracing/0.1.44/tracing/) and [tracing-subscriber](https://docs.rs/tracing-subscriber/0.3.23/tracing_subscriber/) on docs.rs
