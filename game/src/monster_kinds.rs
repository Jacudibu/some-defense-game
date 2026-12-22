//! What kinds of monsters there are, and their stats. How monsters behave is in
//! [`monsters`](crate::monsters): every kind behaves the same, only its numbers and its look
//! differ.

use bevy::prelude::*;

use crate::{
    identities::{DOGS, HUMANS, IdentityPool, MAYOR, SLIME_KING, SLIMES},
    tiers::Tier,
};

/// Everything that sets one kind of monster apart from another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonsterDefinition {
    /// What the kind is called, such as in the unit panel.
    pub name: &'static str,
    /// The names, ages and biographies its units can have.
    pub identities: &'static IdentityPool,
    /// The sprite's path in the assets folder. White and grey parts are tinted with `color`.
    /// Without a sprite, it's a plain shape in that color.
    pub sprite: Option<&'static str>,
    pub color: Color,
    pub health: f32,
    /// How many souls it drops when it dies.
    pub souls: u32,
    /// Walking speed, in world units per second.
    pub speed: f32,
    /// How far it pushes whatever it runs into, in world units.
    pub knockback: f32,
    /// How much of any knockback it feels itself: 1 for all of it, 0 for none.
    pub knockback_taken: f32,
    /// Collision radius, in world units.
    pub radius: f32,
    /// Height, in world units. The sprite is drawn this tall.
    pub height: f32,
    /// The share of the sprite's height that isn't empty space at its top.
    pub filled_height: f32,
    /// How wide the sprite is drawn, in world units.
    pub width: f32,
    /// About half as wide as its body, which can be narrower than the sprite.
    pub shadow_radius: f32,
    /// The castle tier that annoys it. It never arrives before the castle has reached it.
    pub annoyed_by: Tier,
    /// The first wave it can appear in, counted from when the castle reached that tier. For the
    /// first tier, that's from the start of the run.
    pub first_wave: u32,
    /// How its first wave is announced.
    pub debut_title: &'static str,
    /// Bosses arrive once, on their own, in their first wave. They never join the random mix.
    pub boss: bool,
    /// Who comes along when a boss arrives.
    pub arrives_with: Option<MonsterKind>,
}

const SLIME_SPRITE: &str = "sprites/slime.png";
const SLIME_SPEED: f32 = 1.0;
const SLIME_KNOCKBACK: f32 = 0.8;
const SLIME_RADIUS: f32 = 0.45;
const SLIME_HEIGHT: f32 = 1.2;

pub const GREEN_SLIME: MonsterDefinition = MonsterDefinition {
    name: "Green slime",
    identities: &SLIMES,
    sprite: Some(SLIME_SPRITE),
    color: Color::srgb(0.35, 0.75, 0.25),
    health: 3.0,
    souls: 1,
    speed: SLIME_SPEED,
    knockback: SLIME_KNOCKBACK,
    knockback_taken: 1.0,
    radius: SLIME_RADIUS,
    height: SLIME_HEIGHT,
    // 12 of 16 pixels.
    filled_height: 0.75,
    width: SLIME_HEIGHT,
    shadow_radius: SLIME_HEIGHT / 2.0,
    annoyed_by: Tier::RitualCircle,
    first_wave: 1,
    debut_title: "Something Green This Way Comes",
    boss: false,
    arrives_with: None,
};

pub const RED_SLIME: MonsterDefinition = MonsterDefinition {
    name: "Red slime",
    color: Color::srgb(0.90, 0.25, 0.20),
    health: 5.0,
    souls: 2,
    first_wave: 3,
    debut_title: "Now Also Available in Red",
    ..GREEN_SLIME
};

pub const BLUE_SLIME: MonsterDefinition = MonsterDefinition {
    name: "Blue slime",
    color: Color::srgb(0.30, 0.50, 0.95),
    health: 7.0,
    souls: 3,
    first_wave: 6,
    debut_title: "The Blue Ones Are Worse",
    ..GREEN_SLIME
};

/// The first boss. He's in no hurry, and doesn't bounce like his subjects.
pub const THE_SLIME_KING: MonsterDefinition = MonsterDefinition {
    name: "Royal slime",
    identities: &SLIME_KING,
    color: Color::srgb(0.95, 0.75, 0.20),
    health: 120.0,
    souls: 40,
    speed: 0.6,
    knockback: 2.5,
    knockback_taken: 0.1,
    radius: 1.7,
    height: 4.5,
    width: 4.5,
    shadow_radius: 2.25,
    first_wave: 8,
    debut_title: "It Turns Out They Have a King",
    boss: true,
    arrives_with: Some(MonsterKind::GreenSlime),
    ..GREEN_SLIME
};

/// The first humans. They saw the fence, and they have opinions about it.
pub const VILLAGER: MonsterDefinition = MonsterDefinition {
    name: "Villager",
    identities: &HUMANS,
    sprite: Some("sprites/villager.png"),
    color: Color::srgb(0.85, 0.55, 0.25),
    health: 10.0,
    souls: 3,
    speed: 1.1,
    knockback: 1.0,
    knockback_taken: 0.7,
    radius: 0.4,
    height: 1.7,
    // 15 of 16 pixels.
    filled_height: 0.94,
    width: 1.7,
    shadow_radius: 0.4,
    annoyed_by: Tier::FortifiedCircle,
    first_wave: 2,
    debut_title: "They Can See It From the Village Now",
    boss: false,
    arrives_with: None,
};

/// The first fast ones. They outrun ghouls, but not the dark lord.
pub const STRAY_DOG: MonsterDefinition = MonsterDefinition {
    name: "Stray dog",
    identities: &DOGS,
    sprite: None,
    color: Color::srgb(0.42, 0.26, 0.14),
    health: 2.0,
    souls: 1,
    speed: 4.0,
    knockback: 0.6,
    knockback_taken: 1.0,
    radius: 0.4,
    height: 0.8,
    filled_height: 1.0,
    width: 1.2,
    shadow_radius: 0.6,
    annoyed_by: Tier::FortifiedCircle,
    first_wave: 4,
    debut_title: "Somebody Let the Dogs Out",
    boss: false,
    arrives_with: None,
};

/// The second boss, here to complain in person. No fence was ever approved.
pub const ANGRY_MAYOR: MonsterDefinition = MonsterDefinition {
    name: "Angry mayor",
    identities: &MAYOR,
    color: Color::srgb(0.75, 0.12, 0.18),
    health: 300.0,
    souls: 80,
    speed: 0.6,
    knockback: 2.5,
    knockback_taken: 0.1,
    radius: 1.1,
    height: 4.2,
    width: 4.2,
    shadow_radius: 1.0,
    first_wave: 8,
    debut_title: "The Mayor Would Like a Word",
    boss: true,
    arrives_with: Some(MonsterKind::Villager),
    ..VILLAGER
};

/// A kind of monster. Every monster carries its kind as a component.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MonsterKind {
    GreenSlime,
    RedSlime,
    BlueSlime,
    SlimeKing,
    Villager,
    StrayDog,
    AngryMayor,
}

impl MonsterKind {
    pub const ALL: [MonsterKind; 7] = [
        MonsterKind::GreenSlime,
        MonsterKind::RedSlime,
        MonsterKind::BlueSlime,
        MonsterKind::SlimeKing,
        MonsterKind::Villager,
        MonsterKind::StrayDog,
        MonsterKind::AngryMayor,
    ];

    pub fn is_human(self) -> bool {
        matches!(self, MonsterKind::Villager | MonsterKind::AngryMayor)
    }

    pub fn definition(self) -> &'static MonsterDefinition {
        match self {
            MonsterKind::RedSlime => &RED_SLIME,
            MonsterKind::GreenSlime => &GREEN_SLIME,
            MonsterKind::BlueSlime => &BLUE_SLIME,
            MonsterKind::SlimeKing => &THE_SLIME_KING,
            MonsterKind::Villager => &VILLAGER,
            MonsterKind::StrayDog => &STRAY_DOG,
            MonsterKind::AngryMayor => &ANGRY_MAYOR,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slimes_get_tougher_and_richer() {
        let [green, red, blue, ..] = MonsterKind::ALL.map(MonsterKind::definition);
        assert_eq!((green.health, green.souls), (3.0, 1));
        assert_eq!((red.health, red.souls), (5.0, 2));
        assert_eq!((blue.health, blue.souls), (7.0, 3));
    }

    #[test]
    fn dogs_outrun_ghouls_but_not_the_dark_lord() {
        const {
            assert!(STRAY_DOG.speed > crate::ghouls::GHOUL_SPEED);
            assert!(STRAY_DOG.speed < crate::player::PLAYER_SPEED);
        }
    }
}
