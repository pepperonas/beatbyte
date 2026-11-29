//! Pictures that need no screen (`BEATBYTE_SHOT_OFFSCREEN`).
//!
//! The screenshot harness reads the window back, and a window gives
//! nothing when the screen is locked, when another window covers it,
//! or when it opened on a display that is not rendering — each of
//! which has cost a session. With this switch every camera draws into
//! one image of a fixed size instead, and the screenshots are taken
//! from that image: the same pixels on every machine, whatever the
//! screen is doing, and no window has to be raised.
//!
//! The window still opens (winit wants one) and stays black. A
//! harness mode only: nothing here runs in a normal start.

use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::Screenshot;

/// Pixels per logical point of the offscreen picture: the Retina
/// panel's, so a picture taken here matches one taken from a window
/// there.
pub const SCALE: f32 = 2.0;

/// The picture's default size in pixels: the 1280x720 window at
/// [`SCALE`].
pub const DEFAULT_SIZE: (u32, u32) = (2560, 1440);

/// The largest side a picture may be asked for.
const MAX_SIDE: u32 = 8192;

/// The image every camera draws into in an offscreen run.
#[derive(Clone)]
pub struct Offscreen(pub Handle<Image>);

/// This process's offscreen image, set once while the app is built.
/// A static, not a resource: the screenshot calls sit in systems
/// that are at Bevy's parameter limit already.
static CURRENT: std::sync::OnceLock<Offscreen> = std::sync::OnceLock::new();

/// This run's offscreen image, if it is an offscreen run.
#[must_use]
pub fn current() -> Option<&'static Offscreen> {
    CURRENT.get()
}

/// The size `BEATBYTE_SHOT_OFFSCREEN` asks for: `1` (or anything
/// that is not a size) is [`DEFAULT_SIZE`], `WxH` is that many
/// pixels. Unset, empty or `0` is no offscreen run. Pure — pinned.
#[must_use]
pub fn parse(value: Option<&str>) -> Option<(u32, u32)> {
    let value = value?.trim();
    if value.is_empty() || value == "0" {
        return None;
    }
    let size = value.split_once(['x', 'X']).and_then(|(w, h)| {
        let (w, h) = (w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?);
        ((2..=MAX_SIDE).contains(&w) && (2..=MAX_SIDE).contains(&h)).then_some((w, h))
    });
    Some(size.unwrap_or(DEFAULT_SIZE))
}

/// The size this run renders offscreen at, if it does.
#[must_use]
pub fn requested() -> Option<(u32, u32)> {
    parse(std::env::var("BEATBYTE_SHOT_OFFSCREEN").ok().as_deref())
}

/// The window an offscreen run opens, in logical points: the size
/// whose picture at [`SCALE`] is the image, so everything laid out
/// against the window lands where it would on screen.
#[must_use]
pub fn window_size((w, h): (u32, u32)) -> (u32, u32) {
    (
        ((w as f32 / SCALE).round() as u32).max(1),
        ((h as f32 / SCALE).round() as u32).max(1),
    )
}

/// Create the image when the run asks for one. Called once while the
/// app is built, before any camera exists.
pub fn prepare(app: &mut App) {
    let Some((w, h)) = requested() else {
        return;
    };
    let image = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    info!("offscreen: every camera draws into a {w}x{h} image");
    // Set once per process; a second app in one process (tests) keeps
    // the first image, which is why tests never call this.
    let _ = CURRENT.set(Offscreen(handle));
}

/// Where a camera that would draw into the window draws in this run.
#[must_use]
pub fn home(offscreen: Option<&Offscreen>) -> RenderTarget {
    match offscreen {
        Some(offscreen) => RenderTarget::Image(ImageRenderTarget {
            handle: offscreen.0.clone(),
            scale_factor: SCALE,
        }),
        None => RenderTarget::Window(bevy::window::WindowRef::Primary),
    }
}

/// Whether `target` is the frame the 2D camera draws into: the
/// window, or this run's offscreen image.
#[must_use]
pub fn is_home(target: &RenderTarget, offscreen: Option<&Offscreen>) -> bool {
    match (target, offscreen) {
        (RenderTarget::Window(_), None) => true,
        (RenderTarget::Image(image), Some(offscreen)) => image.handle == offscreen.0,
        _ => false,
    }
}

/// The screenshot of what the player would see.
#[must_use]
pub fn shot(offscreen: Option<&Offscreen>) -> Screenshot {
    // Built from the cameras' own target, not `Screenshot::image`:
    // the engine matches a screenshot to its cameras by the whole
    // target, scale factor included, and `image` assumes 1.0 — the
    // picture then comes back black.
    Screenshot(home(offscreen))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_reads_a_size_or_takes_the_default() {
        assert_eq!(parse(None), None);
        assert_eq!(parse(Some("")), None);
        assert_eq!(parse(Some("0")), None);
        assert_eq!(parse(Some("1")), Some(DEFAULT_SIZE));
        assert_eq!(parse(Some("yes")), Some(DEFAULT_SIZE));
        assert_eq!(parse(Some("1920x1080")), Some((1920, 1080)));
        assert_eq!(parse(Some(" 3840 X 2160 ")), Some((3840, 2160)));
        // A size nothing could render falls back, it does not crash.
        assert_eq!(parse(Some("0x0")), Some(DEFAULT_SIZE));
        assert_eq!(parse(Some("99999x10")), Some(DEFAULT_SIZE));
    }

    #[test]
    fn the_window_is_the_picture_in_points() {
        assert_eq!(window_size(DEFAULT_SIZE), (1280, 720));
        assert_eq!(window_size((1920, 1080)), (960, 540));
        assert_eq!(window_size((1, 1)), (1, 1));
    }

    #[test]
    fn home_is_the_window_unless_the_run_is_offscreen() {
        let window = RenderTarget::Window(bevy::window::WindowRef::Primary);
        assert!(is_home(&window, None));
        assert!(is_home(&home(None), None));

        let offscreen = Offscreen(Handle::<Image>::default());
        let target = home(Some(&offscreen));
        assert!(is_home(&target, Some(&offscreen)));
        // In an offscreen run the window is nobody's frame, and an
        // image is nobody's frame in a normal one.
        assert!(!is_home(&window, Some(&offscreen)));
        assert!(!is_home(&target, None));
        let RenderTarget::Image(image) = target else {
            panic!("an offscreen run draws into an image");
        };
        assert_eq!(image.scale_factor, SCALE);
    }

    #[test]
    fn a_screenshot_asks_for_exactly_the_cameras_target() {
        let offscreen = Offscreen(Handle::<Image>::default());
        for run in [None, Some(&offscreen)] {
            assert!(is_home(&shot(run).0, run));
            if let (RenderTarget::Image(asked), RenderTarget::Image(drawn)) =
                (shot(run).0, home(run))
            {
                assert!(asked == drawn, "scale factor included");
            }
        }
    }
}
