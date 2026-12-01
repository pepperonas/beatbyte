//! The charged neck: what Star Power does to the board itself (plan
//! `docs/plans/aaa-look.md`, stage 3).
//!
//! Until 0.20.5 Hype washed the board toward the energy colour and
//! nothing else: the same plank, tinted. Here the board carries a
//! second surface while Hype runs — filaments of light that travel
//! along it, dense beside the rails and thin in the middle, where the
//! notes are read. The wash stays; this lies on top of it and only
//! adds light.
//!
//! One sheet a player, built with the neck and dark until Hype starts:
//! it wears the unlit additive textured variant the sustain's band
//! draws with (position, normal, uv), so the first Hype of a song
//! compiles nothing. Its material is written only while its light is
//! on or moving.

use bevy::camera::visibility::RenderLayers;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;

use super::stage3d::{STAGE_LAYER, Stage3d, rail_x};
use super::{GameplayScreen, HighwayLayout, PlayerIndex, PlayerSession};
use crate::config::Settings;
use crate::palette;

/// How many filaments one tile of the texture carries.
pub const FILAMENTS: usize = 18;
/// One tile's length on the board, in world units.
pub const TILE_LENGTH: f32 = 7.0;
/// How fast the filaments travel, in world units a second. The notes
/// scroll at ten the other way: nothing on this sheet can be taken
/// for something to play.
pub const FLOW_SPEED: f32 = 5.0;
/// The same under reduced flashing: a slow drift.
pub const CALM_SPEED: f32 = 1.2;
/// The sheet's light at full Hype, as a factor on its colour.
pub const LEVEL: f32 = 1.5;
/// What is left of a filament in the middle of the board, where the
/// notes travel, against its light beside a rail.
pub const MIDDLE: f32 = 0.22;
/// How far above the board's top the sheet lies: under the lane lines
/// (0.004), so they stay drawn over it.
const HEIGHT: f32 = 0.002;
/// How fast the light follows Hype on and off, per second.
const EASE: f32 = 6.0;

/// A filament's light at `along` of its length (0 its head, 1 its
/// tail): bright at the head, gone at the tail and outside. Pure —
/// pinned.
#[must_use]
pub fn filament_profile(along: f32) -> f32 {
    if !(0.0..1.0).contains(&along) {
        return 0.0;
    }
    // A short rise so the head is not a hard edge, then a long fade.
    let rise = (along / 0.06).min(1.0);
    rise * (1.0 - along).powi(2)
}

/// How much of a filament's light is left at `u` across the board (0
/// and 1 the rails): all of it at the rails, [`MIDDLE`] halfway. Pure
/// — pinned.
#[must_use]
pub fn across(u: f32) -> f32 {
    let d = (2.0 * u - 1.0).abs().min(1.0);
    MIDDLE + (1.0 - MIDDLE) * d * d
}

/// Where filament `index` lies in the tile: its place across (0..1),
/// where its head is along the tile (0..1), its length as a share of
/// the tile and its width as a share of the board. Deterministic.
#[must_use]
pub fn filament(index: usize) -> (f32, f32, f32, f32) {
    let roll = |salt: usize| super::fx::hash01(index * 53 + salt * 7 + 401);
    // Spread evenly across, then shaken: pure chance bunches them.
    let u = (index as f32 + 0.15 + 0.7 * roll(1)) / FILAMENTS as f32;
    (u, roll(2), 0.16 + 0.3 * roll(3), 0.004 + 0.005 * roll(4))
}

/// The sheet's brightness at `(u, v)` of one tile, 0 to 1. It repeats
/// in `v` without a seam: a filament that runs off the tile's end
/// comes back in at its start. Pure — pinned.
#[must_use]
pub fn charge_alpha(u: f32, v: f32) -> f32 {
    let mut light = 0.0f32;
    for index in 0..FILAMENTS {
        let (centre, head, length, width) = filament(index);
        // The tail trails toward larger v; the sheet travels toward
        // smaller v, head first.
        let along = (v - head).rem_euclid(1.0) / length;
        let side = (u - centre) / width;
        light += filament_profile(along) * (-side * side).exp();
    }
    (light * across(u)).min(1.0)
}

/// The sheet's texture: white, [`charge_alpha`] in the alpha, repeating
/// along the board.
#[must_use]
pub fn charge_texture() -> Image {
    let mut image = super::ribbon::image(256, 256, charge_alpha);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// How the texture lies on a sheet `length` world units long at
/// `seconds`: how often it repeats and how far it has travelled, as a
/// share of one tile. The shift stays inside one repeat, so a long
/// song costs no precision. Pure — pinned.
#[must_use]
pub fn drift(length: f32, seconds: f64, calm: bool) -> (f32, f32) {
    let speed = if calm { CALM_SPEED } else { FLOW_SPEED };
    let shift = (seconds * f64::from(speed) / f64::from(TILE_LENGTH)).rem_euclid(1.0);
    (length.max(0.0) / TILE_LENGTH, shift as f32)
}

/// The sheet's colour at `grown` of Hype (0 off, 1 on) and the effects
/// setting `gain`: the energy colour, lifted toward white, as light to
/// add. Black at either zero — under additive blending, nothing.
#[must_use]
pub fn charge_colour(grown: f32, gain: f32) -> Color {
    let level = LEVEL * grown.clamp(0.0, 1.0) * gain.clamp(0.0, 1.0);
    let tone = palette::HYPE.mix(&Color::WHITE, 0.25).to_linear();
    Color::LinearRgba(LinearRgba::new(
        tone.red * level,
        tone.green * level,
        tone.blue * level,
        1.0,
    ))
}

/// One player's charged sheet.
#[derive(Component)]
pub struct ChargeSheet {
    /// Owning player.
    pub player: usize,
    /// How much of the light is on, eased (0 to 1).
    pub grown: f32,
    /// The sheet's length on the board, in world units.
    pub length: f32,
}

/// Lay one dark sheet on every player's board.
pub fn spawn_charge(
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
    let (centre, length) = super::stage3d::board_span();
    let mesh = meshes.add(Plane3d::default().mesh().size(1.0, 1.0));
    let texture = images.add(charge_texture());
    for index in &players {
        let (left, right) = (
            rail_x(&layout, index.0, -1.0),
            rail_x(&layout, index.0, 1.0),
        );
        // Between the rails' inner flanks, not under them.
        let width = (right - left) - 0.22;
        commands.spawn((
            GameplayScreen,
            Stage3d,
            ChargeSheet {
                player: index.0,
                grown: 0.0,
                length,
            },
            super::stage3d::on_the_neck(),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: charge_colour(0.0, 1.0),
                base_color_texture: Some(texture.clone()),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                ..default()
            })),
            Transform::from_xyz((left + right) / 2.0, HEIGHT, centre)
                .with_scale(Vec3::new(width, 1.0, length)),
            RenderLayers::layer(STAGE_LAYER),
        ));
    }
}

/// Bring the sheets' light up while their player's Hype runs, and
/// carry the filaments along the board.
pub fn drive_charge(
    time: Res<Time>,
    settings: Res<Settings>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut sheets: Query<(&mut ChargeSheet, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let delta = time.delta_secs();
    let gain = settings.fx_intensity.clamp(0.0, 1.0);
    for (mut sheet, material) in &mut sheets {
        let running = players.iter().any(|(index, player)| {
            index.0 == sheet.player && player.session.performance().hype_active()
        });
        let before = sheet.grown;
        let target = if running { 1.0 } else { 0.0 };
        let mut grown = before + (target - before) * (EASE * delta).min(1.0);
        if !running && grown < 0.004 {
            grown = 0.0;
        }
        // A dark sheet at rest is not written: touching a material
        // uploads it again, every frame of every song.
        if grown == 0.0 && before == 0.0 {
            continue;
        }
        sheet.grown = grown;
        let Some(mut paint) = materials.get_mut(&material.0) else {
            continue;
        };
        paint.base_color = charge_colour(grown, gain);
        let (repeats, shift) = drift(
            sheet.length,
            f64::from(time.elapsed_secs()),
            settings.reduced_flashing,
        );
        paint.uv_transform = bevy::math::Affine2::from_scale_angle_translation(
            Vec2::new(1.0, repeats),
            0.0,
            Vec2::new(0.0, shift),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_filament_is_bright_at_its_head_and_gone_at_its_tail() {
        assert_eq!(filament_profile(-0.01), 0.0);
        assert_eq!(filament_profile(1.0), 0.0);
        assert!(filament_profile(0.06) > 0.85);
        let mut last = filament_profile(0.06);
        for step in 1..=20 {
            let now = filament_profile(0.06 + 0.94 * step as f32 / 20.0);
            assert!(now <= last, "the tail brightens again");
            last = now;
        }
        assert!(last < 0.001);
    }

    /// The notes are read in the middle of the board: the sheet is
    /// thinnest there and full at the rails.
    #[test]
    fn the_middle_of_the_board_keeps_a_fraction_of_the_light() {
        assert!((across(0.5) - MIDDLE).abs() < 1e-6);
        assert!((across(0.0) - 1.0).abs() < 1e-6);
        assert!((across(1.0) - 1.0).abs() < 1e-6);
        assert!(across(0.25) < across(0.1));
        const { assert!(MIDDLE <= 0.3, "the middle is as bright as the rails") };
    }

    #[test]
    fn the_tile_repeats_along_the_board_without_a_seam() {
        for step in 0..64 {
            let u = (step as f32 + 0.5) / 64.0;
            let (first, wrapped) = (charge_alpha(u, 0.0), charge_alpha(u, 1.0));
            assert!((first - wrapped).abs() < 1e-4, "a seam at u {u}");
            let (before, after) = (charge_alpha(u, 0.9995), charge_alpha(u, 0.0005));
            assert!(
                (before - after).abs() < 0.08,
                "a step across the seam at u {u}"
            );
        }
    }

    /// Filaments, not a film: most of the sheet is dark, and yet every
    /// part of its width carries light somewhere along a tile.
    #[test]
    fn the_sheet_is_mostly_dark_and_lit_across_its_whole_width() {
        let (mut lit, mut total) = (0usize, 0usize);
        let mut columns = [0.0f32; 8];
        for y in 0..128 {
            for x in 0..64 {
                let (u, v) = ((x as f32 + 0.5) / 64.0, (y as f32 + 0.5) / 128.0);
                let a = charge_alpha(u, v);
                assert!((0.0..=1.0).contains(&a));
                total += 1;
                if a > 0.1 {
                    lit += 1;
                }
                columns[x / 8] = columns[x / 8].max(a);
            }
        }
        let share = lit as f32 / total as f32;
        assert!(share > 0.01, "nothing to see: {share}");
        assert!(share < 0.25, "a film, not filaments: {share}");
        for (index, peak) in columns.iter().enumerate() {
            assert!(*peak > 0.1, "an eighth of the board is bare: {index}");
        }
    }

    #[test]
    fn filaments_are_spread_across_the_board() {
        let mut places: Vec<f32> = (0..FILAMENTS).map(|i| filament(i).0).collect();
        places.sort_by(f32::total_cmp);
        assert!(places[0] > 0.0 && places[FILAMENTS - 1] < 1.0);
        for pair in places.windows(2) {
            assert!(pair[1] - pair[0] < 2.0 / FILAMENTS as f32, "a bare strip");
        }
    }

    #[test]
    fn the_drift_keeps_its_tile_length_and_stays_inside_one_repeat() {
        let (repeats, shift) = drift(28.5, 0.0, false);
        assert!((repeats - 28.5 / TILE_LENGTH).abs() < 1e-6);
        assert_eq!(shift, 0.0);
        // One tile's travel later the picture is the same.
        let period = f64::from(TILE_LENGTH) / f64::from(FLOW_SPEED);
        assert!(drift(28.5, period * 0.5, false).1 > 0.49);
        let (_, late) = drift(28.5, period * 2600.25, false);
        assert!((0.0..1.0).contains(&late));
        assert!((late - 0.25).abs() < 1e-3, "an hour in: {late}");
        // Reduced flashing: slower, not stopped.
        let calm = drift(28.5, 1.0, true).1;
        assert!(calm > 0.0 && calm < drift(28.5, 1.0, false).1);
    }

    #[test]
    fn the_colour_is_black_without_hype_or_without_effects() {
        let dark = |c: Color| {
            let c = c.to_linear();
            c.red == 0.0 && c.green == 0.0 && c.blue == 0.0
        };
        assert!(dark(charge_colour(0.0, 1.0)));
        assert!(dark(charge_colour(1.0, 0.0)));
        let full = charge_colour(1.0, 1.0).to_linear();
        let half = charge_colour(0.5, 1.0).to_linear();
        assert!(full.blue > 1.0, "nothing for the bloom to pick up");
        assert!((half.blue * 2.0 - full.blue).abs() < 1e-5);
        // The energy colour: more blue than green.
        assert!(full.blue > full.green);
        assert_eq!(full.alpha, 1.0);
    }

    fn world(hype: bool) -> App {
        use beatbyte_core::{
            Difficulty, Lane, LaneSet, NoteEvent, ScoreConfig, TempoMap, TimingWindows, Track,
            TrackSession,
        };
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Time>()
            .insert_resource(Settings {
                stage_3d: true,
                ..default()
            })
            .insert_resource(HighwayLayout::for_players(1));
        let track = Track::new(
            Difficulty::Medium,
            TempoMap::constant(120.0, 0.0),
            vec![NoteEvent::tap(1.0, LaneSet::single(Lane::Three))],
            vec![],
        )
        .expect("valid track");
        // A threshold of zero: the empty meter may fire. Nothing here
        // advances the song, so the Hype it starts never drains.
        let config = ScoreConfig {
            hype_activation_threshold: 0.0,
            ..ScoreConfig::default()
        };
        let mut session = TrackSession::new(track, TimingWindows::default(), config);
        if hype {
            session.handle(
                beatbyte_core::GameInput {
                    time_s: 0.0,
                    kind: beatbyte_core::InputKind::ActivateHype,
                },
                &mut Vec::new(),
            );
            assert!(session.performance().hype_active());
        }
        app.world_mut().spawn((
            PlayerIndex(0),
            PlayerSession {
                session,
                frame_events: Vec::new(),
                spawn_cursor: 0,
            },
        ));
        app
    }

    fn sheet(app: &mut App) -> (f32, StandardMaterial) {
        let (grown, handle) = app
            .world_mut()
            .query::<(&ChargeSheet, &MeshMaterial3d<StandardMaterial>)>()
            .iter(app.world())
            .next()
            .map(|(sheet, material)| (sheet.grown, material.0.clone()))
            .expect("a sheet");
        let material = app
            .world()
            .resource::<Assets<StandardMaterial>>()
            .get(&handle)
            .expect("its material")
            .clone();
        (grown, material)
    }

    #[test]
    fn the_sheet_is_built_dark_in_the_variant_the_neck_already_draws() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = world(false);
        app.world_mut()
            .run_system_once(spawn_charge)
            .expect("spawn");
        let (grown, material) = sheet(&mut app);
        assert_eq!(grown, 0.0);
        assert!(material.unlit);
        assert!(matches!(material.alpha_mode, AlphaMode::Add));
        assert!(material.base_color_texture.is_some());
        let colour = material.base_color.to_linear();
        assert_eq!((colour.red, colour.green, colour.blue), (0.0, 0.0, 0.0));
        // Still dark, and untouched, after a frame without Hype.
        app.world_mut()
            .run_system_once(drive_charge)
            .expect("drive");
        let (grown, material) = sheet(&mut app);
        assert_eq!(grown, 0.0);
        assert_eq!(material.uv_transform, bevy::math::Affine2::IDENTITY);
    }

    #[test]
    fn hype_lights_the_sheet_and_sets_it_moving() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = world(true);
        app.world_mut()
            .run_system_once(spawn_charge)
            .expect("spawn");
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(core::time::Duration::from_millis(100));
        app.world_mut()
            .run_system_once(drive_charge)
            .expect("drive");
        let (grown, material) = sheet(&mut app);
        assert!(grown > 0.3 && grown < 1.0, "eased, not switched: {grown}");
        assert!(material.base_color.to_linear().blue > 0.3);
        assert!(
            material.uv_transform.matrix2.y_axis.y > 3.0,
            "one stretched tile"
        );
        assert!(material.uv_transform.translation.y > 0.0);
        // The effects setting at zero: the player asked for none.
        app.world_mut().resource_mut::<Settings>().fx_intensity = 0.0;
        app.world_mut()
            .run_system_once(drive_charge)
            .expect("drive");
        assert_eq!(sheet(&mut app).1.base_color.to_linear().blue, 0.0);
    }
}
