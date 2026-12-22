//! Every [`Unit`] gets a slightly random size when it appears, so crowds look less like
//! copies of one another. The size applies to the whole unit: its billboard, its shadow and
//! its collider, if it has one. Souls and bones aren't units, so they keep their size.

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    Unit,
    billboard::UnitAppearance,
    collision::Collider,
    random::{GameRng, RandomPlugin},
};

/// Units are scaled by a random factor between 1 minus and 1 plus this.
pub const SIZE_VARIATION: f32 = 0.1;

pub struct UnitSizesPlugin;

impl Plugin for UnitSizesPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<RandomPlugin>() {
            app.add_plugins(RandomPlugin);
        }
        app.add_observer(randomize_size);
    }
}

/// Scales a new unit as soon as it appears, before anything reads its size.
fn randomize_size(
    add: On<Add<Unit>>,
    mut units: Query<(&mut UnitAppearance, Option<&mut Collider>)>,
    mut rng: ResMut<GameRng>,
) {
    let Ok((mut appearance, collider)) = units.get_mut(add.entity) else {
        return;
    };
    let scale = rng.random_range(1.0 - SIZE_VARIATION..=1.0 + SIZE_VARIATION);
    appearance.size *= scale;
    appearance.shadow_radius *= scale;
    if let Some(mut collider) = collider {
        collider.radius *= scale;
        collider.height *= scale;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monster_kinds::{GREEN_SLIME, MonsterKind};
    use crate::{
        monsters::monster,
        skeleton_archers::{BONE_DAMAGE, BONE_RADIUS, bone},
        souls::soul,
    };

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(6))
            .add_plugins((MinimalPlugins, UnitSizesPlugin));
        app
    }

    fn monster_scale(app: &App, entity: Entity) -> f32 {
        app.world().get::<Collider>(entity).unwrap().radius / GREEN_SLIME.radius
    }

    #[test]
    fn units_get_random_sizes_within_the_range() {
        let mut app = app();
        let monsters: Vec<Entity> = (0..50)
            .map(|_| {
                app.world_mut()
                    .spawn(monster(MonsterKind::GreenSlime, Vec3::ZERO))
                    .id()
            })
            .collect();

        let scales: Vec<f32> = monsters.iter().map(|&m| monster_scale(&app, m)).collect();
        for scale in &scales {
            assert!((1.0 - SIZE_VARIATION - 1e-5..=1.0 + SIZE_VARIATION + 1e-5).contains(scale));
        }
        let lowest = scales.iter().copied().fold(f32::MAX, f32::min);
        let highest = scales.iter().copied().fold(f32::MIN, f32::max);
        assert!(highest - lowest > SIZE_VARIATION, "sizes vary: {scales:?}");
    }

    #[test]
    fn the_whole_unit_scales_together() {
        let mut app = app();
        let unit = app
            .world_mut()
            .spawn(monster(MonsterKind::GreenSlime, Vec3::ZERO))
            .id();
        let scale = monster_scale(&app, unit);

        let collider = app.world().get::<Collider>(unit).unwrap();
        let appearance = app.world().get::<UnitAppearance>(unit).unwrap();
        assert!((collider.height - GREEN_SLIME.height * scale).abs() < 1e-5);
        assert!((appearance.size.y - GREEN_SLIME.height * scale).abs() < 1e-5);
        assert!((appearance.shadow_radius / scale - GREEN_SLIME.height / 2.0).abs() < 1e-5);
    }

    #[test]
    fn skeleton_archers_get_random_sizes_too() {
        let mut app = app();
        let sizes: Vec<f32> = (0..20)
            .map(|_| {
                let skeleton_archer = app
                    .world_mut()
                    .spawn(crate::skeleton_archers::skeleton_archer(
                        0.0,
                        1.0,
                        &crate::tiers::CASTLE,
                    ))
                    .id();
                app.world()
                    .get::<UnitAppearance>(skeleton_archer)
                    .unwrap()
                    .size
                    .y
            })
            .collect();

        let lowest = sizes.iter().copied().fold(f32::MAX, f32::min);
        let highest = sizes.iter().copied().fold(f32::MIN, f32::max);
        assert!(highest > lowest, "sizes vary: {sizes:?}");
    }

    #[test]
    fn souls_and_bones_keep_their_size() {
        let mut app = app();
        let soul = app.world_mut().spawn(soul(Vec3::ZERO)).id();
        let expected = crate::souls::SOUL_RADIUS * 2.0;
        assert_eq!(
            app.world().get::<UnitAppearance>(soul).unwrap().size,
            Vec2::splat(expected)
        );

        let bone = app
            .world_mut()
            .spawn(bone(Vec3::Y, Vec3::X, BONE_DAMAGE))
            .id();
        assert_eq!(
            app.world().get::<Collider>(bone).unwrap().radius,
            BONE_RADIUS
        );
    }
}
