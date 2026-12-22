//! Units drawn as billboard quads with a circular shadow on the ground. A quad shows the
//! unit's sprite, or a plain color for units without one.
//!
//! Adding [`UnitAppearance`] to an entity gives it two children:
//! - a [`Billboard`] quad that always faces the camera, standing upright on the unit's
//!   position,
//! - a flat, round shadow on the ground beneath it, which stays on the ground even when
//!   the unit is above it.
//!
//! All quads share one mesh, and all units with the same sprite and color share one
//! material, so large swarms can be drawn in few batches. Sprites are pixel art, so they're
//! loaded with nearest filtering to stay crisp. If a sprite can't be loaded, its units fall
//! back to their color.
//!
//! Adding [`HitFlash`] to a unit makes its billboard flash white for a moment, and
//! [`Pose`] makes something other than a standing unit out of it, such as a spinning bone.
//! Units with a see-through color are blended with what's behind them.

use std::collections::HashMap;

use bevy::{
    asset::AssetLoadFailedEvent,
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

use crate::{GameSystems, configure_game_systems, scene::MainCamera};

/// How a unit looks. Gameplay code adds this to a unit; [`BillboardPlugin`] does the rest.
///
/// It brings along the [`Transform`] and [`Visibility`] that its rendered children need from
/// their parent.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Transform, Visibility)]
pub struct UnitAppearance {
    /// The sprite's path in the assets folder, if the unit type has one.
    pub sprite: Option<&'static str>,
    /// Tints the sprite, so white sprites can be colored. Units without a sprite, or whose
    /// sprite can't be loaded, show this color as a plain quad.
    pub color: Color,
    /// Width and height of the quad, in world units.
    pub size: Vec2,
    /// Radius of the shadow on the ground, in world units.
    pub shadow_radius: f32,
}

/// How a billboard is held, for things that don't stand on their feet. Both poses are
/// centered on the entity's position and turned counterclockwise by an angle in radians.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub enum Pose {
    /// Facing the camera, turned on screen. Close to the ground, it's lifted enough that no
    /// part of it sinks in.
    Spinning(f32),
    /// Flat on the ground, turned around the vertical axis.
    Lying(f32),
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
/// Height of things lying flat on the ground, just above the shadows.
const LYING_HEIGHT: f32 = 0.04;
const SHADOW_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.35);
/// Sprites are tinted with this while they flash. Values far above 1 make even dark pixels
/// show up as almost white.
const SPRITE_FLASH_TINT: LinearRgba = LinearRgba::new(20.0, 20.0, 20.0, 1.0);

/// Identifies a material that units share: their sprite, and their color in sRGBA bytes.
type MaterialKey = (Option<&'static str>, [u8; 4]);

fn material_key(appearance: &UnitAppearance) -> MaterialKey {
    (appearance.sprite, appearance.color.to_srgba().to_u8_array())
}

/// Meshes and materials shared by all billboards and shadows.
#[derive(Resource)]
struct BillboardAssets {
    /// A 1×1 quad whose origin is at the middle of its bottom edge, so that it stands on the
    /// ground and tilts around its feet.
    quad: Handle<Mesh>,
    /// A circle with radius 1, lying flat on the ground.
    shadow_mesh: Handle<Mesh>,
    shadow_material: Handle<StandardMaterial>,
    /// Plain white, shown while a unit without a sprite flashes.
    flash_material: Handle<StandardMaterial>,
    /// One material per combination of sprite and color.
    unit_materials: HashMap<MaterialKey, Handle<StandardMaterial>>,
    /// The sprite in white, shown while a unit with that sprite flashes.
    sprite_flash_materials: HashMap<&'static str, Handle<StandardMaterial>>,
    sprites: HashMap<&'static str, Handle<Image>>,
}

impl BillboardAssets {
    /// The material a unit normally shows.
    fn unit_material(&self, appearance: &UnitAppearance) -> Option<&Handle<StandardMaterial>> {
        self.unit_materials.get(&material_key(appearance))
    }

    /// The material a unit shows while it flashes.
    fn flash_material(&self, appearance: &UnitAppearance) -> &Handle<StandardMaterial> {
        appearance
            .sprite
            .and_then(|sprite| self.sprite_flash_materials.get(sprite))
            .unwrap_or(&self.flash_material)
    }
}

pub struct BillboardPlugin;

impl Plugin for BillboardPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(Startup, create_assets)
            .add_systems(Update, spawn_visuals)
            .add_systems(
                Update,
                fall_back_to_colors.run_if(resource_exists::<Assets<Image>>),
            )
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
        unit_materials: HashMap::new(),
        sprite_flash_materials: HashMap::new(),
        sprites: HashMap::new(),
    });
}

/// Loads a sprite with nearest filtering, unless it's loaded already. Without image support,
/// such as in headless tests, there are no sprites.
fn load_sprite(
    assets: &mut BillboardAssets,
    server: Option<&AssetServer>,
    images_supported: bool,
    path: &'static str,
) -> Option<Handle<Image>> {
    if let Some(sprite) = assets.sprites.get(path) {
        return Some(sprite.clone());
    }
    let server = server.filter(|_| images_supported)?;
    let sprite = server
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.sampler = ImageSampler::nearest();
        })
        .load(path);
    assets.sprites.insert(path, sprite.clone());
    Some(sprite)
}

/// The material of a billboard showing `sprite` tinted with `color`, or just the color.
fn billboard_material(sprite: Option<Handle<Image>>, color: Color) -> StandardMaterial {
    let see_through = color.alpha() < 1.0;
    StandardMaterial {
        base_color: color,
        base_color_texture: sprite,
        // Mask rather than Blend where possible, so that transparent sprite pixels don't
        // cause sorting problems.
        alpha_mode: if see_through {
            AlphaMode::Blend
        } else {
            AlphaMode::Mask(0.5)
        },
        // Shadows are see-through too. This draws the unit after the shadow at its feet.
        depth_bias: if see_through { 0.5 } else { 0.0 },
        unlit: true,
        ..default()
    }
}

/// Gives every newly added [`UnitAppearance`] its billboard and shadow.
fn spawn_visuals(
    mut commands: Commands,
    mut assets: ResMut<BillboardAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    server: Option<Res<AssetServer>>,
    images: Option<Res<Assets<Image>>>,
    units: Query<(Entity, &UnitAppearance), Added<UnitAppearance>>,
) {
    for (unit, appearance) in &units {
        let material = match assets.unit_material(appearance) {
            Some(material) => material.clone(),
            None => {
                let sprite = appearance.sprite.and_then(|path| {
                    load_sprite(&mut assets, server.as_deref(), images.is_some(), path)
                        .map(|sprite| (path, sprite))
                });
                let material = match sprite {
                    Some((path, sprite)) => {
                        let flash = materials.add(billboard_material(
                            Some(sprite.clone()),
                            SPRITE_FLASH_TINT.into(),
                        ));
                        assets.sprite_flash_materials.insert(path, flash);
                        materials.add(billboard_material(Some(sprite), appearance.color))
                    }
                    None => materials.add(billboard_material(None, appearance.color)),
                };
                assets
                    .unit_materials
                    .insert(material_key(appearance), material.clone());
                material
            }
        };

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

/// Stands every billboard upright, facing the camera, unless it has another [`Pose`].
///
/// A quad parallel to the screen would lean back with the camera, and the top of a unit
/// standing in front of the castle would sink into the wall. An upright quad doesn't, and
/// stretched by how much the camera foreshortens upright things, it looks exactly the same
/// on screen with an orthographic camera.
fn face_camera(
    camera: Query<&Transform, (With<MainCamera>, Without<Billboard>)>,
    units: Query<(&UnitAppearance, &Transform, Option<&Pose>), Without<Billboard>>,
    mut billboards: Query<(&mut Transform, &ChildOf), With<Billboard>>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    for (mut transform, child_of) in &mut billboards {
        let Ok((appearance, unit, pose)) = units.get(child_of.parent()) else {
            continue;
        };
        let size = appearance.size;
        *transform = match pose {
            None => upright_billboard(camera.rotation, size, 0.0),
            Some(Pose::Spinning(angle)) => {
                let quad = upright_billboard(camera.rotation, size, *angle);
                // How far the quad reaches down from its center.
                let reach = ((quad.rotation * Vec3::X).y.abs() * quad.scale.x
                    + (quad.rotation * Vec3::Y).y.abs() * quad.scale.y)
                    / 2.0;
                centered(quad, (reach - unit.translation.y).max(0.0))
            }
            Some(Pose::Lying(angle)) => {
                let flat = Quat::from_rotation_y(*angle)
                    * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
                let quad = Transform::from_rotation(flat).with_scale(size.extend(1.0));
                centered(quad, LYING_HEIGHT)
            }
        };
    }
}

/// Moves a quad, whose origin is at the middle of its bottom edge, so that its center is
/// `height` above the unit's position.
fn centered(quad: Transform, height: f32) -> Transform {
    let center = quad.transform_point(Vec3::Y * 0.5);
    quad.with_translation(Vec3::Y * height - center)
}

/// An upright billboard of `size` that looks, from a camera with rotation `camera`, like a
/// quad parallel to the screen, turned counterclockwise by `angle` on screen.
fn upright_billboard(camera: Quat, size: Vec2, angle: f32) -> Transform {
    let up = camera * Vec3::Y;
    let toward_camera = (camera * Vec3::Z).with_y(0.0).normalize_or(Vec3::Z);
    let facing = Quat::from_rotation_arc(Vec3::Z, toward_camera);
    // How much shorter upright things look on screen than they are.
    let foreshortening = up.y.max(0.05);

    // Where the billboard's top points on screen, and where that is on the upright quad.
    let on_screen = Vec2::from_angle(angle).rotate(Vec2::Y);
    let upright = Vec2::new(on_screen.x, on_screen.y / foreshortening);
    // Turning by `turn` around the quad's Z axis takes its top, (0, 1), to
    // (-sin turn, cos turn).
    let turn = (-upright.x).atan2(upright.y);
    Transform::from_rotation(facing * Quat::from_rotation_z(turn)).with_scale(Vec3::new(
        size.x,
        size.y * upright.length(),
        1.0,
    ))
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
            let Some(material) = assets.unit_material(appearance) else {
                continue;
            };
            commands.entity(unit).remove::<HitFlash>();
            material
        } else {
            assets.flash_material(appearance)
        };
        for child in children.iter() {
            if let Ok(mut billboard) = billboards.get_mut(child) {
                billboard.0 = material.clone();
            }
        }
    }
}

/// When a sprite can't be loaded, shows its units' colors instead, so they don't turn
/// invisible.
fn fall_back_to_colors(
    mut failed: MessageReader<AssetLoadFailedEvent<Image>>,
    assets: Option<Res<BillboardAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(assets) = assets else {
        failed.clear();
        return;
    };
    for failure in failed.read() {
        let Some((&path, _)) = assets
            .sprites
            .iter()
            .find(|(_, sprite)| sprite.id() == failure.id)
        else {
            continue;
        };
        let affected = assets
            .unit_materials
            .iter()
            .filter(|((sprite, _), _)| *sprite == Some(path))
            .map(|((_, color), material)| {
                (
                    material,
                    Color::srgba_u8(color[0], color[1], color[2], color[3]),
                )
            })
            .chain(
                assets
                    .sprite_flash_materials
                    .get(path)
                    .map(|material| (material, Color::WHITE)),
            );
        for (material, color) in affected {
            if let Some(mut material) = materials.get_mut(material) {
                material.base_color_texture = None;
                material.base_color = color;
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
            sprite: None,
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

    fn camera_rotation(app: &mut App) -> Quat {
        app.world_mut()
            .query_filtered::<&Transform, With<MainCamera>>()
            .single(app.world())
            .unwrap()
            .rotation
    }

    fn billboard(app: &App, unit: Entity) -> Entity {
        let children = app.world().get::<Children>(unit).unwrap().to_vec();
        children
            .into_iter()
            .find(|&c| app.world().get::<Billboard>(c).is_some())
            .unwrap()
    }

    /// Where a point of the billboard's quad ends up in the world. The quad reaches from
    /// -0.5 to 0.5 across and from 0 to 1 up.
    fn quad_point(app: &App, billboard: Entity, point: Vec2) -> Vec3 {
        app.world()
            .get::<GlobalTransform>(billboard)
            .unwrap()
            .transform_point(point.extend(0.0))
    }

    #[test]
    fn billboards_stand_upright_facing_the_camera() {
        let mut app = app();
        let unit = app
            .world_mut()
            .spawn((Transform::default(), appearance(Color::WHITE)))
            .id();
        app.update();
        app.update();

        let camera = camera_rotation(&mut app);
        let rotation = app
            .world()
            .get::<Transform>(billboard(&app, unit))
            .unwrap()
            .rotation;
        assert!((rotation * Vec3::Y).abs_diff_eq(Vec3::Y, 1e-5), "upright");
        let toward_camera = (camera * Vec3::Z).with_y(0.0).normalize();
        assert!(
            (rotation * Vec3::Z).abs_diff_eq(toward_camera, 1e-5),
            "facing the camera"
        );
    }

    #[test]
    fn upright_billboards_look_as_tall_on_screen_as_their_size() {
        let mut app = app();
        let unit = app
            .world_mut()
            .spawn((Transform::default(), appearance(Color::WHITE)))
            .id();
        app.update();
        app.update();

        let up = camera_rotation(&mut app) * Vec3::Y;
        let billboard = billboard(&app, unit);
        let bottom = quad_point(&app, billboard, Vec2::ZERO);
        let top = quad_point(&app, billboard, Vec2::Y);
        let height_on_screen = (top - bottom).dot(up);
        assert!((height_on_screen - appearance(Color::WHITE).size.y).abs() < 1e-4);
    }

    #[test]
    fn units_in_front_of_the_castle_stay_outside_its_wall() {
        let mut app = app();
        // Pressed against the wall on the side facing the camera.
        let radius = crate::castle::CASTLE_RADIUS;
        let unit = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0.0, 0.0, radius + 0.5),
                UnitAppearance {
                    size: Vec2::new(1.0, 2.0),
                    ..appearance(Color::WHITE)
                },
            ))
            .id();
        app.update();
        app.update();

        let billboard = billboard(&app, unit);
        for corner in [
            Vec2::new(-0.5, 0.0),
            Vec2::new(0.5, 1.0),
            Vec2::new(0.0, 1.0),
        ] {
            let point = quad_point(&app, billboard, corner);
            assert!(
                point.with_y(0.0).length() >= radius,
                "{corner} is at {point}"
            );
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

    fn material_handle(app: &App, unit: Entity) -> Handle<StandardMaterial> {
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
        let own_material = material_handle(&app, unit);

        app.world_mut().entity_mut(unit).insert(HitFlash::default());
        app.update();
        let flash_material = app
            .world()
            .resource::<BillboardAssets>()
            .flash_material
            .clone();
        assert_eq!(material_handle(&app, unit), flash_material);

        let frames = HIT_FLASH_DURATION.as_millis() / 20 + 2;
        for _ in 0..frames {
            app.update();
        }
        assert_eq!(material_handle(&app, unit), own_material);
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
                .unit_materials
                .len(),
            2
        );
    }

    /// An app that loads images, from the game's assets folder.
    fn app_with_images() -> App {
        let mut app = app();
        // Bevy's renderer registers the image loader once it knows the GPU. Without one, the
        // test registers it.
        app.add_plugins(bevy::image::ImagePlugin::default())
            .register_asset_loader(bevy::image::ImageLoader::new(
                bevy::image::CompressedImageFormats::NONE,
            ));
        app.update();
        app
    }

    fn sprite_appearance(path: &'static str, color: Color) -> UnitAppearance {
        UnitAppearance {
            sprite: Some(path),
            ..appearance(color)
        }
    }

    fn material(app: &App, unit: Entity) -> &StandardMaterial {
        let handle = material_handle(app, unit);
        app.world()
            .resource::<Assets<StandardMaterial>>()
            .get(&handle)
            .unwrap()
    }

    /// Runs frames until `done`, giving the asset server time to load files.
    fn update_until(app: &mut App, done: impl Fn(&App) -> bool) {
        for _ in 0..500 {
            app.update();
            if done(app) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("timed out");
    }

    #[test]
    fn sprites_load_with_nearest_filtering() {
        let mut app = app_with_images();
        let unit = app
            .world_mut()
            .spawn(sprite_appearance("sprites/slime.png", Color::BLACK))
            .id();
        app.update();

        let sprite = material(&app, unit).base_color_texture.clone().unwrap();
        assert_eq!(
            material(&app, unit).base_color,
            Color::BLACK,
            "tinted with the unit's color"
        );
        update_until(&mut app, |app| {
            app.world().resource::<Assets<Image>>().contains(&sprite)
        });
        let image = app
            .world()
            .resource::<Assets<Image>>()
            .get(&sprite)
            .unwrap();
        assert_eq!(image.sampler, ImageSampler::nearest());
    }

    #[test]
    fn units_with_a_missing_sprite_show_their_color() {
        let mut app = app_with_images();
        let red = Color::srgb(1.0, 0.0, 0.0);
        let unit = app
            .world_mut()
            .spawn(sprite_appearance("sprites/missing.png", red))
            .id();
        app.update();
        assert!(material(&app, unit).base_color_texture.is_some());

        update_until(&mut app, |app| {
            material(app, unit).base_color_texture.is_none()
        });
        assert_eq!(material(&app, unit).base_color, red);
    }

    #[test]
    fn sprites_flash_with_their_own_shape() {
        let mut app = app_with_images();
        let unit = app
            .world_mut()
            .spawn(sprite_appearance("sprites/coin.png", Color::BLACK))
            .id();
        app.update();
        let sprite = material(&app, unit).base_color_texture.clone();

        app.world_mut().entity_mut(unit).insert(HitFlash::default());
        app.update();

        let flashing = material(&app, unit);
        assert_eq!(flashing.base_color_texture, sprite);
        assert_eq!(flashing.base_color, Color::from(SPRITE_FLASH_TINT));
    }

    fn posed_billboard(app: &mut App, pose: Pose) -> Entity {
        let unit = app
            .world_mut()
            .spawn((
                Transform::from_xyz(3.0, 2.0, 1.0),
                appearance(Color::WHITE),
                pose,
            ))
            .id();
        app.update();
        app.update();
        billboard(app, unit)
    }

    #[test]
    fn spinning_billboards_turn_on_screen_around_their_center() {
        let mut app = app();
        // A quarter turn counterclockwise points the top to the left of the screen.
        let quad = posed_billboard(&mut app, Pose::Spinning(std::f32::consts::FRAC_PI_2));

        let center = quad_point(&app, quad, Vec2::new(0.0, 0.5));
        assert!(
            center.abs_diff_eq(Vec3::new(3.0, 2.0, 1.0), 1e-4),
            "{center}"
        );
        let up = quad_point(&app, quad, Vec2::Y) - quad_point(&app, quad, Vec2::ZERO);
        let camera = camera_rotation(&mut app);
        let on_screen = Vec2::new(up.dot(camera * Vec3::X), up.dot(camera * Vec3::Y));
        assert!(
            on_screen.normalize().abs_diff_eq(Vec2::NEG_X, 1e-4),
            "{on_screen}"
        );
    }

    #[test]
    fn spinning_billboards_dont_sink_into_the_ground() {
        let mut app = app();
        for angle in [0.0, 0.8, 1.6, 2.9] {
            let unit = app
                .world_mut()
                .spawn((
                    Transform::default(),
                    appearance(Color::WHITE),
                    Pose::Spinning(angle),
                ))
                .id();
            app.update();
            app.update();

            let quad = billboard(&app, unit);
            let lowest = [(-0.5, 0.0), (0.5, 0.0), (-0.5, 1.0), (0.5, 1.0)]
                .map(|(x, y)| quad_point(&app, quad, Vec2::new(x, y)).y)
                .into_iter()
                .fold(f32::MAX, f32::min);
            assert!(lowest.abs() < 1e-4, "{angle}: {lowest}");
        }
    }

    #[test]
    fn lying_billboards_are_flat_and_face_up() {
        let mut app = app();
        let quad = posed_billboard(&mut app, Pose::Lying(0.7));

        for corner in [Vec2::new(-0.5, 0.0), Vec2::new(0.5, 1.0)] {
            let point = quad_point(&app, quad, corner);
            assert!((point.y - 2.0 - LYING_HEIGHT).abs() < 1e-4, "{point}");
        }
        let facing = app.world().get::<Transform>(quad).unwrap().rotation * Vec3::Z;
        assert!(facing.abs_diff_eq(Vec3::Y, 1e-5), "{facing}");
    }

    #[test]
    fn see_through_units_are_blended() {
        let mut app = app();
        let mut spawn = |color| {
            let unit = app
                .world_mut()
                .spawn((Transform::default(), appearance(color)))
                .id();
            app.update();
            material(&app, unit).alpha_mode
        };

        assert_eq!(spawn(Color::srgba(1.0, 1.0, 1.0, 0.5)), AlphaMode::Blend);
        assert_eq!(spawn(Color::WHITE), AlphaMode::Mask(0.5));
    }
}
