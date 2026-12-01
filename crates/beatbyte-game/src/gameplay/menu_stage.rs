//! The stage idling behind the main menu (plan
//! `docs/plans/aaa-look.md`, stage 6).
//!
//! The menu stood on a flat colour. Here the room the songs are played
//! in is built behind it, empty: the walls, the rig, the stacks. The
//! moving heads sweep, the camera drifts a hand's width, and a dark
//! veil over the picture keeps the menu the thing that is read.
//!
//! Built where the game would build the venue for a song
//! ([`venue`](super::stage3d::venue)): GRAPHICS: MINIMAL keeps the
//! plain menu. Everything is despawned when the menu is left, so no
//! other screen pays for it.

use std::sync::OnceLock;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use super::stage3d::{self, STAGE_LAYER, Stage3d};
use crate::config::Settings;
use crate::palette;
use crate::states::AppState;

/// Where the menu's camera rests: standing in the room, a little
/// behind where the neck would begin.
pub const EYE: Vec3 = Vec3::new(0.0, 2.7, 6.5);
/// What it looks at: the band's riser.
pub const AIM: Vec3 = Vec3::new(0.0, 3.2, -30.0);
/// How far the camera drifts to either side, in world units.
pub const DRIFT_X: f32 = 0.22;
/// How far it rises and sinks.
pub const DRIFT_Y: f32 = 0.07;
/// How much of the picture the veil takes: the menu's own background
/// colour at this opacity.
pub const VEIL: f32 = 0.62;

/// Where the camera is `seconds` into its drift: two slow sines that
/// never line up, so it never visibly repeats. Within [`DRIFT_X`] and
/// [`DRIFT_Y`] of [`EYE`]. Pure — pinned.
#[must_use]
pub fn drift(seconds: f32) -> Vec3 {
    EYE + Vec3::new(
        DRIFT_X * (seconds * 0.11).sin(),
        DRIFT_Y * (seconds * 0.17 + 1.0).sin(),
        0.0,
    )
}

/// Whether the picture must stand still: the screenshot harness
/// compares menu pictures exactly, and a sweeping rig is never the
/// same twice.
fn still() -> bool {
    static STILL: OnceLock<bool> = OnceLock::new();
    *STILL.get_or_init(|| std::env::var_os("BEATBYTE_SHOT_STATE").is_some())
}

/// The menu stage's camera.
#[derive(Component)]
pub struct MenuStageCamera;

/// Wire the idle stage into the main menu.
pub struct MenuStagePlugin;

impl Plugin for MenuStagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::MainMenu), build_menu_stage)
            .add_systems(OnExit(AppState::MainMenu), strike_menu_stage)
            .add_systems(
                Update,
                (sweep_menu_beams, drift_camera)
                    .run_if(in_state(AppState::MainMenu).and_then(|| !still())),
            );
    }
}

#[allow(clippy::too_many_arguments)] // Bevy system: params are DI
fn build_menu_stage(
    mut commands: Commands,
    settings: Res<Settings>,
    theme: Res<crate::theme::ActiveTheme>,
    shapes: Option<Res<crate::shapes::LaneShapes>>,
    surfaces: Option<Res<crate::surfaces::StageSurfaces>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let (Some(shapes), Some(surfaces)) = (shapes, surfaces) else {
        return;
    };
    if !stage3d::venue(&settings) {
        return;
    }
    let stage = theme.0;
    let mut camera = commands.spawn((
        Stage3d,
        MenuStageCamera,
        Camera3d::default(),
        Camera {
            order: -1,
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: stage3d::CAMERA_FOV,
            ..default()
        }),
        Transform::from_translation(drift(0.0)).looking_at(AIM, Vec3::Y),
        RenderLayers::layer(STAGE_LAYER),
        crate::offscreen::home(crate::offscreen::current()),
    ));
    if !crate::bench::indirect_drawing() {
        camera.insert(bevy::render::view::NoIndirectDrawing);
    }
    // The same picture chain as the song's stage camera: the ambient
    // light belongs on the camera, both cameras on the window carry
    // HDR, and the grade runs inside the tonemapping step.
    camera.insert((
        AmbientLight {
            color: stage.accent.mix(&Color::WHITE, 0.5),
            brightness: 70.0,
            ..default()
        },
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        super::grade::Look::current().grading(),
        bevy::camera::Hdr,
        bevy::post_process::bloom::Bloom {
            intensity: 0.18,
            ..bevy::post_process::bloom::Bloom::NATURAL
        },
        stage3d::venue_fog(stage),
    ));
    camera.insert(super::room_light::room_light(&stage, &mut images));
    // The riser's key, as in a song: the one warm thing in the room.
    commands.spawn((
        Stage3d,
        SpotLight {
            color: stage.accent.mix(&Color::srgb(1.0, 0.85, 0.7), 0.6),
            intensity: 5_500_000.0,
            range: 30.0,
            inner_angle: 0.14,
            outer_angle: 0.22,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 8.9, -13.0).looking_at(Vec3::new(0.0, 1.6, -29.0), Vec3::Y),
        RenderLayers::layer(STAGE_LAYER),
    ));
    stage3d::spawn_venue(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        &shapes,
        &surfaces,
        stage,
        settings.backdrop_motion,
    );
    // The veil: drawn by the 2D camera, under the menu's panels.
    commands.spawn((
        Stage3d,
        Sprite::from_color(
            palette::BACKGROUND.with_alpha(VEIL),
            Vec2::new(8000.0, 8000.0),
        ),
        Transform::from_xyz(0.0, 0.0, -50.0),
        RenderLayers::layer(0),
    ));
}

/// Take the room down again. Everything the venue builder spawns is a
/// stage or a gameplay entity, and outside a song the menu's are the
/// only ones there are.
#[allow(clippy::type_complexity)] // one filter, spelled out
fn strike_menu_stage(
    mut commands: Commands,
    entities: Query<Entity, Or<(With<Stage3d>, With<super::GameplayScreen>)>>,
) {
    for entity in &entities {
        commands.entity(entity).try_despawn();
    }
}

/// The rig's sweep, registered under a name of its own: a system that
/// is added twice cannot be ordered against, and the song's show
/// orders itself after the song's sweep.
fn sweep_menu_beams(time: Res<Time>, beams: Query<(&super::rig::SpotBeam, &mut Transform)>) {
    super::rig::sweep_beams(time, beams);
}

fn drift_camera(time: Res<Time>, mut cameras: Query<&mut Transform, With<MenuStageCamera>>) {
    for mut transform in &mut cameras {
        *transform =
            Transform::from_translation(drift(time.elapsed_secs())).looking_at(AIM, Vec3::Y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_drifts_a_hands_width_and_never_leaves_its_place() {
        let mut widest = 0.0f32;
        let mut highest = 0.0f32;
        for step in 0..4000 {
            let at = drift(step as f32 * 0.25) - EYE;
            assert!(at.x.abs() <= DRIFT_X + 1e-5 && at.y.abs() <= DRIFT_Y + 1e-5);
            assert_eq!(at.z, 0.0);
            widest = widest.max(at.x.abs());
            highest = highest.max(at.y.abs());
        }
        assert!(
            widest > DRIFT_X * 0.9 && highest > DRIFT_Y * 0.9,
            "it stands still"
        );
        // Slow: a frame moves it less than a millimetre.
        let step = (drift(10.0 + 1.0 / 60.0) - drift(10.0)).length();
        assert!(step < 0.001, "a frame moves the room by {step}");
        const { assert!(DRIFT_X < 0.5 && DRIFT_Y < 0.2) };
    }

    #[test]
    fn the_veil_leaves_the_room_visible_and_the_menu_readable() {
        const { assert!(VEIL > 0.4, "the menu is read against a lit stage") };
        const { assert!(VEIL < 0.85, "a room nobody can see") };
        // The camera stands in the room and looks at the riser.
        const { assert!(EYE.z > 0.0 && AIM.z < -20.0) };
        const { assert!(EYE.y > 1.5, "under the floor or in the crowd") };
    }

    #[test]
    fn leaving_the_menu_takes_the_whole_room_down() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        let parent = app.world_mut().spawn(Stage3d).id();
        let child = app.world_mut().spawn(ChildOf(parent)).id();
        let other = app.world_mut().spawn(crate::gameplay::GameplayScreen).id();
        let kept = app.world_mut().spawn(Transform::default()).id();
        app.world_mut()
            .run_system_once(strike_menu_stage)
            .expect("strike");
        for gone in [parent, child, other] {
            assert!(
                app.world().get_entity(gone).is_err(),
                "something was left standing"
            );
        }
        assert!(
            app.world().get_entity(kept).is_ok(),
            "the menu itself went too"
        );
    }
}
