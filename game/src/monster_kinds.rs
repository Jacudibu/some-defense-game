//! What kinds of monsters there are, and their stats. How monsters behave is in
//! [`monsters`](crate::monsters): every kind behaves the same, only its numbers and its look
//! differ.

use bevy::prelude::*;

use crate::identities::{IdentityPool, SLIME_KING, SLIMES};

/// Everything that sets one kind of monster apart from another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonsterDefinition {
    /// What the kind is called, such as in the unit panel.
    pub name: &'static str,
    /// The names, ages and biographies its units can have.
    pub identities: &'static IdentityPool,
    /// The sprite's path in the assets folder. White and grey parts are tinted with `color`.
    pub sprite: &'static str,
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
    /// The first wave it can appear in. Waves start at 1.
    pub first_wave: u32,
    /// How its first wave is announced.
    pub debut_title: &'static str,
    /// Bosses arrive once, on their own, in their first wave. They never join the random mix.
    pub boss: bool,
}

const SLIME_SPRITE: &str = "sprites/slime.png";
const SLIME_SPEED: f32 = 1.2;
const SLIME_KNOCKBACK: f32 = 0.8;
const SLIME_RADIUS: f32 = 0.45;
const SLIME_HEIGHT: f32 = 1.2;

pub const GREEN_SLIME: MonsterDefinition = MonsterDefinition {
    name: "Green slime",
    identities: &SLIMES,
    sprite: SLIME_SPRITE,
    color: Color::srgb(0.35, 0.75, 0.25),
    health: 3.0,
    souls: 1,
    speed: SLIME_SPEED,
    knockback: SLIME_KNOCKBACK,
    knockback_taken: 1.0,
    radius: SLIME_RADIUS,
    height: SLIME_HEIGHT,
    first_wave: 1,
    debut_title: "Something Green This Way Comes",
    boss: false,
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
    speed: 0.7,
    knockback: 2.5,
    knockback_taken: 0.25,
    radius: 1.7,
    height: 4.5,
    first_wave: 10,
    debut_title: "It Turns Out They Have a King",
    boss: true,
    ..GREEN_SLIME
};

/// A kind of monster. Every monster carries its kind as a component.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MonsterKind {
    GreenSlime,
    RedSlime,
    BlueSlime,
    SlimeKing,
}

impl MonsterKind {
    pub const ALL: [MonsterKind; 4] = [
        MonsterKind::GreenSlime,
        MonsterKind::RedSlime,
        MonsterKind::BlueSlime,
        MonsterKind::SlimeKing,
    ];

    /// The kinds that wave `wave` is randomly mixed from.
    pub fn in_wave(wave: u32) -> impl Iterator<Item = MonsterKind> {
        Self::ALL
            .into_iter()
            .filter(move |kind| !kind.definition().boss && kind.definition().first_wave <= wave)
    }

    /// The bosses that arrive together with wave `wave`.
    pub fn bosses_of_wave(wave: u32) -> impl Iterator<Item = MonsterKind> {
        Self::ALL
            .into_iter()
            .filter(move |kind| kind.definition().boss && kind.definition().first_wave == wave)
    }

    pub fn definition(self) -> &'static MonsterDefinition {
        match self {
            MonsterKind::RedSlime => &RED_SLIME,
            MonsterKind::GreenSlime => &GREEN_SLIME,
            MonsterKind::BlueSlime => &BLUE_SLIME,
            MonsterKind::SlimeKing => &THE_SLIME_KING,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slimes_get_tougher_and_richer() {
        let [green, red, blue, _] = MonsterKind::ALL.map(MonsterKind::definition);
        assert_eq!((green.health, green.souls), (3.0, 1));
        assert_eq!((red.health, red.souls), (5.0, 2));
        assert_eq!((blue.health, blue.souls), (7.0, 3));
    }

    #[test]
    fn tougher_slimes_join_in_later_waves() {
        let kinds = |wave| MonsterKind::in_wave(wave).collect::<Vec<_>>();
        assert_eq!(kinds(1), [MonsterKind::GreenSlime]);
        assert_eq!(kinds(3), [MonsterKind::GreenSlime, MonsterKind::RedSlime]);
        let all_slimes = [
            MonsterKind::GreenSlime,
            MonsterKind::RedSlime,
            MonsterKind::BlueSlime,
        ];
        assert_eq!(kinds(6), all_slimes);
        assert_eq!(kinds(100), all_slimes, "bosses don't join the mix");
    }
}
