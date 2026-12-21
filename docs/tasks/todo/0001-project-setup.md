# 0001. Project setup and scene

## Goal
Create the Rust/Bevy project and an empty scene to build on: the ground, the castle and the camera.

## Context
[Vision: Look](../../gdd/vision.md#look). CI already expects a Cargo workspace.

## Scope
### Project
- [ ] Cargo workspace with a Bevy game crate, and a committed `Cargo.lock`
- [ ] Build passes `cargo fmt`, `cargo clippy -D warnings` and `cargo test`

### Scene
- [ ] Flat ground plane
- [ ] Castle as a cylinder in the center
- [ ] Orthographic camera looking down at an angle, with the whole castle and its surroundings in view
- [ ] Basic lighting

## Out of scope
- Units, gameplay and UI.

## Acceptance criteria
- [ ] `cargo run` opens a window showing the ground and the castle.
- [ ] The CI commands pass locally.
