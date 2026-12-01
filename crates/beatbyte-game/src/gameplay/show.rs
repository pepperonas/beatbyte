//! The staged light show: cues written from the song's structure
//! (plan `docs/plans/aaa-look.md`, stage 2).
//!
//! Until 0.20.12 the rig wore the same two colours and swung the same
//! way from the first bar to the last; only the room's measured level
//! (`lightshow.rs`) and the hits added to it. A show is staged: a
//! verse has one look, the chorus another, and the drop is announced
//! by the light going out.
//!
//! The analysis that found the song's structure is gone by the time a
//! song plays, but the chart is its answer: how many notes a bar holds
//! is the closest thing to how much is happening in it. At song start
//! every bar is counted, smoothed and sorted into three moods —
//!
//! - **calm** (clearly thinner than the song's own middle): a cool,
//!   dimmer palette and the heads almost still, a held look;
//! - **drive** (the middle): the rig as it always was, alternating
//!   between two palettes from one section to the next, so two verses
//!   in a row are not the same picture;
//! - **peak** (clearly denser): the accent with a near-white second
//!   tone, full brightness, and the heads swinging on the beat.
//!
//! Runs shorter than four bars join their neighbour, so the look
//! changes with the music's sections and not with every busy bar.
//! Where a calm stretch gives way to a peak, the rig goes dark for the
//! last beat before it and the peak lands on the downbeat.
//!
//! Everything a cue changes goes through COLOUR: a darker tone is less
//! light on the deck, a fainter shaft and a dimmer lens, so the show
//! never touches an intensity the strobe also owns. The light show of
//! the room's level still runs on top (it runs after this, and its
//! lamp memory is kept up to date here).
//!
//! Built only where the venue is built.

use beatbyte_chart::schema::ChartFile;
use bevy::prelude::*;

use super::lightshow::LampBase;
use super::rig::{self, RigBeam, RigLamp, SpotBeam};
use super::stage3d::{self, complementary};
use super::{PlayerSession, rig::beam_angle};
use crate::audio_sys::GameClock;
use crate::config::Settings;
use crate::states::AppState;
use crate::theme::Theme;

/// A section's character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// Thinner than the song's middle: a held look.
    Calm,
    /// The song's middle: the rig as it always was.
    Drive,
    /// Denser than the song's middle: full light, beat-locked sweeps.
    Peak,
}

/// A stretch of the song with one look.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Section {
    /// Where it starts, in song seconds.
    pub start: f64,
    /// Where it ends.
    pub end: f64,
    /// Its character.
    pub mood: Mood,
    /// How many sections of this mood came before it: what alternates
    /// the palette of successive drive sections.
    pub nth: usize,
    /// Whether it is entered on a drop: after a calm section, as a peak.
    pub drop: bool,
}

/// The show for one song.
#[derive(Resource, Debug, Clone, PartialEq, Default)]
pub struct ShowPlan {
    /// Its sections, in order, covering the song from its first bar.
    pub sections: Vec<Section>,
    /// The length of one beat, in seconds (a quarter of a median bar).
    pub beat_s: f64,
}

/// The shortest section, in bars: anything shorter joins its
/// neighbour.
pub const MIN_BARS: usize = 4;
/// How much thinner than the song's median bar a calm bar is.
pub const CALM_BELOW: f32 = 0.7;
/// How much denser than the median a peak bar is.
pub const PEAK_ABOVE: f32 = 1.25;

/// How many distinct note times each bar holds per second, given the
/// bar starts (`bars`, ascending) — a chord is one moment, not five.
/// The last start closes the last bar. Pure — pinned.
#[must_use]
pub fn bar_density(times: &[f64], bars: &[f64]) -> Vec<f32> {
    bars.windows(2)
        .map(|bar| {
            let (from, to) = (bar[0], bar[1]);
            let mut count = 0usize;
            let mut last = f64::NEG_INFINITY;
            for &time in times.iter().filter(|t| **t >= from && **t < to) {
                if time - last > 0.01 {
                    count += 1;
                    last = time;
                }
            }
            (count as f64 / (to - from).max(1e-3)) as f32
        })
        .collect()
}

/// Each bar's mood from its density, smoothed over its neighbours and
/// held against the song's own median: a song that is busy from start
/// to end is all drive. Pure — pinned.
#[must_use]
pub fn classify(density: &[f32]) -> Vec<Mood> {
    if density.is_empty() {
        return Vec::new();
    }
    let smooth: Vec<f32> = (0..density.len())
        .map(|i| {
            let from = i.saturating_sub(1);
            let to = (i + 2).min(density.len());
            density[from..to].iter().sum::<f32>() / (to - from) as f32
        })
        .collect();
    let mut sorted = smooth.clone();
    sorted.sort_by(f32::total_cmp);
    let median = sorted[sorted.len() / 2];
    smooth
        .iter()
        .map(|&d| {
            if median <= 0.0 {
                Mood::Drive
            } else if d < CALM_BELOW * median {
                Mood::Calm
            } else if d > PEAK_ABOVE * median {
                Mood::Peak
            } else {
                Mood::Drive
            }
        })
        .collect()
}

/// Runs of fewer than [`MIN_BARS`] take the mood of the run before
/// them (the first run, of the run after it), repeated until nothing
/// short is left that has a neighbour to join. Pure — pinned.
#[must_use]
pub fn merge_short(moods: &[Mood]) -> Vec<Mood> {
    let mut moods = moods.to_vec();
    loop {
        let runs = runs(&moods);
        if runs.len() < 2 {
            return moods;
        }
        let Some(short) = runs.iter().position(|(from, to, _)| to - from < MIN_BARS) else {
            return moods;
        };
        let (from, to, _) = runs[short];
        let into = if short == 0 {
            runs[1].2
        } else {
            runs[short - 1].2
        };
        for mood in &mut moods[from..to] {
            *mood = into;
        }
    }
}

/// The runs of equal moods: `(first bar, end bar, mood)`.
fn runs(moods: &[Mood]) -> Vec<(usize, usize, Mood)> {
    let mut out: Vec<(usize, usize, Mood)> = Vec::new();
    for (bar, &mood) in moods.iter().enumerate() {
        match out.last_mut() {
            Some(run) if run.2 == mood => run.1 = bar + 1,
            _ => out.push((bar, bar + 1, mood)),
        }
    }
    out
}

impl ShowPlan {
    /// The show for `chart`: its densest difficulty, counted per bar
    /// on the chart's own grid. Pure — pinned.
    #[must_use]
    pub fn for_chart(chart: &ChartFile) -> Self {
        let bars: Vec<f64> = chart
            .beat_marks()
            .into_iter()
            .filter(|(_, downbeat)| *downbeat)
            .map(|(time, _)| time)
            .collect();
        let Some(notes) = chart.charts.iter().max_by_key(|def| def.notes.len()) else {
            return Self::default();
        };
        let mut times: Vec<f64> = notes.notes.iter().map(|note| note.time).collect();
        times.sort_by(f64::total_cmp);
        Self::from_bars(&times, &bars)
    }

    /// The show for notes at `times` on bars starting at `bars`. Pure
    /// — pinned.
    #[must_use]
    pub fn from_bars(times: &[f64], bars: &[f64]) -> Self {
        if bars.len() < 2 {
            return Self::default();
        }
        let moods = merge_short(&classify(&bar_density(times, bars)));
        let mut lengths: Vec<f64> = bars.windows(2).map(|bar| bar[1] - bar[0]).collect();
        lengths.sort_by(f64::total_cmp);
        let beat_s = lengths[lengths.len() / 2] / 4.0;
        let mut sections: Vec<Section> = Vec::new();
        let mut counts = [0usize; 3];
        for (from, to, mood) in runs(&moods) {
            let slot = mood as usize;
            let drop = mood == Mood::Peak
                && sections
                    .last()
                    .is_some_and(|before| before.mood == Mood::Calm);
            sections.push(Section {
                start: bars[from],
                end: bars[to],
                mood,
                nth: counts[slot],
                drop,
            });
            counts[slot] += 1;
        }
        ShowPlan { sections, beat_s }
    }

    /// The section playing at `t`, and the one before it. Before the
    /// first bar the first section plays; after the last, the last.
    #[must_use]
    pub fn at(&self, t: f64) -> Option<(Option<&Section>, &Section)> {
        let index = self
            .sections
            .iter()
            .rposition(|section| section.start <= t)
            .unwrap_or(0);
        let now = self.sections.get(index)?;
        let before = index.checked_sub(1).and_then(|i| self.sections.get(i));
        Some((before, now))
    }

    /// How dark the rig is at `t` for a coming drop: 1 for the last
    /// beat before a section that is entered on a drop, 0 elsewhere.
    #[must_use]
    pub fn blackout(&self, t: f64) -> f32 {
        let dark = self
            .sections
            .iter()
            .any(|section| section.drop && t < section.start && t >= section.start - self.beat_s);
        if dark { 1.0 } else { 0.0 }
    }
}

/// What the rig wears: its two head tones, the backline's tone, and
/// how much of their light is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// The first head tone.
    pub a: Color,
    /// The second head tone.
    pub b: Color,
    /// The backline's tone.
    pub rim: Color,
    /// The share of the tones' light, 0 to 1.
    pub level: f32,
}

/// The cool tone a calm section leans toward.
const CALM_TONE: Color = Color::srgb(0.16, 0.34, 1.0);

/// What `section` wears in `theme`: drawn from the theme's accent, so
/// every theme keeps its colours, and different for each mood. Pure —
/// pinned.
#[must_use]
pub fn palette(theme: &Theme, section: &Section) -> Palette {
    let accent = theme.accent;
    let opposite = complementary(accent);
    match section.mood {
        Mood::Calm => {
            let cool = accent.mix(&CALM_TONE, 0.65);
            Palette {
                a: cool,
                b: cool.mix(&Color::WHITE, 0.3),
                rim: opposite.mix(&CALM_TONE, 0.5),
                level: 0.55,
            }
        }
        // Today's rig, and its mirror for every second section.
        Mood::Drive if section.nth.is_multiple_of(2) => Palette {
            a: accent,
            b: accent.mix(&Color::WHITE, 0.45),
            rim: opposite,
            level: 1.0,
        },
        Mood::Drive => Palette {
            a: opposite,
            b: opposite.mix(&Color::WHITE, 0.45),
            rim: accent,
            level: 1.0,
        },
        Mood::Peak => Palette {
            a: accent,
            b: accent.mix(&Color::WHITE, 0.8),
            rim: opposite.mix(&Color::WHITE, 0.3),
            level: 1.0,
        },
    }
}

/// `from` turned `w` of the way toward `to`. Pure.
#[must_use]
pub fn blend(from: &Palette, to: &Palette, w: f32) -> Palette {
    let w = w.clamp(0.0, 1.0);
    Palette {
        a: from.a.mix(&to.a, w),
        b: from.b.mix(&to.b, w),
        rim: from.rim.mix(&to.rim, w),
        level: from.level + (to.level - from.level) * w,
    }
}

/// How dark a blackout makes the rig: nearly out, and under reduced
/// flashing only halfway, since the light coming back is itself a
/// flash.
#[must_use]
pub fn blackout_level(depth: f32, reduced_flashing: bool) -> f32 {
    let deepest = if reduced_flashing { 0.5 } else { 0.92 };
    1.0 - deepest * depth.clamp(0.0, 1.0)
}

/// A moving head's angle in a mood: drive as it always swung, calm
/// barely moving, peak one swing from side to side every two beats,
/// so it stands at an extreme on every beat. Within ±0.30 of the base
/// in every mood. Pure — pinned.
#[must_use]
pub fn mood_angle(mood: Mood, beam: &SpotBeam, now: f32, beats: f32) -> f32 {
    match mood {
        Mood::Drive => beam_angle(now, beam.base, beam.phase, beam.speed),
        Mood::Calm => (now * 0.12 + beam.phase).sin().mul_add(0.08, beam.base),
        Mood::Peak => (beats * core::f32::consts::PI + beam.phase)
            .sin()
            .mul_add(0.30, beam.base),
    }
}

/// `colour` with its light scaled by `level`, alpha 1.
#[must_use]
fn scaled(colour: Color, level: f32) -> Color {
    let c = colour.to_linear();
    Color::LinearRgba(LinearRgba::new(
        c.red * level,
        c.green * level,
        c.blue * level,
        1.0,
    ))
}

/// Which palette tone a rig part wears: the first or second head tone,
/// or the backline's.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowTone {
    /// The first head tone.
    A,
    /// The second head tone.
    B,
    /// The backline's tone.
    Rim,
}

impl ShowTone {
    /// The tone of a moving head's tone index (0 or 1).
    #[must_use]
    pub fn head(tone: usize) -> Self {
        if tone == 0 { ShowTone::A } else { ShowTone::B }
    }

    /// The tone of rig lamp `lamp` ([`RigLamp`]'s numbering).
    #[must_use]
    pub fn of_lamp(lamp: usize) -> Self {
        if lamp < rig::RIMS {
            ShowTone::Rim
        } else {
            ShowTone::head(rig::fixture(lamp - rig::RIMS).tone)
        }
    }

    fn pick(self, palette: &Palette) -> Color {
        match self {
            ShowTone::A => palette.a,
            ShowTone::B => palette.b,
            ShowTone::Rim => palette.rim,
        }
    }
}

/// What the show did last frame.
#[derive(Resource, Default)]
pub struct ShowState {
    /// The palette last written, so a held look writes nothing.
    written: Option<Palette>,
    /// What each rig material wore before the show first touched it:
    /// its alpha and how many times its colour its emissive is.
    originals: std::collections::HashMap<AssetId<StandardMaterial>, (f32, f32)>,
}

/// Wire the staged show into a song.
pub fn register(app: &mut App) {
    app.init_resource::<ShowState>()
        .add_systems(OnEnter(AppState::Gameplay), plan_show)
        .add_systems(
            Update,
            run_show
                .after(rig::sweep_beams)
                .before(super::lightshow::drive_highlight)
                .run_if(
                    in_state(crate::states::GamePhase::Playing)
                        .or_else(in_state(crate::states::GamePhase::Outro)),
                ),
        );
}

fn plan_show(
    mut commands: Commands,
    settings: Res<Settings>,
    song: Option<Res<crate::boot::LoadedSong>>,
    mut state: ResMut<ShowState>,
) {
    *state = ShowState::default();
    commands.remove_resource::<ShowPlan>();
    let Some(song) = song else {
        return;
    };
    if !stage3d::venue(&settings) {
        return;
    }
    let plan = ShowPlan::for_chart(&song.chart);
    let count = |mood| plan.sections.iter().filter(|s| s.mood == mood).count();
    // The first sections by mood and start: what to photograph, and
    // what a "the light never changes" report is checked against.
    let outline: Vec<String> = plan
        .sections
        .iter()
        .take(12)
        .map(|section| {
            let mark = match section.mood {
                Mood::Calm => 'C',
                Mood::Drive => 'D',
                Mood::Peak => 'P',
            };
            format!(
                "{mark}{:.1}{}",
                section.start,
                if section.drop { "!" } else { "" }
            )
        })
        .collect();
    info!(
        "show: {} sections ({} calm, {} drive, {} peak), {} drops, beat {:.3} s: {}",
        plan.sections.len(),
        count(Mood::Calm),
        count(Mood::Drive),
        count(Mood::Peak),
        plan.sections.iter().filter(|s| s.drop).count(),
        plan.beat_s,
        outline.join(" ")
    );
    commands.insert_resource(plan);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)] // Bevy system: params are DI
fn run_show(
    plan: Option<Res<ShowPlan>>,
    settings: Res<Settings>,
    theme: Res<crate::theme::ActiveTheme>,
    time: Res<Time>,
    game_clock: Res<GameClock>,
    players: Query<&PlayerSession>,
    mut state: ResMut<ShowState>,
    mut pivots: Query<(&SpotBeam, &mut Transform)>,
    parts: Query<(
        &ShowTone,
        Option<&RigBeam>,
        &MeshMaterial3d<StandardMaterial>,
    )>,
    mut lamps: Query<(&RigLamp, &mut SpotLight, Option<&mut LampBase>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(plan) = plan else {
        return;
    };
    let Some(song) = game_clock.song_time(&time) else {
        return;
    };
    let Some((before, now)) = plan.at(song) else {
        return;
    };
    let bar_s = plan.beat_s * 4.0;
    // Into a section over a bar; onto a drop at once.
    let into = ((song - now.start) / bar_s.max(1e-3)) as f32;
    let w = if now.drop && !settings.reduced_flashing {
        1.0
    } else {
        crate::motion::ease(into)
    };
    let from = before.unwrap_or(now);
    let mut look = blend(&palette(&theme.0, from), &palette(&theme.0, now), w);
    look.level *= blackout_level(plan.blackout(song), settings.reduced_flashing);

    // The heads: each mood's swing, crossfaded with the section.
    let beats = players.iter().next().map_or(0.0, |player| {
        player.session.track().tempo.beats_at(song) as f32
    });
    let clock = time.elapsed_secs();
    for (beam, mut transform) in &mut pivots {
        let old = mood_angle(from.mood, beam, clock, beats);
        let new = mood_angle(now.mood, beam, clock, beats);
        transform.rotation = Quat::from_rotation_z(old + (new - old) * w);
    }

    let unchanged = state.written.is_some_and(|written| {
        let close = |a: Color, b: Color| {
            let (a, b) = (a.to_linear(), b.to_linear());
            (a.red - b.red).abs() + (a.green - b.green).abs() + (a.blue - b.blue).abs() < 0.002
        };
        close(written.a, look.a)
            && close(written.b, look.b)
            && close(written.rim, look.rim)
            && (written.level - look.level).abs() < 0.002
    });
    if unchanged {
        return;
    }
    state.written = Some(look);
    paint_rig(&look, &mut state, &parts, &mut lamps, &mut materials);
}

/// Put `look` on the rig: every toned material (each shared material
/// once), and every lamp — its light and the memory the room's light
/// show restores it to.
#[allow(clippy::type_complexity)]
fn paint_rig(
    look: &Palette,
    state: &mut ShowState,
    parts: &Query<(
        &ShowTone,
        Option<&RigBeam>,
        &MeshMaterial3d<StandardMaterial>,
    )>,
    lamps: &mut Query<(&RigLamp, &mut SpotLight, Option<&mut LampBase>)>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut done: Vec<AssetId<StandardMaterial>> = Vec::new();
    for (tone, beam, worn) in parts {
        // A part under a flash wears another material: paint the one
        // it goes back to.
        let handle = beam.map_or(&worn.0, |beam| &beam.base);
        let id = handle.id();
        if done.contains(&id) {
            continue;
        }
        done.push(id);
        let Some(material) = materials.get(handle) else {
            continue;
        };
        let (alpha, glow) = *state.originals.entry(id).or_insert_with(|| {
            let base = material.base_color.to_linear();
            let strongest = base.red.max(base.green).max(base.blue);
            let lit = material
                .emissive
                .red
                .max(material.emissive.green)
                .max(material.emissive.blue);
            let glow = if strongest > 0.0 {
                lit / strongest
            } else {
                0.0
            };
            (material.base_color.alpha(), glow)
        });
        let colour = scaled(tone.pick(look), look.level);
        if let Some(mut material) = materials.get_mut(handle) {
            material.base_color = colour.with_alpha(alpha);
            material.emissive = colour.to_linear() * glow;
        }
    }
    for (lamp, mut light, base) in lamps {
        let colour = scaled(ShowTone::of_lamp(lamp.0).pick(look), look.level);
        light.color = colour;
        if let Some(mut base) = base {
            base.color = colour;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bars two seconds long, `per_bar[i]` evenly spaced notes in bar `i`.
    fn song(per_bar: &[usize]) -> (Vec<f64>, Vec<f64>) {
        let bars: Vec<f64> = (0..=per_bar.len()).map(|i| i as f64 * 2.0).collect();
        let mut times = Vec::new();
        for (bar, &count) in per_bar.iter().enumerate() {
            for k in 0..count {
                times.push(bar as f64 * 2.0 + 2.0 * k as f64 / count as f64);
            }
        }
        (times, bars)
    }

    #[test]
    fn a_chord_is_one_moment_and_density_is_per_second() {
        let bars = [0.0, 2.0, 4.0];
        let times = [0.0, 0.0, 0.005, 1.0, 2.5, 3.0];
        assert_eq!(bar_density(&times, &bars), vec![1.0, 1.0]);
        assert!(bar_density(&[], &[0.0]).is_empty());
    }

    #[test]
    fn an_even_song_is_all_drive() {
        let (times, bars) = song(&[8; 24]);
        let plan = ShowPlan::from_bars(&times, &bars);
        assert_eq!(plan.sections.len(), 1);
        assert_eq!(plan.sections[0].mood, Mood::Drive);
        assert!((plan.beat_s - 0.5).abs() < 1e-9);
        assert_eq!(plan.blackout(10.0), 0.0);
    }

    #[test]
    fn a_quiet_verse_and_a_loud_chorus_are_two_looks_with_a_drop_between() {
        let mut bars = vec![4; 8];
        bars.extend([8; 8]);
        bars.extend([16; 8]);
        bars.extend([8; 8]);
        let (times, starts) = song(&bars);
        let plan = ShowPlan::from_bars(&times, &starts);
        let moods: Vec<Mood> = plan.sections.iter().map(|s| s.mood).collect();
        assert_eq!(
            moods,
            vec![Mood::Calm, Mood::Drive, Mood::Peak, Mood::Drive]
        );
        assert!(!plan.sections[2].drop, "a peak after drive is no drop");
        // Every section starts on a bar and they join without a gap.
        for pair in plan.sections.windows(2) {
            assert_eq!(pair[0].end, pair[1].start);
        }
        // The two drive sections wear different palettes.
        assert_eq!((plan.sections[1].nth, plan.sections[3].nth), (0, 1));
    }

    #[test]
    fn the_light_goes_out_for_the_last_beat_before_a_drop() {
        let mut bars = vec![3; 8];
        bars.extend([16; 8]);
        let (times, starts) = song(&bars);
        let plan = ShowPlan::from_bars(&times, &starts);
        assert_eq!(plan.sections[1].mood, Mood::Peak);
        assert!(plan.sections[1].drop);
        let drop = plan.sections[1].start;
        assert_eq!(plan.blackout(drop - plan.beat_s * 0.5), 1.0);
        assert_eq!(plan.blackout(drop - plan.beat_s * 1.5), 0.0);
        assert_eq!(plan.blackout(drop), 0.0, "the drop itself is lit");
        assert!(blackout_level(1.0, false) < 0.1);
        assert!(blackout_level(1.0, true) >= 0.5, "reduced flashing: half");
        assert_eq!(blackout_level(0.0, false), 1.0);
    }

    #[test]
    fn a_busy_bar_or_two_does_not_change_the_look() {
        let mut bars = vec![8; 10];
        bars[4] = 20;
        bars[5] = 20;
        let (times, starts) = song(&bars);
        let plan = ShowPlan::from_bars(&times, &starts);
        assert_eq!(plan.sections.len(), 1, "{:?}", plan.sections);
        let merged = merge_short(&[
            Mood::Peak,
            Mood::Drive,
            Mood::Drive,
            Mood::Drive,
            Mood::Drive,
        ]);
        assert!(
            merged.iter().all(|m| *m == Mood::Drive),
            "a short first run joins the next"
        );
    }

    #[test]
    fn the_section_at_a_time_and_the_one_before_it() {
        let mut bars = vec![4; 8];
        bars.extend([16; 8]);
        let (times, starts) = song(&bars);
        let plan = ShowPlan::from_bars(&times, &starts);
        let (before, now) = plan.at(-3.0).expect("before the first bar");
        assert!(before.is_none() && now.mood == Mood::Calm);
        let (before, now) = plan.at(20.0).expect("in the peak");
        assert_eq!(
            (before.map(|s| s.mood), now.mood),
            (Some(Mood::Calm), Mood::Peak)
        );
        assert_eq!(plan.at(500.0).expect("after the end").1.mood, Mood::Peak);
        assert!(ShowPlan::default().at(1.0).is_none());
    }

    #[test]
    fn each_mood_wears_its_own_palette_and_drive_restores_todays_rig() {
        let theme = crate::theme::ActiveTheme::default().0;
        let section = |mood, nth| Section {
            start: 0.0,
            end: 1.0,
            mood,
            nth,
            drop: false,
        };
        let drive = palette(&theme, &section(Mood::Drive, 0));
        assert_eq!(
            drive.a, theme.accent,
            "the first drive section is the rig as it was"
        );
        assert_eq!(drive.level, 1.0);
        let other = palette(&theme, &section(Mood::Drive, 1));
        assert_ne!(other.a, drive.a);
        let calm = palette(&theme, &section(Mood::Calm, 0));
        assert!(calm.level < 0.7);
        assert!(
            calm.a.to_linear().blue > drive.a.to_linear().blue,
            "calm leans cool"
        );
        let peak = palette(&theme, &section(Mood::Peak, 0));
        let whiteness = |c: Color| {
            let c = c.to_srgba();
            c.red.min(c.green).min(c.blue)
        };
        assert!(
            whiteness(peak.b) > whiteness(drive.b),
            "the peak's second tone is whiter"
        );
        let halfway = blend(&calm, &peak, 0.5);
        assert!(halfway.level > calm.level && halfway.level < peak.level);
        assert_eq!(blend(&calm, &peak, 3.0), peak);
    }

    #[test]
    fn the_heads_swing_inside_their_bounds_in_every_mood_and_peak_keeps_the_beat() {
        let beam = SpotBeam {
            base: 0.2,
            phase: 1.3,
            speed: 0.5,
        };
        for mood in [Mood::Calm, Mood::Drive, Mood::Peak] {
            for step in 0..400 {
                let t = step as f32 * 0.05;
                let angle = mood_angle(mood, &beam, t, t * 2.0);
                assert!((angle - beam.base).abs() <= 0.30 + 1e-5, "{mood:?} at {t}");
            }
        }
        // Peak: the same place every two beats, whatever the clock says.
        let a = mood_angle(Mood::Peak, &beam, 1.0, 7.0);
        let b = mood_angle(Mood::Peak, &beam, 9.0, 9.0);
        assert!((a - b).abs() < 1e-4);
        // Calm hardly moves.
        let calm: Vec<f32> = (0..200)
            .map(|i| mood_angle(Mood::Calm, &beam, i as f32 * 0.1, 0.0))
            .collect();
        let spread = calm.iter().copied().fold(f32::MIN, f32::max)
            - calm.iter().copied().fold(f32::MAX, f32::min);
        assert!(spread <= 0.17);
    }

    #[test]
    fn every_rig_lamp_has_a_tone_and_the_heads_alternate() {
        assert_eq!(ShowTone::of_lamp(0), ShowTone::Rim);
        assert_eq!(ShowTone::of_lamp(rig::RIMS - 1), ShowTone::Rim);
        let heads: Vec<ShowTone> = (rig::RIMS..rig::RIG_LAMPS).map(ShowTone::of_lamp).collect();
        assert!(heads.contains(&ShowTone::A) && heads.contains(&ShowTone::B));
        assert!(!heads.contains(&ShowTone::Rim));
    }

    #[test]
    fn painting_keeps_each_parts_alpha_and_glow_and_updates_the_lamps_memory() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<ShowState>();
        let (beam, lens) = {
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            let tone = Color::srgb(1.0, 0.5, 0.2);
            (
                materials.add(StandardMaterial {
                    base_color: tone.with_alpha(0.16),
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: tone,
                    emissive: tone.to_linear() * 6.0,
                    ..default()
                }),
            )
        };
        // Two parts share the beam: it is painted once.
        app.world_mut()
            .spawn((ShowTone::A, MeshMaterial3d(beam.clone())));
        app.world_mut()
            .spawn((ShowTone::A, MeshMaterial3d(beam.clone())));
        app.world_mut()
            .spawn((ShowTone::B, MeshMaterial3d(lens.clone())));
        let lamp = app
            .world_mut()
            .spawn((
                RigLamp(0),
                SpotLight::default(),
                LampBase {
                    intensity: 5.0,
                    color: Color::WHITE,
                },
            ))
            .id();
        let look = Palette {
            a: Color::srgb(0.0, 0.0, 1.0),
            b: Color::srgb(0.0, 1.0, 0.0),
            rim: Color::srgb(1.0, 0.0, 0.0),
            level: 0.5,
        };
        app.world_mut()
            .run_system_once(
                move |mut state: ResMut<ShowState>,
                      parts: Query<(
                    &ShowTone,
                    Option<&RigBeam>,
                    &MeshMaterial3d<StandardMaterial>,
                )>,
                      mut lamps: Query<(&RigLamp, &mut SpotLight, Option<&mut LampBase>)>,
                      mut materials: ResMut<Assets<StandardMaterial>>| {
                    paint_rig(&look, &mut state, &parts, &mut lamps, &mut materials);
                },
            )
            .expect("paint");
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let beam = materials.get(&beam).expect("beam");
        assert!(
            (beam.base_color.alpha() - 0.16).abs() < 1e-6,
            "the shaft keeps its alpha"
        );
        let blue = beam.base_color.to_linear();
        assert!(blue.blue > 0.49 && blue.blue < 0.51 && blue.red == 0.0);
        let lens = materials.get(&lens).expect("lens");
        assert!(
            (lens.emissive.green - 0.5 * 6.0).abs() < 1e-3,
            "the lens keeps its glow"
        );
        let light = app.world().get::<SpotLight>(lamp).expect("lamp");
        assert_eq!(
            light.color.to_linear().red,
            0.5,
            "a rim lamp wears the rim tone"
        );
        let memory = app.world().get::<LampBase>(lamp).expect("memory");
        assert_eq!(
            memory.color, light.color,
            "the strobe restores the show's colour"
        );
        assert_eq!(memory.intensity, 5.0, "and leaves the intensity alone");
    }
}
