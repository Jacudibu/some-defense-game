//! Units drawn as colored billboard quads with a circular shadow on the ground.
//!
//! Adding [`UnitAppearance`] to an entity gives it two children:
//! - a [`Billboard`] quad that always faces the camera, standing on the unit's position,
//! - a flat, round shadow on the ground beneath it, which stays on the ground even when
//!   the unit is above it.
//!
//! All quads share one mesh, and all units of the same color share one material, so large
//! swarms can be drawn in few batches. To switch to real sprites later, only the material
//! needs a texture.
//!
//! Adding [`HitFlash`] to a unit makes its billboard flash white for a moment.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::{GameSystems, configure_game_systems, scene::MainCamera};

/// How a unit looks. Gameplay code adds this to a unit; [`BillboardPlugin`] does the rest.
///
/// It brings along the [`Transform`] and [`Visibility`] that its rendered children need from
/// their parent.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Transform, Visibility)]
pub struct UnitAppearance {
    /// Placeholder color until the unit type has a sprite.
    pub color: Color,
    /// Width and height of the quad, in world units.
    pub size: Vec2,
    /// Radius of the shadow on the ground, in world units.
    pub shadow_radius: f32,
}

/// The camera-facing quad of a unit. It's a child of the unit entity.
#[derive(Component)]
pub struct Billboard;

/// The round shadow beneath a unit. It's a child of the unit entity.
#[derive(Component)]
pub struct Shadow;

/// Makes a unit's billboard flash white for a short moment after it gets hit.
/// Adding it again while the unit is still flashing restarts the flash.
#[derive(Component, Debug, Clone)]
pub struct HitFlash(Timer);

impl Default for HitFlash {
    fn default() -> Self {
        Self(Timer::new(HIT_FLASH_DURATION, TimerMode::Once))
    }
}

const HIT_FLASH_DURATION: std::time::Duration = std::time::Duration::from_millis(100);

/// Height of shadows above the ground, so that they don't flicker against it.
const SHADOW_HEIGHT: f32 = 0.02;
const SHADOW_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.35);

/// Meshes and materials shared by all billboards and shadows.
#[derive(Resource)]
struct BillboardAssets {
    /// A 1×1 quad whose origin is at the middle of its bottom edge, so that it stands on the
    /// ground and tilts around its feet.
    quad: Handle<Mesh>,
    /// A circle with radius 1, lying flat on the ground.
    shadow_mesh: Handle<Mesh>,
    shadow_material: Handle<StandardMaterial>,
    /// Plain white, shown while a unit flashes.
    flash_material: Handle<StandardMaterial>,
    /// One material per color, keyed by the color's sRGBA bytes.
    color_materials: HashMap<[u8; 4], Handle<StandardMaterial>>,
}

pub struct BillboardPlugin;

impl Plugin for BillboardPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(Startup, create_assets)
            .add_systems(Update, spawn_visuals)
            .add_systems(Update, flash_hit_units.in_set(GameSystems::Feedback))
            .add_systems(
                PostUpdate,
                (face_camera, keep_shadows_on_ground).before(TransformSystems::Propagate),
            );
    }
}

fn create_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let quad = Mesh::from(Rectangle::new(1.0, 1.0)).translated_by(Vec3::Y * 0.5);
    let shadow = Mesh::from(Circle::new(1.0))
        .rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));

    commands.insert_resource(BillboardAssets {
        quad: meshes.add(quad),
        shadow_mesh: meshes.add(shadow),
        shadow_material: materials.add(StandardMaterial {
            base_color: SHADOW_COLOR,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        flash_material: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Mask(0.5),
            unlit: true,
            ..default()
        }),
        color_materials: HashMap::new(),
    });
}

/// Gives every newly added [`UnitAppearance`] its billboard and shadow.
fn spawn_visuals(
    mut commands: Commands,
    mut assets: ResMut<BillboardAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    units: Query<(Entity, &UnitAppearance), Added<UnitAppearance>>,
) {
    for (unit, appearance) in &units {
        let key = appearance.color.to_srgba().to_u8_array();
        let material = assets
            .color_materials
            .entry(key)
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: appearance.color,
                    // Mask rather than Blend, so that sprites with transparent edges can be
                    // used later without sorting problems.
                    alpha_mode: AlphaMode::Mask(0.5),
                    unlit: true,
                    ..default()
                })
            })
            .clone();

        commands.entity(unit).with_children(|parent| {
            parent.spawn((
                Name::new("Billboard"),
                Billboard,
                Mesh3d(assets.quad.clone()),
                MeshMaterial3d(material),
                Transform::from_scale(appearance.size.extend(1.0)),
            ));
            parent.spawn((
                Name::new("Shadow"),
                Shadow,
                Mesh3d(assets.shadow_mesh.clone()),
                MeshMaterial3d(assets.shadow_material.clone()),
                Transform::from_xyz(0.0, SHADOW_HEIGHT, 0.0)
                    .with_scale(Vec3::splat(appearance.shadow_radius)),
            ));
        });
    }
}

/// Turns every billboard to face the camera.
///
/// With an orthographic camera, facing the camera means being parallel to the screen,
/// so every billboard gets the camera's rotation. Units themselves never rotate,
/// so the billboard's local rotation is its rotation in the world.
fn face_camera(
    camera: Query<&Transform, (With<MainCamera>, Without<Billboard>)>,
    mut billboards: Query<&mut Transform, With<Billboard>>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    for mut transform in &mut billboards {
        transform.rotation = camera.rotation;
    }
}

/// Shows the flash material on flashing units, and their own color again once the flash ends.
fn flash_hit_units(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<BillboardAssets>,
    mut units: Query<(Entity, &mut HitFlash, &UnitAppearance, &Children)>,
    mut billboards: Query<&mut MeshMaterial3d<StandardMaterial>, With<Billboard>>,
) {
    for (unit, mut flash, appearance, children) in &mut units {
        let finished = flash.0.tick(time.delta()).is_finished();
        let material = if finished {
            let key = appearance.color.to_srgba().to_u8_array();
            let Some(material) = assets.color_materials.get(&key) else {
                continue;
            };
            commands.entity(unit).remove::<HitFlash>();
            material
        } else {
            &assets.flash_material
        };
        for child in children.iter() {
            if let Ok(mut billboard) = billboards.get_mut(child) {
                billboard.0 = material.clone();
            }
        }
    }
}

/// Moves every shadow down to the ground, however high its unit is.
fn keep_shadows_on_ground(
    units: Query<&Transform, (With<UnitAppearance>, Without<Shadow>)>,
    mut shadows: Query<(&mut Transform, &ChildOf), With<Shadow>>,
) {
    for (mut transform, child_of) in &mut shadows {
        if let Ok(unit) = units.get(child_of.parent()) {
            transform.translation.y = SHADOW_HEIGHT - unit.translation.y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::ScenePlugin;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(20),
            ))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins((ScenePlugin, BillboardPlugin));
        app
    }

    fn appearance(color: Color) -> UnitAppearance {
        UnitAppearance {
            color,
            size: Vec2::new(1.0, 1.5),
            shadow_radius: 0.4,
        }
    }

    #[test]
    fn units_get_a_billboard_and_a_shadow() {
        let mut app = app();
        let unit = app
            .world_mut()
            .spawn((Transform::default(), appearance(Color::WHITE)))
            .id();
        app.update();

        let children = app.world().get::<Children>(unit).unwrap();
        assert_eq!(children.len(), 2);
        let has = |marker: fn(&World, Entity) -> bool| {
            children.iter().filter(|&c| marker(app.world(), c)).count()
        };
        assert_eq!(has(|w, e| w.get::<Billboard>(e).is_some()), 1);
        assert_eq!(has(|w, e| w.get::<Shadow>(e).is_some()), 1);
    }

    #[test]
    fn billboards_face_the_camera() {
        let mut app = app();
        app.world_mut()
            .spawn((Transform::default(), appearance(Color::WHITE)));
        app.update();
        app.update();

        let camera_rotation = app
            .world_mut()
            .query_filtered::<&Transform, With<MainCamera>>()
            .single(app.world())
            .unwrap()
            .rotation;
        let mut billboards = app
            .world_mut()
            .query_filtered::<&Transform, With<Billboard>>();
        for transform in billboards.iter(app.world()) {
            assert_eq!(transform.rotation, camera_rotation);
        }
    }

    #[test]
    fn shadows_stay_on_the_ground_below_flying_units() {
        let mut app = app();
        let unit = app
            .world_mut()
            .spawn((Transform::from_xyz(2.0, 5.0, 3.0), appearance(Color::WHITE)))
            .id();
        app.update();
        app.update();

        let children = app.world().get::<Children>(unit).unwrap().to_vec();
        let shadow = children
            .into_iter()
            .find(|&c| app.world().get::<Shadow>(c).is_some())
            .unwrap();
        let position = app
            .world()
            .get::<GlobalTransform>(shadow)
            .unwrap()
            .translation();
        assert!((position - Vec3::new(2.0, SHADOW_HEIGHT, 3.0)).length() < 1e-5);
    }

    fn billboard_material(app: &App, unit: Entity) -> Handle<StandardMaterial> {
        let children = app.world().get::<Children>(unit).unwrap();
        children
            .iter()
            .filter(|&c| app.world().get::<Billboard>(c).is_some())
            .find_map(|c| app.world().get::<MeshMaterial3d<StandardMaterial>>(c))
            .map(|m| m.0.clone())
            .unwrap()
    }

    #[test]
    fn hit_units_flash_white_and_then_return_to_their_color() {
        let mut app = app();
        let unit = app
            .world_mut()
            .spawn((Transform::default(), appearance(Color::srgb(1.0, 0.0, 0.0))))
            .id();
        app.update();
        let own_material = billboard_material(&app, unit);

        app.world_mut().entity_mut(unit).insert(HitFlash::default());
        app.update();
        let flash_material = app
            .world()
            .resource::<BillboardAssets>()
            .flash_material
            .clone();
        assert_eq!(billboard_material(&app, unit), flash_material);

        let frames = HIT_FLASH_DURATION.as_millis() / 20 + 2;
        for _ in 0..frames {
            app.update();
        }
        assert_eq!(billboard_material(&app, unit), own_material);
        assert!(app.world().get::<HitFlash>(unit).is_none());
    }

    #[test]
    fn units_of_the_same_color_share_a_material() {
        let mut app = app();
        let red = Color::srgb(1.0, 0.0, 0.0);
        let blue = Color::srgb(0.0, 0.0, 1.0);
        for color in [red, red, blue] {
            app.world_mut()
                .spawn((Transform::default(), appearance(color)));
        }
        app.update();

        assert_eq!(
            app.world()
                .resource::<BillboardAssets>()
                .color_materials
                .len(),
            2
        );
    }
}
