//! What a landed note leaves behind, layer by layer (plan
//! `docs/plans/aaa-look.md`, stage 3).
//!
//! Until 0.20.3 the hit was a flat disc of the lane's colour with a
//! hard edge, round sparks, and a receptor that jumped and sank back
//! on a straight line. Each of the three reads as a placeholder in a
//! still. Here are the shapes that replace them, all pure:
//!
//! - [`ring_profile`]: the shock wave's cross-section — a soft pool of
//!   light on the board, a bright crest near the edge, nothing past it.
//!   One texture, scaled as the wave runs out.
//! - [`ring_colour`]: the wave leaves the fret white-hot and cools to
//!   the lane's colour, above 1.0 at first so the bloom pass sees it
//!   (an unlit additive surface shows its base colour and nothing
//!   else: the emissive it carried before was never drawn).
//! - [`Spring`]: the receptor is struck, squashes, and rings out past
//!   its rest shape before it settles.
//! - [`streak`]: a spark is a stroke along the way it is flying.
//!
//! Nothing here allocates per frame or writes a material by itself;
//! `stage3d::update_receptors` and `spark3d::drive_sparks` apply it.

use bevy::prelude::*;

/// Where on the wave's radius (0 centre, 1 edge) its crest stands.
pub const CREST: f32 = 0.84;
/// How wide the crest is, as a share of the radius.
const CREST_WIDTH: f32 = 0.09;
/// The pool of light inside the crest, at the centre.
const POOL: f32 = 0.26;

/// The shock wave's brightness at `r` (0 at the fret, 1 at its edge).
/// Zero at and past the edge, so the disc that carries it has no
/// visible outline. Pure — pinned.
#[must_use]
pub fn ring_profile(r: f32) -> f32 {
    if !(0.0..1.0).contains(&r) {
        return 0.0;
    }
    let crest = (-((r - CREST) / CREST_WIDTH).powi(2)).exp();
    // The pool thins toward the crest and is gone at the edge.
    let pool = POOL * (1.0 - r * r);
    // A soft last tenth, whatever the two above add up to.
    let edge = ((1.0 - r) / 0.1).clamp(0.0, 1.0);
    ((crest + pool) * edge).clamp(0.0, 1.0)
}

/// The wave's texture: white, its shape in the alpha (under additive
/// blending the alpha is what scales the colour).
#[must_use]
pub fn ring_texture() -> Image {
    const SIZE: usize = 128;
    let mut data = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let u = (x as f32 + 0.5) / SIZE as f32 - 0.5;
            let v = (y as f32 + 0.5) / SIZE as f32 - 0.5;
            let a = ring_profile((u * u + v * v).sqrt() * 2.0);
            data.extend_from_slice(&[255, 255, 255, (a * 255.0).round() as u8]);
        }
    }
    Image::new(
        bevy::render::render_resource::Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
}

/// How far the wave has run at `life` (1 just struck, 0 spent), as a
/// factor on its mesh. Fast out of the fret, slowing as it dies: a
/// wave that runs at one speed reads as a growing sticker.
#[must_use]
pub fn ring_spread(life: f32) -> f32 {
    let t = 1.0 - life.clamp(0.0, 1.0);
    // Ease-out: three quarters of the way in the first half.
    let eased = 1.0 - (1.0 - t) * (1.0 - t);
    0.45 + 2.3 * eased
}

/// The wave's colour at `life`: white-hot off the fret, the lane's own
/// colour for the rest of the way, fading with the life. `gain` is the
/// player's effect intensity and scales the heat only — the wave
/// itself is what says the note landed, and stays at any setting.
/// Under `calm` (reduced flashing) there is no white and no brightness
/// above the lane's own.
#[must_use]
pub fn ring_colour(lane: Color, life: f32, gain: f32, calm: bool) -> Color {
    let life = life.clamp(0.0, 1.0);
    let lane = lane.to_linear();
    let gain = if calm { 0.0 } else { gain.clamp(0.0, 1.0) };
    // White for the first fifth of the life only.
    let heat = gain * ((life - 0.8) / 0.2).clamp(0.0, 1.0);
    let peak = 1.0 + 1.6 * life * gain;
    let mix = |a: f32| (a + (1.0 - a) * heat) * peak;
    Color::LinearRgba(LinearRgba {
        red: mix(lane.red),
        green: mix(lane.green),
        blue: mix(lane.blue),
        alpha: life.powf(1.4),
    })
}

/// A struck receptor: how far it is squashed (`x`, positive is flat
/// and wide, negative is tall and narrow) and how fast that changes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Spring {
    /// The squash, 0 at rest.
    pub x: f32,
    /// Its rate of change per second.
    pub v: f32,
}

/// The spring's stiffness: about nine swings a second.
const STIFFNESS: f32 = 3200.0;
/// Its damping: under critical, so it rings — two visible swings.
const DAMPING: f32 = 34.0;
/// The speed a full-force strike gives it.
const KICK: f32 = 38.0;
/// The longest step it is integrated over; a longer frame is cut into
/// several, or one stalled frame would throw the receptor off screen.
const MAX_STEP: f32 = 1.0 / 240.0;

impl Spring {
    /// Strike it with `force` (0..1). The squash starts from where the
    /// spring is: a second note on a ringing fret adds to the ring.
    pub fn strike(&mut self, force: f32) {
        self.v = self.v.max(0.0) + KICK * force.clamp(0.0, 1.0);
    }

    /// Advance it by `delta` seconds. Semi-implicit Euler in steps of
    /// at most `MAX_STEP`; at rest it stays exactly at rest.
    pub fn advance(&mut self, delta: f32) {
        if self.x == 0.0 && self.v == 0.0 {
            return;
        }
        let mut left = delta.clamp(0.0, 0.25);
        while left > 0.0 {
            let step = left.min(MAX_STEP);
            self.v += (-STIFFNESS * self.x - DAMPING * self.v) * step;
            self.x += self.v * step;
            left -= step;
        }
        if self.x.abs() < 1e-4 && self.v.abs() < 1e-2 {
            *self = Self::default();
        }
    }

    /// The scale it gives a receptor: `(across, up)`. Volume-ish: what
    /// it loses in height it gains in width, and never turns inside
    /// out however hard it is hit.
    #[must_use]
    pub fn scale(self) -> (f32, f32) {
        let x = self.x.clamp(-0.6, 0.6);
        (1.0 + 0.32 * x, (1.0 - 0.75 * x).max(0.3))
    }
}

/// How much longer than wide a spark at full speed is drawn.
const STREAK: f32 = 5.5;
/// The speed (world units a second) at which it reaches that length.
const STREAK_SPEED: f32 = 2.4;

/// A spark as a stroke: the rotation that lays its long axis (Y) along
/// `velocity` and the scale for a spark of `size`. A spark at rest —
/// the top of its arc — is a ball again. Pure — pinned.
#[must_use]
pub fn streak(velocity: Vec3, size: f32) -> (Quat, Vec3) {
    let speed = velocity.length();
    if speed < 1e-4 {
        return (Quat::IDENTITY, Vec3::splat(size));
    }
    let long = 1.0 + (STREAK - 1.0) * (speed / STREAK_SPEED).min(1.0);
    // Thinner as it gets longer, so a streak is not a bigger spark.
    let thin = 1.0 / long.sqrt();
    (
        Quat::from_rotation_arc(Vec3::Y, velocity / speed),
        Vec3::new(size * thin, size * long, size * thin),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wave_has_a_crest_a_pool_and_no_outline() {
        assert_eq!(ring_profile(1.0), 0.0, "the disc's edge must not show");
        assert_eq!(ring_profile(1.2), 0.0);
        assert!(ring_profile(0.999) < 0.02, "it arrives at the edge softly");
        let (centre, crest) = (ring_profile(0.0), ring_profile(CREST));
        assert!(crest > 0.9, "the crest is the bright part: {crest}");
        assert!(centre > 0.2 && centre < 0.5, "a pool, not a disc: {centre}");
        // Between pool and crest it dips: that dip is what makes it a
        // ring and not the filled circle it replaces.
        let dip = ring_profile(0.55);
        assert!(dip < centre && dip < crest * 0.5, "no dip: {dip}");
        for i in 0..=100 {
            let a = ring_profile(i as f32 / 100.0);
            assert!((0.0..=1.0).contains(&a));
        }
    }

    #[test]
    fn the_wave_runs_out_fast_and_slows() {
        assert!(ring_spread(1.0) < 0.5, "it starts at the fret");
        let half = ring_spread(0.5) - ring_spread(1.0);
        let whole = ring_spread(0.0) - ring_spread(1.0);
        assert!(half > whole * 0.7, "most of the way in the first half");
        let mut last = 0.0;
        for i in 0..=20 {
            let now = ring_spread(1.0 - i as f32 / 20.0);
            assert!(now > last, "it never runs back");
            last = now;
        }
    }

    #[test]
    fn the_wave_leaves_white_hot_and_cools_to_its_lane() {
        let red = Color::srgb(0.9, 0.1, 0.1);
        let lane = red.to_linear();
        let Color::LinearRgba(hot) = ring_colour(red, 1.0, 1.0, false) else {
            panic!("linear");
        };
        assert!(hot.green > 1.5 && hot.blue > 1.5, "white, and above 1");
        let Color::LinearRgba(cool) = ring_colour(red, 0.5, 1.0, false) else {
            panic!("linear");
        };
        // The lane's own hue once it has cooled.
        assert!((cool.green / cool.red - lane.green / lane.red).abs() < 1e-4);
        assert!(cool.alpha < hot.alpha, "it fades as it goes");
        let Color::LinearRgba(spent) = ring_colour(red, 0.0, 1.0, false) else {
            panic!("linear");
        };
        assert_eq!(spent.alpha, 0.0);
        // The player's intensity scales the heat; at zero the wave is
        // still there, in the lane's plain colour.
        let Color::LinearRgba(off) = ring_colour(red, 1.0, 0.0, false) else {
            panic!("linear");
        };
        assert_eq!(off.alpha, 1.0);
        assert!((off.green - lane.green).abs() < 1e-5);
    }

    #[test]
    fn reduced_flashing_has_no_white_and_nothing_over_the_lane() {
        let red = Color::srgb(0.9, 0.1, 0.1);
        let lane = red.to_linear();
        for i in 0..=10 {
            let Color::LinearRgba(c) = ring_colour(red, i as f32 / 10.0, 1.0, true) else {
                panic!("linear");
            };
            assert!((c.red - lane.red).abs() < 1e-5);
            assert!((c.green - lane.green).abs() < 1e-5);
            assert!((c.blue - lane.blue).abs() < 1e-5);
        }
    }

    #[test]
    fn a_struck_receptor_squashes_overshoots_and_settles() {
        let mut spring = Spring::default();
        spring.strike(1.0);
        let (mut deepest, mut tallest) = (0.0f32, 0.0f32);
        for _ in 0..120 {
            spring.advance(1.0 / 120.0);
            deepest = deepest.max(spring.x);
            tallest = tallest.min(spring.x);
        }
        assert!(deepest > 0.3, "it squashes visibly: {deepest}");
        assert!(tallest < -0.08, "it rings past rest: {tallest}");
        assert!(tallest.abs() < deepest, "and each swing is smaller");
        assert_eq!(spring, Spring::default(), "after a second it is still");
    }

    #[test]
    fn the_spring_does_not_depend_on_the_frame_rate() {
        let run = |fps: f32| {
            let mut spring = Spring::default();
            spring.strike(0.8);
            let frames = (0.1 * fps).round() as usize;
            for _ in 0..frames {
                spring.advance(1.0 / fps);
            }
            spring.x
        };
        // 30, 60 and 120 frames a second: the same squash 100 ms in.
        assert!((run(30.0) - run(120.0)).abs() < 0.02);
        assert!((run(60.0) - run(120.0)).abs() < 0.02);
        // And a stalled frame does not throw it anywhere.
        let mut spring = Spring::default();
        spring.strike(1.0);
        spring.advance(5.0);
        assert!(spring.x.abs() < 0.7);
    }

    #[test]
    fn a_spring_at_rest_stays_and_never_turns_a_receptor_inside_out() {
        let mut spring = Spring::default();
        spring.advance(0.016);
        assert_eq!(spring, Spring::default());
        assert_eq!(spring.scale(), (1.0, 1.0));
        for x in [-5.0, -0.6, 0.6, 5.0] {
            let (across, up) = Spring { x, v: 0.0 }.scale();
            assert!(across > 0.5 && up >= 0.3, "{x}: {across} {up}");
        }
        // Flat means wide.
        let (across, up) = Spring { x: 0.4, v: 0.0 }.scale();
        assert!(across > 1.0 && up < 1.0);
    }

    #[test]
    fn a_spark_is_a_stroke_along_its_flight() {
        let velocity = Vec3::new(1.0, 2.0, 0.5);
        let (rotation, scale) = streak(velocity, 0.04);
        let along = rotation * Vec3::Y;
        assert!(along.dot(velocity.normalize()) > 0.999, "it points its way");
        assert!(scale.y > scale.x * 3.0, "long and thin: {scale}");
        assert_eq!(scale.x, scale.z);
        // A slow spark is nearly a ball, a stopped one exactly.
        let (_, slow) = streak(velocity * 0.02, 0.04);
        assert!(slow.y / slow.x < 1.3);
        assert_eq!(
            streak(Vec3::ZERO, 0.04),
            (Quat::IDENTITY, Vec3::splat(0.04))
        );
        // Straight down is a rotation like any other, not a NaN.
        let (down, _) = streak(Vec3::NEG_Y, 0.04);
        assert!(down.is_finite());
    }
}
