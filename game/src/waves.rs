//! Waves of monsters that get harder over time (see `docs/gdd/vision.md`).
//!
//! A new wave starts every [`WAVE_INTERVAL`], whether or not the last one is defeated. Only
//! after a wave with a boss, there's a longer [`BOSS_BREAK`].
//! Each wave's monsters appear one after another over [`SPAWN_DURATION`], at random points
//! on a circle around everything the camera shows, so a wave closes in from all sides at once.
//! The first few waves appear closer, right at the edges of the view, so a run starts quickly.
//!
//! Each wave is one [group](crate::wave_groups) of attackers that belong together, and tougher
//! kinds only join in later waves. When a kind arrives depends on when the castle reached the
//! tier that annoys it. Bosses arrive once, together with their wave.

use std::time::Duration;

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    GameState, GameSystems, configure_game_systems,
    monster_kinds::MonsterKind,
    monsters::monster,
    random::GameRng,
    scene::{MainCamera, Zoom, upcoming_ground_half_size},
    tiers::{CurrentTier, Tier},
    wave_groups::{GROUPS, SLIMES_ONLY, WaveGroup},
};

/// Time from the start of one wave to the start of the next.
pub const WAVE_INTERVAL: Duration = Duration::from_secs(20);
/// Time from the start of a wave with a boss to the start of the next. Bosses are slow, so
/// this leaves some time to fight them after they arrive.
pub const BOSS_BREAK: Duration = Duration::from_secs(60);
/// Time over which a wave's monsters appear.
pub const SPAWN_DURATION: Duration = Duration::from_secs(5);
/// The farthest from the castle that monsters appear. It's beyond the edge of any view, but
/// still on the ground. Monsters appear this far away when the view is unknown, such as in
/// tests without a camera.
pub const SPAWN_DISTANCE: f32 = 75.0;
/// How far beyond the edge of the view monsters appear, so that not even the top of their
/// sprite shows when they do. Monsters taller than this appear farther away.
pub const SPAWN_MARGIN: f32 = 2.0;

/// The first wave that appears on a full circle around the view.
pub const FIRST_ROUND_WAVE: u32 = 5;

/// How far from the castle a monster with the given `height` appears in `direction`, always
/// just out of view.
///
/// The first wave appears right at the edges of the view, so it arrives soon. Until
/// [`FIRST_ROUND_WAVE`], waves get closer and closer to a circle around the view's corners.
pub fn spawn_distance(
    wave: u32,
    direction: Vec3,
    visible_half_size: Option<Vec2>,
    height: f32,
) -> f32 {
    let Some(half_size) = visible_half_size else {
        return SPAWN_DISTANCE;
    };
    // Where the direction leaves the view: through a side, or the top or bottom.
    let to_side = half_size.x / direction.x.abs();
    let to_top_or_bottom = half_size.y / direction.z.abs();
    let to_edge = to_side.min(to_top_or_bottom);
    let roundness = wave.saturating_sub(1) as f32 / (FIRST_ROUND_WAVE - 1) as f32;
    let distance = to_edge.lerp(half_size.length(), roundness.min(1.0));
    (distance + SPAWN_MARGIN.max(height)).min(SPAWN_DISTANCE)
}

/// How many monsters wave `wave` brings, before its group's size is taken into account. Waves
/// start at 1.
///
/// The first waves are small, so the player has time to collect souls and buy defenders.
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
    /// Bosses that haven't appeared yet.
    bosses: Vec<MonsterKind>,
    /// What the current wave is made of.
    pub group: &'static WaveGroup,
    /// For each tier the castle has reached, which wave was the current one back then.
    reached: Vec<u32>,
}

impl Default for Waves {
    fn default() -> Self {
        Self {
            number: 0,
            next_wave: Timer::new(WAVE_INTERVAL, TimerMode::Repeating),
            to_spawn: 0,
            spawn_timer: Timer::new(Duration::MAX, TimerMode::Repeating),
            bosses: Vec::new(),
            group: &SLIMES_ONLY,
            reached: Vec::new(),
        }
    }
}

impl Waves {
    /// Remembers that the castle has reached `tier`, and all tiers before it.
    fn reach(&mut self, tier: Tier) {
        let tiers = Tier::ALL.iter().filter(|other| **other <= tier).count();
        while self.reached.len() < tiers {
            self.reached.push(self.number);
        }
    }

    /// The first wave that `kind` appears in, or `None` if the castle isn't big enough to annoy
    /// it yet.
    pub fn arrival(&self, kind: MonsterKind) -> Option<u32> {
        let definition = kind.definition();
        let tier = Tier::ALL
            .iter()
            .position(|tier| *tier == definition.annoyed_by)?;
        Some(self.reached.get(tier)? + definition.first_wave)
    }

    /// Whether `kind` can appear in the current wave.
    fn has_arrived(&self, kind: MonsterKind) -> bool {
        self.arrival(kind).is_some_and(|wave| wave <= self.number)
    }

    /// The kinds that appear for the first time in wave `wave`.
    pub fn debuts(&self, wave: u32) -> impl Iterator<Item = MonsterKind> {
        MonsterKind::ALL
            .into_iter()
            .filter(move |kind| self.arrival(*kind) == Some(wave))
    }

    /// The bosses that arrive together with wave `wave`.
    pub fn bosses(&self, wave: u32) -> impl Iterator<Item = MonsterKind> {
        self.debuts(wave).filter(|kind| kind.definition().boss)
    }

    /// Time from the start of wave `wave` to the start of the next.
    fn time_after(&self, wave: u32) -> Duration {
        if self.bosses(wave).next().is_some() {
            BOSS_BREAK
        } else {
            WAVE_INTERVAL
        }
    }

    /// Time until the wave that is `ahead` waves after the current one starts. 1 is the next
    /// wave.
    pub fn time_until(&self, ahead: u32) -> Duration {
        let between: Duration = (1..ahead)
            .map(|ahead| self.time_after(self.number + ahead))
            .sum();
        self.next_wave.remaining() + between
    }

    /// A random group for the current wave. If somebody appears for the first time, it's one
    /// that they're in, and a boss brings a group that fits.
    fn random_group(&self, rng: &mut GameRng) -> &'static WaveGroup {
        let mut groups: Vec<&'static WaveGroup> = GROUPS
            .iter()
            .copied()
            .filter(|group| self.has_arrived(group.members[0].0))
            .collect();
        for debut in self.debuts(self.number) {
            let somebody = debut.definition().arrives_with.unwrap_or(debut);
            if groups.iter().any(|group| group.contains(somebody)) {
                groups.retain(|group| group.contains(somebody));
            }
        }
        if groups.is_empty() {
            return &SLIMES_ONLY;
        }
        groups[rng.random_range(0..groups.len())]
    }

    fn start_next_wave(&mut self, rng: &mut GameRng) {
        self.number += 1;
        self.group = self.random_group(rng);
        self.next_wave.set_duration(self.time_after(self.number));
        let size = monsters_in_wave(self.number) as f32 * self.group.size;
        self.to_spawn += (size.round() as u32).max(1);
        let bosses: Vec<_> = self.bosses(self.number).collect();
        self.bosses.extend(bosses);
        self.spawn_timer = Timer::new(SPAWN_DURATION / self.to_spawn, TimerMode::Repeating);
    }

    /// The state in wave `number`, after the castle reached each tier in the given waves.
    #[cfg(test)]
    pub fn at(number: u32, reached: &[u32]) -> Self {
        Self {
            number,
            reached: reached.to_vec(),
            ..default()
        }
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

fn advance_waves(
    time: Res<Time>,
    mut waves: ResMut<Waves>,
    tier: Res<CurrentTier>,
    mut rng: ResMut<GameRng>,
) {
    waves.reach(tier.0);
    let wave_due = waves.next_wave.tick(time.delta()).just_finished();
    if waves.number == 0 || wave_due {
        waves.start_next_wave(&mut rng);
    }
}

fn spawn_monsters(
    mut commands: Commands,
    time: Res<Time>,
    mut waves: ResMut<Waves>,
    mut rng: ResMut<GameRng>,
    camera: Query<(&Projection, &Zoom), With<MainCamera>>,
    tier: Res<CurrentTier>,
) {
    if waves.to_spawn == 0 && waves.bosses.is_empty() {
        return;
    }
    // While the camera zooms out, monsters already appear outside of the bigger view.
    let view_height = tier.definition().view_height;
    let visible = camera
        .single()
        .ok()
        .and_then(|(projection, zoom)| upcoming_ground_half_size(projection, *zoom, view_height));
    waves.spawn_timer.tick(time.delta());
    let count = waves
        .spawn_timer
        .times_finished_this_tick()
        .min(waves.to_spawn);
    let mut kinds: Vec<MonsterKind> = std::mem::take(&mut waves.bosses);
    kinds.extend((0..count).map(|_| {
        waves
            .group
            .random_member(|kind| waves.has_arrived(kind), &mut rng)
    }));
    for kind in kinds {
        let angle = rng.random_range(0.0..std::f32::consts::TAU);
        let direction = Vec3::new(angle.cos(), 0.0, angle.sin());
        let position =
            direction * spawn_distance(waves.number, direction, visible, kind.definition().height);
        commands.spawn(monster(kind, position));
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
    use crate::scene::{GROUND_SIZE, visible_ground_half_size};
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
    fn later_waves_appear_on_a_circle_around_the_view() {
        // The corners of this view are 25 away.
        let visible = Some(Vec2::new(20.0, 15.0));
        let diagonal = Vec3::new(1.0, 0.0, 1.0).normalize();
        for direction in [Vec3::X, Vec3::NEG_Z, diagonal] {
            for wave in [FIRST_ROUND_WAVE, 30] {
                let distance = |view, height| spawn_distance(wave, direction, view, height);
                assert_eq!(distance(visible, 1.0), 25.0 + SPAWN_MARGIN);
                assert_eq!(distance(visible, 5.0), 30.0, "tall monsters");
                let huge = Some(Vec2::splat(80.0));
                assert_eq!(distance(huge, 1.0), SPAWN_DISTANCE, "there's a limit");
                assert_eq!(distance(None, 1.0), SPAWN_DISTANCE, "no camera");
            }
        }
    }

    #[test]
    fn the_first_waves_appear_closer() {
        let visible = Some(Vec2::new(20.0, 15.0));
        let distance = |wave, direction| spawn_distance(wave, direction, visible, 1.0);
        assert_eq!(distance(1, Vec3::X), 20.0 + SPAWN_MARGIN);
        assert_eq!(distance(1, Vec3::NEG_Z), 15.0 + SPAWN_MARGIN);
        for wave in 1..FIRST_ROUND_WAVE {
            assert!(distance(wave + 1, Vec3::Z) > distance(wave, Vec3::Z));
        }
    }

    #[test]
    fn an_unmeasured_view_is_unknown() {
        let projection = Projection::from(OrthographicProjection::default_3d());
        assert_eq!(visible_ground_half_size(&projection), None);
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

    #[test]
    fn the_slime_king_arrives_once_in_his_wave() {
        let mut app = app();
        let kings = |app: &mut App| {
            app.world_mut()
                .query::<&MonsterKind>()
                .iter(app.world())
                .filter(|kind| **kind == MonsterKind::SlimeKing)
                .count()
        };
        let wave = MonsterKind::SlimeKing.definition().first_wave;

        run_for(&mut app, WAVE_INTERVAL * (wave - 1) - FRAME * 2);
        assert_eq!(app.world().resource::<Waves>().number, wave - 1);
        assert_eq!(kings(&mut app), 0);

        // The next wave gives everyone time to deal with him.
        run_for(&mut app, BOSS_BREAK - Duration::from_secs(1));
        assert_eq!(app.world().resource::<Waves>().number, wave);
        assert_eq!(kings(&mut app), 1);

        run_for(&mut app, Duration::from_secs(2));
        assert_eq!(app.world().resource::<Waves>().number, wave + 1);
        run_for(&mut app, WAVE_INTERVAL);
        assert_eq!(app.world().resource::<Waves>().number, wave + 2);
        assert_eq!(kings(&mut app), 1);
    }

    #[test]
    fn monsters_appear_outside_the_view_but_on_the_ground_in_every_tier() {
        for tier in Tier::ALL {
            // From a portrait window to an ultrawide one.
            for aspect_ratio in [0.9, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0] {
                let height = tier.definition().view_height;
                let height = height.max(height * 4.0 / 3.0 / aspect_ratio);
                let size = Vec2::new(height * aspect_ratio, height);
                let projection = Projection::from(OrthographicProjection {
                    area: Rect::from_center_size(Vec2::ZERO, size),
                    ..OrthographicProjection::default_3d()
                });
                let half_size = visible_ground_half_size(&projection).unwrap();
                assert!(half_size.max_element() < GROUND_SIZE / 2.0);
                for (step, wave) in (0..72).flat_map(|step| [(step, 1), (step, 3), (step, 5)]) {
                    let angle = step as f32 / 72.0 * std::f32::consts::TAU;
                    let direction = Vec3::new(angle.cos(), 0.0, angle.sin());
                    let position =
                        direction * spawn_distance(wave, direction, Some(half_size), 1.2);
                    assert!(
                        position.x.abs() > half_size.x || position.z.abs() > half_size.y,
                        "{tier:?} at {aspect_ratio}: {position} is visible"
                    );
                    assert!(position.abs().max_element() < GROUND_SIZE / 2.0);
                }
            }
        }
    }

    #[test]
    fn tougher_slimes_join_in_later_waves() {
        let arrived = |wave| {
            let waves = Waves::at(wave, &[0]);
            MonsterKind::ALL
                .into_iter()
                .filter(|kind| !kind.definition().boss && waves.has_arrived(*kind))
                .collect::<Vec<_>>()
        };
        let slimes = [
            MonsterKind::GreenSlime,
            MonsterKind::RedSlime,
            MonsterKind::BlueSlime,
        ];
        assert_eq!(arrived(1), slimes[..1]);
        assert_eq!(arrived(2), slimes[..1]);
        assert_eq!(arrived(3), slimes[..2]);
        assert_eq!(arrived(6), slimes);
        assert_eq!(arrived(100), slimes, "nobody else without a bigger castle");
        let bosses: Vec<_> = Waves::at(1, &[0]).bosses(8).collect();
        assert_eq!(bosses, [MonsterKind::SlimeKing]);
    }

    #[test]
    fn tiers_count_from_when_they_were_reached() {
        let mut app = app();
        app.update();
        let reached = |app: &App| app.world().resource::<Waves>().reached.clone();
        assert_eq!(reached(&app), [0]);

        run_for(&mut app, WAVE_INTERVAL * 3);
        app.insert_resource(CurrentTier(Tier::FortifiedCircle));
        app.update();
        let number = app.world().resource::<Waves>().number;
        assert!(number > 1);
        assert_eq!(reached(&app), [0, number]);

        app.insert_resource(CurrentTier(Tier::RitualCircle));
        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }
        assert_eq!(reached(&app), [0], "a new run starts over");
    }

    #[test]
    fn starting_in_a_later_tier_counts_as_reaching_all_before_it() {
        let mut app = app();
        app.insert_resource(crate::tiers::StartingTier(Tier::Castle));
        app.update();
        assert_eq!(app.world().resource::<Waves>().reached, [0; 4]);
    }

    #[test]
    fn villagers_only_come_after_the_fence() {
        // The fence was built in wave 11, and the wave after that announces it.
        for (number, arrived) in [(12, false), (13, true), (14, true)] {
            let waves = Waves::at(number, &[0, 11]);
            assert_eq!(waves.has_arrived(MonsterKind::Villager), arrived);
        }
        assert_eq!(Waves::at(100, &[0]).arrival(MonsterKind::Villager), None);

        let mut rng = GameRng::seeded(2);
        for _ in 0..50 {
            let first = Waves::at(13, &[0, 11]).random_group(&mut rng);
            assert!(first.contains(MonsterKind::Villager), "their first wave");
            let without_fence = Waves::at(13, &[0]).random_group(&mut rng);
            assert_eq!(without_fence, &SLIMES_ONLY);
        }
    }

    #[test]
    fn dogs_come_two_waves_after_the_first_villagers() {
        let arrival = |kind| Waves::at(30, &[0, 11]).arrival(kind);
        assert_eq!(arrival(MonsterKind::Villager), Some(13));
        assert_eq!(arrival(MonsterKind::StrayDog), Some(15));
        let mut rng = GameRng::seeded(2);
        for _ in 0..50 {
            let before = Waves::at(14, &[0, 11]).random_group(&mut rng);
            assert!(!before.contains(MonsterKind::StrayDog));
            let first = Waves::at(15, &[0, 11]).random_group(&mut rng);
            assert!(first.contains(MonsterKind::StrayDog));
        }
    }

    #[test]
    fn the_mayor_arrives_once_eight_waves_after_the_fence() {
        let mayor = MonsterKind::AngryMayor;
        for fence in [8, 11, 20] {
            let waves = Waves::at(fence + 5, &[0, fence]);
            let arrivals: Vec<u32> = (1..100)
                .filter(|wave| waves.bosses(*wave).any(|boss| boss == mayor))
                .collect();
            assert_eq!(arrivals, [fence + 8]);

            let mut rng = GameRng::seeded(4);
            for _ in 0..50 {
                let group = Waves::at(fence + 8, &[0, fence]).random_group(&mut rng);
                assert!(group.contains(MonsterKind::Villager));
            }
        }
        assert_eq!(Waves::at(50, &[0]).arrival(mayor), None);
    }
}
