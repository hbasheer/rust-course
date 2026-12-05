---
title: RustCrypto and sodiumoxide
section: crypto
order: 20
roadmap: [rust-crypto, sodiumoxide]
summary: Pure-Rust hashes, MACs, password hashing and random numbers, and what replaced rust-crypto and sodiumoxide.
---

RustCrypto is a family of pure-Rust crates, one per algorithm, sharing common traits: `sha2`, `hmac`, `argon2`, `aes-gcm`, `chacha20poly1305`, `ed25519-dalek` and many more. They work without C toolchains and compile to WebAssembly. Two names on the roadmap are history: the old single `rust-crypto` crate has been unmaintained for years (the RustCrypto organization replaced it), and `sodiumoxide`, the libsodium binding, had its last release in 2021 and is no longer maintained.

## Cheat sheet

| You want to | Write |
|---|---|
| Hash | `Sha256::digest(data)`, or `Sha256::new()` with `update` and `finalize` |
| HMAC | `let mut m = Hmac::<Sha256>::new_from_slice(key)?; m.update(msg); m.finalize().into_bytes()` |
| Check an HMAC | `m.verify_slice(&tag)` (constant time) |
| Hash a password | `Argon2::default().hash_password(pw)?.to_string()` (salt included) |
| Check a password | `argon2.verify_password(pw, &PasswordHash::new(&stored)?)` |
| Encrypt | `aes-gcm` or `chacha20poly1305`: `cipher.encrypt(&nonce, plaintext)` |
| Sign | `ed25519-dalek`: `SigningKey::generate(..)`, `sign`, `verify` |
| Random numbers | `rand::random_range(1..=6)`, `rand::random::<u64>()` |
| Secure random bytes for keys | `rand::rngs::OsRng` or `getrandom` |
| Instead of rust-crypto | the matching RustCrypto crate (`sha2`, `hmac`, `aes`, ..) |
| Instead of sodiumoxide | RustCrypto crates, `ring`, or `dryoc` (a pure-Rust libsodium-compatible API) |

## Hashing, HMAC, passwords and random numbers

The password hash has a random salt, so the example prints only whether verification succeeds.

{{example rustcrypto_basics}}

## Version notes

- **argon2 0.6:** `PasswordHash` moved to `password_hash::phc::PasswordHash`; the old import still works but is deprecated. `hash_password` now takes the password alone and generates the salt itself.

## Coming from Ruby or JavaScript

- `argon2` replaces `bcrypt` or `BCrypt::Password.create`. Store the whole string it returns: it includes the algorithm, parameters and salt.
- `sha2` and `hmac` cover `Digest::SHA256` and `OpenSSL::HMAC`, or Node's `crypto.createHash`.

## Common errors

**E0599, no function `new_from_slice` found for `Hmac<Sha256>`.** Import the `KeyInit` trait (`use hmac::{KeyInit, Mac};`).

**Version mismatches between crates.** RustCrypto crates share trait crates (`digest`, `cipher`, `password-hash`). Mixing major versions (for example `sha2 0.10` with `hmac 0.13`) gives "trait not implemented" errors; move them together.

## Under the hood

Each algorithm implements generic traits such as `Digest`, `Mac` and `Aead`, so code written against the traits works with any algorithm. Secret-dependent code paths are written to run in constant time, and the `zeroize` crate wipes key material on drop.

## Links

- [RustCrypto on GitHub](https://github.com/RustCrypto) and [argon2 on docs.rs](https://docs.rs/argon2/0.6.0/argon2/)
- [sodiumoxide (archived)](https://github.com/sodiumoxide/sodiumoxide) and [dryoc](https://docs.rs/dryoc)
