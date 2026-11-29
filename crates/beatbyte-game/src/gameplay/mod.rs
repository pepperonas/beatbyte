//! The gameplay screen: highways, notes, judgment, HUD.
//!
//! Layer discipline: every gameplay *rule* lives in
//! [`beatbyte_core::TrackSession`]. This module feeds it inputs with
//! song-clock timestamps, advances it once per frame, and renders what
//! it reports. Rendering derives note positions from the song timeline
//! every frame — nothing here integrates positions incrementally.
//!
//! Players are entities: each carries its own [`PlayerSession`],
//! [`PlayerIndex`] and [`PlayerDevice`]. Local multiplayer spawns more
//! of them; every system below iterates players instead of assuming
//! one.

pub mod arc;
pub mod backline;
pub mod band;
pub mod crowd;
pub mod crowd_cards;
pub mod debug_overlay;
pub mod feedback;
pub mod figure;
pub mod flame;
pub mod fog;
pub mod fx;
pub mod hotplug;
pub mod hud;
pub mod input;
pub mod lightshow;
pub mod lyrics;
pub mod miss_feedback;
pub mod monitors;
pub mod notes;
pub mod pa;
pub mod render_scale;
pub mod rig;
pub mod spark3d;
pub mod stage3d;
pub mod starpower;
pub mod strike;
pub mod vocal;
mod whammy;

use beatbyte_core::{
    Lane, PlayerPerformance, ScoreConfig, SessionEvent, TimingWindows, TrackSession,
};
use bevy::prelude::*;

use crate::audio_sys::{GameClock, Music};
use crate::boot::{LoadedSong, SongAudio};
use crate::multiplayer::{DeviceId, MultiplayerMode, PLAYER_COLORS, PlayerRoster};
use crate::palette;
use crate::song_select::SelectedDifficulty;
use crate::states::{AppState, GamePhase};

/// Y position of the receptor row (notes are judged here).
pub const RECEPTOR_Y: f32 = -240.0;

/// Notes spawn when they are this many seconds away.
pub const SPAWN_LOOKAHEAD_S: f64 = 2.6;

/// Count-in before the music starts: the clock runs negative while
/// the first notes scroll in, so songs never open with a wall.
pub const PREROLL_S: f64 = 2.0;

/// Where each player's highway sits and how big everything is.
#[derive(Resource, Debug, Clone)]
pub struct HighwayLayout {
    origins: Vec<f32>,
    /// Per player: whether the highway is drawn mirrored (a
    /// left-handed player — green on the right).
    mirrored: Vec<bool>,
    /// Center-to-center lane spacing in pixels.
    pub lane_step: f32,
}

impl HighwayLayout {
    /// Layout for a player count (1–4).
    #[must_use]
    pub fn for_players(count: usize) -> HighwayLayout {
        let (origins, lane_step) = match count.max(1) {
            1 => (vec![0.0], 76.0),
            2 => (vec![-330.0, 330.0], 64.0),
            3 => (vec![-420.0, 0.0, 420.0], 48.0),
            _ => (vec![-465.0, -155.0, 155.0, 465.0], 40.0),
        };
        let mirrored = vec![false; origins.len()];
        HighwayLayout {
            origins,
            mirrored,
            lane_step,
        }
    }

    /// Draw one player's highway mirrored (or not). The ONLY place a
    /// left-handed player is honoured on screen: every lane position
    /// goes through [`HighwayLayout::lane_x`].
    #[must_use]
    pub fn with_mirror(mut self, player: usize, mirrored: bool) -> HighwayLayout {
        if let Some(slot) = self.mirrored.get_mut(player) {
            *slot = mirrored;
        }
        self
    }

    /// Whether a player's highway is drawn mirrored.
    #[must_use]
    pub fn mirrored(&self, player: usize) -> bool {
        self.mirrored.get(player).copied().unwrap_or(false)
    }

    /// Where a lane sits counted from the left, 0..5: its own index,
    /// or the other end of the neck for a mirrored player.
    #[must_use]
    pub fn slot(&self, player: usize, lane: Lane) -> usize {
        let index = lane.index();
        if self.mirrored(player) {
            4 - index
        } else {
            index
        }
    }

    /// Number of players in this layout.
    #[must_use]
    pub fn players(&self) -> usize {
        self.origins.len()
    }

    /// The x center of a player's highway.
    #[must_use]
    pub fn origin(&self, player: usize) -> f32 {
        self.origins.get(player).copied().unwrap_or(0.0)
    }

    /// The x position of a lane's center for a player.
    #[must_use]
    pub fn lane_x(&self, player: usize, lane: Lane) -> f32 {
        self.origin(player) + (self.slot(player, lane) as f32 - 2.0) * self.lane_step
    }

    /// Width of one highway bed.
    #[must_use]
    pub fn bed_width(&self) -> f32 {
        self.lane_step * 5.0 + 24.0
    }

    /// Side length of a note sprite.
    #[must_use]
    pub fn note_size(&self) -> f32 {
        self.lane_step * 0.45
    }

    /// Side length of a receptor.
    #[must_use]
    pub fn receptor_size(&self) -> f32 {
        self.lane_step * 0.58
    }
}

/// Whether the first highway is drawn mirrored: the playing profile
/// is left-handed, or the autopilot plays as if it were
/// (`BEATBYTE_AUTOPILOT_LEFTY`). Pure — tested.
#[must_use]
pub fn first_highway_mirrored(hand: beatbyte_core::player::Handedness, forced: bool) -> bool {
    hand.mirrors() || forced
}

/// Which player an entity belongs to (0-based).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerIndex(pub usize);

/// The device driving a player.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerDevice(pub DeviceId);

/// One player's live gameplay state.
#[derive(Component)]
pub struct PlayerSession {
    /// The deterministic judgment engine.
    pub session: TrackSession,
    /// Session events produced this frame (input + time advance);
    /// drained into [`SessionFeedback`] messages once per frame.
    pub frame_events: Vec<SessionEvent>,
    /// How far note spawning has progressed for this player.
    pub spawn_cursor: usize,
}

/// A session event broadcast to every presentation consumer (note
/// visuals, particles, sounds, popups) — written once per frame by
/// the feedback drain, read via `MessageReader<SessionFeedback>`.
#[derive(Message, Debug, Clone, Copy)]
pub struct SessionFeedback {
    /// The player entity the event belongs to.
    pub player: Entity,
    /// The player's index (avoids a lookup in every consumer).
    pub player_index: usize,
    /// What happened.
    pub event: SessionEvent,
}

/// Publish each player's buffered session events as messages.
///
/// Named `pub` so consumers outside this module can order themselves
/// behind it — the telemetry store has to see an event in the frame
/// it happened.
pub fn drain_feedback(
    mut players: Query<(Entity, &PlayerIndex, &mut PlayerSession)>,
    mut writer: MessageWriter<SessionFeedback>,
) {
    for (entity, index, mut player) in &mut players {
        for event in player.frame_events.drain(..) {
            writer.write(SessionFeedback {
                player: entity,
                player_index: index.0,
                event,
            });
        }
    }
}

/// How long a chart's song runs: its stated duration, or where the
/// last note of its longest chart ends.
fn song_length(chart: &beatbyte_chart::schema::ChartFile) -> Option<f64> {
    chart.song.duration_s.or_else(|| {
        let end = chart
            .charts
            .iter()
            .flat_map(|def| def.notes.iter())
            .map(|note| note.time + note.len)
            .fold(0.0, f64::max);
        (end > 0.0).then_some(end)
    })
}

/// One player's final result.
#[derive(Debug, Clone)]
pub struct PlayerResult {
    /// The player index (0-based).
    pub index: usize,
    /// The final performance.
    pub performance: PlayerPerformance,
}

/// One singer's final outcome.
///
/// A `Vec` of them on [`LastResults`] rather than one, because a duet
/// is a format change away and a shape that cannot hold two would
/// have to be changed to allow it.
#[derive(Debug, Clone)]
pub struct VocalResult {
    /// What they sang and how it went.
    pub performance: beatbyte_core::vocal_session::VocalPerformance,
    /// The numbers it was judged by, so the results screen can grade
    /// it the same way the run did.
    pub config: beatbyte_core::vocal_session::VocalScoreConfig,
    /// Whether the original singer was audible in the room.
    ///
    /// A microphone cannot tell the player from a voice coming out of
    /// the speakers, so such a run is not comparable with one sung
    /// against the backing alone — and says so rather than quietly
    /// sitting beside it.
    pub assisted: bool,
}

/// The last finished run, for the results screen.
#[derive(Resource, Clone)]
pub struct LastResults {
    /// The song title played.
    pub title: String,
    /// The artist.
    pub artist: String,
    /// The song's permanent id, when its folder has a document
    /// (ADR-0019). What the scoreboard keys on, so a corrected title
    /// no longer orphans a record.
    pub song_id: Option<String>,
    /// The difficulty played.
    pub difficulty: beatbyte_core::Difficulty,
    /// The mode (relevant for more than one player).
    pub mode: MultiplayerMode,
    /// Every player's outcome, in player order.
    pub players: Vec<PlayerResult>,
    /// Every singer's, when anyone sang. Empty is the ordinary case.
    pub vocalists: Vec<VocalResult>,
    /// Whether tap mode (no-strum assist) was active — such runs stay
    /// out of the scoreboard.
    pub tap_mode: bool,
    /// Whether practice speed was used at any point — such runs stay
    /// out of the scoreboard AND the telemetry (slowed evidence
    /// would poison the design loop).
    pub practice: bool,
    /// Whether the run ended on an empty rock meter. A failed run is
    /// graded F, enters no scoreboard, and is logged as not completed.
    pub failed: bool,
    /// The song time the run ended at, and where the chart's content
    /// ends. A healthy song finishes just past its content; a clock
    /// that got hijacked finishes far beyond it — and the harness
    /// checks exactly that now. (v0.14.2: a browser preview anchored
    /// the clock three minutes into another track, the song was over
    /// ten milliseconds after it began, and the autopilot called it a
    /// flawless run.)
    pub finished_at_s: f64,
    /// Where the played chart's content ends.
    pub content_end_s: f64,
}

/// Close the vocal run and take what it says.
///
/// `finish` matters: the last phrase is still open when the song
/// ends, and a run whose final line simply vanished would be scored
/// one phrase short of what was sung.
fn close_vocals(
    vocal: Option<ResMut<vocal::VocalRun>>,
    settings: &crate::config::Settings,
    backing: Option<&vocal::KaraokeBacking>,
) -> Vec<VocalResult> {
    let Some(mut run) = vocal else {
        return Vec::new();
    };
    let mut events = Vec::new();
    run.session.finish(&mut events);
    let performance = run.session.performance().clone();
    // Nothing sung at all is not a result to show. A player with
    // vocals on who never opened their mouth gets the guitar screen
    // they would have had anyway.
    if performance.notes == 0 {
        return Vec::new();
    }
    let config = *run.session.config();
    vec![VocalResult {
        performance,
        config,
        assisted: vocal::assisted(settings, backing.is_some_and(|b| b.0)),
    }]
}

/// The scoring rules for a run.
///
/// Failing is armed only when No Fail is off AND the run is solo:
/// with more than one player the meters show but never end the song,
/// because one player's bad patch should not cut another's song
/// short. Pure — tested.
#[must_use]
pub fn score_config_for(no_fail: bool, players: usize) -> ScoreConfig {
    ScoreConfig {
        fail_when_empty: !no_fail && players == 1,
        ..ScoreConfig::default()
    }
}

/// Practice mode (optimization plan P1): the chosen speed and
/// whether this run used it. The percent survives across songs — a
/// practice session repeats — but `used` re-derives per run.
#[derive(Resource)]
pub struct PracticeState {
    /// Playback speed in percent, 50–150.
    pub speed_percent: u32,
    /// Section-loop start in song seconds (practice).
    pub loop_from: Option<f64>,
    /// Section-loop end in song seconds (practice).
    pub loop_to: Option<f64>,
    /// Whether THIS run used practice at any point — speed away from
    /// 100 %, or a loop bound set. Sticky within the run: dropping
    /// back to 100 % or clearing the loop does not un-practice the
    /// part already practiced.
    pub used: bool,
}

impl Default for PracticeState {
    fn default() -> Self {
        PracticeState {
            speed_percent: 100,
            loop_from: None,
            loop_to: None,
            used: false,
        }
    }
}

/// A loop must be at least this long — a shorter one would wrap
/// faster than the lead-in plays.
const LOOP_MIN_SPAN_S: f64 = 1.0;

/// How far before the loop start the wrap lands: reaction room, and
/// the notes scroll in instead of teleporting onto the receptors.
const LOOP_LEAD_S: f64 = 1.5;

impl PracticeState {
    /// The speed as a rate factor (1.0 = normal).
    #[must_use]
    pub fn rate(&self) -> f64 {
        f64::from(self.speed_percent) / 100.0
    }

    /// Step the speed by `direction` × 5 %, clamped to 50–150.
    /// Marks the run as practice whenever the result is not 100 %.
    pub fn step(&mut self, direction: f32) {
        let step = if direction < 0.0 { -5i64 } else { 5 };
        self.speed_percent = (i64::from(self.speed_percent) + step).clamp(50, 150) as u32;
        if self.speed_percent != 100 {
            self.used = true;
        }
    }

    /// The armed loop, when both bounds are set and the span is
    /// real (end after start by at least one second).
    #[must_use]
    pub fn loop_span(&self) -> Option<(f64, f64)> {
        match (self.loop_from, self.loop_to) {
            (Some(from), Some(to)) if to >= from + LOOP_MIN_SPAN_S => Some((from, to)),
            _ => None,
        }
    }

    /// Set a loop bound to a song time (negative times clamp to the
    /// song start — bounds live in the song, not the count-in).
    /// Setting a bound is a practice act.
    pub fn set_loop_bound(&mut self, end: bool, song_s: f64) {
        let value = Some(song_s.max(0.0));
        if end {
            self.loop_to = value;
        } else {
            self.loop_from = value;
        }
        self.used = true;
    }
}

/// Marker for everything belonging to the gameplay screen.
#[derive(Component)]
pub struct GameplayScreen;

/// The song audio waiting for the count-in to elapse: what to play,
/// the crossfade length for an MC handover, and WHERE in the song to
/// start — zero for every ordinary run, the window's start for a
/// taste test, which begins its count-in there instead of teleporting
/// the clock once the music is already running.
#[derive(Resource)]
struct PendingMusic(SongAudio, Option<f32>, f64);

/// Marker for the count-in banner.
#[derive(Component)]
struct CountIn;

/// The gameplay plugin.
pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        // Vocal play: its own systems, registered here rather than in
        // the 3D stage's plugin because a singer does not need the
        // venue — only the microphone, which the monitors' `Ears`
        // already own.
        vocal::register(app);
        // The star-power impulse: one clock, read by the neck, the
        // ceiling and the screen. Registered here because it belongs
        // to gameplay, not to any one of the three.
        starpower::register(app);
        miss_feedback::register(app);
        app.init_resource::<whammy::WhammyLevel>().add_systems(
            Update,
            whammy::update_whammy
                .after(advance_sessions)
                .after(pause_input)
                .before(notes::animate_sustains)
                .before(stage3d::consume_sustains),
        );
        app.add_systems(
            Update,
            (
                notes::animate_sustains,
                notes::animate_whammy_segments,
                stage3d::consume_sustains,
            )
                .chain()
                .after(whammy::update_whammy)
                .after(notes::move_notes)
                .after(stage3d::move_notes)
                .run_if(in_state(AppState::Gameplay))
                .run_if(in_state(GamePhase::Playing).or_else(in_state(GamePhase::Paused))),
        );
        // The strike on the fret that replaces the screen flash on
        // the 3D stage: its own clock, armed off the same bus.
        strike::register(app);
        app.add_message::<SessionFeedback>()
            .add_plugins(fx::FxPlugin)
            .add_systems(
                OnEnter(AppState::Gameplay),
                (
                    setup_gameplay,
                    notes::spawn_highways,
                    notes::spawn_fret_lines,
                    hud::spawn_huds,
                    lyrics::spawn_lyric_display,
                    fx::spawn_fx_scenery,
                    crate::theme::spawn_backdrop,
                    debug_overlay::spawn_debug_overlay,
                )
                    .chain(),
            )
            .init_resource::<debug_overlay::DebugOverlay>()
            .add_systems(
                Update,
                (
                    debug_overlay::toggle_debug_overlay,
                    debug_overlay::update_debug_overlay,
                )
                    .chain()
                    .run_if(in_state(AppState::Gameplay)),
            )
            .add_systems(
                Update,
                (
                    run_count_in,
                    input::gameplay_input,
                    advance_sessions,
                    drain_feedback,
                    notes::spawn_due_notes,
                    notes::move_notes,
                    notes::move_fret_lines,
                    notes::update_receptors,
                    notes::star_lift_guides,
                    notes::apply_note_events,
                    feedback::spawn_feedback,
                    feedback::coach_strum,
                    feedback::animate_feedback,
                    // Grouped: the tuple would exceed Bevy's cap.
                    (
                        hud::mark_hype_steps,
                        hud::update_huds,
                        hud::animate_score,
                        hud::pop_streak,
                        hud::pop_multiplier,
                        hud::pulse_gauge,
                        hud::animate_hype_tube,
                        hud::animate_hype_ornaments,
                        hud::update_song_ribbon,
                    )
                        .chain(),
                    lyrics::update_lyrics,
                    taste_transition,
                    mc_transition,
                    // Grouped (Bevy's tuple cap): a playtest leaves
                    // before the song's end is taken as a run's end.
                    (playtest_watch, check_song_end).chain(),
                    check_failure,
                )
                    .chain()
                    .run_if(in_state(GamePhase::Playing)),
            )
            .add_systems(Update, pause_input.run_if(in_state(AppState::Gameplay)))
            // Room Stage listens to the same feedback the note
            // visuals and the sounds listen to — presentation, never
            // gameplay. It runs after the drain that publishes them.
            .add_systems(
                Update,
                crate::room_stage::drive_room_stage
                    .after(drain_feedback)
                    .run_if(in_state(GamePhase::Playing)),
            )
            .add_systems(OnEnter(AppState::Gameplay), crate::room_stage::engage_room)
            .add_systems(OnExit(AppState::Gameplay), crate::room_stage::release_room)
            // Hot-plug: before the pause menu reads its input, so a
            // reconnect on the same frame is already in place.
            .add_systems(
                Update,
                hotplug::watch_pads.run_if(in_state(AppState::Gameplay)),
            )
            .add_systems(
                Update,
                (
                    practice_loop_wrap.run_if(in_state(GamePhase::Playing)),
                    handle_timeline_click
                        .run_if(in_state(GamePhase::Playing).or_else(in_state(GamePhase::Paused))),
                ),
            )
            .init_resource::<PauseCursor>()
            .init_resource::<PauseBarClicks>()
            .init_resource::<hud::HypeTubeState>()
            .init_resource::<hud::HypeSteps>()
            .init_resource::<lyrics::LyricDisplay>()
            .init_resource::<PracticeState>()
            .add_systems(
                Update,
                (
                    paint_pause_bar.before(pause_input),
                    (
                        pause_menu_input.in_set(crate::sfx::MissPreviewInput),
                        refresh_pause_menu,
                        follow_pause_cursor,
                        hotplug::refresh_pad_note,
                    )
                        .chain(),
                )
                    .run_if(in_state(GamePhase::Paused)),
            )
            .add_message::<crate::mc::McSwapped>()
            .add_systems(
                Update,
                // The per-song scenery follows the set's swaps: the
                // handover despawned the old chart's bars and bands,
                // these rebuild them from the freshly-inserted song.
                (stage3d::spawn_fret_bars, stage3d::spawn_phrase_bands)
                    .run_if(crate::mc::mc_swapped),
            )
            .add_systems(
                OnEnter(GamePhase::Outro),
                (spawn_outro, lyrics::clear_for_outro),
            )
            .add_systems(Update, run_outro.run_if(in_state(GamePhase::Outro)))
            .add_systems(OnExit(AppState::Gameplay), cleanup_outro)
            .add_systems(
                OnEnter(GamePhase::Paused),
                (pause_audio, spawn_pause_overlay),
            )
            .add_systems(
                OnExit(GamePhase::Paused),
                // The overlay goes with the phase (`DespawnOnExit`).
                (resume_audio, persist_pause_settings),
            )
            .add_systems(
                OnExit(AppState::Gameplay),
                (teardown_gameplay, restore_normal_speed),
            )
            .add_plugins(stage3d::Stage3dPlugin)
            .add_plugins(render_scale::RenderScalePlugin);
    }
}

#[allow(clippy::too_many_arguments)] // Bevy system: params are DI, not an API
fn setup_gameplay(
    mut commands: Commands,
    song: Res<LoadedSong>,
    selected: Res<SelectedDifficulty>,
    roster: Res<PlayerRoster>,
    mut game_clock: ResMut<GameClock>,
    music: Res<Music>,
    mut practice: ResMut<PracticeState>,
    time: Res<Time>,
    settings: Res<crate::config::Settings>,
    mut theme: ResMut<crate::theme::ActiveTheme>,
    mut clear: ResMut<ClearColor>,
    mut next_state: ResMut<NextState<AppState>>,
    taste: Option<Res<crate::taste::TasteTest>>,
    playtest: Option<Res<crate::editor_ui::Playtest>>,
    profiles: Option<Res<crate::players::Players>>,
) {
    // Stage identity for this song.
    theme.0 = crate::theme::choose_theme(&settings.theme, &song.chart.song.title);
    clear.0 = theme.0.background;

    let track = match song.chart.to_track(selected.0) {
        Ok(track) => track,
        Err(error) => {
            error!("cannot build track for {}: {error}", selected.0);
            info!("gameplay ended: the track could not be built");
            next_state.set(AppState::SongSelect);
            return;
        }
    };
    let devices: Vec<DeviceId> = if roster.devices.is_empty() {
        vec![DeviceId::Keyboard]
    } else {
        roster.devices.clone()
    };
    info!(
        "starting \"{}\" on {} — {} note events, {} player(s)",
        song.chart.song.title,
        selected.0,
        track.len(),
        devices.len()
    );
    // The profile that is playing plays the first highway; a left
    // hand turns that one over. Further players have no profile and
    // stay right-handed.
    let hand = profiles
        .as_deref()
        .map_or(beatbyte_core::player::Handedness::Right, |p| {
            p.0.current_handedness()
        });
    let lefty = first_highway_mirrored(hand, crate::autopilot::forces_lefty());
    if lefty {
        info!("first highway mirrored: left-handed player");
    }
    commands.insert_resource(HighwayLayout::for_players(devices.len()).with_mirror(0, lefty));
    let score_config = score_config_for(settings.no_fail, devices.len());
    for (index, device) in devices.into_iter().enumerate() {
        let mut session = TrackSession::new(track.clone(), TimingWindows::default(), score_config);
        session.set_tap_mode(settings.tap_mode);
        commands.spawn((
            GameplayScreen,
            PlayerIndex(index),
            PlayerDevice(device),
            PlayerSession {
                session,
                frame_events: Vec::new(),
                spawn_cursor: 0,
            },
        ));
    }

    // Count-in: the clock starts a count-in BEFORE the run's first
    // sounding moment — zero for an ordinary run, the window's start
    // for a taste test (which plays one passage twice).
    let start_s = taste.map_or_else(
        || playtest.as_ref().map_or(0.0, |test| test.start_s),
        |test| crate::taste::side_start(test.window),
    );
    // A karaoke run plays the backing rather than the song. Only an
    // ORDINARY run: a taste test compares two charts of one recording
    // and swapping the recording under it would compare something
    // else, so it keeps the song it was asked about.
    let audio = vocal::karaoke_audio(&song, &settings)
        .filter(|_| start_s <= 0.0)
        .unwrap_or_else(|| song.audio.clone());
    commands.insert_resource(PendingMusic(audio, None, start_s));
    // A fresh timeline: it follows no device position until THIS
    // song is anchored. The browser preview is still winding down on
    // the device for a few frames, and its position — inside a long
    // song's length — teleported the count-in before this.
    game_clock.begin(time.elapsed_secs_f64(), start_s - PREROLL_S);
    // What this song's device positions can plausibly be. Anything
    // past it belongs to something else that is playing — a browser
    // preview, say — and the clock must never anchor to it.
    game_clock.song_len_s = song_length(&song.chart);
    // Practice speed applies to the WHOLE timeline — count-in
    // included — so the scroll pace never changes mid-approach. The
    // run counts as practice from the start when it begins slowed.
    practice.used = practice.speed_percent != 100;
    // Loop bounds are positions in ONE song; a stale pair from the
    // previous track would wrap this one at nonsense times.
    practice.loop_from = None;
    practice.loop_to = None;
    game_clock
        .clock
        .set_rate(time.elapsed_secs_f64(), practice.rate());
    music.0.set_speed(practice.rate());
}

/// Start the music the moment the count-in ends; run the banner.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI, not an API
fn run_count_in(
    mut commands: Commands,
    pending: Option<Res<PendingMusic>>,
    music: Res<Music>,
    settings: Res<crate::config::Settings>,
    mut game_clock: ResMut<GameClock>,
    time: Res<Time>,
    font: Res<crate::ui::UiFont>,
    mut banner: Query<(Entity, &mut Text2d), With<CountIn>>,
) {
    let Some(now) = game_clock.song_time(&time) else {
        return;
    };
    // Where this run's music begins. Ordinarily zero; a taste test
    // counts in to its window instead, so the clock never has to jump
    // once the song is already running (a forward jump is exactly
    // what the autopilot's teleport guard exists to catch).
    let start_s = pending.as_ref().map_or(0.0, |pending| pending.2);
    if pending.is_some() && banner.is_empty() {
        commands.spawn((
            GameplayScreen,
            CountIn,
            Text2d::new(""),
            font.text(26.0),
            TextColor(palette::BRAND),
            Transform::from_xyz(0.0, 60.0, 30.0),
        ));
    }
    if let Ok((entity, mut text)) = banner.single_mut() {
        if now < start_s {
            let count = format!("{}", (start_s - now).ceil() as i64);
            if text.0 != count {
                text.0 = count;
            }
        } else {
            commands.entity(entity).despawn();
        }
    }
    if now >= start_s
        && let Some(pending) = pending
    {
        match (&pending.0, pending.1) {
            // A run that begins mid-song asks the music thread to
            // start THERE — one command, seek before announce — so the
            // first position the clock ever sees is the start. Sent as
            // play-then-seek, the clock anchored at the top of the
            // file and teleported when the seek landed (the taste
            // test's first drill: 0.230 → 172.339 in one frame).
            (SongAudio::Memory(audio), None) if start_s > 0.0 => {
                music.0.play_buffer_from(audio.clone(), start_s);
                info!("taste test: playing from {start_s:.1}s");
            }
            (SongAudio::File(path), None) if start_s > 0.0 => {
                music.0.play_file_from(path.clone(), start_s);
                info!("taste test: playing from {start_s:.1}s");
            }
            (SongAudio::Memory(audio), None) => music.0.play_buffer(audio.clone()),
            (SongAudio::File(path), None) => music.0.play_file(path.clone()),
            // The MC handover: the previous song keeps sounding as
            // the outgoing tail while this one fades in and becomes
            // the reported song (the clock re-anchors to it).
            (SongAudio::Memory(audio), Some(fade_s)) => {
                music.0.crossfade_buffer(audio.clone(), fade_s);
            }
            (SongAudio::File(path), Some(fade_s)) => {
                music.0.crossfade_file(path.clone(), fade_s);
            }
        }
        // Loudness matching: the song's own gain, from its sidecar.
        let gain = crate::loudness::song_gain_for(&pending.0, &settings);
        info!(
            "loudness: song gain {:+.1} dB ({})",
            20.0 * f64::from(gain).max(1e-9).log10(),
            if settings.normalize_loudness {
                "matching on"
            } else {
                "matching off"
            }
        );
        music.0.set_song_gain(gain);
        // The clock may follow THIS generation: the game asked for it.
        game_clock.expect_song = true;
        commands.remove_resource::<PendingMusic>();
    }
}

/// Advance every player's judgment engine to the current song time.
pub(crate) fn advance_sessions(
    mut players: Query<&mut PlayerSession>,
    game_clock: Res<GameClock>,
    time: Res<Time>,
) {
    let Some(now) = game_clock.song_time(&time) else {
        return;
    };
    for mut player in &mut players {
        let player = &mut *player;
        player.session.advance(now, &mut player.frame_events);
    }
}

/// The blind test's handover: when the first side's cropped track
/// runs out, the SECOND version takes over the same passage — fresh
/// sessions on the same player entities, the note field cleared, the
/// clock and the audio seeked back to the window's start.
///
/// The music is never restarted: both sides are the same file, so
/// side two is a seek, which is exactly what the practice loop does.
/// Runs before `check_song_end`; the reset sessions are no longer
/// `finished()`, which is what keeps the outro from firing between
/// the two sides.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI, not an API
fn taste_transition(
    mut commands: Commands,
    taste: Option<ResMut<crate::taste::TasteTest>>,
    mut song: ResMut<LoadedSong>,
    selected: Res<SelectedDifficulty>,
    settings: Res<crate::config::Settings>,
    sessions: Query<(&PlayerIndex, &mut PlayerSession)>,
    old_notes: Query<Entity, LoopedNoteEntities>,
    old_bars: Query<Entity, With<stage3d::FretBar>>,
    old_bands: Query<Entity, With<stage3d::PhraseBand>>,
    mut game_clock: ResMut<GameClock>,
    music: Res<Music>,
    time: Res<Time>,
    mut swaps: MessageWriter<crate::mc::McSwapped>,
) {
    let Some(mut taste) = taste else {
        return;
    };
    let mut players = sessions;
    let Some(now) = game_clock.song_time(&time) else {
        return;
    };
    let all_finished =
        !players.is_empty() && players.iter().all(|(_, player)| player.session.finished());
    if !all_finished {
        return;
    }
    let content_end = players
        .iter()
        .map(|(_, player)| player.session.track().content_end_s())
        .fold(0.0, f64::max);
    if now <= content_end + 1.0 {
        return;
    }
    let Some(index) = taste.advance() else {
        // Both sides heard: the results screen asks the question.
        return;
    };
    let Some(version) = taste.versions.get(index).cloned() else {
        return;
    };
    let track = match version.chart.to_track(selected.0) {
        Ok(track) => track,
        Err(error) => {
            warn!("taste test: cannot build the second side: {error} — the test ends here");
            return;
        }
    };
    info!(
        "taste test: second side ({} note events), back to {:.1}s",
        track.len(),
        taste.window.0
    );
    let score_config = score_config_for(settings.no_fail, players.iter().count());
    for (_, mut player) in &mut players {
        let mut session = TrackSession::new(track.clone(), TimingWindows::default(), score_config);
        session.set_tap_mode(settings.tap_mode);
        player.session = session;
        player.frame_events.clear();
        player.spawn_cursor = 0;
    }
    for entity in old_notes
        .iter()
        .chain(old_bars.iter())
        .chain(old_bands.iter())
    {
        commands.entity(entity).despawn();
    }
    // The loaded song now IS the second version — which is also what
    // the session log's header will name on the way out, and what
    // `taste::versus_line` therefore treats as the verdict's subject.
    song.chart = version.chart;
    let mono = time.elapsed_secs_f64();
    let lead = crate::taste::side_start(taste.window);
    music.0.seek_s(lead);
    game_clock.clock.seek(mono, lead);
    // The seek travels to the music thread asynchronously; until it
    // lands the device still reports the first side's end position.
    game_clock.hold_reconcile_until = mono + 0.25;
    swaps.write(crate::mc::McSwapped);
}

/// The MC set's handover: at the same moment the song-end trigger
/// would fire, the NEXT song of the set takes over instead of the
/// outro - fresh sessions on the same player entities, the note
/// field cleared for the new chart, the clock restarted at the
/// count-in, and the audio told to CROSSFADE so the previous song
/// keeps sounding underneath while the new intro rises. Runs before
/// `check_song_end` in the chain; the freshly-reset sessions are no
/// longer `finished()`, which is exactly what keeps the outro from
/// firing mid-set.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI, not an API
fn mc_transition(
    mut commands: Commands,
    mc: Option<ResMut<crate::mc::McSet>>,
    selected: Res<SelectedDifficulty>,
    settings: Res<crate::config::Settings>,
    game_clock_players: Query<(&PlayerIndex, &mut PlayerSession)>,
    old_notes: Query<Entity, LoopedNoteEntities>,
    old_bars: Query<Entity, With<stage3d::FretBar>>,
    old_bands: Query<Entity, With<stage3d::PhraseBand>>,
    mut game_clock: ResMut<GameClock>,
    time: Res<Time>,
    practice: Res<PracticeState>,
    mut swaps: MessageWriter<crate::mc::McSwapped>,
) {
    let Some(mut mc) = mc else {
        return;
    };
    let mut players = game_clock_players;
    let Some(now) = game_clock.song_time(&time) else {
        return;
    };
    let all_finished =
        !players.is_empty() && players.iter().all(|(_, player)| player.session.finished());
    if !all_finished {
        return;
    }
    let content_end = players
        .iter()
        .map(|(_, player)| player.session.track().content_end_s())
        .fold(0.0, f64::max);
    if now <= content_end + 1.5 {
        return;
    }
    let Some(next) = mc.advance() else {
        // Last song: hand the moment to check_song_end untouched.
        return;
    };
    let next = next.clone();
    let offered: Vec<_> = next.chart.charts.iter().map(|c| c.difficulty).collect();
    let Some(difficulty) = crate::mc::set_difficulty(&offered, selected.0) else {
        warn!(
            "mc set: {:?} offers no difficulty - set ends",
            next.chart.song.title
        );
        return;
    };
    let track = match next.chart.to_track(difficulty) {
        Ok(track) => track,
        Err(error) => {
            warn!(
                "mc set: cannot build {:?}: {error} - set ends",
                next.chart.song.title
            );
            return;
        }
    };
    info!(
        "mc set: crossfading into {:?} on {difficulty} ({} of {})",
        next.chart.song.title,
        mc.position + 1,
        mc.songs.len()
    );
    // Fresh sessions ON the existing player entities - the HUD, the
    // input routing and the layout all keep their references.
    let score_config = score_config_for(settings.no_fail, players.iter().count());
    for (_, mut player) in &mut players {
        let mut session = TrackSession::new(track.clone(), TimingWindows::default(), score_config);
        session.set_tap_mode(settings.tap_mode);
        player.session = session;
        player.frame_events.clear();
        player.spawn_cursor = 0;
    }
    // The old chart's field: notes in flight, its bar lines, its
    // phrase bands. The spawn systems rebuild all of it from the new
    // track (bars and bands listen for the swap message).
    for entity in old_notes
        .iter()
        .chain(old_bars.iter())
        .chain(old_bands.iter())
    {
        commands.entity(entity).despawn();
    }
    commands.insert_resource(crate::boot::LoadedSong {
        chart: next.chart.clone(),
        audio: next.audio.clone(),
        lyrics: next.lyrics.clone(),
        lyric_offset_ms: next.lyric_offset_ms,
        vocals: next.vocals.clone(),
        song_id: next.song_id.clone(),
    });
    // The count-in runs while the PREVIOUS song still plays; at zero
    // the pending music CROSSFADES instead of hard-starting.
    commands.insert_resource(PendingMusic(
        next.audio,
        Some(crate::mc::MC_CROSSFADE_S),
        0.0,
    ));
    let mono = time.elapsed_secs_f64();
    game_clock.begin(mono, -PREROLL_S);
    game_clock.clock.set_rate(mono, practice.rate());
    // The device still reports the OUTGOING song's position until
    // the fade begins - reconciling against it would teleport the
    // fresh clock. The crossfade bumps the generation, which
    // re-anchors cleanly.
    game_clock.hold_reconcile_until = mono + PREROLL_S + 0.5;
    // What this song's positions can plausibly be. A device position
    // past this belongs to something else — a browser preview, say —
    // and the clock must not anchor to it.
    game_clock.song_len_s = song_length(&next.chart);
    swaps.write(crate::mc::McSwapped);
}

/// A playtest ends back in the editor — at its window's end, when its
/// notes are done, or when the rock meter runs out — and never
/// reaches the outro or the results (where a run is recorded).
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI, not an API
fn playtest_watch(
    mut commands: Commands,
    playtest: Option<Res<crate::editor_ui::Playtest>>,
    mut first_seen: Local<Option<f64>>,
    store_run: Res<crate::telemetry::StoreRun>,
    players: Query<&PlayerSession>,
    game_clock: Res<GameClock>,
    time: Res<Time>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Some(playtest) = playtest else {
        return;
    };
    let Some(now) = game_clock.song_time(&time) else {
        return;
    };
    // Where this test's timeline began (a new test starts afresh).
    if playtest.is_added() {
        *first_seen = None;
    }
    let began = *first_seen.get_or_insert(now);
    let done = !players.is_empty() && players.iter().all(|p| p.session.finished());
    let failed = players.iter().any(|p| p.session.performance().failed());
    let past_end = playtest.end_s.is_some_and(|end| now > end + 1.0);
    let past_content_end = || {
        let content_end = players
            .iter()
            .map(|player| player.session.track().content_end_s())
            .fold(0.0, f64::max);
        now > content_end + 1.0
    };
    if failed || past_end || (done && past_content_end()) {
        let mut report = playtest_report(&players);
        report.recorded = store_run.recording();
        report.began_s = began;
        info!(
            "playtest: over at {now:.2}s - {} of {} hit, {} missed, {} overstrum(s) - back to the editor",
            report.hit, report.notes, report.missed, report.overstrums
        );
        commands.insert_resource(report);
        next_state.set(AppState::Editor);
    }
}

/// What a playtest's player did — shown by the editor on return.
fn playtest_report(players: &Query<&PlayerSession>) -> crate::editor_ui::PlaytestReport {
    let mut report = crate::editor_ui::PlaytestReport::default();
    for player in players {
        let counts = player.session.performance().counts();
        report.notes += player.session.track().len() as u32;
        report.hit += counts.perfect + counts.great + counts.good;
        report.missed += counts.miss;
        report.overstrums += player.session.performance().overstrums();
    }
    report
}

/// End of song → snapshot results → results screen.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI, not an API
fn check_song_end(
    mut commands: Commands,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    song: Res<LoadedSong>,
    selected: Res<SelectedDifficulty>,
    roster: Res<PlayerRoster>,
    game_clock: Res<GameClock>,
    practice: Res<PracticeState>,
    time: Res<Time>,
    settings: Res<crate::config::Settings>,
    backing: Option<Res<vocal::KaraokeBacking>>,
    vocal: Option<ResMut<vocal::VocalRun>>,
    mut next_phase: ResMut<NextState<GamePhase>>,
) {
    let Some(now) = game_clock.song_time(&time) else {
        return;
    };
    let all_finished =
        !players.is_empty() && players.iter().all(|(_, player)| player.session.finished());
    // The end is a fold over every note of the track: ask for it only
    // once every player is done, not each frame of the whole song.
    if !all_finished {
        return;
    }
    let content_end = players
        .iter()
        .map(|(_, player)| player.session.track().content_end_s())
        .fold(0.0, f64::max);
    if now > content_end + 1.5 {
        let mut results: Vec<PlayerResult> = players
            .iter()
            .map(|(index, player)| PlayerResult {
                index: index.0,
                performance: player.session.performance().clone(),
            })
            .collect();
        results.sort_by_key(|result| result.index);
        let vocalists = close_vocals(vocal, &settings, backing.as_deref());
        // The history's completion flag: `LastResults` persists
        // across runs, so its presence cannot say whether THIS run
        // reached the end. This marker is inserted only here and
        // consumed when the run is logged.
        commands.insert_resource(crate::history::RunCompleted);
        commands.insert_resource(LastResults {
            title: song.chart.song.title.clone(),
            artist: song.chart.song.artist.clone(),
            song_id: song.song_id.clone(),
            difficulty: selected.0,
            mode: roster.mode,
            players: results,
            vocalists,
            tap_mode: players.iter().any(|(_, p)| p.session.tap_mode()),
            practice: practice.used,
            failed: false,
            finished_at_s: now,
            content_end_s: content_end,
        });
        // Every way out of gameplay says so, and says which way.
        // Twice in one day a report of the game "jumping back to the
        // menu" could not be answered, because leaving gameplay was
        // silent: the log showed a song starting, then a song
        // starting again, and nothing in between. A line here turns
        // that into a fact, and its ABSENCE is a fact too - it means
        // the window or the process went, not the state machine.
        info!("gameplay ended: song finished at {now:.1}s (content ends {content_end:.1}s)");
        // Not straight to the results: the celebration plays over
        // the live stage first, and ITS timer moves the state on.
        next_phase.set(GamePhase::Outro);
    }
}

/// An empty rock meter with failing armed ends the run here and now:
/// results snapshot marked failed, NO completion marker (the history
/// logs it as a run that did not reach the end), and the outro plays
/// its other stamp before the tally.
///
/// Solo only by construction — `score_config_for` never arms failing
/// for more than one player, so `failed()` cannot be true there.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI, not an API
fn check_failure(
    mut commands: Commands,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    song: Res<LoadedSong>,
    selected: Res<SelectedDifficulty>,
    roster: Res<PlayerRoster>,
    game_clock: Res<GameClock>,
    practice: Res<PracticeState>,
    time: Res<Time>,
    settings: Res<crate::config::Settings>,
    backing: Option<Res<vocal::KaraokeBacking>>,
    vocal: Option<ResMut<vocal::VocalRun>>,
    mut next_phase: ResMut<NextState<GamePhase>>,
) {
    let Some(now) = game_clock.song_time(&time) else {
        return;
    };
    if !players
        .iter()
        .any(|(_, player)| player.session.performance().failed())
    {
        return;
    }
    let mut results: Vec<PlayerResult> = players
        .iter()
        .map(|(index, player)| PlayerResult {
            index: index.0,
            performance: player.session.performance().clone(),
        })
        .collect();
    results.sort_by_key(|result| result.index);
    let vocalists = close_vocals(vocal, &settings, backing.as_deref());
    commands.insert_resource(LastResults {
        title: song.chart.song.title.clone(),
        artist: song.chart.song.artist.clone(),
        song_id: song.song_id.clone(),
        difficulty: selected.0,
        mode: roster.mode,
        players: results,
        vocalists,
        tap_mode: players.iter().any(|(_, p)| p.session.tap_mode()),
        practice: practice.used,
        failed: true,
        finished_at_s: now,
        content_end_s: now,
    });
    info!("gameplay ended: rock meter empty at {now:.1}s — the run failed");
    next_phase.set(GamePhase::Outro);
}

// ── The "YOU ROCK!!!" outro ─────────────────────────────────────────
//
// The genre's classic beat (the GH2 reference): the last note rings
// out, the band plays on, and a big celebration stamps the screen
// before the tally. Ours is the house pixel identity - the wordmark
// face in brand yellow slamming in over the LIVE stage (the venue
// keeps animating underneath) - never anyone else's artwork.

/// Exactly how long the celebration holds before the results appear.
const OUTRO_S: f32 = 5.0;

/// The words the outro stamps, their colour, and whether the fanfare
/// (true) or the miss sound (false) plays under them. A failed run
/// gets the genre's moment — booed off — in the house's own words
/// and colours. Pure — tested.
#[must_use]
pub fn outro_stamp(failed: bool) -> (&'static str, Color, bool) {
    if failed {
        ("BOOED OFF!", palette::MISS, false)
    } else {
        ("YOU ROCK!!!", palette::BRAND, true)
    }
}

/// Seconds since the outro began.
#[derive(Resource, Default)]
pub struct OutroClock(pub f32);

/// Marker for the celebration text entities.
#[derive(Component)]
struct OutroStamp;

/// The stamp's scale over its life: slams in oversized, squashes
/// below rest on impact (the weight), recovers, then breathes
/// gently for the remaining seconds. Pure — tested.
#[must_use]
pub fn stamp_scale(age: f32) -> f32 {
    /// How far below rest the impact squashes - ONE constant, used
    /// by the slam's end and the recovery's start alike (the first
    /// version wrote 0.90 twice, and a mutation of one copy slipped
    /// past the pin because the boundary belonged to the other).
    const SQUASH: f32 = 0.90;
    if age <= 0.0 {
        return 2.8;
    }
    if age < 0.35 {
        // The slam: 2.8 -> SQUASH, eased hard at the end.
        let t = age / 0.35;
        let eased = t * t * (3.0 - 2.0 * t);
        return 2.8 + (SQUASH - 2.8) * eased;
    }
    if age < 0.70 {
        // Recovery: SQUASH -> 1.0.
        let t = (age - 0.35) / 0.35;
        return SQUASH + (1.0 - SQUASH) * (t * t * (3.0 - 2.0 * t));
    }
    // The breath: gentle, never a strobe.
    1.0 + 0.03 * ((age - 0.70) * 4.2).sin()
}

/// Whether the celebration has run its course.
#[must_use]
pub fn outro_over(age: f32) -> bool {
    age >= OUTRO_S
}

/// Spawn the celebration and start its clock.
fn spawn_outro(
    mut commands: Commands,
    font: Res<crate::ui::UiFont>,
    sfx: Res<crate::sfx::SfxLib>,
    settings: Res<crate::config::Settings>,
    results: Option<Res<LastResults>>,
) {
    commands.insert_resource(OutroClock::default());
    let failed = results.as_ref().is_some_and(|r| r.failed);
    let (stamp, tone, sound) = outro_stamp(failed);
    crate::sfx::play(
        &mut commands,
        if sound { &sfx.hype } else { &sfx.miss },
        settings.sfx_volume,
    );
    // Shadow first, face on top: the same one-two the banner uses.
    for (offset, color, z) in [
        (
            Vec2::new(5.0, -5.0),
            palette::BACKGROUND.with_alpha(0.9),
            30.0,
        ),
        (Vec2::ZERO, tone, 30.1),
    ] {
        commands.spawn((
            GameplayScreen,
            OutroStamp,
            Text2d::new(stamp),
            font.text(64.0),
            TextColor(color),
            bevy::sprite::Anchor::CENTER,
            Transform::from_xyz(offset.x, offset.y + 60.0, z)
                .with_scale(Vec3::splat(stamp_scale(0.0))),
        ));
    }
}

/// Drive the stamp and, at exactly [`OUTRO_S`], hand over to the
/// results.
fn run_outro(
    time: Res<Time>,
    mut clock: ResMut<OutroClock>,
    mut stamps: Query<&mut Transform, With<OutroStamp>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    clock.0 += time.delta_secs();
    let scale = stamp_scale(clock.0);
    for mut transform in &mut stamps {
        transform.scale = Vec3::splat(scale);
    }
    if outro_over(clock.0) {
        next_state.set(AppState::Results);
    }
}

/// The clock must not survive into the NEXT song: a stale outro
/// resource would make the firework system celebrate the first note.
fn cleanup_outro(mut commands: Commands) {
    commands.remove_resource::<OutroClock>();
}

#[allow(clippy::too_many_arguments)] // Bevy system: params are DI
fn pause_input(
    playtest: Option<Res<crate::editor_ui::Playtest>>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&bevy::input::gamepad::Gamepad>,
    map: Res<crate::controls::InputMap>,
    mouse: Res<ButtonInput<MouseButton>>,
    pause_clicks: Res<PauseBarClicks>,
    phase: Res<State<GamePhase>>,
    mut next_phase: ResMut<NextState<GamePhase>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let sources = crate::controls::InputSources {
        keys: &keys,
        pads: pads.iter().collect(),
        mirror_keys: false,
    };
    let pause = sources.just_pressed(&map, crate::controls::GameAction::Pause);
    match phase.get() {
        GamePhase::Playing => {
            // In a playtest the way out is the way back to the editor.
            if pause && playtest.is_some() {
                info!("playtest: stopped - back to the editor");
                next_state.set(AppState::Editor);
            } else if pause {
                next_phase.set(GamePhase::Paused);
            }
        }
        GamePhase::Paused => {
            // Enter no longer resumes: it steps the selected settings
            // row, like on the settings screen. ESC stays the resume.
            // Right-click = leave the pause overlay (= resume), matching
            // other screens' RC=leave semantics. Resume chip is the
            // mouse door onto the same path.
            let resume_chip = crate::ui_kit::chip_hit(&pause_clicks.0, pause_chip::RESUME);
            if pause || mouse.just_pressed(MouseButton::Right) || resume_chip {
                next_phase.set(GamePhase::Playing);
            }
            if keys.just_pressed(KeyCode::KeyQ)
                || crate::ui_kit::chip_hit(&pause_clicks.0, pause_chip::QUIT)
            {
                info!("gameplay ended: quit from the pause screen");
                // Like the results exit: back to the browser the
                // song was picked in, not the main menu.
                next_state.set(AppState::SongSelect);
            }
        }
        // The song is over - there is nothing left to pause, and the
        // results arrive on the celebration's own clock.
        GamePhase::Outro => {}
    }
}

fn pause_audio(music: Res<Music>, mut game_clock: ResMut<GameClock>, time: Res<Time>) {
    music.0.pause();
    game_clock.clock.pause(time.elapsed_secs_f64());
}

fn resume_audio(music: Res<Music>, mut game_clock: ResMut<GameClock>, time: Res<Time>) {
    music.0.resume();
    game_clock.clock.resume(time.elapsed_secs_f64());
}

/// Marker for the pause overlay (`pub(crate)`: the autopilot's pause
/// drill checks that it actually laid out — the invisible-menu bug
/// shipped because nothing ever asked).
#[derive(Component)]
pub(crate) struct PauseOverlay;

/// One pause-menu row: the practice speed, or one of the settings
/// screen's own rows — the latter reused wholesale, one definition
/// of every step size and clamp, two places that draw it. The
/// subset is deliberate: nothing here may change the JUDGMENT of
/// the run in flight. Latency offset and tap mode stay on the
/// settings screen, where flipping them cannot invalidate a paused
/// song. (Practice speed scales the whole timeline — audio, clock,
/// windows together — so relative judgment is untouched; the run is
/// marked practice and stays out of scoreboard and telemetry.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PauseItem {
    /// Back into the song. First, so one confirm after pausing by
    /// accident is the way back.
    Resume,
    /// The same song from its count-in.
    Restart,
    /// Out of the song, back to the browser. A ROW, so that a guitar
    /// reaches it: the neck has no `Q` (user report 2026-11-29).
    Quit,
    /// Practice speed, 50–150 % (optimization plan P1).
    Speed,
    /// Section-loop start (practice): RIGHT sets it to the paused
    /// moment, LEFT clears it.
    LoopFrom,
    /// Section-loop end, same handling.
    LoopTo,
    /// THIS song's lyric offset, saved beside its audio (plan L4:
    /// per song, separate from the calibration offsets — sources
    /// vary). Here rather than on the settings screen because the
    /// drift is noticed while playing.
    LyricOffset,
    /// A reused settings-screen row.
    Setting(crate::settings_ui::Row),
}

/// A song time as the pause menu prints it (m:ss.t).
fn fmt_song_time(song_s: f64) -> String {
    let clamped = song_s.max(0.0);
    let minutes = (clamped / 60.0).floor() as u64;
    let seconds = clamped - (minutes as f64) * 60.0;
    format!("{minutes}:{seconds:04.1}")
}

impl PauseItem {
    fn label(self) -> &'static str {
        match self {
            PauseItem::Resume => "RESUME",
            PauseItem::Restart => "RESTART SONG",
            PauseItem::Quit => "QUIT SONG",
            PauseItem::Speed => "SPEED (PRACTICE)",
            PauseItem::LoopFrom => "LOOP FROM",
            PauseItem::LoopTo => "LOOP TO",
            PauseItem::LyricOffset => "LYRIC OFFSET (SONG)",
            PauseItem::Setting(row) => row.label(),
        }
    }

    fn value(
        self,
        settings: &crate::config::Settings,
        practice: &PracticeState,
        song: &crate::boot::LoadedSong,
    ) -> String {
        match self {
            // An action has no value to show.
            PauseItem::Resume | PauseItem::Restart | PauseItem::Quit => String::new(),
            PauseItem::Speed => format!("{}%", practice.speed_percent),
            PauseItem::LyricOffset => {
                if song.lyrics.is_some() {
                    format!("{:+} ms", song.lyric_offset_ms)
                } else {
                    "no lyrics".to_owned()
                }
            }
            PauseItem::LoopFrom | PauseItem::LoopTo => {
                let bound = if self == PauseItem::LoopFrom {
                    practice.loop_from
                } else {
                    practice.loop_to
                };
                match bound {
                    None => "RIGHT sets here".to_owned(),
                    Some(value) => {
                        // Both set but not a real span: say so, on
                        // the row that closes the pair.
                        if self == PauseItem::LoopTo
                            && practice.loop_from.is_some()
                            && practice.loop_span().is_none()
                        {
                            format!("{} (after FROM!)", fmt_song_time(value))
                        } else {
                            fmt_song_time(value)
                        }
                    }
                }
            }
            PauseItem::Setting(row) => row.value(settings),
        }
    }
}

/// Where the SFX-volume row sits in the pause menu — the autopilot's
/// pause drill navigates by CONTENT, so inserting rows above it can
/// never silently retarget the drill again (it did once: the loop
/// rows moved SFX from index 2 to 4 and the drill adjusted a loop
/// bound instead).
pub(crate) fn restart_row_position() -> usize {
    PAUSE_ROWS
        .iter()
        .position(|item| *item == PauseItem::Restart)
        .unwrap_or(0)
}

/// Where the SFX-volume row sits (see [`restart_row_position`] for the
/// same question about RESTART SONG).
pub(crate) fn sfx_row_position() -> usize {
    PAUSE_ROWS
        .iter()
        .position(|item| *item == PauseItem::Setting(crate::settings_ui::Row::SFX_VOLUME))
        .unwrap_or(0)
}

/// The pause menu's rows, in display order.
const PAUSE_ROWS: [PauseItem; 16] = [
    PauseItem::Resume,
    PauseItem::Restart,
    PauseItem::Quit,
    PauseItem::Speed,
    PauseItem::LoopFrom,
    PauseItem::LoopTo,
    PauseItem::LyricOffset,
    PauseItem::Setting(crate::settings_ui::Row::MUSIC_VOLUME),
    PauseItem::Setting(crate::settings_ui::Row::SFX_VOLUME),
    PauseItem::Setting(crate::settings_ui::Row::SCROLL_SPEED),
    PauseItem::Setting(crate::settings_ui::Row::MISS_COLOR),
    PauseItem::Setting(crate::settings_ui::Row::MISS_EFFECT),
    PauseItem::Setting(crate::settings_ui::Row::MISS_INTENSITY),
    PauseItem::Setting(crate::settings_ui::Row::MISS_SOUND),
    PauseItem::Setting(crate::settings_ui::Row::MISS_PREVIEW),
    PauseItem::Setting(crate::settings_ui::Row::MISS_VOLUME),
];

/// One step of the song's lyric offset, in milliseconds.
const LYRIC_OFFSET_STEP_MS: i32 = 10;

/// The song's lyric offset after one step, clamped to what the
/// sidecar accepts. Pure — tested.
#[must_use]
pub fn step_lyric_offset(current: i32, direction: f32) -> i32 {
    let step = if direction < 0.0 {
        -LYRIC_OFFSET_STEP_MS
    } else {
        LYRIC_OFFSET_STEP_MS
    };
    let max = beatbyte_chart::lyrics::MAX_SONG_LYRIC_OFFSET_MS;
    (current + step).clamp(-max, max)
}

/// Audition the selected error tone when its choice or volume changes.
fn previews_the_miss_sound(item: PauseItem) -> bool {
    matches!(item, PauseItem::Setting(row) if row.previews_miss())
}

/// What the pause menu asks of the run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PauseChoice {
    /// Back into the song.
    Resume,
    /// The same song from its count-in.
    Restart,
    /// Back to the browser.
    Quit,
}

/// What this frame's menu input asks of the run. Pure — tested.
///
/// The three action rows answer to confirm (Enter, Space, the green
/// fret, a click on the row); back (Escape, the red fret) resumes from
/// any row. Left and right do nothing on an action row: yellow and blue
/// stand in for them on a guitar, and a stray fret must not end a song.
#[must_use]
fn pause_choice(item: PauseItem, chosen: bool, back: bool) -> Option<PauseChoice> {
    match item {
        PauseItem::Resume if chosen => Some(PauseChoice::Resume),
        PauseItem::Restart if chosen => Some(PauseChoice::Restart),
        PauseItem::Quit if chosen => Some(PauseChoice::Quit),
        _ if back => Some(PauseChoice::Resume),
        _ => None,
    }
}

/// Whether a row is one of the menu's actions rather than a value.
fn is_action(item: PauseItem) -> bool {
    matches!(
        item,
        PauseItem::Resume | PauseItem::Restart | PauseItem::Quit
    )
}

/// Which pause row the cursor sits on.
#[derive(Resource, Default)]
struct PauseCursor(usize);

/// The marker of the pause menu's rows (the shared list renderer).
struct PauseRows;

fn spawn_pause_overlay(
    mut commands: Commands,
    font: Res<crate::ui::UiFont>,
    mut cursor: ResMut<PauseCursor>,
) {
    cursor.0 = 0;
    commands
        .spawn((
            PauseOverlay,
            GameplayScreen,
            DespawnOnExit(GamePhase::Paused),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(14),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.02, 0.75)),
            GlobalZIndex(10),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("PAUSED"),
                font.text(crate::ui_kit::WORDMARK),
                TextColor(palette::BRAND),
            ));
            // Empty unless a controller is missing; `refresh_pad_note`
            // keeps it current while the menu is up.
            parent.spawn((
                hotplug::PadNote,
                Text::new(""),
                font.text(crate::ui_kit::ROW),
                TextColor(palette::MISS),
            ));
            parent
                .spawn((
                    crate::menu_list::list::ListPanel::<PauseRows>::new(),
                    crate::ui_kit::scroll_panel(crate::ui_kit::PANEL_WIDTH),
                ))
                .with_children(|panel| {
                    crate::menu_list::list::spawn_rows::<PauseRows>(
                        panel,
                        &font,
                        PAUSE_ROWS.iter().map(|item| item.label()),
                    );
                });
            crate::ui_kit::action_bar(
                parent,
                &font,
                &[
                    crate::ui_kit::ChipSpec {
                        id: pause_chip::RESUME,
                        label: "Resume",
                        enabled: true,
                    },
                    crate::ui_kit::ChipSpec {
                        id: pause_chip::QUIT,
                        label: "Quit",
                        enabled: true,
                    },
                ],
            );
            parent.spawn((
                crate::prompts::DeviceHint {
                    keyboard: "UP/DOWN choose  ENTER select  LEFT/RIGHT adjust  ESC resume  Q quit"
                        .to_owned(),
                    pad: "STRUM choose  GREEN select  YELLOW/BLUE adjust  RED or START resume"
                        .to_owned(),
                },
                Text::new(String::new()),
                font.text(crate::ui_kit::ROW),
                TextColor(palette::TEXT_DIM),
            ));
        });
}

/// ActionBar chip ids on the pause overlay.
mod pause_chip {
    pub const RESUME: u8 = 0;
    pub const QUIT: u8 = 1;
}

#[derive(Resource, Default)]
struct PauseBarClicks(Vec<u8>);

fn paint_pause_bar(
    mut chips: Query<(
        &crate::ui_kit::ActionChip,
        &crate::ui_kit::ChipEnabled,
        &Interaction,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut labels: Query<&mut TextColor>,
    mut clicks: ResMut<PauseBarClicks>,
) {
    clicks.0 = crate::ui_kit::read_chips(&mut chips, &mut labels);
}

/// Navigate and adjust the pause rows. Gameplay input is gated to
/// [`GamePhase::Playing`], so the arrows (which double as strum keys)
/// can never reach the session from here.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI, not an API
fn pause_menu_input(
    mut list: crate::menu_list::list::ListInput<PauseRows>,
    mut cursor: ResMut<PauseCursor>,
    mut settings: ResMut<crate::config::Settings>,
    mut practice: ResMut<PracticeState>,
    mut song: ResMut<crate::boot::LoadedSong>,
    music: Res<Music>,
    mut game_clock: ResMut<GameClock>,
    time: Res<Time>,
    mut previews: MessageWriter<crate::sfx::PreviewMiss>,
    mut sounds: MessageWriter<crate::sfx::UiSound>,
    mut next_phase: ResMut<NextState<GamePhase>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let events = list.read(&mut cursor.0, PAUSE_ROWS.len());
    let item = PAUSE_ROWS[cursor.0];
    let chosen = events.nav.confirm || events.clicked;
    if let Some(choice) = pause_choice(item, chosen, events.nav.back) {
        sounds.write(crate::sfx::UiSound::Confirm);
        match choice {
            PauseChoice::Resume => next_phase.set(GamePhase::Playing),
            PauseChoice::Restart => {
                info!("gameplay restarted from the pause screen");
                // The state re-enters itself: `set` runs the exit and
                // the enter of the SAME state, so the run is torn down
                // and built again exactly as the browser would start
                // it. The phase is asked back to Playing by name: a
                // sub-state keeps its value across its parent's
                // re-entry, and the new run would begin paused.
                next_phase.set(GamePhase::Playing);
                next_state.set(AppState::Gameplay);
            }
            PauseChoice::Quit => {
                info!("gameplay ended: quit from the pause screen");
                next_state.set(AppState::SongSelect);
            }
        }
        return;
    }
    if is_action(item) {
        // Nothing to adjust on an action row; only moving makes a sound.
        if let Some(sound) = crate::menu_list::list::sound_for(None, events.moved) {
            sounds.write(sound);
        }
        return;
    }
    if (events.nav.confirm && previews_the_miss_sound(item))
        || ((events.nav.confirm || events.clicked)
            && item == PauseItem::Setting(crate::settings_ui::Row::MISS_PREVIEW))
    {
        previews.write(crate::sfx::PreviewMiss);
        return;
    }
    let stepped = events.step.map(|direction| {
        let direction = direction as f32;
        match item {
            PauseItem::LyricOffset => {
                if song.lyrics.is_some() {
                    let next = step_lyric_offset(song.lyric_offset_ms, direction);
                    if next != song.lyric_offset_ms {
                        song.lyric_offset_ms = next;
                        // Saved beside the audio at once: the offset
                        // belongs to the song, not to this run.
                        if let crate::boot::SongAudio::File(path) = &song.audio
                            && let Err(error) =
                                beatbyte_chart::lyrics::save_song_lyric_offset(path, next)
                        {
                            warn!(
                                "could not save the lyric offset beside `{}`: {error}",
                                path.display()
                            );
                        }
                    }
                }
                crate::menu_list::spec::Feel::Tick
            }
            PauseItem::Speed => {
                practice.step(direction);
                // Applied live: music (paused, takes effect on resume)
                // and clock together — the timeline has ONE speed.
                music.0.set_speed(practice.rate());
                game_clock
                    .clock
                    .set_rate(time.elapsed_secs_f64(), practice.rate());
                crate::menu_list::spec::Feel::Tick
            }
            PauseItem::LoopFrom | PauseItem::LoopTo => {
                let end = item == PauseItem::LoopTo;
                if direction < 0.0 {
                    // LEFT clears the bound (and with it the loop).
                    if end {
                        practice.loop_to = None;
                    } else {
                        practice.loop_from = None;
                    }
                } else if let Some(now) = game_clock.clock.song_time(time.elapsed_secs_f64()) {
                    practice.set_loop_bound(end, now);
                }
                crate::menu_list::spec::Feel::Tick
            }
            PauseItem::Setting(row) => {
                row.adjust(&mut settings, direction);
                row.spec().feel()
            }
            // Returned above; an action row never steps.
            PauseItem::Resume | PauseItem::Restart | PauseItem::Quit => {
                crate::menu_list::spec::Feel::Tick
            }
        }
    });
    if stepped.is_some() && previews_the_miss_sound(item) {
        previews.write(crate::sfx::PreviewMiss);
    } else if let Some(sound) = crate::menu_list::list::sound_for(stepped, events.moved) {
        sounds.write(sound);
    }
}

/// Row highlight + live values, painted by the shared list renderer —
/// exactly the settings screen's dress.
fn refresh_pause_menu(
    settings: Res<crate::config::Settings>,
    practice: Res<PracticeState>,
    song: Res<crate::boot::LoadedSong>,
    cursor: Res<PauseCursor>,
    mut paint: crate::menu_list::list::ListPaint<PauseRows>,
) {
    paint.paint(cursor.0, settings.high_contrast, |index| {
        PAUSE_ROWS[index].value(&settings, &practice, &song)
    });
}

/// Keep all error settings reachable when the expanded pause list scrolls.
fn follow_pause_cursor(
    cursor: Res<PauseCursor>,
    rows: Query<(&crate::menu_list::list::ListRow<PauseRows>, &ComputedNode)>,
    mut lists: Query<
        (&mut ScrollPosition, &mut Node),
        With<crate::menu_list::list::ListPanel<PauseRows>>,
    >,
) {
    crate::menu_list::list::follow_cursor(cursor.0, PAUSE_ROWS.len(), &rows, &mut lists);
}

/// Changes made in the pause menu persist like the settings screen's:
/// on leaving — which covers both resume and quit, because the phase
/// sub-state exits with the gameplay state.
fn persist_pause_settings(settings: Res<crate::config::Settings>) {
    crate::config::save_settings(&settings);
}

/// The note entities a loop wrap sweeps away (both views' gems).
type LoopedNoteEntities = Or<(With<notes::NoteSprite>, With<stage3d::Note3d>)>;

/// The section loop (optimization plan P1, second half): reaching
/// the loop end jumps the whole run — music, clock, sessions, note
/// entities — back to a lead-in before the loop start, and the
/// section's notes become judgeable again.
fn practice_loop_wrap(
    mut commands: Commands,
    practice: Res<PracticeState>,
    mut game_clock: ResMut<GameClock>,
    music: Res<Music>,
    time: Res<Time>,
    mut players: Query<&mut PlayerSession>,
    notes: Query<Entity, LoopedNoteEntities>,
) {
    let Some((from, to)) = practice.loop_span() else {
        return;
    };
    let mono = time.elapsed_secs_f64();
    let Some(now) = game_clock.clock.song_time(mono) else {
        return;
    };
    if now < to {
        return;
    }
    let lead = (from - LOOP_LEAD_S).max(0.0);
    info!("practice loop: {now:.2}s -> {lead:.2}s (section {from:.2}-{to:.2})");
    music.0.seek_s(lead);
    game_clock.clock.seek(mono, lead);
    // The seek travels to the music thread asynchronously; until it
    // lands, the device still reports the old position — reconciling
    // against that would snap the clock straight back to the loop
    // end and wrap again, forever.
    game_clock.hold_reconcile_until = mono + 0.25;
    for mut player in &mut players {
        player.session.rewind_to(lead);
        let events = player.session.track().events();
        player.spawn_cursor = events
            .iter()
            .position(|event| event.time_s >= lead)
            .unwrap_or(events.len());
    }
    // Every note entity in flight belongs to the abandoned pass;
    // the spawn systems rebuild the section from the reset cursor.
    for entity in &notes {
        commands.entity(entity).despawn();
    }
}

/// Clicking the top timeline progress bar seeks the track to that position,
/// rewinds player sessions (restoring note states and performance score achieved at that time),
/// resets spawn cursors, and despawns in-flight notes so they regenerate ahead of the new playhead.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI
fn handle_timeline_click(
    mut commands: Commands,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mouse: Res<ButtonInput<MouseButton>>,
    song: Res<LoadedSong>,
    time: Res<Time>,
    music: Res<Music>,
    mut game_clock: ResMut<GameClock>,
    mut practice: ResMut<PracticeState>,
    mut players: Query<&mut PlayerSession>,
    notes: Query<Entity, LoopedNoteEntities>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(window) = windows.iter().next() else {
        return;
    };
    let Some(position) = window.cursor_position() else {
        return;
    };
    let Ok((camera, transform)) = cameras.single() else {
        return;
    };
    let Ok(world_pos) = camera.viewport_to_world_2d(transform, position) else {
        return;
    };

    if !hud::is_over_timeline(world_pos) {
        return;
    }

    let duration = song.chart.song.duration_s.unwrap_or_else(|| {
        song.chart
            .charts
            .iter()
            .flat_map(|chart| chart.notes.iter())
            .map(|note| note.time + note.len)
            .fold(0.0, f64::max)
    });
    if duration <= 0.0 || !duration.is_finite() {
        return;
    }

    let target = hud::timeline_target_time(world_pos.x, duration);
    let mono = time.elapsed_secs_f64();
    info!("timeline clicked: seeking to {target:.2} s (duration {duration:.2} s)");

    music.0.seek_s(target);
    game_clock.clock.seek(mono, target);
    game_clock.hold_reconcile_until = mono + 0.25;
    practice.used = true;

    for mut player in &mut players {
        player.session.rewind_to(target);
        let events = player.session.track().events();
        player.spawn_cursor = events
            .iter()
            .position(|event| event.time_s >= target)
            .unwrap_or(events.len());
    }

    // Every note entity in flight belongs to the previous position;
    // despawn them so the spawn system cleanly rebuilds notes ahead of the new playhead.
    for entity in &notes {
        commands.entity(entity).despawn();
    }
}

fn restore_normal_speed(music: Res<Music>, mut game_clock: ResMut<GameClock>, time: Res<Time>) {
    // The menus run at life speed whatever the practice setting; the
    // chosen percent itself survives for the next song.
    music.0.set_speed(1.0);
    game_clock.clock.set_rate(time.elapsed_secs_f64(), 1.0);
}

fn teardown_gameplay(
    mut commands: Commands,
    entities: Query<Entity, With<GameplayScreen>>,
    music: Res<Music>,
    mut game_clock: ResMut<GameClock>,
) {
    // A finished (or quit) set is over - the browser starts fresh.
    commands.remove_resource::<crate::mc::McSet>();
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<PendingMusic>();
    music.0.stop();
    game_clock.clock.stop();
    // No song is loaded any more: the calibration screen's click
    // track has no length to be measured against.
    game_clock.song_len_s = None;
    game_clock.expect_song = false;
}

/// The accent color for a player index.
#[must_use]
pub fn player_color(index: usize) -> Color {
    PLAYER_COLORS[index % PLAYER_COLORS.len()]
}

#[cfg(test)]
mod outro_tests {
    use super::{OUTRO_S, outro_over, stamp_scale};

    #[test]
    fn the_stamp_slams_squashes_and_settles() {
        // The GH2 beat in one curve: arrives oversized, squashes
        // BELOW rest on impact (the weight), and breathes gently
        // afterwards - never a strobe.
        assert!(stamp_scale(0.0) >= 2.5, "arrives oversized");
        // Sampled just inside the slam AND at the boundary: the
        // first version sampled only the boundary, which the
        // recovery branch owns - a mutation of the slam's own
        // target slipped past green.
        for age in [0.349, 0.35] {
            let impact = stamp_scale(age);
            assert!(
                impact < 0.95,
                "squashes clearly below rest at {age}s: {impact}"
            );
        }
        let settled = stamp_scale(0.70);
        assert!((settled - 1.0).abs() < 0.02, "recovered by 0.7s");
        for tick in 8..50 {
            let s = stamp_scale(tick as f32 * 0.1);
            assert!((0.95..=1.05).contains(&s), "breath out of band: {s}");
        }
    }

    #[test]
    fn the_results_arrive_at_exactly_five_seconds() {
        // The commission's number, to the frame the clock can see.
        assert!(!outro_over(4.999), "not a moment early");
        assert!(outro_over(OUTRO_S), "and not late either");
        assert!((OUTRO_S - 5.0).abs() < f32::EPSILON);
    }
}

#[cfg(test)]
mod pause_menu_tests {
    use super::{
        PAUSE_ROWS, PauseChoice, PauseItem, PracticeState, is_action, pause_choice,
        previews_the_miss_sound, step_lyric_offset,
    };
    use crate::settings_ui::Row;

    /// A guitar has a strum bar and five frets: every way out of the
    /// pause menu has to be a ROW it can walk to and confirm. Quit was
    /// the `Q` key and a mouse chip alone (user report 2026-11-29).
    #[test]
    fn every_way_out_of_the_pause_menu_is_a_row() {
        assert_eq!(PAUSE_ROWS[0], PauseItem::Resume, "one confirm resumes");
        for item in [PauseItem::Resume, PauseItem::Restart, PauseItem::Quit] {
            assert!(PAUSE_ROWS.contains(&item), "{item:?} is not a row");
            assert!(is_action(item));
            assert!(!item.label().is_empty());
        }
        let actions = PAUSE_ROWS.iter().filter(|item| is_action(**item)).count();
        assert_eq!(actions, 3);
        // The actions come first: the strum bar reaches them without
        // walking past thirteen settings.
        assert!(PAUSE_ROWS[..3].iter().all(|item| is_action(*item)));
    }

    #[test]
    fn confirm_runs_the_row_and_back_resumes_from_anywhere() {
        let rows = [
            (PauseItem::Resume, Some(PauseChoice::Resume)),
            (PauseItem::Restart, Some(PauseChoice::Restart)),
            (PauseItem::Quit, Some(PauseChoice::Quit)),
        ];
        for (item, expected) in rows {
            assert_eq!(pause_choice(item, true, false), expected, "{item:?}");
            // Without a confirm an action row does nothing: yellow and
            // blue are left and right on a guitar, and reach this
            // function as neither.
            assert_eq!(pause_choice(item, false, false), None, "{item:?}");
        }
        for item in PAUSE_ROWS {
            // Back (Escape, the red fret) resumes — unless the same
            // frame confirmed an action, which wins.
            assert_eq!(
                pause_choice(item, false, true),
                Some(PauseChoice::Resume),
                "{item:?}"
            );
            if !is_action(item) {
                // Confirm on a setting belongs to the setting.
                assert_eq!(pause_choice(item, true, false), None, "{item:?}");
            }
        }
        assert_eq!(
            pause_choice(PauseItem::Quit, true, true),
            Some(PauseChoice::Quit)
        );
    }

    #[test]
    fn the_songs_lyric_offset_is_reachable_mid_song_and_steps_in_10_ms() {
        // Plan L4: the offset belongs to the song and the drift is
        // noticed while playing, so the pause menu carries it.
        assert!(PAUSE_ROWS.contains(&PauseItem::LyricOffset));
        assert_eq!(step_lyric_offset(0, 1.0), 10);
        assert_eq!(step_lyric_offset(0, -1.0), -10);
        assert_eq!(step_lyric_offset(-130, -1.0), -140);
        // Clamped to what the sidecar accepts.
        let max = beatbyte_chart::lyrics::MAX_SONG_LYRIC_OFFSET_MS;
        assert_eq!(step_lyric_offset(max, 1.0), max);
        assert_eq!(step_lyric_offset(-max, -1.0), -max);
    }

    #[test]
    fn the_pause_menu_offers_the_volumes_and_the_practice_speed() {
        // The commissioned rows: the SFX volume governs the miss and
        // overstrum sounds, and the practice speed is the pause
        // menu's own feature (optimization plan P1) — both must be
        // reachable mid-song.
        assert!(PAUSE_ROWS.contains(&PauseItem::Setting(Row::SFX_VOLUME)));
        assert!(PAUSE_ROWS.contains(&PauseItem::Setting(Row::MUSIC_VOLUME)));
        assert!(PAUSE_ROWS.contains(&PauseItem::Speed));
    }

    #[test]
    fn the_pause_menu_cannot_change_the_judgment_mid_song() {
        // Latency offset moves every timing window; tap mode changes
        // the strum rules. Either one flipped inside a paused run
        // would judge the second half of the song by different laws
        // than the first — they stay on the settings screen.
        assert!(!PAUSE_ROWS.contains(&PauseItem::Setting(Row::LATENCY_OFFSET)));
        assert!(!PAUSE_ROWS.contains(&PauseItem::Setting(Row::TAP_MODE)));
    }

    #[test]
    fn adjusting_sound_rows_previews_the_selected_error_sound() {
        assert!(PAUSE_ROWS.contains(&PauseItem::Setting(Row::MISS_SOUND)));
        assert!(PAUSE_ROWS.contains(&PauseItem::Setting(Row::MISS_VOLUME)));
        assert!(PAUSE_ROWS.contains(&PauseItem::Setting(Row::MISS_PREVIEW)));
        for item in PAUSE_ROWS {
            assert_eq!(
                previews_the_miss_sound(item),
                matches!(item, PauseItem::Setting(row) if row.previews_miss())
            );
        }
    }

    #[test]
    fn the_loop_arms_only_on_a_real_span() {
        let mut practice = PracticeState::default();
        assert_eq!(practice.loop_span(), None);
        practice.set_loop_bound(false, 10.0);
        assert_eq!(practice.loop_span(), None, "one bound is no loop");
        assert!(practice.used, "setting a bound is a practice act");
        // An end before (or hugging) the start never arms — wrapping
        // faster than the lead-in plays would be a strobe.
        practice.set_loop_bound(true, 10.5);
        assert_eq!(practice.loop_span(), None);
        practice.set_loop_bound(true, 24.0);
        assert_eq!(practice.loop_span(), Some((10.0, 24.0)));
        // Bounds live in the song: a count-in moment clamps to 0.
        practice.set_loop_bound(false, -1.4);
        assert_eq!(practice.loop_span(), Some((0.0, 24.0)));
    }

    #[test]
    fn song_times_print_as_minutes_and_tenths() {
        assert_eq!(super::fmt_song_time(0.0), "0:00.0");
        assert_eq!(super::fmt_song_time(92.35), "1:32.3");
        assert_eq!(super::fmt_song_time(-3.0), "0:00.0");
    }

    #[test]
    fn practice_speed_clamps_and_stays_sticky() {
        let mut practice = PracticeState::default();
        assert!((practice.rate() - 1.0).abs() < 1e-9);
        assert!(!practice.used);
        // Down to the floor: clamped at 50 %, marked as practice.
        for _ in 0..30 {
            practice.step(-1.0);
        }
        assert_eq!(practice.speed_percent, 50);
        assert!((practice.rate() - 0.5).abs() < 1e-9);
        assert!(practice.used);
        // Back to exactly 100 %: the half already played slowly
        // happened — the run STAYS practice.
        for _ in 0..10 {
            practice.step(1.0);
        }
        assert_eq!(practice.speed_percent, 100);
        assert!(
            practice.used,
            "returning to 100% must not un-practice a run"
        );
        // Up to the ceiling.
        for _ in 0..30 {
            practice.step(1.0);
        }
        assert_eq!(practice.speed_percent, 150);
    }
}

#[cfg(test)]
mod handedness_tests {
    use super::{HighwayLayout, first_highway_mirrored};
    use beatbyte_core::Lane;
    use beatbyte_core::player::Handedness;

    #[test]
    fn a_mirrored_highway_puts_green_where_orange_was() {
        let right = HighwayLayout::for_players(1);
        let left = HighwayLayout::for_players(1).with_mirror(0, true);
        for lane in Lane::ALL {
            let opposite = Lane::from_index(4 - lane.index()).unwrap_or(lane);
            assert!(
                (left.lane_x(0, lane) - right.lane_x(0, opposite)).abs() < 1e-4,
                "{lane:?}"
            );
        }
        // Green on the far right, orange on the far left.
        assert!(left.lane_x(0, Lane::One) > left.lane_x(0, Lane::Five));
        assert!(left.mirrored(0) && !right.mirrored(0));
    }

    #[test]
    fn only_the_mirrored_player_turns_over() {
        let duo = HighwayLayout::for_players(2).with_mirror(0, true);
        let plain = HighwayLayout::for_players(2);
        for lane in Lane::ALL {
            assert!((duo.lane_x(1, lane) - plain.lane_x(1, lane)).abs() < 1e-4);
        }
        // A slot that does not exist is ignored, not a panic.
        let solo = HighwayLayout::for_players(1).with_mirror(3, true);
        assert!(!solo.mirrored(3) && !solo.mirrored(0));
    }

    #[test]
    fn the_playing_hand_or_the_autopilot_mirrors_the_first_highway() {
        assert!(!first_highway_mirrored(Handedness::Right, false));
        assert!(first_highway_mirrored(Handedness::Left, false));
        assert!(first_highway_mirrored(Handedness::Right, true));
    }

    /// Every lane position goes through `HighwayLayout::lane_x` — the
    /// one place a left hand is honoured. A second "index − 2" anywhere
    /// in gameplay would draw that part of the highway the right way
    /// round for a left-handed player.
    #[test]
    fn no_gameplay_code_places_a_lane_on_its_own() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/gameplay");
        // Assembled at run time, or this test would find itself.
        let needle = ["as f32", " - 2.0"].concat();
        let mut found = 0;
        for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{dir}: {e}")) {
            let path = entry.map(|e| e.path()).unwrap_or_default();
            if path.extension().is_none_or(|ext| ext != "rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap_or_default();
            for line in source.lines() {
                let code = line.split("//").next().unwrap_or("");
                if code.contains(&needle) {
                    found += 1;
                    assert!(
                        code.contains("self.slot(player, lane)"),
                        "{}: places a lane outside HighwayLayout: {line}",
                        path.display()
                    );
                }
            }
        }
        assert_eq!(found, 1, "the one lane formula in HighwayLayout::lane_x");
    }
}

#[cfg(test)]
mod rock_meter_flow_tests {
    use super::{outro_stamp, score_config_for};

    #[test]
    fn failing_is_armed_only_solo_and_only_with_no_fail_off() {
        assert!(
            score_config_for(false, 1).fail_when_empty,
            "solo, No Fail off: armed"
        );
        assert!(
            !score_config_for(true, 1).fail_when_empty,
            "No Fail on: never"
        );
        // More than one player: the meters show but never end the
        // song, whatever the setting says.
        assert!(!score_config_for(false, 2).fail_when_empty);
        assert!(!score_config_for(false, 4).fail_when_empty);
    }

    #[test]
    fn the_outro_has_two_faces() {
        let (won, _, fanfare) = outro_stamp(false);
        let (lost, _, fanfare_lost) = outro_stamp(true);
        assert_ne!(won, lost);
        assert!(fanfare, "a finished song gets the fanfare");
        assert!(!fanfare_lost, "a failed one does not");
        // The house's own words on both — never another game's.
        for text in [won, lost] {
            assert!(!text.to_lowercase().contains("hero"));
        }
    }
}
