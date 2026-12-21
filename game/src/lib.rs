//! Castle Defenders: defend a castle in the middle of a plain against swarms of monsters.
//!
//! See `docs/gdd/` for the game design and `docs/adr/` for technical decisions.

use bevy::{prelude::*, state::app::StatesPlugin};

pub mod billboard;
pub mod castle;
pub mod collision;
pub mod combat;
pub mod game_over;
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
            castle::CastlePlugin,
            game_over::GameOverPlugin,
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

/// Whether a run is going on or the castle has fallen.
#[derive(States, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Playing,
    /// The castle has fallen. The game is frozen and shows the game over screen.
    GameOver,
}

/// Marks entities that belong to a single run, such as monsters. They're removed when a new
/// run starts.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct RunScoped;

/// Sets up [`GameState`] and orders the [`GameSystems`] sets, which only run while
/// [`GameState::Playing`]. Every plugin that uses them calls this, so plugins also work on
/// their own, such as in tests.
pub(crate) fn configure_game_systems(app: &mut App) {
    if !app.is_plugin_added::<StatesPlugin>() {
        app.add_plugins(StatesPlugin);
    }
    app.init_state::<GameState>();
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
            .chain()
            .run_if(in_state(GameState::Playing)),
    );
}
