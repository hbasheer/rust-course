---
title: ring
section: crypto
order: 10
roadmap: [ring, Cryptography]
summary: Hashing, HMAC, secure random numbers and Ed25519 signatures with a small, hard-to-misuse API. Version 0.17.
---

ring offers a small set of well-reviewed primitives: SHA-2 digests, HMAC, HKDF, AEAD encryption (AES-GCM, ChaCha20-Poly1305), key agreement and signatures (Ed25519, ECDSA, RSA verification). Its API avoids footguns: keys are opaque types and verification functions return only success or failure. This page uses ring 0.17.14. rustls now defaults to aws-lc-rs instead of ring, but ring remains common for direct use.

## Cheat sheet

| You want to | Write |
|---|---|
| Hash | `digest::digest(&digest::SHA256, data)` |
| Sign a message with a shared key | `let key = hmac::Key::new(hmac::HMAC_SHA256, secret); hmac::sign(&key, msg)` |
| Check it | `hmac::verify(&key, msg, tag)` (constant time) |
| Secure random bytes | `SystemRandom::new().fill(&mut buf)` (trait `SecureRandom`) |
| An Ed25519 key | `Ed25519KeyPair::generate_pkcs8(&rng)?`, then `from_pkcs8(..)` |
| Sign, verify | `pair.sign(msg)`, `UnparsedPublicKey::new(&ED25519, pk).verify(msg, sig)` |
| Encrypt with a key | `aead::LessSafeKey::new(UnboundKey::new(&AES_256_GCM, key)?)` with a unique nonce each time |
| Derive keys | `hkdf::Salt::new(HKDF_SHA256, salt).extract(secret)` |
| Hash passwords | not ring: use argon2, see [RustCrypto](#/rustcrypto) |

## Hashes, HMAC, randomness and signatures

{{example ring_basics}}

## Coming from Ruby or JavaScript

- It covers what `OpenSSL::HMAC` and `Digest` do in Ruby or `crypto.createHmac` and `crypto.sign` in Node, with fewer options to get wrong.
- Never compare MACs or tokens with `==`; use `hmac::verify`, which takes the same time whether the first or the last byte differs.

## Common errors

**`Unspecified` errors with no detail.** ring deliberately does not say why something failed, so attackers learn nothing. Check key formats (PKCS#8 for private keys) and sizes.

**Reusing a nonce with AEAD.** It compiles and runs, and breaks the encryption. Use a counter or random nonces through ring's `NonceSequence`.

## Under the hood

ring's core is assembly and C from BoringSSL, wrapped in Rust, with constant-time implementations for secret-dependent code. Key types do not implement `Clone` or `Debug` where that would leak or duplicate secrets.

## Links

- [ring on docs.rs](https://docs.rs/ring/0.17.14/ring/)
