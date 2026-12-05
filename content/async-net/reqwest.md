---
title: reqwest
section: async-net
order: 30
roadmap: [reqwest, Networking]
summary: An HTTP client: JSON, headers, timeouts, errors and connection reuse. Version 0.13.
---

reqwest is the standard HTTP client. Build one `Client`, keep it (it holds a connection pool), and use it for every request. With the `json` feature it serializes request bodies and deserializes responses through serde. This page uses reqwest 0.13.5.

## Cheat sheet

| You want to | Write |
|---|---|
| A client | `reqwest::Client::builder().timeout(Duration::from_secs(10)).build()?` |
| GET and parse JSON | `client.get(url).send().await?.json::<T>().await?` |
| POST JSON | `client.post(url).json(&body).send().await?` |
| Form or query | `.form(&[("k", "v")])`, `.query(&[("page", "2")])` |
| Headers and auth | `.header("x-id", "1")`, `.bearer_auth(token)`, `.basic_auth(user, Some(pw))` |
| Status | `res.status()`, `res.status().is_success()` |
| Turn 4xx/5xx into errors | `res.error_for_status()?` |
| Body as text or bytes | `res.text().await?`, `res.bytes().await?` |
| Default headers for all calls | `Client::builder().default_headers(map)` |
| Blocking (no async) | `reqwest::blocking::Client` with the `blocking` feature |
| Is this a timeout? | `err.is_timeout()`, `err.is_connect()`, `err.status()` |

Features used here: `default-features = false, features = ["json"]`. Add a TLS feature for `https`.

## Requests, JSON and errors

The example starts a tiny local server first, so it runs without the internet.

{{example reqwest_basics}}

## Version notes

- **0.12 to 0.13, TLS:** in 0.12 the default TLS was native-tls (OpenSSL on Linux) and rustls came from features such as `rustls-tls`, `rustls-tls-native-roots` and `rustls-tls-webpki-roots`. In 0.13 the default TLS is rustls, using aws-lc-rs and the operating system's certificate store through `rustls-platform-verifier`, and those features are replaced by `rustls` and `rustls-no-provider`. A 0.12 service with `default-features = false, features = ["json", "rustls-tls-native-roots"]` becomes `default-features = false, features = ["json", "rustls"]`.
- The request API on this page is the same in both versions.

## Coming from Ruby or JavaScript

- It plays the role of `fetch`, axios or Faraday. Unlike `fetch`, a 404 or 500 is not an error until you call `error_for_status()`.
- Create the client once (for example in your axum state) rather than per request, just as you would reuse an HTTP agent.

## Common compiler errors

**E0599, no method named `json` found.** The `json` feature is off. Add `features = ["json"]`.

**E0277, the trait `Deserialize` is not implemented.** Add `#[derive(Deserialize)]` to the target type, and `#[derive(Serialize)]` to bodies you send.

**"invalid URL, scheme is not http" or TLS errors at run time.** An `https` URL needs a TLS feature enabled.

## Under the hood

reqwest is built on hyper and runs on tokio. The `Client` wraps an `Arc`, so cloning it is cheap and shares the same connection pool. Responses stream: `.json()` and `.text()` read the body to the end, and `.bytes_stream()` lets you process large bodies piece by piece.

## Links

- [reqwest on docs.rs](https://docs.rs/reqwest/0.13.5/reqwest/) and [the changelog](https://github.com/seanmonstar/reqwest/blob/master/CHANGELOG.md)
