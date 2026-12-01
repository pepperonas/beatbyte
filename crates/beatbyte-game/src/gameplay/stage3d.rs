//! The solid 3D stage: a lit highway with real geometry.
//!
//! This is a third view alongside the flat and depth ones rather than
//! a replacement, for the same reason the depth view was: judgment is
//! input-stamp driven and must not change when the presentation does.
//! A run in 3D has to score exactly what the same run scores in 2D,
//! and keeping all three alive is what makes that testable.
//!
//! Geometry conventions, once, so nothing downstream has to guess:
//!
//! - **+X** is right across the neck, **+Y** is up out of the
//!   highway, **−Z** runs away from the player toward the horizon.
//! - The hit line is `z = 0`. A note `t` seconds in the future sits at
//!   `z = -t * scroll_speed * WORLD_PER_PIXEL`, so the existing
//!   scroll-speed setting keeps meaning what it meant.
//! - One world unit is [`WORLD_PER_PIXEL`] of the 2D layout, so lane
//!   spacing, receptor sizes and scroll speed all carry over instead
//!   of being re-tuned by eye.

use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;

use beatbyte_core::Lane;

use super::{GameplayScreen, HighwayLayout, PlayerIndex, PlayerSession};
use crate::audio_sys::GameClock;
use crate::config::Settings;
use crate::palette;
use crate::states::AppState;

/// How deep an off-beat line is drawn, against the downbeat's full
/// depth. Thinner rather than absent: the beat should be felt, the bar
/// should be read.
const OFFBEAT_DEPTH: f32 = 0.55;

/// How bright an off-beat line is, against the downbeat's full
/// strength. Four equally loud lines per bar is a ladder, not a ruling.
const OFFBEAT_WEIGHT: f32 = 0.5;

/// World units per pixel of the 2D layout.
///
/// The 2D stage is laid out in a 1280x720 pixel space; dividing by
/// 220 puts a five-lane neck at roughly 2.2 units wide, which is a
/// comfortable size for a perspective camera with a 45° field of
/// view and keeps the numbers readable while tuning.
pub const WORLD_PER_PIXEL: f32 = 1.0 / 220.0;

/// World units per pixel ALONG THE NECK.
///
/// Deliberately not [`WORLD_PER_PIXEL`]: the two axes answer
/// different questions. Across the neck, the scale sets how wide five
/// lanes look. Along it, the scale sets how long a note is on screen
/// before it must be played, and that has to match the 2D views or
/// the game feels like a different game. Sharing one scale made notes
/// take 13.7 s to cross a highway they should cross in
/// [`super::SPAWN_LOOKAHEAD_S`] — they crawled.
///
/// Chosen so that a note covers the highway's full length in exactly the
/// spawn lookahead at the default scroll speed.
pub const Z_PER_PIXEL: f32 = HIGHWAY_LENGTH / (2.6 * 420.0);

/// The two scales answer different questions and must stay separate.
/// A compile-time check rather than a test, because collapsing them
/// again should not build at all — the last time they were shared,
/// notes crawled and it took a screenshot to notice.
const _: () = assert!(Z_PER_PIXEL > WORLD_PER_PIXEL * 3.0);

/// How far ahead the highway is drawn, in world units.
const HIGHWAY_LENGTH: f32 = 26.0;

/// How far behind the hit line the highway continues, so the near
/// edge is never visible as a cut-off.
const HIGHWAY_BEHIND: f32 = 2.5;

/// Where the instrument neck's fog begins and ends, in camera
/// distance. The camera is ~6 from the strike line and ~31 from the
/// far end; the back wall is ~45.
///
/// The end was 52 until the backline went in: the band (~35 away)
/// stood 58 % into the fog and read as haze in front of the amps.
/// At 60 it is under half, the neck's end still about half.
const FOG_START: f32 = 12.0;
const FOG_END: f32 = 60.0;

/// How much sheen the stage deck's paint has: the strength of its
/// clearcoat layer.
///
/// Since the deck became black-painted panels (2026-09-26) the coat
/// is a satin finish, not varnish: enough that a light pool reads as
/// light on a floor, far short of the old sealed wood (0.32) — a
/// glossy black floor reads as a wet one.
pub const DECK_CLEARCOAT: f32 = 0.18;
/// How broad the lacquer's reflections are. The finish now spreads light
/// farther than the wood's own roughness (0.30 on a board flat), keeping
/// both material layers visible without a hard stripe along each board.
///
/// It was 0.12, and that was too tight to live with. The venue's two
/// coloured washes are 1.5-million-lumen POINT lights, and a lacquer
/// that sharp turns a point light into a point reflection: two hard
/// white blobs burned into the deck either side of the highway,
/// exactly where the eye is trying to play. Reported ("diese
/// lichtkegel stören"), and it was mine — before the clearcoat the
/// deck was too matte to show them. Spread over four times the
/// solid angle they are a sheen down the boards instead, which is
/// what a sealed floor actually looks like from the third row.
pub const DECK_CLEARCOAT_ROUGHNESS: f32 = 0.46;

/// The deck's base colour: neutral, so the panels' own texture sets
/// the albedo and the stage lights set the colour. Never derived from
/// the theme — that tint is what made the old deck read as stripes.
pub const DECK_BASE: Color = Color::srgb(0.9, 0.9, 0.92);
/// The edge of one deck texture tile, metres (see `surfaces::DECK_TILE`).
pub const DECK_TILE_METRES: f32 = 4.0;
/// The height of the deck's top surface (the riser is 0.9 tall,
/// centred at −0.75).
pub const STAGE_DECK_TOP: f32 = -0.30;

/// Where the floor's side fills hang, per side.
///
/// The horizontal boundary was the last thing left of the "der Boden
/// bedeckt nicht die gesamte Fläche" report, and it cannot be solved
/// by making the deck wider: its edge runs the length of the stage,
/// and to push that line out of frame at the deck's FAR end would
/// take a deck 72 units across. The magenta test had already shown
/// there is no hole out there — the floor is present and unlit, and
/// an unlit floor beside a lit deck reads as an edge into nothing.
///
/// So the concrete gets light. Outboard of the deck (now ±10), low
/// enough to graze rather than to wash, and near-to-mid depth, which
/// is where the outboard floor actually fills the picture.
#[must_use]
pub fn side_fill_position(side: f32) -> Vec3 {
    Vec3::new(side.signum() * 20.0, 3.2, -7.0)
}

/// Where the deck's back-corner fills hang, per side.
///
/// Outboard of the barriers (x 2.9) and of the deck's own edge
/// (6.5), upstage near the riser, and LOW — the job is to graze the
/// boards at the back, not to wash the crowd from the side.
#[must_use]
pub fn back_fill_position(side: f32) -> Vec3 {
    Vec3::new(side.signum() * 7.6, 2.6, -24.0)
}

/// Radius of a note's coloured face, in world units. Large relative
/// to the lane spacing, as in the games this borrows from — a gem
/// nearly fills its lane, which is what makes a chord read as one
/// shape rather than three dots.
pub const GEM_RADIUS: f32 = 0.17;

/// Render layer for the 3D stage. The HUD camera renders layer 0 and
/// the stage camera renders this one, so neither draws the other's
/// entities — without it the 2D backdrop appears inside the 3D scene.
pub const STAGE_LAYER: usize = 1;

/// Marker for everything belonging to the 3D stage.
#[derive(Component)]
pub struct Stage3d;

/// A note rendered as 3D geometry.
#[derive(Component)]
pub struct Note3d {
    /// Which player's highway this belongs to.
    pub player: usize,
    /// Index into the track's events.
    pub event_index: usize,
    /// Lane, which fixes the x position.
    pub lane: Lane,
}

/// A bar line across the neck, scrolling with the song.
///
/// The fretboard's cross-bars are not decoration: they are the only
/// thing that tells a player how far away a note is in BEATS rather
/// than in pixels, which is what makes a gap readable at speed.
#[derive(Component)]
pub struct FretBar {
    /// Song time this bar sits on.
    pub time_s: f64,
    /// Whether this is the first beat of a bar.
    ///
    /// Every beat gets a line, because a neck ruled only once per bar
    /// gives the eye nothing to keep time against - it reads as a road.
    /// The downbeat is drawn wider and brighter so the bar structure
    /// still stands out of the ruling rather than being lost in it.
    pub downbeat: bool,
}

/// The disc inside a receptor ring.
///
/// The ring alone is too thin to read as "pressed" — the 2D stage
/// learned the same lesson: a button that FILLS is unmistakable,
/// a button that merely glows is haze.
#[derive(Component)]
pub struct ReceptorFill {
    /// Owning player.
    pub player: usize,
    /// Which fret.
    pub lane: Lane,
}

/// Per-fret heat for this frame — how hard the fret is pressed, how
/// recently a note landed on it, and whether a sustain holds it —
/// as `update_receptors` computed it. Published so the round style's
/// flame ([`super::flame`]) reads the same numbers the ring, the fill
/// and the burst do, instead of computing its own. Cleared and
/// refilled in place every frame: the capacity is kept, nothing is
/// allocated after the first.
#[derive(Resource, Default)]
pub struct FretHeat(pub Vec<FretHeatEntry>);

/// One fret's heat this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FretHeatEntry {
    /// Owning player.
    pub player: usize,
    /// Which fret.
    pub lane: Lane,
    /// How hard the fret is pressed, 0–1.
    pub press: f32,
    /// How recently and cleanly a note landed, 1 at the strike,
    /// decaying to 0.
    pub hit: f32,
    /// Whether a sustain holds this fret right now.
    pub held: bool,
}

/// The burst that fires out of a fret when a note lands on it.
#[derive(Component)]
pub struct HitBurst {
    /// Owning player.
    pub player: usize,
    /// Which fret.
    pub lane: Lane,
    /// 1.0 at the strike, decaying to 0.
    pub life: f32,
}

/// A receptor rendered as 3D geometry.
#[derive(Component)]
pub struct Receptor3d {
    /// Owning player.
    pub player: usize,
    /// Which fret.
    pub lane: Lane,
}

/// Whether the 3D stage is the active view.
#[must_use]
pub fn active(settings: &Settings) -> bool {
    settings.stage_3d
}

/// Whether the room around the neck is built and its effects run: the
/// venue, the band, the crowd, the rig, sparks and the light show. Not
/// under GRAPHICS: MINIMAL, which draws the neck, the notes, the
/// display and the neck's own effects ([`neck_fx`]).
#[must_use]
pub fn venue(settings: &Settings) -> bool {
    active(settings) && !settings.graphics.minimal()
}

/// Whether the effects that belong to the neck itself are built: the
/// hit flames, the star-power arcs along the rails and the strike on a
/// completed phrase. They are what a hit and a phrase look like, so
/// GRAPHICS: MINIMAL keeps them — a few dozen unlit, additive meshes
/// that held 60 Hz on the 2015 MacBook Pro. Their point lights are
/// built only with the [`venue`]: MINIMAL's neck is unlit and a light
/// would shine on nothing.
#[must_use]
pub fn neck_fx(settings: &Settings) -> bool {
    active(settings)
}

/// Whether this machine gets the lighter venue: no fog machine, no
/// haze sheets, one row of the LED wall instead of three, and only the
/// front row of the crowd, without cards and phones. On Intel Macs,
/// whose GPUs cannot hold 60 Hz with the full room; Apple silicon keeps
/// the full venue. `BEATBYTE_LITE_VENUE` (`on` / `off`) overrides it
/// for a measurement. The neck, the notes and the band are the same
/// everywhere.
#[must_use]
pub fn lite_venue() -> bool {
    lite_choice(
        cfg!(all(target_os = "macos", target_arch = "x86_64")),
        std::env::var("BEATBYTE_LITE_VENUE").ok().as_deref(),
    )
}

/// The decision behind [`lite_venue`], pure.
fn lite_choice(intel_mac: bool, overridden: Option<&str>) -> bool {
    match overridden {
        Some("on") => true,
        Some("off") => false,
        _ => intel_mac,
    }
}

/// The rows of the LED wall a venue builds (0 = the lowest). The
/// lighter venue keeps the middle row, so the wall still frames the
/// band.
#[must_use]
pub fn led_rows(lite: bool) -> &'static [usize] {
    if lite { &[1] } else { &[0, 1, 2] }
}

/// The colour of the venue wash on one side (`side` < 0 is the left):
/// the theme's accent on the left, the fourth lane's colour on the
/// right. The fog machines on each side wear it too, so the fog is lit
/// by the same light that fills the room. Pure.
#[must_use]
pub fn wash_colour(stage: crate::theme::Theme, side: f32) -> Color {
    if side < 0.0 {
        stage.accent
    } else {
        stage.lane_color(Lane::Four)
    }
}

/// ⚠️ There is no depth of field on this stage, and that is a
/// measured decision rather than an omission (roadmap H3).
///
/// A lens was built, shipped into a run, and removed again. The
/// numbers, from eight frames of a song each, as the median variance
/// of an edge filter over a far band of the neck and over the strike
/// line:
///
/// | lens | far | near | far/near |
/// |---|---|---|---|
/// | none | 544 | 566 | 0.962 |
/// | f/16–f/5 (the shipped setting) | 593 | 612 | 0.969 |
/// | f/0.6 (wide open) | 535 | 475 | 1.126 |
///
/// At a sane aperture it changes nothing — the camera is a 20 mm
/// lens with its subject at six units and the venue at twenty-five,
/// so the circle of confusion at the far end works out to a fraction
/// of a pixel. Open it far enough to see and the thing that goes
/// soft first is the STRIKE LINE (near sharpness 612 → 475): a
/// rhythm game may not blur what it asks you to read. The separation
/// the effect was wanted for is already done, honestly, by the
/// stage's linear fog.
///
/// The colour of a string on the instrument neck: one pale, slightly
/// warm shade for all five, so lane identity comes from the buttons
/// and the gems — where the player's eye already is — and not from
/// the line the note travels down.
#[must_use]
pub fn string_color(stage: crate::theme::Theme) -> Color {
    stage.background.mix(&Color::srgb(0.86, 0.84, 0.80), 0.62)
}

/// Radius of a gem's white centre, from the gem's own radius.
///
/// The genre's gem, as its own documentation describes it: "in the
/// middle of the coloured note is a white circle; regular notes have
/// a black circle AROUND this white circle, hammer-ons don't" — so a
/// strum note reads as a **black ring on top** with a white point
/// inside it, and a HOPO as a **solid white top**. The strum centre
/// is therefore small (the ring is the feature); the HOPO centre is
/// a cap of its own, most of the smaller face. Both stay inside
/// their faces: the strum face is `gem`, the HOPO face
/// `HOPO_FACE * gem`. Pure — tested.
///
/// The first version put a naked white dot on every gem and the
/// dark ring OUTSIDE the cap — "all buttons now have a white dot" was
/// the user's exact report, and the sources say the ring belongs on
/// the face, around the dot.
#[must_use]
pub fn centre_radius(gem: f32, hopo: bool) -> f32 {
    if hopo { gem * 0.68 } else { gem * 0.16 }
}

/// The black ring on a strum note's face: `(inner, outer)` radii.
/// It starts at the white centre's edge and is wide enough to be the
/// thing the eye lands on. Pure — tested.
#[must_use]
pub fn face_ring_radii(gem: f32) -> (f32, f32) {
    let inner = centre_radius(gem, false);
    (inner, gem * 0.44)
}

/// The board of the instrument neck: the theme's hue, pulled well
/// down toward a dark warm wood so the gems are the brightest thing
/// on it. Measured before this existed: the board sat light enough
/// that a yellow gem under bloom read pastel against it.
#[must_use]
pub fn instrument_board_color(stage: crate::theme::Theme) -> Color {
    stage.background.mix(&Color::srgb(0.11, 0.08, 0.06), 0.62)
}

/// The board's middle along the neck (world z) and its length: what
/// anything laid on the whole board is placed and stretched by.
#[must_use]
pub fn board_span() -> (f32, f32) {
    (
        -HIGHWAY_LENGTH / 2.0 + HIGHWAY_BEHIND / 2.0,
        HIGHWAY_LENGTH + HIGHWAY_BEHIND,
    )
}

/// The dark the room's far end fades into, as the stage camera wears
/// it — the song's and the menu's alike.
#[must_use]
pub(super) fn venue_fog(stage: crate::theme::Theme) -> bevy::pbr::DistanceFog {
    bevy::pbr::DistanceFog {
        color: stage.background.mix(&Color::BLACK, 0.85),
        directional_light_color: Color::NONE,
        directional_light_exponent: 8.0,
        falloff: bevy::pbr::FogFalloff::Linear {
            start: FOG_START,
            end: FOG_END,
        },
    }
}

/// Where a player's rail runs, in world x: `side` is −1 (left) or +1
/// (right). The same arithmetic `setup_stage` places the rails with,
/// so the rail fire's embers are born on the rail and not beside it.
#[must_use]
pub fn rail_x(layout: &HighwayLayout, player: usize, side: f32) -> f32 {
    let origin = layout.origin(player) * WORLD_PER_PIXEL;
    let width = layout.bed_width() * WORLD_PER_PIXEL * 1.18 * neck_spread(layout);
    origin + side * (width / 2.0 + 0.09)
}

/// Lane centre in world units for a player's highway.
#[must_use]
pub fn lane_x(layout: &HighwayLayout, player: usize, lane: Lane) -> f32 {
    layout.lane_x(player, lane) * WORLD_PER_PIXEL * neck_spread(layout)
}

/// How much wider the 3D neck is drawn than the 2D layout implies.
///
/// Measured against the reference: a solo neck filled 31 % of the
/// frame where the genre's fills about half, which left the eye
/// nothing to do with the other two thirds and made the gems read as
/// beads on a thread rather than buttons on a board.
///
/// **Solo only.** Two to four necks side by side already use the
/// room, and widening them would run them into each other. Taking the
/// count from the layout rather than a flag means the two can never
/// drift apart.
///
/// Deliberately not done by moving the camera in: that magnifies the
/// board but shortens how far up the neck you can see, and reading
/// ahead is the game.
#[must_use]
pub fn neck_spread(layout: &HighwayLayout) -> f32 {
    if layout.players() == 1 { 1.45 } else { 1.0 }
}

/// How wide the hit line is, as a share of the neck it lies on.
///
/// Under 1: the line ends inside the rail. At 1.12 — what it was —
/// the ends overhung the neck and glared, which is the one thing on
/// the highway a player was moved to complain about.
pub const HIT_LINE_WIDTH: f32 = 0.98;

/// How hard the hit line glows.
///
/// It was 2.4, which through HDR and bloom made a white bar that
/// outshone the receptors it is meant to sit behind. It still has to
/// be the line notes are struck ON, so this is a dimming rather than
/// a retreat.
const HIT_LINE_GLOW: f32 = 1.1;

/// How much bluer its glow is than white, keeping it from reading as
/// a lamp.
const HIT_LINE_COOL: f32 = 1.17;

/// Where the stage camera sits.
pub const CAMERA_POS: Vec3 = Vec3::new(0.0, 3.1, 5.2);
/// What it looks at.
pub const CAMERA_LOOK: Vec3 = Vec3::new(0.0, 0.05, -7.5);
/// Its vertical field of view, in radians.
pub const CAMERA_FOV: f32 = 50.0 * core::f32::consts::PI / 180.0;

/// The widest window the venue is built to fill.
///
/// 21:9 ultrawide is 2.33; this covers it. The room is sized from
/// the camera rather than by eye, because that is what went wrong:
/// the hall was 18 units across while the picture at the reported
/// window was 39 across at the truss's depth, so the walls, the
/// truss and the lit floor all ended INSIDE the frame and the sides
/// went black. Past this shape the walls do come into view, which is
/// not a fault — a room has walls — but everything reaches this far.
pub const VENUE_ASPECT: f32 = 2.4;

/// Half the width the camera shows at depth `z` on a window of that
/// shape.
///
/// The counterpart to [`frame_top_y`], and unlike it this one DOES
/// depend on the window: a wider window shows more to the sides and
/// nothing more above.
#[must_use]
pub fn frame_half_width(z: f32, aspect: f32) -> f32 {
    let forward = (CAMERA_LOOK - CAMERA_POS).normalize();
    let right = forward.cross(Vec3::Y).normalize();
    let ray = forward + right * ((CAMERA_FOV / 2.0).tan() * aspect);
    let along = (z - CAMERA_POS.z) / ray.z;
    (CAMERA_POS.x + ray.x * along).abs()
}

/// The highest world y the camera still shows at depth `z`.
///
/// Aspect-INDEPENDENT, which is what makes it worth having: the
/// camera has no roll and no x offset, so its right vector is
/// horizontal and widening the window cannot move the top edge up or
/// down. Anything above this line at that depth is off the picture at
/// every window shape, which is what happened to the light rig.
#[must_use]
pub fn frame_top_y(z: f32) -> f32 {
    let forward = (CAMERA_LOOK - CAMERA_POS).normalize();
    let right = forward.cross(Vec3::Y).normalize();
    let up = right.cross(forward);
    let ray = forward + up * (CAMERA_FOV / 2.0).tan();
    let along = (z - CAMERA_POS.z) / ray.z;
    CAMERA_POS.y + ray.y * along
}

/// How wide the stage deck is.
///
/// It was 13 — narrower than the picture at any window wider than
/// about 16:9, so past its edge the eye found the unlit concrete and
/// read it as missing floor ("der Boden bedeckt nicht die gesamte
/// Fläche"). At 20 the deck reaches past the bottom corners of the
/// frame out to an aspect of about 3.3, which is wider than any
/// window anybody plays in.
pub const DECK_WIDTH: f32 = 20.0;

/// Distance ahead of the hit line for a note `seconds` away.
#[must_use]
pub fn note_z(seconds: f64, scroll_speed: f32) -> f32 {
    -(seconds as f32) * scroll_speed * Z_PER_PIXEL
}

/// How brightly a held sustain keeps its strike burning, before the
/// breath is added. Below the peak of a fresh hit — holding a note is
/// a sustained state, not a repeated impact.
const SUSTAIN_HIT_FLOOR: f32 = 0.46;
/// How fast that glow breathes, in radians per second.
const SUSTAIN_PULSE_HZ: f32 = 7.5;
/// How fast the ring fades between re-blooms while a hold runs.
const SUSTAIN_BLOOM_RATE: f32 = 2.4;

/// Brightness range the board texture is allowed to occupy.
///
/// A fretboard has to read as a surface without competing with what
/// lies on it: the gems, the lane lines and the hit line all need
/// their contrast. Pinned by a test, because "subtle" is exactly the
/// kind of intent that erodes one tweak at a time.
const BOARD_SHADE: (f32, f32) = (0.72, 1.0);

/// How one cell of the board pattern is shaded, in 0..1.
///
/// Lengthwise grain plus a faint transverse band — the two things
/// that make a plank read as a plank. Deterministic: a hash, not a
/// random number, so the board is the same every run.
#[must_use]
pub fn board_shade(u: f32, v: f32) -> f32 {
    // Grain: fine stripes along the neck, slightly wandering.
    let wander = (v * 9.0).sin() * 0.02;
    let grain = ((u + wander) * 46.0).sin() * 0.5 + 0.5;
    // Bands across it, much softer, to break the stripes up.
    let band = (v * 5.0).sin() * 0.5 + 0.5;
    // Speckle, so neither pattern reads as a printed texture.
    let hash = ((u * 311.7 + v * 191.3).sin() * 43_758.545).fract().abs();
    let mixed = 0.55f32.mul_add(grain, 0.28 * band) + 0.17 * hash;
    let (low, high) = BOARD_SHADE;
    low + (high - low) * mixed.clamp(0.0, 1.0)
}

/// How one cell of a neck border is shaded, in 0..1, for a theme.
///
/// The decorated border is the trait that most makes a fretboard look
/// like one: in the genre, every stage announces itself along the
/// edges of the neck rather than only behind it. These motifs are
/// drawn for this game - a border that says "garage" has to be OUR
/// garage, not a copy of somebody else's - and each is chosen to rhyme
/// with the backdrop its theme already has.
///
/// `u` runs across the strip, `v` along the neck, one texture tile.
///
/// Drawn as VECTOR shapes with a one-texel anti-aliased edge, in real
/// metres. The first borders were soft sine waves and linear ramps in
/// texture units: with no edges anywhere they read as a smear ("Pixel-
/// brei"), and because a tile is 0.17 m across but 0.84 m along, every
/// round shape came out as a stretched blob. Every motif repeats a
/// whole number of times per tile, so the tile has no seam. Each sits
/// in the same metal channel: a dark plate between two thin bright
/// edges, which is what makes the strip read as a machined part.
#[must_use]
pub fn rail_shade(theme_id: &str, u: f32, v: f32) -> f32 {
    // Where the texel is, in metres on the strip.
    let x = u * TRIM_WIDTH;
    let y = v * TRIM_TILE_LENGTH;
    let dx = x - TRIM_WIDTH / 2.0;
    // The coarser of the two texel sizes: edges are a texel wide.
    let px = TRIM_TILE_LENGTH / RAIL_TILE as f32;
    let (coverage, tone) = match theme_id {
        // Domed rivets punched down a plate.
        "garage" => {
            let dy = centred(y, TRIM_TILE_LENGTH / 20.0);
            let r = 0.011;
            let dist = dx.hypot(dy);
            // Lit from up-left: brighter on that shoulder of the dome.
            let shoulder = ((-dx - dy) / r).clamp(-1.0, 1.0);
            let dome = (1.0 - (dist / r).powi(2)).max(0.0).sqrt();
            (edge(dist - r, px), 0.62 + 0.26 * dome + 0.12 * shoulder)
        }
        // Pyramid studs — the studded strap — with two lit facets.
        "punk" => {
            let dy = centred(y, TRIM_TILE_LENGTH / 24.0);
            let a = 0.0125;
            let d = (dx.abs() + dy.abs() - a) * core::f32::consts::FRAC_1_SQRT_2;
            let facet = if dx + dy < 0.0 { 1.0 } else { 0.66 };
            (edge(d, px), facet)
        }
        // Chevrons: a V stroke, pointing down the neck.
        "metal" => {
            let slope = 0.7f32;
            let stroke = centred(y - slope * dx.abs(), TRIM_TILE_LENGTH / 14.0);
            let d = stroke.abs() / slope.hypot(1.0) - 0.0045;
            let clip = dx.abs() - 0.058;
            (edge(d.max(clip), px), 1.0)
        }
        // Rounded tier blocks, the way seating stripes an arena.
        "stadium" => {
            let dy = centred(y, TRIM_TILE_LENGTH / 10.0);
            let d = rounded_box(dx, dy, 0.052, 0.031, 0.007);
            // A lighter lip on the block's near end, as a tier has.
            let lip = if dy > 0.019 { 1.0 } else { 0.78 };
            (edge(d, px), lip)
        }
        // A sharp ribbon swinging across the strip, with a dot in
        // each of its bays.
        "psychedelic" => {
            let wave = core::f32::consts::TAU * 3.0 / TRIM_TILE_LENGTH;
            let amplitude = 0.036;
            let centre = amplitude * (wave * y).sin();
            let slope = amplitude * wave * (wave * y).cos();
            let ribbon = (dx - centre).abs() / slope.hypot(1.0) - 0.008;
            // The bays: where the ribbon swings out, a dot sits on the
            // other side of the centre line.
            let bay = TRIM_TILE_LENGTH / 6.0;
            let side = if (y / bay).rem_euclid(2.0) < 1.0 {
                -1.0
            } else {
                1.0
            };
            let dot = (dx - side * 0.036).hypot(centred(y - bay / 2.0, bay)) - 0.0105;
            let on_ribbon = edge(ribbon, px);
            let on_dot = edge(dot, px);
            (
                on_ribbon.max(on_dot),
                if on_ribbon >= on_dot { 1.0 } else { 0.72 },
            )
        }
        // A measuring scale: a long tick every fourth, short between.
        "cyber" => {
            let step = TRIM_TILE_LENGTH / 32.0;
            let index = (y / step).floor() as i32;
            let long = index.rem_euclid(4) == 0;
            let half = if long { 0.055 } else { 0.026 };
            let d = rounded_box(dx, centred(y, step), half, 0.0016, 0.0);
            (edge(d, px), if long { 1.0 } else { 0.8 })
        }
        // An unknown theme still gets a surface, never a flat bar.
        _ => {
            let d = rounded_box(dx, centred(y, TRIM_TILE_LENGTH / 12.0), 0.055, 0.02, 0.004);
            (edge(d, px), 0.9)
        }
    };
    // The channel's two bright edges, 4 mm wide, 3 mm in from the
    // strip's sides.
    let rim =
        edge((x - 0.005).abs() - 0.002, px).max(edge((x - (TRIM_WIDTH - 0.005)).abs() - 0.002, px));
    let inlay = TRIM_PLATE + (tone.clamp(0.0, 1.0) - TRIM_PLATE) * coverage;
    inlay.max(TRIM_RIM * rim).clamp(0.0, 1.0)
}

/// The dark plate the border motifs sit on.
const TRIM_PLATE: f32 = 0.16;
/// The border's two edge lines.
const TRIM_RIM: f32 = 0.78;

/// Signed position of `y` in a repeating cell of length `period`,
/// measured from the cell's centre: −period/2 .. period/2.
fn centred(y: f32, period: f32) -> f32 {
    y.rem_euclid(period) - period / 2.0
}

/// Coverage of a shape from its signed distance (negative inside),
/// with a one-texel anti-aliased edge.
fn edge(distance: f32, texel: f32) -> f32 {
    (0.5 - distance / texel).clamp(0.0, 1.0)
}

/// Signed distance to a box of half-sizes `hx`, `hy` with corner
/// radius `r`.
fn rounded_box(x: f32, y: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = x.abs() - hx + r;
    let qy = y.abs() - hy + r;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

/// How one cell of the rear-wall backdrop is shaded, in 0..1.
///
/// Vertical bands with a soft vignette toward the floor — a stage
/// backdrop, not a blank screen. The wall is the largest single
/// surface in the frame and it was reading as an unlit slab hung
/// behind the vanishing point.
#[must_use]
pub fn backdrop_shade(u: f32, v: f32) -> f32 {
    // Bands of two widths, so the rhythm is not a picket fence.
    let wide = (u * 11.0).sin() * 0.5 + 0.5;
    let fine = (u * 37.0).sin() * 0.5 + 0.5;
    // Darker toward the bottom, where the crowd and stacks sit.
    let fall = (v * 1.4).clamp(0.0, 1.0);
    let mixed = 0.22f32.mul_add(fine, 0.55 * wide) + 0.23 * fall;
    0.18 + 0.62 * mixed.clamp(0.0, 1.0)
}

/// Build a greyscale tile from a shading function.
fn shaded_tile(size: usize, shade: impl Fn(f32, f32) -> f32, repeat: bool) -> Image {
    let mut data = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let value = shade(
                (x as f32 + 0.5) / size as f32,
                (y as f32 + 0.5) / size as f32,
            );
            let v = (value.clamp(0.0, 1.0) * 255.0) as u8;
            data.extend_from_slice(&[v, v, v, 255]);
        }
    }
    let mut image = Image::new(
        bevy::render::render_resource::Extent3d {
            width: size as u32,
            height: size as u32,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD | bevy::asset::RenderAssetUsages::MAIN_WORLD,
    );
    if repeat {
        image.sampler =
            bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
                address_mode_u: bevy::image::ImageAddressMode::Repeat,
                address_mode_v: bevy::image::ImageAddressMode::Repeat,
                ..bevy::image::ImageSamplerDescriptor::linear()
            });
    }
    image
}

/// How one cell of a gem's face is shaded, in 0..1.
///
/// Bright toward the centre, falling off toward the rim, so a gem
/// reads as a lit object rather than a flat disc. Done as a texture
/// rather than a second mesh per note: at these note counts an extra
/// entity each is real cost, and a face is what was missing, not
/// geometry.
#[must_use]
pub fn gem_shade(u: f32, v: f32) -> f32 {
    let (dx, dy) = (u - 0.5, v - 0.5);
    let radius = (dx * dx + dy * dy).sqrt() * 2.0;
    // Highlight offset up-left, where the key light comes from.
    let hx = u - 0.36;
    let hy = v - 0.34;
    let highlight = (1.0 - (hx * hx + hy * hy).sqrt() * 3.4).clamp(0.0, 1.0);
    let body = (1.0 - radius * radius * 0.55).clamp(0.0, 1.0);
    let top = (0.62f32.mul_add(body, 0.38 * highlight)).clamp(0.0, 1.0);
    // Outside the flat top lie the cap's two facets (`gem.rs`). A
    // gem's look is its glow, so the light a real bevel would catch
    // has to be in the face: the shallow facet is bright where it
    // turns toward the key light (up-left) and dimmer where it turns
    // away, the steep one darker all round.
    let lit = if radius > 0.0 {
        0.5 - 0.5 * (dx + dy) / (radius * 0.5 * core::f32::consts::SQRT_2)
    } else {
        0.5
    };
    let shaped = if radius < super::gem::CAP_FLAT {
        top
    } else if radius < 0.92 {
        0.55 + 0.45 * lit
    } else {
        0.15 + 0.5 * lit
    };
    // Lifted off zero. The face modulates the gem's EMISSIVE, so a
    // dark rim dims the whole note at distance — measured, the first
    // version shaped the near gems nicely and made the far ones hard
    // to see, and reading ahead is the game. Shape is worth having
    // only while the note stays legible.
    GEM_FACE_FLOOR + (1.0 - GEM_FACE_FLOOR) * shaped
}

/// How dark a gem's face may get at the rim.
const GEM_FACE_FLOOR: f32 = 0.62;

/// Build the board texture. Generated, never loaded: every asset in
/// this repository has to be original, and a plank is arithmetic.
fn board_texture() -> Image {
    shaded_tile(128, board_shade, true)
}

/// The decorated border strip for a theme, with its full mip chain.
///
/// Without mips the motif — a rivet every few centimetres, repeated
/// down twenty-eight metres of neck — aliased into a crawling shimmer
/// as it receded: far away, one screen pixel spans dozens of texels
/// and a single sample picks one of them at random each frame.
fn rail_texture(theme_id: &'static str) -> Image {
    grazing_sampler(crate::surfaces::with_mips(
        crate::surfaces::color_tile(RAIL_TILE, move |u, v| rail_shade(theme_id, u, v)),
        false,
    ))
}

/// The sampler for a texture seen almost edge-on: the border runs
/// straight away from the camera, so a screen pixel covers a long,
/// thin footprint on it. The house sampler's 4× anisotropy blurred the
/// motif along the neck; 16× keeps it sharp for two thin strips.
fn grazing_sampler(mut image: Image) -> Image {
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 16,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// The border strip's relief: the same motif read as height, so the
/// rivets, teeth and chevrons stand proud of the plate and catch the
/// key light instead of being printed on it.
fn rail_normal(theme_id: &'static str) -> Image {
    grazing_sampler(crate::surfaces::with_mips(
        crate::surfaces::normal_tile(
            RAIL_TILE,
            move |u, v| rail_shade(theme_id, u, v),
            rail_relief(theme_id),
        ),
        true,
    ))
}

/// The normal-map strength that makes a theme's steepest flank lean
/// `RAIL_LEAN`. The motifs differ tenfold in steepness — a rivet
/// rises in a few texels, a stadium band over half the tile — so one
/// fixed strength left the broad bands flat and would have turned the
/// rivets into noise. Measured the way `normals_from_height` measures:
/// central differences per unit of UV. Pure — tested.
#[must_use]
pub fn rail_relief(theme_id: &str) -> f32 {
    let n = RAIL_TILE;
    let at = |x: usize, y: usize| {
        rail_shade(
            theme_id,
            ((x % n) as f32 + 0.5) / n as f32,
            ((y % n) as f32 + 0.5) / n as f32,
        )
    };
    let per_uv = n as f32 * 0.5;
    let mut steepest = 0.0f32;
    for y in 0..n {
        for x in 0..n {
            let gx = (at(x + 1, y) - at(x + n - 1, y)) * per_uv;
            let gy = (at(x, y + 1) - at(x, y + n - 1)) * per_uv;
            steepest = steepest.max(gx.hypot(gy));
        }
    }
    if steepest <= f32::EPSILON {
        0.0
    } else {
        RAIL_LEAN.tan() / steepest
    }
}

/// Texels per side of the border-strip tile. 512 along 0.84 m of
/// neck is 1.6 mm a texel — at 128 it was 6.5 mm, and near the camera
/// every texel spanned several screen pixels.
const RAIL_TILE: usize = 512;

/// How many times the border tile repeats down the neck.
const TRIM_REPEATS: f32 = 34.0;

/// The length of neck one border tile covers, metres.
const TRIM_TILE_LENGTH: f32 = (HIGHWAY_LENGTH + HIGHWAY_BEHIND) / TRIM_REPEATS;

/// How far the steepest flank of a border motif leans in its normal
/// map, radians (~40°): enough to catch a highlight without turning
/// the strip into noise.
const RAIL_LEAN: f32 = 0.7;

/// The decorated trim: its width across, and how far its centre sits
/// outside the neck's edge. The outer edge of the neck is where the
/// deck starts to show, so the contact shadow begins there.
const TRIM_WIDTH: f32 = 0.17;
/// See [`TRIM_WIDTH`].
const TRIM_OFFSET: f32 = 0.115;

/// Radius of the chrome rail — a round bar, not a flat strip, so the
/// key light draws one bright line along its crown.
const RAIL_RADIUS: f32 = 0.021;

/// How far out from the neck the contact shadow reaches, metres.
pub const CONTACT_WIDTH: f32 = 0.7;

/// The contact shadow's darkest alpha, at the neck's edge. A neck
/// that casts nothing floats: the eye reads "resting on" from the
/// darkening where two things meet, not from the geometry.
pub const CONTACT_PEAK: f32 = 0.85;

/// Where the neck's outermost edge (the trim's outer edge) sits,
/// measured from the neck's centre line.
#[must_use]
pub fn neck_outer_edge(neck_width: f32) -> f32 {
    neck_width / 2.0 + TRIM_OFFSET + TRIM_WIDTH / 2.0
}

/// The contact shadow's alpha at `u`, 0 at the neck's edge and 1 at
/// the strip's far side: a smoothstep, so it HOLDS its dark near the
/// neck and leaves with zero slope (no visible outer border).
///
/// Not the square it first was. The blend runs in linear light, where
/// black at alpha 0.3 is a barely visible dimming in sRGB; a square
/// fall-off is below that by a third of the way out, and the band
/// measured 48 → 44 luma — present, and invisible. Pure — tested.
#[must_use]
pub fn contact_shade(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    CONTACT_PEAK * (1.0 - u * u * (3.0 - 2.0 * u))
}

/// The contact-shadow strip for one side, in local space: a flat quad
/// on the deck from the neck's edge (`u` = 0) out to `CONTACT_WIDTH`
/// (`u` = 1), `length` long, centred on z = 0. Built by hand so the
/// gradient's direction is explicit per side instead of depending on
/// a primitive's UV convention.
fn contact_strip(side: f32, length: f32) -> Mesh {
    let (inner, outer) = (0.0, side * CONTACT_WIDTH);
    let half = length / 2.0;
    let positions = vec![
        [inner, 0.0, -half],
        [outer, 0.0, -half],
        [outer, 0.0, half],
        [inner, 0.0, half],
    ];
    let uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let normals = vec![[0.0, 1.0, 0.0]; 4];
    // Counter-clockwise seen from above for either side.
    let indices = if side > 0.0 {
        vec![0, 2, 1, 0, 3, 2]
    } else {
        vec![0, 1, 2, 0, 2, 3]
    };
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD | bevy::asset::RenderAssetUsages::MAIN_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

/// The contact shadow's texture: black, alpha from [`contact_shade`]
/// along `u`. Linear, clamped — it must not wrap back to dark.
fn contact_texture() -> Image {
    const WIDE: usize = 64;
    let mut data = Vec::with_capacity(WIDE * 4 * 2);
    for _ in 0..2 {
        for x in 0..WIDE {
            let a = contact_shade((x as f32 + 0.5) / WIDE as f32);
            data.extend_from_slice(&[0, 0, 0, (a * 255.0).round() as u8]);
        }
    }
    Image::new(
        bevy::render::render_resource::Extent3d {
            width: WIDE as u32,
            height: 2,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        data,
        bevy::render::render_resource::TextureFormat::Rgba8Unorm,
        bevy::asset::RenderAssetUsages::RENDER_WORLD | bevy::asset::RenderAssetUsages::MAIN_WORLD,
    )
}

/// A stage surface that takes the energy tint while hype runs.
///
/// It carries its own resting colours, because tinting is a MIX
/// toward the hype tone and back — reading the current colour to
/// restore it later would drift a little further every frame.
#[derive(Component)]
pub struct HypeTinted {
    /// Owning player, so a solo hype does not light a rival's neck.
    pub player: usize,
    /// The surface's colour with no hype running.
    pub base: Color,
    /// Emissive strength at rest.
    pub base_glow: f32,
    /// Extra emission while hype runs.
    ///
    /// Zero for surfaces that are LIT rather than lighting. The first
    /// version lifted every tinted surface, which made the fretboard
    /// — by far the largest of them — a lamp: measured, the bloom
    /// pass then washed the entire venue violet, including a wall
    /// forty units behind the neck that nothing had tinted.
    pub glow_lift: f32,
    /// How far toward the hype tone this surface goes, 0..1.
    pub reach: f32,
}

/// How much of the way to white the BOARD goes at the peak of a
/// completed star-power phrase.
///
/// The board's own colour brightening is what reads as "the HIGHWAY
/// lit up"; the emissive below is what the bloom pass sees. Both
/// terms are weighted by the surface's `glow_lift`, and for the same
/// recorded reason: the emissive is computed FROM the base colour,
/// so whitening the largest surface raises what the bloom pass sees
/// there just as surely as raising its glow would. An early version
/// of this impulse whitened every surface equally at 0.55 and the
/// board — mixed in LINEAR space, where a half is most of the way to
/// white — would have gone pale grey and glowed it back at the room.
pub const STAR_BOARD_WHITE: f32 = 0.12;

/// …and the extra the surfaces that frame the neck go, in proportion
/// to how much of a lamp each already is.
pub const STAR_EDGE_WHITE: f32 = 0.45;

/// The emissive a surface that is not a lamp gets at the peak.
///
/// Small on purpose. The recorded failure of this file's own hype
/// wash was a lifted fretboard — by far the largest tinted surface —
/// turning into a lamp and washing the whole venue through the bloom
/// pass. A bounded spike that is gone in under half a second is a
/// different thing from a sustained lift, but only by degree, so it
/// stays modest and the edges carry the brightness.
pub const STAR_BOARD_GLOW: f32 = 0.9;

/// …and the extra a surface that IS a lamp gets, in proportion to how
/// much of a lamp it already is.
pub const STAR_EDGE_GLOW: f32 = 7.0;

/// How hard the five receptors flare at the peak.
///
/// The hit line is where the phrase was actually finished, so the
/// impulse starts there. Kept under a clean hit's own 9.0 so that a
/// note landing during the tail still reads louder than the glow it
/// lands in — the effect may not make the next note harder to judge.
pub const STAR_RECEPTOR_GLOW: f32 = 6.0;

/// How hard one surface glows at a star-power phrase's completion.
///
/// Proportional to the surface's own `glow_lift`, so the rails and
/// the trim — which exist to light — carry the flash, and the board
/// gets a floor that makes the highway read as lit without making it
/// a lamp. Pure — tested.
#[must_use]
pub fn star_glow(glow_lift: f32, lift: f32) -> f32 {
    STAR_EDGE_GLOW.mul_add(glow_lift, STAR_BOARD_GLOW) * lift.clamp(0.0, 1.0)
}

/// How far toward white one surface goes at a phrase's completion.
///
/// The same shape as [`star_glow`] and for the same reason: the
/// rails and the trim carry the flash, the board gets a floor.
/// Never reaches white — a neck that goes pure white is a neck the
/// player cannot read. Pure — tested.
#[must_use]
pub fn star_white(glow_lift: f32, lift: f32) -> f32 {
    (STAR_EDGE_WHITE.mul_add(glow_lift, STAR_BOARD_WHITE) * lift.clamp(0.0, 1.0)).min(0.75)
}

// ── Burning edges while Star Power runs ─────────────────────────────

/// Wash the neck with the energy colour while hype is running — and
/// turn the notes themselves toward it, the genre's star-power
/// signature (all notes change colour while the power runs).
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI, not an API
pub fn tint_stage_for_hype(
    settings: Res<Settings>,
    time: Res<Time>,
    theme: Res<crate::theme::ActiveTheme>,
    star: Res<super::starpower::StarPower>,
    miss: Option<Res<super::miss_feedback::MissVisual>>,
    mut last_miss_color: Local<Option<Color>>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    surfaces: Query<(&HypeTinted, &MeshMaterial3d<StandardMaterial>)>,
    assets: Option<Res<NoteAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut blend: Local<Vec<f32>>,
    mut written: Local<Vec<(f32, f32, f32)>>,
) {
    if !active(&settings) {
        return;
    }
    let delta = time.delta_secs();
    // The eased value is advanced ONCE per player, before any surface
    // is painted. Advancing it inside the surface loop made the ease
    // rate depend on how many surfaces a neck happens to have — three
    // today, and silently faster the moment one is added.
    for (index, player) in &players {
        if blend.len() <= index.0 {
            blend.resize(index.0 + 1, 0.0);
        }
        let target = if player.session.performance().hype_active() {
            1.0
        } else {
            0.0
        };
        blend[index.0] += (target - blend[index.0]) * (6.0 * delta).min(1.0);
    }
    // Touching a material marks it changed and re-uploads it, so a
    // settled blend must write NOTHING — before this gate, every
    // tinted surface was re-uploaded every frame of every song,
    // hype or no hype.
    // The pair, not just the wash: while a star-power impulse runs
    // the wash is perfectly still, so comparing it alone would hold
    // every surface at its last painted value and the flash would
    // never be drawn at all.
    let moved = |written: &mut Vec<(f32, f32, f32)>, slot: usize, value: (f32, f32, f32)| {
        if written.len() <= slot {
            written.resize(slot + 1, (f32::NAN, f32::NAN, f32::NAN));
        }
        let (was, now) = (written[slot], value);
        let changed = (was.0 - now.0).abs() > 0.0005
            || (was.1 - now.1).abs() > 0.0005
            || (was.2 - now.2).abs() > 0.0005
            || was.2.is_nan()
            || was.0.is_nan()
            || was.1.is_nan();
        if changed {
            written[slot] = now;
        }
        changed
    };
    // The impulse is an effect like any other: the intensity slider
    // scales it, and at zero the player asked for none.
    let miss_color = settings.miss_color.color(settings.miss_effect);
    if *last_miss_color != Some(miss_color) {
        written.clear();
        *last_miss_color = Some(miss_color);
    }
    let star_scale = settings.fx_intensity.clamp(0.0, 1.0);
    let lifts: [(f32, f32); crate::multiplayer::MAX_PLAYERS] = core::array::from_fn(|player| {
        (
            star.neck(player) * star_scale,
            miss.as_ref().map_or(0.0, |miss| {
                miss.neck(player, time.elapsed_secs(), &settings)
            }),
        )
    });
    // Decide once per player, then paint EVERY surface of that neck.
    // Updating the cache inside the surface loop only painted its first surface.
    let changed: [bool; crate::multiplayer::MAX_PLAYERS] = core::array::from_fn(|player| {
        let eased = blend.get(player).copied().unwrap_or(0.0);
        moved(
            &mut written,
            player,
            (eased, lifts[player].0, lifts[player].1),
        )
    });
    for (surface, material) in &surfaces {
        let Some(&eased) = blend.get(surface.player) else {
            continue;
        };
        if !changed.get(surface.player).copied().unwrap_or(false) {
            continue;
        }
        let (lift, miss_lift) = lifts[surface.player];
        let amount = eased * surface.reach;
        if let Some(mut paint) = materials.get_mut(&material.0) {
            // Toward the energy colour while hype runs, and toward
            // WHITE for the instant a phrase lands — a different
            // direction on purpose, so the two states never read as
            // more of the same thing.
            let washed = surface.base.mix(&palette::HYPE, amount);
            paint.base_color = washed
                .mix(&Color::WHITE, star_white(surface.glow_lift, lift))
                .mix(&miss_color, star_white(surface.glow_lift, miss_lift));
            let glow = surface.glow_lift.mul_add(amount, surface.base_glow)
                + star_glow(surface.glow_lift, lift)
                + star_glow(surface.glow_lift, miss_lift);
            paint.emissive = paint.base_color.to_linear() * glow;
        }
    }
    // Solo only: the lane materials are shared by every player's
    // gems, so in multiplayer one player's hype would recolour the
    // other's notes — there the neck wash alone carries the state.
    let mut solo_players = players.iter();
    let (solo, more) = (solo_players.next(), solo_players.next());
    if let (Some((index, _)), None, Some(assets)) = (solo, more, assets) {
        let eased = blend.get(index.0).copied().unwrap_or(0.0);
        // The gems themselves are deliberately left out of the star
        // impulse: they are what the player is reading, and a note
        // that whitens at the moment the next pattern arrives is a
        // note that got harder to see.
        if moved(
            &mut written,
            crate::multiplayer::MAX_PLAYERS + index.0,
            (eased, 0.0, 0.0),
        ) {
            for (lane, handle) in Lane::ALL.iter().zip(&assets.lane_material) {
                if let Some(mut paint) = materials.get_mut(handle) {
                    let colour = theme.0.lane_color(*lane).mix(&palette::HYPE, eased * 0.75);
                    paint.base_color = colour;
                    paint.emissive = colour.to_linear() * 2.2;
                }
            }
        }
    }
}

/// A stretch of neck carrying an energy phrase.
#[derive(Component)]
pub struct PhraseBand {
    /// Owning player.
    pub player: usize,
    /// Which phrase of the track this is.
    pub phrase: usize,
    /// Phrase bounds on the song timeline.
    pub start_s: f64,
    /// Phrase end.
    pub end_s: f64,
}

/// Lay a tinted band over every energy phrase, so a run of marked
/// notes can be seen coming rather than recognised as it arrives.
///
/// All bands are spawned once — a song has a handful — and simply
/// move with the neck. Spawning them on approach would need a cursor
/// per player and buys nothing at this count.
pub fn spawn_phrase_bands(
    mut commands: Commands,
    settings: Res<Settings>,
    layout: Res<HighwayLayout>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !active(&settings) {
        return;
    }
    let band = meshes.add(Cuboid::new(1.0, 0.008, 1.0));
    let material = materials.add(StandardMaterial {
        base_color: palette::HYPE.with_alpha(0.14),
        emissive: palette::HYPE.to_linear() * 0.5,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    for (index, player) in &players {
        let width = layout.bed_width() * WORLD_PER_PIXEL * 1.12 * neck_spread(&layout);
        for (number, phrase) in player.session.track().phrases().iter().enumerate() {
            commands.spawn((
                GameplayScreen,
                Stage3d,
                PhraseBand {
                    player: index.0,
                    phrase: number,
                    start_s: phrase.start_s,
                    end_s: phrase.end_s,
                },
                on_the_neck(),
                Mesh3d(band.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(layout.origin(index.0) * WORLD_PER_PIXEL, 0.012, 0.0)
                    .with_scale(Vec3::new(width, 1.0, 0.0)),
                Visibility::Hidden,
                RenderLayers::layer(STAGE_LAYER),
            ));
        }
    }
}

/// Slide the phrase bands with the neck and hide the ones off it.
pub fn move_phrase_bands(
    settings: Res<Settings>,
    game_clock: Res<GameClock>,
    time: Res<Time>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut bands: Query<(&PhraseBand, &mut Transform, &mut Visibility)>,
) {
    if !active(&settings) {
        return;
    }
    let Some(now) = game_clock.visual_time(&time, &settings) else {
        return;
    };
    for (band, mut transform, mut visibility) in &mut bands {
        // A broken phrase pays nothing any more, so its stretch of
        // neck stops promising energy — the same moment its notes
        // stop wearing stars.
        let broken = players
            .iter()
            .find(|(index, _)| index.0 == band.player)
            .is_some_and(|(_, player)| player.session.phrase_broken(band.phrase));
        if broken {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let near = note_z(band.start_s - now, settings.scroll_speed);
        let far = note_z(band.end_s - now, settings.scroll_speed);
        // Clipped to the drawn highway, so a long phrase does not
        // stretch a band past the end of the neck.
        let near = near.min(1.0);
        let far = far.max(-HIGHWAY_LENGTH);
        let length = near - far;
        if length <= 0.0 {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        transform.translation.z = (near + far) / 2.0;
        transform.scale.z = length;
    }
}

/// Whether a note is drawn as a star: it belongs to an energy phrase,
/// and no miss has broken that phrase yet.
///
/// The second half is the genre's rule, and the reason this is not
/// simply "is the note inside a phrase" — *"If any note is missed in
/// a Star Power phrase, the Star Power notes will convert to standard
/// notes"* (WikiHero, **Star Power**; Clone Hero's manual says the
/// same: every note of the phrase must be hit for the meter to move).
/// A phrase that can no longer be earned must stop promising energy —
/// on the notes already on the neck as much as on the ones still to
/// come.
#[must_use]
pub fn wears_a_star(session: &beatbyte_core::TrackSession, event_index: usize) -> bool {
    session
        .phrase_of(event_index)
        .is_some_and(|phrase| !session.phrase_broken(phrase))
}

/// The rim of a note that belongs to an energy phrase, and the look
/// it is wearing right now.
///
/// The marker stays after a revert so the swap can run both ways: a
/// practice-loop rewind clears `broken`, and the phrase is then worth
/// stars again.
#[derive(Component)]
pub struct PhraseRim {
    /// Whether the note is a HOPO — which plain rim to fall back to.
    pub hopo: bool,
    /// Whether the rim currently wears the star.
    pub starred: bool,
}

/// Take the star off the notes of a phrase a miss has broken, and put
/// it back if the phrase is re-opened.
///
/// Only PENDING notes are re-dressed. A missed note is greyed by
/// `apply_note_events`, and the note that broke the phrase is exactly
/// such a note — re-dressing it would paint its own miss away.
pub fn sync_phrase_rims(
    settings: Res<Settings>,
    assets: Option<Res<NoteAssets>>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut rims: Query<(
        &Note3d,
        &mut PhraseRim,
        &mut Mesh3d,
        &mut MeshMaterial3d<StandardMaterial>,
        &mut Transform,
    )>,
) {
    if !active(&settings) {
        return;
    }
    let Some(assets) = assets else {
        return;
    };
    for (note, mut rim, mut mesh, mut material, mut transform) in &mut rims {
        let Some((_, player)) = players.iter().find(|(index, _)| index.0 == note.player) else {
            continue;
        };
        if player.session.note_state(note.event_index)
            != Some(beatbyte_core::session::NoteState::Pending)
        {
            continue;
        }
        let wanted = wears_a_star(&player.session, note.event_index);
        if wanted == rim.starred {
            continue;
        }
        rim.starred = wanted;
        mesh.0 = if wanted {
            assets.star_rim.clone()
        } else if rim.hopo {
            assets.hopo_rim.clone()
        } else {
            assets.rim.clone()
        };
        material.0 = if wanted {
            assets.hype_rim_material.clone()
        } else {
            assets.rim_material.clone()
        };
        transform.scale = Vec3::ONE;
    }
}

/// The tube behind a sustain's gem.
///
/// Marked, because a hit sustain must survive the strike: the gem
/// lands and goes, but the tail is the part still being played.
#[derive(Component)]
pub struct SustainTail3d;

#[derive(Component)]
pub(super) struct WhammyMesh {
    shape: Vec<[f32; 3]>,
    bent: bool,
    /// Whether the tail owns its mesh. A tail starts on the SHARED
    /// template and gets its own copy only the first time the whammy
    /// bends it: every sustain used to clone the mesh at spawn, a new
    /// upload and draw per tail that was never bent.
    owned: bool,
    /// Whether the tail owns its material. It starts on a material
    /// shared by every tail spawned from the same lane colour and gets
    /// its own copy when the hold starts, before the throb writes it.
    own_material: bool,
    /// The colour the tail waited in, read from that copy: what the
    /// hold's light is a multiple of.
    rest: LinearRgba,
}

impl WhammyMesh {
    /// A tail still drawn with the shared template and material.
    fn shared() -> WhammyMesh {
        WhammyMesh {
            shape: Vec::new(),
            bent: false,
            owned: false,
            own_material: false,
            rest: LinearRgba::BLACK,
        }
    }
}

/// A shared tail material and the lane colours it was taken from.
type TailSnapshot = (
    AssetId<StandardMaterial>,
    Color,
    LinearRgba,
    Handle<StandardMaterial>,
);

/// The materials sustain tails share until they are held, per lane.
///
/// A tail's colour is frozen at spawn — the lane material it was cloned
/// from is tinted by Hype later — so a snapshot is reused only while
/// the lane material still holds the colours it was taken from. The
/// core's pale strip depends on the theme alone.
#[derive(Default)]
pub struct SustainLooks {
    tail: Vec<Option<TailSnapshot>>,
    core: Vec<Option<(Color, Handle<StandardMaterial>)>>,
}

impl SustainLooks {
    /// The shared tail material for `lane`, as a snapshot of `source`.
    fn tail(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        lane: usize,
        source: &Handle<StandardMaterial>,
        band: &Handle<Image>,
    ) -> Handle<StandardMaterial> {
        let Some(current) = materials.get(source).cloned() else {
            return source.clone();
        };
        if self.tail.len() <= lane {
            self.tail.resize(lane + 1, None);
        }
        if let Some((id, base, glow, handle)) = &self.tail[lane]
            && *id == source.id()
            && *base == current.base_color
            && *glow == current.emissive
        {
            return handle.clone();
        }
        let (base, glow) = (current.base_color, current.emissive);
        let handle = materials.add(ribbon_material(
            super::ribbon::lit(base, super::ribbon::REST),
            band,
        ));
        self.tail[lane] = Some((source.id(), base, glow, handle.clone()));
        handle
    }

    /// The shared core material for `lane` in colour `pale`.
    fn core(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        lane: usize,
        pale: Color,
        line: &Handle<Image>,
    ) -> Handle<StandardMaterial> {
        if self.core.len() <= lane {
            self.core.resize(lane + 1, None);
        }
        if let Some((colour, handle)) = &self.core[lane]
            && *colour == pale
            && materials.get(handle).is_some()
        {
            return handle.clone();
        }
        let handle = materials.add(core_material(pale, line));
        self.core[lane] = Some((pale, handle.clone()));
        handle
    }
}

/// How much brighter than its band a waiting tail's core is.
const CORE_REST: f32 = 1.25 * super::ribbon::REST;

/// What every part of a tail is drawn with: light added to the board,
/// its shape in `texture`, its brightness in `colour`. The variant the
/// hit wave and the Hype aura already use, so a song's first sustain
/// compiles nothing.
fn ribbon_material(colour: Color, texture: &Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: colour,
        base_color_texture: Some(texture.clone()),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    }
}

/// The resting look of a sustain's pale core.
fn core_material(pale: Color, line: &Handle<Image>) -> StandardMaterial {
    ribbon_material(super::ribbon::lit(pale, CORE_REST), line)
}

fn whammy_mesh(meshes: &mut Assets<Mesh>, template: &Handle<Mesh>) -> (Mesh3d, WhammyMesh) {
    let mesh = meshes
        .get(template)
        .expect("sustain template exists")
        .clone();
    let rest = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) => positions.clone(),
        _ => Vec::new(),
    };
    (
        Mesh3d(meshes.add(mesh)),
        WhammyMesh {
            shape: rest,
            bent: false,
            owned: true,
            own_material: false,
            rest: LinearRgba::BLACK,
        },
    )
}

fn deform_sustain_mesh(
    mesh: &mut Mesh,
    wave: &mut WhammyMesh,
    seconds: f32,
    depth: f32,
    lane_step: f32,
) {
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for (position, rest) in positions.iter_mut().zip(&wave.shape) {
            *position = *rest;
            position[0] += super::whammy::wave_offset(0.5 - rest[1], seconds, depth, lane_step);
        }
    }
    wave.bent = depth > 0.0;
}

/// Half the width of a tail's band, before the neck's spread: half
/// a gem, so a held chord's bands stay apart.
const TAIL_HALF_WIDTH: f32 = 0.088;
/// Half the width of the core on it.
const CORE_HALF_WIDTH: f32 = 0.028;

/// The pale core strip inside a sustain tail (instrument neck). Also
/// a tail — it scrolls, shrinks and greys with the tail — but the
/// held-tail throb must light it pale, not lane-coloured.
#[derive(Component)]
pub struct SustainCore;

/// The core's colour: the lane's, pulled most of the way to white.
#[must_use]
pub fn core_color(lane: &Lane, stage: crate::theme::Theme) -> Color {
    stage.lane_color(*lane).mix(&Color::WHITE, 0.7)
}

/// Where a sustain's remaining tail sits, and how long it still is.
///
/// Returns `None` once nothing is left to hold. Pure, because the
/// half-length offset is exactly the kind of arithmetic that has gone
/// wrong here before — the depth view once drew tails that stood
/// How brightly a sustain glows while it is being held, as a
/// multiplier on its resting emission.
///
/// A held sustain used to show only by getting shorter, which is the
/// one thing a player cannot watch: their eyes are at the hit line.
/// This gives the tail a fast throb so holding a note LOOKS like
/// playing one.
///
/// Fast enough to read as energy rather than as breathing, and never
/// reaching zero - a tail that blinks out would read as a dropped
/// hold, which is a different thing entirely.
#[must_use]
pub fn sustain_pulse(seconds: f64) -> f32 {
    const RATE_HZ: f64 = 7.0;
    let wave = (seconds * RATE_HZ * core::f64::consts::TAU).sin() * 0.5 + 0.5;
    1.6f32 + 2.4 * wave as f32
}

/// vertical while the lane leaned.
#[must_use]
pub fn sustain_tail_span(
    time_s: f64,
    sustain_s: f64,
    now: f64,
    scroll_speed: f32,
) -> Option<(f32, f32)> {
    let end_z = note_z(time_s + sustain_s - now, scroll_speed);
    // The head end is pinned to the hit line once the note has been
    // struck: the part that has already been played is gone, so the
    // tail runs from z = 0 back up the neck.
    let head_z = note_z(time_s - now, scroll_speed).min(0.0);
    let length = head_z - end_z;
    if length <= 0.0 {
        return None;
    }
    Some(((head_z + end_z) / 2.0, length))
}

/// One panel of the LED wall behind the stage.
#[derive(Component)]
pub struct LedPanel {
    /// The panel's own phase, so the wall ripples instead of
    /// slamming as one block.
    pub phase: f32,
    /// Resting scale (the pulse multiplies it).
    pub rest: f32,
}

/// The LED wall's scale pulse on the beat: a quick swell that never
/// dips below rest. Pure — the wall must breathe with the song, and
/// the arithmetic should be provable without a stage.
#[must_use]
pub fn led_pulse(beats: f32, phase: f32) -> f32 {
    let swing = (beats * core::f32::consts::PI + phase).sin().max(0.0);
    0.16f32.mul_add(swing, 1.0)
}

/// Swell the LED wall with the beat — transforms only: a per-frame
/// material write would re-upload the material every frame, the
/// exact waste the hype tint just got rid of.
pub fn pulse_led_wall(
    settings: Res<Settings>,
    game_clock: Res<GameClock>,
    time: Res<Time>,
    players: Query<&PlayerSession>,
    mut panels: Query<(&LedPanel, &mut Transform)>,
) {
    if !venue(&settings) || !settings.backdrop_motion {
        return;
    }
    let (Some(now), Some(player)) = (game_clock.song_time(&time), players.iter().next()) else {
        return;
    };
    let beats = player.session.track().tempo.beats_at(now) as f32;
    for (panel, mut transform) in &mut panels {
        let scale = panel.rest * led_pulse(beats, panel.phase);
        transform.scale = Vec3::new(scale, scale, 1.0);
    }
}

/// A piece of the venue behind the neck.
#[derive(Component)]
struct Venue;

/// One of the static haze sheets low in the room.
#[derive(Component)]
pub struct HazeSheet;

/// The band's warm key light (a spot from the front truss).
#[derive(Component)]
pub struct BandKey;

/// The neck is a reading surface: nothing on it casts a shadow and
/// nothing on it receives one — the right stack's shadow would
/// otherwise reach across the board around z −9..−12, and a note's
/// shadow on the board is noise. Every piece of the highway, the
/// notes included, wears this.
#[must_use]
pub fn on_the_neck() -> (NotShadowCaster, NotShadowReceiver) {
    (NotShadowCaster, NotShadowReceiver)
}

/// How far back the rear wall stands. Beyond the neck's far end, so
/// it can never occlude an approaching note.
const VENUE_BACK: f32 = -40.0;
/// Half the distance between the side walls.
///
/// It was 9 — a hall 18 units across, seen by a camera that shows 49
/// units at the walls' own depth on a 21:9 window. So the walls stood
/// inside the picture and everything beyond them was black, which is
/// what "die Begrenzung auf der horizontalen" and "die Lichter sind
/// an den Seiten abgeschnitten" both were. At 25 the walls sit just
/// outside the frame at their own depth and close the room further
/// back, where the eye reads them as the end of a hall rather than as
/// an edge. `the_room_is_wider_than_the_picture` pins it against the
/// camera.
const VENUE_SIDE: f32 = 25.0;

/// Build the room the neck sits in.
///
/// Before this, the 3D stage was a fretboard in a void: outside the
/// bed the screen was black, and the only thing in it was the 2D
/// sprite backdrop, which the stage camera renders BEHIND rather than
/// in front of — so it read as specks over the board.
///
/// This is deliberately simple geometry — walls, a truss, cones,
/// boxes — tinted from the active theme. There is no band and no
/// venue art, because every asset in this repository has to be
/// original or CC0, and a stage that reads as "a room with lights" is
/// what the space actually needs.
#[allow(clippy::too_many_arguments)] // every piece named
pub(super) fn spawn_venue(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    shapes: &crate::shapes::LaneShapes,
    surfaces: &crate::surfaces::StageSurfaces,
    stage: crate::theme::Theme,
    motion: bool,
) {
    let dark = stage.background.mix(&Color::BLACK, 0.35);
    // Deep, not grey. The first attempt lit the rear wall to roughly
    // the brightness of the fretboard, so it read as a blank screen
    // hung behind the vanishing point and flattened the contrast of
    // the notes furthest away.
    let backdrop = images.add(shaded_tile(128, backdrop_shade, false));
    let wall_material = materials.add(StandardMaterial {
        base_color: dark.mix(&Color::BLACK, 0.66).mix(&stage.accent, 0.06),
        perceptual_roughness: 0.95,
        ..default()
    });
    let backdrop_material = materials.add(StandardMaterial {
        base_color: dark.mix(&Color::BLACK, 0.50).mix(&stage.accent, 0.10),
        base_color_texture: Some(backdrop),
        perceptual_roughness: 0.95,
        ..default()
    });
    // The trusses: grey steel, brushed.
    let box_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.30, 0.31),
        metallic: 0.8,
        perceptual_roughness: 1.0,
        metallic_roughness_texture: Some(surfaces.metal_rough.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(6.0, 1.0)),
        ..default()
    });

    // Rear wall. Wide and tall enough to fill the frame at this
    // distance: at 45 units out with a 50° field of view the visible
    // height is roughly 42 units, so anything smaller shows its edges.
    let wall = meshes.add(Cuboid::new(90.0, 46.0, 0.6));
    commands.spawn((
        GameplayScreen,
        Stage3d,
        Venue,
        Mesh3d(wall),
        MeshMaterial3d(backdrop_material),
        Transform::from_xyz(0.0, 12.0, VENUE_BACK),
        RenderLayers::layer(STAGE_LAYER),
    ));

    // A stage floor. Everything here — speakers, barriers, crowd —
    // used to float over a void; a floor is also what the light
    // pools land on, and its faint sheen is what sells them.
    let floor = meshes.add(crate::surfaces::tangent_mesh(Mesh::from(Cuboid::new(
        90.0, 0.3, 64.0,
    ))));
    // Concrete beyond the riser: mostly fogged, but no longer a
    // void. It was mixed 75 % into black and left at roughness 0.9,
    // which is a surface nothing can land on — the coloured washes
    // that spill off the deck simply vanished at its edge. A little
    // more of the theme's own tone and a sealed-concrete sheen give
    // them somewhere to fall.
    let floor_material = materials.add(StandardMaterial {
        base_color: dark.mix(&Color::BLACK, 0.38).mix(&stage.accent, 0.035),
        base_color_texture: Some(surfaces.concrete_color.clone()),
        normal_map_texture: Some(surfaces.concrete_normal.clone()),
        metallic_roughness_texture: Some(surfaces.concrete_rough.clone()),
        perceptual_roughness: 1.0,
        metallic: 1.0,
        clearcoat: 0.10,
        clearcoat_perceptual_roughness: 0.72,
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(18.0, 12.0)),
        ..default()
    });
    commands.spawn((
        GameplayScreen,
        Stage3d,
        Venue,
        Mesh3d(floor),
        MeshMaterial3d(floor_material),
        Transform::from_xyz(0.0, -1.45, -18.0),
        RenderLayers::layer(STAGE_LAYER),
    ));

    // Haze (stage-realism plan P3): a few large, faint, additive
    // soft sheets low in the room. Static — the beams get a body to
    // live in at zero per-frame cost.
    let haze_quad = meshes.add(Rectangle::new(46.0, 12.0));
    let haze_material = materials.add(StandardMaterial {
        base_color: stage.accent.mix(&Color::WHITE, 0.3).with_alpha(0.045),
        base_color_texture: Some(shapes.soft_dot()),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let lite = lite_venue();
    let haze_sheets: &[(f32, f32, f32)] = if lite {
        &[]
    } else {
        &[(1.5, -36.0, 1.0), (2.5, -26.0, 0.8), (1.0, -17.0, 0.6)]
    };
    for &(y, z, width) in haze_sheets {
        commands.spawn((
            GameplayScreen,
            Stage3d,
            Venue,
            // A blended mesh casts a SOLID shadow in this Bevy; a
            // haze sheet that shadowed the floor would be a black
            // wall. Every ghost on the stage carries this.
            NotShadowCaster,
            HazeSheet,
            Mesh3d(haze_quad.clone()),
            MeshMaterial3d(haze_material.clone()),
            Transform::from_xyz(0.0, y, z).with_scale(Vec3::new(width, 1.0, 1.0)),
            RenderLayers::layer(STAGE_LAYER),
        ));
    }

    // The stage riser (P6): the highway STANDS on something — a
    // dark platform with a visible front edge, instead of a board
    // floating in the void.
    // Since 2026-09-26 the deck is black-painted stage panels (2 x 1 m,
    // the common staging module) with worn paint, gaffer tape and
    // joints — `surfaces::deck_*`. It was seventy-two narrow boards
    // tinted from the theme, and under a coloured wash they read as
    // purple stripes. The base colour is now NEUTRAL: the texture
    // carries the albedo (black paint, light-grey tape) and the light
    // carries the colour. The tile's own roughness/metallic rule
    // (scalars at 1.0).
    let riser = meshes.add(crate::surfaces::tangent_mesh(Mesh::from(Cuboid::new(
        DECK_WIDTH, 0.9, 30.0,
    ))));
    let riser_material = materials.add(StandardMaterial {
        base_color: DECK_BASE,
        base_color_texture: Some(surfaces.deck_color.clone()),
        normal_map_texture: Some(surfaces.deck_normal.clone()),
        metallic_roughness_texture: Some(surfaces.deck_rough.clone()),
        perceptual_roughness: 1.0,
        metallic: 1.0,
        // A stage deck is SEALED, and that is what the eye reads on
        // one: a lacquer layer over the wood with its own, much
        // sharper specular lobe. Without it the rig's spots land on
        // the boards as matte blotches; with it they are reflections
        // on a floor somebody maintains.
        //
        // The clearcoat lobe deliberately runs on the mesh's own flat
        // normal, not the boards' relief — that is what
        // `KHR_materials_clearcoat` prescribes without a clearcoat
        // normal map, and it is right here: the varnish is a smooth
        // sheet, so the reflections stay clean while the wood's
        // detail lives underneath them.
        clearcoat: DECK_CLEARCOAT,
        clearcoat_perceptual_roughness: DECK_CLEARCOAT_ROUGHNESS,
        // One tile is 4 x 4 m (two panels across, four along): five
        // across the twenty-metre deck, seven and a half along its
        // thirty.
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(
            DECK_WIDTH / DECK_TILE_METRES,
            30.0 / DECK_TILE_METRES,
        )),
        ..default()
    });
    commands.spawn((
        GameplayScreen,
        Stage3d,
        Venue,
        Mesh3d(riser),
        MeshMaterial3d(riser_material),
        Transform::from_xyz(0.0, -0.75, -14.0),
        RenderLayers::layer(STAGE_LAYER),
    ));
    // The deck's front lip: a steel edge where the platform ends.
    let lip = meshes.add(Cuboid::new(DECK_WIDTH, 0.08, 0.08));
    commands.spawn((
        GameplayScreen,
        Stage3d,
        Venue,
        Mesh3d(lip),
        MeshMaterial3d(box_material.clone()),
        Transform::from_xyz(0.0, -0.30, 1.0),
        RenderLayers::layer(STAGE_LAYER),
    ));

    // An LED wall instead of the old accent band (which read as a
    // stray red line and was removed on report): a grid of dim
    // emissive panels well above the horizon, swelling with the
    // beat. Two alternating tones so the wall has texture at rest;
    // the pulse is pure transform — no per-frame material writes.
    // The panels sit on a dark cabinet board, and each one carries
    // the LED-module dot matrix in its base AND emissive texture —
    // the pixel structure is what tells a screen from a lamp.
    let cabinet = meshes.add(Cuboid::new(38.0, 7.4, 0.2));
    let cabinet_material = materials.add(StandardMaterial {
        base_color: dark.mix(&Color::BLACK, 0.65),
        perceptual_roughness: 0.8,
        ..default()
    });
    commands.spawn((
        GameplayScreen,
        Stage3d,
        Venue,
        Mesh3d(cabinet),
        MeshMaterial3d(cabinet_material),
        Transform::from_xyz(0.0, 8.6, VENUE_BACK + 0.35),
        RenderLayers::layer(STAGE_LAYER),
    ));
    let panel = meshes.add(Cuboid::new(3.2, 1.5, 0.15));
    let panel_bright = materials.add(StandardMaterial {
        base_color: dark.mix(&stage.accent, 0.5),
        base_color_texture: Some(shapes.led_module()),
        emissive: stage.accent.to_linear() * 0.55,
        emissive_texture: Some(shapes.led_module()),
        perceptual_roughness: 0.6,
        ..default()
    });
    let panel_dim = materials.add(StandardMaterial {
        base_color: dark.mix(&stage.accent, 0.28),
        base_color_texture: Some(shapes.led_module()),
        emissive: stage.accent.to_linear() * 0.22,
        emissive_texture: Some(shapes.led_module()),
        perceptual_roughness: 0.7,
        ..default()
    });
    for &row in led_rows(lite) {
        for column in 0..9usize {
            let x = (column as f32 - 4.0) * 4.0;
            let y = 6.5 + row as f32 * 2.1;
            let checker = (row + column) % 2 == 0;
            commands.spawn((
                GameplayScreen,
                Stage3d,
                Venue,
                LedPanel {
                    // Phase runs outward from the middle, so the
                    // wall ripples from the centre like a wave.
                    phase: (column as f32 - 4.0).abs() * 0.55,
                    rest: 1.0,
                },
                Mesh3d(panel.clone()),
                MeshMaterial3d(if checker {
                    panel_bright.clone()
                } else {
                    panel_dim.clone()
                }),
                Transform::from_xyz(x, y, VENUE_BACK + 0.5),
                RenderLayers::layer(STAGE_LAYER),
            ));
        }
    }

    // Side walls, well outside the bed so they frame without crowding.
    let side = meshes.add(Cuboid::new(0.6, 30.0, 46.0));
    for sign in [-1.0f32, 1.0] {
        commands.spawn((
            GameplayScreen,
            Stage3d,
            Venue,
            Mesh3d(side.clone()),
            MeshMaterial3d(wall_material.clone()),
            Transform::from_xyz(sign * VENUE_SIDE, 6.0, VENUE_BACK / 2.0 + 4.0),
            RenderLayers::layer(STAGE_LAYER),
        ));
    }

    // Lighting truss overhead — LATTICE, not a stick (P5): two
    // chords with diagonal bracing, the way real rigs are built.
    // Long enough to cross the whole picture at [`VENUE_ASPECT`] and
    // still fit between the walls: a truss that stops inside the
    // frame is a row of lights that stops inside the frame.
    let truss_len = 2.0 * frame_half_width(super::rig::RIG_Z, VENUE_ASPECT) + 2.0;
    let chord = meshes.add(Cuboid::new(truss_len, 0.12, 0.12));
    let brace = meshes.add(Cuboid::new(0.08, 0.55, 0.08));
    let spawn_lattice =
        |commands: &mut Commands, materials_handle: &Handle<StandardMaterial>, y: f32, z: f32| {
            for dy in [0.0f32, 0.45] {
                commands.spawn((
                    GameplayScreen,
                    Stage3d,
                    Venue,
                    Mesh3d(chord.clone()),
                    MeshMaterial3d(materials_handle.clone()),
                    Transform::from_xyz(0.0, y + dy, z),
                    RenderLayers::layer(STAGE_LAYER),
                ));
            }
            let braces = 10;
            for i in 0..braces {
                let x = ((i as f32 + 0.5) / braces as f32 - 0.5) * truss_len;
                let lean = if i % 2 == 0 { 0.5 } else { -0.5 };
                commands.spawn((
                    GameplayScreen,
                    Stage3d,
                    Venue,
                    Mesh3d(brace.clone()),
                    MeshMaterial3d(materials_handle.clone()),
                    Transform::from_xyz(x, y + 0.225, z).with_rotation(Quat::from_rotation_z(lean)),
                    RenderLayers::layer(STAGE_LAYER),
                ));
            }
        };
    // From the rig's own constants, not a copy of them: the two
    // drifted apart once already, and a truss with its lamps hanging
    // somewhere else is not a truss.
    spawn_lattice(
        commands,
        &box_material,
        super::rig::RIG_Y + 0.1,
        super::rig::RIG_Z,
    );

    // The backline lattice (P4) belongs to the venue; every fixture
    // that hangs from either truss — mantle, lens AND a real light —
    // lives in `rig`.
    spawn_lattice(
        commands,
        &box_material,
        super::rig::BACKLINE_Y + 0.1,
        VENUE_BACK + 1.6,
    );
    super::rig::spawn_rig(
        commands,
        meshes,
        materials,
        shapes.beam_gradient(),
        shapes.soft_dot(),
        stage,
        dark,
        motion,
    );

    // The PA: two full stacks flanking the near end (`pa`), seated
    // on the deck, with real surfaces and drivers that stroke on
    // the beat.
    super::pa::spawn_stacks(commands, meshes, materials, surfaces, stage);

    // The barriers and the crowd live in `crowd`; they spawn once the
    // figure assets exist.
}

/// Push a colour toward full saturation by `amount` (0 = unchanged,
/// 1 = fully saturated), keeping its hue and lightness. Pure —
/// tested: a grey stays grey, and the result is never less saturated
/// than the input.
#[must_use]
pub fn saturate(color: Color, amount: f32) -> Color {
    let hsl: bevy::color::Hsla = color.into();
    // A grey carries no hue — HSL stores 0, which is red — so
    // pushing its saturation would INVENT a colour. The test for this
    // function found exactly that: a mid grey came back pure red.
    if hsl.saturation < 1e-3 {
        return color;
    }
    let target = (hsl.saturation + (1.0 - hsl.saturation) * amount.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    hsl.with_saturation(target).into()
}

/// The complementary stage tone: the accent's hue swung half the
/// wheel, keeping its lightness — the warm/cold opposition concert
/// light lives on. Pure — pinned.
#[must_use]
pub fn complementary(color: Color) -> Color {
    use bevy::color::Hue;
    Color::from(bevy::color::Hsla::from(color.to_srgba()).rotate_hue(180.0))
}

/// Set up camera, lights, the venue and the highway geometry.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI
pub fn setup_stage(
    mut commands: Commands,
    settings: Res<Settings>,
    layout: Res<HighwayLayout>,
    theme: Res<crate::theme::ActiveTheme>,
    players: Query<&PlayerIndex, With<PlayerSession>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    shapes: Res<crate::shapes::LaneShapes>,
    surfaces: Res<crate::surfaces::StageSurfaces>,
) {
    if !active(&settings) {
        return;
    }
    let stage = theme.0;

    // The camera sits behind and above the hit line, tilted down the
    // neck. This is the framing the genre settled on: close enough
    // that the receptors are large and readable, high enough that the
    // approaching notes separate instead of overlapping.
    let mut stage_camera = commands.spawn((
        GameplayScreen,
        Stage3d,
        Camera3d::default(),
        Camera {
            order: -1,
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: CAMERA_FOV,
            ..default()
        }),
        // Further back and higher than the first attempt: at 2.35/3.6
        // the nearest gems filled a third of the screen and the row of
        // receptors ran off both edges of the bed.
        Transform::from_translation(CAMERA_POS).looking_at(CAMERA_LOOK, Vec3::Y),
        RenderLayers::layer(STAGE_LAYER),
        // The window, or an offscreen screenshot run's image.
        crate::offscreen::home(crate::offscreen::current()),
    ));
    // Direct draws on Intel Macs: GPU culling and indirect draws cost
    // the 2015 MacBook's Radeon ~8 ms a frame (`bench::indirect_drawing`).
    if !crate::bench::indirect_drawing() {
        stage_camera.insert(bevy::render::view::NoIndirectDrawing);
    }
    // Ambient light is a component ON THE CAMERA in this Bevy
    // (`AmbientLight` requires `Camera`): spawned on its own entity,
    // as it was until 2026-09-07, it lit nothing and stood in the
    // world as a phantom camera. Half the accent, a touch under the
    // engine's white default — the room is dark by doctrine. The
    // tonemapper is the engine's default, stated so the contract is
    // written down.
    stage_camera.insert((
        AmbientLight {
            color: stage.accent.mix(&Color::WHITE, 0.5),
            brightness: 70.0,
            ..default()
        },
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
    ));
    // The grade: deeper shadows, more contrast and colour, inside the
    // tonemapping step that runs anyway (`grade.rs`).
    if venue(&settings) {
        stage_camera.insert(super::grade::Look::current().grading());
        // The room as the shiny things see it (`room_light.rs`).
        stage_camera.insert(super::room_light::room_light(&stage, &mut images));
    }
    // Bloom, and the Hdr it requires. Every camera on the window
    // must agree on HDR — an SDR 2D camera over an HDR stage camera
    // silently drops the stage's whole pass (the invisible-stage
    // bug). Both cameras carry it from birth now; while the note
    // style could be toggled at runtime a system had to keep them in
    // step, and that system was where the bug lived.
    stage_camera.insert((
        bevy::camera::Hdr,
        bevy::post_process::bloom::Bloom {
            intensity: 0.18,
            ..bevy::post_process::bloom::Bloom::NATURAL
        },
    ));
    // The far end of the neck fades into the venue's dark, so
    // notes emerge from it rather than from the crowd. Linear,
    // because a curve with a knee is a thing to tune by eye and
    // a line is a thing to state: the neck's last third (camera
    // distance ~21–31) darkens to about half, the back wall (~45)
    // recedes to a fifth. Never to full black, or the venue would
    // be a hole.
    stage_camera.insert(venue_fog(stage));

    // Key light down the neck plus a soft fill, so gems read as
    // spheres rather than flat discs.
    commands.spawn((
        GameplayScreen,
        Stage3d,
        DirectionalLight {
            // A club, not an exhibition hall: the key is just
            // enough to model the gems; the ROOM is allowed to
            // vanish into darkness (stage-realism plan P1).
            illuminance: 2_600.0,
            // The one shadow map on the stage: it grounds the
            // stacks, the barriers, the crowd and the band with a
            // single pass. The neck opts out (`on_the_neck`).
            shadow_maps_enabled: true,
            ..default()
        },
        // Two cascades: the first ends just past the stacks, the
        // second covers the crowd and the band and stops short of
        // the rear wall, which needs none.
        bevy::light::CascadeShadowConfigBuilder {
            num_cascades: 2,
            minimum_distance: 0.5,
            first_cascade_far_bound: 14.0,
            maximum_distance: 44.0,
            overlap_proportion: 0.2,
        }
        .build(),
        Transform::from_xyz(2.0, 6.0, 2.0).looking_at(Vec3::new(0.0, 0.0, -8.0), Vec3::Y),
        RenderLayers::layer(STAGE_LAYER),
    ));
    // Two coloured lamps from opposite sides. A white key light on
    // grey materials returns grey however many boxes are in the room:
    // measured, the venue sat at 0.13 brightness and 0.20 saturation,
    // which is "visible" rather than "lit".
    //
    // Both are RANGED so the room takes the light and the fretboard
    // does not — notes keep their contrast against the board, and
    // that is worth more than any amount of atmosphere.
    for (side, strength) in [(-1.0f32, 1.0f32), (1.0, 0.85)] {
        let tint = wash_colour(stage, side);
        commands.spawn((
            GameplayScreen,
            Stage3d,
            super::lightshow::VenueWash,
            PointLight {
                color: tint,
                intensity: 1_500_000.0 * strength,
                range: 34.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(side * 7.2, 6.5, -17.0),
            RenderLayers::layer(STAGE_LAYER),
        ));
    }
    // A soft fill on the crowd, so the ranks are not a black mass.
    commands.spawn((
        GameplayScreen,
        Stage3d,
        super::lightshow::VenueWash,
        PointLight {
            color: stage.background.mix(&Color::WHITE, 0.7),
            intensity: 350_000.0,
            range: 26.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 5.0, -26.0),
        RenderLayers::layer(STAGE_LAYER),
    ));
    // Two more fills, low and outboard, on the deck's back corners.
    //
    // Reported: the floor was gone at the back left and right. Two
    // reasons, and only one of them is light — the linear fog has
    // taken more than half of anything that far from the camera
    // (measured: 0.58 at the back corners), so what survives is
    // whatever the surface was lit to in the first place, and out
    // there past the stacks that was almost nothing. The fog itself
    // stays: notes emerging from it is a deliberate reading and a
    // pinned one. So the corners get their own light instead.
    //
    // Outboard of the barriers (x 2.9) and of the stacks, low enough
    // to graze the boards rather than wash the crowd, and dipping
    // under a strobe flash like every other wash in the room.
    for side in [-1.0f32, 1.0] {
        commands.spawn((
            GameplayScreen,
            Stage3d,
            super::lightshow::VenueWash,
            PointLight {
                color: stage.accent.mix(&stage.background, 0.55),
                // Measured on the first cut at 700 000: the back
                // corners came up from 22.1 to 24.8 (left) and 12.6
                // to 16.2 (right) out of 255 — real, and still too
                // dark to call the floor visible.
                intensity: 1_300_000.0,
                range: 30.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(back_fill_position(side)),
            RenderLayers::layer(STAGE_LAYER),
        ));
    }
    // The floor's side fills: the concrete outboard of the deck, so
    // the deck's edge is a step in a lit floor rather than the last
    // thing before darkness.
    for side in [-1.0f32, 1.0] {
        commands.spawn((
            GameplayScreen,
            Stage3d,
            super::lightshow::VenueWash,
            PointLight {
                color: stage.accent.mix(&stage.background, 0.6),
                intensity: 4_200_000.0,
                range: 60.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(side_fill_position(side)),
            RenderLayers::layer(STAGE_LAYER),
        ));
    }
    // The band's key: a warm spot from the front truss onto the
    // riser. Its axis passes well above the crowd's heads, so the
    // crowd stays the silhouette mass it is meant to be and the band
    // takes the light. (Replaces the band's own point light.)
    commands.spawn((
        GameplayScreen,
        Stage3d,
        BandKey,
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

    if venue(&settings) {
        spawn_venue(
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut images,
            &shapes,
            &surfaces,
            stage,
            settings.backdrop_motion,
        );
    }

    let board = images.add(board_texture());
    let bed = meshes.add(Cuboid::new(1.0, 0.06, HIGHWAY_LENGTH + HIGHWAY_BEHIND));
    // A round bar lying along the neck (a cylinder stood on its side),
    // not the flat strip it was: a flat top reflects the key light as
    // a uniform band, a round one as a single bright crown line.
    let rail = meshes.add(Cylinder::new(RAIL_RADIUS, HIGHWAY_LENGTH + HIGHWAY_BEHIND));
    // The decorated border sits OUTSIDE the bright rail, so it costs
    // no playfield: the rail still marks exactly where the neck ends.
    let trim = meshes.add(crate::surfaces::tangent_mesh(Mesh::from(Cuboid::new(
        TRIM_WIDTH,
        0.035,
        HIGHWAY_LENGTH + HIGHWAY_BEHIND,
    ))));
    let trim_texture = images.add(rail_texture(stage.id));
    let trim_normal = images.add(rail_normal(stage.id));
    // The contact shadow on the deck along both outer edges. It ends
    // at the deck's front lip (z = 1): past it there is no floor to
    // darken. ONE material for every strip, never written again.
    let contact_length = HIGHWAY_LENGTH + 1.0;
    let contact_centre = (1.0 - HIGHWAY_LENGTH) / 2.0;
    let contact_meshes = [
        meshes.add(contact_strip(-1.0, contact_length)),
        meshes.add(contact_strip(1.0, contact_length)),
    ];
    let contact_material = materials.add(StandardMaterial {
        base_color: Color::BLACK,
        base_color_texture: Some(images.add(contact_texture())),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let lane_strip = meshes.add(Cuboid::new(0.018, 0.012, HIGHWAY_LENGTH + HIGHWAY_BEHIND));
    // A ring, not a disc: with both drawn as discs a resting receptor
    // and an approaching note were the same shape.
    let receptor_mesh = meshes.add(Torus::new(GEM_RADIUS * 0.82, GEM_RADIUS * 1.12));
    let fill_mesh = meshes.add(Cylinder::new(GEM_RADIUS * 0.88, 0.03));
    // The housing the button sits in. A coloured ring on a bare board
    // reads as a drawn outline; a ring seated in a metal collar reads
    // as a thing you could press.
    let collar_mesh = meshes.add(Torus::new(GEM_RADIUS * 1.14, GEM_RADIUS * 1.46));
    // The ring on the board: the impact, saying WHERE.
    // A flat disc with the wave's shape in its texture
    // (`impact::ring_profile`): the mesh has no visible edge.
    let burst_mesh = meshes.add(super::gem::lathe(
        &[[GEM_RADIUS * 1.9, 0.0]],
        true,
        super::gem::LATHE_STEPS,
    ));
    let burst_texture = images.add(super::impact::ring_texture());
    let hit_bar = meshes.add(Cuboid::new(1.0, 0.02, 0.06));

    for index in &players {
        let player = index.0;
        let origin = layout.origin(player) * WORLD_PER_PIXEL;
        // A little wider than the lane span so the outer receptors
        // sit ON the neck rather than half off it.
        let width = layout.bed_width() * WORLD_PER_PIXEL * 1.18 * neck_spread(&layout);
        let centre = -HIGHWAY_LENGTH / 2.0 + HIGHWAY_BEHIND / 2.0;

        // The bed. Dark and slightly reflective so the lights and the
        // gems have something to sit on.
        //
        // Neon: light enough to read AS a fretboard — against a black
        // bed the gems floated in a void. Instrument: darker and
        // warmer, because on that neck the gems must be the brightest
        // thing and the grain texture gives the surface its presence.
        let board_base = instrument_board_color(stage);
        commands.spawn((
            GameplayScreen,
            Stage3d,
            on_the_neck(),
            Mesh3d(bed.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: board_base,
                base_color_texture: Some(board.clone()),
                // Tiled far more down the neck than across it, so the
                // grain runs the way a plank's does.
                uv_transform: bevy::math::Affine2::from_scale(Vec2::new(1.0, 26.0)),
                perceptual_roughness: 0.42,
                metallic: 0.2,
                // A reading surface: it mirrors the room barely at
                // all. At the default 0.5 the room's environment map
                // laid the rig over the board as a red haze and took
                // the notes' contrast with it.
                reflectance: 0.12,
                ..default()
            })),
            HypeTinted {
                player,
                base: board_base,
                base_glow: 0.0,
                glow_lift: 0.0,
                reach: 0.55,
            },
            Transform::from_xyz(origin, -0.03, centre).with_scale(Vec3::new(width, 1.0, 1.0)),
            RenderLayers::layer(STAGE_LAYER),
        ));

        // Rails down both edges. They frame the neck and, more
        // usefully, give the eye a fixed reference for how wide the
        // playfield is as it recedes. On the instrument neck they
        // keep the theme's colour but most of their glow goes: a
        // frame is read at the edge of vision, and a bright one pulls
        // the eye off the gems.
        // Neon: the rail IS the accent. Instrument: the rail is the
        // neck's binding — pale chrome with a trace of the theme —
        // and the theme's colour lives in the decorated trim outside
        // it. Measured with a coloured rail at 0.7 glow: still the
        // loudest line on the board.
        let (rail_base, rail_glow, trim_glow) =
            (string_color(stage).mix(&stage.accent, 0.3), 0.45, 0.32);
        for side in [-1.0f32, 1.0] {
            commands.spawn((
                GameplayScreen,
                Stage3d,
                on_the_neck(),
                Mesh3d(rail.clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: rail_base,
                    emissive: rail_base.to_linear() * rail_glow,
                    // Polished: the round bar only reads as chrome
                    // if its crown takes a tight highlight.
                    perceptual_roughness: 0.22,
                    metallic: 0.75,
                    ..default()
                })),
                HypeTinted {
                    player,
                    base: rail_base,
                    base_glow: rail_glow,
                    glow_lift: 0.8,
                    reach: 0.9,
                },
                Transform::from_xyz(origin + side * width / 2.0, RAIL_RADIUS - 0.004, centre)
                    .with_rotation(Quat::from_rotation_x(core::f32::consts::FRAC_PI_2)),
                RenderLayers::layer(STAGE_LAYER),
            ));

            // The decorated trim. Dimmer than the rail on purpose:
            // the border should be seen, the edge should be read.
            commands.spawn((
                GameplayScreen,
                Stage3d,
                on_the_neck(),
                Mesh3d(trim.clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: stage.accent.mix(&stage.background, 0.28),
                    base_color_texture: Some(trim_texture.clone()),
                    emissive: stage.accent.to_linear() * trim_glow,
                    emissive_texture: Some(trim_texture.clone()),
                    normal_map_texture: Some(trim_normal.clone()),
                    // Repeated far more down the neck than across it:
                    // the motif is a rhythm going away from you.
                    uv_transform: bevy::math::Affine2::from_scale(Vec2::new(1.0, TRIM_REPEATS)),
                    perceptual_roughness: 0.55,
                    metallic: 0.35,
                    ..default()
                })),
                HypeTinted {
                    player,
                    base: stage.accent.mix(&stage.background, 0.28),
                    base_glow: trim_glow,
                    glow_lift: 0.5,
                    reach: 0.9,
                },
                Transform::from_xyz(origin + side * (width / 2.0 + TRIM_OFFSET), 0.004, centre),
                RenderLayers::layer(STAGE_LAYER),
            ));

            // Where the neck meets the deck's light: a soft dark band
            // on the floor right outside the trim. The neck casts no
            // real shadow (it is a reading surface, `on_the_neck`), and
            // without this it floated over the panels.
            commands.spawn((
                GameplayScreen,
                Stage3d,
                on_the_neck(),
                Mesh3d(contact_meshes[usize::from(side > 0.0)].clone()),
                MeshMaterial3d(contact_material.clone()),
                Transform::from_xyz(
                    origin + side * neck_outer_edge(width),
                    STAGE_DECK_TOP + 0.004,
                    contact_centre,
                ),
                RenderLayers::layer(STAGE_LAYER),
            ));
        }

        // Dividers BETWEEN the lanes. Five coloured lines say where
        // the lanes are; a divider says where one ENDS, which is the
        // difference between a highway and five parallel wires. Kept
        // dimmer than the lane lines, or the board reads as a grid.
        // The dividers, strings and collars are never painted after
        // spawn (none is `HypeTinted`), so each kind shares ONE
        // material: fourteen identical materials per player were
        // fourteen bind groups and as many breaks in batching.
        let divider_material = materials.add(StandardMaterial {
            base_color: stage.background.mix(&Color::WHITE, 0.30),
            perceptual_roughness: 0.8,
            ..default()
        });
        let string_material = materials.add(StandardMaterial {
            base_color: string_color(stage),
            emissive: string_color(stage).to_linear() * 0.22,
            perceptual_roughness: 0.3,
            metallic: 0.7,
            ..default()
        });
        let collar_material = materials.add(StandardMaterial {
            base_color: stage.background.mix(&Color::WHITE, 0.30),
            perceptual_roughness: 0.30,
            metallic: 0.85,
            ..default()
        });
        for gap in 0..4 {
            let left = Lane::from_index(gap).expect("four gaps between five lanes");
            let right = Lane::from_index(gap + 1).expect("four gaps between five lanes");
            let middle = (lane_x(&layout, player, left) + lane_x(&layout, player, right)) / 2.0;
            commands.spawn((
                GameplayScreen,
                Stage3d,
                on_the_neck(),
                Mesh3d(lane_strip.clone()),
                MeshMaterial3d(divider_material.clone()),
                Transform::from_xyz(middle, 0.004, centre).with_scale(Vec3::new(0.6, 1.0, 1.0)),
                RenderLayers::layer(STAGE_LAYER),
            ));
        }

        // One strip per lane, which is what gives the neck its sense
        // of depth as it recedes. Neon: a glowing line in the lane's
        // colour. Instrument: a STRING — one pale metallic shade for
        // all five, barely emissive, so it catches the key light the
        // way a wound string does and says nothing about which lane
        // it is. That is the buttons' and the gems' job.
        for lane in Lane::ALL {
            let colour = stage.lane_color(lane);
            commands.spawn((
                GameplayScreen,
                Stage3d,
                on_the_neck(),
                // What a miss sets buzzing (`answer.rs`).
                super::answer::NeckString::at(player, lane, lane_x(&layout, player, lane)),
                Mesh3d(lane_strip.clone()),
                MeshMaterial3d(string_material.clone()),
                Transform::from_xyz(lane_x(&layout, player, lane), 0.005, centre),
                RenderLayers::layer(STAGE_LAYER),
            ));

            // The fill sits inside the ring and is what actually
            // shows a press.
            // The collar first, so the coloured ring sits inside it.
            // Deliberately NOT hype-tinted and NOT lane-coloured: it
            // is hardware, and hardware does not change colour when
            // the song does.
            commands.spawn((
                GameplayScreen,
                Stage3d,
                on_the_neck(),
                Mesh3d(collar_mesh.clone()),
                MeshMaterial3d(collar_material.clone()),
                Transform::from_xyz(lane_x(&layout, player, lane), 0.006, 0.0),
                RenderLayers::layer(STAGE_LAYER),
            ));
            commands.spawn((
                GameplayScreen,
                Stage3d,
                ReceptorFill { player, lane },
                on_the_neck(),
                Mesh3d(fill_mesh.clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: stage.background,
                    ..default()
                })),
                Transform::from_xyz(lane_x(&layout, player, lane), 0.018, 0.0),
                RenderLayers::layer(STAGE_LAYER),
            ));
            // The burst, parked invisible until a note lands.
            commands.spawn((
                GameplayScreen,
                Stage3d,
                HitBurst {
                    player,
                    lane,
                    life: 0.0,
                },
                on_the_neck(),
                Mesh3d(burst_mesh.clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: colour.with_alpha(0.0),
                    base_color_texture: Some(burst_texture.clone()),
                    alpha_mode: AlphaMode::Add,
                    unlit: true,
                    ..default()
                })),
                Transform::from_xyz(lane_x(&layout, player, lane), 0.035, 0.0)
                    .with_scale(Vec3::splat(0.01)),
                RenderLayers::layer(STAGE_LAYER),
            ));
            // The flame, parked flat until a note lands on this fret.
            // The neon stage's cone; the instrument neck lights the
            // layered flame in `super::flame` instead.
            commands.spawn((
                GameplayScreen,
                Stage3d,
                Receptor3d { player, lane },
                on_the_neck(),
                Mesh3d(receptor_mesh.clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: colour,
                    emissive: colour.to_linear() * 0.35,
                    perceptual_roughness: 0.35,
                    ..default()
                })),
                Transform::from_xyz(lane_x(&layout, player, lane), 0.02, 0.0),
                RenderLayers::layer(STAGE_LAYER),
            ));
        }

        // The hit line itself.
        commands.spawn((
            GameplayScreen,
            Stage3d,
            on_the_neck(),
            Mesh3d(hit_bar.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::WHITE,
                emissive: LinearRgba::rgb(
                    HIT_LINE_GLOW,
                    HIT_LINE_GLOW,
                    HIT_LINE_GLOW * HIT_LINE_COOL,
                ),
                ..default()
            })),
            // Just inside the bed and lifted clear of it. It used to
            // run 12 % WIDER, so that it read as one line rather than
            // a pair of stubs beside the receptors — but past the
            // neck's edge it had nothing to lie on, and the two ends
            // hung in the air as the brightest thing in the frame
            // ("die weißen elemente stören", with arrows at exactly
            // those two stubs). Ending inside the rail keeps the line
            // continuous behind the receptors, which was the point,
            // and puts it back on the neck.
            Transform::from_xyz(origin, 0.014, 0.0).with_scale(Vec3::new(
                width * HIT_LINE_WIDTH,
                1.0,
                1.6,
            )),
            RenderLayers::layer(STAGE_LAYER),
        ));
    }
}

/// Press and hit feedback for the 3D receptors.
///
/// The same two decays the 2D stage animates — how hard the fret is
/// held and how recently a note landed — expressed in geometry and
/// emission instead of sprite colour, so both views say the same
/// thing in their own vocabulary.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // Bevy system: params are DI
pub fn update_receptors(
    time: Res<Time>,
    settings: Res<Settings>,
    theme: Res<crate::theme::ActiveTheme>,
    star: Res<super::starpower::StarPower>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut feedback: MessageReader<super::SessionFeedback>,
    // Disjoint by construction: the receptor ring and the burst both
    // want &mut Transform, and Bevy rejects overlapping mutable
    // access rather than risking aliasing. The Without filters are
    // what make the two provably different sets.
    mut receptors: Query<
        (
            &Receptor3d,
            &mut Transform,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Without<HitBurst>,
    >,
    mut fills: Query<(&ReceptorFill, &MeshMaterial3d<StandardMaterial>)>,
    mut bursts: Query<
        (
            &mut HitBurst,
            &mut Transform,
            &mut Visibility,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Without<Receptor3d>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: Local<Vec<(usize, Lane, f32, f32)>>,
    mut springs: Local<Vec<super::impact::Spring>>,
    mut heat: ResMut<FretHeat>,
) {
    if !active(&settings) {
        return;
    }
    // Which frets were struck this frame, and how cleanly.
    let mut struck: Vec<(usize, Lane, f32)> = Vec::new();
    for message in feedback.read() {
        let beatbyte_core::SessionEvent::NoteHit {
            event_index,
            judgment,
            ..
        } = message.event
        else {
            continue;
        };
        let Some((_, player)) = players
            .iter()
            .find(|(index, _)| index.0 == message.player_index)
        else {
            continue;
        };
        let Some(event) = player.session.track().events().get(event_index) else {
            continue;
        };
        let force = match judgment {
            beatbyte_core::Judgment::Perfect => 1.0,
            beatbyte_core::Judgment::Great => 0.8,
            _ => 0.62,
        };
        for lane in event.lanes.iter() {
            struck.push((message.player_index, lane, force));
        }
    }

    // Which frets are mid-sustain. A held note is not merely a
    // pressed fret: the strike is still happening, so its feedback
    // has to keep running for as long as the key is down.
    let mut sustaining: Vec<(usize, Lane)> = Vec::new();
    for (index, player) in &players {
        let Some(event_index) = player.session.active_sustain() else {
            continue;
        };
        let Some(event) = player.session.track().events().get(event_index) else {
            continue;
        };
        for lane in event.lanes.iter() {
            sustaining.push((index.0, lane));
        }
    }
    let holds =
        |player: usize, lane: Lane| sustaining.iter().any(|(p, l)| *p == player && *l == lane);

    let delta = time.delta_secs();
    let now = time.elapsed_secs();
    // Press/hit per fret, collected once so the fill and the burst
    // read exactly the numbers the ring does.
    let mut remembered: Vec<(usize, Lane, f32, f32)> = Vec::new();
    for (receptor, mut transform, material) in &mut receptors {
        let held = players
            .iter()
            .find(|(index, _)| index.0 == receptor.player)
            .is_some_and(|(_, player)| player.session.held().contains(receptor.lane));

        let slot = state
            .iter()
            .position(|(p, l, _, _)| *p == receptor.player && *l == receptor.lane)
            .unwrap_or_else(|| {
                state.push((receptor.player, receptor.lane, 0.0, 0.0));
                state.len() - 1
            });
        if springs.len() < state.len() {
            springs.resize(state.len(), super::impact::Spring::default());
        }
        let spring = &mut springs[slot];
        let (_, _, press, hit) = &mut state[slot];
        let rate = if held { 26.0 } else { 13.0 };
        let target = if held { 1.0 } else { 0.0 };
        *press += (target - *press) * (rate * delta).min(1.0);
        if let Some((_, _, force)) = struck
            .iter()
            .find(|(p, l, _)| *p == receptor.player && *l == receptor.lane)
        {
            *hit = hit.max(*force);
            spring.strike(*force);
        }
        spring.advance(delta);
        *hit = (*hit - 7.5 * delta).max(0.0);
        // While the hold runs, the strike is held ALIVE and breathing
        // rather than pinned: a constant maximum would be a static
        // bright ring, which is a state, not an animation.
        if holds(receptor.player, receptor.lane) {
            let breath = 0.22f32.mul_add((now * SUSTAIN_PULSE_HZ).sin(), SUSTAIN_HIT_FLOOR);
            *hit = hit.max(breath);
        }
        let (press, hit) = (*press, *hit);

        // Pressed frets sink into the neck; a hit makes one jump.
        transform.translation.y = 0.045f32.mul_add(-press, 0.02) + 0.06 * hit;
        // …and the strike squashes it flat and wide, and it rings out
        // past its rest shape before it settles (`impact::Spring`).
        let size = 0.18f32.mul_add(hit, 1.0) + 0.08 * press;
        let (across, up) = spring.scale();
        transform.scale = Vec3::new(size * across, size * up, size * across);

        {
            let colour = theme.0.lane_color(receptor.lane);
            // The hit line flares with the phrase, which is where the
            // energy actually went in — the one spatial part of the
            // impulse.
            let flare = star.neck(receptor.player) * settings.fx_intensity.clamp(0.0, 1.0);
            let glow = 4.5f32.mul_add(press, 0.4) + 9.0f32.mul_add(hit, STAR_RECEPTOR_GLOW * flare);
            paint_if_changed(
                &mut materials,
                &material.0,
                colour.mix(&Color::WHITE, 0.6f32.mul_add(hit, 0.5 * flare)),
                colour.to_linear() * glow,
            );
        }
        remembered.push((receptor.player, receptor.lane, press, hit));
    }
    // Publish the same numbers for the flame system.
    heat.0.clear();
    for &(player, lane, press, hit) in &remembered {
        heat.0.push(FretHeatEntry {
            player,
            lane,
            press,
            hit,
            held: holds(player, lane),
        });
    }

    // The fill is what makes a press unmistakable: the button goes
    // SOLID, not merely brighter. The thin ring alone was the same
    // mistake the 2D stage already made once with a soft halo.
    for (fill, fill_material) in &mut fills {
        let Some((_, _, press, hit)) = remembered
            .iter()
            .find(|(p, l, _, _)| *p == fill.player && *l == fill.lane)
        else {
            continue;
        };
        let colour = theme.0.lane_color(fill.lane);
        paint_if_changed(
            &mut materials,
            &fill_material.0,
            theme
                .0
                .background
                .mix(&colour, *press)
                .mix(&Color::WHITE, *hit),
            colour.to_linear() * 3.2f32.mul_add(*press, 8.0 * hit),
        );
    }

    // The burst: a flat ring of light spreading ACROSS the board from
    // the fret and gone in about a fifth of a second — the genre's
    // flame, which is what tells you the note actually landed.
    for (mut burst, mut burst_transform, mut burst_visibility, burst_material) in &mut bursts {
        if holds(burst.player, burst.lane) {
            // A sustained hold re-blooms instead of dying: the ring
            // spreads, fades, and starts again about three times a
            // second, so the fret reads as still burning. The one-shot
            // path below would just decay to nothing under the key.
            burst.life -= SUSTAIN_BLOOM_RATE * delta;
            if burst.life <= 0.12 {
                burst.life = 0.9;
            }
        } else {
            if let Some((_, _, _, hit)) = remembered
                .iter()
                .find(|(p, l, _, _)| *p == burst.player && *l == burst.lane)
                && *hit > burst.life
            {
                burst.life = *hit;
            }
            burst.life = (burst.life - 5.0 * delta).max(0.0);
        }
        // A spent ring has alpha and glow 0, yet a large additive disc
        // was still drawn and rescaled every frame. Hidden until the
        // next hit, shown again before this frame's writes.
        let wanted = if burst.life > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *burst_visibility != wanted {
            *burst_visibility = wanted;
        }
        if burst.life <= 0.0 {
            continue;
        }
        let spread = super::impact::ring_spread(burst.life);
        burst_transform.scale = Vec3::new(spread, 1.0, spread);
        // Unlit and additive: the base colour is all that is drawn, so
        // the wave's heat and its fade both live there.
        paint_if_changed(
            &mut materials,
            &burst_material.0,
            super::impact::ring_colour(
                theme.0.lane_color(burst.lane),
                burst.life,
                settings.fx_intensity,
                settings.reduced_flashing,
            ),
            LinearRgba::BLACK,
        );
    }
}

/// Take hit notes off the board and grey out missed ones.
///
/// Without this a struck note simply kept flying at the camera, which
/// is the opposite of what a hit should look like: the note has to
/// VANISH at the line, and the burst is what is left of it.
pub fn apply_note_events(
    mut commands: Commands,
    settings: Res<Settings>,
    assets: Option<Res<NoteAssets>>,
    mut feedback: MessageReader<super::SessionFeedback>,
    notes: Query<(Entity, &Note3d, Has<SustainTail3d>)>,
) {
    if !active(&settings) {
        return;
    }
    let Some(assets) = assets else {
        return;
    };
    for message in feedback.read() {
        let (event_index, hit) = match message.event {
            beatbyte_core::SessionEvent::NoteHit { event_index, .. } => (event_index, true),
            beatbyte_core::SessionEvent::NoteMissed { event_index } => (event_index, false),
            _ => continue,
        };
        for (entity, note, is_tail) in &notes {
            if note.player != message.player_index || note.event_index != event_index {
                continue;
            }
            if hit {
                // The tail stays. Despawning it here was why holding a
                // long note looked dead in this view: the whole note
                // vanished at the strike, including the part the
                // player had not played yet, so there was nothing
                // left to animate while the key was down.
                if is_tail {
                    continue;
                }
                commands.entity(entity).despawn();
            } else {
                // Swap the HANDLE, never the material behind it.
                let grey = if is_tail {
                    &assets.missed_tail
                } else {
                    &assets.missed_material
                };
                commands.entity(entity).insert(MeshMaterial3d(grey.clone()));
            }
        }
    }
}

/// Lay bar lines across the neck, one per bar of the song.
pub fn spawn_fret_bars(
    mut commands: Commands,
    settings: Res<Settings>,
    layout: Res<HighwayLayout>,
    song: Res<crate::boot::LoadedSong>,
    players: Query<&PlayerIndex, With<PlayerSession>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !active(&settings) {
        return;
    }
    // Every beat as the chart's grid has it — tracked where the
    // analysis tracked it, so the frets stay on a live drummer; the
    // constant grid where there is none.
    let marks = song.chart.beat_marks();
    // Heavier than the first pass: a bar line is what gives the neck
    // its ruled, instrument-like surface, and at 0.045 deep it read as
    // a scratch rather than a fret.
    let mesh = meshes.add(fret_wire_mesh());
    // One material per FADE LEVEL, shared by every bar on that level.
    // Each bar used to own a material written every frame, and every
    // write is a fresh upload and bind group: forty of them a frame
    // were part of the fixed cost the 2015 MacBook could not pay. A
    // bar now changes HANDLE when it crosses a level, which costs
    // nothing on the GPU side.
    let pool = FretBarMaterials(
        (0..FRET_FADE_LEVELS)
            .map(|level| materials.add(fret_bar_material(fade_of_level(level))))
            .collect(),
    );
    for index in &players {
        let origin = layout.origin(index.0) * WORLD_PER_PIXEL;
        let width = layout.bed_width() * WORLD_PER_PIXEL * 1.18 * neck_spread(&layout);
        for &(t, downbeat) in &marks {
            commands.spawn((
                GameplayScreen,
                Stage3d,
                FretBar {
                    time_s: t,
                    downbeat,
                },
                on_the_neck(),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(pool.0[0].clone()),
                // Parked off-screen until the scroll system places it.
                Transform::from_xyz(origin, FRET_WIRE_Y, -900.0).with_scale(Vec3::new(
                    width,
                    1.0,
                    if downbeat { 1.0 } else { OFFBEAT_DEPTH },
                )),
                RenderLayers::layer(STAGE_LAYER),
            ));
        }
    }
    commands.insert_resource(pool);
}

/// Write a material's two animated colours only when they differ from
/// what it already holds. `Assets::get_mut` marks the asset changed
/// whether or not anything moved, and every changed material is
/// prepared and uploaded again: a receptor at rest wrote the same
/// numbers sixty times a second.
pub(crate) fn paint_if_changed(
    materials: &mut Assets<StandardMaterial>,
    handle: &Handle<StandardMaterial>,
    base_color: Color,
    emissive: LinearRgba,
) -> bool {
    let unchanged = materials
        .get(handle)
        .is_some_and(|m| m.base_color == base_color && m.emissive == emissive);
    if unchanged {
        return false;
    }
    if let Some(mut surface) = materials.get_mut(handle) {
        surface.base_color = base_color;
        surface.emissive = emissive;
        return true;
    }
    false
}

/// How many fade levels the bar lines are drawn with. Sixty-four
/// steps of an alpha that tops out at 0.85 are 0.013 apart — below
/// what a thin line on a dark neck can show.
const FRET_FADE_LEVELS: usize = 64;

/// The shared bar-line materials, one per fade level (index 0 is
/// fully transparent).
#[derive(Resource)]
pub struct FretBarMaterials(Vec<Handle<StandardMaterial>>);

/// The fade (0..=1) a level stands for.
fn fade_of_level(level: usize) -> f32 {
    level as f32 / (FRET_FADE_LEVELS - 1) as f32
}

/// The level nearest to a fade, clamped into range.
fn level_of_fade(fade: f32) -> usize {
    ((fade.clamp(0.0, 1.0) * (FRET_FADE_LEVELS - 1) as f32).round() as usize)
        .min(FRET_FADE_LEVELS - 1)
}

/// How deep a bar's wire is along the neck, in world units.
const FRET_WIRE_DEPTH: f32 = 0.085;
/// How tall the wire is from foot to crown: its lower half is sunk
/// into the board, as a fret's tang is.
const FRET_WIRE_HEIGHT: f32 = 0.034;
/// Where the wire's axis lies above the board's top.
const FRET_WIRE_Y: f32 = 0.004;

/// A fret wire: a round bar lying across the neck, one unit wide,
/// flattened to a low crown. Until 0.20.7 a bar line was a flat box,
/// and a flat top returns the key light as an even grey band; a crown
/// returns it as one bright line that travels with the bar. Position,
/// normal, uv — the neck's vertex layout.
#[must_use]
pub fn fret_wire_mesh() -> Mesh {
    Cylinder::new(0.5, 1.0)
        .mesh()
        .resolution(12)
        .segments(1)
        .build()
        .rotated_by(Quat::from_rotation_z(core::f32::consts::FRAC_PI_2))
        .scaled_by(Vec3::new(1.0, FRET_WIRE_HEIGHT, FRET_WIRE_DEPTH))
}

/// A bar line at one strength: the colours `move_fret_bars` wrote per
/// bar before the levels existed.
fn fret_bar_material(strength: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(0.75, 0.78, 0.85, strength * 0.85),
        emissive: LinearRgba::rgb(0.35, 0.36, 0.42) * strength,
        // Polished metal: the round crown answers the key light with
        // one bright line. The emissive is what the wire shows where
        // no light reaches it — what the flat bar showed everywhere.
        // Half metal: at 0.9 the wire lost what the room's light gave
        // the flat bar and photographed as a thin dark thread wherever
        // the highlight was not.
        perceptual_roughness: 0.3,
        metallic: 0.45,
        alpha_mode: AlphaMode::Blend,
        ..default()
    }
}

/// Scroll the bar lines with the song, and fade them with distance so
/// a wall of equal-strength lines near the horizon does not read as
/// clutter.
pub fn move_fret_bars(
    settings: Res<Settings>,
    game_clock: Res<GameClock>,
    time: Res<Time>,
    pool: Option<Res<FretBarMaterials>>,
    mut bars: Query<(
        &FretBar,
        &mut Transform,
        &mut MeshMaterial3d<StandardMaterial>,
        &mut Visibility,
    )>,
) {
    if !active(&settings) {
        return;
    }
    let Some(pool) = pool else {
        return;
    };
    let Some(now) = game_clock.visual_time(&time, &settings) else {
        return;
    };
    for (bar, mut transform, mut material, mut visibility) in &mut bars {
        let z = note_z(bar.time_s - now, settings.scroll_speed);
        // Beyond the drawn highway there is nothing to see, and a
        // hundred bars stacked at the vanishing point read as a solid
        // wedge rather than as depth.
        let distance = -z;
        let visible = (-1.0..HIGHWAY_LENGTH).contains(&distance);
        // A hidden bar is not moved: the song has a bar per beat, and
        // writing every one of them each frame marked hundreds of
        // transforms changed for propagation and extraction. It is
        // placed again the frame it comes back into view.
        if visible || *visibility != Visibility::Hidden {
            transform.translation.z = z;
        }
        let wanted = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != wanted {
            *visibility = wanted;
        }
        if !visible {
            continue;
        }
        // Full strength close by, gone by the far end.
        let fade = (1.0 - (distance / HIGHWAY_LENGTH).clamp(0.0, 1.0)).powf(1.6);
        let weight = if bar.downbeat { 1.0 } else { OFFBEAT_WEIGHT };
        let handle = &pool.0[level_of_fade(fade * weight)];
        if material.0 != *handle {
            material.0 = handle.clone();
        }
    }
}

/// The outline of a five-point star in the XZ plane: alternating
/// outer and inner vertices, counter-clockwise, starting at the top
/// point (−Z, toward the vanishing point). Pure — the star is the
/// genre's star-power marking, and its geometry should be provable
/// without a GPU.
fn star_outline(points: usize, outer: f32, inner: f32) -> Vec<[f32; 2]> {
    let count = points * 2;
    (0..count)
        .map(|i| {
            let radius = if i % 2 == 0 { outer } else { inner };
            let angle =
                core::f32::consts::TAU * (i as f32) / (count as f32) - core::f32::consts::FRAC_PI_2;
            [radius * angle.cos(), radius * angle.sin()]
        })
        .collect()
}

/// A flat five-point star plate, face up (+Y). Only the top face is
/// built: at the stage camera's angle the underside of a 0.05-unit
/// plate is never seen, and half the triangles is half the cost.
fn star_mesh(outer: f32, inner: f32) -> Mesh {
    use bevy::mesh::{Indices, PrimitiveTopology};
    let outline = star_outline(5, outer, inner);
    let mut positions: Vec<[f32; 3]> = vec![[0.0, 0.0, 0.0]];
    positions.extend(outline.iter().map(|[x, z]| [*x, 0.0, *z]));
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [0.5 + p[0] / (2.0 * outer), 0.5 + p[2] / (2.0 * outer)])
        .collect();
    let rim = outline.len() as u32;
    let mut indices: Vec<u32> = Vec::with_capacity(outline.len() * 3);
    for i in 0..rim {
        // Fan from the centre; wound so the +Y face is the front.
        indices.extend([0, 1 + (i + 1) % rim, 1 + i]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// Reusable geometry and materials for the 3D notes, built once.
#[derive(Resource)]
pub struct NoteAssets {
    gem: Handle<Mesh>,
    rim: Handle<Mesh>,
    hopo: Handle<Mesh>,
    hopo_rim: Handle<Mesh>,
    sustain: Handle<Mesh>,
    /// The star plate a phrase note wears under its gem — the
    /// genre's star-power marking (star-shaped gems), in place of
    /// the round rim.
    star_rim: Handle<Mesh>,
    /// The white centre on the instrument neck's gems: the genre's
    /// button marking, which the 2D views carry and the 3D gem did
    /// not. `None` on the neon neck, whose gems are its own.
    centre: Option<Handle<Mesh>>,
    /// The HOPO's centre, larger than the strum note's: in the genre
    /// the big white cap IS what says "no strum needed".
    hopo_centre: Option<Handle<Mesh>>,
    /// The black ring on a strum note's face, around its centre —
    /// the strum note's mark. HOPOs have none.
    face_ring: Option<Handle<Mesh>>,
    face_ring_material: Handle<StandardMaterial>,
    centre_material: Handle<StandardMaterial>,
    /// A brighter core strip inside a sustain tail, instrument neck
    /// only — the held note's own light, running down its rail.
    sustain_core: Option<Handle<Mesh>>,
    /// A tail's band: two rails and a fill (`ribbon::band_texture`).
    tail_band: Handle<Image>,
    /// A waiting tail's core: one soft line.
    tail_line: Handle<Image>,
    /// A held tail's core: the line with pulses running down it.
    tail_pulse: Handle<Image>,
    missed_material: Handle<StandardMaterial>,
    /// What a missed or dropped TAIL switches to: a grey ghost of its
    /// band. The notes' grey is a lit solid, which on a flat strip is
    /// a hard grey bar.
    missed_tail: Handle<StandardMaterial>,
    rim_material: Handle<StandardMaterial>,
    hype_rim_material: Handle<StandardMaterial>,
    lane_material: Vec<Handle<StandardMaterial>>,
}

/// Build the note assets when the stage comes up.
pub fn setup_note_assets(
    mut commands: Commands,
    settings: Res<Settings>,
    layout: Res<HighwayLayout>,
    theme: Res<crate::theme::ActiveTheme>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if !active(&settings) {
        return;
    }
    let face = images.add(shaded_tile(64, gem_shade, false));
    // The genre's gem is a flat BUTTON lying on the fretboard — a
    // coloured disc inside a dark rim — not a floating sphere. Seen
    // from the player's angle it reads as an ellipse, which is what
    // makes a five-lane row scannable at speed.
    // The gem radius is a world-unit constant, so widening the neck
    // without it would leave the notes undersized in their own lanes.
    let gem = GEM_RADIUS * neck_spread(&layout);
    let tail_band = images.add(super::ribbon::band_texture());
    commands.insert_resource(NoteAssets {
        // Turned bodies, not cylinders: a bevelled cap in a collar
        // with a sloped flank (`gem.rs`).
        gem: meshes.add(super::gem::cap_mesh(gem, 0.055)),
        rim: meshes.add(super::gem::collar_mesh(gem, gem * 1.16, 0.042)),
        centre: { Some(meshes.add(Cylinder::new(centre_radius(gem, false), 0.02))) },
        hopo_centre: { Some(meshes.add(Cylinder::new(centre_radius(gem, true), 0.02))) },
        face_ring: {
            let (inner, outer) = face_ring_radii(gem);
            Some(meshes.add(Annulus::new(inner, outer)))
        },
        // Unlit: a lit near-black picks up the key light and the
        // cap's bloom and came back as dark orange (measured ~100 of
        // 255 beside a 207 cap). The ring is the strum note's mark;
        // it has to read black under every light.
        face_ring_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.01, 0.01, 0.012),
            unlit: true,
            ..default()
        }),
        // Emissive white, not lit white: a lit disc would take the
        // lane's colour from the light bouncing off the cap around
        // it and read as a paler patch of the same colour.
        centre_material: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::rgb(3.0, 3.0, 2.8),
            perceptual_roughness: 0.4,
            ..default()
        }),
        // A HOPO is smaller and reads as a different object, the way
        // the 2D views distinguish it.
        hopo: meshes.add(super::gem::cap_mesh(gem, 0.05)),
        hopo_rim: meshes.add(super::gem::collar_mesh(gem, gem * 1.16, 0.04)),
        // Flat bands on the board, not rods: see `ribbon`.
        sustain: meshes.add(super::ribbon::strip_mesh(
            TAIL_HALF_WIDTH * neck_spread(&layout),
            super::ribbon::SEGMENTS,
        )),
        sustain_core: Some(meshes.add(super::ribbon::strip_mesh(
            CORE_HALF_WIDTH * neck_spread(&layout),
            super::ribbon::SEGMENTS,
        ))),
        tail_line: images.add(super::ribbon::line_texture()),
        tail_pulse: images.add(super::ribbon::pulse_texture()),
        missed_tail: materials.add(ribbon_material(super::ribbon::dead(), &tail_band)),
        tail_band,
        star_rim: meshes.add(star_mesh(gem * 1.62, gem * 0.82)),
        // ONE grey material that missed notes switch TO. Repainting
        // the lane's own material instead turned every note in that
        // lane black for the rest of the song, because they all share
        // the handle — which is exactly what happened.
        missed_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.26, 0.26, 0.29),
            perceptual_roughness: 0.8,
            ..default()
        }),
        // Dark metal, and not polished: the collar's flank should
        // carry a soft run of light, and bright smooth metal under
        // the rig blooms into fairy lights.
        rim_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.17, 0.17, 0.19),
            perceptual_roughness: 0.42,
            // Mostly a dielectric: with no environment to mirror, a
            // full metal has nothing to show and renders black.
            metallic: 0.3,
            ..default()
        }),
        // A note inside an energy phrase wears a lit rim instead of a
        // dark one. The FACE keeps its lane colour, because the fret
        // to press is the one thing the marking must never obscure.
        hype_rim_material: materials.add(StandardMaterial {
            base_color: palette::HYPE,
            emissive: palette::HYPE.to_linear() * 3.0,
            perceptual_roughness: 0.3,
            metallic: 0.5,
            ..default()
        }),
        lane_material: Lane::ALL
            .iter()
            .map(|lane| {
                let colour = saturate(theme.0.lane_color(*lane), 0.35);
                materials.add(StandardMaterial {
                    base_color: colour,
                    base_color_texture: Some(face.clone()),
                    // The face has to modulate the EMISSIVE too. A
                    // gem's look is dominated by its glow, so a
                    // base-colour texture alone is invisible: measured,
                    // it flattened the gem instead of shaping it —
                    // brightness across the disc fell from a span of
                    // 50 to 10.
                    emissive_texture: Some(face.clone()),
                    // Emissive is what makes a gem glow through the
                    // bloom pass instead of merely being lit.
                    emissive: colour.to_linear() * 2.2,
                    // Polished, so the key light down the neck leaves
                    // a highlight on the gem's face. Without it a gem
                    // is an evenly lit disc — a sticker on the board
                    // rather than an object on it.
                    perceptual_roughness: 0.16,
                    metallic: 0.55,
                    reflectance: 0.6,
                    ..default()
                })
            })
            .collect(),
    });
}

/// Spawn 3D geometry for notes coming into view.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI
pub fn spawn_due_notes(
    mut commands: Commands,
    mut players: Query<(&PlayerIndex, &mut PlayerSession)>,
    layout: Res<HighwayLayout>,
    game_clock: Res<GameClock>,
    time: Res<Time>,
    settings: Res<Settings>,
    assets: Option<Res<NoteAssets>>,
    theme: Res<crate::theme::ActiveTheme>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut looks: Local<SustainLooks>,
) {
    if !active(&settings) {
        return;
    }
    let (Some(now), Some(assets)) = (game_clock.visual_time(&time, &settings), assets) else {
        return;
    };
    for (index, mut player) in &mut players {
        while player.spawn_cursor < player.session.track().events().len() {
            let cursor = player.spawn_cursor;
            let event = player.session.track().events()[cursor];
            if event.time_s > now + super::SPAWN_LOOKAHEAD_S {
                break;
            }
            let z = note_z(event.time_s - now, settings.scroll_speed);
            // Notes inside an energy phrase are marked. The chart has
            // carried `phrases` all along and `complete_phrase()` has
            // been paying meter for them, but nothing on screen ever
            // said which notes those were — the player earned energy
            // without being told why.
            //
            // Asked of the SESSION, not of the clock: a phrase a miss
            // has already broken pays nothing, so the notes still to
            // come from it arrive as plain gems.
            let in_phrase = player.session.phrase_of(cursor).is_some();
            let star = wears_a_star(&player.session, cursor);
            for lane in event.lanes.iter() {
                let material = assets.lane_material[lane.index()].clone();
                let hopo = event.kind == beatbyte_core::NoteKind::Hopo;
                commands.spawn((
                    GameplayScreen,
                    Stage3d,
                    Note3d {
                        player: index.0,
                        event_index: cursor,
                        lane,
                    },
                    on_the_neck(),
                    Mesh3d(if hopo {
                        assets.hopo.clone()
                    } else {
                        assets.gem.clone()
                    }),
                    MeshMaterial3d(material.clone()),
                    Transform::from_xyz(lane_x(&layout, index.0, lane), 0.075, z),
                    RenderLayers::layer(STAGE_LAYER),
                ));
                // The white centre, on the instrument neck. It shares
                // the note's key, so it scrolls, vanishes on a hit and
                // greys on a miss with the rest of the gem for free.
                let centre = if hopo {
                    &assets.hopo_centre
                } else {
                    &assets.centre
                };
                // The strum note's black ring, flat on the face around
                // the centre. An annulus is a 2D primitive in the XY
                // plane; laid flat it becomes the ring on top.
                if let (false, Some(ring)) = (hopo, &assets.face_ring) {
                    commands.spawn((
                        GameplayScreen,
                        Stage3d,
                        Note3d {
                            player: index.0,
                            event_index: cursor,
                            lane,
                        },
                        on_the_neck(),
                        Mesh3d(ring.clone()),
                        MeshMaterial3d(assets.face_ring_material.clone()),
                        Transform::from_xyz(lane_x(&layout, index.0, lane), 0.104, z)
                            .with_rotation(Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2)),
                        RenderLayers::layer(STAGE_LAYER),
                    ));
                }
                if let Some(centre) = centre {
                    commands.spawn((
                        GameplayScreen,
                        Stage3d,
                        Note3d {
                            player: index.0,
                            event_index: cursor,
                            lane,
                        },
                        on_the_neck(),
                        Mesh3d(centre.clone()),
                        MeshMaterial3d(assets.centre_material.clone()),
                        Transform::from_xyz(lane_x(&layout, index.0, lane), 0.105, z),
                        RenderLayers::layer(STAGE_LAYER),
                    ));
                }
                // The dark rim the coloured face sits in.
                let rim = commands
                    .spawn((
                        GameplayScreen,
                        Stage3d,
                        Note3d {
                            player: index.0,
                            event_index: cursor,
                            lane,
                        },
                        on_the_neck(),
                        Mesh3d(if star {
                            // A phrase note IS a star: the genre marks
                            // star-power notes with star-shaped gems,
                            // not with a differently-lit circle.
                            assets.star_rim.clone()
                        } else if hopo {
                            assets.hopo_rim.clone()
                        } else {
                            assets.rim.clone()
                        }),
                        MeshMaterial3d(if star {
                            assets.hype_rim_material.clone()
                        } else {
                            assets.rim_material.clone()
                        }),
                        Transform::from_xyz(lane_x(&layout, index.0, lane), 0.06, z),
                        RenderLayers::layer(STAGE_LAYER),
                    ))
                    .id();
                // Every phrase note's rim can change its look later —
                // the miss that breaks the phrase may be still to
                // come, and these notes are already on the neck.
                if in_phrase {
                    commands.entity(rim).insert(PhraseRim {
                        hopo,
                        starred: star,
                    });
                }
                // A sustain is a tube running back up the neck from
                // the gem — length is the note's own held time.
                if event.is_sustain() {
                    let length = (event.sustain_s as f32) * settings.scroll_speed * Z_PER_PIXEL;
                    // Not the lane's material: that one is SHARED by
                    // every note in the lane, and pulsing it while a
                    // note is held would light the whole lane along
                    // with it - the same trap that once greyed a lane
                    // out. A snapshot of it, shared by the tails that
                    // wait to be held; the hold gets its own copy.
                    let tail_material =
                        looks.tail(&mut materials, lane.index(), &material, &assets.tail_band);
                    commands.spawn((
                        GameplayScreen,
                        Stage3d,
                        Note3d {
                            player: index.0,
                            event_index: cursor,
                            lane,
                        },
                        SustainTail3d,
                        on_the_neck(),
                        Mesh3d(assets.sustain.clone()),
                        WhammyMesh::shared(),
                        bevy::camera::visibility::NoFrustumCulling,
                        MeshMaterial3d(tail_material),
                        // The cylinder is built along Y, so it is
                        // rotated onto the neck's Z axis and pushed
                        // back by half its length.
                        Transform::from_xyz(lane_x(&layout, index.0, lane), 0.05, z - length / 2.0)
                            .with_rotation(Quat::from_rotation_x(core::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(1.0, length, 1.0)),
                        RenderLayers::layer(STAGE_LAYER),
                    ));
                    // The core: same key, same length, its own
                    // material (the held-tail throb writes emissive),
                    // marked so the throb keeps it pale instead of
                    // painting it the lane's colour.
                    if let Some(core_mesh) = &assets.sustain_core {
                        let pale = core_color(&lane, theme.0);
                        commands.spawn((
                            GameplayScreen,
                            Stage3d,
                            Note3d {
                                player: index.0,
                                event_index: cursor,
                                lane,
                            },
                            SustainTail3d,
                            SustainCore,
                            on_the_neck(),
                            Mesh3d(core_mesh.clone()),
                            WhammyMesh::shared(),
                            bevy::camera::visibility::NoFrustumCulling,
                            MeshMaterial3d(looks.core(
                                &mut materials,
                                lane.index(),
                                pale,
                                &assets.tail_line,
                            )),
                            Transform::from_xyz(
                                lane_x(&layout, index.0, lane),
                                0.062,
                                z - length / 2.0,
                            )
                            .with_rotation(Quat::from_rotation_x(core::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(1.0, length, 1.0)),
                            RenderLayers::layer(STAGE_LAYER),
                        ));
                    }
                }
            }
            player.spawn_cursor += 1;
        }
    }
}

/// Whether this entity is a sustain tail the player is HOLDING right
/// now — in which case [`move_notes`] must not touch it at all:
/// `consume_sustains` pins a held tail to the hit line and eats it
/// from the front. The head-anchored march below would carry it past
/// the camera while the hold ran, and the past-the-camera cleanup
/// then despawned the very beam the player was playing (a 2 s
/// sustain lost its beam less than halfway through the hold). Pure —
/// tested against exactly those numbers.
#[must_use]
pub fn tail_is_held(is_tail: bool, active_sustain: Option<usize>, event_index: usize) -> bool {
    is_tail && active_sustain == Some(event_index)
}

/// Keep the 3D notes in step with the song.
pub fn move_notes(
    mut commands: Commands,
    mut notes: Query<(Entity, &Note3d, &mut Transform, Has<SustainTail3d>)>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    layout: Res<HighwayLayout>,
    game_clock: Res<GameClock>,
    time: Res<Time>,
    settings: Res<Settings>,
) {
    if !active(&settings) {
        return;
    }
    let Some(now) = game_clock.visual_time(&time, &settings) else {
        return;
    };
    let Some((_, reference)) = players.iter().next() else {
        return;
    };
    let events = reference.session.track().events();
    for (entity, note, mut transform, is_tail) in &mut notes {
        let Some(event) = events.get(note.event_index) else {
            continue;
        };
        // A held tail is the consumer's: pinned to the hit line,
        // throbbing beside the receptor flame, shrinking as it is
        // played — and only released (or fully eaten) may end it.
        let active = players
            .iter()
            .find(|(index, _)| index.0 == note.player)
            .and_then(|(_, player)| player.session.active_sustain());
        if tail_is_held(is_tail, active, note.event_index) {
            continue;
        }
        let head = note_z(event.time_s - now, settings.scroll_speed);
        // A sustain tube is offset back by half its own length; its
        // scale carries that length, so the offset is recomputed
        // rather than remembered.
        //
        // Asked by component, not by guessing from the scale. The old
        // test was `scale.y > 1.5`, which held only while a tail was
        // at full length — a tail partly eaten by a hold falls under
        // that threshold, and a dropped one would then have jumped
        // half its own length up the neck.
        let z = if is_tail {
            head - transform.scale.y / 2.0
        } else {
            head
        };
        transform.translation.x = lane_x(&layout, note.player, note.lane);
        transform.translation.z = z;
        // Past the camera: gone.
        if z > 4.5 {
            commands.entity(entity).despawn();
        }
    }
}

/// Eat the tail of a sustain while it is being held, and let go of it
/// when the hold ends.
///
/// The receptor keeps burning (see [`update_receptors`]); this is the
/// other half of the same feedback — the tail visibly shortens into
/// the fret for exactly as long as the key is down.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // Bevy system: params are DI, not an API
pub(super) fn consume_sustains(
    mut commands: Commands,
    settings: Res<Settings>,
    time: Res<Time>,
    game_clock: Res<GameClock>,
    assets: Option<Res<NoteAssets>>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    layout: Res<HighwayLayout>,
    whammy: Res<super::whammy::WhammyLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut tails: Query<
        (
            Entity,
            &Note3d,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
            Has<SustainCore>,
            &mut Mesh3d,
            &mut WhammyMesh,
        ),
        With<SustainTail3d>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !active(&settings) {
        return;
    }
    let (Some(now), Some(assets)) = (game_clock.visual_time(&time, &settings), assets) else {
        return;
    };
    for (entity, note, mut transform, mut material, is_core, mut mesh, mut wave) in &mut tails {
        let Some((_, player)) = players.iter().find(|(index, _)| index.0 == note.player) else {
            continue;
        };
        // Only the sustain the engine says is running. Asking the
        // session rather than tracking a local flag keeps the picture
        // honest: if judgment dropped the hold, so does the tail.
        let held = player.session.active_sustain() == Some(note.event_index);
        let bend = if held {
            whammy.players.get(&note.player).copied().unwrap_or(0.0)
        } else {
            0.0
        };
        if bend > 0.0 && !wave.owned {
            // The first bend: take a copy of the shared template, so
            // the wave moves this tail and no other.
            let (own, fresh) = whammy_mesh(&mut meshes, &mesh.0);
            *mesh = own;
            *wave = WhammyMesh {
                own_material: wave.own_material,
                rest: wave.rest,
                ..fresh
            };
        }
        if wave.owned
            && (bend > 0.0 || wave.bent)
            && let Some(mut mesh) = meshes.get_mut(&mesh.0)
        {
            deform_sustain_mesh(
                &mut mesh,
                &mut wave,
                now as f32,
                bend,
                layout.lane_step * WORLD_PER_PIXEL,
            );
        }
        if !held {
            if transform.scale.x != 1.0 || transform.scale.z != 1.0 {
                transform.scale.x = 1.0;
                transform.scale.z = 1.0;
            }
            continue;
        }
        let Some(event) = player.session.track().events().get(note.event_index) else {
            continue;
        };
        match sustain_tail_span(event.time_s, event.sustain_s, now, settings.scroll_speed) {
            Some((centre, length)) => {
                transform.translation.z = centre;
                transform.scale.x = 1.0 + 0.35 * bend;
                transform.scale.y = length;
                transform.scale.z = 1.0 + 0.35 * bend;
                // Being played, and looking it. Driven from the SONG
                // clock, so the throb keeps time with the music
                // rather than with the frame rate.
                if !wave.own_material {
                    // The hold starts: a copy of the shared material,
                    // made before the first write, so the throb lights
                    // this tail and no other.
                    if let Some(mut copy) = materials.get(&material.0).cloned() {
                        wave.rest = copy.base_color.to_linear();
                        // The core's pulses run only while it is held,
                        // and not at all with reduced flashing.
                        if is_core && !settings.reduced_flashing {
                            copy.base_color_texture = Some(assets.tail_pulse.clone());
                        }
                        material.0 = materials.add(copy);
                    }
                    wave.own_material = true;
                }
                if let Some(mut surface) = materials.get_mut(&material.0) {
                    let level = super::ribbon::held_level(
                        sustain_pulse(now),
                        bend,
                        settings.fx_intensity,
                        settings.reduced_flashing,
                    );
                    let mut colour = wave.rest * (level / super::ribbon::REST);
                    colour.alpha = 1.0;
                    surface.base_color = Color::LinearRgba(colour);
                    if is_core && !settings.reduced_flashing {
                        surface.uv_transform = super::ribbon::flow_transform(length, now);
                    }
                }
            }
            // Fully played: the tail has been eaten, nothing to show.
            None => commands.entity(entity).despawn(),
        }
    }

    // A tail whose hold has ended but which still has length left was
    // DROPPED — it greys out and slides away, so letting go looks
    // different from playing it out.
    for (entity, note, transform, material, _, _, _) in &tails {
        let held = players
            .iter()
            .find(|(index, _)| index.0 == note.player)
            .and_then(|(_, player)| player.session.active_sustain());
        if held == Some(note.event_index) || transform.scale.y <= 0.0 {
            continue;
        }
        let struck = players
            .iter()
            .find(|(index, _)| index.0 == note.player)
            .and_then(|(_, player)| player.session.note_state(note.event_index))
            .is_some_and(|state| matches!(state, beatbyte_core::session::NoteState::Hit(_)));
        if struck && material.0 != assets.missed_tail {
            commands
                .entity(entity)
                .insert(MeshMaterial3d(assets.missed_tail.clone()));
        }
    }
}

/// The plugin: only its own systems, all gated on the 3D view.
pub struct Stage3dPlugin;

impl Plugin for Stage3dPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FretHeat>();
        // The PA monitors and the ears that feed them: their own
        // systems, gated the same way (the Update tuple below is at
        // Bevy's cap of twenty).
        super::monitors::register(app);
        // The room's own light show: the highlight on the measured
        // level and the white strips.
        super::lightshow::register(app);
        // The staged show: looks per section, written from the chart.
        super::show::register(app);
        // The crowd behind the crowd: flat cards that fill the room.
        super::crowd_cards::register(app);
        app.add_systems(
            OnEnter(AppState::Gameplay),
            (
                setup_stage,
                super::figure::setup_figure_assets,
                super::crowd::spawn_crowd,
                setup_note_assets,
                super::spark3d::setup_spark_assets,
                spawn_fret_bars,
                spawn_phrase_bands,
                super::band::spawn_band,
                super::flame::spawn_flames,
                super::arc::spawn_arcs,
                super::charge::spawn_charge,
                super::answer::spawn_answers,
                super::inlay::spawn_inlays,
                super::strike::spawn_strikes,
            )
                .chain()
                .after(super::setup_gameplay),
        )
        .add_systems(
            Update,
            (
                spawn_due_notes,
                move_notes,
                move_fret_bars,
                move_phrase_bands,
                tint_stage_for_hype,
                super::crowd::animate_crowd,
                super::band::animate_band,
                pulse_led_wall,
                super::pa::pump_drivers,
                update_receptors,
                // After the receptors: they publish this frame's fret
                // heat, and the flame must ignite on the frame of the
                // strike, not the one after.
                super::flame::drive_flames,
                super::flame::drive_embers,
                // Grouped: the tuple is at Bevy's cap.
                (
                    super::arc::crackle_arcs,
                    super::strike::drive_strikes,
                    super::charge::drive_charge,
                    super::answer::drive_answers,
                    super::inlay::move_inlays,
                )
                    .chain(),
                apply_note_events,
                sync_phrase_rims,
                super::rig::sweep_beams,
                // The room's own sparks: spawned from the same
                // feedback the flat burst reads, flown in world space.
                // Grouped — the tuple is at Bevy's cap of twenty.
                (super::spark3d::spawn_sparks, super::spark3d::drive_sparks).chain(),
            )
                .chain()
                .run_if(
                    // The venue plays on through the outro - a stage
                    // that freezes behind "YOU ROCK!!!" reads as a
                    // crash, not a celebration.
                    in_state(crate::states::GamePhase::Playing)
                        .or_else(in_state(crate::states::GamePhase::Outro)),
                ),
        );
    }
}

#[cfg(test)]
mod held_tail_tests {
    use super::{note_z, sustain_tail_span, tail_is_held};

    #[test]
    fn a_held_tail_is_left_to_the_consumer_or_it_dies_mid_hold() {
        // A 2 s sustain at 420 px/s, 1.2 s into the hold: the
        // consumer still has 0.8 s of tail to draw at the hit line -
        // but the head-anchored centre move_notes would compute is
        // already past the despawn line. Before the tail_is_held
        // gate, move_notes despawned exactly this entity: the beam
        // vanished while the key was still down.
        let scroll = 420.0;
        let (time_s, sustain_s, now) = (10.0, 2.0, 11.2);
        let span = sustain_tail_span(time_s, sustain_s, now, scroll);
        let (_, remaining) = span.expect("the hold still has tail to play");
        let head = note_z(time_s - now, scroll);
        let head_anchored_centre = head - remaining / 2.0;
        assert!(
            head_anchored_centre > 4.5,
            "the head-anchored centre ({head_anchored_centre}) sits past the 4.5 despawn              line while the hold runs - which is why a held tail must be skipped"
        );
        // The gate itself: only a TAIL of the ACTIVE sustain is held.
        assert!(tail_is_held(true, Some(7), 7));
        assert!(!tail_is_held(true, Some(8), 7), "a different sustain");
        assert!(!tail_is_held(true, None, 7), "no hold running");
        assert!(!tail_is_held(false, Some(7), 7), "the gem is not a tail");
    }
}

#[cfg(test)]
mod tests {
    use super::{backdrop_shade, gem_shade, led_rows, lite_choice};

    #[test]
    fn the_lighter_venue_is_for_intel_macs_only() {
        for intel_mac in [false, true] {
            for overridden in [None, Some("on"), Some("off"), Some("junk")] {
                let want = match overridden {
                    Some("on") => true,
                    Some("off") => false,
                    _ => intel_mac,
                };
                assert_eq!(lite_choice(intel_mac, overridden), want);
            }
        }
        // The full venue keeps its three rows; the lighter one the
        // middle row.
        assert_eq!(led_rows(false), &[0, 1, 2]);
        assert_eq!(led_rows(true), &[1]);
    }

    #[test]
    fn a_gem_face_is_brightest_near_its_highlight() {
        // The point of the face is that a gem reads as lit from
        // somewhere. If the centre and the rim matched, the texture
        // would be a wasted sampler.
        let highlight = gem_shade(0.36, 0.34);
        let rim = gem_shade(0.96, 0.5);
        assert!(
            highlight > rim + 0.12,
            "highlight {highlight} barely beats rim {rim}"
        );
    }

    /// The cap's bevel is painted into the face, because a gem's look
    /// is its glow: toward the key light (up-left) the shallow facet
    /// is the brightest ring on the gem, away from it dimmer, and the
    /// steep facet below it is darker on the same side.
    #[test]
    fn a_gem_face_carries_the_light_on_its_bevel() {
        // Radius 0.83 (shallow facet) and 0.96 (steep), on the
        // diagonal toward and away from the light.
        let at = |radius: f32, toward: f32| {
            let d = toward * radius * 0.5 / core::f32::consts::SQRT_2;
            gem_shade(0.5 - d, 0.5 - d)
        };
        assert!(at(0.83, 1.0) > at(0.83, -1.0) + 0.1);
        assert!(at(0.83, 1.0) > at(0.96, 1.0) + 0.1);
        assert!(
            at(0.83, 1.0) >= at(0.6, 1.0),
            "the lit facet outshines the top"
        );
    }

    #[test]
    fn a_gem_face_never_dims_the_note_out_of_readability() {
        // The face modulates emissive, so its darkest point is how
        // dim a note gets at distance. Shape is only worth having
        // while the note stays legible on the far end of the neck.
        let mut darkest = f32::MAX;
        for i in 0..40 {
            for j in 0..40 {
                darkest = darkest.min(gem_shade(i as f32 / 40.0, j as f32 / 40.0));
            }
        }
        assert!(darkest >= 0.5, "gems can dim to {darkest} of their glow");
    }

    #[test]
    fn a_gem_face_stays_inside_its_range() {
        for i in 0..40 {
            for j in 0..40 {
                let value = gem_shade(i as f32 / 40.0, j as f32 / 40.0);
                assert!(
                    (0.0..=1.0).contains(&value),
                    "gem shade {value} out of range"
                );
            }
        }
    }

    #[test]
    fn the_backdrop_is_banded_and_bounded() {
        let samples: Vec<f32> = (0..128)
            .map(|i| backdrop_shade(i as f32 / 128.0, 0.5))
            .collect();
        let min = samples.iter().copied().fold(f32::MAX, f32::min);
        let max = samples.iter().copied().fold(f32::MIN, f32::max);
        assert!(max - min > 0.15, "backdrop is nearly flat: {min}..{max}");
        assert!(min >= 0.0 && max <= 1.0, "backdrop out of range");
    }

    #[test]
    fn the_backdrop_is_darker_at_the_floor() {
        // The crowd and the speaker stacks sit along the bottom of
        // it; a wall that is brightest there fights them.
        assert!(backdrop_shade(0.5, 0.05) < backdrop_shade(0.5, 0.95));
    }

    use super::{BOARD_SHADE, board_shade, neck_spread};

    #[test]
    fn the_board_never_leaves_its_brightness_band() {
        // The board must read as a surface without competing with the
        // gems, the lane lines or the hit line that sit ON it. This is
        // the constraint "subtle" actually means, and it is exactly
        // the kind of intent that erodes one tweak at a time.
        let (low, high) = BOARD_SHADE;
        for i in 0..64 {
            for j in 0..64 {
                let u = f64::from(i) as f32 / 64.0;
                let v = f64::from(j) as f32 / 64.0;
                let shade = board_shade(u, v);
                assert!(
                    (low..=high).contains(&shade),
                    "shade {shade} at ({u}, {v}) is outside {low}..={high}"
                );
            }
        }
    }

    #[test]
    fn the_board_is_actually_patterned() {
        // A texture that came out flat would be a wasted draw and a
        // silently missing feature — it would still pass the band test
        // above, which is why this one exists.
        let samples: Vec<f32> = (0..256)
            .map(|i| board_shade((i % 16) as f32 / 16.0, (i / 16) as f32 / 16.0))
            .collect();
        let min = samples.iter().copied().fold(f32::MAX, f32::min);
        let max = samples.iter().copied().fold(f32::MIN, f32::max);
        assert!(max - min > 0.10, "board is nearly flat: {min}..{max}");
    }

    #[test]
    fn the_board_pattern_is_the_same_every_run() {
        // Built from a hash, not a random number: a fretboard that
        // reshuffled itself between runs would be a distraction.
        assert!((board_shade(0.31, 0.62) - board_shade(0.31, 0.62)).abs() < f32::EPSILON);
    }

    #[test]
    fn the_hit_line_stays_on_the_neck_and_under_the_receptors() {
        // The line must end INSIDE the neck: at 1.12 — what it was —
        // its two ends had nothing under them and hung in the air,
        // which is the one thing on the highway anybody complained
        // about. It still has to run behind all five receptors,
        // though, or it reads as stubs between them rather than one
        // line.
        const { assert!(HIT_LINE_WIDTH < 1.0 && HIT_LINE_WIDTH > 0.9) }
        // It lies UNDER the receptors and behind the notes, so it
        // must not be the brightest thing on the neck — 2.4 was, and
        // through HDR and bloom it read as a bar of glare. Lit, but
        // not a lamp: a touch cooler than white.
        const { assert!(HIT_LINE_GLOW < 1.5 && HIT_LINE_GLOW > 0.5) }
        const { assert!(HIT_LINE_COOL > 1.0) }
    }

    #[test]
    fn the_rig_hangs_inside_the_picture() {
        // The fault: fixtures above the frame's top edge, so every
        // beam entered the picture already cut. The fixture's own
        // height is its lattice (two chords 0.45 apart, 0.12 thick)
        // hanging 0.1 above the pivot.
        const FIXTURE_TOP: f32 = 0.1 + 0.45 + 0.06;
        let front = frame_top_y(super::super::rig::RIG_Z);
        let back = frame_top_y(super::super::rig::BACKLINE_Z);
        assert!(
            super::super::rig::RIG_Y + FIXTURE_TOP < front,
            "the front truss at {} is above the frame's top of {front} at that depth",
            super::super::rig::RIG_Y
        );
        assert!(
            super::super::rig::BACKLINE_Y + FIXTURE_TOP < back,
            "the backline truss at {} is above the frame's top of {back}",
            super::super::rig::BACKLINE_Y
        );
        // And not so low that a lamp hangs into the band's heads.
        const { assert!(super::super::rig::RIG_Y > 4.5) } // and still overhead
    }

    #[test]
    fn the_frame_top_does_not_move_with_the_window_shape() {
        // The property the rig check leans on: the camera has no roll
        // and no x offset, so its right vector is horizontal and a
        // wider window cannot raise or lower the top edge. Computed
        // here the long way, with an explicit aspect, to prove the
        // short way in `frame_top_y` is allowed to leave it out.
        let forward = (CAMERA_LOOK - CAMERA_POS).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        let half = (CAMERA_FOV / 2.0).tan();
        for aspect in [16.0 / 9.0, 2.4, 3.0] {
            let corner = forward + up * half + right * (half * aspect);
            let along = (-13.0 - CAMERA_POS.z) / corner.z;
            let y = CAMERA_POS.y + corner.y * along;
            assert!(
                (y - frame_top_y(-13.0)).abs() < 1e-3,
                "at aspect {aspect} the corner reaches y={y}, not {}",
                frame_top_y(-13.0)
            );
        }
    }

    #[test]
    fn the_room_is_wider_than_the_picture() {
        // The fault behind every "it stops before the side of the
        // screen": the hall was narrower than the frame, so its walls
        // — and with them the truss and the lit floor — ended inside
        // the picture. The walls' own depth is where they would show
        // first.
        const WALL_Z: f32 = VENUE_BACK / 2.0 + 4.0;
        let picture = frame_half_width(WALL_Z, VENUE_ASPECT);
        assert!(
            VENUE_SIDE >= picture,
            "the wall at {VENUE_SIDE} stands inside a picture {picture} wide"
        );
        // And the truss crosses the picture at the truss's own depth
        // while still fitting between those walls.
        let truss_half = frame_half_width(super::super::rig::RIG_Z, VENUE_ASPECT) + 1.0;
        assert!(
            truss_half <= VENUE_SIDE,
            "a truss {truss_half} long cannot fit a hall {VENUE_SIDE} wide"
        );
        // The outermost lamp belongs on the truss, not past its end
        // — and not huddled over the middle of it either. The second
        // half of that is measured against the PICTURE rather than
        // against the constant's own value: pinning it to itself let
        // a mutation shrink both sides together, and a probe caught
        // exactly that.
        let ordinary = frame_half_width(super::super::rig::RIG_Z, 16.0 / 9.0);
        assert!(
            super::super::rig::HEAD_OUTERMOST < truss_half,
            "the outer head at {} hangs off the truss",
            super::super::rig::HEAD_OUTERMOST
        );
        assert!(
            super::super::rig::HEAD_OUTERMOST > ordinary,
            "the outer head at {} stops inside a 16:9 picture {ordinary} wide",
            super::super::rig::HEAD_OUTERMOST
        );
    }

    #[test]
    fn a_wider_window_shows_more_to_the_sides_and_nothing_more_above() {
        let z = -13.0;
        assert!(frame_half_width(z, 2.4) > frame_half_width(z, 16.0 / 9.0));
        // The half-width scales with the aspect exactly, which is
        // what makes one number enough to size the room by.
        let narrow = frame_half_width(z, 1.0);
        assert!((frame_half_width(z, 2.4) - narrow * 2.4).abs() < 1e-3);
    }

    #[test]
    fn the_side_fills_light_the_floor_outboard_of_the_deck() {
        for side in [-1.0f32, 1.0] {
            let p = side_fill_position(side);
            assert!(
                p.x.abs() > DECK_WIDTH / 2.0,
                "a fill inboard of the deck lights the deck, not the floor: {}",
                p.x
            );
            assert_eq!(p.x.signum(), side, "one fill per side");
            // Low: the job is to graze the concrete, not to wash the
            // crowd from the side.
            assert!(p.y < 5.0, "too high to graze the floor: {}", p.y);
            // Near-to-mid depth, where the outboard floor is what
            // fills the picture. The back corners have their own
            // fills further upstage.
            assert!(
                p.z > back_fill_position(side).z,
                "the side fill belongs downstage of the back-corner fill"
            );
        }
    }

    #[test]
    fn the_deck_reaches_past_the_bottom_of_the_picture() {
        // The other fault: at 13 wide the deck ended inside the
        // frame and the unlit concrete beyond it read as missing
        // floor. The bottom corners of the picture land on the deck's
        // own plane; the deck has to reach them.
        let forward = (CAMERA_LOOK - CAMERA_POS).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        let half = (CAMERA_FOV / 2.0).tan();
        const DECK_TOP: f32 = super::STAGE_DECK_TOP;
        // 21:9 is the widest shape anyone plays on; 3.0 is past every
        // monitor sold.
        for aspect in [16.0 / 9.0, 2.4, 3.0] {
            let corner = (forward - up * half + right * (half * aspect)).normalize();
            let along = (DECK_TOP - CAMERA_POS.y) / corner.y;
            let x = CAMERA_POS.x + corner.x * along;
            assert!(
                x.abs() < DECK_WIDTH / 2.0,
                "at aspect {aspect} the picture's corner falls at x={x}, off a deck \
                 half {} wide",
                DECK_WIDTH / 2.0
            );
        }
    }

    #[test]
    fn only_a_solo_neck_is_widened() {
        // Two to four necks side by side already use the room; the
        // count comes from the layout so the two cannot drift apart.
        let solo = crate::gameplay::HighwayLayout::for_players(1);
        let duo = crate::gameplay::HighwayLayout::for_players(2);
        assert!(neck_spread(&solo) > 1.0, "solo should be widened");
        assert!(
            (neck_spread(&duo) - 1.0).abs() < f32::EPSILON,
            "multiplayer must keep the layout's own spacing"
        );
    }

    use super::wears_a_star;
    use beatbyte_core::{
        Difficulty, Lane, NoteEvent, NoteKind, Phrase, ScoreConfig, TimingWindows, Track,
        TrackSession,
    };

    /// Three notes inside one phrase (1.0, 1.5, 1.9) and one outside
    /// it (3.0). The miss window is 100 ms, so advancing to 1.2 misses
    /// the FIRST phrase note and leaves the other two pending — the
    /// situation the genre's rule is about.
    pub(super) fn phrase_session() -> TrackSession {
        let note = |time_s: f64| NoteEvent {
            time_s,
            lanes: beatbyte_core::LaneSet::single(Lane::One),
            kind: NoteKind::Strum,
            sustain_s: 0.0,
        };
        let track = Track::new(
            Difficulty::Medium,
            beatbyte_core::TempoMap::constant(120.0, 0.0),
            vec![note(1.0), note(1.5), note(1.9), note(3.0)],
            vec![Phrase {
                start_s: 0.5,
                end_s: 2.0,
            }],
        )
        .expect("a valid track");
        TrackSession::new(track, TimingWindows::default(), ScoreConfig::default())
    }

    #[test]
    fn notes_inside_an_unbroken_phrase_wear_a_star() {
        let session = phrase_session();
        for index in 0..3 {
            assert!(
                wears_a_star(&session, index),
                "note {index} is in the phrase"
            );
        }
        assert!(!wears_a_star(&session, 3), "outside the phrase");
        assert!(!wears_a_star(&session, 99), "no such note");
    }

    #[test]
    fn one_miss_takes_the_star_off_the_rest_of_the_phrase() {
        // The genre's rule (WikiHero, Star Power): a missed note
        // converts the phrase's remaining star notes to standard
        // ones. Before this, a broken phrase kept promising energy it
        // could no longer pay.
        let mut session = phrase_session();
        let mut events = Vec::new();
        session.advance(1.2, &mut events); // the first phrase note only
        assert!(session.phrase_broken(0), "one miss is enough");
        for index in 0..3 {
            assert!(!wears_a_star(&session, index), "note {index} lost its star");
        }
        // A rewind re-opens the phrase, and the stars come back.
        session.rewind_to(0.0);
        for index in 0..3 {
            assert!(
                wears_a_star(&session, index),
                "note {index} is a star again"
            );
        }
    }

    /// The rim swap in a real world: the system, the components and
    /// the asset handles it actually writes.
    mod wired {
        use super::super::*;
        use super::phrase_session;
        use crate::gameplay::{PlayerIndex, PlayerSession};

        /// A minimal `NoteAssets` — distinct handles, so a swap is
        /// visible as a change of handle rather than of pixels.
        fn assets(app: &mut App) -> NoteAssets {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            let gem = meshes.add(Sphere::new(0.1));
            let rim = meshes.add(Sphere::new(0.2));
            let hopo = meshes.add(Sphere::new(0.3));
            let hopo_rim = meshes.add(Sphere::new(0.4));
            let sustain = meshes.add(Sphere::new(0.5));
            let star_rim = meshes.add(Sphere::new(0.6));
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            let plain = materials.add(StandardMaterial::default());
            let hype = materials.add(StandardMaterial::default());
            let missed = materials.add(StandardMaterial::default());
            let lane = materials.add(StandardMaterial::default());
            NoteAssets {
                gem,
                rim,
                hopo,
                hopo_rim,
                sustain,
                star_rim,
                centre: None,
                hopo_centre: None,
                face_ring: None,
                face_ring_material: plain.clone(),
                centre_material: plain.clone(),
                sustain_core: None,
                tail_band: Handle::default(),
                tail_line: Handle::default(),
                tail_pulse: Handle::default(),
                missed_tail: missed.clone(),
                missed_material: missed,
                rim_material: plain,
                hype_rim_material: hype,
                lane_material: vec![lane],
            }
        }

        fn app() -> App {
            let mut app = App::new();
            app.add_plugins(bevy::asset::AssetPlugin::default())
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .add_systems(Update, sync_phrase_rims);
            let note_assets = assets(&mut app);
            app.insert_resource(Settings {
                stage_3d: true,
                ..Settings::default()
            })
            .insert_resource(note_assets);
            app
        }

        /// The player, plus a starred rim for the first phrase note
        /// (the one that will be missed) and for the second (which
        /// stays pending) — the shape `spawn_due_notes` leaves behind.
        fn stage(app: &mut App) -> (Entity, Vec<Entity>) {
            let star = app.world().resource::<NoteAssets>().star_rim.clone();
            let hype = app
                .world()
                .resource::<NoteAssets>()
                .hype_rim_material
                .clone();
            let player = app
                .world_mut()
                .spawn((
                    PlayerIndex(0),
                    PlayerSession {
                        session: phrase_session(),
                        frame_events: Vec::new(),
                        spawn_cursor: 4,
                    },
                ))
                .id();
            let rims = (0..2)
                .map(|event_index| {
                    app.world_mut()
                        .spawn((
                            Note3d {
                                player: 0,
                                event_index,
                                lane: Lane::One,
                            },
                            PhraseRim {
                                hopo: false,
                                starred: true,
                            },
                            on_the_neck(),
                            Mesh3d(star.clone()),
                            MeshMaterial3d(hype.clone()),
                            Transform::default(),
                        ))
                        .id()
                })
                .collect();
            (player, rims)
        }

        fn mesh_of(app: &App, entity: Entity) -> Handle<Mesh> {
            app.world()
                .get::<Mesh3d>(entity)
                .expect("the rim has a mesh")
                .0
                .clone()
        }

        #[test]
        fn a_broken_phrase_takes_the_star_off_the_notes_still_pending() {
            let mut app = app();
            let (player, rims) = stage(&mut app);
            let star = app.world().resource::<NoteAssets>().star_rim.clone();
            let plain = app.world().resource::<NoteAssets>().rim.clone();
            let plain_material = app.world().resource::<NoteAssets>().rim_material.clone();

            app.update();
            assert_eq!(mesh_of(&app, rims[0]), star, "nothing missed yet");
            assert_eq!(mesh_of(&app, rims[1]), star);

            // Let the FIRST phrase note pass unplayed. It breaks the
            // phrase; the second note is still pending.
            let mut events = Vec::new();
            app.world_mut()
                .get_mut::<PlayerSession>(player)
                .expect("the player")
                .session
                .advance(1.2, &mut events);
            app.update();

            // The pending note loses the star, mesh and material both.
            assert_eq!(
                mesh_of(&app, rims[1]),
                plain,
                "a phrase that can no longer be earned stops promising it"
            );
            assert_eq!(
                app.world()
                    .get::<MeshMaterial3d<StandardMaterial>>(rims[1])
                    .map(|m| m.0.clone()),
                Some(plain_material),
            );
            assert!(
                app.world()
                    .get::<PhraseRim>(rims[1])
                    .is_some_and(|rim| !rim.starred),
                "and the marker remembers the new look"
            );

            // The note that WAS missed keeps what `apply_note_events`
            // gave it — its grey is not this system's to undo.
            assert_eq!(mesh_of(&app, rims[0]), star, "a missed note is left alone");

            // A rewind re-opens the phrase and the star comes back,
            // without anything respawning.
            app.world_mut()
                .get_mut::<PlayerSession>(player)
                .expect("the player")
                .session
                .rewind_to(0.0);
            app.update();
            assert_eq!(mesh_of(&app, rims[1]), star, "earnable again");
        }

        #[test]
        fn one_players_miss_leaves_the_other_players_stars_alone() {
            // Phrases are earned per player: two necks, the same
            // chart, and only P1 drops the note. Routing by
            // `note.player` is what keeps them apart.
            let mut app = app();
            let star = app.world().resource::<NoteAssets>().star_rim.clone();
            let plain = app.world().resource::<NoteAssets>().rim.clone();
            let hype = app
                .world()
                .resource::<NoteAssets>()
                .hype_rim_material
                .clone();
            let players: Vec<Entity> = (0..2)
                .map(|index| {
                    app.world_mut()
                        .spawn((
                            PlayerIndex(index),
                            PlayerSession {
                                session: phrase_session(),
                                frame_events: Vec::new(),
                                spawn_cursor: 4,
                            },
                        ))
                        .id()
                })
                .collect();
            // One pending phrase note per player.
            let rims: Vec<Entity> = (0..2)
                .map(|player| {
                    app.world_mut()
                        .spawn((
                            Note3d {
                                player,
                                event_index: 1,
                                lane: Lane::One,
                            },
                            PhraseRim {
                                hopo: false,
                                starred: true,
                            },
                            on_the_neck(),
                            Mesh3d(star.clone()),
                            MeshMaterial3d(hype.clone()),
                            Transform::default(),
                        ))
                        .id()
                })
                .collect();

            // Only P1 lets the first phrase note pass.
            let mut events = Vec::new();
            app.world_mut()
                .get_mut::<PlayerSession>(players[0])
                .expect("P1")
                .session
                .advance(1.2, &mut events);
            app.update();

            assert_eq!(mesh_of(&app, rims[0]), plain, "P1 lost the phrase");
            assert_eq!(mesh_of(&app, rims[1]), star, "P2 is still playing it clean");
        }
    }
    use super::sustain_tail_span;

    /// A note at t = 10 s that is held for 2 s, at the default speed.
    fn span(now: f64) -> Option<(f32, f32)> {
        sustain_tail_span(10.0, 2.0, now, 420.0)
    }

    #[test]
    fn an_untouched_tail_keeps_its_full_length() {
        // Before the note reaches the line the tail is its whole
        // musical length, whatever the scroll speed.
        let (_, length) = span(9.0).expect("tail exists");
        let expected = 2.0 * 420.0 * super::Z_PER_PIXEL;
        assert!(
            (length - expected).abs() < 1e-3,
            "expected {expected}, got {length}"
        );
    }

    #[test]
    fn holding_eats_the_tail_from_the_hit_line() {
        // Half a second into a two-second hold, three quarters should
        // be left — and it must be SHORTER than a moment earlier, or
        // the hold has no visible progress at all.
        let (_, full) = span(10.0).expect("tail at the strike");
        let (_, later) = span(10.5).expect("tail mid-hold");
        assert!(later < full, "tail did not shrink: {full} -> {later}");
        let expected = 1.5 * 420.0 * super::Z_PER_PIXEL;
        assert!(
            (later - expected).abs() < 1e-3,
            "expected {expected}, got {later}"
        );
    }

    #[test]
    fn a_played_out_tail_reports_nothing_left() {
        // At and past the end there is no tail. Returning a zero or
        // negative length instead would draw an inside-out cylinder.
        assert!(span(12.0).is_none(), "tail should be gone at the end");
        assert!(span(12.5).is_none(), "tail should stay gone after it");
    }

    #[test]
    fn the_tail_stays_centred_between_its_own_ends() {
        // The cylinder is positioned by its middle, so a wrong centre
        // makes the tail float off the fret it belongs to. Its near
        // end must sit exactly on the hit line during a hold.
        let (centre, length) = span(10.4).expect("tail mid-hold");
        let near = centre + length / 2.0;
        assert!(near.abs() < 1e-4, "near end should be at z=0, was {near}");
    }

    #[test]
    fn the_tail_never_reaches_past_the_hit_line() {
        // Once struck, the played part is gone: nothing may hang in
        // front of the receptors, where it would sit under the camera.
        for step in 0..20 {
            let now = 10.0 + f64::from(step) * 0.1;
            if let Some((centre, length)) = span(now) {
                assert!(
                    centre + length / 2.0 <= 1e-4,
                    "tail crossed the line at t={now}"
                );
            }
        }
    }

    use super::*;

    #[test]
    fn fret_levels_cover_the_fade_and_round_trip() {
        assert_eq!(level_of_fade(0.0), 0);
        assert_eq!(level_of_fade(1.0), FRET_FADE_LEVELS - 1);
        assert_eq!(level_of_fade(-3.0), 0);
        assert_eq!(level_of_fade(7.0), FRET_FADE_LEVELS - 1);
        for level in 0..FRET_FADE_LEVELS {
            assert_eq!(level_of_fade(fade_of_level(level)), level);
        }
        // Nearest level: never further than half a step from the fade.
        for i in 0..=1000 {
            let fade = i as f32 / 1000.0;
            let back = fade_of_level(level_of_fade(fade));
            assert!((back - fade).abs() <= 0.5 / (FRET_FADE_LEVELS - 1) as f32 + 1e-6);
        }
    }

    #[test]
    fn paint_if_changed_writes_only_a_change() {
        let mut materials = Assets::<StandardMaterial>::default();
        let handle = materials.add(StandardMaterial::default());
        let base = Color::srgb(0.2, 0.4, 0.6);
        let glow = LinearRgba::rgb(1.0, 2.0, 3.0);
        assert!(paint_if_changed(&mut materials, &handle, base, glow));
        assert!(!paint_if_changed(&mut materials, &handle, base, glow));
        let surface = materials.get(&handle).expect("added");
        assert_eq!((surface.base_color, surface.emissive), (base, glow));
        assert!(paint_if_changed(&mut materials, &handle, base, glow * 2.0));
    }

    #[test]
    fn the_hit_line_is_the_origin_and_the_future_is_negative_z() {
        assert!(note_z(0.0, 420.0).abs() < 1e-6);
        assert!(note_z(1.0, 420.0) < 0.0, "the future runs away from you");
        assert!(note_z(-0.2, 420.0) > 0.0, "the past runs past the camera");
    }

    #[test]
    fn scroll_speed_still_means_what_it_meant() {
        // Doubling the setting must double the distance a note covers
        // in a second, exactly as in the 2D views.
        let slow = note_z(1.0, 300.0).abs();
        let fast = note_z(1.0, 600.0).abs();
        assert!((fast - slow * 2.0).abs() < 1e-5);
    }

    #[test]
    fn the_drawn_highway_is_exactly_the_spawn_lookahead() {
        // The neck must show precisely the notes that exist: shorter
        // and they pop in mid-flight, longer and they crawl toward a
        // hit line that never arrives. Sharing the width scale for
        // depth once made a note take 13.7 s to cross a highway it
        // should cross in 2.6 s.
        let travelled = note_z(crate::gameplay::SPAWN_LOOKAHEAD_S, 420.0).abs();
        assert!(
            (travelled - HIGHWAY_LENGTH).abs() < 0.01,
            "a note covers {travelled} units in the lookahead, \
             but the highway is {HIGHWAY_LENGTH}"
        );
    }
}

#[cfg(test)]
mod fret_wire_tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    /// One unit across the neck (the bar's scale is the board's
    /// width), as deep as the flat bar it replaces, with a crown.
    #[test]
    fn the_wire_lies_across_the_neck_and_has_a_crown() {
        let mesh = fret_wire_mesh();
        let mut names: Vec<_> = mesh.attributes().map(|(a, _)| a.name).collect();
        names.sort_unstable();
        assert_eq!(names, ["Vertex_Normal", "Vertex_Position", "Vertex_Uv"]);
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let span = |axis: usize| {
            let (low, high) = positions.iter().fold((f32::MAX, f32::MIN), |(l, h), p| {
                (l.min(p[axis]), h.max(p[axis]))
            });
            high - low
        };
        assert!((span(0) - 1.0).abs() < 1e-5, "across: {}", span(0));
        assert!(
            (span(1) - FRET_WIRE_HEIGHT).abs() < 1e-4,
            "tall: {}",
            span(1)
        );
        assert!(
            (span(2) - FRET_WIRE_DEPTH).abs() < 1e-4,
            "deep: {}",
            span(2)
        );
        // A crown: some normal looks straight up, and others lean
        // along the neck — a flat top has only the first kind.
        let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("no normals");
        };
        assert!(normals.iter().any(|n| n[1] > 0.99));
        assert!(normals.iter().any(|n| n[1] > 0.2 && n[2].abs() > 0.3));
        for n in normals {
            let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((length - 1.0).abs() < 1e-3, "a normal of length {length}");
        }
        // Its crown stands above the lane lines, its foot in the board.
        const { assert!(FRET_WIRE_Y + FRET_WIRE_HEIGHT / 2.0 > 0.012) };
        const { assert!(FRET_WIRE_Y - FRET_WIRE_HEIGHT / 2.0 < 0.0) };
    }
}

#[cfg(test)]
mod rail_tests {
    use super::{
        CONTACT_PEAK, CONTACT_WIDTH, contact_shade, contact_strip, contact_texture,
        neck_outer_edge, rail_normal, rail_shade, rail_texture,
    };
    use bevy::mesh::{Mesh, VertexAttributeValues};

    #[test]
    fn the_border_strip_has_mips_and_relief() {
        // Without a mip chain the motif shimmered as it receded; the
        // normal map is what makes it read as embossed, not printed.
        for theme in THEMES {
            let colour = rail_texture(theme);
            let normal = rail_normal(theme);
            assert!(
                colour.texture_descriptor.mip_level_count > 1,
                "{theme} colour"
            );
            assert!(
                normal.texture_descriptor.mip_level_count > 1,
                "{theme} normal"
            );
            let data = normal.data.as_ref().expect("normal texels");
            let tilted = data
                .as_chunks::<4>()
                .0
                .iter()
                .take(super::RAIL_TILE * super::RAIL_TILE)
                // Leaning by more than ~5°. The stadium's broad bands
                // stand far gentler than a rivet, so the bar is "some
                // relief", not "steep relief".
                .filter(|t| t[2] < 254)
                .count();
            assert!(
                tilted > super::RAIL_TILE * super::RAIL_TILE / 20,
                "{theme}: relief on {tilted} texels"
            );
            // And no theme's steepest flank goes past the chosen lean
            // by more than the texel rounding.
            let steepest = data
                .as_chunks::<4>()
                .0
                .iter()
                .take(super::RAIL_TILE * super::RAIL_TILE)
                .map(|t| t[2])
                .min()
                .expect("texels");
            let floor = (super::RAIL_LEAN.cos() * 0.5 + 0.5) * 255.0;
            assert!(
                f32::from(steepest) >= floor - 2.0,
                "{theme}: {steepest} vs {floor}"
            );
        }
    }

    #[test]
    fn the_contact_shadow_is_darkest_at_the_neck_and_gone_at_its_end() {
        assert!((contact_shade(0.0) - CONTACT_PEAK).abs() < 1e-6);
        assert!(contact_shade(1.0).abs() < 1e-6, "no visible outer border");
        // Blended in linear light, anything under ~0.3 barely shows:
        // the band must still be past that a third of the way out.
        assert!(
            contact_shade(0.33) > 0.5,
            "holds its dark: {}",
            contact_shade(0.33)
        );
        let mut last = f32::INFINITY;
        for i in 0..=40 {
            let a = contact_shade(i as f32 / 40.0);
            assert!(a <= last, "monotone fall-off");
            last = a;
        }
        // The texture carries the same curve: dark at u = 0, clear at u = 1.
        let data = contact_texture().data.expect("texels");
        let alpha: Vec<u8> = data
            .as_chunks::<4>()
            .0
            .iter()
            .take(64)
            .map(|t| t[3])
            .collect();
        assert!(alpha[0] > 140 && alpha[63] < 3, "{alpha:?}");
        assert!(
            data.as_chunks::<4>().0.iter().all(|t| t[..3] == [0, 0, 0]),
            "black"
        );
    }

    fn strip_positions(side: f32) -> Vec<[f32; 3]> {
        let mesh = contact_strip(side, 10.0);
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
            _ => panic!("positions"),
        }
    }

    #[test]
    fn each_contact_strip_starts_at_the_neck_and_runs_outward() {
        for side in [-1.0f32, 1.0] {
            let mesh = contact_strip(side, 10.0);
            let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("uvs");
            };
            for (p, t) in strip_positions(side).iter().zip(uv) {
                // u = 0 (darkest) on the neck's edge, u = 1 at the far side.
                let expected = if t[0] == 0.0 {
                    0.0
                } else {
                    side * CONTACT_WIDTH
                };
                assert!((p[0] - expected).abs() < 1e-6, "side {side}: {p:?} {t:?}");
                assert!(p[1].abs() < 1e-6, "flat on the deck");
            }
            // Faces up for either side: a strip that faced down would
            // be culled and simply never appear.
            let Some(bevy::mesh::Indices::U32(ix)) = mesh.indices() else {
                panic!("indices");
            };
            let p = strip_positions(side);
            for tri in ix.as_chunks::<3>().0 {
                let (a, b, c) = (
                    bevy::math::Vec3::from(p[tri[0] as usize]),
                    bevy::math::Vec3::from(p[tri[1] as usize]),
                    bevy::math::Vec3::from(p[tri[2] as usize]),
                );
                assert!((b - a).cross(c - a).y > 0.0, "side {side} faces up");
            }
        }
    }

    #[test]
    fn the_contact_shadow_begins_outside_the_trim() {
        // It darkens the DECK beside the neck; on the trim it would
        // dim the border the eye reads the neck's edge from.
        for width in [1.2f32, 2.4, 3.5] {
            let edge = neck_outer_edge(width);
            assert!(edge >= width / 2.0 + super::TRIM_OFFSET + super::TRIM_WIDTH / 2.0 - 1e-6);
            assert!(edge < width / 2.0 + 0.3, "and touches it: {edge}");
        }
    }

    /// The theme ids that ship, in the order they are declared.
    const THEMES: [&str; 6] = ["garage", "punk", "metal", "stadium", "psychedelic", "cyber"];

    /// A coarse sampling of one strip, along its length.
    fn strip(theme: &str) -> Vec<f32> {
        (0..192)
            .map(|i| rail_shade(theme, 0.5, i as f32 / 192.0))
            .collect()
    }

    #[test]
    fn every_theme_has_its_own_border() {
        // A decorated border only says which stage you are on if the
        // stages do not share one. Compared as a whole strip rather
        // than at a point, because two different motifs can of course
        // cross at a sample.
        for (a, first) in THEMES.iter().enumerate() {
            for second in THEMES.iter().skip(a + 1) {
                let (x, y) = (strip(first), strip(second));
                let difference: f32 =
                    x.iter().zip(&y).map(|(p, q)| (p - q).abs()).sum::<f32>() / x.len() as f32;
                assert!(
                    difference > 0.05,
                    "{first} and {second} draw nearly the same border ({difference:.3})"
                );
            }
        }
    }

    #[test]
    fn no_border_is_a_flat_bar() {
        // A flat strip would satisfy "they differ" happily while being
        // a plain painted stripe - the exact thing this replaces.
        for theme in THEMES {
            let values = strip(theme);
            let low = values.iter().copied().fold(f32::MAX, f32::min);
            let high = values.iter().copied().fold(f32::MIN, f32::max);
            assert!(
                high - low > 0.25,
                "{theme}'s border spans only {:.3} - it is a painted stripe",
                high - low
            );
        }
    }

    #[test]
    fn every_border_tiles_without_a_seam() {
        // The tile repeats 34 times down the neck; a motif with a
        // fractional count per tile (the old psychedelic and stadium
        // waves) breaks at every repeat. Almost every texel must match
        // its twin one tile further on — the few exceptions are float
        // rounding exactly on an anti-aliased edge.
        for theme in THEMES {
            let mut off = 0;
            for i in 0..64 {
                for j in 0..256 {
                    let (u, v) = ((i as f32 + 0.5) / 64.0, (j as f32 + 0.5) / 256.0);
                    if (rail_shade(theme, u, v) - rail_shade(theme, u, v + 1.0)).abs() > 0.02 {
                        off += 1;
                    }
                }
            }
            assert!(
                off < 64 * 256 / 100,
                "{theme}: {off} texels break at the seam"
            );
        }
    }

    #[test]
    fn every_border_has_real_edges() {
        // "Pixelbrei": borders drawn from soft waves and ramps have no
        // edge anywhere, and at any resolution read as a smear. Down
        // the strip's middle, one texel apart, each motif must jump.
        for theme in THEMES {
            let n = 512;
            let steepest = (0..n)
                .map(|j| {
                    let (a, b) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
                    (rail_shade(theme, 0.5, a) - rail_shade(theme, 0.5, b)).abs()
                })
                .fold(0.0f32, f32::max);
            assert!(
                steepest > 0.3,
                "{theme}'s sharpest edge is {steepest:.3} a texel"
            );
        }
    }

    #[test]
    fn a_rivet_is_round_in_metres_not_in_texels() {
        // The strip is 0.17 m across and a tile 0.84 m along; drawn in
        // texture units, circles came out five times longer than wide.
        // Measure one rivet's extent both ways, in metres.
        let (w, l) = (super::TRIM_WIDTH, super::TRIM_TILE_LENGTH);
        let period = l / 20.0;
        let on = |x: f32, y: f32| rail_shade("garage", x / w, y / l) > 0.4;
        let (cx, cy) = (w / 2.0, period / 2.0);
        let reach = |dx: f32, dy: f32| {
            (0..200)
                .map(|k| k as f32 * 0.0002)
                .take_while(|&t| on(cx + dx * t, cy + dy * t))
                .count() as f32
                * 0.0002
        };
        let (across, along) = (reach(1.0, 0.0), reach(0.0, 1.0));
        assert!(across > 0.008, "a rivet exists: {across}");
        assert!((across - along).abs() < 0.003, "round: {across} × {along}");
    }

    #[test]
    fn an_unknown_theme_still_gets_a_surface() {
        let values = strip("no-such-theme");
        let low = values.iter().copied().fold(f32::MAX, f32::min);
        let high = values.iter().copied().fold(f32::MIN, f32::max);
        assert!(high - low > 0.25, "the fallback border is flat");
    }

    #[test]
    fn shading_stays_in_range_and_repeats() {
        for theme in THEMES {
            for i in 0..64 {
                for j in 0..64 {
                    let (u, v) = (i as f32 / 64.0, j as f32 / 64.0);
                    let shade = rail_shade(theme, u, v);
                    assert!(
                        (0.0..=1.0).contains(&shade),
                        "{theme} left the range at ({u}, {v}): {shade}"
                    );
                }
            }
            // Deterministic: the texture is generated once per run and
            // has to be the same texture every run.
            assert!(
                (rail_shade(theme, 0.3, 0.7) - rail_shade(theme, 0.3, 0.7)).abs() < f32::EPSILON
            );
        }
    }
}

#[cfg(test)]
mod sustain_pulse_tests {
    use super::sustain_pulse;

    #[test]
    fn a_held_sustain_never_goes_dark() {
        // Blinking out would read as a DROPPED hold, which is a
        // different thing entirely and already has its own picture.
        for step in 0..400 {
            let glow = sustain_pulse(f64::from(step) * 0.01);
            assert!(glow >= 1.5, "the tail dimmed to {glow}");
        }
    }

    #[test]
    fn the_glow_actually_moves() {
        // A constant would satisfy the floor above perfectly well and
        // be a missing feature.
        let values: Vec<f32> = (0..400)
            .map(|s| sustain_pulse(f64::from(s) * 0.01))
            .collect();
        let low = values.iter().copied().fold(f32::MAX, f32::min);
        let high = values.iter().copied().fold(f32::MIN, f32::max);
        assert!(high - low > 2.0, "the pulse spans only {}", high - low);
    }

    #[test]
    fn the_pulse_keeps_time() {
        // Driven from the song clock, so one period is one period
        // however the frame rate wanders.
        let period = 1.0 / 7.0;
        for beat in 0..5 {
            let a = sustain_pulse(0.123);
            let b = sustain_pulse(f64::from(beat).mul_add(period, 0.123));
            assert!((a - b).abs() < 1e-3, "period drifted at {beat}");
        }
    }
}

#[cfg(test)]
mod star_tests {
    use super::{led_pulse, star_outline};

    #[test]
    fn the_backline_tone_really_opposes_the_accent() {
        use super::complementary;
        // Half the hue wheel away, lightness kept: red must come
        // back cyan-ish, not darker red and not grey.
        let red = bevy::color::Color::srgb(0.9, 0.15, 0.1);
        let opposite = bevy::color::Hsla::from(complementary(red).to_srgba());
        let original = bevy::color::Hsla::from(red.to_srgba());
        let delta = (opposite.hue - original.hue).rem_euclid(360.0);
        assert!(
            (delta - 180.0).abs() < 1.0,
            "hue must swing half the wheel, swung {delta}"
        );
        assert!((opposite.lightness - original.lightness).abs() < 1e-4);
        assert!(opposite.saturation > 0.5, "the opposite must stay a colour");
    }

    #[test]
    fn the_led_wall_swells_on_the_beat_and_never_shrinks_below_rest() {
        // On the beat: full swell; off the beat: at rest — and the
        // rectified sine never dips under 1.0 (a wall shrinking
        // below its sockets would read as broken panels).
        assert!((led_pulse(0.5, 0.0) - 1.16).abs() < 1e-6);
        assert!((led_pulse(0.0, 0.0) - 1.0).abs() < 1e-6);
        for step in 0..40 {
            let beats = step as f32 * 0.173;
            assert!(led_pulse(beats, 1.3) >= 1.0 - 1e-6);
        }
    }

    #[test]
    fn the_star_is_five_points_of_alternating_radius() {
        let outer = 1.0f32;
        let inner = 0.5f32;
        let outline = star_outline(5, outer, inner);
        assert_eq!(outline.len(), 10, "five points, five valleys");
        for (i, [x, z]) in outline.iter().enumerate() {
            let radius = (x * x + z * z).sqrt();
            let wanted = if i % 2 == 0 { outer } else { inner };
            assert!(
                (radius - wanted).abs() < 1e-5,
                "vertex {i} sits at radius {radius}, wanted {wanted}"
            );
        }
        // The first vertex is the tip pointing up the neck (−Z), so
        // the star reads upright from the player's seat.
        assert!(outline[0][0].abs() < 1e-5 && outline[0][1] < 0.0);
    }
}

#[cfg(test)]
mod instrument_neck_tests {
    use super::*;

    #[test]
    fn the_board_is_dark_enough_for_the_gems_in_every_theme() {
        // The point of the neck: the gems must be the brightest thing
        // on it. Checked per theme, because the board keeps the
        // theme's hue and a light theme could have slipped through.
        for theme in &crate::theme::THEMES {
            let neon = theme.background.mix(&Color::WHITE, 0.16).luminance();
            let instrument = instrument_board_color(*theme).luminance();
            assert!(
                instrument < neon * 0.6,
                "{}: instrument board {instrument} is not well under neon {neon}",
                theme.id
            );
        }
    }

    #[test]
    fn strings_are_one_shade_for_all_five_lanes() {
        // Lane identity lives in the buttons and the gems; a string
        // that told you its lane would be the neon line back again.
        let theme = crate::theme::THEMES[0];
        let string = string_color(theme);
        for lane in Lane::ALL {
            assert_ne!(
                string,
                theme.lane_color(lane),
                "a string must not be a lane colour"
            );
        }
        // And pale: brighter than the board it lies on.
        assert!(string.luminance() > instrument_board_color(theme).luminance() * 2.0);
    }

    #[test]
    fn saturate_pushes_toward_full_and_never_desaturates() {
        let dull = Color::hsl(30.0, 0.4, 0.5);
        let boosted: bevy::color::Hsla = saturate(dull, 0.5).into();
        assert!(
            (boosted.saturation - 0.7).abs() < 1e-4,
            "got {}",
            boosted.saturation
        );
        // Zero amount is the identity; a full amount is fully saturated.
        let same: bevy::color::Hsla = saturate(dull, 0.0).into();
        assert!((same.saturation - 0.4).abs() < 1e-4);
        let full: bevy::color::Hsla = saturate(dull, 1.0).into();
        assert!((full.saturation - 1.0).abs() < 1e-4);
        // A grey has no hue to saturate toward — it stays grey rather
        // than inventing one. (The first version of `saturate` turned
        // it red: HSL stores a grey's hue as 0.)
        let grey: bevy::color::Srgba = saturate(Color::srgb(0.5, 0.5, 0.5), 1.0).into();
        assert!(
            (grey.red - grey.green).abs() < 1e-4 && (grey.green - grey.blue).abs() < 1e-4,
            "a grey came back as {grey:?}"
        );
        // Out-of-range amounts are clamped, not trusted.
        let over: bevy::color::Hsla = saturate(dull, 7.0).into();
        assert!(over.saturation <= 1.0 + 1e-6);
    }

    #[test]
    fn a_hopo_wears_a_bigger_centre_than_a_strum_note_and_both_fit() {
        // User, 2026-09-02: "der weiße knopf in den hammer button soll
        // größer sein." Larger in absolute terms, not merely relative
        // to the smaller face — and still inside it, or the cap would
        // swallow the coloured ring that names the lane.
        let gem = 0.17f32;
        let strum = centre_radius(gem, false);
        let hopo = centre_radius(gem, true);
        assert!(
            hopo > strum,
            "hopo {hopo} must be larger than strum {strum}"
        );
        assert!(hopo < gem, "the HOPO centre must sit inside the HOPO face");
        assert!(
            strum < gem,
            "the strum centre must sit inside the strum face"
        );
        // And the HOPO keeps a visible coloured ring around its cap.
        assert!(gem - hopo > gem * 0.15, "a coloured ring must remain");
    }

    #[test]
    fn the_strum_note_is_a_black_ring_around_a_small_point() {
        // The genre's own description, verified against two sources
        // after the user reported "all buttons now have a white dot":
        // regular notes have a black circle AROUND the white circle.
        // So the ring must start at the centre's edge, be wider than
        // the centre is, and leave coloured cap outside it.
        let gem = 0.17f32;
        let centre = centre_radius(gem, false);
        let (inner, outer) = face_ring_radii(gem);
        assert!(
            (inner - centre).abs() < 1e-6,
            "the ring starts where the point ends"
        );
        assert!(
            outer - inner > centre,
            "the ring is the feature, wider than the point"
        );
        assert!(outer < gem * 0.6, "and coloured cap remains outside it");
    }

    #[test]
    fn the_sustain_core_is_paler_than_its_lane() {
        let theme = crate::theme::THEMES[0];
        for lane in Lane::ALL {
            let core: bevy::color::Hsla = core_color(&lane, theme).into();
            let own: bevy::color::Hsla = theme.lane_color(lane).into();
            assert!(
                core.lightness > own.lightness,
                "the core must be the lighter one"
            );
        }
    }

    #[test]
    fn the_back_corner_fills_graze_the_deck_from_outside_the_room() {
        // Reported: the floor was gone at the back left and right.
        // These two exist to answer that, and where they hang is the
        // whole of it — inboard they would wash the crowd, high they
        // would light the band, downstage they would double the
        // washes that already cover the middle of the deck.
        use super::super::crowd::BARRIER_X;
        for side in [-1.0f32, 1.0] {
            let p = back_fill_position(side);
            assert_eq!(p.x.signum(), side, "one per side");
            assert!(
                p.x.abs() > 6.5,
                "outboard of the deck's own edge: {}",
                p.x.abs()
            );
            assert!(p.x.abs() > BARRIER_X + 3.0, "and well clear of the crowd");
            assert!(p.y < 4.0, "low enough to graze rather than wash: {}", p.y);
            assert!(p.z < -20.0, "upstage, where the deck went dark: {}", p.z);
        }
    }

    #[test]
    fn the_decks_lacquer_is_too_broad_to_burn_a_point_light_into_it() {
        // Reported as "diese lichtkegel stören": two hard white blobs
        // on the deck either side of the highway. They were the
        // SPECULAR REFLECTIONS of the venue's two coloured washes —
        // 1.5-million-lumen POINT lights — in a lacquer sharp enough
        // to mirror them. Predicted from the mirror geometry at
        // screen (375, 541) and (905, 541) on a 1280-wide frame, and
        // that is where the blown-out white was.
        //
        // A point light reflected in a tight coat is a point. The
        // coat has to be broad enough to spread it.
        //
        // Both bounds are compile-time: they are facts about a
        // constant, so breaking one should not need the test to run.
        const {
            assert!(
                DECK_CLEARCOAT_ROUGHNESS >= 0.30,
                "the lacquer is tight enough to mirror a point light"
            );
            // ... and still a coat rather than another layer of
            // timber: the whole point of a clearcoat is a SECOND,
            // tighter lobe over the wood's own (0.30 on the flat of a
            // board, rising into the scuffs and gaps).
            assert!(
                DECK_CLEARCOAT_ROUGHNESS < 0.55,
                "the coat has stopped being a coat"
            );
        }
        assert!(
            (0.0..1.0).contains(&DECK_CLEARCOAT),
            "a deck is sealed, not chromed: {DECK_CLEARCOAT}"
        );
    }

    #[test]
    fn the_fog_leaves_the_strike_line_clear_and_the_far_end_dim() {
        // Camera distances from setup_stage's placement.
        let strike = 6.1f32;
        let far_end = 31.4f32;
        let back_wall = 45.0f32;
        let intensity = |d: f32| 1.0 - ((FOG_END - d) / (FOG_END - FOG_START)).clamp(0.0, 1.0);
        assert!(
            intensity(strike) < 1e-6,
            "the strike line must not be fogged at all"
        );
        let end = intensity(far_end);
        assert!(
            (0.35..=0.65).contains(&end),
            "the far end should be about half fogged, got {end}"
        );
        // The band stands a few units past the neck's end, straight
        // down the view: it must be more out of the fog than in it.
        let (_, band_z, _) = super::super::band::stand(super::super::band::Role::Guitarist);
        let band = intensity(far_end + (-26.0 - band_z));
        assert!(band < 0.5, "the band stands in the fog, {band}");
        assert!(band > end, "and still further back than the neck's end");
        let wall = intensity(back_wall);
        assert!(
            wall < 1.0,
            "the venue must never vanish into a hole, got {wall}"
        );
        assert!(wall > end, "the venue must recede further than the neck");
    }
}

#[cfg(test)]
mod star_impulse_tests {
    use super::*;

    /// The recorded failure of this file's own hype wash: a lifted
    /// fretboard — by far the largest tinted surface — became a lamp
    /// and the bloom pass washed the whole venue. The star impulse is
    /// far brighter than that wash, so the same rule binds it: the
    /// edges carry the flash, the board gets a floor.
    #[test]
    fn the_edges_carry_the_flash_and_the_board_only_a_floor() {
        // The board (`glow_lift` 0.0) against a rail (0.8).
        let board = star_glow(0.0, 1.0);
        let rail = star_glow(0.8, 1.0);
        assert!(board > 0.0, "the HIGHWAY must visibly light up");
        assert!(
            rail > board * 5.0,
            "but the surfaces that exist to light must dominate it: \
             board {board}, rail {rail}"
        );
        // Nothing at rest, and nothing past the impulse.
        assert_eq!(star_glow(0.8, 0.0), 0.0);
        assert_eq!(star_glow(0.0, 0.0), 0.0);
        // A lift out of range cannot drive it past its peak.
        assert_eq!(star_glow(0.8, 9.0), star_glow(0.8, 1.0));
        assert_eq!(star_glow(0.8, -1.0), 0.0);
    }

    /// The impulse may not outshine the thing the player is reading.
    #[test]
    fn a_landing_note_still_reads_louder_than_the_glow_it_lands_in() {
        // A clean hit drives a receptor to 9.0; the impulse's flare
        // must stay under that, or a note hit during the tail would
        // be less visible than the tail.
        // The effect may never make the next note harder to judge,
        // and the neck never goes pure white.
        const { assert!(STAR_RECEPTOR_GLOW < 9.0) };
        assert!(star_white(1.0, 1.0) < 1.0, "the neck stays readable");
    }

    /// The whitening obeys the same rule as the glow, because the
    /// emissive is computed FROM the base colour: a board whitened
    /// like a rail would glow like one.
    #[test]
    fn the_board_whitens_a_fraction_of_what_the_rails_do() {
        let board = star_white(0.0, 1.0);
        let rail = star_white(0.8, 1.0);
        assert!(board > 0.0, "the board still visibly brightens");
        assert!(
            rail > board * 3.0,
            "but the frame carries the flash: board {board}, rail {rail}"
        );
        assert_eq!(star_white(0.8, 0.0), 0.0, "nothing at rest");
        assert_eq!(
            star_white(0.8, 9.0),
            star_white(0.8, 1.0),
            "and a lift out of range cannot drive it past its peak"
        );
        assert_eq!(star_white(0.0, -1.0), 0.0);
        assert_eq!(
            star_white(10.0, 1.0),
            0.75,
            "and a surface that is nothing but lamp still stops short \
             of white — a neck the player cannot read is not feedback"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod shadow_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::light::NotShadowCaster;

    /// Every blended or additive mesh the venue spawns — haze,
    /// mantles, halos, lenses, the grille cloth — carries
    /// `NotShadowCaster`: a ghost that cast a solid shadow would be a
    /// black wall on the deck.
    #[test]
    fn a_ghost_casts_no_shadow() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<Image>();
        app.world_mut()
            .run_system_once(crate::shapes::build_shapes)
            .expect("valid test fixture");
        app.world_mut()
            .run_system_once(crate::surfaces::build_surfaces)
            .expect("valid test fixture");
        app.world_mut()
            .run_system_once(
                |mut commands: Commands,
                 mut meshes: ResMut<Assets<Mesh>>,
                 mut materials: ResMut<Assets<StandardMaterial>>,
                 mut images: ResMut<Assets<Image>>,
                 shapes: Res<crate::shapes::LaneShapes>,
                 surfaces: Res<crate::surfaces::StageSurfaces>| {
                    spawn_venue(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        &shapes,
                        &surfaces,
                        crate::theme::ActiveTheme::default().0,
                        true,
                    );
                },
            )
            .expect("valid test fixture");
        let world = app.world_mut();
        let mut ghosts = 0;
        let mut solids = 0;
        let mut meshes = world.query::<(Entity, &MeshMaterial3d<StandardMaterial>)>();
        let handles: Vec<(Entity, Handle<StandardMaterial>)> = meshes
            .iter(world)
            .map(|(entity, material)| (entity, material.0.clone()))
            .collect();
        for (entity, handle) in handles {
            let material = world
                .resource::<Assets<StandardMaterial>>()
                .get(&handle)
                .expect("a spawned material exists");
            if material.alpha_mode == AlphaMode::Opaque {
                solids += 1;
            } else {
                ghosts += 1;
                assert!(
                    world.get::<NotShadowCaster>(entity).is_some(),
                    "{entity:?} is a ghost ({:?}) without NotShadowCaster",
                    material.alpha_mode
                );
            }
        }
        assert!(
            ghosts >= 20,
            "haze, mantles, halos, lenses and cloth: {ghosts}"
        );
        assert!(solids >= 100, "the venue is mostly solid: {solids}");
    }
}

#[cfg(test)]
mod miss_feedback_tests {
    use super::*;

    #[test]
    fn miss_paints_all_own_neck_surfaces_and_restores_them_without_touching_a_rival() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<crate::theme::ActiveTheme>()
            .init_resource::<super::super::starpower::StarPower>()
            .init_resource::<super::super::miss_feedback::MissVisual>()
            .insert_resource(Settings {
                miss_effect: crate::config::MissEffect::HighwayFlash,
                miss_color: crate::config::MissColor::Cyan,
                stage_3d: true,
                ..default()
            })
            .add_systems(Update, tint_stage_for_hype);
        let mut handles = Vec::new();
        for player in 0..2 {
            app.world_mut().spawn((
                PlayerIndex(player),
                PlayerSession {
                    session: tests::phrase_session(),
                    frame_events: Vec::new(),
                    spawn_cursor: 0,
                },
            ));
            for _ in 0..2 {
                let handle = app
                    .world_mut()
                    .resource_mut::<Assets<StandardMaterial>>()
                    .add(StandardMaterial::default());
                app.world_mut().spawn((
                    HypeTinted {
                        player,
                        base: Color::srgb(0.15, 0.2, 0.25),
                        base_glow: 0.1,
                        glow_lift: 2.0,
                        reach: 0.8,
                    },
                    MeshMaterial3d(handle.clone()),
                ));
                handles.push(handle);
            }
        }
        app.update();
        let before: Vec<_> = handles
            .iter()
            .map(|handle| {
                app.world()
                    .resource::<Assets<StandardMaterial>>()
                    .get(handle)
                    .expect("material")
                    .base_color
            })
            .collect();
        app.world_mut()
            .resource_mut::<super::super::miss_feedback::MissVisual>()
            .trigger(0, 0.0, 1.0);
        app.update();
        for (index, handle) in handles.iter().enumerate() {
            let color = app
                .world()
                .resource::<Assets<StandardMaterial>>()
                .get(handle)
                .expect("material")
                .base_color;
            assert_eq!(
                color != before[index],
                index < 2,
                "every surface of only the owning neck changes"
            );
        }
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(1));
        app.update();
        for (index, handle) in handles.iter().enumerate() {
            assert_eq!(
                app.world()
                    .resource::<Assets<StandardMaterial>>()
                    .get(handle)
                    .expect("material")
                    .base_color,
                before[index],
                "every surface returns to its original colour"
            );
        }
    }
}

#[cfg(test)]
mod whammy_mesh_tests {
    use super::*;
    #[test]
    fn held_wave_keeps_hit_line_pinned_restores_and_does_not_bend_neighbor_meshes() {
        let mut meshes = Assets::<Mesh>::default();
        let template = meshes.add(crate::gameplay::ribbon::strip_mesh(
            0.06,
            crate::gameplay::ribbon::SEGMENTS,
        ));
        let (owned, mut wave) = whammy_mesh(&mut meshes, &template);
        let original = wave.shape.clone();
        deform_sustain_mesh(
            &mut meshes.get_mut(&owned.0).expect("valid test fixture"),
            &mut wave,
            0.031,
            1.0,
            0.4,
        );
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(bent)) = meshes
            .get(&owned.0)
            .expect("valid test fixture")
            .attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions")
        };
        assert!(
            bent.iter()
                .zip(&original)
                .any(|(p, r)| (p[0] - r[0]).abs() > 0.01)
        );
        for (p, r) in bent.iter().zip(&original).filter(|(_, r)| r[1] > 0.4999) {
            assert!((p[0] - r[0]).abs() < 0.00001);
        }
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(neighbor)) = meshes
            .get(&template)
            .expect("valid test fixture")
            .attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("template")
        };
        assert_eq!(neighbor, &original);
        deform_sustain_mesh(
            &mut meshes.get_mut(&owned.0).expect("valid test fixture"),
            &mut wave,
            0.5,
            0.0,
            0.4,
        );
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(restored)) = meshes
            .get(&owned.0)
            .expect("valid test fixture")
            .attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions")
        };
        assert_eq!(restored, &original);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod fret_bar_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// A bar out of view keeps its transform untouched — the song has
    /// a bar per beat, and moving all of them each frame was the cost —
    /// while a bar in view is placed, and a bar leaving view is placed
    /// on its way out.
    #[test]
    fn only_bars_in_view_or_leaving_it_are_moved() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<StandardMaterial>>();
        let settings = Settings {
            stage_3d: true,
            ..Settings::default()
        };
        let mut clock = GameClock::default();
        clock.begin(0.0, 10.0);
        let pool = {
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            FretBarMaterials(
                (0..FRET_FADE_LEVELS)
                    .map(|level| materials.add(fret_bar_material(fade_of_level(level))))
                    .collect(),
            )
        };
        app.insert_resource(settings)
            .insert_resource(clock)
            .insert_resource(pool);
        let bar = |time_s: f64, visibility: Visibility| {
            (
                FretBar {
                    time_s,
                    downbeat: true,
                },
                Transform::from_xyz(0.0, 0.0, -900.0),
                MeshMaterial3d::<StandardMaterial>::default(),
                visibility,
            )
        };
        let world = app.world_mut();
        let far_hidden = world.spawn(bar(500.0, Visibility::Hidden)).id();
        let near = world.spawn(bar(10.5, Visibility::Inherited)).id();
        let leaving = world.spawn(bar(400.0, Visibility::Inherited)).id();
        world
            .run_system_once(move_fret_bars)
            .expect("valid fixture");
        let z = |e: Entity| world.get::<Transform>(e).unwrap().translation.z;
        assert_eq!(z(far_hidden), -900.0, "a hidden bar is not moved");
        assert_ne!(z(near), -900.0, "a bar in view is placed");
        assert_ne!(
            z(leaving),
            -900.0,
            "a bar leaving view is placed on its way out"
        );
        assert_eq!(
            *world.get::<Visibility>(leaving).unwrap(),
            Visibility::Hidden
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod burst_rest_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// A spent burst ring is hidden and not rescaled; a live one is
    /// shown and spreads.
    #[test]
    fn a_spent_burst_is_hidden_and_a_live_one_drawn() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<crate::theme::ActiveTheme>()
            .init_resource::<super::super::starpower::StarPower>()
            .init_resource::<FretHeat>()
            .insert_resource(Settings {
                stage_3d: true,
                ..Settings::default()
            })
            .add_message::<super::super::SessionFeedback>();
        let material = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let parked = Transform::from_scale(Vec3::splat(7.0));
        let mut burst = |life: f32| {
            app.world_mut()
                .spawn((
                    HitBurst {
                        player: 0,
                        lane: Lane::One,
                        life,
                    },
                    parked,
                    Visibility::Inherited,
                    MeshMaterial3d(material.clone()),
                ))
                .id()
        };
        let spent = burst(0.0);
        let live = burst(0.6);
        let world = app.world_mut();
        world
            .run_system_once(update_receptors)
            .expect("valid fixture");
        assert_eq!(*world.get::<Visibility>(spent).unwrap(), Visibility::Hidden);
        assert_eq!(
            *world.get::<Transform>(spent).unwrap(),
            parked,
            "a spent ring is not rescaled"
        );
        assert_eq!(
            *world.get::<Visibility>(live).unwrap(),
            Visibility::Inherited
        );
        assert_ne!(
            *world.get::<Transform>(live).unwrap(),
            parked,
            "a live ring spreads"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod sustain_look_tests {
    use super::*;

    /// Tails spawned from an unchanged lane colour share one material;
    /// a Hype tint in between gives the next tail a new snapshot and
    /// leaves the earlier tails' material as it was.
    #[test]
    fn tails_share_a_snapshot_until_the_lane_colour_moves() {
        let mut materials = Assets::<StandardMaterial>::default();
        let lane = materials.add(StandardMaterial {
            base_color: Color::srgb(0.1, 0.8, 0.2),
            emissive: LinearRgba::rgb(0.2, 1.0, 0.3),
            ..default()
        });
        let mut looks = SustainLooks::default();
        let band = Handle::<Image>::default();
        let lit =
            |colour: Color| crate::gameplay::ribbon::lit(colour, crate::gameplay::ribbon::REST);
        let first = looks.tail(&mut materials, 0, &lane, &band);
        assert_ne!(first, lane, "never the lane's own material");
        assert_eq!(looks.tail(&mut materials, 0, &lane, &band), first);
        let look = materials.get(&first).unwrap();
        assert_eq!(look.base_color, lit(Color::srgb(0.1, 0.8, 0.2)));
        // Light added to the board, shaped by the band's texture: an
        // unlit surface draws no emissive at all.
        assert!(look.unlit && look.alpha_mode == AlphaMode::Add);
        assert_eq!(look.base_color_texture, Some(band.clone()));
        assert_eq!(look.emissive, LinearRgba::BLACK);

        materials.get_mut(&lane).unwrap().base_color = Color::srgb(0.9, 0.8, 0.2);
        let tinted = looks.tail(&mut materials, 0, &lane, &band);
        assert_ne!(tinted, first);
        assert_eq!(
            materials.get(&tinted).unwrap().base_color,
            lit(Color::srgb(0.9, 0.8, 0.2))
        );
        assert_eq!(
            materials.get(&first).unwrap().base_color,
            lit(Color::srgb(0.1, 0.8, 0.2)),
            "a tail keeps the colour it was spawned with"
        );

        let other_lane = looks.tail(&mut materials, 1, &lane, &band);
        assert_ne!(other_lane, tinted, "each lane keeps its own snapshot");
    }

    #[test]
    fn cores_share_one_material_per_lane_colour() {
        let mut materials = Assets::<StandardMaterial>::default();
        let mut looks = SustainLooks::default();
        let pale = Color::srgb(0.9, 0.95, 0.9);
        let line = Handle::<Image>::default();
        let a = looks.core(&mut materials, 2, pale, &line);
        assert_eq!(looks.core(&mut materials, 2, pale, &line), a);
        let look = materials.get(&a).unwrap();
        assert_eq!(
            look.base_color,
            crate::gameplay::ribbon::lit(pale, CORE_REST)
        );
        assert!(look.unlit && look.alpha_mode == AlphaMode::Add);
        assert_ne!(looks.core(&mut materials, 2, Color::WHITE, &line), a);
    }
}
