# 0001. Project setup and scene

## Goal
Create the Rust/Bevy project and an empty scene to build on: the ground, the castle and the camera.

## Context
[Vision: Look](../../gdd/vision.md#look). CI already expects a Cargo workspace.

## Scope
### Project
- [x] Cargo workspace with a Bevy game crate, and a committed `Cargo.lock`
- [x] Build passes `cargo fmt`, `cargo clippy -D warnings` and `cargo test`

### Scene
- [x] Flat ground plane
- [x] Castle as a cylinder in the center
- [x] Orthographic camera looking down at an angle, with the whole castle and its surroundings in view
- [x] Basic lighting

## Out of scope
- Units, gameplay and UI.

## Acceptance criteria
- [x] `cargo run` opens a window showing the ground and the castle.
- [x] The CI commands pass locally.
