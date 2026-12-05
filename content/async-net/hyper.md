---
title: hyper
section: async-net
order: 40
roadmap: [hyper]
summary: The low-level HTTP library under axum and reqwest. Version 1.13.
---

hyper is a fast, correct HTTP/1 and HTTP/2 implementation. Since 1.0 it is deliberately low level: it serves one connection at a time and leaves accepting connections, executors and convenience to you or to `hyper-util`. Most applications use it indirectly through axum (server) and reqwest (client). Reach for hyper directly when writing a proxy, a custom server, or a library.

## Cheat sheet

| You want to | Write |
|---|---|
| Serve a connection | `http1::Builder::new().serve_connection(TokioIo::new(stream), service_fn(handle)).await` |
| A handler | `async fn handle(req: Request<Incoming>) -> Result<Response<Full<Bytes>>, Infallible>` |
| Adapt tokio I/O | `hyper_util::rt::TokioIo::new(stream)` |
| A response body | `Full::new(Bytes::from("..."))`, `Empty::<Bytes>::new()` from `http-body-util` |
| Read a request body | `req.into_body().collect().await?.to_bytes()` |
| A client connection | `hyper::client::conn::http1::handshake(io).await?` then `sender.send_request(req)` |
| A pooled client | `hyper_util::client::legacy::Client` (or just use reqwest) |
| HTTP/2 or both | `hyper::server::conn::http2`, or `hyper_util::server::conn::auto` |

Cargo: `hyper = { version = "1", features = ["server", "client", "http1"] }`, `hyper-util = { features = ["tokio"] }`, `http-body-util`.

## A server and a client

{{example hyper_basics}}

## Coming from Ruby or JavaScript

- hyper is the layer Node's `http` module covers, and below what Rack or Express give you. axum is the framework on top of it.

## Common compiler errors

**"the trait `hyper::rt::Read` is not implemented for `TcpStream`".** hyper 1.x has its own I/O traits. Wrap the stream with `hyper_util::rt::TokioIo::new(stream)`.

**E0277 on body types.** `Response<String>` and `Response<Full<Bytes>>` are different types. Pick one body type for every branch, or box them with `BoxBody`.

## Under the hood

hyper parses HTTP with zero-copy buffers and writes responses with vectored I/O. The `http` crate provides the shared `Request`, `Response`, `Method` and `StatusCode` types that axum, reqwest, tonic and tower-http all use, which is why those crates fit together.

## Links

- [hyper guides](https://hyper.rs/guides/1/) and [docs.rs](https://docs.rs/hyper/1.13.0/hyper/)
