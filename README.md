# Castle Defenders

> Working title. A game we're brainstorming and designing in the open, built with Rust and [Bevy](https://bevyengine.org/).

## The game

A castle stands in the middle of a plain, and monsters swarm toward it from all sides, wave after wave. You fight them yourself, collect the souls they leave behind, and spend them on defenders and upgrades. The run ends when the castle falls.

| Input | Action |
|---|---|
| WASD | Move your character. Touching a monster hits it, touching a soul collects it. |
| 1, 2, 3, 4 or the shop buttons | Buy a ghoul, a skeleton archer, a ghost or a death knight |
| Shop buttons | Buy upgrades |
| R or Enter | Start a new run after the castle falls |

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

New work starts as a task in [`docs/tasks/`](docs/tasks/README.md), which links back to the relevant GDD and ADR entries. Sprites and sounds the game still needs are listed in [`MISSING_ASSETS.md`](MISSING_ASSETS.md).

## License

Licensed under the [GNU General Public License v3.0](LICENSE.md).
