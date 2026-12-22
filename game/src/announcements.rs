//! Announces every wave with a large title that fades in and out (see
//! `docs/gdd/progression.md`). Waves that bring a new kind of monster have their own title.
//! The first other wave after the castle moved up gets a title about its new tier, and all
//! others draw a random one.

use std::time::Duration;

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    GameState, GameSystems, configure_game_systems,
    monster_kinds::MonsterKind,
    random::GameRng,
    tiers::{MovedUp, Tier},
    waves::Waves,
};

/// How long an announcement stays on screen, including fading in and out.
pub const ANNOUNCEMENT_DURATION: Duration = Duration::from_millis(4000);
const FADE_IN: Duration = Duration::from_millis(300);
const FADE_OUT: Duration = Duration::from_millis(1200);
const SHADOW_ALPHA: f32 = 0.6;

/// Titles for waves that bring nothing new, except more.
const TITLES: &[&str] = &[
    "They Brought Friends",
    "More of the Same, but More",
    "The Pond Must Be Empty by Now",
    "A Damp Surprise",
    "Nature Is Upset",
    "The Swamp Sends Its Regards",
    "Somebody Tell Them We're Closed",
    "Slightly Too Many",
    "Peace Talks Have Failed",
    "Please Mind the Puddles",
    "Not the Candles Again",
    "They Know Where You Live",
    "It's Getting Sticky",
    "Evil Never Sleeps, Unfortunately",
    "This Is About the Circle, Isn't It",
    "An Unreasonable Amount of Wildlife",
];

/// A wave's announcement on screen.
#[derive(Component, Debug)]
pub struct Announcement;

/// Text that fades in, stays for a while, fades out and is gone. Its lines are its children,
/// see [`fading_line`].
#[derive(Component, Debug)]
pub struct Fading(Timer);

impl Fading {
    /// `duration` includes fading in and out.
    pub fn for_duration(duration: Duration) -> Self {
        Self(Timer::new(duration, TimerMode::Once))
    }
}

/// A centered line of [`Fading`] text. It starts out invisible.
pub fn fading_line(text: String, size: f32) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(size),
        TextLayout::justify(Justify::Center),
        TextColor(Color::WHITE.with_alpha(0.0)),
        TextShadow {
            offset: Vec2::splat(2.0),
            color: Color::BLACK.with_alpha(0.0),
        },
    )
}

/// What was announced last this run.
#[derive(Resource, Debug, Default)]
struct LastAnnounced {
    wave: u32,
    title: &'static str,
    /// The tier the castle moved up to, until a wave mentions it.
    new_tier: Option<Tier>,
}

pub struct AnnouncementsPlugin;

impl Plugin for AnnouncementsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<MovedUp>()
            .init_resource::<LastAnnounced>()
            .add_systems(OnEnter(GameState::Playing), forget_announcements)
            .add_systems(
                Update,
                (announce_waves, fade_texts)
                    .chain()
                    .in_set(GameSystems::Feedback),
            );
    }
}

/// The title of wave `wave`: its own if it brings a new kind of monster, or else the one of
/// the `new_tier`, or else a random one other than `last`. Mentioning the new tier takes it.
fn wave_title(
    wave: u32,
    last: &str,
    new_tier: &mut Option<Tier>,
    rng: &mut GameRng,
) -> &'static str {
    let debut = MonsterKind::ALL
        .into_iter()
        .map(MonsterKind::definition)
        .find(|definition| definition.first_wave == wave);
    if let Some(definition) = debut {
        return definition.debut_title;
    }
    if let Some(tier) = new_tier.take() {
        return tier.definition().wave_title;
    }
    let titles: Vec<&'static str> = TITLES
        .iter()
        .copied()
        .filter(|title| *title != last)
        .collect();
    titles[rng.random_range(0..titles.len())]
}

/// A new run announces its waves from the start.
fn forget_announcements(mut last: ResMut<LastAnnounced>) {
    *last = LastAnnounced::default();
}

/// Shows each new wave's announcement, in place of the previous one if that's still there.
fn announce_waves(
    mut commands: Commands,
    waves: Res<Waves>,
    mut last: ResMut<LastAnnounced>,
    mut rng: ResMut<GameRng>,
    mut moved_up: MessageReader<MovedUp>,
    previous: Query<Entity, With<Announcement>>,
) {
    if let Some(MovedUp(tier)) = moved_up.read().last() {
        last.new_tier = Some(*tier);
    }
    if waves.number == 0 || waves.number == last.wave {
        return;
    }
    for announcement in &previous {
        commands.entity(announcement).despawn();
    }
    let last = &mut *last;
    let title = wave_title(waves.number, last.title, &mut last.new_tier, &mut rng);
    last.wave = waves.number;
    last.title = title;

    commands.spawn((
        Name::new("Wave announcement"),
        Announcement,
        Fading::for_duration(ANNOUNCEMENT_DURATION),
        DespawnOnExit(GameState::Playing),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(14.0),
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(4.0),
            ..default()
        },
        children![
            fading_line(format!("Wave {}", waves.number), 22.0),
            fading_line(title.to_string(), 36.0),
        ],
    ));
}

/// How visible text that stays for `duration` is after `elapsed`, from 0 to 1.
fn visibility(elapsed: Duration, duration: Duration) -> f32 {
    let fade_in = elapsed.div_duration_f32(FADE_IN);
    let fade_out = duration.saturating_sub(elapsed).div_duration_f32(FADE_OUT);
    fade_in.min(fade_out).clamp(0.0, 1.0)
}

fn fade_texts(
    mut commands: Commands,
    time: Res<Time>,
    mut texts: Query<(Entity, &mut Fading, &Children)>,
    mut lines: Query<(&mut TextColor, &mut TextShadow)>,
) {
    for (entity, mut fading, children) in &mut texts {
        if fading.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = visibility(fading.0.elapsed(), fading.0.duration());
        for child in children.iter() {
            if let Ok((mut color, mut shadow)) = lines.get_mut(child) {
                color.0.set_alpha(alpha);
                shadow.color.set_alpha(alpha * SHADOW_ALPHA);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::waves::{WAVE_INTERVAL, WavesPlugin};
    use bevy::time::TimeUpdateStrategy;

    const FRAME: Duration = Duration::from_millis(100);

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(3))
            .add_plugins((MinimalPlugins, WavesPlugin, AnnouncementsPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
        app
    }

    fn run_for(app: &mut App, duration: Duration) {
        for _ in 0..duration.div_duration_f32(FRAME).ceil() as u32 {
            app.update();
        }
    }

    /// The lines of all announcements on screen.
    fn announced(app: &mut App) -> Vec<String> {
        let children: Vec<Entity> = app
            .world_mut()
            .query_filtered::<&Children, With<Announcement>>()
            .iter(app.world())
            .flat_map(|children| children.to_vec())
            .collect();
        children
            .into_iter()
            .map(|line| app.world().get::<Text>(line).unwrap().0.clone())
            .collect()
    }

    #[test]
    fn waves_with_a_new_kind_have_their_own_title() {
        let mut rng = GameRng::seeded(1);
        for kind in MonsterKind::ALL {
            let definition = kind.definition();
            assert_eq!(
                wave_title(definition.first_wave, "", &mut None, &mut rng),
                definition.debut_title
            );
            assert!(!TITLES.contains(&definition.debut_title));
        }
    }

    #[test]
    fn titles_dont_repeat_back_to_back() {
        let mut rng = GameRng::seeded(1);
        let mut last = "";
        for wave in 1..500 {
            let title = wave_title(wave, last, &mut None, &mut rng);
            assert_ne!(title, last, "wave {wave}");
            last = title;
        }
    }

    #[test]
    fn a_wave_is_announced_and_the_announcement_goes_away() {
        let mut app = app();
        run_for(&mut app, Duration::from_secs(1));
        let title = MonsterKind::GreenSlime.definition().debut_title;
        assert_eq!(announced(&mut app), ["Wave 1", title]);

        run_for(&mut app, ANNOUNCEMENT_DURATION);
        assert!(announced(&mut app).is_empty());

        run_for(&mut app, WAVE_INTERVAL - ANNOUNCEMENT_DURATION);
        assert_eq!(announced(&mut app)[0], "Wave 2");
    }

    #[test]
    fn announcements_fade_in_and_out() {
        assert_eq!(visibility(Duration::ZERO, ANNOUNCEMENT_DURATION), 0.0);
        assert_eq!(
            visibility(ANNOUNCEMENT_DURATION / 2, ANNOUNCEMENT_DURATION),
            1.0
        );
        let fading = visibility(ANNOUNCEMENT_DURATION - FADE_OUT / 2, ANNOUNCEMENT_DURATION);
        assert!((fading - 0.5).abs() < 1e-3, "{fading}");
        assert_eq!(
            visibility(ANNOUNCEMENT_DURATION, ANNOUNCEMENT_DURATION),
            0.0
        );
    }

    #[test]
    fn a_new_run_announces_the_first_wave_again() {
        let mut app = app();
        run_for(&mut app, Duration::from_secs(1));

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
            if state == GameState::GameOver {
                assert!(announced(&mut app).is_empty(), "gone with the castle");
            }
        }
        app.update();

        assert_eq!(announced(&mut app)[0], "Wave 1");
    }

    #[test]
    fn the_wave_after_moving_up_mentions_the_new_tier_once() {
        let mut app = app();
        run_for(&mut app, Duration::from_secs(1));
        app.world_mut().write_message(MovedUp(Tier::Tower));

        run_for(&mut app, WAVE_INTERVAL);
        let title = Tier::Tower.definition().wave_title;
        assert_eq!(announced(&mut app), ["Wave 2", title]);

        run_for(&mut app, WAVE_INTERVAL * 2);
        assert_eq!(announced(&mut app)[0], "Wave 4");
        assert_ne!(announced(&mut app)[1], title);
    }

    #[test]
    fn a_new_kind_goes_first_and_the_new_tier_waits() {
        let mut rng = GameRng::seeded(1);
        let mut new_tier = Some(Tier::Tower);
        let debut = MonsterKind::RedSlime.definition();
        let title = wave_title(debut.first_wave, "", &mut new_tier, &mut rng);
        assert_eq!(title, debut.debut_title);
        let title = wave_title(debut.first_wave + 1, title, &mut new_tier, &mut rng);
        assert_eq!(title, Tier::Tower.definition().wave_title);
    }
}
