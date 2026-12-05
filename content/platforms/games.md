---
title: Game engines
section: platforms
order: 30
roadmap: [Game Development, bevy, fyrox, ggez, macroquad]
summary: bevy's ECS, the Fyrox editor, ggez's game loop and macroquad's immediate mode.
---

Four ways to make games in Rust, from a full engine to a drawing loop. **bevy** is a data-driven engine built on an Entity Component System (ECS). **Fyrox** is a full engine with a scene editor, closer to Godot or Unity. **ggez** is a lightweight 2D framework with an update/draw loop, in the spirit of LÖVE. **macroquad** is a minimal, immediate-mode library that also builds for the web and mobile with almost no setup.

## Cheat sheet

| | bevy 0.20 | Fyrox 1.0 | ggez 0.10 | macroquad 0.4 |
|---|---|---|---|---|
| Style | ECS: entities, components, systems | editor plus scripts | event handler with `update` and `draw` | a `loop` that draws each frame |
| Start | `App::new().add_plugins(DefaultPlugins).run()` | generate a project with `fyrox-template` | `ContextBuilder::new(..).build()`, `event::run(..)` | `#[macroquad::main("Name")] async fn main()` |
| Logic | systems: `fn move_player(q: Query<&mut Transform>)` | scripts attached to scene nodes | `fn update(&mut self, ctx)` | code inside the loop |
| 3D | yes | yes | no | basic |
| Web (WASM) | yes | yes | no | yes, simplest |
| Editor | no official one yet | yes | no | no |

bevy systems are plain functions whose parameters (`Query`, `Res`, `Commands`) say what data they need; bevy runs systems in parallel when their data does not overlap.

## bevy

From bevy's README and hello world example. Not checked here: bevy needs a window and audio libraries.

{{example bevy_app}}

## ggez

From the ggez README. Not checked here.

{{example ggez_game}}

## macroquad

From the macroquad README. Not checked here.

{{example macroquad_shapes}}

## Fyrox

Fyrox projects are generated rather than written from scratch: the `fyrox-template` tool (`cargo install fyrox-template`) creates a workspace with the game as a plugin, an editor binary and an executor; the Fyrox book lists its options. You build scenes in the editor and attach scripts, Rust structs implementing `ScriptTrait`, to scene nodes. Start from the [Fyrox book](https://fyrox-book.github.io/) rather than a single file.

## Coming from Ruby or JavaScript

- macroquad and ggez feel like p5.js, Phaser or Ruby's Gosu: a loop that updates and draws.
- bevy's ECS is a different way to organize code: data lives in components on entities, and behaviour lives in systems that query them, instead of objects with methods.

## Common errors

**bevy compiles slowly.** Enable dynamic linking in development (`features = ["dynamic_linking"]`) and set `opt-level = 1` for your crate and `3` for dependencies in the dev profile.

**bevy: "system parameter conflicts".** Two parameters of one system access the same component mutably. Combine them into one `Query` or use `ParamSet`.

**Linux build errors about `alsa` or `udev`.** Install the audio and input development packages listed in each engine's setup guide.

## Under the hood

bevy stores components in tables by type, which makes iterating over many entities cache friendly, and its scheduler builds a dependency graph of systems to run them on several threads. bevy and Fyrox render with wgpu-style GPU APIs; macroquad uses its own small OpenGL and WebGL layer (miniquad).

## Links

- [bevy quick start](https://bevy.org/learn/quick-start/), [Fyrox book](https://fyrox-book.github.io/), [ggez](https://docs.rs/ggez/0.10.0/ggez/), [macroquad](https://docs.rs/macroquad/0.4.16/macroquad/)
