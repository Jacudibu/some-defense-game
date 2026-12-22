//! The castle's tiers (see `docs/gdd/progression.md`). A run starts with a ritual circle, and
//! the player buys the next tier in the shop, up to a proper castle.
//!
//! Moving up is a big moment: the game holds its breath, and nothing moves for [`HOLD`]. Then
//! the new tier is there, and other modules react to [`MovedUp`] with a shockwave, a rising
//! building and all loose souls swirling in.
//!
//! Everything that depends on the castle's size asks the [`CurrentTier`] for it.

use std::{collections::HashSet, time::Duration};

use bevy::prelude::*;

use crate::{GameState, GameSystems, combat::MonsterKilled, monster_kinds::MonsterKind};

/// How long nothing moves when the castle moves up.
pub const HOLD: Duration = Duration::from_secs(1);

/// Everything that sets one tier apart from another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TierDefinition {
    pub name: &'static str,
    /// Where attackers run into it, in world units from its center. It's always round,
    /// because collisions only support cylinders (see ADR 0002).
    pub radius: f32,
    /// Height of whatever stands at that radius.
    pub wall_height: f32,
    /// Whether friendly units have to walk around it, instead of straight across.
    pub blocks_units: bool,
    /// Height of its highest platform. Archers stand there, and souls swirl to it.
    pub top: f32,
    /// Archers walk on a circle with this radius up there.
    pub patrol_radius: f32,
    /// How far away on the ground archers hit monsters, in world units. They see farther from
    /// higher up.
    pub archer_range: f32,
    /// How many archers it has room for.
    pub archer_spots: u32,
    /// Maximum health, before upgrades.
    pub health: f32,
    /// How many souls it costs to move up to it.
    pub price: u32,
    /// The boss that has to be defeated before it can be bought. Later tiers don't have one
    /// yet.
    pub boss: Option<MonsterKind>,
    /// How the first wave after moving up to it is announced.
    pub wave_title: &'static str,
    /// How much of the world the camera shows at least, from the bottom to the top of the
    /// screen.
    pub view_height: f32,
}

pub const RITUAL_CIRCLE: TierDefinition = TierDefinition {
    name: "Ritual circle",
    radius: 3.0,
    wall_height: 0.0,
    blocks_units: false,
    top: 0.0,
    patrol_radius: 2.0,
    archer_range: 12.0,
    archer_spots: 0,
    health: 20.0,
    price: 0,
    boss: None,
    wave_title: "Something Is Going On in the Field",
    view_height: 30.0,
};

pub const FORTIFIED_CIRCLE: TierDefinition = TierDefinition {
    name: "Fortified circle",
    radius: 3.4,
    wall_height: 1.0,
    blocks_units: true,
    top: 0.0,
    patrol_radius: 2.4,
    archer_range: 12.0,
    archer_spots: 3,
    health: 30.0,
    price: 60,
    boss: Some(MonsterKind::SlimeKing),
    wave_title: "There's a Fence Now",
    view_height: 34.0,
};

pub const TOWER: TierDefinition = TierDefinition {
    name: "Tower",
    radius: 3.7,
    wall_height: 1.0,
    blocks_units: true,
    top: 5.0,
    patrol_radius: 1.1,
    archer_range: 16.0,
    archer_spots: 5,
    health: 40.0,
    price: 150,
    boss: None,
    wave_title: "They Can See It From the Village Now",
    view_height: 40.0,
};

/// Low stone walls around the tower. It's about surviving.
pub const KEEP: TierDefinition = TierDefinition {
    name: "Keep",
    radius: 4.1,
    wall_height: 1.6,
    blocks_units: true,
    top: TOWER.top,
    patrol_radius: TOWER.patrol_radius,
    archer_range: 16.0,
    archer_spots: 5,
    health: 60.0,
    price: 250,
    boss: None,
    wave_title: "They're Investing in Walls",
    view_height: 44.0,
};

pub const CASTLE: TierDefinition = TierDefinition {
    name: "Castle",
    radius: 5.6,
    wall_height: 2.6,
    blocks_units: true,
    top: TOWER.top,
    patrol_radius: TOWER.patrol_radius,
    archer_range: 16.0,
    archer_spots: 5,
    health: 70.0,
    price: 400,
    boss: None,
    wave_title: "It's Legally a Castle",
    view_height: 48.0,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    #[default]
    RitualCircle,
    FortifiedCircle,
    Tower,
    Keep,
    Castle,
}

impl Tier {
    /// Every tier, from the first to the last.
    pub const ALL: [Tier; 5] = [
        Tier::RitualCircle,
        Tier::FortifiedCircle,
        Tier::Tower,
        Tier::Keep,
        Tier::Castle,
    ];

    pub fn definition(self) -> &'static TierDefinition {
        match self {
            Tier::RitualCircle => &RITUAL_CIRCLE,
            Tier::FortifiedCircle => &FORTIFIED_CIRCLE,
            Tier::Tower => &TOWER,
            Tier::Keep => &KEEP,
            Tier::Castle => &CASTLE,
        }
    }

    /// The tier after this one, unless it's the last.
    pub fn next(self) -> Option<Tier> {
        Self::ALL.into_iter().find(|tier| *tier > self)
    }
}

/// The castle has room for this many corner towers, one between each two gates.
pub const MAX_CORNER_TOWERS: u32 = 4;
/// How many archers each corner tower has room for.
pub const CORNER_TOWER_SPOTS: u32 = 3;
/// How high archers on a corner tower stand.
pub const CORNER_TOWER_TOP: f32 = 4.0;
/// Archers on a corner tower walk on a circle with this radius.
pub const CORNER_TOWER_PATROL_RADIUS: f32 = 0.5;
/// How far from the center of the castle corner towers stand.
const CORNER_TOWER_DISTANCE: f32 = 4.85;

/// Where on the ground corner tower number `index` stands. The first two face the camera.
pub fn corner_tower_position(index: u32) -> Vec3 {
    let corners = [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];
    let (x, z) = corners[index as usize % corners.len()];
    Vec3::new(x, 0.0, z).normalize() * CORNER_TOWER_DISTANCE
}

/// The tier the castle has right now.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CurrentTier(pub Tier);

impl CurrentTier {
    pub fn definition(self) -> &'static TierDefinition {
        self.0.definition()
    }
}

/// The tier every run starts with. Tests and examples can skip ahead with it.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StartingTier(pub Tier);

/// The castle is moving up to a new tier: which one, and how long nothing moves until then.
#[derive(Resource, Debug, Default)]
pub struct MovingUp(Option<(Tier, Timer)>);

impl MovingUp {
    pub fn start(&mut self, tier: Tier) {
        self.0 = Some((tier, Timer::new(HOLD, TimerMode::Once)));
    }

    pub fn is_active(&self) -> bool {
        self.0.is_some()
    }
}

/// Whether everything stands still because the castle is moving up.
pub fn holding_breath(moving_up: Res<MovingUp>) -> bool {
    moving_up.is_active()
}

/// The castle just moved up to this tier.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovedUp(pub Tier);

/// The bosses that were defeated this run.
#[derive(Resource, Debug, Default)]
pub struct DefeatedBosses(HashSet<MonsterKind>);

impl DefeatedBosses {
    pub fn contains(&self, boss: MonsterKind) -> bool {
        self.0.contains(&boss)
    }

    pub fn add(&mut self, boss: MonsterKind) {
        self.0.insert(boss);
    }
}

/// Keeps track of the tier and the defeated bosses. Every plugin that uses the game's systems brings it along, see
/// `configure_game_systems`.
pub struct TiersPlugin;

impl Plugin for TiersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StartingTier>()
            .init_resource::<CurrentTier>()
            .init_resource::<DefeatedBosses>()
            .init_resource::<MovingUp>()
            .add_message::<MonsterKilled>()
            .add_message::<MovedUp>()
            .add_systems(OnEnter(GameState::Playing), (reset_tier, forget_bosses))
            .add_systems(
                Update,
                (
                    // Before everything else, so all systems see the new tier in the same
                    // frame, which is also the first one that moves again.
                    finish_moving_up
                        .run_if(in_state(GameState::Playing))
                        .before(GameSystems::Spawn),
                    remember_defeated_bosses.after(GameSystems::ResolveCollisions),
                ),
            );
    }
}

/// Every run starts over at the starting tier. Systems that need the tier on
/// [`OnEnter`]`(GameState::Playing)` run after it.
pub fn reset_tier(
    starting: Res<StartingTier>,
    mut current: ResMut<CurrentTier>,
    mut moving_up: ResMut<MovingUp>,
) {
    current.0 = starting.0;
    *moving_up = MovingUp::default();
}

/// Switches to the new tier once the hold is over.
fn finish_moving_up(
    time: Res<Time>,
    mut moving_up: ResMut<MovingUp>,
    mut current: ResMut<CurrentTier>,
    mut moved_up: MessageWriter<MovedUp>,
) {
    let Some((tier, hold)) = &mut moving_up.bypass_change_detection().0 else {
        return;
    };
    if hold.tick(time.delta()).is_finished() {
        current.0 = *tier;
        moved_up.write(MovedUp(*tier));
        moving_up.0 = None;
    }
}

fn forget_bosses(mut defeated: ResMut<DefeatedBosses>) {
    *defeated = DefeatedBosses::default();
}

fn remember_defeated_bosses(
    mut killed: MessageReader<MonsterKilled>,
    mut defeated: ResMut<DefeatedBosses>,
) {
    for kind in killed.read().filter_map(|kill| kill.kind) {
        if kind.definition().boss {
            defeated.add(kind);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_follow_each_other_and_get_bigger() {
        assert_eq!(Tier::default(), Tier::RitualCircle);
        assert_eq!(Tier::Castle.next(), None);
        for pair in Tier::ALL.windows(2) {
            assert_eq!(pair[0].next(), Some(pair[1]));
            let [smaller, bigger] = [pair[0].definition(), pair[1].definition()];
            assert!(bigger.radius > smaller.radius);
            assert!(bigger.health > smaller.health);
            assert!(bigger.price > smaller.price);
            assert!(bigger.view_height > smaller.view_height);
            assert!(bigger.archer_range >= smaller.archer_range);
            assert!(bigger.archer_spots >= smaller.archer_spots);
        }
    }

    #[test]
    fn archers_stand_inside_every_tier() {
        for tier in Tier::ALL.map(Tier::definition) {
            assert!(tier.patrol_radius < tier.radius, "{}", tier.name);
        }
    }

    #[test]
    fn defeated_bosses_are_remembered_until_the_next_run() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        crate::configure_game_systems(&mut app);
        app.update();
        let defeated = |app: &App, kind| app.world().resource::<DefeatedBosses>().contains(kind);

        for kind in [MonsterKind::GreenSlime, MonsterKind::SlimeKing] {
            assert!(!defeated(&app, kind));
            app.world_mut().write_message(MonsterKilled {
                position: Vec3::ZERO,
                direction: Vec3::X,
                souls: 1,
                kind: Some(kind),
                killer: Entity::PLACEHOLDER,
            });
            app.update();
        }
        assert!(defeated(&app, MonsterKind::SlimeKing));
        assert!(!defeated(&app, MonsterKind::GreenSlime), "not a boss");

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }
        assert!(!defeated(&app, MonsterKind::SlimeKing));
    }

    #[test]
    fn nothing_moves_until_the_new_tier_is_there() {
        use crate::movement::{MovementPlugin, Velocity};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, MovementPlugin))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(100),
            ));
        app.update();
        let walker = app
            .world_mut()
            .spawn((Transform::default(), Velocity(Vec3::X)))
            .id();
        let walked = |app: &App| app.world().get::<Transform>(walker).unwrap().translation.x;

        app.world_mut()
            .resource_mut::<MovingUp>()
            .start(Tier::Tower);
        for _ in 0..9 {
            app.update();
        }
        assert_eq!(walked(&app), 0.0);
        assert_eq!(app.world().resource::<CurrentTier>().0, Tier::RitualCircle);

        for _ in 0..3 {
            app.update();
        }
        assert!(walked(&app) > 0.0);
        assert_eq!(app.world().resource::<CurrentTier>().0, Tier::Tower);
    }

    #[test]
    fn the_keep_stands_around_the_tower() {
        assert_eq!(Tier::Tower.next(), Some(Tier::Keep));
        assert_eq!(Tier::Keep.next(), Some(Tier::Castle));
        // Archers stay where they are.
        assert_eq!(KEEP.top, TOWER.top);
        assert_eq!(KEEP.patrol_radius, TOWER.patrol_radius);
        assert_eq!(KEEP.archer_spots, TOWER.archer_spots);
    }
}
