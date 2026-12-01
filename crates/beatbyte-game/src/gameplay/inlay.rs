//! The board's inlays: small pearl diamonds set into the fretboard,
//! travelling with the song like the fret wires (plan
//! `docs/plans/aaa-look.md`, stage 3).
//!
//! A bare board between two fret wires is a dark plank. A guitar marks
//! its positions, and so does this neck: every second bar carries a
//! pair of diamonds, every eighth a double pair. They lie BETWEEN the
//! lanes — a note is round, coloured, raised and on a lane; an inlay
//! is a flat, pale lozenge in a gap — so nothing here can be taken for
//! something to play.
//!
//! One shared mesh and one shared material; an inlay is moved only
//! while it is on the drawn board.

use beatbyte_core::Lane;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::stage3d::{STAGE_LAYER, Stage3d, lane_x, note_z};
use super::{GameplayScreen, HighwayLayout, PlayerIndex, PlayerSession};
use crate::audio_sys::GameClock;
use crate::config::Settings;

/// Every how many bars the board carries a pair of inlays.
pub const EVERY: usize = 2;
/// Every how many bars the pair is doubled: the octave's marking.
pub const DOUBLE_EVERY: usize = 8;
/// Half an inlay's width across the board, in world units — a third
/// of a gem's radius.
pub const HALF_WIDTH: f32 = 0.06;
/// Half its length along the board.
pub const HALF_LENGTH: f32 = 0.2;
/// How far ahead an inlay comes into being, in world units; it grows
/// to full size over [`GROW`] from there, so nothing pops in at the
/// far end.
pub const APPEAR: f32 = 24.0;
/// The distance it grows over.
pub const GROW: f32 = 4.0;
/// How far behind the strike line it is still drawn.
const BEHIND: f32 = 2.0;
/// How far above the board's top it lies: under everything else on it.
const HEIGHT: f32 = 0.0012;

/// Which bars carry inlays, from a song's beat marks (`time`, whether
/// it starts a bar): every [`EVERY`]th bar, as `(time, doubled)`. A
/// bar is what lies between two consecutive bar starts; the first bar
/// is bar one, so the first inlay sits in the second.
///
/// An inlay lies halfway between the bar's second and third beat: the
/// bar's own middle is a beat, and a fret wire lies there. A bar with
/// fewer than three beats takes three eighths of its length. Pure —
/// pinned.
#[must_use]
pub fn inlay_marks(marks: &[(f64, bool)]) -> Vec<(f64, bool)> {
    let starts: Vec<usize> = marks
        .iter()
        .enumerate()
        .filter(|(_, (_, downbeat))| *downbeat)
        .map(|(index, _)| index)
        .collect();
    starts
        .windows(2)
        .enumerate()
        .filter(|(bar, _)| (bar + 1) % EVERY == 0)
        .map(|(bar, pair)| {
            let (first, next) = (pair[0], pair[1]);
            let time = if next - first >= 3 {
                (marks[first + 1].0 + marks[first + 2].0) / 2.0
            } else {
                marks[first].0 + (marks[next].0 - marks[first].0) * 0.375
            };
            (time, (bar + 1) % DOUBLE_EVERY == 0)
        })
        .collect()
}

/// The gaps between lanes an inlay pair lies in, as the lane on each
/// gap's left: the outer two gaps, and the inner two as well when the
/// marking is doubled. Pure — pinned.
#[must_use]
pub fn gaps(doubled: bool) -> &'static [usize] {
    if doubled { &[0, 1, 2, 3] } else { &[0, 3] }
}

/// An inlay's size at `distance` ahead of the strike line, 0 to 1:
/// nothing beyond [`APPEAR`], full [`GROW`] nearer, and full from
/// there to behind the line. `None` where it is not drawn at all.
/// Pure — pinned.
#[must_use]
pub fn size_at(distance: f32) -> Option<f32> {
    if !(-BEHIND..APPEAR).contains(&distance) {
        return None;
    }
    Some(((APPEAR - distance) / GROW).clamp(0.0, 1.0))
}

/// A lozenge lying flat, facing up: long along the board, pointed at
/// both ends. Position, normal, uv — the neck's vertex layout.
#[must_use]
pub fn diamond_mesh() -> Mesh {
    let positions = vec![
        [0.0, 0.0, -HALF_LENGTH],
        [-HALF_WIDTH, 0.0, 0.0],
        [0.0, 0.0, HALF_LENGTH],
        [HALF_WIDTH, 0.0, 0.0],
    ];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4])
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.5, 0.0], [0.0, 0.5], [0.5, 1.0], [1.0, 0.5]],
    )
    // Counter-clockwise seen from above (+Y toward the eye, +Z down).
    .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

/// Mother-of-pearl, kept quiet: paler than the board and far under a
/// gem. A touch of its own light, because a polished inlay under a
/// dark room's rig is otherwise a black hole in the board — the first
/// cut, metallic and unlit by anything, photographed as two dark dots.
fn pearl() -> StandardMaterial {
    let tone = Color::srgb(0.6, 0.64, 0.68);
    StandardMaterial {
        base_color: tone,
        emissive: tone.to_linear() * 0.22,
        perceptual_roughness: 0.34,
        metallic: 0.1,
        ..default()
    }
}

/// One inlay on a player's board.
#[derive(Component)]
pub struct Inlay {
    /// Song time it lies at.
    pub time_s: f64,
}

/// Set the song's inlays, parked out of sight.
pub fn spawn_inlays(
    mut commands: Commands,
    settings: Res<Settings>,
    layout: Res<HighwayLayout>,
    song: Res<crate::boot::LoadedSong>,
    players: Query<&PlayerIndex, With<PlayerSession>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !super::stage3d::active(&settings) {
        return;
    }
    let marks = inlay_marks(&song.chart.beat_marks());
    let mesh = meshes.add(diamond_mesh());
    let material = materials.add(pearl());
    for index in &players {
        for &(time_s, doubled) in &marks {
            for &gap in gaps(doubled) {
                let (Some(left), Some(right)) = (Lane::from_index(gap), Lane::from_index(gap + 1))
                else {
                    continue;
                };
                let x = (lane_x(&layout, index.0, left) + lane_x(&layout, index.0, right)) / 2.0;
                commands.spawn((
                    GameplayScreen,
                    Stage3d,
                    Inlay { time_s },
                    super::stage3d::on_the_neck(),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_xyz(x, HEIGHT, -900.0),
                    Visibility::Hidden,
                    RenderLayers::layer(STAGE_LAYER),
                ));
            }
        }
    }
}

/// Carry the inlays with the song.
pub fn move_inlays(
    settings: Res<Settings>,
    game_clock: Res<GameClock>,
    time: Res<Time>,
    mut inlays: Query<(&Inlay, &mut Transform, &mut Visibility)>,
) {
    if !super::stage3d::active(&settings) {
        return;
    }
    let Some(now) = game_clock.visual_time(&time, &settings) else {
        return;
    };
    for (inlay, mut transform, mut visibility) in &mut inlays {
        let z = note_z(inlay.time_s - now, settings.scroll_speed);
        let Some(size) = size_at(-z) else {
            // A hidden inlay is not moved: most of a song's are.
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        transform.translation.z = z;
        if transform.scale.x != size {
            transform.scale = Vec3::new(size, 1.0, size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn beats(bars: usize) -> Vec<(f64, bool)> {
        (0..bars * 4)
            .map(|beat| (beat as f64 * 0.5, beat % 4 == 0))
            .collect()
    }

    #[test]
    fn every_second_bar_carries_an_inlay_between_two_of_its_beats() {
        let marks = inlay_marks(&beats(9));
        // Nine bar starts: eight whole bars, four of them marked.
        assert_eq!(marks.len(), 4);
        // Bar two runs from 2.0 to 4.0, its beats at 2.0, 2.5, 3.0, 3.5.
        assert!((marks[0].0 - 2.75).abs() < 1e-9);
        assert!((marks[1].0 - 6.75).abs() < 1e-9);
        // Never on a beat: a fret wire lies on every one of them.
        for (time, _) in &marks {
            for (beat, _) in beats(9) {
                assert!((beat - time).abs() > 0.2, "an inlay under a wire at {time}");
            }
        }
        // A bar of two beats has no second and third: three eighths.
        let short = [
            (0.0, true),
            (1.0, false),
            (2.0, true),
            (3.0, false),
            (4.0, true),
        ];
        let marks = inlay_marks(&short);
        assert_eq!(marks.len(), 1);
        assert!((marks[0].0 - 2.75).abs() < 1e-9);
    }

    #[test]
    fn every_eighth_bar_is_doubled_and_no_other() {
        let marks = inlay_marks(&beats(33));
        let doubled: Vec<usize> = marks
            .iter()
            .enumerate()
            .filter(|(_, (_, doubled))| *doubled)
            .map(|(index, _)| index)
            .collect();
        // Marks are bars 2, 4, 6, 8, …: every fourth mark is bar 8n.
        assert_eq!(doubled, vec![3, 7, 11, 15]);
    }

    #[test]
    fn a_song_without_bars_has_no_inlays() {
        assert!(inlay_marks(&[]).is_empty());
        assert!(inlay_marks(&[(0.0, true)]).is_empty());
        assert!(inlay_marks(&[(0.0, false), (0.5, false)]).is_empty());
    }

    /// Between the lanes, never on one: five lanes have four gaps.
    #[test]
    fn inlays_lie_in_the_gaps_between_lanes() {
        assert_eq!(gaps(false), &[0, 3], "the outer two gaps");
        assert_eq!(gaps(true).len(), 4);
        for &gap in gaps(true) {
            assert!(Lane::from_index(gap).is_some() && Lane::from_index(gap + 1).is_some());
        }
        let layout = HighwayLayout::for_players(1);
        let lanes: Vec<f32> = Lane::ALL
            .iter()
            .map(|lane| lane_x(&layout, 0, *lane))
            .collect();
        let spacing = lanes[1] - lanes[0];
        // Clear of the strings on either side, and far narrower than
        // a gem (0.17 in radius): a mark in the wood, not a note.
        assert!(spacing / 2.0 - HALF_WIDTH > 0.1, "an inlay under a string");
        const { assert!(HALF_WIDTH < 0.17 / 2.0) };
    }

    #[test]
    fn an_inlay_grows_in_at_the_far_end_and_is_whole_where_it_is_read() {
        assert_eq!(size_at(APPEAR), None);
        assert_eq!(size_at(APPEAR + 5.0), None);
        assert_eq!(size_at(-BEHIND - 0.1), None);
        assert_eq!(size_at(APPEAR - GROW), Some(1.0));
        assert_eq!(size_at(0.0), Some(1.0));
        assert_eq!(size_at(-1.0), Some(1.0));
        let half = size_at(APPEAR - GROW / 2.0).expect("growing");
        assert!((half - 0.5).abs() < 1e-5);
        assert!(size_at(APPEAR - 0.01).expect("just born") < 0.01);
    }

    #[test]
    fn the_diamond_faces_up_and_carries_the_necks_vertex_layout() {
        let mesh = diamond_mesh();
        let mut names: Vec<_> = mesh.attributes().map(|(a, _)| a.name).collect();
        names.sort_unstable();
        assert_eq!(names, ["Vertex_Normal", "Vertex_Position", "Vertex_Uv"]);
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("not indexed");
        };
        for triangle in indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(positions[triangle[i] as usize]));
            let face = (b - a).cross(c - a);
            assert!(face.y > 0.0, "a triangle faces the board");
        }
        // Longer than wide: it points along the neck.
        const { assert!(HALF_LENGTH > 2.0 * HALF_WIDTH) };
    }
}
