//! Six death knights and four skeleton archers defend the castle against the waves, to watch
//! them fight by eye before they can be bought.
//!
//! Run with `cargo run --example skirmish`.

use bevy::prelude::*;
use castle_defenders::{
    GamePlugin, GameState,
    death_knights::{death_knight, gate_position},
    game_over::clear_last_run,
    skeleton_archers::skeleton_archer,
    tiers::{StartingTier, Tier},
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GamePlugin)
        .insert_resource(StartingTier(Tier::Castle))
        .add_systems(
            OnEnter(GameState::Playing),
            spawn_defenders.after(clear_last_run),
        )
        .run();
}

fn spawn_defenders(mut commands: Commands, starting: Res<StartingTier>) {
    let tier = starting.0.definition();
    for i in 0..6 {
        commands.spawn(death_knight(gate_position(i, tier)));
    }
    for i in 0..4 {
        let angle = i as f32 / 4.0 * std::f32::consts::TAU;
        let direction = if i % 2 == 0 { 1.0 } else { -1.0 };
        commands.spawn(skeleton_archer(angle, direction, tier));
    }
}
