---
title: serde and serde_json
section: data
order: 10
roadmap: [Serde, Serialization / Deserialization]
summary: Derive Serialize and Deserialize, rename and default fields, tagged enums, and untyped JSON. serde 1.0, serde_json 1.0.
---

serde is the framework every format crate builds on: you derive `Serialize` and `Deserialize` once, and the same types work with JSON, TOML, YAML, MessagePack, query strings and database rows. Attributes control the mapping between your Rust names and the format. `serde_json` adds JSON parsing and the untyped `Value`.

## Cheat sheet

| You want to | Write |
|---|---|
| Derive both | `#[derive(Serialize, Deserialize)]` with `serde = { features = ["derive"] }` |
| Parse JSON | `let u: User = serde_json::from_str(text)?;` (also `from_slice`, `from_reader`) |
| Write JSON | `serde_json::to_string(&u)?`, `to_string_pretty`, `to_writer` |
| camelCase keys | `#[serde(rename_all = "camelCase")]` on the struct |
| One different name | `#[serde(rename = "e-mail")]` |
| Accept other names too | `#[serde(alias = "mail")]` |
| A default when missing | `#[serde(default)]` or `#[serde(default = "fn_name")]` |
| Leave out `None` | `#[serde(skip_serializing_if = "Option::is_none")]` |
| Never read or write a field | `#[serde(skip)]` |
| Inline a nested struct | `#[serde(flatten)]` |
| Reject unknown fields | `#[serde(deny_unknown_fields)]` |
| Enum as `{"type": "..", ...}` | `#[serde(tag = "type")]` |
| Enum as `{"type": .., "data": ..}` | `#[serde(tag = "type", content = "data")]` |
| Enum by shape, no tag | `#[serde(untagged)]` |
| JSON without a struct | `serde_json::json!({ .. })`, `serde_json::Value` |
| Custom format for one field | `#[serde(with = "module")]`, for example chrono's `ts_seconds` |

## Deriving and attributes

{{example serde_derive}}

## Untyped JSON with Value

{{example serde_json_value}}

## Coming from Ruby or JavaScript

- `JSON.parse` gives you a loose hash or object. serde parses straight into a typed struct, and a missing or wrongly typed field is an error with a line and column, instead of a `nil` that fails later.
- Use `Value` only for JSON whose shape you really do not know.

## Common compiler errors

**E0277, the trait `Serialize` (or `Deserialize<'de>`) is not implemented for `X`.** Derive it on `X` and on every type inside it. For types from other crates, enable their `serde` feature (`chrono`, `uuid`, `time` all have one).

**"cannot find derive macro `Serialize`".** Enable the derive feature: `serde = { version = "1", features = ["derive"] }`.

**Borrowing errors with `&str` fields and `from_str`.** A struct with `&'a str` fields borrows from the input, so the input must outlive it. Use `String` fields when in doubt.

## Under the hood

The derive generates code that walks your type field by field through serde's data model (structs, sequences, maps, primitives). Format crates implement `Serializer` and `Deserializer` for that model, so each format and each type are written once and combined at compile time, without reflection or run-time type information.

## Links

- [serde.rs: attributes and examples](https://serde.rs/) and [serde_json on docs.rs](https://docs.rs/serde_json/1.0.154/serde_json/)
