---
title: maud
section: app-libs
order: 50
roadmap: [Web Development]
summary: HTML written as a Rust macro, with escaping, loops and components as functions. Version 0.27.
---

maud writes HTML inside Rust with the `html!` macro, so templates are ordinary functions that take arguments and return `Markup`. Components are just functions, and the compiler checks everything. Values in `(..)` are escaped. This page uses maud 0.27.0.

## Cheat sheet

| You want to | Write |
|---|---|
| An element | `p { "text" }`, a void element: `br;` |
| Id and classes | `div #main .card .wide { .. }` |
| Attributes | `a href=(url) { "link" }`, `input type="checkbox" checked;` |
| A conditional class | `li.active[is_active] { .. }` |
| An optional attribute | `input value=[maybe_value];` |
| Insert a value | `(name)` escaped, `(PreEscaped(html))` not escaped |
| Conditions | `@if x { .. } @else { .. }`, `@if let Some(v) = opt { .. }` |
| Loops | `@for item in &items { li { (item) } }` |
| Local variables | `@let total = a + b;` |
| A component | `fn card(title: &str) -> Markup { html! { .. } }`, then `(card("Hi"))` |
| A full page | `(DOCTYPE) html { head { .. } body { .. } }` |
| Return it from axum | feature `axum`, then return `Markup` from the handler |

## A page with components

{{example maud_basics}}

## askama or maud?

askama keeps HTML in separate template files, which designers can read and edit. maud keeps HTML in Rust, where components are functions with typed arguments and refactoring tools work. Both are compiled and escape output.

## Coming from Ruby or JavaScript

- It feels like Ruby's Phlex or Arbre, or JSX without the angle brackets: markup is code, and reuse is function calls.

## Common compiler errors

**"expected one of ..." inside `html!`.** A syntax slip, such as a missing `;` after a void element like `br;` or `input ..;`, or text not in quotes.

**E0277, `Render` is not implemented for `X`.** `(x)` needs `X: Render`, which covers anything implementing `Display`. Implement `Display` or `Render` for your type.

## Under the hood

The macro turns the markup into code that appends string literals and escaped values to one `String`, computing static parts at compile time. `Markup` is `PreEscaped<String>`, the marker for already-safe HTML.

## Links

- [maud book](https://maud.lambda.xyz/) and [docs.rs](https://docs.rs/maud/0.27.0/maud/)
