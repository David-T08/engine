# engine

A small game engine written in Rust, built mainly as a learning project.

The goal is to understand how a game engine works by building the important
parts by hand: rendering, UI, windowing, input, and the overall architecture.
Libraries are used for low-level plumbing (window creation, GPU access, font
shaping), but the engine's design and systems are written from scratch.

The long-term idea is an editor in the style of Roblox Studio, where scripts
can live under objects in a hierarchy, built
on top of an entity component system (ECS).

## Features

- **ECS**: a Bevy-style system layer built on top of hecs. Systems are plain
  functions that take parameters like `Query`, `Res`, `ResMut`, `Local`,
  `Commands`, and message readers and writers. System access is checked for
  conflicts at registration.
- **Scheduling**: a fixed frame order (Startup, First, PreUpdate, FixedUpdate,
  Update, PostUpdate, Last) with a fixed-timestep accumulator.
- **Hierarchy**: parent and child entities, with transforms propagated from
  parents to children.
- **3D rendering**: wgpu-based renderer with textured meshes, a depth buffer,
  instanced batching, and a perspective camera.
- **Assets**: typed asset handles, OBJ models, images, and built-in primitive
  meshes (cube, plane, quad, sphere, cylinder).
- **Input**: keyboard, mouse buttons, cursor position, raw mouse motion, and
  cursor locking.
- **UI**: a Roblox-style UI system with screen roots, `UDim2` positioning and
  sizing (scale plus offset), anchor points, DPI scaling, buttons with hover,
  press and click, and text rendering.

## Crates

| Crate           | Purpose                                                        |
|-----------------|----------------------------------------------------------------|
| `engine`        | Ties everything together: the app, frame loop, and extraction  |
| `engine_ecs`    | Systems, queries, resources, messages, and scheduling          |
| `engine_core`   | Core components, resources, and systems (time, input, camera)  |
| `engine_render` | The wgpu renderer                                              |
| `engine_assets` | Asset loading and storage                                      |
| `engine_ui`     | UI components, layout, and interaction                         |
| `engine_text`   | Text shaping and the glyph atlas                               |
| `engine_platform` | Windowing and input through winit                            |
| `engine_util`   | Small shared utilities                                         |
| `sandbox`       | A test application used during development                     |

## Building and running

Requires a recent stable Rust toolchain.

```bash
# run the sandbox (debug build)
cargo run -p sandbox

# run the sandbox with optimizations
cargo run -p sandbox --release

# run the tests
cargo test
```

## Status

This is a work in progress and not intended for use in real projects. Planned
work includes window and exit handling, lighting, UI layout containers,
scrolling and text input, scenes, scripting, and eventually the editor.

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.