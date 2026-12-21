//! Castle Defenders: defend a castle in the middle of a plain against swarms of monsters.
//!
//! See `docs/gdd/` for the game design and `docs/adr/` for technical decisions.

use bevy::prelude::*;

pub mod billboard;
pub mod collision;
pub mod combat;
pub mod monsters;
pub mod movement;
pub mod random;
pub mod scene;
pub mod waves;

/// Adds all of the game's systems. `main` combines it with Bevy's `DefaultPlugins`.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            scene::ScenePlugin,
            movement::MovementPlugin,
            billboard::BillboardPlugin,
            collision::CollisionPlugin,
            combat::CombatPlugin,
            random::RandomPlugin,
            monsters::MonstersPlugin,
            waves::WavesPlugin,
        ));
    }
}

/// The order of the game's systems within each frame, in [`Update`].
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameSystems {
    /// New units appear.
    Spawn,
    /// Units decide where to go by setting their velocity.
    Steer,
    /// Units move: walking, knockback, and timers that free them up again.
    Move,
    /// Overlapping colliders are found and reported as messages.
    DetectCollisions,
    /// Collisions are turned into damage, knockback and recovery.
    ResolveCollisions,
    /// Visual feedback for what happened this frame, such as hit flashes.
    Feedback,
}

/// Orders the [`GameSystems`] sets. Every plugin that uses them calls this, so plugins
/// also work on their own, such as in tests.
pub(crate) fn configure_game_systems(app: &mut App) {
    app.configure_sets(
        Update,
        (
            GameSystems::Spawn,
            GameSystems::Steer,
            GameSystems::Move,
            GameSystems::DetectCollisions,
            GameSystems::ResolveCollisions,
            GameSystems::Feedback,
        )
            .chain(),
    );
}
