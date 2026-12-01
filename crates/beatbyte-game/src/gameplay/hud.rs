//! Per-player HUD blocks in world space, anchored above each highway.
//!
//! World-space text follows the highway layout for any player count —
//! the same code serves solo and four-player splits.

use beatbyte_core::SessionEvent;
use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::{GameplayScreen, HighwayLayout, PlayerIndex, PlayerSession, player_color};
use crate::palette;
use crate::shapes::{TUBE_H, TUBE_W};
use crate::ui::UiFont;

/// Score line marker.
#[derive(Component)]
pub struct ScoreText(pub usize);
/// Combo line marker.
#[derive(Component)]
pub struct ComboText(pub usize);
/// Multiplier marker.
#[derive(Component)]
pub struct MultiplierText(pub usize);
/// The Hype meter fill sprite.
#[derive(Component)]
pub struct HypeFill(pub usize);

/// The dim leading zeros behind the solo score counter.
#[derive(Component)]
pub struct ScorePad;

/// One bead of the streak row, lit as the next multiplier approaches.
#[derive(Component)]
pub struct StreakBead(pub u32);

/// A streak bulb's socket ring — its rim lights with the fill.
#[derive(Component)]
pub struct BulbRim;

/// The frame around the multiplier, which lights while hype runs.
#[derive(Component)]
pub struct MultiplierBox;

/// The line under the meter: what the player can do with it now.
#[derive(Component)]
pub struct HypeReadyText;

/// The Hype gauge's needle (solo panel).
#[derive(Component)]
pub struct HypeNeedle;

/// The solo plate's Hype tube: a vertical fill scaled in Y from the
/// bottom.
#[derive(Component)]
pub struct HypeTubeFill;

/// The bright cap riding the top of the Hype fill.
#[derive(Component)]
pub struct HypeMeniscus;

/// The band of light travelling up the charged column.
#[derive(Component)]
pub struct HypeShimmer;

/// The glass housing around the Hype column.
#[derive(Component)]
pub struct HypeGlass;

/// The ornaments around the Hype tube — everything that is not the
/// column itself. One enum, one query, one system: a marker per part
/// would need a `Without<>` for every other part on every query.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HypeOrnament {
    /// The five-point star crowning the tube: dim while charging, lit
    /// and breathing once there is enough to fire, spinning while it
    /// runs. The genre's glyph for this power.
    Star,
    /// The dark star behind the lit one, a touch larger: an outline
    /// that separates the crown from the plate whatever colour the
    /// crown is.
    StarShadow,
    /// The soft light behind the star.
    StarHalo,
    /// The soft light behind the tube.
    TubeHalo,
    /// One of the sparks drifting up inside the charge.
    Spark(usize),
}

/// Where an ornament is measured from — the sparks' home is the
/// fill's base, and their transform is rewritten every frame.
#[derive(Component, Clone, Copy, Debug)]
pub struct HypeAnchor(pub Vec2);

/// The tube's animated state this frame, published by
/// [`animate_hype_tube`] for the ornaments to follow: the eased column
/// (0..1) and the breathing (0..1).
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct HypeTubeState {
    /// The column's eased fill, 0..1.
    pub column: f32,
    /// The breathing, 0..1, already scaled by effect intensity.
    pub glow: f32,
}

/// The solo plate's rock-meter dial face (the arc under the needle):
/// one band per [`MeterZone`], each carrying its zone.
#[derive(Component)]
pub struct MeterDial;

/// Which zone's band of the dial a sprite is.
#[derive(Component, Clone, Copy)]
pub struct DialBand(pub MeterZone);

/// A multiplayer highway's rock-meter bar (left-anchored fill).
#[derive(Component)]
pub struct MeterFill(pub usize);

/// Which region of the rock meter a value sits in — the dial is
/// tinted by it and the crowd's mood is read off it at a glance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeterZone {
    /// Under a quarter: the crowd is turning, the dial pulses red.
    Critical,
    /// Under half: not yet won.
    Low,
    /// Half and above: the room is with you.
    Fine,
}

/// Classify a rock-meter value. Pure — tested.
#[must_use]
pub fn meter_zone(meter: f32) -> MeterZone {
    if meter < 0.25 {
        MeterZone::Critical
    } else if meter < 0.5 {
        MeterZone::Low
    } else {
        MeterZone::Fine
    }
}

/// The colour a zone paints the dial and the bars.
#[must_use]
pub fn zone_color(zone: MeterZone) -> Color {
    match zone {
        MeterZone::Critical => palette::MISS,
        MeterZone::Low => palette::GOOD,
        MeterZone::Fine => palette::PERFECT,
    }
}

/// The dial's three bands in the order `LaneShapes::gauge_bands`
/// hands them out — the empty end first, which is where the crowd
/// turns.
pub const DIAL_BANDS: [MeterZone; 3] = [MeterZone::Critical, MeterZone::Low, MeterZone::Fine];

/// How dim a band sits when the needle is not in it.
const DIAL_BAND_REST: f32 = 0.32;
/// How bright the band under the needle sits.
const DIAL_BAND_LIT: f32 = 0.85;

/// The tint of one band of the dial: every band wears its own zone's
/// colour, the band the needle is in sits lit and the others rest
/// dark, and while the crowd is turning the critical band pulses
/// between its rest and full colour on `blend` (0..1). Pure — tested.
#[must_use]
pub fn dial_band_color(band: MeterZone, zone: MeterZone, blend: f32) -> Color {
    let tone = zone_color(band);
    if band != zone {
        palette::dimmed(tone, DIAL_BAND_REST)
    } else if zone == MeterZone::Critical {
        palette::dimmed(tone, 0.55).mix(&tone, blend)
    } else {
        palette::dimmed(tone, DIAL_BAND_LIT)
    }
}

/// The hub the gauge needle pivots on (solo panel).
#[derive(Component)]
pub struct HypeHub;

/// The multiplier's pop animation state.
#[derive(Component)]
pub struct MultiplierPop {
    /// The multiplier last shown.
    pub seen: u32,
    /// Seconds since it last changed.
    pub age: f32,
}

/// The streak counter's pop animation state.
#[derive(Component)]
pub struct StreakPop {
    /// The streak value last shown.
    pub seen: u32,
    /// Seconds since it last rose.
    pub age: f32,
    /// The streak that was just lost and for how long it has been
    /// falling, while the counter shows it break.
    pub broken: Option<(u32, f32)>,
    /// Where the counter rests; set the first time it is animated.
    pub home: Option<Vec3>,
}

/// The needle's rotation for a meter level, radians. The sweep runs
/// −80°..+80° (empty → full) rather than the full half circle: a
/// needle lying flat on the horizon reads as broken, not as empty.
#[must_use]
pub fn gauge_angle(meter: f32) -> f32 {
    let sweep = 80.0f32.to_radians();
    sweep - meter.clamp(0.0, 1.0) * 2.0 * sweep
}

/// The streak counter's scale over its pop: an instant swell to
/// ~1.4× that settles within a fifth of a second — visible at note
/// rate without turning the corner into a metronome.
#[must_use]
pub fn pop_scale(age: f32) -> f32 {
    let t = (age / 0.2).clamp(0.0, 1.0);
    1.0 + 0.4 * (1.0 - t) * (1.0 - t)
}

/// The shortest streak whose loss is shown: under it a miss costs
/// nothing worth mourning, and early in a song every miss would.
pub const BREAK_MIN: u32 = 10;

/// A lost streak's counter at `age` seconds after the miss: how far it
/// has dropped (pixels), how much of it is left to see (0 to 1) and
/// how far it has tipped (radians). `None` once it is gone, after
/// [`crate::motion::SLOW`]. It hangs for a moment before it falls —
/// long enough to read the number that was lost. Pure — pinned.
#[must_use]
pub fn broken_pose(age: f32) -> Option<(f32, f32, f32)> {
    let slow = crate::motion::SLOW;
    if !(0.0..slow).contains(&age) {
        return None;
    }
    let t = age / slow;
    // The fall: nothing for the first fifth, then gathering speed.
    let fall = ((t - 0.2) / 0.8).max(0.0).powi(2);
    Some((22.0 * fall, 1.0 - fall, -0.14 * fall))
}

/// The multiplier's scale `age` seconds after it changed: thrown
/// large and landing with one swing under its rest size
/// ([`crate::motion::settle`] over [`crate::motion::BASE`]). Pure —
/// pinned.
#[must_use]
pub fn multiplier_scale(age: f32) -> f32 {
    if !age.is_finite() || age < 0.0 {
        return 1.0;
    }
    1.0 + 0.5 * (1.0 - crate::motion::settle(age / crate::motion::BASE))
}

/// Scale and glow of the score counter after its value changes.
/// The response is short enough to settle between dense notes and
/// deliberately smaller than the multiplier pop. Reduced flashing
/// retains a small scale cue and removes the light pulse.
#[must_use]
pub fn score_impact(age: f32, reduced: bool) -> (f32, f32) {
    if !age.is_finite() || age < 0.0 || age >= 0.16 {
        return (1.0, 0.0);
    }
    let falloff = (1.0 - age / 0.16).powi(2);
    let scale = 1.0 + if reduced { 0.025 } else { 0.065 } * falloff;
    let glow = if reduced { 0.0 } else { 0.24 * falloff };
    (scale, glow)
}

/// How long the phrase-complete flash lasts on the Hype meter.
pub const STEP_FLASH_S: f32 = 0.35;
/// How long the crown (and a multiplayer bar) swells for it.
pub const STEP_POP_S: f32 = 0.25;

/// Seconds since each player last completed a special phrase — the
/// one moment the Hype meter is handed a whole step at once, and
/// the moment the tube flashes and its crown pops for. Age-driven,
/// so a second phrase inside the window simply restarts it: nothing
/// stacks, nothing can hang. `INFINITY` is "never".
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct HypeSteps {
    ages: Vec<f32>,
}

impl Default for HypeSteps {
    fn default() -> Self {
        HypeSteps {
            ages: vec![f32::INFINITY; crate::multiplayer::MAX_PLAYERS],
        }
    }
}

impl HypeSteps {
    /// A player just completed a phrase: restart their flash.
    pub fn mark(&mut self, player: usize) {
        if let Some(age) = self.ages.get_mut(player) {
            *age = 0.0;
        }
    }

    /// Advance every flash by a frame.
    pub fn tick(&mut self, dt: f32) {
        for age in &mut self.ages {
            *age += dt.max(0.0);
        }
    }

    /// Seconds since the player's last completed phrase.
    #[must_use]
    pub fn age(&self, player: usize) -> f32 {
        self.ages.get(player).copied().unwrap_or(f32::INFINITY)
    }
}

/// The meter's brightening for a completed phrase, 0..1: full at the
/// moment the step is credited, gone after [`STEP_FLASH_S`], a
/// quadratic fall like the counters' pop. Nothing under reduced
/// flashing — that setting is for people for whom a flash is not a
/// signal; the fill's own rise still shows the step. Pure — tested.
#[must_use]
pub fn step_flash(age: f32, reduced: bool) -> f32 {
    if reduced || !age.is_finite() || age < 0.0 || age >= STEP_FLASH_S {
        return 0.0;
    }
    let t = age / STEP_FLASH_S;
    (1.0 - t) * (1.0 - t)
}

/// The crown's swell for a completed phrase: the counters' pop
/// (~1.4× settling within [`STEP_POP_S`]), halved under reduced
/// flashing so the step is still handed to the eye without the
/// flash. Pure — tested.
#[must_use]
pub fn step_pop(age: f32, reduced: bool) -> f32 {
    if !age.is_finite() || age < 0.0 || age >= STEP_POP_S {
        return 1.0;
    }
    let t = age / STEP_POP_S;
    let swell = if reduced { 0.2 } else { 0.4 };
    1.0 + swell * (1.0 - t) * (1.0 - t)
}

/// Digits the counter reserves. Six is beyond any real score; the
/// point is the fixed width — a number that shifts about as it grows
/// reads as a sentence rather than an instrument.
const SCORE_DIGITS: usize = 6;

/// Beads in the streak row — one multiplier level's worth.
const STREAK_BEADS: u32 = 10;

/// Vertical anchor of the HUD block above each highway.
const HUD_TOP: f32 = 330.0;

// ── Solo corner panels ──────────────────────────────────────────────
//
// Solo play puts the readouts in framed plates in the bottom corners,
// the way the arcade-era games did: score and multiplier bottom-left,
// the meter bottom-right, the highway left alone in between.
//
// The old layout stacked everything above the highway, which the depth
// view could carry but the 3D stage could not: there the neck runs to
// a vanishing point, so "above the highway" is the middle of the
// screen, and the numbers floated in empty space over the horizon.
//
// The ortho projection is `AutoMin{1280, 720}`, so world coordinates
// within ±640 × ±360 are on screen at every window size — the corners
// are reachable in world space and need no screen-space layer.
//
// Multiplayer keeps the per-highway blocks: with two to four necks
// side by side there are no free corners, and a score has to sit above
// the highway it belongs to.

/// Half-width of a corner plate.
const PLATE_W: f32 = 268.0;
/// Half-height of a corner plate.
const PLATE_H: f32 = 122.0;
/// Distance from the viewport edge to a plate.
const PLATE_INSET: f32 = 18.0;
/// Thickness of a plate's border.
const PLATE_BORDER: f32 = 2.0;

/// The filling part of the song-progress bar.
#[derive(Component)]
pub struct SongProgressFill;

/// Bright playhead travelling along the song-progress rail.
#[derive(Component)]
pub struct SongProgressHead;

type SongProgressHeadFilter = (
    With<SongProgressHead>,
    Without<SongProgressFill>,
    Without<SongTimeText>,
    Without<SongTitleText>,
);

/// The elapsed / total readout beside it.
#[derive(Component)]
pub struct SongTimeText;

/// The ribbon's title text - marked so an MC-set song swap can
/// rewrite it (it used to be written once at spawn and never again).
#[derive(Component)]
pub struct SongTitleText;

/// The solo score counter's restrained hit response.
#[derive(Component)]
pub struct ScorePulse {
    seen: u64,
    age: f32,
}

/// Soft light behind the score digits during their hit response.
#[derive(Component)]
pub struct ScoreGlow;

/// Width of the song ribbon, in world units.
const RIBBON_W: f32 = 620.0;

/// Size of the song ribbon's title, in pixels.
///
/// The size was found by being wrong twice, in both directions.
/// 9 → 13 came back as "ich sehe keinen unterschied" — a third more
/// of a very small thing is not a change anybody sees. 18 came back
/// as "sieht nicht gut aus" — though the screenshot that came with it
/// showed the progress bar running through the words, which was a
/// separate fault and is fixed (see [`RIBBON_TEXT_TOP`]). With the
/// strip readable again the answer was "noch etwas größer", and 16 is
/// what the runway allows: at 14 the longest title plus its tag drew
/// x=330..784 against a clock beginning at x=905, so the size may
/// grow by 1.26 before the two touch. 16 spends 1.14 of that and
/// leaves ~56 px clear. The clock keeps its own size — it was never
/// what anybody asked to read.
///
/// The ceiling is the clock, measured off frames rather than
/// computed — text width needs the font engine. The library's
/// longest title (*Santa Esmeralda - Kill Bill Vol. 1 - Don´t Let Me
/// Be Misunderstood*, 66 characters) drew x=331..702 at 13 px and
/// x=330..846 at 18 px, with the clock beginning at x=905. So the
/// runway is 574 px, 14 px spends about 400 of it, and the
/// difficulty tag after it still has room.
const SONG_TITLE_PX: f32 = 16.0;

/// Top edge of the ribbon's text line (title on the left, clock on
/// the right; both anchored at their top, so they hang DOWN from it).
///
/// It was 350 while the title was 9 px. At 14 the glyphs reached into
/// the progress bar and the bar ran through the words — reported as
/// "die zeitleiste funkt noch zwischen", and measured off that frame:
/// the glyphs occupied design y 334.5..347 while the bar occupies
/// 334.5..337.5. Raising the line clears it; the bar cannot go down
/// instead, because in multiplayer the score block starts just below
/// it at [`HUD_TOP`].
///
/// It has to rise again whenever the title does, which is why the
/// clearance is a test rather than a habit: at 16 px the ink reaches
/// 17.8 below the anchor, so 356 would put it back within a unit of
/// the bar.
const RIBBON_TEXT_TOP: f32 = 358.0;

/// Centre line of the song's progress bar.
const RIBBON_BAR_Y: f32 = 336.0;

/// Its height.
const RIBBON_BAR_H: f32 = 3.0;

/// How far below its anchor a top-anchored line's glyphs reach, as a
/// multiple of the font size.
///
/// Measured rather than assumed: at 14 px the drawn glyphs began 3
/// units below the anchor and ran 12.5 units tall, so the deepest ink
/// sits 15.5 below it. Text metrics need the font engine, which a
/// unit test does not have — this constant is what lets one check the
/// clearance anyway, and it is therefore only compiled for them.
#[cfg(test)]
const RIBBON_GLYPH_DROP: f32 = 1.11;

/// What the song ribbon reads.
///
/// Pure, so the shape can be pinned: the difficulty is a tag after
/// the names, spaced far enough to read as a separate fact rather
/// than as part of the artist. A song still loading has no track and
/// therefore no difficulty, and then the tag is simply absent — never
/// an empty gap or a guess.
#[must_use]
pub fn ribbon_title(
    title: &str,
    artist: &str,
    difficulty: Option<beatbyte_core::Difficulty>,
) -> String {
    // The song's name, not its folder's: a version tag (`[BG-01]`) is
    // the browser's business, and it names versions in words.
    let title = crate::ratings::bare_title(title);
    match difficulty {
        Some(difficulty) => format!("{title} - {artist}   {difficulty}"),
        None => format!("{title} - {artist}"),
    }
}

/// How far through the song `now` is, in 0..1.
///
/// Clamped at both ends because the clock starts NEGATIVE - there is a
/// pre-roll before the first beat - and runs a little past the last
/// note. A bar that filled backwards during the count-in, or overflowed
/// at the end, would be worse than no bar.
#[must_use]
pub fn song_progress(now: f64, duration_s: f64) -> f32 {
    if duration_s <= 0.0 {
        return 0.0;
    }
    (now / duration_s).clamp(0.0, 1.0) as f32
}

/// Horizontal position of the progress playhead for a normalized song position.
#[must_use]
pub fn progress_head_x(progress: f32) -> f32 {
    RIBBON_W.mul_add(progress.clamp(0.0, 1.0), -RIBBON_W / 2.0)
}

/// Whether a 2D world position is over the song progress timeline bar.
#[must_use]
pub fn is_over_timeline(world_pos: Vec2) -> bool {
    let half_w = RIBBON_W / 2.0;
    (world_pos.x >= -half_w - 15.0 && world_pos.x <= half_w + 15.0)
        && (world_pos.y >= RIBBON_BAR_Y - 14.0 && world_pos.y <= RIBBON_BAR_Y + 20.0)
}

/// Normalized progress (0.0..=1.0) along the progress bar for a world x-coordinate.
#[must_use]
pub fn timeline_progress_at(world_x: f32) -> f32 {
    let half_w = RIBBON_W / 2.0;
    ((world_x + half_w) / RIBBON_W).clamp(0.0, 1.0)
}

/// Target song time in seconds for a world x-coordinate on the progress bar.
#[must_use]
pub fn timeline_target_time(world_x: f32, duration_s: f64) -> f64 {
    let progress = timeline_progress_at(world_x);
    (progress as f64 * duration_s).max(0.0)
}

/// A song position as `m:ss`, for the readout.
///
/// Negative times (the pre-roll) show as `0:00` rather than as a
/// minus: the song has not started, and "-0:02" reads as a fault.
#[must_use]
pub fn clock_text(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

/// Spawn one HUD block per player.
pub fn spawn_huds(
    mut commands: Commands,
    layout: Res<HighwayLayout>,
    song: Res<crate::boot::LoadedSong>,
    players: Query<&PlayerIndex, With<PlayerSession>>,
    font: Res<UiFont>,
    shapes: Res<crate::shapes::LaneShapes>,
    settings: Res<crate::config::Settings>,
) {
    // Quiet corner badge: which input mode this song runs in — one
    // glance answers "why did/didn't that hit?" while testing tap
    // vs. strum on keyboard or guitar (user request).
    let (badge, color) = if settings.tap_mode {
        ("< TAP >", palette::dimmed(palette::TEXT_DIM, 0.8))
    } else {
        ("< STRUM >", palette::dimmed(palette::HYPE, 0.8))
    };
    commands.spawn((
        GameplayScreen,
        Text2d::new(badge),
        font.text(10.0),
        TextColor(color),
        Anchor::TOP_LEFT,
        // Top-left: the bottom-left corner now belongs to the score
        // plate, and two readouts in one corner read as one crowded
        // block rather than two facts.
        Transform::from_xyz(-624.0, 348.0, 5.0),
    ));

    // Where you are in the song. Not decoration: hype is spent, and
    // spending it depends on knowing whether the song has thirty
    // seconds left or three minutes. Nothing on screen said so.
    //
    // The top strip is the one part of the frame the neck never
    // reaches - it runs to a vanishing point in the middle - so the
    // ribbon costs no playfield and covers nothing.
    let title = ribbon_title(
        &font.safe(&song.chart.song.title),
        &font.safe(&song.chart.song.artist),
        None,
    );
    commands.spawn((
        GameplayScreen,
        SongTitleText,
        Text2d::new(title),
        // Larger than the clock beside it (user request): the title
        // is read once, glanced at afterwards, and at 9 px it was the
        // smallest thing on a screen nobody leans towards.
        font.text(SONG_TITLE_PX),
        TextColor(palette::TEXT),
        Anchor::TOP_LEFT,
        Transform::from_xyz(-RIBBON_W / 2.0, RIBBON_TEXT_TOP, 5.0),
    ));
    commands.spawn((
        GameplayScreen,
        SongTimeText,
        Text2d::new("0:00"),
        font.text(11.0),
        TextColor(palette::dimmed(palette::TEXT, 0.85)),
        Anchor::TOP_RIGHT,
        Transform::from_xyz(RIBBON_W / 2.0, RIBBON_TEXT_TOP, 5.0),
    ));
    // Track, then fill. The track has to be visible on its own or an
    // empty bar looks like a missing one.
    commands.spawn((
        GameplayScreen,
        Sprite::from_color(
            palette::BACKGROUND.with_alpha(0.78),
            Vec2::new(RIBBON_W + 24.0, 34.0),
        ),
        Transform::from_xyz(0.0, RIBBON_BAR_Y + 12.0, 3.0),
    ));
    commands.spawn((
        GameplayScreen,
        Sprite::from_color(
            palette::dimmed(palette::TEXT_DIM, 0.22),
            Vec2::new(RIBBON_W, RIBBON_BAR_H + 1.0),
        ),
        Transform::from_xyz(0.0, RIBBON_BAR_Y, 4.0),
    ));
    commands.spawn((
        GameplayScreen,
        SongProgressFill,
        Sprite::from_color(
            palette::dimmed(palette::HYPE, 0.85),
            Vec2::new(RIBBON_W, RIBBON_BAR_H),
        ),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(-RIBBON_W / 2.0, RIBBON_BAR_Y, 5.0)
            .with_scale(Vec3::new(0.0, 1.0, 1.0)),
    ));
    commands.spawn((
        GameplayScreen,
        SongProgressHead,
        Sprite {
            image: shapes.soft_dot(),
            color: palette::TEXT,
            custom_size: Some(Vec2::splat(10.0)),
            ..default()
        },
        Transform::from_xyz(-RIBBON_W / 2.0, RIBBON_BAR_Y, 5.2),
    ));

    if layout.players() == 1 {
        spawn_solo_panels(&mut commands, &font, &shapes);
        return;
    }
    let compact = layout.players() > 2;
    let score_size = if compact { 14.0 } else { 22.0 };
    let line_size = if compact { 9.0 } else { 12.0 };
    for index in players.iter() {
        let player = index.0;
        let origin = layout.origin(player);
        commands.spawn((
            GameplayScreen,
            ScoreText(player),
            Text2d::new("0"),
            font.text(score_size),
            TextColor(player_color(player)),
            Anchor::TOP_CENTER,
            Transform::from_xyz(origin, HUD_TOP, 5.0),
        ));
        commands.spawn((
            GameplayScreen,
            MultiplierText(player),
            Text2d::new("x1"),
            font.text(line_size),
            TextColor(palette::TEXT),
            Anchor::TOP_CENTER,
            Transform::from_xyz(origin, HUD_TOP - score_size * 1.6, 5.0),
        ));
        commands.spawn((
            GameplayScreen,
            ComboText(player),
            Text2d::new(""),
            font.text(line_size),
            TextColor(palette::TEXT_DIM),
            Anchor::TOP_CENTER,
            Transform::from_xyz(origin, HUD_TOP - score_size * 1.6 - line_size * 1.8, 5.0),
        ));
        // Hype meter: frame + left-anchored fill.
        let bar_width = layout.bed_width() * 0.6;
        let bar_y = HUD_TOP - score_size * 1.6 - line_size * 3.9;
        commands.spawn((
            GameplayScreen,
            Sprite::from_color(
                palette::dimmed(palette::HYPE, 0.25),
                Vec2::new(bar_width, 6.0),
            ),
            Transform::from_xyz(origin, bar_y, 4.0),
        ));
        commands.spawn((
            GameplayScreen,
            HypeFill(player),
            Sprite::from_color(palette::HYPE, Vec2::new(bar_width, 6.0)),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(origin - bar_width / 2.0, bar_y, 5.0)
                .with_scale(Vec3::new(0.0, 1.0, 1.0)),
        ));
        // Rock meter: the same shape one row down, tinted by zone.
        // It shows in multiplayer but never ends the song there.
        let meter_y = bar_y - 10.0;
        commands.spawn((
            GameplayScreen,
            Sprite::from_color(
                palette::dimmed(palette::TEXT_DIM, 0.25),
                Vec2::new(bar_width, 6.0),
            ),
            Transform::from_xyz(origin, meter_y, 4.0),
        ));
        commands.spawn((
            GameplayScreen,
            MeterFill(player),
            Sprite::from_color(zone_color(MeterZone::Fine), Vec2::new(bar_width, 6.0)),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(origin - bar_width / 2.0, meter_y, 5.0)
                .with_scale(Vec3::new(0.5, 1.0, 1.0)),
        ));
    }
}

/// A framed plate: a border rectangle with a darker fill on top.
///
/// Bevy sprites have no border, so a plate is two rectangles. The fill
/// is drawn slightly in front of the border so the border shows as a
/// hairline edge rather than being covered.
fn plate(
    commands: &mut Commands,
    shapes: &crate::shapes::LaneShapes,
    center: Vec2,
    size: Vec2,
    accent: Color,
) {
    commands.spawn((
        GameplayScreen,
        Sprite::from_color(palette::dimmed(accent, 0.55), size),
        Transform::from_xyz(center.x, center.y, 3.0),
    ));
    // Brushed dark metal with a top-edge light catch and corner
    // rivets, tinted toward the accent: stage hardware, not a
    // coloured rectangle.
    commands.spawn((
        GameplayScreen,
        Sprite {
            image: shapes.plate(),
            color: palette::BACKGROUND.mix(&accent, 0.35),
            custom_size: Some(size - Vec2::splat(PLATE_BORDER * 2.0)),
            ..default()
        },
        Transform::from_xyz(center.x, center.y, 3.1),
    ));
}

/// A small caption above a readout.
fn caption(commands: &mut Commands, font: &UiFont, text: &str, at: Vec2) {
    commands.spawn((
        GameplayScreen,
        Text2d::new(text.to_owned()),
        font.text(9.5),
        TextColor(palette::dimmed(palette::TEXT_DIM, 0.85)),
        Anchor::TOP_CENTER,
        Transform::from_xyz(at.x, at.y, 5.0),
    ));
}

/// The solo layout: score and multiplier bottom-left, meter
/// bottom-right, nothing over the highway.
fn spawn_solo_panels(commands: &mut Commands, font: &UiFont, shapes: &crate::shapes::LaneShapes) {
    let accent = palette::CHROME;
    // The digits: white on the chrome plate. A
    // counter on stage hardware is lit white; a coloured readout is
    // the arcade's idea.
    let digits = palette::TEXT;
    let left = Vec2::new(
        -640.0 + PLATE_INSET + PLATE_W / 2.0,
        -360.0 + PLATE_INSET + PLATE_H / 2.0,
    );
    let right = Vec2::new(-left.x, left.y);
    let size = Vec2::new(PLATE_W, PLATE_H);

    // ── Left: the counter, the multiplier, the streak ───────────────
    plate(commands, shapes, left, size, accent);
    caption(
        commands,
        font,
        "SCORE",
        left + Vec2::new(0.0, PLATE_H / 2.0 - 12.0),
    );
    // A recessed well, so the digits read as sitting IN the plate.
    commands.spawn((
        GameplayScreen,
        ScoreGlow,
        Sprite {
            image: shapes.soft_dot(),
            color: palette::BRAND.with_alpha(0.0),
            custom_size: Some(Vec2::new(PLATE_W - 24.0, 62.0)),
            ..default()
        },
        Transform::from_xyz(left.x, left.y + PLATE_H / 2.0 - 44.0, 3.25),
    ));
    commands.spawn((
        GameplayScreen,
        Sprite {
            image: shapes.well(),
            custom_size: Some(Vec2::new(PLATE_W - 40.0, 38.0)),
            ..default()
        },
        Transform::from_xyz(left.x, left.y + PLATE_H / 2.0 - 44.0, 3.2),
    ));
    // Leading zeros dim, significant digits bright, as ONE line: the
    // number keeps a fixed width without the padding shouting as
    // loudly as the score. A counter whose digits shift about as it
    // grows is a sentence, not an instrument.
    commands
        .spawn((
            GameplayScreen,
            ScorePad,
            ScorePulse { seen: 0, age: 1.0 },
            Text2d::new("00000"),
            font.text(28.0),
            TextColor(palette::dimmed(digits, 0.22)),
            Anchor::CENTER,
            Transform::from_xyz(left.x, left.y + PLATE_H / 2.0 - 44.0, 5.0),
        ))
        .with_child((
            ScoreText(0),
            TextSpan::new("0"),
            font.text(28.0),
            TextColor(digits),
        ));

    // The multiplier gets its own box: here it is a state, not a
    // statistic.
    let box_size = Vec2::new(72.0, 30.0);
    let box_at = Vec2::new(left.x - PLATE_W / 2.0 + 50.0, left.y - PLATE_H / 2.0 + 42.0);
    commands.spawn((
        GameplayScreen,
        MultiplierBox,
        Sprite::from_color(palette::dimmed(palette::TEXT_DIM, 0.5), box_size),
        Transform::from_xyz(box_at.x, box_at.y, 3.2),
    ));
    commands.spawn((
        GameplayScreen,
        Sprite::from_color(
            palette::BACKGROUND.with_alpha(0.92),
            box_size - Vec2::splat(3.0),
        ),
        Transform::from_xyz(box_at.x, box_at.y, 3.3),
    ));
    commands.spawn((
        GameplayScreen,
        MultiplierText(0),
        MultiplierPop { seen: 1, age: 1.0 },
        Text2d::new("x1"),
        font.text(18.0),
        TextColor(palette::TEXT),
        Anchor::CENTER,
        Transform::from_xyz(box_at.x, box_at.y, 5.0),
    ));

    // Beads: GH2's own grammar — "10 little dots above the
    // multiplier, each dot one note of the combo" (WikiHero,
    // Multiplier) — drawn CRISP: a socket ring whose rim lights
    // with the fill and a solid core, no additive halo. The first
    // version stacked 26 px soft-dot halos on a 13 px pitch; they
    // overlapped into one smear (user report: "zu viel glow").
    let bead_gap = 13.0f32;
    let bead_x = box_at.x + box_size.x / 2.0 + 18.0;
    for step in 0..STREAK_BEADS {
        let x = bead_gap.mul_add(step as f32, bead_x);
        // The socket ring: its rim takes the lit color, so a filled
        // dot reads as a lamp ON, not as a blob over a lamp.
        commands.spawn((
            GameplayScreen,
            StreakBead(step),
            BulbRim,
            Sprite {
                image: shapes.round_ring(),
                color: palette::dimmed(palette::TEXT_DIM, 0.5),
                custom_size: Some(Vec2::splat(11.0)),
                ..default()
            },
            Transform::from_xyz(x, box_at.y, 3.8),
        ));
        // The core: solid when lit, near-dark when not.
        commands.spawn((
            GameplayScreen,
            StreakBead(step),
            Sprite {
                image: shapes.round_core(),
                color: palette::dimmed(palette::TEXT_DIM, 0.25),
                custom_size: Some(Vec2::splat(7.0)),
                ..default()
            },
            Transform::from_xyz(x, box_at.y, 4.0),
        ));
    }
    // The streak counter, GH2-Deluxe style: bright digits with their
    // own clear line (it used to sit centred under the plate where
    // the pop scaled it INTO the bead row — "nicht gut sichtbar").
    commands.spawn((
        GameplayScreen,
        ComboText(0),
        StreakPop {
            seen: 0,
            age: 1.0,
            broken: None,
            home: None,
        },
        Text2d::new(""),
        font.text(14.0),
        TextColor(palette::TEXT),
        Anchor::TOP_LEFT,
        Transform::from_xyz(
            box_at.x - box_size.x / 2.0,
            left.y - PLATE_H / 2.0 + 18.0,
            5.0,
        ),
    ));

    // ── Right: the crowd's dial, and the Hype tube beside it ────────
    // The genre's corner: a rock meter as a half-circle dial with a
    // needle, the special-power meter a tube next to it. The frame is
    // chrome like the left plate; the instruments inside keep their
    // colours — the meter is what is coloured, not the housing.
    plate(commands, shapes, right, size, palette::CHROME);
    // The dial sits right of centre to make room for the tube.
    let pivot = Vec2::new(right.x + DIAL_SHIFT, right.y - PLATE_H / 2.0 + 34.0);
    caption(
        commands,
        font,
        "CROWD",
        Vec2::new(pivot.x, right.y + PLATE_H / 2.0 - 12.0),
    );
    // The dial in its three zone bands, each in its zone's colour so
    // the state reads off the dial without the needle: red for the
    // crowd turning, yellow for not yet won, green past the mark.
    let dial = Vec2::new(150.0, 75.0);
    for (band, image) in DIAL_BANDS.into_iter().zip(shapes.gauge_bands()) {
        commands.spawn((
            GameplayScreen,
            MeterDial,
            DialBand(band),
            Sprite {
                image,
                color: dial_band_color(band, MeterZone::Fine, 0.0),
                custom_size: Some(dial),
                ..default()
            },
            Anchor::BOTTOM_CENTER,
            Transform::from_xyz(pivot.x, pivot.y, 3.4),
        ));
    }
    // The Hype tube: a glass column filled from the bottom, quarter
    // ticks and a READY line etched in it, a star crowning it.
    let tube_x = right.x - PLATE_W / 2.0 + TUBE_INSET;
    let tube_bottom = right.y - PLATE_H / 2.0 + 24.0;
    let tube_centre = Vec2::new(tube_x, tube_bottom + TUBE_H / 2.0);
    // The name sits UNDER the instrument, like a plate on a panel —
    // the top belongs to the star, which is the genre's own label
    // for this meter.
    caption(
        commands,
        font,
        "HYPE",
        Vec2::new(tube_x, right.y - PLATE_H / 2.0 + 14.0),
    );
    // The light behind the tube: nothing while charging, a soft bloom
    // once the power is ready, so "you can fire" is visible from the
    // corner of the eye, not only by reading the meter.
    commands.spawn((
        GameplayScreen,
        HypeOrnament::TubeHalo,
        Sprite {
            image: shapes.soft_dot(),
            color: palette::HYPE.with_alpha(0.0),
            custom_size: Some(Vec2::new(TUBE_W * 3.4, TUBE_H * 1.3)),
            ..default()
        },
        Transform::from_xyz(tube_centre.x, tube_centre.y, 3.3),
    ));
    // The well behind the glass, so an empty tube is a dark hollow
    // rather than a hole in the plate.
    commands.spawn((
        GameplayScreen,
        Sprite {
            image: shapes.hype_glass(),
            // Enough to read as a vessel when it is empty, far from
            // enough to be mistaken for charge. ⚠️ The old flat bar
            // was solid violet at rest and looked FULL when it held
            // nothing — that misreading is what this replaces.
            color: palette::dimmed(palette::HYPE, 0.22),
            custom_size: Some(Vec2::new(TUBE_W, TUBE_H)),
            ..default()
        },
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(tube_x, tube_bottom, 3.35),
    ));
    // The charge itself: a lit column, scaled from the bottom.
    commands.spawn((
        GameplayScreen,
        HypeTubeFill,
        Sprite {
            image: shapes.hype_fill(),
            color: palette::HYPE,
            custom_size: Some(Vec2::new(FILL_W, FILL_H)),
            ..default()
        },
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(tube_x, tube_bottom + 3.0, 3.5).with_scale(Vec3::new(1.0, 0.0, 1.0)),
    ));
    // A band of light climbing the charge — the tube is being FED,
    // and a still column never says that.
    commands.spawn((
        GameplayScreen,
        HypeShimmer,
        Sprite {
            image: shapes.glow_strip(),
            color: palette::HYPE,
            custom_size: Some(Vec2::new(FILL_W, 10.0)),
            ..default()
        },
        Transform::from_xyz(tube_x, tube_bottom + 3.0, 3.55),
        Visibility::Hidden,
    ));
    // Sparks rising through the charge: a body of energy, not a
    // column of paint. Few and small on purpose — a meter that
    // swarms is a meter nobody can read.
    for index in 0..SPARKS {
        commands.spawn((
            GameplayScreen,
            HypeOrnament::Spark(index),
            HypeAnchor(Vec2::new(tube_x, tube_bottom + 3.0)),
            Sprite {
                image: shapes.soft_dot(),
                color: palette::TEXT.with_alpha(0.0),
                custom_size: Some(Vec2::splat(SPARK_SIZE)),
                ..default()
            },
            Transform::from_xyz(tube_x, tube_bottom + 3.0, 3.57),
            Visibility::Hidden,
        ));
    }
    // The meniscus: the surface of the charge, brighter than the
    // body, riding wherever the fill happens to end.
    commands.spawn((
        GameplayScreen,
        HypeMeniscus,
        Sprite {
            image: shapes.glow_strip(),
            color: palette::TEXT,
            custom_size: Some(Vec2::new(TUBE_W - 2.0, 5.0)),
            ..default()
        },
        Transform::from_xyz(tube_x, tube_bottom + 3.0, 3.6),
        Visibility::Hidden,
    ));
    // The glass over all of it: rim, hollow and specular in one
    // capsule, so the column reads as being INSIDE something.
    commands.spawn((
        GameplayScreen,
        HypeGlass,
        Sprite {
            image: shapes.hype_glass(),
            color: palette::dimmed(palette::TEXT_DIM, 0.55),
            custom_size: Some(Vec2::new(TUBE_W, TUBE_H)),
            ..default()
        },
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(tube_x, tube_bottom, 3.7),
    ));
    for quarter in 1..4 {
        // The halfway tick is the activation line, drawn wider.
        let ready = quarter == 2;
        commands.spawn((
            GameplayScreen,
            // Etched INSIDE the glass, not sticking out of it: the
            // first pass hung them over both rims and they read as
            // little handles. The activation line stays the loud one.
            Sprite::from_color(
                if ready {
                    palette::TEXT.with_alpha(0.85)
                } else {
                    palette::dimmed(palette::TEXT_DIM, 0.5).with_alpha(0.5)
                },
                Vec2::new(
                    if ready { TUBE_W - 4.0 } else { TUBE_W - 10.0 },
                    if ready { 2.0 } else { 1.0 },
                ),
            ),
            Transform::from_xyz(tube_x, tube_bottom + TUBE_H * quarter as f32 / 4.0, 3.75),
        ));
    }
    // The crown: the star sits on the tube's top cap, its lowest
    // point just into the glass, so it belongs to the instrument
    // rather than floating over it.
    let star_at = Vec2::new(tube_x, tube_bottom + TUBE_H + STAR_SIZE * 0.34);
    commands.spawn((
        GameplayScreen,
        HypeOrnament::StarHalo,
        Sprite {
            image: shapes.soft_dot(),
            color: palette::HYPE.with_alpha(0.0),
            custom_size: Some(Vec2::splat(STAR_SIZE * 3.2)),
            ..default()
        },
        Transform::from_xyz(star_at.x, star_at.y, 3.8),
    ));
    commands.spawn((
        GameplayScreen,
        HypeOrnament::StarShadow,
        Sprite {
            image: shapes.star(),
            color: palette::BACKGROUND.with_alpha(0.9),
            custom_size: Some(Vec2::splat(STAR_SIZE)),
            ..default()
        },
        Transform::from_xyz(star_at.x, star_at.y, 3.85).with_scale(Vec3::splat(STAR_SHADOW_SCALE)),
    ));
    commands.spawn((
        GameplayScreen,
        HypeOrnament::Star,
        Sprite {
            image: shapes.star(),
            color: palette::dimmed(palette::HYPE, 0.4),
            custom_size: Some(Vec2::splat(STAR_SIZE)),
            ..default()
        },
        Transform::from_xyz(star_at.x, star_at.y, 3.9),
    ));
    commands.spawn((
        GameplayScreen,
        HypeNeedle,
        Sprite {
            image: shapes.glow_strip(),
            color: palette::TEXT,
            custom_size: Some(Vec2::new(4.0, 74.0)),
            ..default()
        },
        // The pivot sits 18 % up the strip, so the short end past
        // the hub reads as the needle's counterweight — a real dial
        // needle, not a rotating line.
        Anchor(Vec2::new(0.0, -0.32)),
        Transform::from_xyz(pivot.x, pivot.y, 3.6)
            .with_rotation(Quat::from_rotation_z(gauge_angle(0.0))),
    ));
    // The hub the needle pivots on.
    commands.spawn((
        GameplayScreen,
        HypeHub,
        Sprite {
            image: shapes.round_core(),
            color: palette::dimmed(zone_color(MeterZone::Fine), 0.9),
            custom_size: Some(Vec2::splat(14.0)),
            ..default()
        },
        Transform::from_xyz(pivot.x, pivot.y, 3.7),
    ));
    // The readout under the dial. Its longest line is 26 glyphs, and
    // the pixel font advances a full em per glyph: at 9 px that is
    // 234 px, wider than the plate's free span beside the tube
    // (measured: it ran off the right edge and under the tube). At
    // 8 px, centred on the free span rather than on the dial, it
    // fits. The display face is narrow and keeps its size.
    commands.spawn((
        GameplayScreen,
        HypeReadyText,
        Text2d::new(""),
        font.text(9.0),
        TextColor(palette::HYPE),
        Anchor::TOP_CENTER,
        Transform::from_xyz(pivot.x, right.y - PLATE_H / 2.0 + 24.0, 5.0),
    ));
}

/// How far right of the plate's centre the dial's pivot sits.
const DIAL_SHIFT: f32 = 26.0;
/// The Hype tube's centre, in from the plate's left edge.
/// How fast the charge column follows the meter, per second.
///
/// The meter itself steps: a marked phrase pays a quarter at once.
/// A column that teleported would read as a glitch, and one that
/// crawled would lie about when the power is ready — this lands in
/// about a fifth of a second.
const FILL_RATE: f32 = 14.0;

/// Frame-rate independent approach: the fraction of the remaining
/// distance covered in `dt` at `rate` per second. Pure — tested.
#[must_use]
pub fn approach(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    let t = 1.0 - (-rate * dt.max(0.0)).exp();
    current + (target - current) * t
}

/// Where the climbing band sits inside the charge, 0 at the bottom of
/// the column and 1 at its surface.
///
/// It runs faster while the power is being SPENT — the tube is
/// draining and the light rushing out of it says so. Pure — tested.
#[must_use]
pub fn shimmer_at(seconds: f32, active: bool) -> f32 {
    let speed = if active { 1.9 } else { 0.62 };
    (seconds * speed).rem_euclid(1.0)
}

/// How brightly the tube breathes: 0 while it is merely filling, a
/// slow swell once there is enough to spend, a faster one while it is
/// being spent.
///
/// `reduced` (the reduced-flashing setting) holds it at a steady
/// middle instead of pulsing at all — that setting exists for people
/// for whom a pulsing light is not decoration. Pure — tested.
#[must_use]
pub fn charge_glow(ready: bool, active: bool, seconds: f32, reduced: bool) -> f32 {
    if !ready && !active {
        return 0.0;
    }
    if reduced {
        return 0.5;
    }
    let hz = if active { 3.4 } else { 1.25 };
    0.5 + 0.5 * (seconds * hz * core::f32::consts::TAU).sin()
}

const TUBE_INSET: f32 = 32.0;
/// The charge column's size: the tube's, less the glass on each side.
const FILL_W: f32 = TUBE_W - 6.0;
const FILL_H: f32 = TUBE_H - 6.0;
/// The star crowning the tube, in logical pixels.
const STAR_SIZE: f32 = 24.0;
/// How much larger the dark star behind it is drawn: the outline's
/// width, as a scale.
const STAR_SHADOW_SCALE: f32 = 1.16;
/// How many sparks drift through the charge.
const SPARKS: usize = 6;
/// A spark's size, in logical pixels.
const SPARK_SIZE: f32 = 3.5;
/// The star's spin while the power runs, in radians per second — a
/// five-point star repeats every 72°, so this is one apparent turn
/// every 1.4 s: alive, not a propeller.
const STAR_SPIN: f32 = 0.9;

/// Push session numbers into every player's HUD.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn update_huds(
    time: Res<Time>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    steps: Res<HypeSteps>,
    effects: Res<crate::gameplay::fx::EffectSettings>,
    mut rolled: Local<Vec<f64>>,
    mut needle: Local<Option<crate::motion::Follower>>,
    mut texts: ParamSet<(
        Query<(&ScoreText, &mut TextSpan)>,
        Query<(&ComboText, &mut Text2d, Option<&StreakPop>)>,
        Query<(&MultiplierText, &mut Text2d, &mut TextColor)>,
        Query<(&mut Text2d, &mut ScorePulse)>,
        Query<&mut Text2d, With<HypeReadyText>>,
    )>,
    mut fills: Query<(&HypeFill, &mut Transform), Without<HypeNeedle>>,
    mut meters: Query<
        (&MeterFill, &mut Transform, &mut Sprite),
        (
            Without<HypeNeedle>,
            Without<HypeFill>,
            Without<StreakBead>,
            Without<MultiplierBox>,
        ),
    >,
    mut tubes: Query<
        &mut Transform,
        (
            With<HypeTubeFill>,
            Without<HypeNeedle>,
            Without<HypeFill>,
            Without<MeterFill>,
        ),
    >,
    mut needles: Query<
        &mut Transform,
        (
            With<HypeNeedle>,
            Without<HypeFill>,
            Without<MeterFill>,
            Without<HypeTubeFill>,
        ),
    >,
    mut beads: Query<(&StreakBead, Has<BulbRim>, &mut Sprite)>,
    mut boxes: Query<&mut Sprite, (With<MultiplierBox>, Without<StreakBead>)>,
) {
    let reduced = effects.reduced_flashing;
    for (index, player) in &players {
        let perf = player.session.performance();

        // The counter rolls up to the score instead of jumping to it.
        if rolled.len() <= index.0 {
            rolled.resize(index.0 + 1, 0.0);
        }
        rolled[index.0] =
            crate::motion::roll(rolled[index.0], perf.score() as f64, time.delta_secs());
        let shown = rolled[index.0].round() as u64;
        for (marker, mut span) in &mut texts.p0() {
            if marker.0 == index.0 {
                let score = shown.to_string();
                if span.0 != score {
                    span.0 = score;
                }
            }
        }
        for (marker, mut text, pop) in &mut texts.p1() {
            // A counter showing its streak break is the animator's.
            if pop.is_some_and(|pop| pop.broken.is_some()) {
                continue;
            }
            if marker.0 == index.0 {
                let combo = if perf.streak() >= 2 {
                    format!("{} COMBO", perf.streak())
                } else {
                    String::new()
                };
                if text.0 != combo {
                    text.0 = combo;
                }
            }
        }
        for (marker, mut text, mut color) in &mut texts.p2() {
            if marker.0 == index.0 {
                let hype = perf.hype_active();
                let line = format!("x{}", perf.multiplier());
                if text.0 != line {
                    text.0 = line;
                }
                color.set_if_neq(TextColor(if hype {
                    palette::HYPE
                } else if perf.multiplier() >= 4 {
                    palette::BRAND
                } else {
                    palette::TEXT
                }));
            }
        }
        for (fill, mut transform) in &mut fills {
            if fill.0 == index.0 {
                // A completed phrase thickens the bar for a moment:
                // the multiplayer highways have no crown to pop.
                let scale = Vec3::new(
                    perf.hype_meter() as f32,
                    step_pop(steps.age(index.0), reduced),
                    transform.scale.z,
                );
                if transform.scale != scale {
                    transform.scale = scale;
                }
            }
        }
        for (fill, mut transform, mut sprite) in &mut meters {
            if fill.0 == index.0 {
                let meter = perf.meter() as f32;
                if transform.scale.x != meter {
                    transform.scale.x = meter;
                }
                let colour = zone_color(meter_zone(meter));
                if sprite.color != colour {
                    sprite.color = colour;
                }
            }
        }
        // The solo dial's needle sweeps with the ROCK meter; the tube
        // beside it fills with Hype.
        if index.0 == 0 {
            // The needle has weight: it lags the meter, swings a
            // little past and settles.
            let meter = perf.meter() as f32;
            let swung = needle
                .get_or_insert(crate::motion::Follower::at(meter))
                .follow(meter, time.delta_secs());
            let rotation = Quat::from_rotation_z(gauge_angle(swung));
            for mut transform in &mut needles {
                if transform.rotation != rotation {
                    transform.rotation = rotation;
                }
            }
            // The tube's own animator owns the column now (it eases,
            // and carries the meniscus and the shimmer with it).
            let _ = &mut tubes;
        }

        // Everything below is the solo plate, which only player one
        // owns; in multiplayer these queries simply find nothing.
        if index.0 != 0 {
            continue;
        }

        // The counter's padding shrinks as the score grows, so the
        // number stays the same width and only gains bright digits.
        if let Ok((mut pad, mut pulse)) = texts.p3().single_mut() {
            if perf.score() != pulse.seen {
                pulse.seen = perf.score();
                pulse.age = 0.0;
            }
            let digits = shown.checked_ilog10().map_or(1, |d| d as usize + 1);
            let wanted = "0".repeat(SCORE_DIGITS.saturating_sub(digits));
            if pad.0 != wanted {
                pad.0 = wanted;
            }
        }

        // Beads fill toward the next multiplier and empty on a miss,
        // which is the part a bare "x3" never showed.
        let per_level = player
            .session
            .performance()
            .config()
            .streak_per_level
            .max(1);
        let toward_next =
            if perf.multiplier() >= player.session.performance().config().max_multiplier {
                STREAK_BEADS
            } else {
                perf.streak() % per_level
            };
        let lit_color = if perf.hype_active() {
            palette::HYPE
        } else {
            palette::BRAND
        };
        for (bead, rim, mut sprite) in &mut beads {
            let lit = bead.0 < toward_next;
            let next = bead.0 == toward_next && toward_next < STREAK_BEADS;
            let colour = match (lit, rim) {
                // The ring rim takes the lit color; a filled dot in
                // a lit ring reads as a lamp, crisply, without any
                // additive halo (they smeared at this pitch).
                (true, true) => lit_color,
                (false, true) => palette::dimmed(palette::TEXT_DIM, 0.5),
                (true, false) => lit_color.mix(&Color::WHITE, 0.25),
                // The bulb about to fill carries a faint ember — the
                // row points at where the streak is going.
                (false, false) if next => palette::dimmed(lit_color, 0.35),
                (false, false) => palette::dimmed(palette::TEXT_DIM, 0.25),
            };
            if sprite.color != colour {
                sprite.color = colour;
            }
        }

        let meter = perf.hype_meter() as f32;
        if let Ok(mut sprite) = boxes.single_mut() {
            let colour = if perf.hype_active() {
                palette::HYPE
            } else if perf.multiplier() >= 4 {
                palette::BRAND
            } else {
                palette::dimmed(palette::TEXT_DIM, 0.5)
            };
            if sprite.color != colour {
                sprite.color = colour;
            }
        }

        if let Ok(mut text) = texts.p4().single_mut() {
            let line = if perf.hype_active() {
                "HYPE RUNNING - 2X POINTS"
            } else if meter >= 0.5 {
                "HYPE READY - PRESS TO FIRE"
            } else {
                "MARKED NOTES FILL HYPE"
            };
            if text.0 != line {
                text.0 = line.to_owned();
            }
        }
    }
}

/// Give every score change a compact instrument response. The text
/// and its significant-digit child scale as one; the separate glow
/// follows the same age and never allocates or changes meshes.
pub fn animate_score(
    time: Res<Time>,
    effects: Res<crate::gameplay::fx::EffectSettings>,
    mut counters: Query<(&mut ScorePulse, &mut Transform), With<ScorePad>>,
    mut glows: Query<&mut Sprite, With<ScoreGlow>>,
) {
    let mut glow: f32 = 0.0;
    for (mut pulse, mut transform) in &mut counters {
        pulse.age += time.delta_secs();
        let (scale, strength) = score_impact(pulse.age, effects.reduced_flashing);
        transform.scale = Vec3::splat(scale);
        glow = glow.max(strength);
    }
    for mut sprite in &mut glows {
        sprite.color = palette::BRAND.with_alpha(glow);
    }
}

/// Note each completed special phrase — the event the core emits
/// only when EVERY event of the phrase was hit (a broken phrase
/// never completes) and the meter is credited its step — and age
/// the flashes. Reads the same feedback stream the sparks and the
/// sounds read; the Star-Power logic itself is untouched.
pub fn mark_hype_steps(
    time: Res<Time>,
    mut feedback: MessageReader<crate::gameplay::SessionFeedback>,
    mut steps: ResMut<HypeSteps>,
) {
    steps.tick(time.delta_secs());
    for message in feedback.read() {
        if let Some(phrase_index) = credited_step(&message.event) {
            steps.mark(message.player_index);
            info!(
                "hype: phrase {phrase_index} complete for player {} — one step credited",
                message.player_index
            );
        }
    }
}

/// The one event that credits a Hype step: a phrase every event of
/// which was hit. A broken phrase, a hit inside a phrase, the
/// activation itself — none of them. Pure — tested.
#[must_use]
pub fn credited_step(event: &SessionEvent) -> Option<usize> {
    match event {
        SessionEvent::PhraseCompleted { phrase_index } => Some(*phrase_index),
        _ => None,
    }
}

/// Make the streak counter POP as it counts up: every rise swells
/// the number and lets it settle — the count is felt, not read. And
/// when a streak of [`BREAK_MIN`] or more is lost, show it break: the
/// lost number stays for a moment in the miss colour, then drops,
/// tips and fades ([`broken_pose`]).
pub fn pop_streak(
    time: Res<Time>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut counters: Query<(
        &ComboText,
        &mut StreakPop,
        &mut Transform,
        &mut Text2d,
        &mut TextColor,
    )>,
) {
    let delta = time.delta_secs();
    for (marker, mut pop, mut transform, mut text, mut color) in &mut counters {
        let Some((_, player)) = players.iter().find(|(index, _)| index.0 == marker.0) else {
            continue;
        };
        let home = *pop.home.get_or_insert(transform.translation);
        let streak = player.session.performance().streak();
        if streak > pop.seen {
            pop.age = 0.0;
        }
        if streak < pop.seen && pop.seen >= BREAK_MIN {
            pop.broken = Some((pop.seen, 0.0));
        } else if let Some((lost, age)) = pop.broken {
            pop.broken = Some((lost, age + delta));
        }
        pop.seen = streak;
        pop.age += delta;

        // A new streak worth showing ends the mourning at once.
        let pose = match pop.broken {
            Some((lost, age)) if streak < 2 => broken_pose(age).map(|pose| (lost, pose)),
            _ => None,
        };
        if let Some((lost, (drop, left, tilt))) = pose {
            let line = format!("{lost} COMBO");
            if text.0 != line {
                text.0 = line;
            }
            color.set_if_neq(TextColor(palette::MISS.with_alpha(left)));
            transform.translation = home - Vec3::Y * drop;
            transform.rotation = Quat::from_rotation_z(tilt);
            transform.scale = Vec3::ONE;
            continue;
        }
        if pop.broken.take().is_some() {
            // Put the counter back exactly as it was built.
            let line = if streak >= 2 {
                format!("{streak} COMBO")
            } else {
                String::new()
            };
            if text.0 != line {
                text.0 = line;
            }
            color.set_if_neq(TextColor(palette::TEXT));
            transform.translation = home;
            transform.rotation = Quat::IDENTITY;
        }
        let scale = pop_scale(pop.age);
        transform.scale = Vec3::splat(scale);
    }
}

/// Pop the multiplier when it CHANGES — up a level or lost to a
/// miss, both are moments the eye should be handed.
pub fn pop_multiplier(
    time: Res<Time>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut counters: Query<(&MultiplierText, &mut MultiplierPop, &mut Transform)>,
) {
    for (marker, mut pop, mut transform) in &mut counters {
        let Some((_, player)) = players.iter().find(|(index, _)| index.0 == marker.0) else {
            continue;
        };
        let multiplier = player.session.performance().multiplier();
        if multiplier != pop.seen {
            pop.age = 0.0;
        }
        pop.seen = multiplier;
        pop.age += time.delta_secs();
        transform.scale = Vec3::splat(multiplier_scale(pop.age));
    }
}

/// The glow blend for the gauge while it stands READY: a slow
/// breath between a third and two thirds of the hot tone, so the
/// dial visibly asks to be fired without strobing.
#[must_use]
pub fn ready_glow(t: f32) -> f32 {
    0.16f32.mul_add((t * 4.0).sin(), 0.42)
}

/// Drive the Hype tube: ease the column toward the meter, tint it
/// from plain to white-hot on the breathing, ride the meniscus on its
/// surface, and run the climbing band through it. Everything it does
/// is a transform or a tint — no texture is rebuilt per frame.
///
/// The column's tint lives HERE and not in `pulse_gauge`, because the
/// breathing has one clock: the star, the glass, the halos and the
/// column all follow `charge_glow`. Two breaths at different rates
/// on one instrument read as a fault.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // Bevy system: params are DI
pub fn animate_hype_tube(
    time: Res<Time>,
    settings: Res<crate::gameplay::fx::EffectSettings>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut fills: Query<
        (&mut Transform, &mut Sprite),
        (
            With<HypeTubeFill>,
            Without<HypeMeniscus>,
            Without<HypeShimmer>,
            Without<HypeGlass>,
        ),
    >,
    mut menisci: Query<
        (&mut Transform, &mut Visibility, &mut Sprite),
        (
            With<HypeMeniscus>,
            Without<HypeTubeFill>,
            Without<HypeShimmer>,
            Without<HypeGlass>,
        ),
    >,
    mut shimmers: Query<
        (&mut Transform, &mut Visibility, &mut Sprite),
        (
            With<HypeShimmer>,
            Without<HypeTubeFill>,
            Without<HypeMeniscus>,
            Without<HypeGlass>,
        ),
    >,
    mut glasses: Query<
        &mut Sprite,
        (
            With<HypeGlass>,
            Without<HypeTubeFill>,
            Without<HypeMeniscus>,
            Without<HypeShimmer>,
        ),
    >,
    mut column: Local<f32>,
    mut state: ResMut<HypeTubeState>,
    steps: Res<HypeSteps>,
) {
    let Some((_, player)) = players.iter().find(|(index, _)| index.0 == 0) else {
        return;
    };
    let perf = player.session.performance();
    let meter = perf.hype_meter() as f32;
    let active = perf.hype_active();
    let ready = meter >= perf.config().hype_activation_threshold as f32;
    let seconds = time.elapsed_secs();
    let dt = time.delta_secs();
    *column = approach(*column, meter, FILL_RATE, dt);
    let filled = column.clamp(0.0, 1.0);
    // A completed phrase lights the whole column white-hot for a
    // third of a second — the same tint channel the breathing uses,
    // so the flash rides the meniscus, the glass and the halos too.
    let step = step_flash(steps.age(0), settings.reduced_flashing);
    let glow = charge_glow(ready, active, seconds, settings.reduced_flashing).max(step)
        * settings.intensity.clamp(0.0, 1.0);
    *state = HypeTubeState {
        column: filled,
        glow,
    };

    let mut base_y = 0.0;
    let mut height = 0.0;
    for (mut transform, mut sprite) in &mut fills {
        transform.scale.y = filled;
        base_y = transform.translation.y;
        height = FILL_H;
        // Plain violet while charging; toward white-hot on the
        // breathing — never all the way, or the column loses its
        // colour and reads as a grey bar under the meniscus.
        sprite.color = column_tint(glow);
    }
    let surface = base_y + height * filled;

    // The surface of the charge: hidden while the tube is empty,
    // brighter as it breathes.
    for (mut transform, mut visibility, mut sprite) in &mut menisci {
        *visibility = if filled > 0.02 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        transform.translation.y = surface;
        sprite.color = palette::TEXT.with_alpha(0.55 + 0.45 * glow);
    }

    // The band climbing through the charge. It only exists inside
    // the column, so an empty tube has none and a quarter-full tube
    // runs it over a quarter of the glass.
    for (mut transform, mut visibility, mut sprite) in &mut shimmers {
        let travel = shimmer_at(seconds, active);
        *visibility = if filled > 0.10 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        transform.translation.y = base_y + height * filled * travel;
        // Fades out as it reaches the surface, so it arrives rather
        // than being cut off.
        let fade = (1.0 - travel).powf(0.7);
        sprite.color = palette::HYPE.with_alpha(0.10 + 0.45 * fade * (0.4 + 0.6 * glow));
    }

    // The glass picks up the breathing as a rim light.
    for mut sprite in &mut glasses {
        let lit = palette::dimmed(palette::TEXT_DIM, 0.55);
        sprite.color = if glow > 0.0 {
            palette::HYPE.mix(&lit, 1.0 - glow * 0.75)
        } else {
            lit
        };
    }
}

/// The charge column's tint for a breathing level: the Hype violet,
/// pulled toward white as the glow rises, capped so it stays violet.
/// Pure — tested.
#[must_use]
pub fn column_tint(glow: f32) -> Color {
    palette::HYPE.mix(&palette::TEXT, 0.55 * glow.clamp(0.0, 1.0))
}

/// Where spark `index` sits inside the charge at `seconds`: its
/// sideways drift as a fraction of the column's half-width (−1..1),
/// its height as a fraction of the filled column (0..1, wrapping), and
/// its brightness (0..1) — born dim at the bottom, brightest mid-way,
/// gone before it reaches the surface, so none of them ever pops out
/// of the meniscus. Every spark has its own speed and phase; while the
/// power is being spent they rush. Pure — tested.
#[must_use]
pub fn spark_at(index: usize, seconds: f32, active: bool) -> (f32, f32, f32) {
    let n = index as f32;
    let speed = (0.20 + 0.045 * n) * if active { 2.8 } else { 1.0 };
    let phase = (n * 0.381_966).rem_euclid(1.0);
    let height = (seconds * speed + phase).rem_euclid(1.0);
    let drift = 0.6 * (seconds * (0.9 + 0.17 * n) + n * 1.7).sin();
    let brightness = (core::f32::consts::PI * height).sin().max(0.0).powf(0.6);
    (drift, height, brightness)
}

/// How the star carries itself: `(scale, spin_delta)` — the scale to
/// draw it at, and how far to turn it this frame.
///
/// Charging: still and plain. Ready: it swells with the breathing.
/// Running: larger, and turning. Reduced flashing keeps every state
/// still and at a steady size — a spinning star is motion, and that
/// setting is for people who asked for less of it. Pure — tested.
#[must_use]
pub fn star_pose(ready: bool, active: bool, glow: f32, reduced: bool, dt: f32) -> (f32, f32) {
    let glow = glow.clamp(0.0, 1.0);
    match (active, ready) {
        (true, _) if reduced => (1.14, 0.0),
        (true, _) => (1.10 + 0.08 * glow, STAR_SPIN * dt.max(0.0)),
        (false, true) if reduced => (1.06, 0.0),
        (false, true) => (1.0 + 0.10 * glow, 0.0),
        (false, false) => (1.0, 0.0),
    }
}

/// Where the star settles when it stops turning: the nearest angle
/// at which it looks upright again. A five-point star is upright
/// every 72°, so it never has to unwind more than 36°. Pure — tested.
#[must_use]
pub fn star_rest(angle: f32) -> f32 {
    let step = core::f32::consts::TAU / 5.0;
    (angle / step).round() * step
}

/// Drive the ornaments around the tube from the state
/// [`animate_hype_tube`] published: the star's pose and tint, the two
/// halos, and the sparks inside the charge. Transforms and tints only.
pub fn animate_hype_ornaments(
    time: Res<Time>,
    settings: Res<crate::gameplay::fx::EffectSettings>,
    state: Res<HypeTubeState>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut parts: Query<(
        &HypeOrnament,
        Option<&HypeAnchor>,
        &mut Transform,
        &mut Sprite,
        &mut Visibility,
    )>,
    mut spin: Local<f32>,
    steps: Res<HypeSteps>,
) {
    let Some((_, player)) = players.iter().find(|(index, _)| index.0 == 0) else {
        return;
    };
    let perf = player.session.performance();
    let active = perf.hype_active();
    let ready = perf.hype_meter() >= perf.config().hype_activation_threshold;
    let seconds = time.elapsed_secs();
    let dt = time.delta_secs();
    let filled = state.column;
    let glow = state.glow;
    let (scale, turn) = star_pose(ready, active, glow, settings.reduced_flashing, dt);
    // The crown swells on a completed phrase: the step, handed to
    // the eye where the power is shown.
    let scale = scale * step_pop(steps.age(0), settings.reduced_flashing);
    if turn > 0.0 {
        *spin += turn;
    } else {
        *spin = approach(*spin, star_rest(*spin), 10.0, dt);
    }
    // The charge's own colour, from plain to white-hot.
    let lit = palette::HYPE.mix(&palette::TEXT, 0.15 + 0.55 * glow);

    for (part, anchor, mut transform, mut sprite, mut visibility) in &mut parts {
        match part {
            HypeOrnament::Star => {
                transform.scale = Vec3::splat(scale);
                transform.rotation = Quat::from_rotation_z(*spin);
                sprite.color = if ready || active {
                    lit
                } else {
                    // Dim while charging, but not dead: it brightens
                    // with the column so a nearly-ready meter reads
                    // as nearly ready from the crown alone.
                    palette::dimmed(palette::HYPE, 0.35 + 0.35 * filled)
                };
            }
            HypeOrnament::StarShadow => {
                transform.scale = Vec3::splat(scale * STAR_SHADOW_SCALE);
                transform.rotation = Quat::from_rotation_z(*spin);
            }
            HypeOrnament::StarHalo => {
                sprite.color = palette::HYPE.with_alpha(0.55 * glow);
                transform.scale = Vec3::splat(0.85 + 0.3 * glow);
            }
            HypeOrnament::TubeHalo => {
                sprite.color = palette::HYPE.with_alpha(0.42 * glow);
            }
            HypeOrnament::Spark(index) => {
                // A spark's home is the fill's base; without one it
                // has nowhere to be measured from.
                let Some(home) = anchor else {
                    continue;
                };
                let (drift, height, brightness) = spark_at(*index, seconds, active);
                // Inside the charge only: an empty tube has no sparks,
                // and a shallow one has no room for them.
                let shown = filled > 0.12;
                *visibility = if shown {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if !shown {
                    continue;
                }
                transform.translation.x = home.0.x + drift * (FILL_W - SPARK_SIZE) / 2.0;
                transform.translation.y = home.0.y + FILL_H * filled * height;
                sprite.color =
                    palette::TEXT.with_alpha(0.25 + 0.6 * brightness * (0.5 + 0.5 * glow));
            }
        }
    }
}

/// Breathe the dial when it matters: every band of the rock meter
/// wears its zone's colour, the band under the needle sits lit, and
/// when the crowd is turning the red band pulses — the one moment
/// the corner may shout. Sprite tints only — no
/// material or texture writes. (The Hype tube breathes in
/// [`animate_hype_tube`].)
#[allow(clippy::type_complexity)]
pub fn pulse_gauge(
    time: Res<Time>,
    players: Query<(&PlayerIndex, &PlayerSession)>,
    mut needles: Query<
        &mut Sprite,
        (
            With<HypeNeedle>,
            Without<HypeHub>,
            Without<MeterDial>,
            Without<HypeTubeFill>,
        ),
    >,
    mut hubs: Query<
        &mut Sprite,
        (
            With<HypeHub>,
            Without<HypeNeedle>,
            Without<MeterDial>,
            Without<HypeTubeFill>,
        ),
    >,
    mut dials: Query<
        (&mut Sprite, &DialBand),
        (
            With<MeterDial>,
            Without<HypeNeedle>,
            Without<HypeHub>,
            Without<HypeTubeFill>,
        ),
    >,
) {
    let Some((_, player)) = players.iter().find(|(index, _)| index.0 == 0) else {
        return;
    };
    let perf = player.session.performance();
    let zone = meter_zone(perf.meter() as f32);
    let zone_tone = zone_color(zone);
    let blend = ready_glow(time.elapsed_secs() * 1.5);
    let needle_color = if zone == MeterZone::Critical {
        palette::TEXT.mix(&zone_tone, blend)
    } else {
        palette::TEXT
    };
    let hub_color = palette::dimmed(zone_tone, 0.9);
    for mut sprite in &mut needles {
        sprite.color = needle_color;
    }
    for mut sprite in &mut hubs {
        sprite.color = hub_color;
    }
    for (mut sprite, band) in &mut dials {
        sprite.color = dial_band_color(band.0, zone, blend);
    }
}

/// Advance the song ribbon: the bar fills, the clock counts.
#[allow(clippy::too_many_arguments)] // Bevy system: params are DI
pub fn update_song_ribbon(
    song: Res<crate::boot::LoadedSong>,
    game_clock: Res<super::GameClock>,
    time: Res<Time>,
    font: Res<crate::ui::UiFont>,
    players: Query<(&super::PlayerIndex, &super::PlayerSession)>,
    mut fill: Query<&mut Transform, With<SongProgressFill>>,
    mut head: Query<(&mut Transform, &mut Sprite), SongProgressHeadFilter>,
    mut label: Query<&mut Text2d, (With<SongTimeText>, Without<SongTitleText>)>,
    mut title: Query<&mut Text2d, (With<SongTitleText>, Without<SongTimeText>)>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut seen: Local<RibbonSeen>,
) {
    // The ribbon says which song, who made it and how hard it is. The
    // difficulty was asked for in the debug overlay and put there
    // first; it was then reported missing while looking at THIS strip,
    // which is fair — the strip is where you look for what you are
    // playing, and a fact behind a debug key is a fact most players
    // never see. It is in both places now.
    //
    // From the first player's TRACK, not from the browser's
    // selection: an MC set can hand a player a different difficulty
    // mid-set, and this must say what is under their hands.
    let difficulty = players
        .iter()
        .find(|(index, _)| index.0 == 0)
        .map(|(_, player)| player.session.track().difficulty);
    // Composed again only when the song or the difficulty changes —
    // an MC-set swap replaces the song resource mid-gameplay, and the
    // difficulty can travel with it — and written only on a change.
    // A freshly spawned ribbon counts as new too: `seen` outlives the
    // screen, and the same song played again leaves the resource as
    // it was.
    let new_song = song.is_changed() || seen.duration.is_none();
    if let Ok(mut text) = title.single_mut()
        && (new_song || text.is_added() || seen.difficulty != Some(difficulty))
    {
        seen.difficulty = Some(difficulty);
        let wanted = ribbon_title(
            &font.safe(&song.chart.song.title),
            &font.safe(&song.chart.song.artist),
            difficulty,
        );
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
    // A chart need not declare a duration; the last note is then the
    // best available end, and it is the end that matters to a player.
    // Worked out once per song: it is a fold over every note of every
    // difficulty, and it ran each frame.
    if new_song {
        seen.duration = Some(song.chart.song.duration_s.unwrap_or_else(|| {
            song.chart
                .charts
                .iter()
                .flat_map(|chart| chart.notes.iter())
                .map(|note| note.time + note.len)
                .fold(0.0, f64::max)
        }));
    }
    let duration = seen.duration.unwrap_or(0.0);
    let Some(now) = game_clock.song_time(&time) else {
        return;
    };
    let progress = song_progress(now, duration);
    for mut transform in &mut fill {
        if transform.scale.x != progress {
            transform.scale.x = progress;
        }
    }
    let hovered = (|| {
        let window = windows.iter().next()?;
        let pos = window.cursor_position()?;
        let (cam, xform) = cameras.single().ok()?;
        let world = cam.viewport_to_world_2d(xform, pos).ok()?;
        Some(is_over_timeline(world))
    })()
    .unwrap_or(false);

    let (scale, colour) = if hovered {
        (Vec3::splat(1.4), palette::HYPE)
    } else {
        (Vec3::splat(1.0), palette::TEXT)
    };
    for (mut transform, mut sprite) in &mut head {
        let x = progress_head_x(progress);
        if transform.translation.x != x || transform.scale != scale {
            transform.translation.x = x;
            transform.scale = scale;
        }
        if sprite.color != colour {
            sprite.color = colour;
        }
    }
    // The clock changes once a second, and every write of a `Text2d`
    // makes Bevy lay the text out again: written only when the shown
    // seconds move.
    let shown = (
        now.max(0.0).floor() as u64,
        duration.max(0.0).floor() as u64,
    );
    for mut text in &mut label {
        if new_song || text.is_added() || seen.clock != Some(shown) {
            text.0 = format!("{} / {}", clock_text(now), clock_text(duration));
        }
    }
    seen.clock = Some(shown);
}

/// What the song ribbon last showed, so it writes only on a change.
#[derive(Default)]
pub struct RibbonSeen {
    difficulty: Option<Option<beatbyte_core::Difficulty>>,
    duration: Option<f64>,
    clock: Option<(u64, u64)>,
}

#[cfg(test)]
mod meter_tests {
    use super::{MeterZone, meter_zone, zone_color};

    #[test]
    fn the_zones_split_at_a_quarter_and_a_half() {
        assert_eq!(meter_zone(0.0), MeterZone::Critical);
        assert_eq!(meter_zone(0.249), MeterZone::Critical);
        assert_eq!(meter_zone(0.25), MeterZone::Low);
        assert_eq!(meter_zone(0.499), MeterZone::Low);
        assert_eq!(meter_zone(0.5), MeterZone::Fine);
        assert_eq!(meter_zone(1.0), MeterZone::Fine);
    }

    #[test]
    fn every_zone_has_its_own_colour() {
        let a = zone_color(MeterZone::Critical);
        let b = zone_color(MeterZone::Low);
        let c = zone_color(MeterZone::Fine);
        assert_ne!(a, b);
        assert_ne!(b, c);
        assert_ne!(a, c);
    }
}

#[cfg(test)]
mod ribbon_tests {
    use super::{RIBBON_W, clock_text, progress_head_x, score_impact, song_progress};

    #[test]
    fn score_response_is_brief_and_reduced_flashing_stays_subtle() {
        let full = score_impact(0.0, false);
        let reduced = score_impact(0.0, true);
        assert!(full.0 > reduced.0 && reduced.0 > 1.0);
        assert!(full.1 > 0.0);
        assert_eq!(reduced.1, 0.0);
        assert_eq!(score_impact(0.16, false), (1.0, 0.0));
        assert_eq!(score_impact(f32::NAN, false), (1.0, 0.0));
    }

    #[test]
    fn progress_head_reaches_both_ends_of_the_rail() {
        assert!((progress_head_x(0.0) + RIBBON_W / 2.0).abs() < f32::EPSILON);
        assert!(progress_head_x(0.5).abs() < f32::EPSILON);
        assert!((progress_head_x(1.0) - RIBBON_W / 2.0).abs() < f32::EPSILON);
        assert_eq!(progress_head_x(-1.0), progress_head_x(0.0));
        assert_eq!(progress_head_x(2.0), progress_head_x(1.0));
    }

    #[test]
    fn the_bar_does_not_fill_backwards_during_the_count_in() {
        // The song clock starts NEGATIVE: there is a pre-roll before
        // the first beat. Unclamped, the bar would start somewhere in
        // the middle and run backwards to zero.
        assert!((song_progress(-2.0, 200.0) - 0.0).abs() < f32::EPSILON);
        assert!((song_progress(-0.01, 200.0) - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn the_bar_does_not_overflow_past_the_end() {
        // Play runs a little past the last note before the results
        // screen takes over.
        assert!((song_progress(260.0, 200.0) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn the_bar_tracks_the_song_in_between() {
        assert!((song_progress(50.0, 200.0) - 0.25).abs() < 1e-6);
        assert!((song_progress(100.0, 200.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_song_of_no_length_leaves_the_bar_empty() {
        // Rather than dividing by zero and filling with NaN, which
        // scales a sprite to nothing visible and is unbounded.
        assert!((song_progress(10.0, 0.0) - 0.0).abs() < f32::EPSILON);
        assert!(song_progress(10.0, 0.0).is_finite());
    }

    #[test]
    fn the_clock_never_shows_a_negative_time() {
        // "-0:02" during the count-in reads as a fault, not as a wait.
        assert_eq!(clock_text(-2.0), "0:00");
        assert_eq!(clock_text(0.0), "0:00");
    }

    #[test]
    fn the_clock_pads_seconds_and_rolls_minutes() {
        assert_eq!(clock_text(9.0), "0:09");
        assert_eq!(clock_text(59.9), "0:59");
        assert_eq!(clock_text(60.0), "1:00");
        assert_eq!(clock_text(125.0), "2:05");
        assert_eq!(clock_text(3661.0), "61:01");
    }
}

#[cfg(test)]
mod gauge_tests {
    use super::ribbon_title;

    #[test]
    fn the_dial_bands_meet_exactly_where_the_zones_change() {
        use super::{DIAL_BANDS, MeterZone, meter_zone};
        use crate::shapes::{gauge_critical_shading, gauge_fine_shading, gauge_low_shading};
        assert_eq!(
            DIAL_BANDS,
            [MeterZone::Critical, MeterZone::Low, MeterZone::Fine]
        );
        let bands = [
            gauge_critical_shading,
            gauge_low_shading,
            gauge_fine_shading,
        ];
        // Walk the meter across its range: the band that is painted
        // where the needle points must be the zone the meter is
        // judged to be in (seams excepted — they are a texel wide).
        for step in 0..=200 {
            let meter = step as f32 / 200.0;
            let angle = meter * core::f32::consts::PI;
            let (u, v) = (0.5 - 0.79 * angle.cos() / 2.0, 1.0 - 0.79 * angle.sin());
            let painted: Vec<usize> = (0..3).filter(|&i| bands[i](u, v).1 > 0.5).collect();
            if painted.len() != 1 {
                continue;
            }
            assert_eq!(
                DIAL_BANDS[painted[0]],
                meter_zone(meter),
                "at meter {meter} the dial paints one zone and the rule says another"
            );
        }
    }

    #[test]
    fn the_band_under_the_needle_is_lit_and_the_rest_sit_dark() {
        use super::{Color, MeterZone, dial_band_color, zone_color};
        let lum = |c: Color| {
            use bevy::color::Luminance;
            c.luminance()
        };
        for zone in [MeterZone::Critical, MeterZone::Low, MeterZone::Fine] {
            for band in [MeterZone::Critical, MeterZone::Low, MeterZone::Fine] {
                let color = dial_band_color(band, zone, 0.0);
                // Every band keeps its own hue: a red band is red
                // whatever the needle does.
                let own = zone_color(band).to_linear();
                let got = color.to_linear();
                let ratio = |a: f32, b: f32| if b > 0.0 { a / b } else { 0.0 };
                assert!(
                    (ratio(got.red, own.red) - ratio(got.green, own.green)).abs() < 1e-4,
                    "band {band:?} under {zone:?} changed hue"
                );
                // Lit against resting is judged on each band's OWN
                // scale: red is a darker colour than yellow at full,
                // so a lit red band at the trough of its pulse is
                // dimmer in absolute terms than a resting yellow one
                // — the first draft of this pin compared across hues
                // and failed on exactly that.
                let share = lum(color) / lum(zone_color(band));
                if band == zone {
                    for other in [MeterZone::Critical, MeterZone::Low, MeterZone::Fine] {
                        if other != band {
                            let rest = dial_band_color(other, zone, 0.0);
                            let rest_share = lum(rest) / lum(zone_color(other));
                            assert!(
                                share > rest_share * 1.5,
                                "lit {band:?} ({share} of full) must clearly outshine resting \
                                 {other:?} ({rest_share} of full)"
                            );
                        }
                    }
                }
            }
        }
        // The crowd turning: the red band breathes on the blend; no
        // other band, and no band in another zone, moves with it.
        let dim = dial_band_color(MeterZone::Critical, MeterZone::Critical, 0.0);
        let full = dial_band_color(MeterZone::Critical, MeterZone::Critical, 1.0);
        assert!(
            lum(full) > lum(dim) * 1.3,
            "no pulse: {} -> {}",
            lum(dim),
            lum(full)
        );
        assert_eq!(
            dial_band_color(MeterZone::Fine, MeterZone::Fine, 0.0),
            dial_band_color(MeterZone::Fine, MeterZone::Fine, 1.0)
        );
        assert_eq!(
            dial_band_color(MeterZone::Low, MeterZone::Critical, 0.0),
            dial_band_color(MeterZone::Low, MeterZone::Critical, 1.0)
        );
    }

    #[test]
    fn the_progress_bar_runs_clear_of_the_title_it_sits_under() {
        use super::{
            RIBBON_BAR_H, RIBBON_BAR_Y, RIBBON_GLYPH_DROP, RIBBON_TEXT_TOP, SONG_TITLE_PX,
        };
        let ink_bottom = RIBBON_TEXT_TOP - SONG_TITLE_PX * RIBBON_GLYPH_DROP;
        let bar_top = RIBBON_BAR_Y + RIBBON_BAR_H / 2.0;
        assert!(
            ink_bottom > bar_top + 2.0,
            "the title's deepest ink sits at {ink_bottom} and the bar's top at {bar_top}: \
             the bar would run through the words, which is what growing the title once did"
        );
    }

    #[test]
    fn the_ribbon_names_the_difficulty_after_the_song() {
        let line = ribbon_title(
            "How Bizarre",
            "OMC",
            Some(beatbyte_core::Difficulty::Medium),
        );
        assert!(
            line.starts_with("How Bizarre - OMC"),
            "the names lead: {line}"
        );
        assert!(
            line.ends_with("Medium"),
            "the difficulty is a tag at the end: {line}"
        );
        assert!(
            line.contains("OMC   Medium"),
            "and it is spaced clear of the artist, or it reads as part of the name: {line}"
        );
        // Before a track exists there is no difficulty to name, and a
        // guess would be worse than silence.
        assert_eq!(
            ribbon_title("How Bizarre", "OMC", None),
            "How Bizarre - OMC"
        );
    }

    /// The ribbon names the song, never its folder's version tag: the
    /// browser calls a `[BG-01]` folder COMMUNITY 1, and the screen
    /// that plays it must not undo that.
    #[test]
    fn the_ribbon_drops_the_version_tag() {
        assert_eq!(
            ribbon_title("[BG-01] \"Heroes\"", "David Bowie", None),
            "\"Heroes\" - David Bowie"
        );
        assert_eq!(
            ribbon_title("[GR-02] [GS] Maria", "Blondie", None),
            "Maria - Blondie"
        );
    }

    use super::{approach, charge_glow, shimmer_at};

    #[test]
    fn the_column_eases_toward_the_meter_and_never_past_it() {
        // A marked phrase pays a quarter at once; the column must
        // travel it rather than teleport.
        let mut column = 0.0;
        let step = approach(column, 0.25, super::FILL_RATE, 1.0 / 60.0);
        assert!(step > 0.0 && step < 0.25, "moved, but not all the way");
        // And it arrives: a fifth of a second is enough to be close.
        for _ in 0..12 {
            column = approach(column, 0.25, super::FILL_RATE, 1.0 / 60.0);
        }
        assert!((column - 0.25).abs() < 0.02, "arrives in about 0.2 s");
        // Draining works the same way, downward.
        let down = approach(1.0, 0.0, super::FILL_RATE, 1.0 / 60.0);
        assert!(down < 1.0 && down > 0.0);
        // Frame rate must not change where it ends up: one long frame
        // covers what several short ones do.
        let long = approach(0.0, 1.0, super::FILL_RATE, 0.1);
        let mut short = 0.0;
        for _ in 0..6 {
            short = approach(short, 1.0, super::FILL_RATE, 0.1 / 6.0);
        }
        assert!((long - short).abs() < 0.01, "{long} vs {short}");
    }

    #[test]
    fn the_band_climbs_and_runs_faster_while_the_power_is_spent() {
        // It travels bottom to surface and wraps.
        assert!((shimmer_at(0.0, false) - 0.0).abs() < 1e-6);
        let a = shimmer_at(0.4, false);
        let b = shimmer_at(0.8, false);
        assert!(b > a, "climbing");
        for t in [0.0, 0.7, 3.3, 91.0] {
            let v = shimmer_at(t, true);
            assert!((0.0..1.0).contains(&v), "stays inside the column at {t}");
        }
        // Spending it runs the light out faster.
        assert!(shimmer_at(0.3, true) > shimmer_at(0.3, false));
    }

    #[test]
    fn the_tube_breathes_only_when_there_is_something_to_spend() {
        // Filling: no pulse at all — a meter that throbs while it is
        // still charging says "fire me" before it can be fired.
        for t in [0.0, 0.4, 1.9] {
            assert_eq!(charge_glow(false, false, t, false), 0.0);
        }
        // Ready, and running, both breathe — and running is faster,
        // so over one slow half-cycle the two disagree somewhere.
        let ready: Vec<f32> = (0..24)
            .map(|i| charge_glow(true, false, i as f32 / 24.0, false))
            .collect();
        let active: Vec<f32> = (0..24)
            .map(|i| charge_glow(false, true, i as f32 / 24.0, false))
            .collect();
        assert!(ready.iter().cloned().fold(0.0, f32::max) > 0.9, "it swells");
        assert!(
            ready.iter().cloned().fold(1.0, f32::min) < 0.1,
            "and settles"
        );
        assert!(
            ready.iter().zip(&active).any(|(r, a)| (r - a).abs() > 0.3),
            "spending it pulses at its own, faster rate"
        );
        // Reduced flashing: lit, steady, never pulsing.
        for t in [0.0, 0.25, 0.5, 7.5] {
            assert_eq!(charge_glow(true, false, t, true), 0.5);
            assert_eq!(charge_glow(false, true, t, true), 0.5);
        }
        assert_eq!(
            charge_glow(false, false, 1.0, true),
            0.0,
            "and still nothing while it is merely filling"
        );
    }

    use super::{column_tint, spark_at, star_pose, star_rest};

    #[test]
    fn the_sparks_are_born_dim_and_die_before_the_surface() {
        // Never outside the charge: height in [0, 1) at any time,
        // any speed.
        for index in 0..super::SPARKS {
            for t in [0.0, 0.37, 2.9, 61.0, 1000.5] {
                for active in [false, true] {
                    let (drift, height, brightness) = spark_at(index, t, active);
                    assert!(
                        (0.0..1.0).contains(&height),
                        "spark {index} at {t}: {height}"
                    );
                    assert!((-1.0..=1.0).contains(&drift), "stays inside the column");
                    assert!((0.0..=1.0).contains(&brightness));
                }
            }
        }
        // A spark at the very bottom or the very top is dark — it
        // must not pop out of the meniscus as a bright dot. Find the
        // moments spark 0 crosses them and sample there.
        let (_, _, at_bottom) = spark_at(0, 0.0, false); // phase 0 → height 0
        assert!(at_bottom < 0.05, "born dark, not {at_bottom}");
        let (_, h_mid, at_mid) = spark_at(0, 2.5, false); // 0.2 cycles/s → 0.5
        assert!((h_mid - 0.5).abs() < 1e-3);
        assert!(at_mid > 0.95, "brightest mid-way, not {at_mid}");
        // They rise: a moment later the height is greater.
        let (_, h0, _) = spark_at(2, 1.0, false);
        let (_, h1, _) = spark_at(2, 1.2, false);
        assert!(h1 > h0, "rising: {h0} → {h1}");
        // Spending the power makes them rush.
        let (_, slow, _) = spark_at(1, 0.4, false);
        let (_, fast, _) = spark_at(1, 0.4, true);
        assert!(fast > slow, "rushing: {fast} > {slow}");
        // No two sparks share a path: at one moment their heights differ.
        let heights: Vec<f32> = (0..super::SPARKS)
            .map(|i| spark_at(i, 3.0, false).1)
            .collect();
        for (a, x) in heights.iter().enumerate() {
            for (b, y) in heights.iter().enumerate() {
                assert!(
                    a == b || (x - y).abs() > 0.02,
                    "sparks {a} and {b} coincide"
                );
            }
        }
    }

    #[test]
    fn the_star_is_still_while_charging_swells_when_ready_and_turns_when_running() {
        let dt = 1.0 / 60.0;
        // Charging: plain, still.
        assert_eq!(star_pose(false, false, 0.0, false, dt), (1.0, 0.0));
        // Ready: larger with the breathing, still.
        let (small, turn0) = star_pose(true, false, 0.0, false, dt);
        let (big, turn1) = star_pose(true, false, 1.0, false, dt);
        assert!(
            big > small && small >= 1.0,
            "swells with the glow: {small} → {big}"
        );
        assert_eq!(turn0, 0.0);
        assert_eq!(turn1, 0.0);
        // Running: larger still, and it turns — by an amount that
        // scales with the frame, so the spin is frame-rate free.
        let (running, turn) = star_pose(false, true, 0.5, false, dt);
        assert!(running > big.max(small), "running is the largest state");
        assert!(turn > 0.0, "it turns");
        let (_, long_turn) = star_pose(false, true, 0.5, false, dt * 3.0);
        assert!(
            (long_turn - turn * 3.0).abs() < 1e-6,
            "per second, not per frame"
        );
        // Reduced flashing: lit and larger, but STILL — no swell, no spin.
        let (r_ready, r_turn) = star_pose(true, false, 0.7, true, dt);
        let (r_ready2, _) = star_pose(true, false, 0.1, true, dt);
        assert_eq!(r_turn, 0.0);
        assert_eq!(r_ready, r_ready2, "no breathing under reduced flashing");
        let (r_run, r_run_turn) = star_pose(false, true, 0.7, true, dt);
        assert_eq!(r_run_turn, 0.0, "no spin under reduced flashing");
        assert!(r_run > r_ready, "running still reads as more than ready");
    }

    #[test]
    fn the_star_settles_upright_by_the_shortest_way() {
        use core::f32::consts::TAU;
        let step = TAU / 5.0;
        // Just past a fifth of a turn: settle forward onto it, not
        // back to zero.
        assert!((star_rest(step * 1.1) - step).abs() < 1e-6);
        // Just short of it: the same.
        assert!((star_rest(step * 0.9) - step).abs() < 1e-6);
        // Near zero: zero.
        assert!(star_rest(0.1).abs() < 1e-6);
        // Never more than half a step away.
        for i in 0..50 {
            let angle = i as f32 * 0.37;
            assert!((star_rest(angle) - angle).abs() <= step / 2.0 + 1e-6);
        }
    }

    #[test]
    fn the_column_keeps_its_colour_at_full_glow() {
        let plain = column_tint(0.0).to_srgba();
        let hot = column_tint(1.0).to_srgba();
        let violet = super::palette::HYPE.to_srgba();
        assert!(
            (plain.red - violet.red).abs() < 1e-6,
            "no glow = the Hype violet"
        );
        // Hotter, but still not white: the old 70 % mix bleached the
        // column into a grey bar under the meniscus.
        assert!(hot.red > plain.red && hot.green > plain.green);
        assert!(
            hot.green < 0.85,
            "still a colour, not white ({})",
            hot.green
        );
    }

    use super::{
        HypeSteps, STEP_FLASH_S, STEP_POP_S, credited_step, gauge_angle, pop_scale, ready_glow,
        step_flash, step_pop,
    };
    use beatbyte_core::SessionEvent;

    #[test]
    fn the_ready_breath_stays_a_glow_and_never_a_strobe() {
        // The blend must MOVE (it is a breath), but stay inside a
        // band that never reaches full-off or full-hot — a dial that
        // blinks to black reads as a fault light.
        let samples: Vec<f32> = (0..100).map(|i| ready_glow(i as f32 * 0.05)).collect();
        let lo = samples.iter().copied().fold(f32::MAX, f32::min);
        let hi = samples.iter().copied().fold(f32::MIN, f32::max);
        assert!(
            lo > 0.2 && hi < 0.7,
            "band {lo}..{hi} escapes the glow range"
        );
        assert!(hi - lo > 0.25, "breath {lo}..{hi} too shallow to see");
    }

    #[test]
    fn the_needle_sweeps_left_to_right_and_stands_up_at_the_threshold() {
        // Empty leans left (+80°), full leans right (−80°) — and the
        // halfway ACTIVATION mark is the needle standing straight
        // up, so "can I fire it?" is which side of vertical.
        assert!((gauge_angle(0.0) - 80f32.to_radians()).abs() < 1e-6);
        assert!(gauge_angle(0.5).abs() < 1e-6);
        assert!((gauge_angle(1.0) + 80f32.to_radians()).abs() < 1e-6);
        // Out-of-range meters clamp instead of spinning the needle
        // off the dial.
        assert_eq!(gauge_angle(1.7), gauge_angle(1.0));
        assert_eq!(gauge_angle(-0.3), gauge_angle(0.0));
    }

    #[test]
    fn a_completed_phrase_flashes_the_meter_and_pops_the_crown_then_lets_go() {
        // Full at the step, gone after the window, falling in between.
        assert!((step_flash(0.0, false) - 1.0).abs() < 1e-6);
        assert!(step_flash(0.1, false) > 0.0 && step_flash(0.1, false) < 1.0);
        assert!(step_flash(0.1, false) > step_flash(0.2, false));
        assert_eq!(step_flash(STEP_FLASH_S, false), 0.0);
        assert_eq!(
            step_flash(f32::INFINITY, false),
            0.0,
            "never completed: no flash"
        );
        assert_eq!(step_flash(-1.0, false), 0.0);
        // Reduced flashing: no flash at all, but the crown still pops
        // — smaller.
        assert_eq!(step_flash(0.0, true), 0.0);
        assert!((step_pop(0.0, false) - 1.4).abs() < 1e-6);
        assert!((step_pop(0.0, true) - 1.2).abs() < 1e-6);
        assert!((step_pop(STEP_POP_S, false) - 1.0).abs() < 1e-6);
        assert!((step_pop(f32::INFINITY, true) - 1.0).abs() < 1e-6);
        // The ages: nothing until a mark, then a restart per phrase —
        // two phrases in a row do not stack, they restart.
        let mut steps = HypeSteps::default();
        assert_eq!(steps.age(0), f32::INFINITY);
        steps.tick(1.0);
        assert_eq!(steps.age(0), f32::INFINITY, "never marked stays never");
        steps.mark(1);
        steps.tick(0.1);
        assert!((steps.age(1) - 0.1).abs() < 1e-6);
        assert_eq!(
            steps.age(0),
            f32::INFINITY,
            "another player's phrase is theirs"
        );
        steps.mark(1);
        assert_eq!(steps.age(1), 0.0, "a second phrase restarts the flash");
        steps.mark(99);
        assert_eq!(steps.age(99), f32::INFINITY, "an unknown player is ignored");
        // Only a COMPLETED phrase is a step — not a hit inside one,
        // not a broken one, not the activation.
        assert_eq!(
            credited_step(&SessionEvent::PhraseCompleted { phrase_index: 3 }),
            Some(3)
        );
        assert_eq!(
            credited_step(&SessionEvent::PhraseBroken { phrase_index: 3 }),
            None
        );
        assert_eq!(credited_step(&SessionEvent::HypeActivated), None);
        assert_eq!(
            credited_step(&SessionEvent::NoteHit {
                event_index: 0,
                judgment: beatbyte_core::Judgment::Perfect,
                offset_s: 0.0
            }),
            None
        );
    }

    #[test]
    fn the_pop_swells_instantly_and_settles_fast() {
        assert!((pop_scale(0.0) - 1.4).abs() < 1e-6, "full swell at the hit");
        assert!(pop_scale(0.1) > 1.0 && pop_scale(0.1) < 1.4);
        assert!((pop_scale(0.2) - 1.0).abs() < 1e-6, "settled after 0.2s");
        assert!((pop_scale(9.0) - 1.0).abs() < 1e-6, "idle stays at rest");
    }

    #[test]
    fn timeline_interaction_bounds_and_progress() {
        use super::{
            RIBBON_BAR_Y, RIBBON_W, is_over_timeline, timeline_progress_at, timeline_target_time,
        };
        use bevy::prelude::Vec2;

        // Click detection over the timeline bar
        assert!(is_over_timeline(Vec2::new(0.0, RIBBON_BAR_Y)));
        assert!(is_over_timeline(Vec2::new(-RIBBON_W / 2.0, RIBBON_BAR_Y)));
        assert!(is_over_timeline(Vec2::new(RIBBON_W / 2.0, RIBBON_BAR_Y)));
        assert!(is_over_timeline(Vec2::new(0.0, RIBBON_BAR_Y + 10.0)));
        assert!(is_over_timeline(Vec2::new(0.0, RIBBON_BAR_Y - 10.0)));

        // Not over the timeline
        assert!(!is_over_timeline(Vec2::new(0.0, 0.0)));
        assert!(!is_over_timeline(Vec2::new(RIBBON_W, RIBBON_BAR_Y)));
        assert!(!is_over_timeline(Vec2::new(-RIBBON_W, RIBBON_BAR_Y)));
        assert!(!is_over_timeline(Vec2::new(0.0, 200.0)));

        // Progress computation
        assert!((timeline_progress_at(-RIBBON_W / 2.0) - 0.0).abs() < 1e-6);
        assert!((timeline_progress_at(0.0) - 0.5).abs() < 1e-6);
        assert!((timeline_progress_at(RIBBON_W / 2.0) - 1.0).abs() < 1e-6);
        assert_eq!(timeline_progress_at(-1000.0), 0.0);
        assert_eq!(timeline_progress_at(1000.0), 1.0);

        // Target time computation
        assert!((timeline_target_time(-RIBBON_W / 2.0, 200.0) - 0.0).abs() < 1e-6);
        assert!((timeline_target_time(0.0, 200.0) - 100.0).abs() < 1e-6);
        assert!((timeline_target_time(RIBBON_W / 2.0, 200.0) - 200.0).abs() < 1e-6);
    }
}

/// A small song for wired tests of the gameplay screen.
#[cfg(test)]
pub(crate) mod tests_support {
    use beatbyte_chart::schema::{ChartDef, ChartFile, ChartNote, SongMeta};
    use beatbyte_core::Difficulty;

    /// "Maria", one note at 200 s held for 4 s, no declared duration.
    pub(crate) fn song() -> crate::boot::LoadedSong {
        crate::boot::LoadedSong {
            chart: ChartFile {
                format_version: 1,
                song: SongMeta {
                    title: "Maria".to_owned(),
                    artist: "Blondie".to_owned(),
                    audio: "maria.mp3".to_owned(),
                    bpm: 120.0,
                    offset_s: 0.0,
                    preview_start_s: None,
                    duration_s: None,
                    genre: None,
                },
                charts: vec![ChartDef {
                    difficulty: Difficulty::Medium,
                    lanes: 5,
                    notes: vec![ChartNote {
                        time: 200.0,
                        lane: 0,
                        len: 4.0,
                        hopo: false,
                    }],
                    phrases: Vec::new(),
                }],
                provenance: None,
                audio_trim: None,
                grid: None,
                rules: None,
            },
            audio: crate::boot::SongAudio::File(std::path::PathBuf::from("maria.mp3")),
            vocals: None,
            song_id: None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod ribbon_clock_tests {
    use super::tests_support::song;
    use super::*;

    /// The clock is written when the shown seconds move and left alone
    /// in between — every write lays the text out again.
    #[test]
    fn the_clock_is_written_only_when_its_seconds_move() {
        let mut app = App::new();
        let mut clock = super::super::GameClock::default();
        clock.begin(0.0, 10.2);
        app.init_resource::<Time>()
            .insert_resource(clock)
            .insert_resource(song())
            .insert_resource(crate::ui::UiFont::from_handle(Handle::default()))
            .add_systems(Update, update_song_ribbon);
        let label = app
            .world_mut()
            .spawn((SongTimeText, Text2d::new("0:00")))
            .id();
        let text = |app: &App| app.world().get::<Text2d>(label).unwrap().0.clone();
        let touched = |app: &App| {
            app.world()
                .entity(label)
                .get_ref::<Text2d>()
                .unwrap()
                .last_changed()
        };

        app.update();
        assert_eq!(
            text(&app),
            "0:10 / 3:24",
            "the end is the last note's end when none is declared"
        );
        let first = touched(&app);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(300));
        app.update();
        assert_eq!(
            touched(&app),
            first,
            "10.2 s and 10.5 s show the same clock"
        );
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(600));
        app.update();
        assert_eq!(text(&app), "0:11 / 3:24");
    }
}

#[cfg(test)]
mod motion_tests {
    use super::*;
    use crate::motion::{BASE, SLOW};

    #[test]
    fn a_lost_streak_hangs_then_falls_tips_and_fades() {
        assert_eq!(broken_pose(-0.1), None);
        assert_eq!(broken_pose(SLOW), None);
        // Readable first: nothing moves for the first tenth of a second.
        assert_eq!(broken_pose(0.0), Some((0.0, 1.0, 0.0)));
        assert_eq!(broken_pose(SLOW * 0.2), Some((0.0, 1.0, 0.0)));
        let mut last = (0.0, 1.0, 0.0);
        for step in 1..50 {
            let now = broken_pose(SLOW * (0.2 + 0.8 * step as f32 / 50.0)).expect("falling");
            assert!(now.0 > last.0 && now.1 < last.1 && now.2 < last.2);
            last = now;
        }
        assert!(last.0 > 20.0 && last.1 < 0.05, "it lands at {last:?}");
    }

    #[test]
    fn the_multiplier_is_thrown_large_and_lands_with_one_swing() {
        assert_eq!(multiplier_scale(-1.0), 1.0);
        assert_eq!(multiplier_scale(f32::NAN), 1.0);
        assert!((multiplier_scale(0.0) - 1.5).abs() < 1e-6);
        assert_eq!(multiplier_scale(BASE), 1.0);
        assert_eq!(multiplier_scale(10.0), 1.0);
        let low = (0..=100)
            .map(|i| multiplier_scale(BASE * i as f32 / 100.0))
            .fold(2.0f32, f32::min);
        assert!(low < 0.97 && low > 0.9, "the swing under rest is {low}");
    }

    fn world() -> App {
        use beatbyte_core::{
            Difficulty, Lane, LaneSet, NoteEvent, ScoreConfig, TempoMap, TimingWindows, Track,
            TrackSession,
        };
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, pop_streak);
        let notes = (0..14)
            .map(|i| NoteEvent::tap(1.0 + f64::from(i) * 0.5, LaneSet::single(Lane::Three)))
            .collect();
        let track = Track::new(
            Difficulty::Medium,
            TempoMap::constant(120.0, 0.0),
            notes,
            vec![],
        )
        .expect("valid track");
        app.world_mut().spawn((
            PlayerIndex(0),
            PlayerSession {
                session: TrackSession::new(track, TimingWindows::default(), ScoreConfig::default()),
                frame_events: Vec::new(),
                spawn_cursor: 0,
            },
        ));
        app.world_mut().spawn((
            ComboText(0),
            StreakPop {
                seen: 0,
                age: 1.0,
                broken: None,
                home: None,
            },
            Text2d::new(""),
            TextColor(palette::TEXT),
            Transform::from_xyz(10.0, 20.0, 5.0),
        ));
        app
    }

    fn step(app: &mut App, ms: u64) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(core::time::Duration::from_millis(ms));
        app.update();
    }

    fn play(app: &mut App, notes: usize) {
        use beatbyte_core::{GameInput, InputKind, Lane};
        let mut players = app.world_mut().query::<&mut PlayerSession>();
        let mut player = players.single_mut(app.world_mut()).expect("a player");
        let mut events = Vec::new();
        for i in 0..notes {
            let at = 1.0 + i as f64 * 0.5;
            for kind in [
                InputKind::FretDown(Lane::Three),
                InputKind::Strum,
                InputKind::FretUp(Lane::Three),
            ] {
                player
                    .session
                    .handle(GameInput { time_s: at, kind }, &mut events);
            }
        }
    }

    fn counter(app: &mut App) -> (String, Color, Transform) {
        app.world_mut()
            .query_filtered::<(&Text2d, &TextColor, &Transform), With<ComboText>>()
            .single(app.world())
            .map(|(text, color, transform)| (text.0.clone(), color.0, *transform))
            .expect("the counter")
    }

    fn miss(app: &mut App, to_s: f64) {
        let mut players = app.world_mut().query::<&mut PlayerSession>();
        let mut player = players.single_mut(app.world_mut()).expect("a player");
        player.session.advance(to_s, &mut Vec::new());
        assert_eq!(player.session.performance().streak(), 0);
    }

    #[test]
    fn losing_a_long_streak_shows_the_number_break_and_puts_the_counter_back() {
        let mut app = world();
        play(&mut app, 10);
        step(&mut app, 16);
        miss(&mut app, 7.0);
        step(&mut app, 16);
        let (text, colour, at) = counter(&mut app);
        assert_eq!(text, "10 COMBO", "the lost streak is named");
        assert_eq!(colour.with_alpha(1.0), palette::MISS);
        assert_eq!(at.translation, Vec3::new(10.0, 20.0, 5.0), "it hangs first");
        step(&mut app, 300);
        let (_, colour, at) = counter(&mut app);
        assert!(
            at.translation.y < 15.0,
            "it has not fallen: {}",
            at.translation.y
        );
        assert!(colour.alpha() < 0.8 && at.rotation != Quat::IDENTITY);
        // Gone, and the counter is as it was built.
        step(&mut app, 300);
        step(&mut app, 16);
        let (text, colour, at) = counter(&mut app);
        assert_eq!(text, "");
        assert_eq!(colour, palette::TEXT);
        assert_eq!(at.translation, Vec3::new(10.0, 20.0, 5.0));
        assert_eq!(at.rotation, Quat::IDENTITY);
    }

    #[test]
    fn a_short_streak_breaks_without_ceremony() {
        let mut app = world();
        play(&mut app, 4);
        step(&mut app, 16);
        miss(&mut app, 4.0);
        step(&mut app, 16);
        let (_, colour, at) = counter(&mut app);
        assert_eq!(colour, palette::TEXT);
        assert_eq!(at.translation, Vec3::new(10.0, 20.0, 5.0));
        const { assert!(BREAK_MIN >= 8) };
    }
}
