# Castle Defenders

> Working title. A game we're brainstorming and designing in the open, built with Rust and [Bevy](https://bevyengine.org/).

## Status

🎮 **Milestone 1: First playable** is done: fight, collect gold, buy knights and archers, and hold out as long as you can. **Milestone 2: Upgrades and automation** is next. See [`docs/tasks/`](docs/tasks/README.md).

## Documentation

All design work and decisions are in [`docs/`](docs/README.md):

| Folder | What goes there |
|---|---|
| [`docs/gdd/`](docs/gdd/README.md) | **Game Design Documents**: *what* the game is. Vision, mechanics, content, feel. These change as the design changes. |
| [`docs/adr/`](docs/adr/README.md) | **Architecture Decision Records**: *why* we made a technical or process decision. Never rewritten after acceptance, only superseded by a newer ADR. |
| [`docs/tasks/`](docs/tasks/README.md) | **Tasks**: milestones and the work items that implement them. |

## Building

Run the game with `cargo run`. CI runs:

```sh
cargo fmt --all --check
cargo clippy --no-deps --all-targets --locked -- -D warnings
cargo test --workspace --locked -- --include-ignored
```

On Linux, Bevy needs these system libraries: `pkg-config libwayland-dev libxkbcommon-dev libasound2-dev libudev-dev`.

## Contributing

New work starts as a task in [`docs/tasks/`](docs/tasks/README.md), which links back to the relevant GDD and ADR entries.

## License

Licensed under the [GNU General Public License v3.0](LICENSE.md).
