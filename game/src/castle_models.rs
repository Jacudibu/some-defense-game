//! What the castle looks like in each tier (see `docs/gdd/progression.md`), built from
//! simple shapes until there are proper models.
//!
//! The model is a child of the castle and has all its shapes as children, so it can shake
//! without moving the castle itself. It flashes and shakes when the castle is hit, glows when
//! souls arrive, and its candles go out one by one as the castle loses health.

use std::{f32::consts::TAU, time::Duration};

use bevy::prelude::*;

use crate::{
    GameSystems,
    castle::{Castle, CastleHealth},
    configure_game_systems,
    souls::SoulArrived,
    tiers::{CASTLE, CurrentTier, FORTIFIED_CIRCLE, RITUAL_CIRCLE, TOWER, Tier},
};

/// How long the castle shakes after a hit.
const HIT_DURATION: Duration = Duration::from_millis(300);
/// How long the castle flashes white after a hit, within [`HIT_DURATION`].
const FLASH_DURATION: Duration = Duration::from_millis(100);
/// How far the castle moves while shaking, in world units, at the start of the shake.
const SHAKE_AMPLITUDE: f32 = 0.15;
/// How fast the castle shakes, in radians per second.
const SHAKE_SPEED: f32 = 60.0;

/// How much brighter each arriving soul makes the castle glow. The glow goes from 0 to 1.
const GLOW_PER_SOUL: f32 = 0.2;
/// How fast the glow dims, per second.
const GLOW_FADE: f32 = 1.2;
/// The light added to the castle at full glow.
const GLOW_COLOR: LinearRgba = LinearRgba::rgb(0.10, 0.45, 0.40);

/// How many candles burn around the ritual circle at full health.
pub const CANDLE_COUNT: usize = 10;
/// The star in the middle of the circle has this many points.
const STAR_POINTS: usize = 5;
const STANDING_STONES: usize = 7;
const STAKES: usize = 48;
/// The palisade has a gap for each gate, this wide in radians.
const GATE_GAP: f32 = 0.35;
/// The scorched ground and the chalk lie this high above the ground, below any shadows.
const SCORCHED_HEIGHT: f32 = 0.006;
const CHALK_HEIGHT: f32 = 0.012;
const CHALK_WIDTH: f32 = 0.12;

/// The visible castle, which all its shapes are children of.
#[derive(Component)]
#[require(Transform, Visibility)]
pub struct CastleModel;

/// One of the model's shapes, and the material it has when it isn't flashing.
#[derive(Component)]
struct CastlePart(Handle<StandardMaterial>);

/// A candle's flame. Candle number 0 is the last one to go out.
#[derive(Component, Debug, Clone, Copy)]
#[require(Visibility)]
pub struct Flame(pub usize);

/// The castle was just hit and is flashing and shaking.
#[derive(Component, Debug, Clone)]
pub struct CastleHit(Timer);

impl Default for CastleHit {
    fn default() -> Self {
        Self(Timer::new(HIT_DURATION, TimerMode::Once))
    }
}

/// How brightly the castle glows from the souls that just arrived, from 0 to 1.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct CastleGlow(pub f32);

#[derive(Resource)]
struct CastleMaterials {
    scorched: Handle<StandardMaterial>,
    chalk: Handle<StandardMaterial>,
    wax: Handle<StandardMaterial>,
    bone: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    flame: Handle<StandardMaterial>,
    /// Everything shows this while the castle flashes.
    flash: Handle<StandardMaterial>,
}

impl CastleMaterials {
    /// The materials that glow when souls arrive.
    fn glowing(&self) -> [&Handle<StandardMaterial>; 5] {
        [
            &self.scorched,
            &self.chalk,
            &self.wax,
            &self.bone,
            &self.stone,
        ]
    }
}

pub struct CastleModelsPlugin;

impl Plugin for CastleModelsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<SoulArrived>()
            .add_systems(Startup, create_materials)
            .add_systems(
                Update,
                // Outside of the game's system sets, so that the last hit's flash and shake
                // still finish on the game over screen.
                (
                    build_model.run_if(resource_changed::<CurrentTier>),
                    show_castle_hits,
                    light_candles,
                    glow_with_souls,
                )
                    .chain()
                    .after(GameSystems::ResolveCollisions),
            );
    }
}

fn create_materials(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut unlit = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            ..default()
        })
    };
    let flame = unlit(Color::srgb(1.0, 0.75, 0.25));
    let flash = unlit(Color::WHITE);
    commands.insert_resource(CastleMaterials {
        scorched: materials.add(Color::srgb(0.24, 0.22, 0.20)),
        chalk: materials.add(Color::srgb(0.88, 0.86, 0.82)),
        wax: materials.add(Color::srgb(0.70, 0.16, 0.16)),
        bone: materials.add(Color::srgb(0.86, 0.82, 0.70)),
        stone: materials.add(Color::srgb(0.55, 0.52, 0.50)),
        flame,
        flash,
    });
}

/// A point on a circle around the center, at height `y`. Angle 0 faces the camera.
fn around(angle: f32, radius: f32, y: f32) -> Vec3 {
    Vec3::new(angle.sin() * radius, y, angle.cos() * radius)
}

/// Lays flat shapes, which face +Z, on the ground at height `y`.
fn lying(y: f32) -> Transform {
    Transform::from_xyz(0.0, y, 0.0)
        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
}

/// Adds shapes to a model that's being built.
struct Builder<'a, 'w> {
    model: &'a mut ChildSpawnerCommands<'w>,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a CastleMaterials,
}

impl Builder<'_, '_> {
    fn part(&mut self, mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, at: Transform) {
        self.model.spawn((
            CastlePart(material.clone()),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            at,
        ));
    }

    /// Chalk lines on scorched ground, with candles around them and a few skulls.
    fn ritual_circle(&mut self) {
        let CastleMaterials {
            scorched,
            chalk,
            wax,
            bone,
            flame,
            ..
        } = self.materials;
        let radius = RITUAL_CIRCLE.radius;

        let ground = self.meshes.add(Circle::new(radius));
        self.part(&ground, scorched, lying(SCORCHED_HEIGHT));
        let star_radius = radius * 0.68;
        for outer in [radius * 0.94, star_radius] {
            let ring = self.meshes.add(Annulus::new(outer - CHALK_WIDTH, outer));
            self.part(&ring, chalk, lying(CHALK_HEIGHT));
        }

        // Each line of the star connects a point to the one after the next.
        let points: Vec<Vec3> = (0..STAR_POINTS)
            .map(|i| {
                let angle = (i as f32 / STAR_POINTS as f32 + 0.5) * TAU;
                around(angle, star_radius - CHALK_WIDTH / 2.0, CHALK_HEIGHT)
            })
            .collect();
        let length = points[0].distance(points[2]);
        let line = self.meshes.add(Rectangle::new(length, CHALK_WIDTH * 0.7));
        for i in 0..STAR_POINTS {
            let (from, to) = (points[i], points[(i + 2) % STAR_POINTS]);
            let along = to - from;
            let turn = Quat::from_rotation_y((-along.z).atan2(along.x));
            let mut at = lying(0.0);
            at.translation = from.midpoint(to);
            at.rotation = turn * at.rotation;
            self.part(&line, chalk, at);
        }

        let candle = self.meshes.add(Cylinder::new(0.09, 0.4));
        let burning = self.meshes.add(Cone::new(0.09, 0.3));
        for i in 0..CANDLE_COUNT {
            // Steps of 3 spread out the candles that go out one after another.
            let angle = (i * 3 % CANDLE_COUNT) as f32 / CANDLE_COUNT as f32 * TAU;
            let distance = radius * 0.83;
            self.part(
                &candle,
                wax,
                Transform::from_translation(around(angle, distance, 0.2)),
            );
            self.model.spawn((
                Flame(i),
                Mesh3d(burning.clone()),
                MeshMaterial3d(flame.clone()),
                Transform::from_translation(around(angle, distance, 0.55)),
            ));
        }

        let skull = self.meshes.add(Sphere::new(0.2));
        for angle in [0.9, 2.8, 4.4] {
            let at = Transform::from_translation(around(angle, radius * 0.5, 0.17));
            self.part(&skull, bone, at);
        }
    }

    /// Standing stones and a palisade of bones, with a gap at each gate.
    fn fortifications(&mut self) {
        let CastleMaterials { bone, stone, .. } = self.materials;
        let stake = self.meshes.add(Cone::new(0.14, 1.0));
        let distance = FORTIFIED_CIRCLE.radius - 0.15;
        for i in 0..STAKES {
            let angle = (i as f32 + 0.5) / STAKES as f32 * TAU;
            let quarter = TAU / 4.0;
            let from_gate = (angle + quarter / 2.0).rem_euclid(quarter) - quarter / 2.0;
            if from_gate.abs() < GATE_GAP / 2.0 {
                continue;
            }
            // Uneven stakes look handmade.
            let height = 0.85 + 0.3 * ((i * 7 % 5) as f32 / 4.0);
            let at = Transform::from_translation(around(angle, distance, height / 2.0))
                .with_scale(Vec3::new(1.0, height, 1.0));
            self.part(&stake, bone, at);
        }

        let standing_stone = self.meshes.add(Cuboid::new(0.55, 1.0, 0.3));
        for i in 0..STANDING_STONES {
            let angle = (i as f32 + 0.5) / STANDING_STONES as f32 * TAU;
            let height = 1.5 + 0.4 * ((i * 3 % 4) as f32 / 3.0);
            let at = Transform::from_translation(around(angle, 2.85, height / 2.0))
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(Vec3::new(1.0, height, 1.0));
            self.part(&standing_stone, stone, at);
        }
    }

    /// A tower that wasn't built by a professional. The top is centered, for the archers.
    fn tower(&mut self) {
        let stone = &self.materials.stone;
        let floors = [(1.25, 0.12, 0.05), (1.15, -0.14, 0.08), (1.05, 0.1, -0.1)];
        let top = 0.4;
        let height = (TOWER.top - top) / floors.len() as f32;
        for (i, (radius, x, z)) in floors.into_iter().enumerate() {
            let floor = self.meshes.add(Cylinder::new(radius, height));
            let y = (i as f32 + 0.5) * height;
            self.part(&floor, stone, Transform::from_xyz(x, y, z));
        }
        let platform = self
            .meshes
            .add(Cylinder::new(TOWER.patrol_radius + 0.35, top));
        let at = Transform::from_xyz(0.0, TOWER.top - top / 2.0, 0.0);
        self.part(&platform, stone, at);
    }

    fn castle(&mut self) {
        let height = CASTLE.wall_height;
        let walls = self.meshes.add(Cylinder::new(CASTLE.radius, height));
        let at = Transform::from_xyz(0.0, height / 2.0, 0.0);
        self.part(&walls, &self.materials.stone, at);
    }
}

/// Builds the model of the current tier, in place of the last one.
fn build_model(
    mut commands: Commands,
    tier: Res<CurrentTier>,
    materials: Res<CastleMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    castles: Query<Entity, With<Castle>>,
    models: Query<Entity, With<CastleModel>>,
) {
    for model in &models {
        commands.entity(model).despawn();
    }
    for castle in &castles {
        commands.entity(castle).with_children(|castle| {
            castle
                .spawn((Name::new("Castle model"), CastleModel))
                .with_children(|model| {
                    let mut builder = Builder {
                        model,
                        meshes: &mut meshes,
                        materials: &materials,
                    };
                    if tier.0 == Tier::Castle {
                        builder.castle();
                        return;
                    }
                    builder.ritual_circle();
                    if tier.0 >= Tier::FortifiedCircle {
                        builder.fortifications();
                    }
                    if tier.0 >= Tier::Tower {
                        builder.tower();
                    }
                });
        });
    }
}

/// Flashes and shakes the castle model while the castle is hit.
fn show_castle_hits(
    mut commands: Commands,
    time: Res<Time>,
    materials: Res<CastleMaterials>,
    mut castles: Query<(Entity, &mut CastleHit)>,
    mut models: Query<&mut Transform, With<CastleModel>>,
    mut parts: Query<(&CastlePart, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (castle, mut hit) in &mut castles {
        hit.0.tick(time.delta());
        let finished = hit.0.is_finished();
        let flashing = !finished && hit.0.elapsed() < FLASH_DURATION;
        let offset = if finished {
            Vec3::ZERO
        } else {
            let amplitude = SHAKE_AMPLITUDE * (1.0 - hit.0.fraction());
            let phase = hit.0.elapsed_secs() * SHAKE_SPEED;
            Vec3::new(phase.sin(), 0.0, (phase * 1.3).sin()) * amplitude
        };

        for mut transform in &mut models {
            transform.translation = offset;
        }
        for (part, mut material) in &mut parts {
            let shown = if flashing { &materials.flash } else { &part.0 };
            if material.0 != *shown {
                material.0 = shown.clone();
            }
        }
        if finished {
            commands.entity(castle).remove::<CastleHit>();
        }
    }
}

/// How many candles burn at this health. The last one only goes out with the castle.
fn burning_candles(health: &CastleHealth) -> usize {
    (health.current / health.max * CANDLE_COUNT as f32).ceil() as usize
}

/// Puts out candles as the castle loses health, and lights them again when it's healed.
fn light_candles(castles: Query<&CastleHealth>, mut flames: Query<(&Flame, &mut Visibility)>) {
    let Ok(health) = castles.single() else {
        return;
    };
    let burning = burning_candles(health);
    for (flame, mut visibility) in &mut flames {
        visibility.set_if_neq(if flame.0 < burning {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Makes the castle glow brighter with every soul that arrives, and dim again after.
fn glow_with_souls(
    time: Res<Time>,
    mut arrived: MessageReader<SoulArrived>,
    mut glows: Query<&mut CastleGlow>,
    castle_materials: Res<CastleMaterials>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let gained = arrived.read().count() as f32 * GLOW_PER_SOUL;
    for mut glow in &mut glows {
        let brightness = (glow.0 - GLOW_FADE * time.delta_secs()).max(0.0) + gained;
        // Changing a material has a cost, so leave it alone while nothing glows.
        if !glow.set_if_neq(CastleGlow(brightness.min(1.0))) {
            continue;
        }
        for handle in castle_materials.glowing() {
            if let Some(mut material) = materials.get_mut(handle) {
                material.emissive = GLOW_COLOR * glow.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{castle::CastlePlugin, tiers::StartingTier};
    use bevy::time::TimeUpdateStrategy;

    fn app(tier: Tier) -> App {
        let mut app = App::new();
        app.insert_resource(StartingTier(tier))
            .add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .add_plugins(CastlePlugin);
        app.update();
        app
    }

    fn castle(app: &mut App) -> Entity {
        app.world_mut()
            .query_filtered::<Entity, With<Castle>>()
            .single(app.world())
            .unwrap()
    }

    /// Whether each of the model's parts is flashing right now.
    fn flashing(app: &mut App) -> Vec<bool> {
        let flash = app.world().resource::<CastleMaterials>().flash.clone();
        app.world_mut()
            .query_filtered::<&MeshMaterial3d<StandardMaterial>, With<CastlePart>>()
            .iter(app.world())
            .map(|material| material.0 == flash)
            .collect()
    }

    fn offset(app: &mut App) -> Vec3 {
        app.world_mut()
            .query_filtered::<&Transform, With<CastleModel>>()
            .single(app.world())
            .unwrap()
            .translation
    }

    #[test]
    fn every_tier_shakes_and_flashes_then_settles() {
        for tier in Tier::ALL {
            let mut app = app(tier);
            assert!(!flashing(&mut app).is_empty(), "{tier:?} has a model");
            let castle = castle(&mut app);
            app.world_mut()
                .entity_mut(castle)
                .insert(CastleHit::default());

            app.update();
            assert!(flashing(&mut app).iter().all(|flashing| *flashing));
            assert_ne!(offset(&mut app), Vec3::ZERO);

            for _ in 0..20 {
                app.update();
            }
            assert!(flashing(&mut app).iter().all(|flashing| !flashing));
            assert_eq!(offset(&mut app), Vec3::ZERO);
        }
    }

    #[test]
    fn the_castle_glows_with_arriving_souls_and_dims_again() {
        let mut app = app(Tier::RitualCircle);
        let castle = castle(&mut app);
        let glow = |app: &App| app.world().get::<CastleGlow>(castle).unwrap().0;
        let light = |app: &App| {
            let chalk = &app.world().resource::<CastleMaterials>().chalk;
            let materials = app.world().resource::<Assets<StandardMaterial>>();
            materials.get(chalk).unwrap().emissive.green
        };
        assert_eq!(glow(&app), 0.0);

        app.world_mut().write_message(SoulArrived);
        app.update();
        let one = glow(&app);
        assert!(one > 0.0 && light(&app) > 0.0);

        for _ in 0..20 {
            app.world_mut().write_message(SoulArrived);
        }
        app.update();
        assert!(glow(&app) > one);
        assert!(glow(&app) <= 1.0, "it has a limit");

        for _ in 0..200 {
            app.update();
        }
        assert_eq!(glow(&app), 0.0);
        assert_eq!(light(&app), 0.0);
    }

    fn burning(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<&Visibility, With<Flame>>()
            .iter(app.world())
            .filter(|visibility| **visibility != Visibility::Hidden)
            .count()
    }

    #[test]
    fn the_candles_follow_the_castles_health() {
        let mut app = app(Tier::RitualCircle);
        let castle = castle(&mut app);
        let max = RITUAL_CIRCLE.health;
        for (health, candles) in [
            (max, CANDLE_COUNT),
            (max / 2.0, CANDLE_COUNT / 2),
            (0.1, 1),
            (0.0, 0),
            (max, CANDLE_COUNT),
        ] {
            app.world_mut()
                .get_mut::<CastleHealth>(castle)
                .unwrap()
                .current = health;
            app.update();
            assert_eq!(burning(&mut app), candles, "at {health} health");
        }
    }

    #[test]
    fn moving_up_replaces_the_model() {
        let mut app = app(Tier::RitualCircle);
        app.insert_resource(CurrentTier(Tier::Castle));
        app.update();

        let models = app
            .world_mut()
            .query_filtered::<(), With<CastleModel>>()
            .iter(app.world())
            .count();
        assert_eq!(models, 1);
        assert_eq!(burning(&mut app), 0, "the castle has no candles");
    }
}
