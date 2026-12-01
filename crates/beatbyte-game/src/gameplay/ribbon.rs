//! A held note's tail: a band of light lying on the board (plan
//! `docs/plans/aaa-look.md`, stage 3).
//!
//! Until 0.20.4 a sustain was two lit cylinders, a lane-coloured rod
//! with a pale rod inside it. A rod on a fretboard reads as a stick
//! glued to the note, and its glow was the lit material's emissive:
//! one flat colour from end to end, held or not. Here the tail is a
//! flat band that only adds light — soft at its edges, two rails and
//! a faint fill between them — and a pale core on top of it. While
//! the note is held, pulses run down that core into the fret, at a
//! speed of their own and with the same spacing on every tail,
//! however long it is and however much of it has been played.
//!
//! Everything here is pure. The band wears the unlit additive
//! textured variant the hit wave and the Hype aura already draw with
//! (position, normal, uv; back faces culled), so the first sustain of
//! a song compiles nothing.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// How many pieces the band is cut into along its length: what the
/// whammy wave bends.
pub const SEGMENTS: u32 = 24;

/// Where across the band (0 its middle, 1 its edge) a rail stands.
pub const RAIL: f32 = 0.7;
/// A rail's width, as a share of the half width.
const RAIL_WIDTH: f32 = 0.16;
/// The fill between the rails, at the middle.
const FILL: f32 = 0.3;

/// How bright a waiting tail is, as a factor on its lane's colour.
pub const REST: f32 = 0.85;
/// How bright a dropped or missed tail is: a grey ghost.
pub const DEAD: f32 = 0.16;

/// The distance from one pulse to the next, in world units.
pub const PULSE_SPACING: f32 = 2.0;
/// How fast the pulses run toward the fret, in world units a second —
/// faster than the notes scroll, or they would seem to stand still on
/// the board.
pub const PULSE_SPEED: f32 = 14.0;
/// What is left of the core's light between two pulses.
const PULSE_FLOOR: f32 = 0.18;

/// The band's brightness at `d` across it (0 the middle, 1 the edge):
/// a faint fill and a rail on either side. Zero at and past the edge,
/// so the strip that carries it has no outline. Pure — pinned.
#[must_use]
pub fn band_profile(d: f32) -> f32 {
    let d = d.abs();
    if d >= 1.0 {
        return 0.0;
    }
    let rail = (-((d - RAIL) / RAIL_WIDTH).powi(2)).exp();
    let fill = FILL * (1.0 - d * d);
    let edge = ((1.0 - d) / 0.2).clamp(0.0, 1.0);
    ((rail + fill) * edge).clamp(0.0, 1.0)
}

/// The core's brightness at `d` across it: one soft line.
#[must_use]
pub fn line_profile(d: f32) -> f32 {
    let d = d.abs();
    if d >= 1.0 {
        return 0.0;
    }
    (1.0 - d * d).powi(2)
}

/// A pulse's brightness at `phase` (0 its head, 1 the head of the
/// next one behind it): bright at the head, thinning out behind, and
/// never dark — a core that blinks reads as a dropped hold. Pure.
#[must_use]
pub fn pulse_profile(phase: f32) -> f32 {
    let phase = phase.rem_euclid(1.0);
    PULSE_FLOOR + (1.0 - PULSE_FLOOR) * (1.0 - phase).powi(3)
}

pub(super) fn image(width: usize, height: usize, alpha: impl Fn(f32, f32) -> f32) -> Image {
    let mut data = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let u = (x as f32 + 0.5) / width as f32;
            let v = (y as f32 + 0.5) / height as f32;
            let a = alpha(u, v).clamp(0.0, 1.0);
            data.extend_from_slice(&[255, 255, 255, (a * 255.0).round() as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The band's texture: white, its cross-section in the alpha (under
/// additive blending the alpha is what scales the colour). The same
/// from end to end.
#[must_use]
pub fn band_texture() -> Image {
    image(64, 4, |u, _| band_profile(2.0 * u - 1.0))
}

/// The resting core's texture: a soft line, the same from end to end.
#[must_use]
pub fn line_texture() -> Image {
    image(16, 4, |u, _| line_profile(2.0 * u - 1.0))
}

/// The held core's texture: the line, with one pulse along its
/// length. It repeats along the tail ([`flow`] says how often).
#[must_use]
pub fn pulse_texture() -> Image {
    let mut image = image(16, 64, |u, v| {
        line_profile(2.0 * u - 1.0) * pulse_profile(v)
    });
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// How the pulse texture lies on a held tail `length` world units
/// long at `seconds` of the song: as a scale and a shift of the
/// strip's v (0 at the fret, 1 at the tail's far end).
///
/// The scale keeps the pulses [`PULSE_SPACING`] apart whatever the
/// length; the shift grows with time, which carries every pulse
/// toward the fret. The shift stays inside one repeat, so a long song
/// costs no precision. Pure — pinned.
#[must_use]
pub fn flow(length: f32, seconds: f64) -> (f32, f32) {
    let repeats = length.max(0.0) / PULSE_SPACING;
    let shift = (seconds * f64::from(PULSE_SPEED) / f64::from(PULSE_SPACING)).rem_euclid(1.0);
    (repeats, shift as f32)
}

/// [`flow`] as the transform a material takes.
#[must_use]
pub fn flow_transform(length: f32, seconds: f64) -> bevy::math::Affine2 {
    let (repeats, shift) = flow(length, seconds);
    bevy::math::Affine2::from_scale_angle_translation(
        Vec2::new(1.0, repeats),
        0.0,
        Vec2::new(0.0, shift),
    )
}

/// How bright a held tail is, as a factor on its colour.
///
/// `pulse` is the song-clocked throb (`stage3d::sustain_pulse`, 1.6
/// to 4.0), `bend` the whammy bar (0 to 1), `gain` the effects
/// setting. With reduced flashing the throb is replaced by its mean:
/// the tail is lit, and steady. Never under [`REST`]: holding a note
/// must not dim it.
#[must_use]
pub fn held_level(pulse: f32, bend: f32, gain: f32, calm: bool) -> f32 {
    let pulse = if calm { 2.8 } else { pulse };
    let lift = 0.42 * (pulse - 1.0).max(0.0) * bend.clamp(0.0, 1.0).mul_add(0.8, 1.0);
    REST + 0.35 + lift * gain.clamp(0.0, 1.0)
}

/// `colour` at `level`, for an unlit additive surface: its brightness
/// in the colour (over 1.0 is what the bloom pass sees), alpha 1.
#[must_use]
pub fn lit(colour: Color, level: f32) -> Color {
    let c = colour.to_linear();
    Color::LinearRgba(LinearRgba {
        red: c.red * level,
        green: c.green * level,
        blue: c.blue * level,
        alpha: 1.0,
    })
}

/// A dropped or missed tail's colour: grey, and faint.
#[must_use]
pub fn dead() -> Color {
    Color::LinearRgba(LinearRgba::new(DEAD, DEAD, DEAD * 1.1, 1.0))
}

/// The strip a tail is drawn on: one unit long, `half_width` to
/// either side, cut into `segments` along its length.
///
/// It is built the way the cylinder it replaces was used: its length
/// along Y (+0.5 is the fret's end), to be turned onto the neck by a
/// quarter turn about X. Its face then points up, which is why it
/// looks down −Z here. `u` runs across it, `v` from the fret's end
/// (0) to the far end (1).
#[must_use]
pub fn strip_mesh(half_width: f32, segments: u32) -> Mesh {
    let segments = segments.max(1);
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for row in 0..=segments {
        let v = row as f32 / segments as f32;
        for (x, u) in [(-half_width, 0.0), (half_width, 1.0)] {
            positions.push([x, 0.5 - v, 0.0]);
            normals.push([0.0, 0.0, -1.0]);
            uvs.push([u, v]);
        }
    }
    for row in 0..segments {
        let (a, b) = (2 * row, 2 * row + 1);
        let (c, d) = (a + 2, b + 2);
        // Seen from −Z (the side the face looks to) +X is on the
        // left, so left-right is b → a and the counter-clockwise
        // order is b, d, a / a, d, c.
        indices.extend([b, d, a, a, d, c]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn the_band_has_two_rails_a_fill_and_no_outline() {
        assert_eq!(band_profile(1.0), 0.0);
        assert_eq!(band_profile(-1.0), 0.0);
        assert_eq!(band_profile(1.4), 0.0);
        let (middle, rail) = (band_profile(0.0), band_profile(RAIL));
        assert!(middle > 0.15, "the band is not hollow");
        assert!(rail > 2.0 * middle, "the rails stand out of the fill");
        assert!((band_profile(-RAIL) - rail).abs() < 1e-6, "both sides");
        // Soft to the edge: no step a strip's border would show as.
        assert!(band_profile(0.98) < 0.1);
    }

    #[test]
    fn a_pulse_leads_with_its_head_and_never_goes_dark() {
        assert!((pulse_profile(0.0) - 1.0).abs() < 1e-6);
        let mut last = pulse_profile(0.0);
        for step in 1..100 {
            let now = pulse_profile(step as f32 / 100.0);
            assert!(now <= last, "it only thins out behind its head");
            assert!(now >= PULSE_FLOOR);
            last = now;
        }
        // It repeats: the next head follows the tail.
        assert!((pulse_profile(1.0) - 1.0).abs() < 1e-6);
        assert!((pulse_profile(2.25) - pulse_profile(0.25)).abs() < 1e-6);
    }

    /// The same spacing on a long tail and on what is left of a
    /// played one, and the pulses run toward the fret.
    #[test]
    fn pulses_keep_their_spacing_and_run_into_the_fret() {
        let (long, _) = flow(4.0 * PULSE_SPACING, 0.0);
        let (short, _) = flow(PULSE_SPACING, 0.0);
        assert!((long - 4.0).abs() < 1e-5);
        assert!((short - 1.0).abs() < 1e-5);
        assert_eq!(flow(-1.0, 0.0).0, 0.0, "nothing left is nothing");

        // A pulse's head is where v * repeats + shift is whole. A
        // little later the shift is larger, so that v is smaller:
        // nearer the fret.
        let dt = 0.01;
        let length = 2.0 * PULSE_SPACING;
        let (repeats, before) = flow(length, 10.0);
        let (_, after) = flow(length, 10.0 + dt);
        let head = |shift: f32| (1.0 - shift) / repeats;
        let moved = (head(before) - head(after)) * length;
        assert!(moved > 0.0, "toward the fret");
        assert!(
            (moved - PULSE_SPEED * dt as f32).abs() < 1e-3,
            "at the pulses' own speed, got {moved}"
        );
        // Faster than the notes scroll.
        let scroll = super::super::stage3d::note_z(-1.0, 420.0);
        assert!(PULSE_SPEED > scroll);
    }

    #[test]
    fn the_shift_stays_inside_one_repeat_an_hour_in() {
        for seconds in [0.0, 12.345, 600.0, 3600.0, 7199.9] {
            let (_, shift) = flow(1.0, seconds);
            assert!((0.0..1.0).contains(&shift), "{seconds}: {shift}");
        }
        let t = flow_transform(2.0 * PULSE_SPACING, 1.0);
        let p = t.transform_point2(Vec2::new(0.25, 0.5));
        assert!((p.x - 0.25).abs() < 1e-6, "across is left alone");
        assert!((p.y - (1.0 + flow(1.0, 1.0).1)).abs() < 1e-5);
    }

    #[test]
    fn holding_lights_the_tail_and_never_dims_it() {
        for step in 0..=24 {
            let pulse = 1.6 + 0.1 * step as f32;
            let level = held_level(pulse, 0.0, 1.0, false);
            assert!(level > REST + 0.3, "held is brighter than waiting");
            assert!(level < 3.0, "and not a white bar");
        }
        assert!(held_level(4.0, 0.0, 1.0, false) > held_level(1.6, 0.0, 1.0, false) + 0.5);
        // The whammy bar adds to it.
        assert!(held_level(3.0, 1.0, 1.0, false) > held_level(3.0, 0.0, 1.0, false) + 0.3);
        // Effects off: lit, and steady.
        assert_eq!(
            held_level(1.6, 0.0, 0.0, false),
            held_level(4.0, 0.0, 0.0, false)
        );
        assert!(held_level(4.0, 0.0, 0.0, false) > REST);
    }

    #[test]
    fn reduced_flashing_holds_the_tail_steady() {
        let a = held_level(1.6, 0.0, 1.0, true);
        let b = held_level(4.0, 0.0, 1.0, true);
        assert_eq!(a, b);
        assert!(a > REST + 0.3, "still plainly held");
    }

    #[test]
    fn a_lit_colour_carries_its_level_in_the_colour() {
        let Color::LinearRgba(c) = lit(Color::srgb(1.0, 0.5, 0.0), 2.0) else {
            panic!("linear, so over 1.0 survives");
        };
        assert!((c.red - 2.0).abs() < 1e-5);
        assert_eq!(c.blue, 0.0);
        assert_eq!(c.alpha, 1.0, "the texture shapes it, not the alpha");
        let Color::LinearRgba(d) = dead() else {
            panic!()
        };
        assert!(d.red < 0.25 && (d.red - d.green).abs() < 1e-6);
    }

    fn floats3(mesh: &Mesh, attribute: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        match mesh.attribute(attribute) {
            Some(VertexAttributeValues::Float32x3(values)) => {
                values.iter().map(|v| Vec3::from_array(*v)).collect()
            }
            _ => panic!("the mesh lacks a three-float attribute"),
        }
    }

    /// Turned onto the neck the way `spawn_notes` turns it, the strip
    /// must face UP: its material culls back faces, and a strip wound
    /// the other way is simply not there.
    #[test]
    fn the_strip_faces_up_once_it_lies_on_the_neck() {
        let mesh = strip_mesh(0.05, SEGMENTS);
        let onto_neck = Quat::from_rotation_x(core::f32::consts::FRAC_PI_2);
        let positions = floats3(&mesh, Mesh::ATTRIBUTE_POSITION);
        let normals = floats3(&mesh, Mesh::ATTRIBUTE_NORMAL);
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("indexed");
        };
        assert_eq!(indices.len() as u32, SEGMENTS * 6);
        for t in indices.chunks(3) {
            let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
            let face = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
            assert!(face.length() > 0.0, "a degenerate triangle");
            assert!((onto_neck * face.normalize()).y > 0.99, "wound face down");
            assert!((onto_neck * normals[a]).y > 0.99);
        }
        // The fret's end is the one toward the camera (+Z).
        let fret_end = onto_neck * Vec3::new(0.0, 0.5, 0.0);
        assert!(fret_end.z > 0.49);
    }

    /// `v` is 0 at the fret's end: the whammy wave and the pulses
    /// both count from there.
    #[test]
    fn the_strip_counts_from_the_fret() {
        let mesh = strip_mesh(0.05, SEGMENTS);
        let positions = floats3(&mesh, Mesh::ATTRIBUTE_POSITION);
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no uvs");
        };
        assert_eq!(positions.len() as u32, (SEGMENTS + 1) * 2);
        for (p, [u, v]) in positions.iter().zip(uvs) {
            assert!((0.5 - p.y - v).abs() < 1e-6);
            assert_eq!(*u, if p.x < 0.0 { 0.0 } else { 1.0 });
            assert_eq!(p.z, 0.0, "flat");
        }
        let mut names: Vec<_> = mesh.attributes().map(|(a, _)| a.name).collect();
        names.sort_unstable();
        assert_eq!(names, ["Vertex_Normal", "Vertex_Position", "Vertex_Uv"]);
    }

    #[test]
    fn only_the_pulse_texture_repeats() {
        assert!(matches!(band_texture().sampler, ImageSampler::Default));
        assert!(matches!(line_texture().sampler, ImageSampler::Default));
        let ImageSampler::Descriptor(sampler) = pulse_texture().sampler else {
            panic!("the pulse texture must repeat along the tail");
        };
        assert!(matches!(sampler.address_mode_v, ImageAddressMode::Repeat));
        assert!(matches!(
            sampler.address_mode_u,
            ImageAddressMode::ClampToEdge
        ));
    }
}
