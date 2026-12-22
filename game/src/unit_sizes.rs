//! Every unit gets a slightly random size when it appears, so crowds look less like copies of
//! one another. The size applies to the whole unit: its billboard, its shadow and its
//! collider. Coins and arrows have no random size.

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    billboard::UnitAppearance,
    collision::Collider,
    combat::Projectile,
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

/// Scales a new unit as soon as it appears, before anything reads its size. Units are what
/// has both a look and a collider; projectiles are left as they are.
fn randomize_size(
    add: On<Add<UnitAppearance>>,
    mut units: Query<(&mut UnitAppearance, &mut Collider), Without<Projectile>>,
    mut rng: ResMut<GameRng>,
) {
    let Ok((mut appearance, mut collider)) = units.get_mut(add.entity) else {
        return;
    };
    let scale = rng.random_range(1.0 - SIZE_VARIATION..=1.0 + SIZE_VARIATION);
    appearance.size *= scale;
    appearance.shadow_radius *= scale;
    collider.radius *= scale;
    collider.height *= scale;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        archers::{ARROW_DAMAGE, ARROW_RADIUS, arrow},
        gold::coin,
        monsters::{MONSTER_HEIGHT, MONSTER_RADIUS, monster},
    };

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(6))
            .add_plugins((MinimalPlugins, UnitSizesPlugin));
        app
    }

    fn monster_scale(app: &App, entity: Entity) -> f32 {
        app.world().get::<Collider>(entity).unwrap().radius / MONSTER_RADIUS
    }

    #[test]
    fn units_get_random_sizes_within_the_range() {
        let mut app = app();
        let monsters: Vec<Entity> = (0..50)
            .map(|_| app.world_mut().spawn(monster(Vec3::ZERO)).id())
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
        let unit = app.world_mut().spawn(monster(Vec3::ZERO)).id();
        let scale = monster_scale(&app, unit);

        let collider = app.world().get::<Collider>(unit).unwrap();
        let appearance = app.world().get::<UnitAppearance>(unit).unwrap();
        assert!((collider.height - MONSTER_HEIGHT * scale).abs() < 1e-5);
        assert!((appearance.size.y - MONSTER_HEIGHT * scale).abs() < 1e-5);
        assert!((appearance.shadow_radius / scale - MONSTER_HEIGHT / 2.0).abs() < 1e-5);
    }

    #[test]
    fn coins_and_arrows_keep_their_size() {
        let mut app = app();
        let coin = app.world_mut().spawn(coin(Vec3::ZERO)).id();
        let expected = crate::gold::COIN_RADIUS * 2.0;
        assert_eq!(
            app.world().get::<UnitAppearance>(coin).unwrap().size,
            Vec2::splat(expected)
        );

        let arrow = app
            .world_mut()
            .spawn(arrow(Vec3::Y, Vec3::X, ARROW_DAMAGE))
            .id();
        assert_eq!(
            app.world().get::<Collider>(arrow).unwrap().radius,
            ARROW_RADIUS
        );
    }
}
