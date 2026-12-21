//! Six knights and four archers defend the castle against the waves, to watch them fight
//! by eye before they can be bought.
//!
//! Run with `cargo run --example skirmish`.

use bevy::prelude::*;
use castle_defenders::{
    GamePlugin, GameState,
    archers::archer,
    game_over::clear_last_run,
    knights::{gate_position, knight},
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GamePlugin)
        .add_systems(
            OnEnter(GameState::Playing),
            spawn_defenders.after(clear_last_run),
        )
        .run();
}

fn spawn_defenders(mut commands: Commands) {
    for i in 0..6 {
        commands.spawn(knight(gate_position(i)));
    }
    for i in 0..4 {
        let angle = i as f32 / 4.0 * std::f32::consts::TAU;
        let direction = if i % 2 == 0 { 1.0 } else { -1.0 };
        commands.spawn(archer(angle, direction));
    }
}
