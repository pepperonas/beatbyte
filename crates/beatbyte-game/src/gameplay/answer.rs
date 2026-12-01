//! The neck's answers to a streak and to a miss (plan
//! `docs/plans/aaa-look.md`, stage 3).
//!
//! **A streak milestone** — the multiplier climbing a step — sends a
//! band of light from the strike line down the board to its far end,
//! and the camera leans in for a moment. **A miss** takes the colour
//! out of the picture for an instant, and the string of the missed
//! lane buzzes: it shakes sideways and settles. An overstrum, which
//! belongs to no lane, shakes all five a little. And **a hit** rings
//! its string: the same swing, a quarter as wide.
//!
//! The shapes are pure and pinned. The band wears the unlit additive
//! textured variant the charged sheet draws with from the first frame;
//! the desaturation is the stage camera's own grade, inside the
//! tonemapping step that runs anyway. Nothing here is written while it
//! rests.

use beatbyte_core::{Lane, SessionEvent};
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::render::view::ColorGrading;

use super::stage3d::{CAMERA_LOOK, CAMERA_POS, STAGE_LAYER, Stage3d, rail_x};
use super::{GameplayScreen, HighwayLayout, PlayerIndex, PlayerSession, SessionFeedback};
use crate::config::Settings;

/// How long the band takes from the strike line to the far end.
pub const PULSE_S: f32 = 0.6;
/// The band's depth along the board, in world units.
pub const PULSE_DEPTH: f32 = 3.0;
/// The band's light as it leaves the strike line, as a factor on white.
pub const PULSE_LEVEL: f32 = 1.1;
/// The same under reduced flashing.
pub const PULSE_CALM: f32 = 0.4;
/// How long the camera's lean lasts.
pub const PUSH_S: f32 = 0.42;
/// How far the camera leans in at most, in world units. A fortieth of
/// its distance to the strike line: felt, and the notes stay where the
/// eye has them.
pub const PUSH: f32 = 0.14;
/// The share of the picture's colour a full miss takes away.
pub const DRAIN: f32 = 0.6;
/// How long a string buzzes.
pub const BUZZ_S: f32 = 0.34;
/// How fast it shakes, in cycles a second.
pub const BUZZ_HZ: f32 = 31.0;
/// How far a missed lane's string swings at first, in world units.
pub const BUZZ_REACH: f32 = 0.022;
/// An overstrum's share of that, on every string.
pub const BUZZ_OVERSTRUM: f32 = 0.45;
/// How far a string swings at first after its note was hit: it rings,
/// where a missed one buzzes.
pub const RING_REACH: f32 = 0.006;
/// How far above the board the band lies: over the charged sheet,
/// under the lane lines.
const HEIGHT: f32 = 0.003;

/// The band's colour: warm light. White added to a dark board is grey
/// paint — the first cut photographed as a slab.
pub const PULSE_TONE: Color = Color::srgb(1.0, 0.8, 0.42);
/// Where along the band (0 its trailing end, 1 its leading edge) its
/// crest lies.
pub const CREST: f32 = 0.9;

/// The band's light at `along` of its depth (0 trailing, 1 leading):
/// a crest just behind the leading edge and a tail that thins out
/// behind it — a front that travels, not a bar that slides. Zero at
/// both ends and outside. Pure — pinned.
#[must_use]
pub fn front_profile(along: f32) -> f32 {
    if !(0.0..=1.0).contains(&along) {
        return 0.0;
    }
    if along >= CREST {
        let t = (1.0 - along) / (1.0 - CREST);
        t * t * (3.0 - 2.0 * t)
    } else {
        (along / CREST).powi(3)
    }
}

/// The band's texture: white, [`front_profile`] along `u` in the
/// alpha, smoothly sampled.
#[must_use]
pub fn front_texture() -> Image {
    use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
    let mut image = super::ribbon::image(64, 4, |u, _| front_profile(u));
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Whether the multiplier climbed: a milestone is a step up, never a
/// fall and never Hype doubling what was there. Pure — pinned.
#[must_use]
pub fn milestone(before: u32, now: u32) -> bool {
    now > before
}

/// Where the band is at `age` seconds, as a share of the way from the
/// strike line (0) to the board's far end (1), and how much of its
/// light is left. `None` before it starts and once it has arrived.
/// Fast off the line and slowing, like the hit's wave. Pure — pinned.
#[must_use]
pub fn pulse(age: f32) -> Option<(f32, f32)> {
    if !(0.0..PULSE_S).contains(&age) {
        return None;
    }
    let t = age / PULSE_S;
    let along = 1.0 - (1.0 - t).powi(2);
    Some((along, (1.0 - t).powi(2)))
}

/// How far the camera leans in at `age` seconds after a milestone:
/// quickly there, slowly back, home at [`PUSH_S`] and before zero.
/// Pure — pinned.
#[must_use]
pub fn push(age: f32) -> f32 {
    if !(0.0..PUSH_S).contains(&age) {
        return 0.0;
    }
    let t = age / PUSH_S;
    // Peaks at a fifth of the way: t·(1−t)⁴, scaled to 1 at its top.
    const TOP: f32 = 0.2 * 0.8 * 0.8 * 0.8 * 0.8;
    PUSH * t * (1.0 - t).powi(4) / TOP
}

/// The picture's saturation while a miss of `strength` (0 to 1) is
/// showing, from its resting `base`. Pure — pinned.
#[must_use]
pub fn drained(base: f32, strength: f32) -> f32 {
    base * (1.0 - DRAIN * strength.clamp(0.0, 1.0))
}

/// A buzzing string at `age` seconds: how far it stands from its rest
/// (signed, as a share of its first swing) and how much wider than
/// itself it is drawn — a string that moves faster than the picture
/// can follow is a blur. `None` once it has settled. Pure — pinned.
#[must_use]
pub fn buzz(age: f32) -> Option<(f32, f32)> {
    if !(0.0..BUZZ_S).contains(&age) {
        return None;
    }
    let left = (1.0 - age / BUZZ_S).powi(2);
    let swing = (core::f32::consts::TAU * BUZZ_HZ * age).cos() * left;
    Some((swing, 1.0 + 2.5 * left))
}

/// How wide a string of first swing `reach` is drawn when a full buzz
/// would be `wide` times itself: the blur belongs to the swing, so a
/// ringing string barely thickens. Pure — pinned.
#[must_use]
pub fn widened(wide: f32, reach: f32) -> f32 {
    1.0 + (wide - 1.0) * (reach / BUZZ_REACH).clamp(0.0, 1.0)
}

/// One player's milestone band.
#[derive(Component)]
pub struct PulseBand {
    /// Owning player.
    pub player: usize,
    /// Seconds since the milestone; past [`PULSE_S`] at rest.
    pub age: f32,
    /// The multiplier step last seen.
    pub level: u32,
}

/// One lane's string on a player's neck.
#[derive(Component)]
pub struct NeckString {
    /// Owning player.
    pub player: usize,
    /// Its lane.
    pub lane: Lane,
    /// Where it lies at rest, in world x.
    pub rest: f32,
    /// Seconds since it was set buzzing; past [`BUZZ_S`] at rest.
    pub age: f32,
    /// This buzz's first swing, in world units.
    pub reach: f32,
}

impl NeckString {
    /// A string at rest at `rest`.
    #[must_use]
    pub fn at(player: usize, lane: Lane, rest: f32) -> Self {
        NeckString {
            player,
            lane,
            rest,
            age: f32::INFINITY,
            reach: 0.0,
        }
    }
}

/// Park one dark band on every player's board.
pub fn spawn_answers(
    mut commands: Commands,
    settings: Res<Settings>,
    layout: Res<HighwayLayout>,
    players: Query<&PlayerIndex, With<PlayerSession>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !super::stage3d::neck_fx(&settings) {
        return;
    }
    let mesh = meshes.add(Plane3d::default().mesh().size(1.0, 1.0));
    let texture = images.add(front_texture());
    for index in &players {
        let (left, right) = (
            rail_x(&layout, index.0, -1.0),
            rail_x(&layout, index.0, 1.0),
        );
        commands.spawn((
            GameplayScreen,
            Stage3d,
            PulseBand {
                player: index.0,
                age: f32::INFINITY,
                level: 1,
            },
            super::stage3d::on_the_neck(),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: super::ribbon::lit(PULSE_TONE, 0.0),
                base_color_texture: Some(texture.clone()),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                ..default()
            })),
            // Turned a quarter: the texture's `u` runs along the board
            // toward its far end, so the crest leads.
            Transform::from_xyz((left + right) / 2.0, HEIGHT, 0.0)
                .with_rotation(Quat::from_rotation_y(core::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(PULSE_DEPTH, 1.0, (right - left) - 0.22)),
            Visibility::Hidden,
            RenderLayers::layer(STAGE_LAYER),
        ));
    }
}

/// Start, run and put away the band, the lean, the drained colour and
/// the buzzing strings.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // Bevy system: params are DI
pub fn drive_answers(
    time: Res<Time>,
    settings: Res<Settings>,
    miss: Option<Res<super::miss_feedback::MissVisual>>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut feedback: MessageReader<SessionFeedback>,
    mut bands: Query<
        (
            &mut PulseBand,
            &mut Transform,
            &mut Visibility,
            &MeshMaterial3d<StandardMaterial>,
        ),
        (Without<Camera3d>, Without<NeckString>),
    >,
    mut strings: Query<(&mut NeckString, &mut Transform), (Without<Camera3d>, Without<PulseBand>)>,
    mut cameras: Query<
        (&mut Transform, Option<&mut ColorGrading>),
        (With<Camera3d>, With<Stage3d>),
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut rest_saturation: Local<Option<f32>>,
    mut leaned: Local<f32>,
) {
    let delta = time.delta_secs();
    let gain = settings.fx_intensity.clamp(0.0, 1.0);
    let (centre, length) = super::stage3d::board_span();
    let far = centre - length / 2.0;

    // The band, and how far the camera leans for the youngest one.
    let mut lean = 0.0f32;
    for (mut band, mut transform, mut visibility, material) in &mut bands {
        let level = players
            .iter()
            .find(|(index, _)| index.0 == band.player)
            .map_or(1, |(_, player)| {
                player.session.performance().streak_multiplier()
            });
        if milestone(band.level, level) && gain > 0.0 {
            band.age = 0.0;
        } else if band.age.is_finite() {
            band.age += delta;
        }
        if band.level != level {
            band.level = level;
        }
        if !band.age.is_finite() {
            continue;
        }
        if settings.screen_shake {
            lean = lean.max(push(band.age) * gain);
        }
        let Some((along, left)) = pulse(band.age) else {
            visibility.set_if_neq(Visibility::Hidden);
            if band.age >= PULSE_S.max(PUSH_S) {
                band.age = f32::INFINITY;
            }
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        transform.translation.z = far * along;
        let top = if settings.reduced_flashing {
            PULSE_CALM
        } else {
            PULSE_LEVEL
        };
        if let Some(mut paint) = materials.get_mut(&material.0) {
            paint.base_color = super::ribbon::lit(PULSE_TONE, top * left * gain);
        }
    }

    // The strings: set swinging by this frame's hits and misses. Each
    // strike is a first swing in world units; a string takes the
    // widest that reaches it.
    let miss_reach = BUZZ_REACH * gain * settings.miss_intensity.clamp(0.0, 1.0);
    let mut struck: Vec<(usize, Option<Lane>, f32)> = Vec::new();
    for message in feedback.read() {
        let lanes_of = |event_index: usize| {
            players
                .iter()
                .find(|(index, _)| index.0 == message.player_index)
                .and_then(|(_, player)| player.session.track().events().get(event_index))
                .map(|event| event.lanes)
        };
        match message.event {
            SessionEvent::NoteMissed { event_index } => {
                for lane in lanes_of(event_index).iter().flat_map(|lanes| lanes.iter()) {
                    struck.push((message.player_index, Some(lane), miss_reach));
                }
            }
            SessionEvent::NoteHit { event_index, .. } => {
                for lane in lanes_of(event_index).iter().flat_map(|lanes| lanes.iter()) {
                    struck.push((message.player_index, Some(lane), RING_REACH * gain));
                }
            }
            SessionEvent::Overstrum => {
                struck.push((message.player_index, None, miss_reach * BUZZ_OVERSTRUM));
            }
            _ => {}
        }
    }
    for (mut string, mut transform) in &mut strings {
        let reach = struck
            .iter()
            .filter(|(player, lane, _)| {
                *player == string.player && lane.is_none_or(|lane| lane == string.lane)
            })
            .map(|(_, _, reach)| *reach)
            .fold(0.0f32, f32::max);
        if reach > 0.0 {
            string.age = 0.0;
            string.reach = reach;
        } else if string.age.is_finite() {
            string.age += delta;
        } else {
            continue;
        }
        match buzz(string.age) {
            Some((swing, wide)) => {
                transform.translation.x = string.rest + swing * string.reach;
                transform.scale.x = widened(wide, string.reach);
            }
            None => {
                transform.translation.x = string.rest;
                transform.scale.x = 1.0;
                string.age = f32::INFINITY;
            }
        }
    }

    // The camera: the lean, and the colour a miss takes.
    let strength = miss.map_or(0.0, |miss| miss.peak(time.elapsed_secs(), &settings));
    for (mut transform, grading) in &mut cameras {
        // Exactly, not within a tolerance: the last frame of a lean is
        // a small step, and skipping it left the camera a hair off home.
        #[allow(clippy::float_cmp)]
        if lean != *leaned {
            let forward = (CAMERA_LOOK - CAMERA_POS).normalize();
            transform.translation = CAMERA_POS + forward * lean;
        }
        if let Some(mut grading) = grading {
            let base = *rest_saturation.get_or_insert(grading.global.post_saturation);
            let wanted = drained(base, strength);
            if (grading.global.post_saturation - wanted).abs() > 1e-4 {
                grading.global.post_saturation = wanted;
            }
        }
    }
    *leaned = lean;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_milestone_is_a_step_up_only() {
        assert!(milestone(1, 2));
        assert!(milestone(3, 4));
        assert!(!milestone(2, 2));
        assert!(!milestone(4, 1), "a broken streak is not a milestone");
    }

    #[test]
    fn the_band_runs_the_whole_board_fast_first_and_fading() {
        assert_eq!(pulse(-0.01), None);
        assert_eq!(pulse(PULSE_S), None);
        let (start, bright) = pulse(0.0).expect("starts at once");
        assert_eq!(start, 0.0);
        assert!((bright - 1.0).abs() < 1e-6);
        let mut last = (0.0, 1.0);
        for step in 1..20 {
            let now = pulse(PULSE_S * step as f32 / 20.0).expect("running");
            assert!(now.0 > last.0, "the band stands still or runs back");
            assert!(now.1 < last.1, "the band brightens again");
            last = now;
        }
        assert!(last.0 > 0.99 && last.1 < 0.01);
        // Half the way in under a third of the time.
        assert!(pulse(PULSE_S * 0.3).expect("running").0 > 0.5);
    }

    #[test]
    fn the_band_is_a_front_with_a_tail_and_no_hard_edge() {
        assert_eq!(front_profile(0.0), 0.0);
        assert_eq!(front_profile(1.0), 0.0);
        assert_eq!(front_profile(1.2), 0.0);
        assert!((front_profile(CREST) - 1.0).abs() < 1e-6);
        // The tail is long and thin, the leading edge short.
        assert!(front_profile(0.45) < 0.15);
        const { assert!(CREST > 0.8) };
        // No step a sampler would show as an edge.
        let mut last = 0.0;
        for step in 0..=200 {
            let now = front_profile(step as f32 / 200.0);
            assert!((now - last).abs() < 0.12, "a hard edge at {step}");
            last = now;
        }
    }

    #[test]
    fn the_camera_leans_in_quickly_and_comes_home() {
        assert_eq!(push(-0.1), 0.0);
        assert_eq!(push(PUSH_S), 0.0);
        assert_eq!(push(0.0), 0.0);
        let top = (0..=100)
            .map(|step| push(PUSH_S * step as f32 / 100.0))
            .fold(0.0f32, f32::max);
        assert!((top - PUSH).abs() < 1e-3, "the peak is {top}");
        assert!((push(PUSH_S * 0.2) - PUSH).abs() < 1e-5, "peaks early");
        assert!(push(PUSH_S * 0.9) < PUSH * 0.01, "no jolt on the way home");
        // Small against the camera's distance to the strike line.
        assert!(PUSH < CAMERA_POS.length() / 30.0);
    }

    #[test]
    fn a_miss_takes_colour_and_gives_it_all_back() {
        assert_eq!(drained(1.15, 0.0), 1.15);
        assert!((drained(1.0, 1.0) - (1.0 - DRAIN)).abs() < 1e-6);
        assert!(drained(1.15, 0.5) < 1.15 && drained(1.15, 0.5) > drained(1.15, 1.0));
        assert_eq!(drained(1.15, 7.0), drained(1.15, 1.0));
        assert!(drained(1.15, 1.0) > 0.0, "never a black-and-white picture");
    }

    #[test]
    fn a_string_swings_both_ways_dies_down_and_settles() {
        assert_eq!(buzz(BUZZ_S), None);
        assert_eq!(buzz(-0.01), None);
        let (first, wide) = buzz(0.0).expect("starts at once");
        assert!((first - 1.0).abs() < 1e-6);
        assert!(wide > 2.0, "a fast string is a blur");
        let samples: Vec<(f32, f32)> = (0..340).filter_map(|ms| buzz(ms as f32 / 1000.0)).collect();
        assert!(samples.iter().any(|(swing, _)| *swing < -0.5), "one-sided");
        let crossings = samples
            .windows(2)
            .filter(|pair| pair[0].0.signum() != pair[1].0.signum())
            .count();
        assert!(crossings >= 12, "a wobble, not a buzz: {crossings}");
        let late = samples[samples.len() - 20..]
            .iter()
            .map(|(swing, _)| swing.abs())
            .fold(0.0f32, f32::max);
        assert!(late < 0.01, "still swinging at the end: {late}");
        assert!(samples.last().expect("samples").1 < 1.01);
    }

    fn world() -> App {
        use beatbyte_core::{
            Difficulty, LaneSet, NoteEvent, ScoreConfig, TempoMap, TimingWindows, Track,
            TrackSession,
        };
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Time>()
            .init_resource::<super::super::miss_feedback::MissVisual>()
            .add_message::<SessionFeedback>()
            .insert_resource(Settings {
                stage_3d: true,
                ..default()
            })
            .insert_resource(HighwayLayout::for_players(1))
            .add_systems(Update, drive_answers);
        let notes = (0..12)
            .map(|i| NoteEvent::tap(1.0 + f64::from(i) * 0.5, LaneSet::single(Lane::Three)))
            .collect();
        let track = Track::new(
            Difficulty::Medium,
            TempoMap::constant(120.0, 0.0),
            notes,
            vec![],
        )
        .expect("valid track");
        app.world_mut().spawn((
            PlayerIndex(0),
            PlayerSession {
                session: TrackSession::new(track, TimingWindows::default(), ScoreConfig::default()),
                frame_events: Vec::new(),
                spawn_cursor: 0,
            },
        ));
        app.world_mut().spawn((
            Stage3d,
            Camera3d::default(),
            Transform::from_translation(CAMERA_POS).looking_at(CAMERA_LOOK, Vec3::Y),
            super::super::grade::Look::default().grading(),
        ));
        for lane in Lane::ALL {
            app.world_mut().spawn((
                NeckString::at(0, lane, 0.5),
                Transform::from_xyz(0.5, 0.005, 0.0),
            ));
        }
        app
    }

    /// One frame. The system lives in the schedule, not in a one-off
    /// run: what it remembers between frames is part of what is tested.
    fn step(app: &mut App, ms: u64) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(core::time::Duration::from_millis(ms));
        app.update();
    }

    fn play(app: &mut App, notes: usize) {
        use beatbyte_core::{GameInput, InputKind};
        let mut players = app.world_mut().query::<&mut PlayerSession>();
        let mut player = players.single_mut(app.world_mut()).expect("a player");
        let mut events = Vec::new();
        for i in 0..notes {
            let at = 1.0 + i as f64 * 0.5;
            for kind in [
                InputKind::FretDown(Lane::Three),
                InputKind::Strum,
                InputKind::FretUp(Lane::Three),
            ] {
                player
                    .session
                    .handle(GameInput { time_s: at, kind }, &mut events);
            }
        }
    }

    fn camera(app: &mut App) -> (Vec3, f32) {
        app.world_mut()
            .query_filtered::<(&Transform, &ColorGrading), With<Camera3d>>()
            .single(app.world())
            .map(|(transform, grading)| (transform.translation, grading.global.post_saturation))
            .expect("the stage camera")
    }

    #[test]
    fn the_multiplier_climbing_sends_the_band_and_leans_the_camera() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = world();
        app.world_mut()
            .run_system_once(spawn_answers)
            .expect("spawn");
        step(&mut app, 16);
        let band = |app: &mut App| {
            app.world_mut()
                .query::<(&PulseBand, &Transform, &Visibility)>()
                .single(app.world())
                .map(|(band, transform, visibility)| {
                    (band.age, transform.translation.z, *visibility)
                })
                .expect("the band")
        };
        assert_eq!(band(&mut app).2, Visibility::Hidden);
        assert_eq!(camera(&mut app).0, CAMERA_POS, "at rest the camera is home");

        play(&mut app, 10);
        step(&mut app, 16);
        assert_eq!(band(&mut app).0, 0.0, "the step up starts the band");
        step(&mut app, 80);
        let (_, z, visibility) = band(&mut app);
        assert_eq!(visibility, Visibility::Inherited);
        assert!(z < -3.0, "it has left the strike line: {z}");
        let moved = camera(&mut app).0;
        let lean = (moved - CAMERA_POS).length();
        assert!(lean > PUSH * 0.5 && lean <= PUSH + 1e-4, "leaning {lean}");
        assert!(moved.z < CAMERA_POS.z, "toward the board");
        // And everything is put away again.
        for _ in 0..12 {
            step(&mut app, 80);
        }
        assert_eq!(band(&mut app).2, Visibility::Hidden);
        assert_eq!(camera(&mut app).0, CAMERA_POS);
    }

    #[test]
    fn screen_shake_off_keeps_the_camera_still() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = world();
        app.world_mut().resource_mut::<Settings>().screen_shake = false;
        app.world_mut()
            .run_system_once(spawn_answers)
            .expect("spawn");
        step(&mut app, 16);
        play(&mut app, 10);
        step(&mut app, 16);
        step(&mut app, 80);
        assert_eq!(camera(&mut app).0, CAMERA_POS);
    }

    #[test]
    fn a_miss_drains_the_picture_and_buzzes_its_own_string() {
        let mut app = world();
        step(&mut app, 16);
        let rest = camera(&mut app).1;
        let now = app.world().resource::<Time>().elapsed_secs();
        app.world_mut()
            .resource_mut::<super::super::miss_feedback::MissVisual>()
            .trigger(0, now, 1.0);
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<PlayerSession>>()
            .single(app.world())
            .expect("a player");
        app.world_mut().write_message(SessionFeedback {
            player,
            player_index: 0,
            event: SessionEvent::NoteMissed { event_index: 0 },
        });
        step(&mut app, 4);
        assert!(camera(&mut app).1 < rest * 0.8, "the colour stays");
        let strings = |app: &mut App| {
            app.world_mut()
                .query::<(&NeckString, &Transform)>()
                .iter(app.world())
                .map(|(string, transform)| {
                    (string.lane, transform.translation.x, transform.scale.x)
                })
                .collect::<Vec<_>>()
        };
        for (lane, x, wide) in strings(&mut app) {
            if lane == Lane::Three {
                assert!((x - 0.5).abs() > 0.005, "the missed string stands still");
                assert!(wide > 1.5);
            } else {
                assert_eq!((x, wide), (0.5, 1.0), "another lane's string moved");
            }
        }
        // Half a second later: colour back, string at rest, exactly.
        for _ in 0..8 {
            step(&mut app, 80);
        }
        assert!((camera(&mut app).1 - rest).abs() < 1e-3);
        for (_, x, wide) in strings(&mut app) {
            assert_eq!((x, wide), (0.5, 1.0));
        }
    }

    #[test]
    fn a_hit_rings_its_string_far_less_than_a_miss_buzzes_it() {
        let mut app = world();
        step(&mut app, 16);
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<PlayerSession>>()
            .single(app.world())
            .expect("a player");
        app.world_mut().write_message(SessionFeedback {
            player,
            player_index: 0,
            event: SessionEvent::NoteHit {
                event_index: 0,
                judgment: beatbyte_core::Judgment::Perfect,
                offset_s: 0.0,
            },
        });
        step(&mut app, 4);
        for (string, transform) in app
            .world_mut()
            .query::<(&NeckString, &Transform)>()
            .iter(app.world())
        {
            let off = (transform.translation.x - 0.5).abs();
            if string.lane == Lane::Three {
                assert!(off > 0.001 && off <= RING_REACH, "ringing {off}");
                assert!(transform.scale.x < 2.0, "a ring is not a blur");
            } else {
                assert_eq!(off, 0.0, "another lane's string rang");
            }
        }
        const { assert!(RING_REACH < BUZZ_REACH / 3.0) };
        assert_eq!(widened(3.5, BUZZ_REACH), 3.5);
        assert_eq!(widened(3.5, 0.0), 1.0);
    }

    #[test]
    fn an_overstrum_shakes_every_string_a_little() {
        let mut app = world();
        step(&mut app, 16);
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<PlayerSession>>()
            .single(app.world())
            .expect("a player");
        app.world_mut().write_message(SessionFeedback {
            player,
            player_index: 0,
            event: SessionEvent::Overstrum,
        });
        step(&mut app, 4);
        let mut moved = 0;
        for (string, transform) in app
            .world_mut()
            .query::<(&NeckString, &Transform)>()
            .iter(app.world())
        {
            let off = (transform.translation.x - 0.5).abs();
            assert!(
                off > 0.001 && off < BUZZ_REACH * 0.6,
                "{:?}: {off}",
                string.lane
            );
            moved += 1;
        }
        assert_eq!(moved, 5);
    }
}
