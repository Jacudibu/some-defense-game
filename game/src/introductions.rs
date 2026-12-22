//! Introduces each kind of unit with a line about it, the first time it's hired in a run
//! (see `docs/gdd/economy.md`). Lines appear below the wave announcement, one at a time, and
//! go away on their own.

use std::{
    collections::{HashSet, VecDeque},
    time::Duration,
};

use bevy::prelude::*;

use crate::{
    GameState, GameSystems,
    announcements::{Fading, fading_line},
    configure_game_systems,
    shop::{Purchases, UnitKind},
};

/// How long an introduction stays on screen, including fading in and out. That's long enough
/// to read it in the middle of a fight.
pub const INTRODUCTION_DURATION: Duration = Duration::from_secs(8);
/// Longer lines wrap, in logical pixels.
const MAX_WIDTH: f32 = 560.0;

/// An introduction on screen.
#[derive(Component, Debug)]
pub struct Introduction;

/// Who was introduced this run, and who still waits for their turn.
#[derive(Resource, Debug, Default)]
struct Introductions {
    known: HashSet<UnitKind>,
    waiting: VecDeque<UnitKind>,
}

pub struct IntroductionsPlugin;

impl Plugin for IntroductionsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.init_resource::<Introductions>()
            .add_systems(OnEnter(GameState::Playing), forget_introductions)
            .add_systems(Update, introduce_new_kinds.in_set(GameSystems::Feedback));
    }
}

/// A new run introduces everyone again.
fn forget_introductions(mut introductions: ResMut<Introductions>) {
    *introductions = Introductions::default();
}

fn introduce_new_kinds(
    mut commands: Commands,
    purchases: Option<Res<Purchases>>,
    mut introductions: ResMut<Introductions>,
    on_screen: Query<(), With<Introduction>>,
) {
    let Some(purchases) = purchases else {
        return;
    };
    for kind in UnitKind::ALL {
        if purchases.bought(kind) > 0 && !introductions.known.contains(&kind) {
            introductions.known.insert(kind);
            introductions.waiting.push_back(kind);
        }
    }
    if introductions.waiting.is_empty() || !on_screen.is_empty() {
        return;
    }
    let Some(kind) = introductions.waiting.pop_front() else {
        return;
    };
    commands.spawn((
        Name::new("Introduction"),
        Introduction,
        Fading::for_duration(INTRODUCTION_DURATION),
        DespawnOnExit(GameState::Playing),
        Node {
            position_type: PositionType::Absolute,
            // The wave announcement is above, and the castle in the middle of the screen.
            top: Val::Percent(26.0),
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(2.0),
            ..default()
        },
        children![
            fading_line(kind.name().to_string(), 18.0),
            (
                fading_line(kind.introduction().to_string(), 15.0),
                Node {
                    max_width: Val::Px(MAX_WIDTH),
                    ..default()
                },
            ),
        ],
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::announcements::AnnouncementsPlugin;
    use bevy::time::TimeUpdateStrategy;

    const FRAME: Duration = Duration::from_millis(100);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            crate::random::RandomPlugin,
            crate::waves::WavesPlugin,
            AnnouncementsPlugin,
            IntroductionsPlugin,
        ))
        .init_resource::<Purchases>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
        app.update();
        app
    }

    fn hire(app: &mut App, kind: UnitKind, times: u32) {
        app.world_mut()
            .resource_mut::<Purchases>()
            .set_bought(kind, times);
        app.update();
    }

    fn wait_until_gone(app: &mut App) {
        for _ in 0..INTRODUCTION_DURATION.div_duration_f32(FRAME).ceil() as u32 + 1 {
            app.update();
        }
    }

    /// The names of the kinds being introduced on screen.
    fn introduced(app: &mut App) -> Vec<String> {
        let names: Vec<Entity> = app
            .world_mut()
            .query_filtered::<&Children, With<Introduction>>()
            .iter(app.world())
            .map(|children| children[0])
            .collect();
        names
            .into_iter()
            .map(|name| app.world().get::<Text>(name).unwrap().0.clone())
            .collect()
    }

    #[test]
    fn only_the_first_of_a_kind_is_introduced() {
        let mut app = app();
        assert!(introduced(&mut app).is_empty());

        hire(&mut app, UnitKind::Ghoul, 1);
        assert_eq!(introduced(&mut app), ["Ghoul"]);
        wait_until_gone(&mut app);
        assert!(introduced(&mut app).is_empty());

        hire(&mut app, UnitKind::Ghoul, 2);
        app.update();
        assert!(introduced(&mut app).is_empty());
    }

    #[test]
    fn two_new_kinds_get_one_introduction_after_the_other() {
        let mut app = app();
        hire(&mut app, UnitKind::Ghoul, 1);
        hire(&mut app, UnitKind::Ghost, 1);
        assert_eq!(introduced(&mut app), ["Ghoul"]);

        wait_until_gone(&mut app);
        assert_eq!(introduced(&mut app), ["Ghost"]);
        wait_until_gone(&mut app);
        assert!(introduced(&mut app).is_empty());
    }

    #[test]
    fn a_new_run_introduces_everyone_again() {
        let mut app = app();
        hire(&mut app, UnitKind::Ghoul, 1);

        app.insert_resource(Purchases::default());
        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }
        assert!(introduced(&mut app).is_empty());

        hire(&mut app, UnitKind::Ghoul, 1);
        assert_eq!(introduced(&mut app), ["Ghoul"]);
    }
}
