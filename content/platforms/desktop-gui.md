---
title: gtk-rs, iced and GPUI
section: platforms
order: 20
roadmap: [gtk-rs, Iced, GPUI]
summary: Native desktop interfaces: GTK bindings, the Elm-style iced, and Zed's GPU-rendered GPUI.
---

Three ways to build a native desktop interface without a webview. **gtk-rs** binds the GTK toolkit (use the `gtk4` crate; the old `gtk` crate targets GTK 3). **iced** is a cross-platform, Elm-inspired library: state, messages, an `update` function and a `view` function. **GPUI** is the GPU-accelerated framework behind the Zed editor, with a Tailwind-like styling API.

## Cheat sheet

| | gtk-rs (`gtk4` 0.11) | iced 0.14 | GPUI 0.2 |
|---|---|---|---|
| Start | `Application::builder().application_id(..).build()` | `iced::run(update, view)` | `Application::new().run(\|cx\| ..)` |
| A window | `ApplicationWindow::builder()..build()`, `present()` | created by `run` | `cx.open_window(options, \|_, cx\| cx.new(..))` |
| Layout | `gtk::Box`, `Grid` | `column![..]`, `row![..]` | `div().flex().flex_col()` |
| Events | `button.connect_clicked(\|_\| ..)` | `button("+").on_press(Message::Increment)` | `.on_click(cx.listener(..))` |
| State | widgets and `glib` properties | your state struct, changed in `update` | entities: `cx.new(..)`, `cx.notify()` |
| Looks | native GTK, CSS themes | built-in themes | custom, Tailwind-style methods |
| Platforms | Linux first, also Windows and macOS | Windows, macOS, Linux | the platforms Zed runs on |

## gtk4

From the gtk4 crate README; needs the GTK 4 libraries installed. Not checked here.

{{example gtk4_hello}}

## iced

From the iced 0.14 documentation. Not checked here.

{{example iced_counter}}

## GPUI

From the `hello_world` example shipped with GPUI 0.2.2. Not checked here.

{{example gpui_hello}}

## Which one

- An app that should look native on Linux, or uses GNOME libraries: gtk4.
- A cross-platform tool with simple, testable state handling: iced.
- A fast, custom-drawn, editor-like interface: GPUI.
- A web frontend with a Rust backend: [Tauri](#/tauri).

## Common errors

**Linker errors about `gtk-4` or `glib-2.0`.** The GTK development packages are not installed (`libgtk-4-dev` on Debian and Ubuntu).

**iced: "expected `Element`, found `Column`".** Return types must match; call `.into()` to convert a widget into an `Element`.

## Under the hood

gtk-rs wraps the C GObject system: widgets are reference-counted GObjects and signals are closures. iced redraws the `view` after each `update` and diffs nothing: it rebuilds the widget tree, which is cheap. GPUI lays out with a flexbox engine (taffy) and draws everything itself on the GPU, using Metal on macOS and Vulkan on Linux.

## Links

- [gtk-rs book](https://gtk-rs.org/gtk4-rs/stable/latest/book/), [iced guide](https://book.iced.rs/), [GPUI on docs.rs](https://docs.rs/gpui/0.2.2/gpui/)
