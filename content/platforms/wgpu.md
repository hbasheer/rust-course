---
title: wgpu
section: platforms
order: 40
roadmap: [wgpu-rs]
summary: A safe, portable GPU API over Vulkan, Metal, DirectX 12, OpenGL and WebGPU. Version 31.
---

wgpu implements the WebGPU API in Rust. One codebase drives the GPU through Vulkan, Metal, DirectX 12 or OpenGL natively, and through WebGPU in the browser. Shaders are written in WGSL. bevy and many other projects render with it, and it is also used for GPU compute. This page uses wgpu 31.0.1.

## Cheat sheet

| You want to | Write |
|---|---|
| An instance | `wgpu::Instance::default()` |
| A GPU | `instance.request_adapter(&RequestAdapterOptions::default()).await` |
| Device and queue | `adapter.request_device(&DeviceDescriptor::default()).await?` |
| A buffer with data | `device.create_buffer_init(&BufferInitDescriptor { contents, usage, .. })` (trait `DeviceExt`) |
| A shader | `device.create_shader_module(ShaderModuleDescriptor { source: ShaderSource::Wgsl(code.into()), .. })` |
| A compute pipeline | `device.create_compute_pipeline(..)` with `layout: None` to derive it from the shader |
| Bind resources | `device.create_bind_group(..)` matching `@group(0) @binding(0)` |
| Record and submit work | `create_command_encoder`, `begin_compute_pass` or `begin_render_pass`, `queue.submit([encoder.finish()])` |
| Read results back | copy to a `MAP_READ` buffer, `map_async`, `device.poll(PollType::wait_indefinitely())` |
| Draw to a window | `instance.create_surface(window)`, configure it, render each frame (with `winit`) |
| Run async setup in `main` | `pollster::block_on(run())` |

## A compute shader that doubles numbers

This example compiles against wgpu 31; it is not run here because the sandbox has no GPU. On a machine with one, it prints `[1, 2, .., 8] doubled on the GPU: [2, 4, .., 16]`.

{{example wgpu_compute}}

## Coming from Ruby or JavaScript

- The API is the browser's WebGPU API with Rust types: the same adapters, devices, buffers, pipelines and WGSL shaders you would use from JavaScript.

## Common errors

**"no GPU adapter found".** No supported backend is available: missing drivers, a headless server, or a container. Software Vulkan drivers (lavapipe) can stand in for testing.

**Validation errors at run time.** wgpu checks every call and panics with a detailed message, such as a buffer used without the right `BufferUsages` flag. Read the whole message: it names the label of the object involved, so give objects labels.

**Version upgrades break code.** wgpu changes its API in every major release; read the changelog when upgrading, as with `get_mapped_range` returning a `Result` in recent versions.

## Under the hood

wgpu-core validates calls and tracks resource state; wgpu-hal translates them to the native backend. naga translates WGSL into SPIR-V, MSL, HLSL or GLSL for that backend. Work is recorded into command buffers and executed asynchronously on the GPU, which is why reading results back needs mapping and polling.

## Links

- [wgpu on docs.rs](https://docs.rs/wgpu/31.0.1/wgpu/), [Learn Wgpu](https://sotrh.github.io/learn-wgpu/), [WGSL specification](https://www.w3.org/TR/WGSL/)
