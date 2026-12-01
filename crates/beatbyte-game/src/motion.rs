//! How the interface moves: three durations, two curves and one
//! spring (plan `docs/plans/aaa-look.md`, stage 6).
//!
//! A screen that invents its own timing is how an interface ends up
//! with eleven slightly different pops. Everything that animates in
//! the HUD and the menus takes its length from [`QUICK`], [`BASE`] or
//! [`SLOW`], its shape from [`ease`] or [`settle`], and anything that
//! FOLLOWS a moving value — a needle, a counter — from [`Follower`]
//! or [`roll`].
//!
//! All of it is pure and frame-rate independent.

/// A response to a press or a hit: over before the next note.
pub const QUICK: f32 = 0.12;
/// A change of state: a value settling, a row arriving.
pub const BASE: f32 = 0.24;
/// A departure: something leaving the screen, a screen handing over.
pub const SLOW: f32 = 0.5;

/// Arriving: fast at first, slowing into place. `t` is the share of
/// the duration that has passed; 0 before it, 1 after. Never past 1.
#[must_use]
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// How far [`settle`] swings past its target at most.
pub const SETTLE_OVERSHOOT: f32 = 0.12;

/// Landing: past the target once, back, and still — a thing with
/// weight. `t` as in [`ease`]; exactly 1 from the end of the duration.
#[must_use]
pub fn settle(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    // A damped cosine. The rate is chosen so the first swing past the
    // target is `SETTLE_OVERSHOOT`; the fade to exactly 1 over the
    // last fifth keeps the end from being a step.
    const TURNS: f32 = 1.5 * core::f32::consts::TAU;
    let decay = (-6.4 * t).exp();
    let raw = 1.0 - decay * (TURNS * t).cos();
    let tail = ((t - 0.8) / 0.2).clamp(0.0, 1.0);
    raw + (1.0 - raw) * tail
}

/// Something that follows a target with inertia: it lags, swings a
/// little past and comes to rest. A needle, a ring.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Follower {
    /// Where it is.
    pub x: f32,
    /// How fast it is moving, per second.
    pub v: f32,
}

/// The follower's stiffness: it covers most of a step in [`BASE`].
const STIFFNESS: f32 = 260.0;
/// Its damping: under critical, so it overshoots once, by a few
/// hundredths of the step.
const DAMPING: f32 = 22.0;
/// The longest step it is integrated over.
const MAX_STEP: f32 = 1.0 / 240.0;

impl Follower {
    /// A follower at rest at `x`.
    #[must_use]
    pub fn at(x: f32) -> Self {
        Follower { x, v: 0.0 }
    }

    /// Move toward `target` for `delta` seconds; returns where it is.
    /// At rest on its target it stays exactly there.
    pub fn follow(&mut self, target: f32, delta: f32) -> f32 {
        if (self.x - target).abs() < 1e-4 && self.v.abs() < 1e-3 {
            self.x = target;
            self.v = 0.0;
            return self.x;
        }
        let mut left = delta.clamp(0.0, 0.25);
        while left > 0.0 {
            let step = left.min(MAX_STEP);
            self.v += (STIFFNESS * (target - self.x) - DAMPING * self.v) * step;
            self.x += self.v * step;
            left -= step;
        }
        self.x
    }
}

/// A counter rolling toward its value: where `shown` stands after
/// `delta` seconds on its way to `target`. It closes a gap of any size
/// in about [`BASE`], never runs backwards past the target, and lands
/// on it exactly. A target below what is shown — a new song — is
/// taken at once.
#[must_use]
pub fn roll(shown: f64, target: f64, delta: f32) -> f64 {
    if target <= shown {
        return target;
    }
    let gap = target - shown;
    // A share of the gap each second, and never slower than a few
    // hundred points a second: the last digits must not crawl.
    let rate = f64::from(4.0 / BASE);
    let step = (gap * rate).max(400.0) * f64::from(delta.max(0.0));
    if step >= gap { target } else { shown + step }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_durations_in_order() {
        const { assert!(QUICK < BASE && BASE < SLOW) };
        const { assert!(SLOW <= 0.5, "an interface that keeps the player waiting") };
    }

    #[test]
    fn ease_arrives_and_never_overshoots() {
        assert_eq!(ease(-1.0), 0.0);
        assert_eq!(ease(0.0), 0.0);
        assert_eq!(ease(1.0), 1.0);
        assert_eq!(ease(3.0), 1.0);
        let mut last = 0.0;
        for step in 1..=100 {
            let now = ease(step as f32 / 100.0);
            assert!(now >= last && now <= 1.0);
            last = now;
        }
        assert!(ease(0.5) > 0.8, "fast first");
    }

    #[test]
    fn settle_swings_past_once_and_lands_exactly() {
        assert_eq!(settle(0.0), 0.0);
        assert_eq!(settle(1.0), 1.0);
        assert_eq!(settle(2.0), 1.0);
        let samples: Vec<f32> = (0..=400).map(|i| settle(i as f32 / 400.0)).collect();
        let top = samples.iter().copied().fold(0.0f32, f32::max);
        assert!(
            (top - 1.0 - SETTLE_OVERSHOOT).abs() < 0.03,
            "the swing past is {top}"
        );
        // Past the target in the first half, and never far under it
        // again.
        let first_over = samples.iter().position(|v| *v > 1.0).expect("overshoots");
        assert!(first_over < 200);
        let low_after = samples[first_over..].iter().copied().fold(2.0f32, f32::min);
        assert!(low_after > 0.95, "it falls back to {low_after}");
        // No step anywhere, the end included.
        for pair in samples.windows(2) {
            assert!((pair[1] - pair[0]).abs() < 0.03);
        }
    }

    #[test]
    fn a_follower_lags_overshoots_a_little_and_rests_on_its_target() {
        let mut needle = Follower::at(0.0);
        let mut top = 0.0f32;
        let mut at_base = 0.0;
        for frame in 1..=180 {
            let x = needle.follow(1.0, 1.0 / 120.0);
            top = top.max(x);
            if frame == (BASE * 120.0) as usize {
                at_base = x;
            }
        }
        assert!(at_base > 0.85, "after BASE it is at {at_base}");
        assert!(top > 1.005 && top < 1.12, "it swings to {top}");
        assert_eq!(needle, Follower::at(1.0), "at rest, exactly");
        // The same path at a third of the frame rate.
        let mut slow = Follower::at(0.0);
        for _ in 0..10 {
            slow.follow(1.0, 1.0 / 40.0);
        }
        let mut fast = Follower::at(0.0);
        for _ in 0..30 {
            fast.follow(1.0, 1.0 / 120.0);
        }
        assert!((slow.x - fast.x).abs() < 0.02, "{} vs {}", slow.x, fast.x);
        // A stalled frame does not throw it away.
        let mut stalled = Follower::at(0.0);
        assert!(stalled.follow(1.0, 5.0).abs() < 1.5);
    }

    #[test]
    fn a_counter_rolls_up_lands_exactly_and_takes_a_reset_at_once() {
        let mut shown = 0.0;
        let mut frames = 0;
        while shown < 5000.0 {
            let next = roll(shown, 5000.0, 1.0 / 60.0);
            assert!(next > shown && next <= 5000.0);
            shown = next;
            frames += 1;
            assert!(frames < 200, "it never arrives");
        }
        assert_eq!(shown, 5000.0);
        assert!(frames > 5, "a jump, not a roll: {frames} frames");
        assert!(frames as f32 / 60.0 < 3.0 * BASE, "slow: {frames} frames");
        // A small gain is there within a few frames.
        let mut small = 100.0;
        for _ in 0..8 {
            small = roll(small, 150.0, 1.0 / 60.0);
        }
        assert_eq!(small, 150.0);
        assert_eq!(roll(900.0, 0.0, 0.016), 0.0, "a new song starts at zero");
        assert_eq!(roll(10.0, 10.0, 0.016), 10.0);
    }
}
