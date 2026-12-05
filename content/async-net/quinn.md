---
title: quinn
section: async-net
order: 50
roadmap: [quinn]
summary: QUIC connections with many independent streams, the transport under HTTP/3. Version 0.11.
---

quinn implements QUIC, the UDP-based transport under HTTP/3. One QUIC connection carries many independent streams, so a lost packet on one stream does not stall the others, and TLS 1.3 is built in. Use it for custom protocols that need multiplexed, encrypted, low-latency streams; for HTTP/3 itself, look at the `h3` crate on top of quinn. This page uses quinn 0.11.12 with rustls.

## Cheat sheet

| You want to | Write |
|---|---|
| A server | `Endpoint::server(ServerConfig::with_single_cert(certs, key)?, addr)?` |
| Accept connections | `while let Some(incoming) = endpoint.accept().await { let conn = incoming.await?; }` |
| A client | `let mut ep = Endpoint::client("0.0.0.0:0".parse()?)?; ep.set_default_client_config(cfg);` |
| Connect | `ep.connect(addr, "server-name")?.await?` |
| A request and reply stream | `conn.open_bi().await?`, server side `conn.accept_bi().await?` |
| One-way stream | `conn.open_uni()`, `conn.accept_uni()` |
| Unreliable messages | `conn.send_datagram(bytes)`, `conn.read_datagram().await` |
| Send and finish | `send.write_all(b"..").await?; send.finish()?;` |
| Read everything | `recv.read_to_end(max_len).await?` |
| Close | `conn.close(0u32.into(), b"bye")`, then `endpoint.wait_idle().await` |
| Pick the crypto backend | `rustls::crypto::aws_lc_rs::default_provider().install_default()` |

## A QUIC echo over loopback

The example generates a self-signed certificate with `rcgen`, trusts it on the client, and sends two requests on two streams of one connection.

{{example quinn_demo}}

## Coming from Ruby or JavaScript

- Node.js has experimental QUIC support. In both worlds most people meet QUIC through HTTP/3 in a browser or a CDN rather than directly.
- Compared with TCP sockets, think "one encrypted connection, many lightweight streams, each like its own socket".

## Common errors

**"no process-level CryptoProvider available".** rustls 0.23 needs a crypto backend selected once at startup, or exactly one backend feature enabled. Call `install_default()` as in the example.

**`ring` provider deprecated.** rustls 0.23.48 deprecates its ring backend because it lacks post-quantum key exchange; use aws-lc-rs (`rustls-aws-lc-rs` in quinn).

**Requests after the first one time out.** The server accepted only one stream. Loop over `accept_bi()` for the life of the connection.

**Certificate errors on connect.** The client must trust the server's certificate, and the server name passed to `connect` must match a name in it.

## Under the hood

quinn runs the QUIC state machine from `quinn-proto` (no I/O) on top of a UDP socket driven by tokio. Streams are flow-controlled separately, which is how one slow reader cannot block the others. Connection IDs, not the IP and port, identify a connection, so a client can change networks without reconnecting.

## Links

- [quinn on docs.rs](https://docs.rs/quinn/0.11.12/quinn/) and [examples in the repo](https://github.com/quinn-rs/quinn/tree/main/quinn/examples)
