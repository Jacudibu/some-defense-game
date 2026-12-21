//! Castle Defenders: defend a castle in the middle of a plain against swarms of monsters.
//!
//! See `docs/gdd/` for the game design and `docs/adr/` for technical decisions.

use bevy::prelude::*;

pub mod billboard;
pub mod movement;
pub mod scene;

/// Adds all of the game's systems. `main` combines it with Bevy's `DefaultPlugins`.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            scene::ScenePlugin,
            movement::MovementPlugin,
            billboard::BillboardPlugin,
        ));
    }
}
