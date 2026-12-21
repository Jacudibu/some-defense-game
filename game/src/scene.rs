//! The static scene: the ground plane, the castle, the camera and the lighting.
//!
//! The world is 3D. Everything moves on the ground plane, which is the XZ plane at `y = 0`,
//! and the castle sits at the origin.

use bevy::{camera::ScalingMode, prelude::*};

/// Width and depth of the square ground plane, in world units.
pub const GROUND_SIZE: f32 = 80.0;
/// Radius of the castle cylinder. This is also its collision radius (see ADR 0002).
pub const CASTLE_RADIUS: f32 = 4.0;
/// Height of the castle cylinder.
pub const CASTLE_HEIGHT: f32 = 3.0;

/// The smallest area of the world the camera always shows, in world units.
/// The camera shows more than this on the wider axis, depending on the window's aspect ratio.
const VIEW_MIN_WIDTH: f32 = 40.0;
const VIEW_MIN_HEIGHT: f32 = 30.0;
/// How steeply the camera looks down at the ground, in degrees. 90 would be straight down.
const CAMERA_PITCH_DEGREES: f32 = 50.0;
/// Distance of the camera from the castle. With an orthographic camera, this doesn't change
/// the size of anything on screen. It only has to keep the whole scene between the clipping planes.
const CAMERA_DISTANCE: f32 = 60.0;

/// Marks the castle in the center of the plain.
#[derive(Component)]
pub struct Castle;

/// Marks the ground plane.
#[derive(Component)]
pub struct Ground;

/// Marks the game's main camera.
#[derive(Component)]
pub struct MainCamera;

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (spawn_ground, spawn_castle, spawn_camera, spawn_lights),
        );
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

fn spawn_castle(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Name::new("Castle"),
        Castle,
        Mesh3d(meshes.add(Cylinder::new(CASTLE_RADIUS, CASTLE_HEIGHT))),
        MeshMaterial3d(materials.add(Color::srgb(0.55, 0.52, 0.50))),
        // A cylinder mesh is centered on its origin, so lift it to stand on the ground.
        Transform::from_xyz(0.0, CASTLE_HEIGHT / 2.0, 0.0),
    ));
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Main camera"),
        MainCamera,
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: VIEW_MIN_WIDTH,
                min_height: VIEW_MIN_HEIGHT,
            },
            ..OrthographicProjection::default_3d()
        }),
        camera_transform(),
    ));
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
    fn spawns_one_castle_standing_on_the_ground_at_the_center() {
        let mut app = app();
        let mut castles = app.world_mut().query_filtered::<&Transform, With<Castle>>();
        let transforms: Vec<_> = castles.iter(app.world()).collect();

        assert_eq!(transforms.len(), 1);
        let translation = transforms[0].translation;
        assert_eq!(translation.with_y(0.0), Vec3::ZERO);
        // The bottom of the cylinder touches the ground.
        assert_eq!(translation.y - CASTLE_HEIGHT / 2.0, 0.0);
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
