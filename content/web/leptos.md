---
title: Leptos
section: web
order: 60
roadmap: [Leptos]
summary: A full-stack framework with fine-grained reactivity, server rendering and WebAssembly in the browser. Version 0.8.
---

Leptos builds web user interfaces in Rust. Components are functions returning `view!` markup, and state lives in signals: when a signal changes, only the parts of the page that read it update, with no virtual DOM. The same components render to HTML on the server and then run in the browser as WebAssembly, and server functions let the browser call Rust code on the server. This page uses Leptos 0.8.23.

## Cheat sheet

| You want to | Write |
|---|---|
| A component | `#[component] fn Card(title: String) -> impl IntoView { view! { <h2>{title}</h2> } }` |
| Use it | `view! { <Card title="Hi".to_string()/> }` |
| State | `let (count, set_count) = signal(0);` |
| Read and write | `count.get()`, `set_count.set(1)`, `set_count.update(\|n\| *n += 1)` |
| A derived value | `let double = move \|\| count.get() * 2;` or `Memo::new(..)` |
| Events | `<button on:click=move \|_| set_count.update(\|n\| *n += 1)>` |
| Lists | `{items.into_iter().map(\|i\| view! { <li>{i}</li> }).collect_view()}` or `<For ..>` |
| Conditionals | `<Show when=move \|\| count.get() > 0>..</Show>` |
| Async data | `Resource::new(..)` with `<Suspense>` |
| Server functions | `#[server] async fn save(..) -> Result<(), ServerFnError>` |
| Routing | the `leptos_router` crate |
| Full-stack project | `cargo install cargo-leptos`, then a starter such as `start-axum` and `cargo leptos watch` |

## Rendering on the server

This example renders components to an HTML string with the `ssr` feature. In a real app the same components are compiled to WebAssembly and take over the page in the browser (hydration), which is when the click handler starts working. The `<!>` markers in the output are what hydration uses to find dynamic parts.

{{example leptos_ssr}}

## Coming from Ruby or JavaScript

- Leptos is closest to SolidJS: components run once, and signals update the exact DOM nodes that depend on them. Coming from React, there are no re-renders and no hooks rules.
- `view!` looks like JSX, with Rust expressions in braces.
- With server functions you skip writing a separate JSON API for your own frontend, a bit like Rails with Hotwire or Next.js server actions.

## Common errors

**Signals that do not update the view.** The view read the value once, outside a closure. Use `{count}` or `{move || count.get() * 2}` in the view, not `{count.get()}`.

**Server-only crates break the WebAssembly build.** Code that uses sqlx or tokio must be behind the `ssr` feature or inside `#[server]` functions, since the browser build cannot include them.

**Hydration mismatch warnings.** The HTML rendered on the server differs from what the browser renders first, for example because of the current time or random values. Render the same thing on both sides, and change it after hydration.

## Under the hood

Signals form a dependency graph: effects and view nodes subscribe to the signals they read, and a change re-runs only those subscribers. On the server, `view!` builds an HTML string; in the browser it creates real DOM nodes once and wires each reactive part to its signals. `cargo leptos` builds the server binary and the WebAssembly bundle together.

## Links

- [The Leptos book](https://book.leptos.dev/) and [docs.rs](https://docs.rs/leptos/0.8.23/leptos/)
