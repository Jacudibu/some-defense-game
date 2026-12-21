//! Six knights defend the castle against the waves, to watch knights, collisions,
//! knockback, recovery and hit flashes by eye before knights can be bought.
//!
//! Run with `cargo run --example skirmish`.

use bevy::prelude::*;
use castle_defenders::{
    GamePlugin, GameState,
    game_over::clear_last_run,
    knights::{gate_position, knight},
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GamePlugin)
        .add_systems(
            OnEnter(GameState::Playing),
            spawn_knights.after(clear_last_run),
        )
        .run();
}

fn spawn_knights(mut commands: Commands) {
    for i in 0..6 {
        commands.spawn(knight(gate_position(i)));
    }
}
