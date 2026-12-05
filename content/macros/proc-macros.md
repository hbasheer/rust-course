---
title: Procedural macros and derive
section: macros
order: 20
roadmap: [Procedural Macros & Custom Derive]
summary: derive, attribute and function-like macros written in Rust with syn and quote.
---

A procedural macro is a Rust function that runs at compile time, receives tokens and returns tokens. There are three kinds: derive macros (`#[derive(Serialize)]`), attribute macros (`#[tokio::main]`, `#[get("/")]`) and function-like macros (`sqlx::query!(..)`, `html!{..}`). They must live in their own crate with `proc-macro = true`, and they are usually written with `syn` (parse the input) and `quote` (generate the output).

## Cheat sheet

| You want to | Write |
|---|---|
| A proc-macro crate | `[lib] proc-macro = true` in its `Cargo.toml` |
| A derive macro | `#[proc_macro_derive(Name)] pub fn f(input: TokenStream) -> TokenStream` |
| With helper attributes | `#[proc_macro_derive(Name, attributes(name))]`, used as `#[name(..)]` on fields |
| An attribute macro | `#[proc_macro_attribute] pub fn f(attr: TokenStream, item: TokenStream) -> TokenStream` |
| A function-like macro | `#[proc_macro] pub fn f(input: TokenStream) -> TokenStream` |
| Parse the input | `let ast = syn::parse_macro_input!(input as syn::DeriveInput);` |
| Generate code | `quote! { impl #name { .. } }`, `#(#items),*` for repetition |
| Report an error at a span | `syn::Error::new_spanned(&field, "message").to_compile_error()` |
| See what a macro produced | `cargo expand` |

Macros you meet daily: `#[derive(Serialize, Deserialize)]` (serde), `#[derive(Error)]` (thiserror), `#[tokio::main]`, `#[derive(Parser)]` (clap), `sqlx::query!`, `html!` (maud) and `#[derive(Template)]` (askama).

## A derive macro

The macro crate:

{{example describe_derive}}

A crate that uses it:

{{example derive_use}}

## Coming from Ruby or JavaScript

- Derive macros do what Ruby class macros like `attr_accessor` or `has_many` do, but at compile time: the generated methods are real code the compiler checks.
- TypeScript decorators look similar (`@Component`) but run at run time; attribute macros rewrite the code before it is compiled.

## Common compiler errors

**"cannot find derive macro `X` in this scope".** The crate that provides it is missing, the feature that enables it is off (for example `serde` without `features = ["derive"]`), or it is not imported.

**Errors pointing at a derive.** The generated code needs something your type lacks, for example `#[derive(Serialize)]` on a struct whose field type does not implement `Serialize`. Read the note under the error: it names the field.

## Under the hood

The compiler builds the proc-macro crate for the host machine, loads it as a plugin and calls your function with the item's tokens. That is why proc macros add compile time, and why `syn` with all features is a common build bottleneck. Spans carried by the tokens let errors point at the right place in the user's code.

## Links

- [The Rust Book, 20.5: procedural macros](https://doc.rust-lang.org/book/ch20-05-macros.html#procedural-macros-for-generating-code-from-attributes)
- [Reference: procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)
- [`syn`](https://docs.rs/syn) and [`quote`](https://docs.rs/quote) on docs.rs
