//! The picture's grade: what the stage camera's image looks like
//! after the light has been computed (plan `docs/plans/aaa-look.md`,
//! stage 1).
//!
//! Two parts. The **grade** is the engine's colour grading on the
//! stage camera — deeper shadows, more contrast in the middle, a
//! little more colour — and costs nothing: it runs inside the
//! tonemapping step that is there anyway. The **vignette** is one
//! sprite on the 2D camera, under the HUD: a soft dark frame that
//! pulls the eye to the neck and lets the room's edges fall away.
//!
//! The HUD is not graded. It is drawn by the 2D camera and keeps the
//! palette's colours exactly.
//!
//! Neither exists under GRAPHICS: MINIMAL.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};

use crate::config::Settings;
use crate::states::AppState;

/// The numbers the grade is made of. Each has one job, and the
/// defaults are the shipped look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Contrast of the midtones (1 = untouched).
    pub contrast: f32,
    /// Gamma of the shadows. The engine raises to `1 / gamma`: BELOW 1
    /// sinks them, above 1 lifts them. Two cuts mark the edges — 1.18
    /// turned the room to grey haze, 0.85 let the stacks and the floor
    /// drown in black (the player: too dark). The room has to stay
    /// readable; the contrast does the deepening.
    pub shadow_gamma: f32,
    /// Gain of the highlights: lets lamps and gems reach the bloom.
    pub highlight_gain: f32,
    /// Saturation after tonemapping.
    pub saturation: f32,
    /// How dark the vignette is in the frame's corners (0..1).
    pub vignette: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            contrast: 1.12,
            shadow_gamma: 1.08,
            highlight_gain: 1.08,
            saturation: 1.15,
            vignette: 0.35,
        }
    }
}

impl Look {
    /// The shipped look with the overrides of `BEATBYTE_LOOK` applied
    /// (`contrast=1.2,vignette=0.4`): a tuning switch, so a value can
    /// be judged in a picture without a rebuild. Unknown keys and
    /// unreadable numbers change nothing.
    #[must_use]
    pub fn tuned(overrides: Option<&str>) -> Self {
        let mut look = Self::default();
        for pair in overrides.unwrap_or_default().split(',') {
            let Some((key, value)) = pair.split_once('=') else {
                continue;
            };
            let Ok(value) = value.trim().parse::<f32>() else {
                continue;
            };
            if !value.is_finite() {
                continue;
            }
            match key.trim() {
                "contrast" => look.contrast = value.clamp(0.5, 2.0),
                "shadow_gamma" => look.shadow_gamma = value.clamp(0.5, 2.0),
                "highlight_gain" => look.highlight_gain = value.clamp(0.5, 2.0),
                "saturation" => look.saturation = value.clamp(0.0, 2.0),
                "vignette" => look.vignette = value.clamp(0.0, 1.0),
                _ => {}
            }
        }
        look
    }

    /// This run's look.
    #[must_use]
    pub fn current() -> Self {
        Self::tuned(std::env::var("BEATBYTE_LOOK").ok().as_deref())
    }

    /// The colour grading the stage camera wears.
    #[must_use]
    pub fn grading(self) -> ColorGrading {
        ColorGrading {
            global: ColorGradingGlobal {
                post_saturation: self.saturation,
                ..default()
            },
            shadows: ColorGradingSection {
                gamma: self.shadow_gamma,
                ..default()
            },
            midtones: ColorGradingSection {
                contrast: self.contrast,
                ..default()
            },
            highlights: ColorGradingSection {
                gain: self.highlight_gain,
                ..default()
            },
        }
    }
}

/// Where the vignette starts, as a share of the way from the frame's
/// centre to its corner. Inside this the picture is untouched — and
/// the whole neck lies inside it.
pub const VIGNETTE_START: f32 = 0.55;

/// The vignette's darkness at `r`, the distance from the centre as a
/// share of the way to the corner: nothing until [`VIGNETTE_START`],
/// then a smooth rise to `depth` in the corner. Pure — pinned.
#[must_use]
pub fn vignette_alpha(r: f32, depth: f32) -> f32 {
    let t = ((r - VIGNETTE_START) / (1.0 - VIGNETTE_START)).clamp(0.0, 1.0);
    depth * t * t * (3.0 - 2.0 * t)
}

/// Side of the vignette's texture. Small: it is a smooth ramp and is
/// stretched across the frame with a linear filter.
const VIGNETTE_TEXELS: u32 = 128;

/// The vignette as an image: black, with [`vignette_alpha`] as its
/// alpha.
fn vignette_image(depth: f32) -> Image {
    let n = VIGNETTE_TEXELS;
    let mut data = Vec::with_capacity((n * n * 4) as usize);
    let half = n as f32 / 2.0;
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5 - half) / half;
            let dy = (y as f32 + 0.5 - half) / half;
            // The corner is at distance sqrt(2) in these units.
            let r = (dx * dx + dy * dy).sqrt() / std::f32::consts::SQRT_2;
            let alpha = (vignette_alpha(r, depth) * 255.0).round() as u8;
            data.extend_from_slice(&[0, 0, 0, alpha]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: n,
            height: n,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

/// The vignette's sprite.
#[derive(Component)]
pub struct Vignette;

/// Depth of the vignette's sprite in the 2D world: in front of the
/// scaled stage's sprite (−999), behind everything else the 2D camera
/// draws. The HUD is UI and lies over all sprites anyway.
const VIGNETTE_Z: f32 = -998.0;

/// Wire the vignette into the app. (The grade itself is put on the
/// stage camera where that camera is spawned.)
pub struct GradePlugin;

impl Plugin for GradePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Gameplay), spawn_vignette)
            .add_systems(
                PostUpdate,
                fit_vignette.run_if(in_state(AppState::Gameplay)),
            );
    }
}

fn spawn_vignette(
    mut commands: Commands,
    settings: Res<Settings>,
    mut images: ResMut<Assets<Image>>,
) {
    let look = Look::current();
    if !super::stage3d::venue(&settings) || look.vignette <= 0.0 {
        return;
    }
    commands.spawn((
        super::GameplayScreen,
        Vignette,
        Sprite {
            image: images.add(vignette_image(look.vignette)),
            custom_size: Some(Vec2::new(1280.0, 720.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, VIGNETTE_Z),
        RenderLayers::layer(0),
    ));
}

/// Keep the vignette on exactly what the 2D camera shows, so its
/// corners are the window's corners at every window shape. Writes
/// only when the view changed.
fn fit_vignette(
    view: Query<&Projection, With<Camera2d>>,
    mut sprites: Query<(&mut Sprite, &mut Transform), With<Vignette>>,
) {
    let Some(area) = view.iter().find_map(|projection| match projection {
        Projection::Orthographic(ortho) => Some(ortho.area),
        _ => None,
    }) else {
        return;
    };
    for (mut sprite, mut transform) in &mut sprites {
        if sprite.custom_size != Some(area.size()) {
            sprite.custom_size = Some(area.size());
        }
        let place = area.center().extend(VIGNETTE_Z);
        if transform.translation != place {
            transform.translation = place;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vignette_leaves_the_middle_alone_and_peaks_in_the_corner() {
        for depth in [0.2, 0.55, 1.0] {
            assert_eq!(vignette_alpha(0.0, depth), 0.0);
            assert_eq!(vignette_alpha(VIGNETTE_START, depth), 0.0);
            assert!((vignette_alpha(1.0, depth) - depth).abs() < 1e-6);
            assert!((vignette_alpha(3.0, depth) - depth).abs() < 1e-6);
            let mut last = 0.0;
            for step in 0..=100 {
                let alpha = vignette_alpha(step as f32 / 100.0, depth);
                assert!(alpha >= last, "the vignette only ever darkens outward");
                last = alpha;
            }
        }
    }

    /// The neck's lowest corner is the widest point of anything a
    /// player has to read. On the 1280x720 frame the receptor row ends
    /// about 215 points from the middle and 190 below it.
    #[test]
    fn the_receptors_lie_inside_the_untouched_middle() {
        let corner = (640.0f32 * 640.0 + 360.0 * 360.0).sqrt();
        let receptor = (215.0f32 * 215.0 + 190.0 * 190.0).sqrt();
        assert_eq!(
            vignette_alpha(receptor / corner, 1.0),
            0.0,
            "the vignette reaches the receptor row"
        );
    }

    #[test]
    fn the_vignette_image_is_black_with_a_clear_middle() {
        let image = vignette_image(0.5);
        let data = image.data.as_ref().expect("the image carries its pixels");
        let n = VIGNETTE_TEXELS as usize;
        let at = |x: usize, y: usize| &data[(y * n + x) * 4..(y * n + x) * 4 + 4];
        assert_eq!(at(n / 2, n / 2), &[0, 0, 0, 0]);
        let corner = at(0, 0);
        assert_eq!(&corner[..3], &[0, 0, 0]);
        assert!(
            (120..=128).contains(&corner[3]),
            "corner alpha {}",
            corner[3]
        );
        // Symmetric: the four corners agree.
        assert_eq!(at(0, 0), at(n - 1, n - 1));
        assert_eq!(at(0, n - 1), at(n - 1, 0));
    }

    #[test]
    fn the_tuning_switch_changes_only_what_it_names() {
        assert_eq!(Look::tuned(None), Look::default());
        assert_eq!(Look::tuned(Some("")), Look::default());
        assert_eq!(
            Look::tuned(Some("nonsense,contrast=abc,x=1")),
            Look::default()
        );
        let look = Look::tuned(Some("contrast=1.3, vignette = 0.2"));
        assert_eq!(look.contrast, 1.3);
        assert_eq!(look.vignette, 0.2);
        assert_eq!(look.saturation, Look::default().saturation);
        // Out of range is clamped, never taken as it stands.
        assert_eq!(Look::tuned(Some("vignette=7")).vignette, 1.0);
        assert_eq!(Look::tuned(Some("contrast=NaN")), Look::default());
    }

    /// Both edges were shipped once: a shadow gamma of 1.18 was grey
    /// haze, 0.85 a room drowned in black. The shipped look stays
    /// between them, and its corners stay readable.
    #[test]
    fn the_shipped_look_keeps_the_room_readable_and_never_flattens() {
        let look = Look::default();
        assert!(
            (0.95..=1.1).contains(&look.shadow_gamma),
            "shadow gamma {} leaves the readable band",
            look.shadow_gamma
        );
        assert!(look.contrast > 1.0);
        assert!(look.saturation >= 1.0);
        assert!(look.highlight_gain >= 1.0);
        assert!(look.vignette <= 0.45, "the corners hold the PA stacks");
        // The direction, which was wrong once: over 1 brightens.
        assert!(0.1f32.powf(1.0 / 1.18) > 0.1);
        assert!(0.1f32.powf(1.0 / 0.85) < 0.1);
    }

    #[test]
    fn the_grade_puts_each_number_in_its_own_place() {
        let look = Look::default();
        let grading = look.grading();
        assert_eq!(grading.global.post_saturation, look.saturation);
        assert_eq!(grading.shadows.gamma, look.shadow_gamma);
        assert_eq!(grading.midtones.contrast, look.contrast);
        assert_eq!(grading.highlights.gain, look.highlight_gain);
        // Nothing else moves: exposure and white balance stay the
        // light's business.
        assert_eq!(grading.global.exposure, 0.0);
        assert_eq!(grading.global.temperature, 0.0);
        assert_eq!(grading.shadows.contrast, 1.0);
        assert_eq!(grading.highlights.gamma, 1.0);
    }
}
