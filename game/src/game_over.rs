//! The end of a run: when the castle falls, the game freezes and a newspaper front page
//! reports it (see `docs/gdd/progression.md`). Pressing R or Enter starts a new run.

use std::time::Duration;

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    GameState, GameSystems, RunScoped,
    castle::{Castle, CastleFell},
    combat::{Kills, MonsterKilled},
    configure_game_systems,
    monster_kinds::MonsterKind,
    random::GameRng,
    unit_info::{Identity, UnitKinds, kind_name},
    waves::Waves,
};

const HEADLINES: &[&str] = &[
    "Mighty Evil Finally Slain",
    "Dark Lord-to-Be No Longer to Be",
    "Local Evil Defeated, Property Values Soar",
    "Castle Falls, Geese Unharmed",
    "Ritual Cancelled Until Further Notice",
    "Area Castle Now Area Rubble",
    "Darkness Lifts, Farmers Complain About Sun",
];

/// Headlines that fit whoever landed the final blow.
fn headlines_about(kind: MonsterKind) -> &'static [&'static str] {
    match kind {
        MonsterKind::GreenSlime | MonsterKind::RedSlime | MonsterKind::BlueSlime => &[
            "Castle Falls to Puddle",
            "Slimes Win, Cleanup to Take Weeks",
            "Local Pond Celebrates",
        ],
        MonsterKind::SlimeKing => &["Slime King Expands Pond", "Royal Visit Ends in Rubble"],
        MonsterKind::Villager => &[
            "Neighborhood Dispute Settled",
            "Farmers 1, Evil 0",
            "Petition Successful",
        ],
        MonsterKind::StrayDog => &[
            "Who Defeated Evil? Yes, You Did",
            "Dark Lord Brought Down by Good Boy",
            "Evil Fetched",
        ],
        MonsterKind::AngryMayor => &[
            "Mayor Wins Argument",
            "Fence Never Had a Permit, Says Mayor",
        ],
    }
}

const PAPER_COLOR: Color = Color::srgb(0.93, 0.90, 0.81);
const INK_COLOR: Color = Color::srgb(0.13, 0.11, 0.10);
const PAPER_WIDTH: f32 = 680.0;

/// How long the current run has lasted, or the last one while the game is over.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RunDuration(pub Duration);

/// The human that the newspaper remembers.
#[derive(Resource, Debug, Default)]
pub struct Obituary {
    /// How many humans fell this run.
    fallen: u32,
    /// Whether it's about the mayor.
    about_mayor: bool,
    text: Option<String>,
}

/// Marks the game over screen.
#[derive(Component)]
pub struct GameOverScreen;

pub struct GameOverPlugin;

impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.init_resource::<RunDuration>()
            .init_resource::<Obituary>()
            .add_message::<MonsterKilled>()
            .add_message::<CastleFell>()
            .add_systems(
                OnEnter(GameState::Playing),
                (clear_last_run, reset_run_duration, reset_obituary),
            )
            .add_systems(OnEnter(GameState::GameOver), show_newspaper)
            .add_systems(Update, measure_run.in_set(GameSystems::Feedback))
            // Also in the frame in which the castle falls.
            .add_systems(Update, write_obituary.after(GameSystems::ResolveCollisions))
            .add_systems(
                Update,
                restart_on_key_press.run_if(in_state(GameState::GameOver)),
            );
    }
}

/// Removes everything left over from the last run when a new one starts. Systems that set up
/// a new run on [`OnEnter`]`(GameState::Playing)` run after it.
pub fn clear_last_run(mut commands: Commands, entities: Query<Entity, With<RunScoped>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

fn reset_run_duration(mut duration: ResMut<RunDuration>) {
    *duration = RunDuration::default();
}

fn measure_run(time: Res<Time>, mut duration: ResMut<RunDuration>) {
    duration.0 += time.delta();
}

fn reset_obituary(mut obituary: ResMut<Obituary>) {
    *obituary = Obituary::default();
}

/// Remembers one of the humans who fell, with the same chance for everyone. Only the mayor
/// is always news.
fn write_obituary(
    mut obituary: ResMut<Obituary>,
    mut killed: MessageReader<MonsterKilled>,
    killers: Query<&Identity>,
    kinds: UnitKinds,
    mut rng: ResMut<GameRng>,
) {
    for kill in killed.read() {
        let (Some(kind), Some(victim)) = (kill.kind, &kill.victim) else {
            continue;
        };
        if !kind.is_human() {
            continue;
        }
        obituary.fallen += 1;
        let is_mayor = kind == MonsterKind::AngryMayor;
        let picked = !obituary.about_mayor && rng.random_range(0..obituary.fallen) == 0;
        if !is_mayor && !picked {
            continue;
        }
        obituary.about_mayor = is_mayor;
        let killer = killers
            .get(kill.killer)
            .ok()
            .map(|identity| (identity.name.as_str(), kind_name(kill.killer, &kinds)));
        obituary.text = Some(obituary_text(victim, killer));
    }
}

/// `killer` is a name and a kind, or `None` for the castle itself.
fn obituary_text(victim: &Identity, killer: Option<(&str, &str)>) -> String {
    let Identity {
        name,
        age,
        biography,
    } = victim;
    let cause = match killer {
        Some((killer, "Dark lord")) => format!("Met {killer}, the dark lord, in person."),
        Some((killer, "Skeleton archer")) => {
            format!("Hit by a bone. It belonged to {killer}, a skeleton archer.")
        }
        Some((killer, kind)) => {
            format!("Ran into {killer}, {}.", with_article(&kind.to_lowercase()))
        }
        None => "Leaned on the wrong castle.".to_string(),
    };
    format!("{name}, {age}. {cause} Will be remembered as follows: \"{biography}\"")
}

/// `count` of something, such as "1 kill" or "3 kills".
fn counted(count: u64, thing: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {thing}{plural}")
}

/// `thing` with the right article, such as "a ghoul" or "an angry mayor".
fn with_article(thing: &str) -> String {
    let article = if thing.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {thing}")
}

fn duration_text(duration: Duration) -> String {
    let (minutes, seconds) = (duration.as_secs() / 60, duration.as_secs() % 60);
    match (minutes, seconds) {
        (0, seconds) => counted(seconds, "second"),
        (minutes, 0) => counted(minutes, "minute"),
        _ => format!(
            "{} and {}",
            counted(minutes, "minute"),
            counted(seconds, "second")
        ),
    }
}

/// The story about whoever landed the final blow.
fn final_blow_story(fell: Option<&CastleFell>) -> String {
    let Some(CastleFell {
        by: Some(attacker),
        kind,
    }) = fell
    else {
        return "Nobody saw who landed the final blow. Everybody claims it was them.".to_string();
    };
    let kind = kind.map_or("stranger".to_string(), |kind| {
        kind.definition().name.to_lowercase()
    });
    let Identity {
        name,
        age,
        biography,
    } = attacker;
    format!(
        "{name}, {} aged {age}, landed the final blow. What we know about {} so \
         far: \"{biography}\"",
        with_article(&kind),
        name.replacen("The ", "the ", 1)
    )
}

/// The story about the defender with the most kills: a name and a kind, or the castle itself.
fn best_defender_story(best: Option<(Option<(&str, &str)>, u32)>) -> String {
    match best {
        Some((Some((name, kind)), kills)) => format!(
            "{name}, {}, is wanted for {}. Do not approach. Do not make eye contact.",
            with_article(&kind.to_lowercase()),
            counted(kills.into(), "kill")
        ),
        Some((None, kills)) => format!(
            "The castle itself is wanted for {}. Investigators are questioning the walls.",
            counted(kills.into(), "kill")
        ),
        None => {
            "Not one defender managed to hurt anybody. They are said to be embarrassed.".to_string()
        }
    }
}

/// Reports the end of the run on the front page of a newspaper.
fn show_newspaper(
    mut commands: Commands,
    waves: Res<Waves>,
    duration: Res<RunDuration>,
    mut fell: MessageReader<CastleFell>,
    obituary: Res<Obituary>,
    fighters: Query<(Entity, &Kills, Option<&Identity>), Or<(With<Identity>, With<Castle>)>>,
    kinds: UnitKinds,
    mut rng: ResMut<GameRng>,
) {
    let best = fighters
        .iter()
        .filter(|(_, kills, _)| kills.0 > 0)
        .max_by_key(|(_, kills, _)| kills.0)
        .map(|(entity, kills, identity)| {
            let who = identity.map(|identity| (identity.name.as_str(), kind_name(entity, &kinds)));
            (who, kills.0)
        });
    let fell = fell.read().last();
    // Half of the time, the headline is about whoever did it.
    let headlines = match fell.and_then(|fell| fell.kind) {
        Some(kind) if rng.random_bool(0.5) => headlines_about(kind),
        _ => HEADLINES,
    };
    let headline = headlines[rng.random_range(0..headlines.len())];
    let summary = format!(
        "The castle stood for {} and fell in wave {}.",
        duration_text(duration.0),
        waves.number
    );
    let stories = [
        ("Hero of the Day", final_blow_story(fell)),
        ("Most Wanted", best_defender_story(best)),
    ];

    let line = |text: String, size: f32| {
        (
            Text::new(text),
            TextFont::from_font_size(size),
            TextLayout::justify(Justify::Center),
            TextColor(INK_COLOR),
        )
    };
    let rule = || {
        (
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(2.0),
                ..default()
            },
            BackgroundColor(INK_COLOR),
        )
    };
    commands
        .spawn((
            Name::new("Game over screen"),
            GameOverScreen,
            DespawnOnExit(GameState::GameOver),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            // Above the shop and everything else.
            GlobalZIndex(1),
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Name::new("Newspaper"),
                    Node {
                        width: Val::Px(PAPER_WIDTH),
                        max_width: Val::Percent(95.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(28.0)),
                        row_gap: Val::Px(14.0),
                        ..default()
                    },
                    BackgroundColor(PAPER_COLOR),
                ))
                .with_children(|paper| {
                    paper.spawn(line("THE DAILY PITCHFORK".to_string(), 22.0));
                    paper.spawn(rule());
                    paper.spawn(line(headline.to_string(), 40.0));
                    paper.spawn(line(summary, 16.0));
                    paper.spawn(line(
                        "The purpose of the circle remains unclear.".to_string(),
                        16.0,
                    ));
                    paper.spawn(rule());
                    paper
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(28.0),
                            ..default()
                        })
                        .with_children(|columns| {
                            for (title, story) in stories {
                                columns
                                    .spawn(Node {
                                        // Both columns get the same width.
                                        flex_basis: Val::Px(0.0),
                                        flex_grow: 1.0,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|column| {
                                        for (text, size) in
                                            [(title.to_string(), 20.0), (story, 14.0)]
                                        {
                                            column.spawn((
                                                Text::new(text),
                                                TextFont::from_font_size(size),
                                                TextColor(INK_COLOR),
                                            ));
                                        }
                                    });
                            }
                        });
                    if let Some(obituary) = &obituary.text {
                        paper.spawn(rule());
                        paper.spawn(line("In Loving Memory".to_string(), 20.0));
                        paper.spawn(line(obituary.clone(), 14.0));
                    }
                    paper.spawn(rule());
                    paper.spawn(line("Press R or Enter to try again".to_string(), 16.0));
                });
        });
}

fn restart_on_key_press(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.is_some_and(|keys| keys.any_just_pressed([KeyCode::KeyR, KeyCode::Enter])) {
        next_state.set(GameState::Playing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ghouls::Ghoul, waves::WavesPlugin};
    use bevy::time::TimeUpdateStrategy;

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(1)).add_plugins((
            MinimalPlugins,
            WavesPlugin,
            GameOverPlugin,
        ));
        app.update();
        app
    }

    fn set_state(app: &mut App, state: GameState) {
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(state);
        app.update();
    }

    fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), F>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn the_game_over_screen_appears_and_goes_away_on_restart() {
        let mut app = app();

        set_state(&mut app, GameState::GameOver);
        assert_eq!(count::<With<GameOverScreen>>(&mut app), 1);

        set_state(&mut app, GameState::Playing);
        assert_eq!(count::<With<GameOverScreen>>(&mut app), 0);
    }

    /// Everything written on the front page.
    fn page(app: &mut App) -> String {
        let screen = app
            .world_mut()
            .query_filtered::<Entity, With<GameOverScreen>>()
            .single(app.world())
            .unwrap();
        let mut texts = Vec::new();
        let mut open = vec![screen];
        while let Some(entity) = open.pop() {
            if let Some(text) = app.world().get::<Text>(entity) {
                texts.push(text.0.clone());
            }
            if let Some(children) = app.world().get::<Children>(entity) {
                open.extend(children.iter());
            }
        }
        texts.join("\n")
    }

    fn identity(name: &str) -> Identity {
        Identity {
            name: name.to_string(),
            age: 7,
            biography: "Mostly water.",
        }
    }

    #[test]
    fn the_page_names_the_final_blow_and_the_best_defender() {
        let mut app = app();
        for (name, kills) in [("Skarn", 3), ("Malgrim", 12), ("Hexa", 5)] {
            app.world_mut().spawn((Ghoul, identity(name), Kills(kills)));
        }
        app.world_mut().spawn((Castle, Kills(4)));
        app.world_mut().resource_mut::<RunDuration>().0 = Duration::from_secs(61);
        app.world_mut().write_message(CastleFell {
            by: Some(identity("Blorp")),
            kind: Some(MonsterKind::RedSlime),
        });

        set_state(&mut app, GameState::GameOver);

        let page = page(&mut app);
        assert!(page.contains("Blorp, a red slime aged 7"), "{page}");
        assert!(page.contains("Mostly water."), "{page}");
        assert!(page.contains("Malgrim, a ghoul"), "{page}");
        assert!(page.contains("12 kills"), "{page}");
        assert!(page.contains("1 minute and 1 second"), "{page}");
        assert!(page.contains("wave 1"), "{page}");
        assert!(page.contains("Press R or Enter"), "{page}");
        assert!(
            HEADLINES
                .iter()
                .chain(headlines_about(MonsterKind::RedSlime))
                .any(|headline| page.contains(headline)),
            "{page}"
        );
    }

    #[test]
    fn the_castle_can_be_the_best_defender() {
        let mut app = app();
        app.world_mut().spawn((Ghoul, identity("Skarn"), Kills(0)));
        app.world_mut().spawn((Castle, Kills(1)));

        set_state(&mut app, GameState::GameOver);

        let page = page(&mut app);
        assert!(
            page.contains("The castle itself is wanted for 1 kill."),
            "{page}"
        );
    }

    #[test]
    fn a_run_without_kills_still_makes_the_news() {
        let mut app = app();
        app.world_mut().spawn((Ghoul, identity("Skarn"), Kills(0)));

        set_state(&mut app, GameState::GameOver);

        let page = page(&mut app);
        assert!(page.contains("Not one defender"), "{page}");
        assert!(page.contains("Nobody saw"), "{page}");
        assert!(!page.contains("In Loving Memory"), "{page}");
    }

    #[test]
    fn the_run_duration_stops_with_the_run_and_starts_over() {
        let mut app = app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            200,
        )));
        let duration = |app: &App| app.world().resource::<RunDuration>().0;
        for _ in 0..10 {
            app.update();
        }
        let played = duration(&app);
        assert!(played >= Duration::from_millis(1600), "{played:?}");

        set_state(&mut app, GameState::GameOver);
        let ended = duration(&app);
        app.update();
        assert_eq!(duration(&app), ended, "stopped");

        set_state(&mut app, GameState::Playing);
        assert!(duration(&app) <= Duration::from_millis(200), "started over");
    }

    #[test]
    fn a_new_run_clears_the_last_one() {
        let mut app = app();
        app.world_mut().spawn(RunScoped);
        app.world_mut().spawn(RunScoped);
        let kept = app.world_mut().spawn_empty().id();

        set_state(&mut app, GameState::GameOver);
        assert_eq!(
            count::<With<RunScoped>>(&mut app),
            2,
            "kept while game over"
        );

        set_state(&mut app, GameState::Playing);
        assert_eq!(count::<With<RunScoped>>(&mut app), 0);
        assert!(app.world().get_entity(kept).is_ok());
    }

    #[test]
    fn the_newspaper_can_name_the_slime_king() {
        let king = MonsterKind::SlimeKing;
        let identities = king.definition().identities;
        let fell = CastleFell {
            by: Some(Identity {
                name: identities.names[0].to_string(),
                age: *identities.ages.start(),
                biography: identities.biographies[0],
            }),
            kind: Some(king),
        };
        let story = final_blow_story(Some(&fell));
        assert!(
            story.starts_with(
                "The Slime King, a royal slime aged 40, landed the final blow. \
                 What we know about the Slime King so far"
            ),
            "{story}"
        );
    }

    #[test]
    fn kinds_get_the_right_article() {
        assert_eq!(with_article("ghoul"), "a ghoul");
        assert_eq!(with_article("angry mayor"), "an angry mayor");
    }

    /// The name of `victim`, who was killed by `killer`.
    fn kill(app: &mut App, kind: MonsterKind, victim: &str, killer: Entity) {
        app.world_mut().write_message(MonsterKilled {
            position: Vec3::ZERO,
            direction: Vec3::X,
            souls: 1,
            kind: Some(kind),
            victim: Some(identity(victim)),
            killer,
        });
        app.update();
    }

    #[test]
    fn the_page_remembers_a_human_who_fell() {
        let mut app = app();
        let nyx = app
            .world_mut()
            .spawn((Ghoul, identity("Nyx"), Kills(2)))
            .id();
        kill(&mut app, MonsterKind::GreenSlime, "Blorp", nyx);
        assert!(app.world().resource::<Obituary>().text.is_none());
        kill(&mut app, MonsterKind::Villager, "Gerald", nyx);
        kill(&mut app, MonsterKind::StrayDog, "Biscuit", nyx);

        set_state(&mut app, GameState::GameOver);
        let page = page(&mut app);
        assert!(page.contains("In Loving Memory"), "{page}");
        assert!(page.contains("Gerald, 7. Ran into Nyx, a ghoul."), "{page}");

        set_state(&mut app, GameState::Playing);
        assert!(app.world().resource::<Obituary>().text.is_none());
    }

    #[test]
    fn every_fallen_human_can_be_remembered_but_the_mayor_always_is() {
        let mut remembered = std::collections::HashSet::new();
        for seed in 0..40 {
            let mut app = app();
            app.insert_resource(GameRng::seeded(seed));
            for name in ["Agnes", "Bob", "Pip"] {
                kill(&mut app, MonsterKind::Villager, name, Entity::PLACEHOLDER);
            }
            let text = |app: &App| app.world().resource::<Obituary>().text.clone().unwrap();
            assert!(text(&app).contains("Leaned on the wrong castle."));
            remembered.insert(text(&app));

            kill(
                &mut app,
                MonsterKind::AngryMayor,
                "Mayor Crumb",
                Entity::PLACEHOLDER,
            );
            for _ in 0..5 {
                kill(&mut app, MonsterKind::Villager, "Ned", Entity::PLACEHOLDER);
            }
            assert!(text(&app).starts_with("Mayor Crumb"));
        }
        assert_eq!(remembered.len(), 3);
    }

    #[test]
    fn headlines_never_blame_somebody_else() {
        for kind in MonsterKind::ALL {
            let mut seen: std::collections::HashSet<&str> = default();
            for seed in 0..30 {
                let mut app = app();
                app.insert_resource(GameRng::seeded(seed));
                app.world_mut().write_message(CastleFell {
                    by: Some(identity("Somebody")),
                    kind: Some(kind),
                });
                set_state(&mut app, GameState::GameOver);
                let page = page(&mut app);
                let fitting = headlines_about(kind)
                    .iter()
                    .find(|headline| page.contains(**headline));
                let general = HEADLINES.iter().any(|headline| page.contains(headline));
                assert!(fitting.is_some() || general, "{kind:?}: {page}");
                seen.extend(fitting);
            }
            assert!(!seen.is_empty(), "{kind:?} makes headlines");
        }
    }
}
