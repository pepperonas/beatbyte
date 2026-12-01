//! Light from the room: an environment map of the venue, baked at song
//! load (plan `docs/plans/aaa-look.md`, stage 2).
//!
//! Without one, everything that should mirror the room — the chrome
//! rails, the gems' lacquer, the stacks' grilles — mirrored a flat
//! ambient grey. Here the room is described as a handful of soft
//! lobes of light seen from the middle of the neck: the moving heads
//! on the front truss in their two tones, the backline in the opposite
//! tone, the warm riser, the glow of the LED wall, a faint bounce off
//! the deck. A lobe is a von Mises–Fisher bump, `exp(k (cos θ − 1))`;
//! blurring one by a GGX highlight of roughness `r` is close to
//! another lobe of sharpness `1 / (1/k + 1/k_r)` with the same energy,
//! so every mip of the specular map and the diffuse map are written
//! directly, without a filtering pass. That keeps the GPU out of it:
//! Bevy's own runtime filter needs compute shaders, which the 2015
//! MacBook's driver does not run.
//!
//! Built only with the venue. The cube's faces follow wgpu's
//! convention, and Bevy samples them with the world's z negated
//! (`environment_map.wgsl`), which [`face_dir`] undoes.

use bevy::asset::RenderAssetUsages;
use bevy::light::EnvironmentMapLight;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

use super::rig;
use super::stage3d::complementary;
use crate::theme::Theme;

/// The specular cube's face size. The room is soft: more texels would
/// only describe the same lobes again.
pub const SPECULAR_SIZE: u32 = 64;
/// The diffuse cube's face size.
pub const DIFFUSE_SIZE: u32 = 16;
/// The map's brightness, in cd/m²: what a lobe of radiance 1 is worth.
/// At 260 the first photographs put a red haze over the whole room
/// and the board: a broad room lights everything a little, and a
/// little everywhere is a fog.
pub const INTENSITY: f32 = 120.0;
/// How much of the room's light the diffuse map carries, against the
/// specular. The room is dark and the ambient light already lights
/// it; the map is here for its reflections.
pub const DIFFUSE_SHARE: f32 = 0.12;
/// The sharpness a cosine-weighted (diffuse) convolution blurs to.
const COSINE_SHARPNESS: f32 = 2.0;
/// The sharpest blur a mip can ask for: past it, the blur is nothing.
const MAX_SHARPNESS: f32 = 1.0e4;
/// Where the room is seen from: the middle of the neck, a little up.
const EYE: Vec3 = Vec3::new(0.0, 0.6, -4.0);

/// A soft patch of light in the room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lobe {
    /// Where it lies, seen from the neck (unit length, world space).
    pub dir: Vec3,
    /// Its radiance at its centre, linear RGB.
    pub color: Vec3,
    /// How tight it is: `exp(k (cos θ − 1))`.
    pub sharp: f32,
}

impl Lobe {
    fn toward(at: Vec3, color: Color, radiance: f32, sharp: f32) -> Self {
        let c = color.to_linear();
        Lobe {
            dir: (at - EYE).normalize(),
            color: Vec3::new(c.red, c.green, c.blue) * radiance,
            sharp,
        }
    }
}

/// The room as lobes, in `theme`'s colours. Pure — pinned.
#[must_use]
pub fn room_lobes(theme: &Theme) -> Vec<Lobe> {
    let accent = theme.accent;
    let pale = accent.mix(&Color::WHITE, 0.45);
    let opposite = complementary(accent);
    let mut lobes = Vec::new();
    for index in 0..rig::HEADS {
        let head = rig::fixture(index);
        let tone = if head.tone == 0 { accent } else { pale };
        lobes.push(Lobe::toward(
            Vec3::new(head.x, rig::RIG_Y, rig::RIG_Z),
            tone,
            1.6,
            90.0,
        ));
    }
    for index in 0..rig::RIMS {
        lobes.push(Lobe::toward(
            Vec3::new(rig::rim_x(index), rig::BACKLINE_Y, rig::BACKLINE_Z),
            opposite,
            1.0,
            140.0,
        ));
    }
    // The riser in its key light, and the LED wall behind it.
    let warm = accent.mix(&Color::srgb(1.0, 0.8, 0.6), 0.6);
    lobes.push(Lobe::toward(Vec3::new(0.0, 2.0, -30.0), warm, 0.6, 14.0));
    lobes.push(Lobe::toward(Vec3::new(0.0, 6.0, -39.0), accent, 0.15, 10.0));
    // A faint bounce off the deck.
    let floor = theme.background.mix(&accent, 0.2);
    lobes.push(Lobe {
        dir: Vec3::NEG_Y,
        color: {
            let c = floor.to_linear();
            Vec3::new(c.red, c.green, c.blue) * 0.08
        },
        sharp: 1.5,
    });
    lobes
}

/// The radiance toward `dir` (unit length) after a blur of sharpness
/// `blur` (`f32::INFINITY` for none): each lobe widened, its peak
/// lowered so that its energy stays the same. Pure — pinned.
#[must_use]
pub fn radiance(lobes: &[Lobe], dir: Vec3, blur: f32) -> Vec3 {
    lobes
        .iter()
        .map(|lobe| {
            let k = if blur.is_finite() {
                1.0 / (1.0 / lobe.sharp + 1.0 / blur)
            } else {
                lobe.sharp
            };
            lobe.color * (k / lobe.sharp) * (k * (lobe.dir.dot(dir) - 1.0)).exp()
        })
        .fold(Vec3::ZERO, |sum, c| sum + c)
}

/// How sharp a GGX highlight of perceptual roughness `r` is, as a lobe.
/// Smooth gives no blur at all. Pure — pinned.
#[must_use]
pub fn roughness_sharpness(r: f32) -> f32 {
    let alpha = r * r;
    if alpha <= 0.0 {
        return f32::INFINITY;
    }
    (2.0 / (alpha * alpha)).min(MAX_SHARPNESS)
}

/// The world direction through texel `(u, v)` (each −1..1, `v`
/// downward) of cube face `face`, in wgpu's face order (+X, −X, +Y,
/// −Y, +Z, −Z), as Bevy samples it — with the z negated. Pure — pinned.
#[must_use]
pub fn face_dir(face: usize, u: f32, v: f32) -> Vec3 {
    let texture = match face {
        0 => Vec3::new(1.0, -v, -u),
        1 => Vec3::new(-1.0, -v, u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, -v, 1.0),
        _ => Vec3::new(-u, -v, -1.0),
    };
    Vec3::new(texture.x, texture.y, -texture.z).normalize()
}

/// `x` as an IEEE half float, rounded to nearest. Pure — pinned.
#[must_use]
pub fn half(x: f32) -> u16 {
    let sign = if x.is_sign_negative() { 0x8000u16 } else { 0 };
    let x = x.abs();
    if x.is_nan() {
        return 0x7e00;
    }
    let x = x.min(65504.0);
    if x < 6.103_515_6e-5 {
        // Subnormal: steps of 2^-24.
        return sign | (x / 5.960_464_5e-8).round() as u16;
    }
    let bits = x.to_bits();
    let exponent = ((bits >> 23) & 0xff) as i32 - 127 + 15;
    let mantissa = bits & 0x007f_ffff;
    let mut out = ((exponent as u32) << 10) | (mantissa >> 13);
    if mantissa & 0x1000 != 0 {
        out += 1;
    }
    sign | out.min(0x7bff) as u16
}

/// One cube's texels, face after face and, inside a face, mip after
/// mip (wgpu's layer-major order), as half-float RGBA. `levels` is the
/// mip count; `blur_of(mip)` the blur each mip is drawn with.
fn cube_bytes(
    lobes: &[Lobe],
    size: u32,
    levels: u32,
    gain: f32,
    blur_of: impl Fn(u32) -> f32,
) -> Vec<u8> {
    let mut data = Vec::new();
    for face in 0..6 {
        for mip in 0..levels {
            let side = (size >> mip).max(1);
            let blur = blur_of(mip);
            for y in 0..side {
                for x in 0..side {
                    let u = 2.0 * (x as f32 + 0.5) / side as f32 - 1.0;
                    let v = 2.0 * (y as f32 + 0.5) / side as f32 - 1.0;
                    let light = radiance(lobes, face_dir(face, u, v), blur) * gain;
                    for channel in [light.x, light.y, light.z, 1.0] {
                        data.extend_from_slice(&half(channel).to_le_bytes());
                    }
                }
            }
        }
    }
    data
}

/// A cube image of `size` with `levels` mips holding `data`.
fn cube_image(size: u32, levels: u32, data: Vec<u8>) -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        &[0; 8],
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        mip_level_count: Some(levels),
        ..default()
    });
    image
}

/// The two cubes of `theme`'s room: the diffuse map and the specular
/// map, mip `m` of `n` drawn at perceptual roughness `m / (n − 1)` —
/// the level Bevy reads for that roughness.
#[must_use]
pub fn room_cubes(theme: &Theme) -> (Image, Image) {
    let lobes = room_lobes(theme);
    let diffuse = cube_image(
        DIFFUSE_SIZE,
        1,
        cube_bytes(&lobes, DIFFUSE_SIZE, 1, DIFFUSE_SHARE, |_| COSINE_SHARPNESS),
    );
    let levels = SPECULAR_SIZE.ilog2() + 1;
    let specular = cube_image(
        SPECULAR_SIZE,
        levels,
        cube_bytes(&lobes, SPECULAR_SIZE, levels, 1.0, |mip| {
            roughness_sharpness(mip as f32 / (levels - 1) as f32)
        }),
    );
    (diffuse, specular)
}

/// The environment light a camera in `theme`'s room wears.
pub fn room_light(theme: &Theme, images: &mut Assets<Image>) -> EnvironmentMapLight {
    let (diffuse, specular) = room_cubes(theme);
    EnvironmentMapLight {
        diffuse_map: images.add(diffuse),
        specular_map: images.add(specular),
        intensity: INTENSITY,
        rotation: Quat::IDENTITY,
        affects_lightmapped_mesh_diffuse: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_are_the_ieee_ones() {
        assert_eq!(half(0.0), 0x0000);
        assert_eq!(half(1.0), 0x3c00);
        assert_eq!(half(0.5), 0x3800);
        assert_eq!(half(2.0), 0x4000);
        assert_eq!(half(-1.0), 0xbc00);
        assert_eq!(half(65504.0), 0x7bff);
        assert_eq!(half(1.0e9), 0x7bff, "clamped, never infinity");
        assert_eq!(half(5.960_464_5e-8), 0x0001, "the smallest subnormal");
        // 1 + 2^-10 is the next half after one.
        assert_eq!(half(1.0 + 1.0 / 1024.0), 0x3c01);
    }

    #[test]
    fn the_faces_point_where_bevy_samples_them() {
        // Face +Y is up, and the z flip puts face +Z IN FRONT of the
        // camera (world −z, into the room) and −Z behind it.
        assert!((face_dir(2, 0.0, 0.0) - Vec3::Y).length() < 1e-6);
        assert!((face_dir(3, 0.0, 0.0) - Vec3::NEG_Y).length() < 1e-6);
        assert!((face_dir(4, 0.0, 0.0) - Vec3::NEG_Z).length() < 1e-6);
        assert!((face_dir(5, 0.0, 0.0) - Vec3::Z).length() < 1e-6);
        assert!((face_dir(0, 0.0, 0.0) - Vec3::X).length() < 1e-6);
        // Every texel's direction has unit length, and neighbouring
        // faces meet: the +Y face's front edge is the +Z face's top.
        for face in 0..6 {
            let d = face_dir(face, 0.3, -0.7);
            assert!((d.length() - 1.0).abs() < 1e-5);
        }
        let top_front = face_dir(2, 0.0, 1.0);
        let front_top = face_dir(4, 0.0, -1.0);
        assert!(
            (top_front - front_top).length() < 1e-5,
            "{top_front} vs {front_top}"
        );
    }

    #[test]
    fn a_blur_widens_a_lobe_and_keeps_its_light() {
        let lobe = Lobe {
            dir: Vec3::Y,
            color: Vec3::ONE,
            sharp: 90.0,
        };
        let sharp = radiance(&[lobe], Vec3::Y, f32::INFINITY);
        assert!(
            (sharp - Vec3::ONE).length() < 1e-6,
            "the centre is its colour"
        );
        let soft = radiance(&[lobe], Vec3::Y, 10.0);
        assert!(soft.x < sharp.x, "a blurred peak is lower");
        let aside = Vec3::new(0.5, 1.0, 0.0).normalize();
        assert!(radiance(&[lobe], aside, 10.0).x > radiance(&[lobe], aside, f32::INFINITY).x);
        // Energy: the integral over the sphere stays (within a few %).
        let total = |blur: f32| {
            let mut sum = 0.0;
            for face in 0..6 {
                for y in 0..48 {
                    for x in 0..48 {
                        let (u, v) = (
                            2.0 * (x as f32 + 0.5) / 48.0 - 1.0,
                            2.0 * (y as f32 + 0.5) / 48.0 - 1.0,
                        );
                        // A texel's solid angle on the unit cube.
                        let w = 1.0 / (1.0 + u * u + v * v).powf(1.5);
                        sum += radiance(&[lobe], face_dir(face, u, v), blur).x * w;
                    }
                }
            }
            sum
        };
        let (a, b) = (total(f32::INFINITY), total(8.0));
        assert!((a - b).abs() / a < 0.08, "energy {a} vs {b}");
    }

    #[test]
    fn smooth_is_sharp_and_rough_is_soft() {
        assert!(roughness_sharpness(0.0).is_infinite());
        assert!(roughness_sharpness(0.3) > roughness_sharpness(0.6));
        assert!(roughness_sharpness(1.0) <= 2.0 + 1e-6);
        assert!(roughness_sharpness(0.05) <= MAX_SHARPNESS);
    }

    #[test]
    fn the_rig_hangs_above_and_ahead() {
        let theme = crate::theme::ActiveTheme::default().0;
        let lobes = room_lobes(&theme);
        let rig = &lobes[..rig::HEADS + rig::RIMS];
        for lobe in rig {
            assert!(
                lobe.dir.y > 0.0 && lobe.dir.z < 0.0,
                "a lamp at {}",
                lobe.dir
            );
        }
    }

    #[test]
    fn the_cubes_have_the_shape_bevy_reads() {
        let theme = crate::theme::ActiveTheme::default().0;
        let (diffuse, specular) = room_cubes(&theme);
        let levels = SPECULAR_SIZE.ilog2() + 1;
        assert_eq!(specular.texture_descriptor.mip_level_count, levels);
        assert_eq!(
            specular.texture_descriptor.format,
            TextureFormat::Rgba16Float
        );
        let texels: u32 = (0..levels).map(|m| (SPECULAR_SIZE >> m).pow(2)).sum();
        assert_eq!(
            specular.data.as_ref().expect("data").len(),
            (6 * texels * 8) as usize
        );
        assert_eq!(
            diffuse.data.as_ref().expect("data").len(),
            (6 * DIFFUSE_SIZE * DIFFUSE_SIZE * 8) as usize
        );
        for cube in [&diffuse, &specular] {
            assert_eq!(cube.texture_descriptor.size.depth_or_array_layers, 6);
            assert_eq!(
                cube.texture_view_descriptor
                    .as_ref()
                    .and_then(|v| v.dimension),
                Some(TextureViewDimension::Cube)
            );
        }
    }

    /// A half float's value: the inverse of [`half`] for what it writes.
    fn from_half(bits: u16) -> f32 {
        let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
        let exponent = i32::from((bits >> 10) & 0x1f);
        let mantissa = f32::from(bits & 0x3ff);
        sign * if exponent == 0 {
            mantissa * 5.960_464_5e-8
        } else {
            (1.0 + mantissa / 1024.0) * 2f32.powi(exponent - 15)
        }
    }

    /// Mip 0 of `face`: every texel's red radiance and its direction.
    fn face_texels(cube: &Image, size: u32, levels: u32, face: usize) -> Vec<(f32, Vec3)> {
        let data = cube.data.as_ref().expect("data");
        let per_face: u32 = (0..levels).map(|m| (size >> m).pow(2)).sum();
        let start = face * (per_face as usize) * 8;
        (0..(size * size) as usize)
            .map(|texel| {
                let at = start + texel * 8;
                let red = from_half(u16::from_le_bytes([data[at], data[at + 1]]));
                let (x, y) = (texel as u32 % size, texel as u32 / size);
                let u = 2.0 * (x as f32 + 0.5) / size as f32 - 1.0;
                let v = 2.0 * (y as f32 + 0.5) / size as f32 - 1.0;
                (red, face_dir(face, u, v))
            })
            .collect()
    }

    #[test]
    fn half_floats_read_back() {
        for x in [0.0, 1.0, 0.5, 0.1, 3.25, 1.0e-6, 600.0] {
            let back = from_half(half(x));
            assert!(
                (back - x).abs() <= x * 1.0e-3 + 1.0e-7,
                "{x} came back as {back}"
            );
        }
    }

    /// What the room is for: the rig hangs above and ahead, so that is
    /// where the brightest light of the map is, and the room ahead is
    /// brighter than the room behind the player. (A first version
    /// summed the half floats' BIT PATTERNS, which rewards a dim, even
    /// face over one with a few bright lamps, and failed the moment
    /// the room was tuned.)
    #[test]
    fn the_brightest_light_is_the_rig_above_and_ahead() {
        let theme = crate::theme::ActiveTheme::default().0;
        let (_, specular) = room_cubes(&theme);
        let levels = SPECULAR_SIZE.ilog2() + 1;
        let texels: Vec<(f32, Vec3)> = (0..6)
            .flat_map(|face| face_texels(&specular, SPECULAR_SIZE, levels, face))
            .collect();
        let (peak, at) =
            texels.iter().copied().fold(
                (0.0f32, Vec3::ZERO),
                |best, t| if t.0 > best.0 { t } else { best },
            );
        assert!(peak > 0.5, "no lamp in the room: {peak}");
        assert!(at.y > 0.0 && at.z < 0.0, "the brightest light is at {at}");
        let sum = |face| -> f32 {
            face_texels(&specular, SPECULAR_SIZE, levels, face)
                .iter()
                .map(|t| t.0)
                .sum()
        };
        assert!(sum(4) > sum(5), "ahead {} behind {}", sum(4), sum(5));
    }
}
