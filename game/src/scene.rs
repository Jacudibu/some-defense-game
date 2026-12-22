//! The scene: the ground plane, the camera and the lighting. The castle is in
//! [`crate::castle`]. The camera stays in place, but zooms out as the castle moves up through
//! its tiers.
//!
//! The world is 3D. Everything moves on the ground plane, which is the XZ plane at `y = 0`,
//! and the castle sits at the origin.

use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    GameState, configure_game_systems,
    tiers::{CurrentTier, RITUAL_CIRCLE, reset_tier},
};

/// Width and depth of the square ground plane, in world units. It covers the view of every
/// tier.
pub const GROUND_SIZE: f32 = 160.0;

/// The camera always shows at least the tier's view height, and this many times as much in
/// width. It shows more than that on one axis, depending on the window's aspect ratio.
const VIEW_ASPECT_RATIO: f32 = 4.0 / 3.0;
/// How quickly the camera zooms to a new view. Higher values make it faster.
const ZOOM_SPEED: f32 = 2.5;
/// Once the view is this close to its new height, it stops zooming.
const ZOOM_TOLERANCE: f32 = 0.02;
/// How steeply the camera looks down at the ground, in degrees. 90 would be straight down.
const CAMERA_PITCH_DEGREES: f32 = 50.0;
/// Distance of the camera from the castle. With an orthographic camera, this doesn't change
/// the size of anything on screen. It only has to keep the whole scene between the clipping
/// planes.
const CAMERA_DISTANCE: f32 = 60.0;

/// Marks the ground plane.
#[derive(Component)]
pub struct Ground;

/// Marks the game's main camera.
#[derive(Component)]
pub struct MainCamera;

/// The view height the camera shows at least right now, in world units.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Zoom(pub f32);

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(Startup, (spawn_ground, spawn_camera, spawn_lights))
            .add_systems(OnEnter(GameState::Playing), reset_zoom.after(reset_tier))
            .add_systems(Update, zoom_to_tier);
    }
}

fn spawn_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Name::new("Ground"),
        Ground,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(GROUND_SIZE, GROUND_SIZE))),
        MeshMaterial3d(materials.add(Color::srgb(0.30, 0.45, 0.25))),
    ));
}

/// Shows at least `height` world units from bottom to top.
fn scaling_mode(height: f32) -> ScalingMode {
    ScalingMode::AutoMin {
        min_width: height * VIEW_ASPECT_RATIO,
        min_height: height,
    }
}

/// Zooms smoothly toward the current tier's view.
fn zoom_to_tier(
    time: Res<Time>,
    tier: Res<CurrentTier>,
    mut cameras: Query<(&mut Zoom, &mut Projection)>,
) {
    let target = tier.definition().view_height;
    let step = 1.0 - (-ZOOM_SPEED * time.delta_secs()).exp();
    for (mut zoom, mut projection) in &mut cameras {
        if zoom.0 == target {
            continue;
        }
        let height = zoom.0.lerp(target, step);
        let arrived = (target - height).abs() < ZOOM_TOLERANCE;
        set_zoom(
            &mut zoom,
            &mut projection,
            if arrived { target } else { height },
        );
    }
}

/// A new run starts zoomed in again right away.
fn reset_zoom(tier: Res<CurrentTier>, mut cameras: Query<(&mut Zoom, &mut Projection)>) {
    for (mut zoom, mut projection) in &mut cameras {
        set_zoom(&mut zoom, &mut projection, tier.definition().view_height);
    }
}

fn set_zoom(zoom: &mut Zoom, projection: &mut Projection, height: f32) {
    zoom.0 = height;
    if let Projection::Orthographic(projection) = projection {
        projection.scaling_mode = scaling_mode(height);
    }
}

fn spawn_camera(mut commands: Commands, tier: Res<CurrentTier>) {
    let height = tier.definition().view_height;
    commands.spawn((
        Name::new("Main camera"),
        MainCamera,
        Zoom(height),
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: scaling_mode(height),
            ..OrthographicProjection::default_3d()
        }),
        camera_transform(),
    ));
}

/// Half the width and depth of the ground the camera shows, on the X and Z axes, or `None`
/// if the camera hasn't measured the window yet.
pub fn visible_ground_half_size(projection: &Projection) -> Option<Vec2> {
    let Projection::Orthographic(projection) = projection else {
        return None;
    };
    let size = projection.area.size();
    // The view is never smaller than its minimum size, unless it hasn't been measured.
    let smallest = RITUAL_CIRCLE.view_height - 0.01;
    if size.x < smallest * VIEW_ASPECT_RATIO && size.y < smallest {
        return None;
    }
    Some(Vec2::new(size.x, ground_depth(size.y)) / 2.0)
}

/// How much ground, on the Z axis, something that's `height` world units tall on screen covers.
/// The camera looks down at an angle, so that's more than its height.
pub fn ground_depth(height: f32) -> f32 {
    height / CAMERA_PITCH_DEGREES.to_radians().sin()
}

/// Like [`visible_ground_half_size`], but for the view the camera is zooming to with the
/// given tier `view_height`. It's never smaller than what the camera shows already.
pub fn upcoming_ground_half_size(
    projection: &Projection,
    zoom: Zoom,
    view_height: f32,
) -> Option<Vec2> {
    let growth = (view_height / zoom.0).max(1.0);
    visible_ground_half_size(projection).map(|size| size * growth)
}

/// Places the camera south of the castle, looking north and down at it.
fn camera_transform() -> Transform {
    let pitch = CAMERA_PITCH_DEGREES.to_radians();
    let position = Vec3::new(0.0, pitch.sin(), pitch.cos()) * CAMERA_DISTANCE;
    Transform::from_translation(position).looking_at(Vec3::ZERO, Vec3::Y)
}

fn spawn_lights(mut commands: Commands) {
    commands.insert_resource(GlobalAmbientLight {
        brightness: 400.0,
        ..default()
    });
    commands.spawn((
        Name::new("Sun"),
        DirectionalLight {
            illuminance: 8_000.0,
            ..default()
        },
        Transform::from_xyz(-20.0, 40.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiers::Tier;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    /// Builds a headless app with just enough plugins to run the scene's startup systems.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins(ScenePlugin);
        app.update();
        app
    }

    #[test]
    fn spawns_one_ground_plane() {
        let mut app = app();
        let count = app
            .world_mut()
            .query_filtered::<(), With<Ground>>()
            .iter(app.world())
            .count();

        assert_eq!(count, 1);
    }

    fn zoom(app: &mut App) -> (f32, f32) {
        let (zoom, projection) = app
            .world_mut()
            .query::<(&Zoom, &Projection)>()
            .single(app.world())
            .unwrap();
        let Projection::Orthographic(projection) = projection else {
            panic!("not orthographic");
        };
        let ScalingMode::AutoMin { min_height, .. } = projection.scaling_mode else {
            panic!("not scaling with the window");
        };
        (zoom.0, min_height)
    }

    #[test]
    fn the_view_grows_smoothly_with_the_tier_and_resets_with_the_run() {
        let mut app = app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )));
        let start = RITUAL_CIRCLE.view_height;
        assert_eq!(zoom(&mut app), (start, start));

        let target = Tier::Keep.definition().view_height;
        app.insert_resource(CurrentTier(Tier::Keep));
        app.update();
        app.update();
        let (height, _) = zoom(&mut app);
        assert!(height > start && height < target, "{height}");

        for _ in 0..100 {
            app.update();
        }
        assert_eq!(zoom(&mut app), (target, target), "it stops there");

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }
        assert_eq!(zoom(&mut app), (start, start));
    }

    #[test]
    fn camera_is_orthographic_and_looks_down_at_the_castle() {
        let mut app = app();
        let mut cameras = app
            .world_mut()
            .query_filtered::<(&Projection, &Transform), With<MainCamera>>();
        let (projection, transform) = cameras.single(app.world()).unwrap();

        assert!(matches!(projection, Projection::Orthographic(_)));
        assert!(transform.translation.y > 0.0, "camera is above the ground");
        let forward = transform.forward();
        assert!(forward.y < 0.0, "camera looks down");
        // The castle is in the middle of the view.
        let to_castle = (Vec3::ZERO - transform.translation).normalize();
        assert!(forward.dot(to_castle) > 0.999);
    }
}
