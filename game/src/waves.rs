//! Waves of monsters that get harder over time (see `docs/gdd/vision.md`).
//!
//! A new wave starts every [`WAVE_INTERVAL`], whether or not the last one is defeated.
//! Each wave's monsters appear one after another over [`SPAWN_DURATION`], at random points
//! on a circle around the castle, outside of what the camera shows.

use std::time::Duration;

use bevy::prelude::*;
use rand::RngExt;

use crate::{GameState, GameSystems, configure_game_systems, monsters::monster, random::GameRng};

/// Time from the start of one wave to the start of the next.
pub const WAVE_INTERVAL: Duration = Duration::from_secs(20);
/// Time over which a wave's monsters appear.
pub const SPAWN_DURATION: Duration = Duration::from_secs(5);
/// Distance from the castle at which monsters appear. It's beyond the edge of the view,
/// but still on the ground.
pub const SPAWN_DISTANCE: f32 = 35.0;

/// How many monsters wave `wave` brings. Waves start at 1.
///
/// The first waves are small, so the player has time to collect gold and buy defenders.
/// The quadratic part makes later waves grow faster and faster.
pub fn monsters_in_wave(wave: u32) -> u32 {
    2 + wave + wave * wave / 4
}

/// Progress through the waves.
#[derive(Resource, Debug)]
pub struct Waves {
    /// The current wave, starting at 1. It's 0 before the first wave starts.
    pub number: u32,
    next_wave: Timer,
    /// Monsters of the current waves that haven't appeared yet.
    to_spawn: u32,
    spawn_timer: Timer,
}

impl Default for Waves {
    fn default() -> Self {
        Self {
            number: 0,
            next_wave: Timer::new(WAVE_INTERVAL, TimerMode::Repeating),
            to_spawn: 0,
            spawn_timer: Timer::new(Duration::MAX, TimerMode::Repeating),
        }
    }
}

impl Waves {
    fn start_next_wave(&mut self) {
        self.number += 1;
        self.to_spawn += monsters_in_wave(self.number);
        self.spawn_timer = Timer::new(SPAWN_DURATION / self.to_spawn, TimerMode::Repeating);
    }
}

/// Marks the on-screen text showing the wave number.
#[derive(Component)]
pub struct WaveText;

pub struct WavesPlugin;

impl Plugin for WavesPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.init_resource::<Waves>()
            .add_systems(Startup, spawn_wave_text)
            .add_systems(OnEnter(GameState::Playing), reset_waves)
            .add_systems(
                Update,
                (
                    (advance_waves, spawn_monsters)
                        .chain()
                        .in_set(GameSystems::Spawn),
                    update_wave_text.after(GameSystems::Spawn),
                ),
            );
    }
}

/// Starts over from the first wave at the start of every run.
fn reset_waves(mut waves: ResMut<Waves>) {
    *waves = Waves::default();
}

fn advance_waves(time: Res<Time>, mut waves: ResMut<Waves>) {
    let wave_due = waves.next_wave.tick(time.delta()).just_finished();
    if waves.number == 0 || wave_due {
        waves.start_next_wave();
    }
}

fn spawn_monsters(
    mut commands: Commands,
    time: Res<Time>,
    mut waves: ResMut<Waves>,
    mut rng: ResMut<GameRng>,
) {
    if waves.to_spawn == 0 {
        return;
    }
    waves.spawn_timer.tick(time.delta());
    let count = waves
        .spawn_timer
        .times_finished_this_tick()
        .min(waves.to_spawn);
    for _ in 0..count {
        let angle = rng.random_range(0.0..std::f32::consts::TAU);
        let position = Vec3::new(angle.cos(), 0.0, angle.sin()) * SPAWN_DISTANCE;
        commands.spawn(monster(position));
    }
    waves.to_spawn -= count;
}

fn spawn_wave_text(mut commands: Commands) {
    commands.spawn((
        Name::new("Wave text"),
        WaveText,
        Text::new(""),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
    ));
}

fn update_wave_text(waves: Res<Waves>, mut texts: Query<&mut Text, With<WaveText>>) {
    if !waves.is_changed() {
        return;
    }
    for mut text in &mut texts {
        text.0 = format!("Wave {}", waves.number);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monsters::Monster;
    use bevy::time::TimeUpdateStrategy;

    const FRAME: Duration = Duration::from_millis(100);

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(7))
            .add_plugins((MinimalPlugins, WavesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
        app
    }

    /// Runs the app for about `duration` of game time.
    fn run_for(app: &mut App, duration: Duration) {
        for _ in 0..duration.div_duration_f32(FRAME).ceil() as u32 {
            app.update();
        }
    }

    fn monster_positions(app: &mut App) -> Vec<Vec3> {
        app.world_mut()
            .query_filtered::<&Transform, With<Monster>>()
            .iter(app.world())
            .map(|transform| transform.translation)
            .collect()
    }

    #[test]
    fn the_first_waves_are_small() {
        assert_eq!(monsters_in_wave(1), 3);
        assert_eq!(monsters_in_wave(2), 5);
        assert_eq!(monsters_in_wave(3), 7);
    }

    #[test]
    fn waves_get_bigger() {
        for wave in 1..20 {
            assert!(monsters_in_wave(wave + 1) > monsters_in_wave(wave));
        }
    }

    #[test]
    fn the_first_wave_spawns_its_monsters_outside_the_view() {
        let mut app = app();

        run_for(&mut app, SPAWN_DURATION + Duration::from_secs(1));

        assert_eq!(app.world().resource::<Waves>().number, 1);
        let positions = monster_positions(&mut app);
        assert_eq!(positions.len(), monsters_in_wave(1) as usize);
        for position in positions {
            assert!((position.length() - SPAWN_DISTANCE).abs() < 1e-3);
            assert_eq!(position.y, 0.0);
        }
    }

    #[test]
    fn monsters_appear_gradually() {
        let mut app = app();

        run_for(&mut app, SPAWN_DURATION / 2);

        let count = monster_positions(&mut app).len() as u32;
        assert!(count > 0 && count < monsters_in_wave(1), "{count}");
    }

    #[test]
    fn the_next_wave_starts_after_the_interval() {
        let mut app = app();

        run_for(
            &mut app,
            WAVE_INTERVAL + SPAWN_DURATION + Duration::from_secs(1),
        );

        assert_eq!(app.world().resource::<Waves>().number, 2);
        assert_eq!(
            monster_positions(&mut app).len() as u32,
            monsters_in_wave(1) + monsters_in_wave(2)
        );
    }

    #[test]
    fn the_wave_number_is_shown_on_screen() {
        let mut app = app();

        app.update();

        let text = app
            .world_mut()
            .query_filtered::<&Text, With<WaveText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert_eq!(text, "Wave 1");
    }
}
