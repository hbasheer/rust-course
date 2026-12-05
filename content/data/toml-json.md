---
title: toml and json-rust
section: data
order: 20
roadmap: [toml-rust, json-rust]
summary: Reading config files with toml and serde, and the older untyped json crate. toml 1.2.
---

The `toml` crate parses and writes TOML through serde, which makes it the usual way to load a config file into a typed struct. Cargo itself uses it. The `json` crate (json-rust) is an older, untyped JSON library with a JavaScript-like API; it has not been updated since 2020, so new code uses `serde_json` instead, see [serde](#/serde).

## Cheat sheet

| You want to | Write |
|---|---|
| Parse into a struct | `let cfg: Config = toml::from_str(&text)?;` |
| Read a file | `toml::from_str(&std::fs::read_to_string("config.toml")?)?` |
| Write TOML | `toml::to_string(&cfg)?`, `toml::to_string_pretty(&cfg)?` |
| Untyped access | `let t: toml::Table = text.parse()?;` then `t["port"]` |
| Optional keys | `Option<T>` fields, or `#[serde(default)]` |
| A `[section]` | a nested struct field |
| `[[array]]` of tables | a `Vec<Item>` field |
| The error message alone | `err.message()`; `err.span()` gives the location |
| json-rust (legacy) | `json::parse(text)?`, `obj["key"].as_str()` |

## Loading a config file

{{example toml_config}}

## Coming from Ruby or JavaScript

- It replaces reading YAML or JSON config into a hash: the struct documents which keys exist, and a typo in the file becomes a startup error instead of a missing value later.
- For layered config (file, then environment variables, then flags), crates such as `figment` or `config` build on the same serde types.

## Common errors

**"missing field `x`".** The key is not in the file. Make the field an `Option<T>` or add `#[serde(default)]`.

**"invalid type: string, expected u16".** Quotes in TOML make a string: `port = "8080"` is not a number.

## Under the hood

`toml` parses into its own `Value` and `Table` types and implements serde's `Deserializer` over them, so the same derive works for TOML and JSON. Since 1.0 it follows the TOML 1.x specification, which is what the `+spec-1.1.0` in its version number refers to.

## Links

- [toml on docs.rs](https://docs.rs/toml/1.2.3/toml/) and [the TOML specification](https://toml.io/)
- [json-rust on GitHub](https://github.com/maciejhirsz/json-rust)
