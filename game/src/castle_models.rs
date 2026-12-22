//! What the castle looks like in each tier (see `docs/gdd/progression.md`), built from
//! simple shapes until there are proper models.
//!
//! The model is a child of the castle and has all its shapes as children, so it can shake
//! without moving the castle itself. It flashes and shakes when the castle is hit, glows when
//! souls arrive, and its candles go out one by one as the castle loses health.
//!
//! When the castle moves up, all candles go out for a moment. Then a shockwave rolls over the
//! plain, and the new parts of the building rise out of the ground.

use std::{f32::consts::TAU, time::Duration};

use bevy::prelude::*;

use crate::{
    GameSystems, RunScoped,
    castle::{Castle, CastleHealth},
    configure_game_systems,
    shop::{Purchases, ShopItem},
    souls::SoulArrived,
    tiers::{
        CASTLE, CORNER_TOWER_PATROL_RADIUS, CORNER_TOWER_TOP, CurrentTier, FORTIFIED_CIRCLE, KEEP,
        MovedUp, MovingUp, RITUAL_CIRCLE, TOWER, Tier, corner_tower_position,
    },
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
/// Stone walls are made of this many straight pieces, two of which make room for each gate.
const WALL_PIECES: usize = 32;
const WALL_THICKNESS: f32 = 0.35;
const BATTLEMENT_HEIGHT: f32 = 0.25;
/// The courtyard, the scorched ground and the chalk lie this high above the ground, below any shadows.
const COURTYARD_HEIGHT: f32 = 0.003;
const SCORCHED_HEIGHT: f32 = 0.006;
const CHALK_HEIGHT: f32 = 0.012;
const CHALK_WIDTH: f32 = 0.12;

/// How long new parts of the building take to rise out of the ground.
const RISE_DURATION: Duration = Duration::from_millis(900);
/// How far below their place new parts start. That's deeper than any building is tall.
const RISE_DEPTH: f32 = 5.5;
/// The shockwave is a flat ring that grows to this radius over this time.
const SHOCKWAVE_RADIUS: f32 = 60.0;
const SHOCKWAVE_DURATION: Duration = Duration::from_millis(900);
const SHOCKWAVE_HEIGHT: f32 = 0.03;
const SHOCKWAVE_COLOR: Color = Color::srgba(0.55, 0.95, 0.90, 0.7);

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

/// One of the castle's corner towers.
#[derive(Component)]
struct CornerTowerModel;

/// A new part of the building that is still rising to its place at height `to`.
#[derive(Component)]
struct Rising {
    to: f32,
    timer: Timer,
}

/// The visible ring of the shockwave.
#[derive(Component)]
struct ShockwaveRing(Timer);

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
    dirt: Handle<StandardMaterial>,
    flame: Handle<StandardMaterial>,
    /// Everything shows this while the castle flashes.
    flash: Handle<StandardMaterial>,
}

impl CastleMaterials {
    /// The materials that glow when souls arrive.
    fn glowing(&self) -> [&Handle<StandardMaterial>; 6] {
        [
            &self.scorched,
            &self.chalk,
            &self.wax,
            &self.bone,
            &self.stone,
            &self.dirt,
        ]
    }
}

pub struct CastleModelsPlugin;

impl Plugin for CastleModelsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<SoulArrived>()
            .add_message::<MovedUp>()
            .add_systems(Startup, create_materials)
            .add_systems(
                Update,
                // Outside of the game's system sets, so that the last hit's flash and shake
                // still finish on the game over screen.
                (
                    build_model.run_if(resource_changed::<CurrentTier>),
                    build_corner_towers,
                    raise_new_parts,
                    show_castle_hits,
                    light_candles,
                    glow_with_souls,
                )
                    .chain()
                    .after(GameSystems::ResolveCollisions),
            )
            .add_systems(
                Update,
                (start_shockwave_ring, grow_shockwave_ring)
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
        dirt: materials.add(Color::srgb(0.40, 0.36, 0.30)),
        flame,
        flash,
    });
}

/// A point on a circle around the center, at height `y`. Angle 0 faces the camera.
fn around(angle: f32, radius: f32, y: f32) -> Vec3 {
    Vec3::new(angle.sin() * radius, y, angle.cos() * radius)
}

/// How far `angle` is from the nearest gate, in radians.
fn angle_from_gate(angle: f32) -> f32 {
    let quarter = TAU / 4.0;
    (angle + quarter / 2.0).rem_euclid(quarter) - quarter / 2.0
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
    /// Whether the parts being added are new and still have to rise.
    rising: bool,
}

impl Builder<'_, '_> {
    fn part(&mut self, mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, at: Transform) {
        let mut part = self.model.spawn((
            CastlePart(material.clone()),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            at,
        ));
        if self.rising {
            part.insert(Rising {
                to: at.translation.y,
                timer: Timer::new(RISE_DURATION, TimerMode::Once),
            });
        }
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

    /// A palisade of bones, with a gap at each gate.
    fn palisade(&mut self) {
        let bone = &self.materials.bone;
        let stake = self.meshes.add(Cone::new(0.14, 1.0));
        let distance = FORTIFIED_CIRCLE.radius - 0.15;
        for i in 0..STAKES {
            let angle = (i as f32 + 0.5) / STAKES as f32 * TAU;
            if angle_from_gate(angle).abs() < GATE_GAP / 2.0 {
                continue;
            }
            // Uneven stakes look handmade.
            let height = 0.85 + 0.3 * ((i * 7 % 5) as f32 / 4.0);
            let at = Transform::from_translation(around(angle, distance, height / 2.0))
                .with_scale(Vec3::new(1.0, height, 1.0));
            self.part(&stake, bone, at);
        }
    }

    fn standing_stones(&mut self) {
        let stone = &self.materials.stone;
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

    /// A round stone wall with battlements and four gates. It reaches out to `radius`.
    fn wall(&mut self, radius: f32, height: f32) {
        let stone = &self.materials.stone;
        let distance = radius - WALL_THICKNESS / 2.0;
        // Straight pieces, just long enough to touch at the outside.
        let step = TAU / WALL_PIECES as f32;
        let length = 2.0 * radius * (step / 2.0).tan();
        let piece = self.meshes.add(Cuboid::new(length, height, WALL_THICKNESS));
        let battlement =
            self.meshes
                .add(Cuboid::new(length * 0.5, BATTLEMENT_HEIGHT, WALL_THICKNESS));
        for i in 0..WALL_PIECES {
            let angle = (i as f32 + 0.5) * step;
            if angle_from_gate(angle).abs() < step {
                continue;
            }
            let at = |y| {
                Transform::from_translation(around(angle, distance, y))
                    .with_rotation(Quat::from_rotation_y(angle))
            };
            self.part(&piece, stone, at(height / 2.0));
            let top = height + BATTLEMENT_HEIGHT / 2.0;
            self.part(&battlement, stone, at(top));
        }
    }

    /// High walls around everything else, with a gatehouse at each gate.
    fn castle(&mut self) {
        let CastleMaterials { stone, dirt, .. } = self.materials;
        let courtyard = self.meshes.add(Circle::new(CASTLE.radius - WALL_THICKNESS));
        self.part(&courtyard, dirt, lying(COURTYARD_HEIGHT));
        self.wall(CASTLE.radius, CASTLE.wall_height);

        let height = CASTLE.wall_height + 0.7;
        let post = self.meshes.add(Cuboid::new(0.5, height, 0.7));
        let lintel = self.meshes.add(Cuboid::new(2.1, 0.6, 0.6));
        for gate in 0..4 {
            let angle = gate as f32 / 4.0 * TAU;
            let turn = Quat::from_rotation_y(angle);
            let center = around(angle, CASTLE.radius - 0.35, 0.0);
            for side in [-0.95, 0.95] {
                let at = center + turn * Vec3::new(side, height / 2.0, 0.0);
                self.part(
                    &post,
                    stone,
                    Transform::from_translation(at).with_rotation(turn),
                );
            }
            let at = center + Vec3::Y * (height - 0.3);
            let at = Transform::from_translation(at).with_rotation(turn);
            self.part(&lintel, stone, at);
        }
    }

    /// A round tower with a wider top and battlements.
    fn corner_tower(&mut self, index: u32) {
        let stone = &self.materials.stone;
        let ground = corner_tower_position(index);
        let (radius, top_radius, top) = (0.75, CORNER_TOWER_PATROL_RADIUS + 0.4, 0.4);
        let trunk_height = CORNER_TOWER_TOP - top;
        let trunk = self.meshes.add(Cylinder::new(radius, trunk_height));
        let platform = self.meshes.add(Cylinder::new(top_radius, top));
        let at = |y: f32| Transform::from_translation(ground + Vec3::Y * y);
        self.part(&trunk, stone, at(trunk_height / 2.0));
        self.part(&platform, stone, at(CORNER_TOWER_TOP - top / 2.0));

        let battlement = self.meshes.add(Cuboid::new(0.3, BATTLEMENT_HEIGHT, 0.12));
        for i in 0..8 {
            let angle = i as f32 / 8.0 * TAU;
            let y = CORNER_TOWER_TOP + BATTLEMENT_HEIGHT / 2.0;
            let at = Transform::from_translation(ground + around(angle, top_radius - 0.06, y))
                .with_rotation(Quat::from_rotation_y(angle));
            self.part(&battlement, stone, at);
        }
    }
}

/// Builds the model of the current tier, in place of the last one. If the castle just moved
/// up, whatever the new tier adds rises out of the ground.
fn build_model(
    mut commands: Commands,
    tier: Res<CurrentTier>,
    materials: Res<CastleMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut moved_up: MessageReader<MovedUp>,
    castles: Query<Entity, With<Castle>>,
    models: Query<Entity, With<CastleModel>>,
) {
    let moved_up = moved_up.read().count() > 0;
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
                        rising: false,
                    };
                    builder.ritual_circle();
                    // Each tier keeps most of what the last ones built. Only what's new rises.
                    let rises = |new_in: Tier| moved_up && tier.0 == new_in;
                    if tier.0 >= Tier::FortifiedCircle {
                        builder.rising = rises(Tier::FortifiedCircle);
                        builder.standing_stones();
                    }
                    if matches!(tier.0, Tier::FortifiedCircle | Tier::Tower) {
                        builder.palisade();
                    }
                    if tier.0 >= Tier::Tower {
                        builder.rising = rises(Tier::Tower);
                        builder.tower();
                    }
                    if tier.0 >= Tier::Keep {
                        builder.rising = rises(Tier::Keep);
                        builder.wall(KEEP.radius, KEEP.wall_height);
                    }
                    if tier.0 >= Tier::Castle {
                        builder.rising = rises(Tier::Castle);
                        builder.castle();
                    }
                });
        });
    }
}

/// Adds the corner towers that were bought, but don't stand yet.
fn build_corner_towers(
    mut commands: Commands,
    purchases: Option<Res<Purchases>>,
    materials: Res<CastleMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    models: Query<Entity, With<CastleModel>>,
    towers: Query<(), With<CornerTowerModel>>,
) {
    let bought = purchases.map_or(0, |purchases| purchases.bought(ShopItem::CornerTower));
    let standing = towers.iter().count() as u32;
    for model in &models {
        for index in standing..bought {
            let tower = commands
                .spawn((
                    Name::new("Corner tower"),
                    CornerTowerModel,
                    Transform::default(),
                    Visibility::default(),
                    ChildOf(model),
                ))
                .id();
            commands.entity(tower).with_children(|model| {
                Builder {
                    model,
                    meshes: &mut meshes,
                    materials: &materials,
                    rising: true,
                }
                .corner_tower(index);
            });
        }
    }
}

/// Moves new parts of the building up out of the ground, quickly at first and then slower.
fn raise_new_parts(
    mut commands: Commands,
    time: Res<Time>,
    mut parts: Query<(Entity, &mut Transform, &mut Rising)>,
) {
    for (part, mut transform, mut rising) in &mut parts {
        rising.timer.tick(time.delta());
        let left = 1.0 - rising.timer.fraction();
        transform.translation.y = rising.to - RISE_DEPTH * left * left;
        if rising.timer.is_finished() {
            commands.entity(part).remove::<Rising>();
        }
    }
}

fn start_shockwave_ring(
    mut commands: Commands,
    mut moved_up: MessageReader<MovedUp>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if moved_up.read().count() == 0 {
        return;
    }
    commands.spawn((
        Name::new("Shockwave"),
        ShockwaveRing(Timer::new(SHOCKWAVE_DURATION, TimerMode::Once)),
        RunScoped,
        Mesh3d(meshes.add(Annulus::new(0.88, 1.0).mesh().resolution(96))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: SHOCKWAVE_COLOR,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        lying(SHOCKWAVE_HEIGHT).with_scale(Vec3::splat(RITUAL_CIRCLE.radius)),
    ));
}

/// The ring grows and fades out.
fn grow_shockwave_ring(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut rings: Query<(
        Entity,
        &mut ShockwaveRing,
        &mut Transform,
        &MeshMaterial3d<StandardMaterial>,
    )>,
) {
    for (entity, mut ring, mut transform, material) in &mut rings {
        if ring.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = ring.0.fraction();
        transform.scale = Vec3::splat(RITUAL_CIRCLE.radius.lerp(SHOCKWAVE_RADIUS, progress));
        if let Some(mut material) = materials.get_mut(&material.0) {
            let alpha = SHOCKWAVE_COLOR.alpha() * (1.0 - progress);
            material.base_color.set_alpha(alpha);
        }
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

/// Puts out candles as the castle loses health, and lights them again when it's healed. While
/// the castle moves up, they're all out.
fn light_candles(
    castles: Query<&CastleHealth>,
    moving_up: Res<MovingUp>,
    mut flames: Query<(&Flame, &mut Visibility)>,
) {
    let Ok(health) = castles.single() else {
        return;
    };
    let burning = if moving_up.is_active() {
        0
    } else {
        burning_candles(health)
    };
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
    use crate::{GameState, castle::CastlePlugin, tiers::StartingTier};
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
        assert_eq!(burning(&mut app), CANDLE_COUNT, "the circle is still there");
    }

    #[test]
    fn moving_up_puts_the_candles_out_and_raises_the_new_building() {
        let mut app = app(Tier::RitualCircle);
        app.world_mut()
            .resource_mut::<MovingUp>()
            .start(Tier::FortifiedCircle);
        app.update();
        assert_eq!(burning(&mut app), 0);

        let rising = |app: &mut App| {
            app.world_mut()
                .query::<(&Rising, &Transform)>()
                .iter(app.world())
                .map(|(rising, transform)| rising.to - transform.translation.y)
                .collect::<Vec<_>>()
        };
        // It might take a frame more or less until the hold is over.
        while app.world().resource::<MovingUp>().is_active() {
            app.update();
        }
        assert_eq!(burning(&mut app), CANDLE_COUNT);
        let below = rising(&mut app);
        assert!(!below.is_empty());
        assert!(below.iter().all(|below| *below > 4.0), "{below:?}");

        for _ in 0..50 {
            app.update();
        }
        assert!(rising(&mut app).is_empty(), "everything is in its place");
        let rings = app
            .world_mut()
            .query::<&ShockwaveRing>()
            .iter(app.world())
            .count();
        assert_eq!(rings, 0, "the shockwave is gone");
    }

    #[test]
    fn only_the_walls_rise_when_the_keep_is_built() {
        let mut app = app(Tier::Tower);
        app.world_mut().resource_mut::<MovingUp>().start(Tier::Keep);
        while app.world().resource::<MovingUp>().is_active() {
            app.update();
        }
        let count = |app: &mut App, rising: bool| {
            app.world_mut()
                .query::<(&CastlePart, Has<Rising>)>()
                .iter(app.world())
                .filter(|(_, rises)| *rises == rising)
                .count()
        };
        let pieces = WALL_PIECES - 8;
        assert_eq!(count(&mut app, true), pieces * 2, "walls and battlements");
        assert!(count(&mut app, false) > 0, "the rest was there before");
    }

    #[test]
    fn corner_towers_rise_when_bought_and_are_gone_in_a_new_run() {
        let mut app = app(Tier::Castle);
        let towers = |app: &mut App| {
            app.world_mut()
                .query::<&CornerTowerModel>()
                .iter(app.world())
                .count()
        };
        assert_eq!(towers(&mut app), 0);

        for bought in [1, 3] {
            let mut purchases = Purchases::default();
            purchases.set_bought(ShopItem::CornerTower, bought);
            app.insert_resource(purchases);
            app.update();
            assert_eq!(towers(&mut app), bought as usize);
            let rising = app.world_mut().query::<&Rising>().iter(app.world()).count();
            assert!(rising > 0);
        }

        app.insert_resource(Purchases::default());
        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }
        assert_eq!(towers(&mut app), 0);
    }
}
