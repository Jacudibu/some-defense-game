//! A small health bar floats above every unit that has lost some of its [`Health`]. Units
//! at full health show none, so a fresh wave doesn't clutter the screen.
//!
//! The bar is a child of the unit, with two flat quads facing the camera: a dark
//! background and a red fill that shrinks toward the left as the unit loses health.

use bevy::prelude::*;

use crate::{
    billboard::UnitAppearance,
    combat::{Health, MaxHealth},
    monster_kinds::MonsterKind,
    scene::MainCamera,
};

/// How far above a unit its bar floats on screen, in world units.
const BAR_GAP: f32 = 0.2;
/// The bar's height, in world units.
const BAR_HEIGHT: f32 = 0.12;
/// How far the fill sits in front of the background, so it's drawn on top.
const FILL_OFFSET: f32 = 0.01;
const BACKGROUND_COLOR: Color = Color::srgb(0.1, 0.1, 0.1);
const FILL_COLOR: Color = Color::srgb(0.85, 0.15, 0.15);

/// The bar above a unit. It's a child of the unit.
#[derive(Component)]
pub struct HealthBar {
    /// How far above the unit's feet it floats on screen, in world units.
    height: f32,
}

/// How wide a unit's bar is: as wide as its shadow, and so about as wide as its body.
fn bar_width(appearance: &UnitAppearance) -> f32 {
    appearance.shadow_radius * 2.0
}

/// The part of a bar that shows the remaining health. It's a child of the [`HealthBar`].
#[derive(Component)]
pub struct HealthBarFill;

/// The bar a unit shows, if any.
#[derive(Component, Debug, Clone, Copy)]
struct HasHealthBar {
    bar: Entity,
    fill: Entity,
}

/// The mesh and materials all bars share.
#[derive(Resource)]
struct HealthBarAssets {
    /// A 1×1 quad centered on its origin, facing +Z.
    quad: Handle<Mesh>,
    background: Handle<StandardMaterial>,
    fill: Handle<StandardMaterial>,
}

pub struct HealthBarsPlugin;

impl Plugin for HealthBarsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_assets)
            .add_systems(Update, show_health)
            .add_systems(PostUpdate, face_camera.before(TransformSystems::Propagate));
    }
}

fn create_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = |color| StandardMaterial {
        base_color: color,
        unlit: true,
        ..default()
    };
    commands.insert_resource(HealthBarAssets {
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        background: materials.add(material(BACKGROUND_COLOR)),
        fill: materials.add(material(FILL_COLOR)),
    });
}

/// Where the fill sits inside a bar of `width` and how wide it is, for a unit with
/// `fraction` of its health left. It stays left-aligned as it shrinks.
fn fill_transform(width: f32, fraction: f32) -> Transform {
    let fraction = fraction.clamp(0.0, 1.0);
    Transform::from_xyz(-width * (1.0 - fraction) / 2.0, 0.0, FILL_OFFSET).with_scale(Vec3::new(
        width * fraction,
        BAR_HEIGHT,
        1.0,
    ))
}

/// Gives units that lost health a bar, updates it as they lose more, and takes it away
/// again if they heal back to full.
fn show_health(
    mut commands: Commands,
    assets: Res<HealthBarAssets>,
    units: Query<
        (
            Entity,
            &Health,
            &MaxHealth,
            &UnitAppearance,
            Option<&MonsterKind>,
            Option<&HasHealthBar>,
        ),
        Changed<Health>,
    >,
    mut fills: Query<&mut Transform, With<HealthBarFill>>,
) {
    for (unit, health, max, appearance, kind, bar) in &units {
        let fraction = health.0 / max.0;
        let width = bar_width(appearance);
        match (fraction < 1.0, bar) {
            (true, Some(bar)) => {
                if let Ok(mut transform) = fills.get_mut(bar.fill) {
                    *transform = fill_transform(width, fraction);
                }
            }
            (true, None) => {
                let mut fill = Entity::PLACEHOLDER;
                let filled = kind.map_or(1.0, |kind| kind.definition().filled_height);
                let height = appearance.size.y * filled + BAR_GAP;
                let bar = commands
                    .spawn((
                        Name::new("Health bar"),
                        HealthBar { height },
                        ChildOf(unit),
                        Transform::from_xyz(0.0, height, 0.0),
                        Visibility::default(),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            Mesh3d(assets.quad.clone()),
                            MeshMaterial3d(assets.background.clone()),
                            Transform::from_scale(Vec3::new(width, BAR_HEIGHT, 1.0)),
                        ));
                        fill = bar
                            .spawn((
                                HealthBarFill,
                                Mesh3d(assets.quad.clone()),
                                MeshMaterial3d(assets.fill.clone()),
                                fill_transform(width, fraction),
                            ))
                            .id();
                    })
                    .id();
                commands.entity(unit).insert(HasHealthBar { bar, fill });
            }
            (false, Some(bar)) => {
                commands.entity(bar.bar).despawn();
                commands.entity(unit).remove::<HasHealthBar>();
            }
            (false, None) => {}
        }
    }
}

/// Turns every bar flat toward the camera, so it reads like part of the screen.
///
/// The camera looks down at an angle, so heights look shorter than they are. Sprites are
/// stretched to make up for that (see [`crate::billboard`]), and bars are raised by as much.
fn face_camera(
    camera: Query<&Transform, (With<MainCamera>, Without<HealthBar>)>,
    mut bars: Query<(&mut Transform, &HealthBar)>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let foreshortening = camera.up().y.max(0.05);
    for (mut transform, bar) in &mut bars {
        transform.rotation = camera.rotation;
        transform.translation.y = bar.height / foreshortening;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monsters::monster;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins(HealthBarsPlugin);
        app.update();
        app
    }

    fn spawn_slime(app: &mut App) -> Entity {
        let slime = app
            .world_mut()
            .spawn(monster(MonsterKind::RedSlime, Vec3::ZERO))
            .id();
        app.update();
        slime
    }

    fn hurt(app: &mut App, unit: Entity, health: f32) {
        app.world_mut().get_mut::<Health>(unit).unwrap().0 = health;
        app.update();
    }

    fn bars(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<HealthBar>>()
            .iter(app.world())
            .count()
    }

    /// The fill's width as a share of the whole bar.
    fn fill_fraction(app: &mut App, unit: Entity) -> f32 {
        let fill = app.world().get::<HasHealthBar>(unit).unwrap().fill;
        let width = bar_width(app.world().get::<UnitAppearance>(unit).unwrap());
        app.world().get::<Transform>(fill).unwrap().scale.x / width
    }

    #[test]
    fn units_at_full_health_show_no_bar() {
        let mut app = app();
        spawn_slime(&mut app);

        assert_eq!(bars(&mut app), 0);
    }

    #[test]
    fn hurt_units_show_how_much_health_they_have_left() {
        let mut app = app();
        let slime = spawn_slime(&mut app);

        hurt(&mut app, slime, 4.0);
        assert_eq!(bars(&mut app), 1);
        assert!((fill_fraction(&mut app, slime) - 0.8).abs() < 1e-5);

        hurt(&mut app, slime, 1.0);
        assert_eq!(bars(&mut app), 1, "still one bar");
        assert!((fill_fraction(&mut app, slime) - 0.2).abs() < 1e-5);
    }

    #[test]
    fn the_fill_shrinks_toward_the_left() {
        let full = fill_transform(1.0, 1.0);
        let half = fill_transform(1.0, 0.5);
        let left_edge = |fill: Transform| fill.translation.x - fill.scale.x / 2.0;

        assert!((left_edge(full) - left_edge(half)).abs() < 1e-6);
        assert!(half.scale.x < full.scale.x);
    }

    #[test]
    fn healed_units_lose_their_bar() {
        let mut app = app();
        let slime = spawn_slime(&mut app);
        hurt(&mut app, slime, 2.0);

        hurt(&mut app, slime, 5.0);
        assert_eq!(bars(&mut app), 0);
        assert!(app.world().get::<HasHealthBar>(slime).is_none());
    }

    #[test]
    fn the_bar_goes_with_its_unit() {
        let mut app = app();
        let slime = spawn_slime(&mut app);
        hurt(&mut app, slime, 2.0);

        app.world_mut().despawn(slime);
        assert_eq!(bars(&mut app), 0);
    }

    #[test]
    fn bars_float_just_above_every_kind_on_screen() {
        for kind in MonsterKind::ALL {
            let mut app = app();
            let camera = Transform::from_xyz(0.0, 46.0, 38.6).looking_at(Vec3::ZERO, Vec3::Y);
            app.world_mut().spawn((MainCamera, camera));
            let unit = app.world_mut().spawn(monster(kind, Vec3::ZERO)).id();
            app.update();
            hurt(&mut app, unit, 0.5);

            let bar = app.world().get::<HasHealthBar>(unit).unwrap().bar;
            let bar = app.world().get::<Transform>(bar).unwrap().translation;
            // How far up on screen it is from the unit's feet.
            let on_screen = bar.dot(*camera.up());
            let definition = kind.definition();
            let top = definition.height * definition.filled_height;
            assert!((on_screen - top - BAR_GAP).abs() < 1e-3, "{kind:?}");
        }
    }
}
