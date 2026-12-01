//! # beatbyte-game
//!
//! The presentation layer of BeatByte: Bevy plugins for gameplay
//! rendering, UI, effects and state management. Gameplay *rules* live
//! in [`beatbyte_core`]; this crate turns them into pixels and sound.

pub mod about;
pub mod achievements;
pub mod achievements_ui;
pub mod audio_sys;
pub mod autopilot;
pub mod bench;
pub mod boot;
pub mod bridge_import;
pub mod calibration;
pub mod chore;
pub mod clipboard;
pub mod community;
pub mod config;
pub mod controls;
pub mod controls_ui;
pub mod crt;
pub mod discover;
pub mod editor_ui;
pub mod gameplay;
pub mod history;
pub mod import;
mod input_test;
pub mod librarian;
pub mod library;
pub mod library_move;
pub mod loudness;
pub mod mc;
pub mod menu;
pub mod menu_list;
pub mod motion;
pub mod multiplayer;
pub mod mute;
pub mod note_preview;
pub mod offscreen;
pub mod palette;
pub mod players;
pub mod players_ui;
pub mod plot;
pub mod preview;
pub mod prompts;
pub mod ratings;
pub mod results;
pub mod room_stage;
pub mod scores;
pub mod search;
pub mod settings_ui;
pub mod sfx;
mod shapes;
pub mod song_browser_view;
mod song_chart;
pub mod song_family;
pub mod song_info;
pub mod song_length;
pub mod song_select;
pub mod states;
pub mod stats_ui;
pub mod study_twin;
pub mod surfaces;
pub mod taste;
pub mod telemetry;
mod theme;
pub mod transition;
pub mod ui;
pub mod ui_kit;
mod xplorer;

use bevy::prelude::*;
use bevy::window::PresentMode;

use states::{AppState, GamePhase};

/// The crate version, kept in sync with the workspace version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// `BEATBYTE_WINDOW=WxH`: explicit window size (verification of the
/// scale-independent layout, or personal preference).
fn parse_window_env() -> Option<(u32, u32)> {
    let value = std::env::var("BEATBYTE_WINDOW").ok()?;
    let (w, h) = value.split_once('x')?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

/// Point the engine at the right `assets/` directory for every layout
/// we ship or develop in. Bevy's default resolution is exe-relative,
/// which silently misses the workspace assets when running
/// `target/debug/beatbyte` directly — and a failed font load is
/// permanent, taking all text with it. Resolution order:
///
/// 1. `BEVY_ASSET_ROOT` already set — respect it.
/// 2. `assets/` next to the executable (portable archives).
/// 3. `../Resources/assets` (macOS .app bundle).
/// 4. `assets/` in the current directory (development).
/// 5. `assets/` in an ancestor of the executable (target/debug under
///    the workspace).
#[allow(unsafe_code)] // set_var before any threads exist (documented below)
fn configure_asset_root() {
    if std::env::var_os("BEVY_ASSET_ROOT").is_some() {
        return;
    }
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));

    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Some(dir) = &exe_dir {
        candidates.push(dir.clone());
        candidates.push(dir.join("../Resources"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }
    if let Some(dir) = &exe_dir {
        candidates.extend(
            dir.ancestors()
                .skip(1)
                .take(4)
                .map(std::path::Path::to_path_buf),
        );
    }

    for root in candidates {
        if root.join("assets").is_dir() {
            info!("asset root: {}", root.display());
            // Safety: called before the app (and its task pools)
            // start; no other threads read the environment yet.
            unsafe { std::env::set_var("BEVY_ASSET_ROOT", &root) };
            return;
        }
    }
    warn!("no assets directory found near the executable or CWD");
}

/// Build and run the BeatByte application.
///
/// This is the single entry point used by the `beatbyte` binary.
pub fn run() -> AppExit {
    configure_asset_root();
    let autopilot = std::env::var_os("BEATBYTE_AUTOPILOT").is_some();
    let harness = autopilot || std::env::var_os("BEATBYTE_SMOKE_TEST").is_some();
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                // The tube plays the window shut, so this
                // plugin must NOT close it the instant the
                // titlebar's X (or Cmd-Q) asks: `crt` answers
                // that request, runs the collapse and exits when
                // it is done. Without this the two most common
                // ways to quit skipped the animation entirely —
                // which is how it came to be "shown too late".
                close_when_requested: false,
                primary_window: Some(Window {
                    title: format!("BeatByte v{VERSION}"),
                    // Harness runs happen on machines people are
                    // USING — a full-size window pops over their work
                    // and gets closed (which rightly fails the run).
                    // A small window is the ONLY safe softening: an
                    // invisible window or AlwaysOnBottom/At-position
                    // kills the macOS event loop silently right after
                    // gameplay starts (observed; exit 0, no verdict —
                    // which the run()-guard would catch only on
                    // platforms where winit returns at all). With
                    // BEATBYTE_SHOT_DIR set, full size wins because
                    // the screenshots are the point.
                    // A bench run is windowed (1280x720) unless full
                    // screen is asked for: it runs on machines people
                    // are using, and a full-screen window takes the
                    // whole display from them.
                    mode: if bench::fullscreen() && parse_window_env().is_none() {
                        bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
                    } else {
                        bevy::window::WindowMode::Windowed
                    },
                    resolution: bench::probe_resolution(if let Some((w, h)) = parse_window_env() {
                        (w, h).into()
                    } else if let Some(size) = offscreen::requested() {
                        // The window an offscreen picture is laid
                        // out against.
                        offscreen::window_size(size).into()
                    } else if harness
                        && !bench::active()
                        && std::env::var_os("BEATBYTE_SHOT_DIR").is_none()
                    {
                        (320, 180).into()
                    } else {
                        (1280, 720).into()
                    }),
                    // Uncapped rendering exists for MEASUREMENT
                    // (BEATBYTE_UNCAPPED=1): under vsync every
                    // frame-time median is pinned to the display and
                    // an optimization cannot be seen. Play stays
                    // vsynced — tearing buys a player nothing.
                    present_mode: if std::env::var_os("BEATBYTE_UNCAPPED").is_some() {
                        PresentMode::AutoNoVsync
                    } else {
                        PresentMode::AutoVsync
                    },
                    // A screenshot run opens on the PRIMARY display:
                    // left to the system, the window landed on the
                    // Retina panel in one run and on the external
                    // monitor in the next, and two pictures of one
                    // screen came out at 2560x1600 and 1280x800 — no
                    // comparison possible. (Centred, not `At`: the
                    // note above is about `At`.)
                    position: if std::env::var_os("BEATBYTE_SHOT_DIR").is_some() {
                        bevy::window::WindowPosition::Centered(MonitorSelection::Primary)
                    } else {
                        bevy::window::WindowPosition::Automatic
                    },
                    ..default()
                }),
                // Harness integrity: in autopilot mode the ONLY valid
                // exits are the autopilot's own verdicts. Bevy's
                // default "all windows closed => AppExit::Success"
                // turned an environment-killed run (macOS display
                // sleep removed the monitor mid-song) into a fake
                // PASS. Autopilot instead detects the vanished window
                // and fails loudly.
                exit_condition: if std::env::var_os("BEATBYTE_AUTOPILOT").is_some() {
                    bevy::window::ExitCondition::DontExit
                } else {
                    bevy::window::ExitCondition::OnAllClosed
                },
                ..default()
            })
            // Pixel art: nearest-neighbor sampling keeps pixels crisp.
            .set(ImagePlugin::default_nearest())
            .set(bevy::pbr::PbrPlugin {
                use_gpu_instance_buffer_builder: bench::gpu_preprocessing(),
                ..default()
            }),
    );
    offscreen::prepare(&mut app);
    app.insert_resource(ClearColor(palette::BACKGROUND))
        .init_resource::<room_stage::RoomStage>()
        .add_systems(Update, room_stage::sync_room_stage)
        .init_state::<AppState>()
        .add_sub_state::<GamePhase>()
        .add_systems(Startup, spawn_camera)
        .add_systems(
            Update,
            (sync_stage_compositing, sync_ui_scale, report_frame_times),
        )
        .add_plugins((
            import::ImportPlugin,
            input_test::InputTestPlugin,
            xplorer::XplorerPlugin,
            shapes::ShapesPlugin,
            surfaces::SurfacesPlugin,
            ui::UiPlugin,
            audio_sys::AudioBridgePlugin,
            config::ConfigPlugin,
            mute::MutePlugin,
            scores::ScoresPlugin,
            boot::BootPlugin,
            menu::MenuPlugin,
            multiplayer::MultiplayerPlugin,
            song_select::SongSelectPlugin,
        ))
        .add_plugins((
            about::AboutPlugin,
            settings_ui::SettingsUiPlugin,
            controls_ui::ControlsUiPlugin,
            calibration::CalibrationPlugin,
            editor_ui::EditorUiPlugin,
            theme::ThemePlugin,
            gameplay::GameplayPlugin,
            results::ResultsPlugin,
            prompts::PromptsPlugin,
            sfx::SfxPlugin,
            history::HistoryPlugin,
            crt::CrtPlugin,
            transition::TransitionPlugin,
            autopilot::AutopilotPlugin,
            bench::BenchPlugin,
        ))
        .add_plugins((
            telemetry::TelemetryStorePlugin,
            discover::DiscoverPlugin,
            gameplay::fog::FogPlugin,
            chore::ChorePlugin,
            librarian::LibrarianPlugin,
            library_move::LibraryMovePlugin,
            song_info::SongInfoPlugin,
            study_twin::StudyTwinPlugin,
            players::PlayersPlugin,
            ratings::RatingsPlugin,
            players_ui::PlayersUiPlugin,
            stats_ui::StatsUiPlugin,
            achievements::AchievementsPlugin,
            achievements_ui::AchievementsUiPlugin,
        ));

    // `BEATBYTE_FPS=1` turns on periodic frame-time reporting. Off by
    // default so the resource does not exist and the system returns
    // immediately.
    if std::env::var_os("BEATBYTE_FPS").is_some() {
        app.init_resource::<FrameLog>()
            .add_systems(First, mark_frame_start)
            .add_systems(Last, mark_frame_end);
    }

    // Headless-ish smoke testing: `BEATBYTE_SMOKE_TEST=1 beatbyte` exits
    // cleanly after a few seconds. Used to verify the full app boots.
    // (Autopilot mode owns the exit instead when both are set.)
    if std::env::var_os("BEATBYTE_SMOKE_TEST").is_some()
        && std::env::var_os("BEATBYTE_AUTOPILOT").is_none()
    {
        // Ordered BEFORE the menu's own input so the simulated key
        // press is still `just_pressed` when the menu reads it: Bevy
        // clears that flag at the start of each frame, so a press
        // written after the reader would never be seen at all.
        app.add_systems(Update, smoke_test_exit.before(menu::menu_input));
    }

    let exit = app.run();
    // Autopilot: a clean exit is only real if a verdict was actually
    // delivered — every silent way the event loop can die has at some
    // point produced a fake exit-0 "pass".
    if autopilot
        && exit == AppExit::Success
        && !autopilot::VERDICT_DELIVERED.load(std::sync::atomic::Ordering::Relaxed)
    {
        eprintln!("autopilot: the app exited without a verdict — failing the run");
        return AppExit::error();
    }
    exit
}

/// The one persistent 2D camera.
fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        // The window — or, in an offscreen screenshot run, the image
        // that stands in for it, from birth: a camera whose target
        // changes later does not measure it again by itself.
        offscreen::home(offscreen::current()),
        // HDR and its bloom: emissive gems and glow strips actually
        // GLOW. Every camera on the window must agree on HDR — an
        // SDR camera over an HDR one silently drops the HDR camera's
        // whole pass — so the stage camera carries the same pair.
        bevy::camera::Hdr,
        bevy::post_process::bloom::Bloom {
            intensity: 0.22,
            ..bevy::post_process::bloom::Bloom::NATURAL
        },
        // THE UI camera, explicitly. With a second camera on screen
        // (the 3D stage) and no marked default, bevy_ui cannot pick
        // a target for root nodes: they lay out to ZERO size and
        // vanish — the pause menu shipped invisible exactly this
        // way, while every plain menu (one camera) worked.
        bevy::ui::IsDefaultUiCamera,
        // The whole game is laid out in a 1280x720 world. AutoMin
        // guarantees at least that much is ALWAYS visible and scales
        // it with the window — resize, fullscreen, ultrawide: the
        // stage fits, extra space shows more backdrop instead of
        // cropping receptors or HUD.
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::AutoMin {
                min_width: 1280.0,
                min_height: 720.0,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Frame-time accounting for `BEATBYTE_FPS=1`.
///
/// A view that looks better and drops frames is not an improvement:
/// the key injector and the player both lose notes when a frame
/// stalls. This reports the numbers that decide it — the median frame
/// and the worst 1 % — rather than an average, because an average
/// hides exactly the stutters that cost notes.
#[derive(Resource, Default)]
struct FrameLog {
    samples: Vec<f32>,
    next_report_s: f32,
    /// The last window's median: what "a long frame" is measured against.
    median_ms: f32,
    /// When this frame's main schedule began, and how long the last
    /// two took (First to Last): a long frame whose main schedules were
    /// short was held up in rendering or presenting, not in the game.
    began: Option<std::time::Instant>,
    main_ms: [f32; 2],
    /// The long frames of this window: wall seconds since start, the
    /// frame's length, the main-schedule time of the frame it spans, and
    /// what [`frame_marks`] saw happen around it.
    long: Vec<(f32, f32, f32, u8)>,
    /// The marks taken on the frame before this one: a frame's delta
    /// spans the previous frame's work.
    marks_before: u8,
}

/// What happened in a frame, for the `BEATBYTE_FPS` log: a system that
/// does something a stutter could come from says so here, and a long
/// frame is printed with the letters of what fell into it.
///
/// One atomic for the whole process, so a system needs no parameter for
/// it (two of the systems worth marking are at Bevy's parameter limit)
/// and a build without `BEATBYTE_FPS` pays one relaxed store.
pub(crate) mod frame_marks {
    use core::sync::atomic::{AtomicU8, Ordering};

    /// A strobe flash lit the rig.
    pub(crate) const STROBE: u8 = 2;
    /// The song clock snapped to the audio device's position.
    pub(crate) const CLOCK: u8 = 4;

    static MARKS: AtomicU8 = AtomicU8::new(0);

    /// Record that `mark` happened in this frame.
    pub(crate) fn note(mark: u8) {
        MARKS.fetch_or(mark, Ordering::Relaxed);
    }

    /// The marks since the last call, cleared.
    pub(super) fn take() -> u8 {
        MARKS.swap(0, Ordering::Relaxed)
    }

    /// The letters a long frame is printed with; empty for none. Pure.
    pub(super) fn letters(marks: u8) -> String {
        [(STROBE, 'S'), (CLOCK, 'C')]
            .iter()
            .filter(|(bit, _)| marks & bit != 0)
            .map(|&(_, letter)| letter)
            .collect()
    }
}

fn mark_frame_start(mut log: ResMut<FrameLog>) {
    log.began = Some(std::time::Instant::now());
}

fn mark_frame_end(mut log: ResMut<FrameLog>) {
    if let Some(began) = log.began {
        log.main_ms = [log.main_ms[1], began.elapsed().as_secs_f32() * 1000.0];
    }
}

/// Whether a frame counts as long against the last window's median:
/// 1.6 times it, which under vsync is any frame that took two refreshes.
fn is_long_frame(delta_ms: f32, median_ms: f32) -> bool {
    median_ms > 0.0 && delta_ms > median_ms * 1.6
}

/// Log frame timings periodically when asked to.
fn report_frame_times(time: Res<Time<Real>>, mut log: Option<ResMut<FrameLog>>) {
    let Some(log) = log.as_mut() else {
        return;
    };
    let delta = time.delta_secs();
    if delta > 0.0 {
        log.samples.push(delta * 1000.0);
    }
    let elapsed = time.elapsed_secs();
    // This frame's delta spans the PREVIOUS frame's work; where this
    // system ran against the marking ones in either frame is not
    // ordered, so a long frame carries both frames' marks.
    let marks = frame_marks::take();
    let around = marks | log.marks_before;
    log.marks_before = marks;
    if is_long_frame(delta * 1000.0, log.median_ms) && log.long.len() < 64 {
        let main = log.main_ms[1];
        log.long.push((elapsed, delta * 1000.0, main, around));
    }
    if elapsed < log.next_report_s || log.samples.len() < 30 {
        return;
    }
    log.next_report_s = elapsed + 5.0;
    let mut sorted = core::mem::take(&mut log.samples);
    sorted.sort_by(f32::total_cmp);
    let median = sorted[sorted.len() / 2];
    let worst = sorted[sorted.len() * 99 / 100];
    // The longest frame too: a stall that happens once in five seconds
    // (a list rebuilt on a keystroke) is under the 99th percentile.
    let longest = sorted[sorted.len() - 1];
    info!(
        "frames: median {median:.2} ms ({:.0} fps), 99th percentile {worst:.2} ms, longest {longest:.2} ms, samples {}",
        1000.0 / median.max(0.001),
        sorted.len()
    );
    log.median_ms = median;
    let long = core::mem::take(&mut log.long);
    if !long.is_empty() {
        let list: Vec<String> = long
            .iter()
            .map(|(at, ms, main, marks)| {
                format!(
                    "{at:.2}s {ms:.1} (main {main:.1}){}",
                    frame_marks::letters(*marks)
                )
            })
            .collect();
        info!("long frames: {}", list.join(", "));
    }
}

/// Scale the (screen-space) UI with the window so menus stay
/// proportional — without this a 4K window renders tiny menus while
/// the world scales correctly.
fn sync_ui_scale(
    windows: Query<&Window>,
    settings: Res<config::Settings>,
    mut scale: ResMut<bevy::ui::UiScale>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let target = ui_scale_target(window.height(), settings.ui_scale);
    // Exactly the target. A tolerance here (it was 0.01) left the
    // scale at whatever value the window passed through last on its
    // way to its final size: the same screen came out up to 8 px
    // taller or shifted from one start to the next, which a pixel
    // comparison of two runs found. The guard only spares a change
    // event when nothing changed.
    if scale.0 != target {
        scale.0 = target;
    }
}

/// The UI scale for a window height and the player's own multiplier
/// (an accessibility setting). The window sync keeps menus
/// proportional; the multiplier stacks on top and the result stays
/// clamped so no settings file can render the UI unusable. Pure —
/// tested.
#[must_use]
pub fn ui_scale_target(window_height: f32, user_scale: f32) -> f32 {
    let auto = (window_height / 720.0).clamp(0.6, 2.5);
    (auto * user_scale.clamp(0.75, 1.5)).clamp(0.5, 3.0)
}

/// Exactly ONE camera may clear the window. While the 3D stage
/// camera is on screen (it renders first, order -1), the 2D camera
/// on top must LOAD the frame instead of wiping it — with the plain
/// SDR 2D pass (8-bit note style, no bloom) the default clear
/// erased the entire stage: score and particles over a black void.
/// The round style dodged the wipe only by accident of its HDR
/// bloom pipeline, which is why the bug hid behind one particular
/// settings combination. Without a stage camera the 2D camera is
/// alone again and must clear, or menus would smear.
///
/// A stage scaled down by the render scale draws into an image, not
/// the window; the 2D camera then shows it as a sprite and clears
/// first, like a menu.
fn sync_stage_compositing(
    stage_cameras: Query<
        &bevy::camera::RenderTarget,
        (With<Camera3d>, With<gameplay::stage3d::Stage3d>),
    >,
    mut cameras: Query<&mut Camera, With<Camera2d>>,
) {
    let shares = stage_cameras
        .iter()
        .any(|target| offscreen::is_home(target, offscreen::current()));
    let wanted = if !shares {
        bevy::camera::ClearColorConfig::Default
    } else {
        bevy::camera::ClearColorConfig::None
    };
    for mut camera in &mut cameras {
        if core::mem::discriminant(&camera.clear_color) != core::mem::discriminant(&wanted) {
            camera.clear_color = wanted;
        }
    }
}

/// Exit the app automatically shortly after startup (smoke-test mode
/// only). Waits long enough for the demo song build to finish so the
/// boot → menu path is exercised too.
fn smoke_test_exit(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut app_exit: MessageWriter<AppExit>,
    mut first_press: Local<Option<f32>>,
) {
    let reached_menu = *state.get() != AppState::Boot;
    let now = time.elapsed_secs();
    if now > 3.0 && reached_menu {
        // Leave by pressing Escape rather than by writing the exit
        // directly. The smoke test then proves the way a PLAYER
        // leaves actually works, instead of proving only that the
        // process can be told to stop - and it costs nothing, because
        // this run had to end somehow regardless.
        if first_press.is_none() {
            info!(
                "smoke test: pressing ESC after {now:.1}s in {:?}",
                state.get()
            );
            *first_press = Some(now);
        }
        keys.release(KeyCode::Escape);
        keys.press(KeyCode::Escape);
    }
    // If Escape did not close the game, say so and fail. Without this
    // the run would simply hang, which reads as a stuck machine rather
    // than as a broken key. Timed from the FIRST press, not from the
    // start: a boot slower than the grace (a library on an external
    // disk took 11 s) used to press and fail in the same frame.
    if first_press.is_some_and(|pressed| now - pressed > 3.0) {
        error!("smoke test: ESC did not close the game from the main menu");
        app_exit.write(AppExit::error());
    }
    if time.elapsed_secs() > 30.0 {
        error!("smoke test: demo load never finished");
        app_exit.write(AppExit::error());
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_long_frame_is_measured_against_the_last_window() {
        // No median yet: nothing is long. Under vsync a frame that took
        // two refreshes is long, one that took a little over one is not.
        use super::is_long_frame;
        assert!(!is_long_frame(40.0, 0.0));
        assert!(is_long_frame(16.7, 8.33));
        assert!(!is_long_frame(9.5, 8.33));
    }

    /// A mark is seen once, by the next take, and prints as its letter.
    #[test]
    fn a_frame_mark_is_taken_once_and_named() {
        use super::frame_marks::{CLOCK, STROBE, letters, note, take};
        let _ = take();
        note(STROBE);
        note(CLOCK);
        let seen = take();
        assert_eq!(letters(seen), "SC");
        assert_eq!(take(), 0, "taking clears");
        assert_eq!(letters(STROBE), "S");
        assert_eq!(letters(0), "");
    }
    /// The parser, lifted out of [`parse_window_env`] so it can be
    /// tested without touching the process environment — a test that
    /// sets environment variables is a test that fights every other
    /// test running beside it.
    fn parse_window(value: &str) -> Option<(u32, u32)> {
        let (w, h) = value.split_once('x')?;
        Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
    }

    #[test]
    fn a_window_size_parses() {
        assert_eq!(parse_window("1280x800"), Some((1280, 800)));
        assert_eq!(parse_window(" 1920 x 1200 "), Some((1920, 1200)));
    }

    #[test]
    fn nonsense_is_declined_rather_than_guessed() {
        // Falling back to a default on bad input would silently
        // measure the wrong layout — the variable exists precisely to
        // pin a size for verification.
        for bad in ["", "1280", "1280*800", "axb", "1280x", "x800", "-5x10"] {
            assert_eq!(parse_window(bad), None, "`{bad}` should not parse");
        }
    }

    #[test]
    fn the_parser_matches_the_one_in_use() {
        // Pins the copy above against the real implementation's
        // shape, so the two cannot drift apart unnoticed.
        let source = include_str!("lib.rs");
        assert!(
            source.contains("let (w, h) = value.split_once('x')?;"),
            "parse_window_env no longer splits on 'x'; update the test copy"
        );
    }
}

#[cfg(test)]
mod scale_tests {
    use super::{sync_ui_scale, ui_scale_target};
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::*;

    /// The UI scale lands EXACTLY on its target. With a 0.01 tolerance
    /// it stayed on whatever value the window passed through last, and
    /// the same screen came out a few pixels taller or shifted from one
    /// start to the next.
    #[test]
    fn the_ui_scale_lands_exactly_on_its_target() {
        let mut world = World::new();
        let mut window = bevy::window::Window::default();
        window.resolution.set(1280.0, 800.0);
        world.spawn(window);
        world.insert_resource(crate::config::Settings::default());
        let target = ui_scale_target(800.0, crate::config::Settings::default().ui_scale);
        // A value the window passed through on its way: 0.005 off.
        world.insert_resource(bevy::ui::UiScale(target - 0.005));
        world
            .run_system_once(sync_ui_scale)
            .expect("the system runs");
        assert!(
            (world.resource::<bevy::ui::UiScale>().0 - target).abs() < 1e-6,
            "the scale stayed off its target"
        );
    }

    #[test]
    fn the_user_multiplier_stacks_on_the_window_sync_and_stays_clamped() {
        let base = ui_scale_target(720.0, 1.0);
        assert!((base - 1.0).abs() < 1e-6);
        assert!(ui_scale_target(720.0, 1.3) > base, "bigger text on request");
        assert!(ui_scale_target(720.0, 0.8) < base);
        // Files are input too: absurd values clamp, never break the UI.
        assert!((ui_scale_target(720.0, 40.0) - 1.5).abs() < 1e-6);
        assert!(ui_scale_target(4320.0, 1.5) <= 3.0);
    }
}

#[cfg(test)]
mod access_tests {
    use crate::states::{AppState, GamePhase};
    use bevy::prelude::*;

    /// The list screens' systems may not ask for the same component
    /// mutably twice. Bevy checks that when a schedule initializes its
    /// systems — at the game's start, for every screen at once — and
    /// no wired test registers a whole plugin, so a conflict passed
    /// every test and stopped the game on launch (players, 0.18.70
    /// work: `ListPaint` writes list texts, the status line's query
    /// did not exclude them). Initializing the schedules here panics
    /// the same way.
    #[test]
    fn the_list_screens_systems_do_not_conflict() {
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_state::<AppState>()
            .add_sub_state::<GamePhase>()
            .add_plugins((
                crate::menu::MenuPlugin,
                crate::about::AboutPlugin,
                crate::settings_ui::SettingsUiPlugin,
                crate::controls_ui::ControlsUiPlugin,
                crate::players_ui::PlayersUiPlugin,
                crate::achievements_ui::AchievementsUiPlugin,
                crate::gameplay::GameplayPlugin,
                crate::sfx::SfxPlugin,
                crate::song_select::SongSelectPlugin,
            ));
        let world = app.world_mut();
        let mut schedules = world
            .remove_resource::<Schedules>()
            .expect("the app has schedules");
        for (_, schedule) in schedules.iter_mut() {
            schedule.initialize(world).expect("every schedule builds");
        }
        world.insert_resource(schedules);
    }
}
