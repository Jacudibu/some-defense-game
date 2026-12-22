//! Every unit has a name, an age and a one-line biography. Hovering the mouse over a unit shows a small panel in
//! the top right with who it is and its stats.
//!
//! Only [`Unit`]s have names: souls and bones don't.

use bevy::{prelude::*, window::PrimaryWindow};
use rand::RngExt;

use crate::{
    Unit,
    billboard::Billboard,
    castle::MONSTER_CASTLE_DAMAGE,
    combat::{Damage, Health, Kills},
    configure_game_systems,
    death_knights::{DEATH_KNIGHT_SPEED, DeathKnight, death_knight_speed_factor},
    ghosts::{Ghost, ghost_speed},
    ghouls::{GHOUL_SPEED, Ghoul, ghoul_speed_factor},
    identities::DEFENDERS,
    monster_kinds::MonsterKind,
    monsters::Monster,
    player::{Player, player_speed},
    random::{GameRng, RandomPlugin},
    scene::{MainCamera, Zoom},
    shop::Purchases,
    skeleton_archers::{
        SKELETON_ARCHER_FIRE_INTERVAL, SKELETON_ARCHER_PATROL_SPEED, SkeletonArcher,
    },
    skeleton_archers::{bone_damage, skeleton_archer_fire_rate_factor},
    tiers::CurrentTier,
};

/// How close the mouse has to be to a unit, as a fraction of the view height.
const HOVER_MARGIN: f32 = 0.01;
/// The widest the panel gets, in logical pixels.
const PANEL_MAX_WIDTH: f32 = 260.0;

/// Who a unit is.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub name: String,
    pub age: u32,
    pub biography: &'static str,
}

/// The unit under the mouse cursor, if any.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HoveredUnit(pub Option<Entity>);

/// The panel showing the hovered unit.
#[derive(Component)]
pub struct UnitInfoPanel;

pub struct UnitInfoPlugin;

impl Plugin for UnitInfoPlugin {
    fn build(&self, app: &mut App) {
        // The panel shows stats that depend on the castle's tier.
        configure_game_systems(app);
        if !app.is_plugin_added::<RandomPlugin>() {
            app.add_plugins(RandomPlugin);
        }
        app.init_resource::<HoveredUnit>()
            .add_observer(name_new_units)
            .add_systems(Startup, spawn_panel)
            .add_systems(
                PostUpdate,
                find_hovered_unit.after(TransformSystems::Propagate),
            )
            .add_systems(Update, show_hovered_unit);
    }
}

/// Gives a new unit a random name, age and biography: monsters from their kind's pool, everyone else from
/// the defenders'.
fn name_new_units(
    add: On<Add<Unit>>,
    mut commands: Commands,
    monsters: Query<&MonsterKind>,
    mut rng: ResMut<GameRng>,
) {
    let pool = monsters
        .get(add.entity)
        .map_or(&DEFENDERS, |kind| kind.definition().identities);
    let name = pool.names[rng.random_range(0..pool.names.len())].to_string();
    let age = rng.random_range(pool.ages.clone());
    let biography = pool.biographies[rng.random_range(0..pool.biographies.len())];
    commands.entity(add.entity).insert(Identity {
        name,
        age,
        biography,
    });
}

/// Finds the frontmost unit whose billboard the `ray` passes through, or passes by at most
/// `margin` world units away. Billboards are quads reaching from -0.5 to 0.5 across and from
/// 0 to 1 up in their own space.
pub fn unit_under_ray(
    ray: Ray3d,
    billboards: impl IntoIterator<Item = (Entity, GlobalTransform)>,
    margin: f32,
) -> Option<Entity> {
    let mut nearest = None;
    for (unit, transform) in billboards {
        let to_local = transform.affine().inverse();
        let origin = to_local.transform_point3(ray.origin);
        let direction = to_local.transform_vector3(*ray.direction);
        if direction.z.abs() < 1e-6 {
            continue;
        }
        // Along the ray, the same distance in local space as in the world.
        let distance = -origin.z / direction.z;
        let hit = origin + direction * distance;
        let margin = margin / transform.scale().truncate();
        let inside = hit.x.abs() <= 0.5 + margin.x && (-margin.y..=1.0 + margin.y).contains(&hit.y);
        if inside && distance >= 0.0 && nearest.is_none_or(|(_, best)| distance < best) {
            nearest = Some((unit, distance));
        }
    }
    nearest.map(|(unit, _)| unit)
}

fn find_hovered_unit(
    mut hovered: ResMut<HoveredUnit>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform, &Zoom), With<MainCamera>>,
    billboards: Query<(&GlobalTransform, &ChildOf), With<Billboard>>,
    units: Query<(), With<Identity>>,
) {
    let ray = windows
        .single()
        .ok()
        .and_then(Window::cursor_position)
        .zip(cameras.single().ok())
        .and_then(|(cursor, (camera, transform, zoom))| {
            let ray = camera.viewport_to_world(transform, cursor).ok()?;
            Some((ray, zoom.0 * HOVER_MARGIN))
        });
    let unit = ray.and_then(|(ray, margin)| {
        let candidates: Vec<(Entity, GlobalTransform)> = billboards
            .iter()
            .filter(|(_, child_of)| units.contains(child_of.parent()))
            .map(|(transform, child_of)| (child_of.parent(), *transform))
            .collect();
        // Whoever is right under the mouse goes first. Only if there's nobody, a near miss
        // counts, so small units are still easy to find when the camera is zoomed out.
        unit_under_ray(ray, candidates.iter().copied(), 0.0)
            .or_else(|| unit_under_ray(ray, candidates, margin))
    });
    hovered.set_if_neq(HoveredUnit(unit));
}

fn spawn_panel(mut commands: Commands) {
    commands.spawn((
        Name::new("Unit info"),
        UnitInfoPanel,
        Text::new(""),
        TextFont::from_font_size(14.0),
        Node {
            position_type: PositionType::Absolute,
            // Below the soul counter.
            top: Val::Px(44.0),
            right: Val::Px(12.0),
            // Longer lines wrap.
            max_width: Val::Px(PANEL_MAX_WIDTH),
            padding: UiRect::all(Val::Px(8.0)),
            border_radius: BorderRadius::all(Val::Px(6.0)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
    ));
}

/// Tells what kind of unit something is, for [`kind_name`].
pub type UnitKinds<'w, 's> = Query<
    'w,
    's,
    (
        Has<Player>,
        Has<Ghoul>,
        Has<SkeletonArcher>,
        Has<Ghost>,
        Has<Monster>,
        Has<DeathKnight>,
    ),
>;

/// What kind of unit something is, as shown in the panel.
pub fn kind_name(entity: Entity, kinds: &UnitKinds) -> &'static str {
    match kinds.get(entity) {
        Ok((true, ..)) => "Dark lord",
        Ok((_, true, ..)) => "Ghoul",
        Ok((_, _, true, ..)) => "Skeleton archer",
        Ok((_, _, _, true, ..)) => "Ghost",
        Ok((.., true, _)) => "Monster",
        Ok((.., true)) => "Death knight",
        _ => "Unit",
    }
}

/// The panel's lines for a unit.
fn describe(
    unit: Entity,
    purchases: Option<&Purchases>,
    tier: CurrentTier,
    identities: &Query<&Identity>,
    kinds: &UnitKinds,
    stats: &Query<(
        Option<&Health>,
        Option<&Damage>,
        Option<&Ghost>,
        Option<&MonsterKind>,
        Option<&Kills>,
    )>,
) -> Option<String> {
    let identity = identities.get(unit).ok()?;
    let (health, damage, ghost, monster_kind, kills) = stats.get(unit).ok()?;
    let definition = monster_kind.map(|kind| kind.definition());
    let (player, ghoul, skeleton_archer, _, monster, death_knight) = kinds.get(unit).ok()?;
    let mut lines = vec![
        identity.name.clone(),
        definition
            .map_or(kind_name(unit, kinds), |definition| definition.name)
            .to_string(),
        format!("Age: {}", identity.age),
        identity.biography.to_string(),
    ];
    // Units that can't be killed have no HP to show.
    if let Some(health) = health {
        match definition {
            Some(definition) => lines.push(format!("HP: {} / {}", health.0, definition.health)),
            None => lines.push(format!("HP: {}", health.0)),
        }
    }

    let damage = if monster {
        Some(MONSTER_CASTLE_DAMAGE)
    } else if skeleton_archer {
        Some(bone_damage(purchases))
    } else {
        damage.map(|damage| damage.0)
    };
    lines.push(damage.map_or("Damage: none".to_string(), |damage| {
        format!("Damage: {damage}")
    }));

    let speed = if let Some(definition) = definition {
        definition.speed
    } else if player {
        player_speed(purchases)
    } else if ghoul {
        GHOUL_SPEED * ghoul_speed_factor(purchases)
    } else if death_knight {
        DEATH_KNIGHT_SPEED * death_knight_speed_factor(purchases)
    } else if skeleton_archer {
        SKELETON_ARCHER_PATROL_SPEED
    } else {
        ghost_speed(purchases)
    };
    lines.push(format!("Speed: {speed:.1}"));

    if skeleton_archer {
        let shots_per_second = skeleton_archer_fire_rate_factor(purchases)
            / SKELETON_ARCHER_FIRE_INTERVAL.as_secs_f32();
        lines.push(format!("Fire rate: {shots_per_second:.2} per second"));
        lines.push(format!("Range: {}", tier.definition().archer_range));
    }
    if let Some(definition) = definition {
        lines.push(format!("Drops: {} souls", definition.souls));
    }
    if let Some(ghost) = ghost {
        lines.push(format!(
            "Carrying: {} / {} souls",
            ghost.carrying, ghost.capacity
        ));
    }
    // Only defenders that fight count their kills.
    if let Some(kills) = kills {
        lines.push(format!("Kills: {}", kills.0));
    }
    Some(lines.join("\n"))
}

/// Shows the hovered unit's panel, or hides it when the mouse isn't over a unit.
fn show_hovered_unit(
    hovered: Res<HoveredUnit>,
    purchases: Option<Res<Purchases>>,
    tier: Res<CurrentTier>,
    identities: Query<&Identity>,
    kinds: UnitKinds,
    stats: Query<(
        Option<&Health>,
        Option<&Damage>,
        Option<&Ghost>,
        Option<&MonsterKind>,
        Option<&Kills>,
    )>,
    mut panels: Query<(&mut Text, &mut Node), With<UnitInfoPanel>>,
) {
    let description = hovered.0.and_then(|unit| {
        describe(
            unit,
            purchases.as_deref(),
            *tier,
            &identities,
            &kinds,
            &stats,
        )
    });
    for (mut text, mut node) in &mut panels {
        match &description {
            Some(description) => {
                if text.0 != *description {
                    text.0.clone_from(description);
                }
                node.display = Display::Flex;
            }
            None => node.display = Display::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ghouls::{GHOUL_DAMAGE, ghoul},
        identities::IdentityPool,
        monsters::monster,
        skeleton_archers::{BONE_DAMAGE, bone},
        souls::soul,
    };

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(8))
            .add_plugins((MinimalPlugins, UnitInfoPlugin));
        app.update();
        app
    }

    fn identity(app: &App, entity: Entity) -> Option<&Identity> {
        app.world().get::<Identity>(entity)
    }

    fn fits(identity: &Identity, pool: &IdentityPool) -> bool {
        pool.names.contains(&identity.name.as_str())
            && pool.ages.contains(&identity.age)
            && pool.biographies.contains(&identity.biography)
    }

    #[test]
    fn defenders_and_slimes_draw_their_identities_from_their_own_pools() {
        let mut app = app();
        for _ in 0..20 {
            let defender = app.world_mut().spawn(ghoul(Vec3::ZERO)).id();
            let defender = identity(&app, defender).unwrap();
            assert!(fits(defender, &DEFENDERS), "{defender:?}");

            for kind in MonsterKind::ALL {
                let slime = app.world_mut().spawn(monster(kind, Vec3::ZERO)).id();
                let slime = identity(&app, slime).unwrap();
                assert!(fits(slime, kind.definition().identities), "{slime:?}");
            }
        }
    }

    #[test]
    fn skeleton_archers_have_names_too() {
        let mut app = app();
        let skeleton_archer = app
            .world_mut()
            .spawn(crate::skeleton_archers::skeleton_archer(
                0.0,
                1.0,
                &crate::tiers::CASTLE,
            ))
            .id();

        let skeleton_archer = identity(&app, skeleton_archer).unwrap();
        assert!(fits(skeleton_archer, &DEFENDERS));
    }

    #[test]
    fn souls_and_bones_have_no_names() {
        let mut app = app();
        let soul = app.world_mut().spawn(soul(Vec3::ZERO)).id();
        let bone = app
            .world_mut()
            .spawn(bone(Vec3::Y, Vec3::X, BONE_DAMAGE))
            .id();

        assert!(identity(&app, soul).is_none());
        assert!(identity(&app, bone).is_none());
    }

    /// A billboard 1 wide and 2 tall, standing at `position` and facing +Z.
    fn billboard_at(position: Vec3) -> GlobalTransform {
        GlobalTransform::from(
            Transform::from_translation(position).with_scale(Vec3::new(1.0, 2.0, 1.0)),
        )
    }

    fn ray(origin: Vec3) -> Ray3d {
        Ray3d::new(origin, Dir3::NEG_Z)
    }

    #[test]
    fn the_ray_finds_the_unit_whose_billboard_it_passes_through() {
        let front = Entity::from_raw_u32(1).unwrap();
        let back = Entity::from_raw_u32(2).unwrap();
        let billboards = || {
            [
                (back, billboard_at(Vec3::new(0.0, 0.0, -3.0))),
                (front, billboard_at(Vec3::new(0.3, 0.0, 0.0))),
            ]
        };

        // Through both: the one closer to the camera wins.
        assert_eq!(
            unit_under_ray(ray(Vec3::new(0.2, 1.5, 10.0)), billboards(), 0.0),
            Some(front)
        );
        // Only through the one behind.
        assert_eq!(
            unit_under_ray(ray(Vec3::new(-0.4, 1.0, 10.0)), billboards(), 0.0),
            Some(back)
        );
        // Above both, and beside both.
        assert_eq!(
            unit_under_ray(ray(Vec3::new(0.0, 2.5, 10.0)), billboards(), 0.0),
            None
        );
        assert_eq!(
            unit_under_ray(ray(Vec3::new(3.0, 1.0, 10.0)), billboards(), 0.0),
            None
        );
        // A near miss counts with a margin, but only as far as it reaches.
        let near = ray(Vec3::new(3.0, 1.0, 10.0));
        assert!(unit_under_ray(near, billboards(), 5.0).is_some());
        assert_eq!(unit_under_ray(near, billboards(), 0.1), None);
    }

    fn panel(app: &mut App) -> (String, Display) {
        let (text, node) = app
            .world_mut()
            .query_filtered::<(&Text, &Node), With<UnitInfoPanel>>()
            .single(app.world())
            .unwrap();
        (text.0.clone(), node.display)
    }

    #[test]
    fn hovering_a_unit_shows_who_it_is_and_its_stats() {
        let mut app = app();
        let ghoul = app.world_mut().spawn(ghoul(Vec3::ZERO)).id();
        let Identity {
            name,
            age,
            biography,
        } = identity(&app, ghoul).unwrap().clone();

        app.insert_resource(HoveredUnit(Some(ghoul)));
        app.update();

        let (text, display) = panel(&mut app);
        assert_eq!(display, Display::Flex);
        assert!(
            text.starts_with(&format!("{name}\nGhoul\nAge: {age}\n{biography}\n")),
            "{text}"
        );
        assert!(!text.contains("HP"), "ghouls can't be killed: {text}");
        assert!(text.contains(&format!("Damage: {GHOUL_DAMAGE}")), "{text}");
        assert!(text.contains(&format!("Speed: {GHOUL_SPEED:.1}")), "{text}");
    }

    #[test]
    fn monsters_show_their_kind_health_and_loot() {
        let mut app = app();
        let monster = app
            .world_mut()
            .spawn(monster(MonsterKind::BlueSlime, Vec3::ZERO))
            .id();
        app.world_mut().get_mut::<Health>(monster).unwrap().0 = 1.0;

        app.insert_resource(HoveredUnit(Some(monster)));
        app.update();

        let (text, _) = panel(&mut app);
        assert!(text.contains("\nBlue slime\n"), "{text}");
        assert!(text.contains("HP: 1 / 7"), "{text}");
        assert!(text.contains("Drops: 3 souls"), "{text}");
    }

    #[test]
    fn fighting_defenders_show_their_kills_and_ghosts_dont() {
        let mut app = app();
        let ghoul = app.world_mut().spawn(ghoul(Vec3::ZERO)).id();
        app.insert_resource(HoveredUnit(Some(ghoul)));
        app.update();
        assert!(panel(&mut app).0.contains("Kills: 0"));

        app.world_mut().get_mut::<Kills>(ghoul).unwrap().0 = 12;
        // Without a window, the mouse hovers nothing, which clears it every frame.
        app.insert_resource(HoveredUnit(Some(ghoul)));
        app.update();
        assert!(panel(&mut app).0.contains("Kills: 12"));

        let ghost = app.world_mut().spawn(crate::ghosts::ghost(Vec3::ZERO)).id();
        app.insert_resource(HoveredUnit(Some(ghost)));
        app.update();
        assert!(!panel(&mut app).0.contains("Kills"));
    }

    #[test]
    fn the_panel_hides_without_a_hovered_unit() {
        let mut app = app();
        let ghoul = app.world_mut().spawn(ghoul(Vec3::ZERO)).id();
        app.insert_resource(HoveredUnit(Some(ghoul)));
        app.update();

        app.insert_resource(HoveredUnit(None));
        app.update();
        assert_eq!(panel(&mut app).1, Display::None);

        // A unit that's gone hides it too.
        app.insert_resource(HoveredUnit(Some(ghoul)));
        app.world_mut().despawn(ghoul);
        app.update();
        assert_eq!(panel(&mut app).1, Display::None);
    }

    #[test]
    fn death_knights_show_their_own_stats() {
        use crate::death_knights::{DEATH_KNIGHT_DAMAGE, DEATH_KNIGHT_SPEED, death_knight};
        let mut app = app();
        let death_knight = app.world_mut().spawn(death_knight(Vec3::ZERO)).id();
        app.insert_resource(HoveredUnit(Some(death_knight)));
        app.update();

        let (text, _) = panel(&mut app);
        for line in [
            "Death knight".to_string(),
            format!("Damage: {DEATH_KNIGHT_DAMAGE}"),
            format!("Speed: {DEATH_KNIGHT_SPEED:.1}"),
            "Kills: 0".to_string(),
        ] {
            assert!(text.lines().any(|shown| shown == line), "{line} in {text}");
        }
    }
}
