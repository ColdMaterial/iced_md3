//! Material Design 3 motion physics: spring presets, simulation and interpolation.
//!
//! Motion runs on physics instead of durations and easing curves. A spring has a damping ratio
//! and a stiffness, so an animation can be interrupted and retargeted mid-flight. It continues from
//! its current velocity instead of jumping.
//!
//! [Motion spec](https://m3.material.io/styles/motion/overview)
//!
//! **Note**: Enable the `iced` feature to interpolate `Color`, `Radians` and
//! `Radius`.
//!
//! Pick presets through [`Scheme::fast_spatial`] and its siblings rather than by hand. They
//! resolve from the scheme they are called on, so switching schemes updates every animation at
//! once.
//!
//! Preset names read as `<speed>_<kind>_<scheme>`.
//!
//! **Kind**
//!
//! `spatial` springs move things: position, size, rotation, shape. They may
//! overshoot.
//!
//! `effects` springs change how a thing looks: color, opacity, elevation. They
//! never overshoot, so a color never flashes a wrong shade on the way. Their
//! values are the same in both schemes.
//!
//! **Speed**
//!
//! `fast` for small components, `default` for most transitions, `slow` for
//! large or full-screen movement.
//!
//! **Scheme**
//!
//! [`Scheme::Standard`] is calm and utilitarian. [`Scheme::Expressive`]
//! overshoots for bounce.

#![cfg_attr(docsrs, feature(doc_cfg))]

use std::time::Instant;

/// Spatial spring for small, fast movement. Settles without visible bounce.
pub const FAST_SPATIAL_STANDARD: Spring = Spring::new(0.9, 1400.0);
/// Effects spring for quick color and opacity changes. Never overshoots.
pub const FAST_EFFECTS_STANDARD: Spring = Spring::new(1.0, 3800.0);
/// Spatial spring for most movement. Settles without visible bounce.
pub const DEFAULT_SPATIAL_STANDARD: Spring = Spring::new(0.9, 700.0);
/// Effects spring for most color and opacity changes. Never overshoots.
pub const DEFAULT_EFFECTS_STANDARD: Spring = Spring::new(1.0, 1600.0);
/// Spatial spring for large or full-screen movement. Settles without visible bounce.
pub const SLOW_SPATIAL_STANDARD: Spring = Spring::new(0.9, 300.0);
/// Effects spring for slow fades, such as a full-screen scrim. Never overshoots.
pub const SLOW_EFFECTS_STANDARD: Spring = Spring::new(1.0, 800.0);

/// Spatial spring for small, fast movement. The bounciest spring in the system.
pub const FAST_SPATIAL_EXPRESSIVE: Spring = Spring::new(0.6, 800.0);
/// Effects spring for quick color and opacity changes. Never overshoots.
pub const FAST_EFFECTS_EXPRESSIVE: Spring = Spring::new(1.0, 3800.0);
/// Spatial spring for most movement. Overshoots slightly on arrival.
pub const DEFAULT_SPATIAL_EXPRESSIVE: Spring = Spring::new(0.8, 380.0);
/// Effects spring for most color and opacity changes. Never overshoots.
pub const DEFAULT_EFFECTS_EXPRESSIVE: Spring = Spring::new(1.0, 1600.0);
/// Spatial spring for large or full-screen movement. Overshoots slightly on arrival.
pub const SLOW_SPATIAL_EXPRESSIVE: Spring = Spring::new(0.8, 200.0);
/// Effects spring for slow fades, such as a full-screen scrim. Never overshoots.
pub const SLOW_EFFECTS_EXPRESSIVE: Spring = Spring::new(1.0, 800.0);

/// Selects a Material Design 3 motion scheme.
///
/// **Note**: `Scheme::default()` follows the `expressive-defaults` feature: `Expressive` when
/// enabled, `Standard` when not.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scheme {
    /// Overshoots the final value to add bounce.
    #[cfg_attr(feature = "expressive-defaults", default)]
    Expressive,
    /// Eases into the final value without bounce.
    #[cfg_attr(not(feature = "expressive-defaults"), default)]
    Standard,
}

impl Scheme {
    /// Returns the fast spatial spring.
    ///
    /// Use for small elements that move quickly.
    pub fn fast_spatial(self) -> Spring {
        match self {
            Scheme::Expressive => FAST_SPATIAL_EXPRESSIVE,
            Scheme::Standard => FAST_SPATIAL_STANDARD,
        }
    }

    /// Returns the fast effects spring.
    ///
    /// Use for quick color and opacity changes.
    pub fn fast_effects(self) -> Spring {
        match self {
            Scheme::Expressive => FAST_EFFECTS_EXPRESSIVE,
            Scheme::Standard => FAST_EFFECTS_STANDARD,
        }
    }

    /// Returns the default spatial spring.
    ///
    /// Use for most movement.
    pub fn default_spatial(self) -> Spring {
        match self {
            Scheme::Expressive => DEFAULT_SPATIAL_EXPRESSIVE,
            Scheme::Standard => DEFAULT_SPATIAL_STANDARD,
        }
    }

    /// Returns the default effects spring.
    ///
    /// Use for most color and opacity changes.
    pub fn default_effects(self) -> Spring {
        match self {
            Scheme::Expressive => DEFAULT_EFFECTS_EXPRESSIVE,
            Scheme::Standard => DEFAULT_EFFECTS_STANDARD,
        }
    }

    /// Returns the slow spatial spring.
    ///
    /// Use for large or full-screen movement.
    pub fn slow_spatial(self) -> Spring {
        match self {
            Scheme::Expressive => SLOW_SPATIAL_EXPRESSIVE,
            Scheme::Standard => SLOW_SPATIAL_STANDARD,
        }
    }

    /// Returns the slow effects spring.
    ///
    /// Use for slow fades, such as a full-screen scrim.
    pub fn slow_effects(self) -> Spring {
        match self {
            Scheme::Expressive => SLOW_EFFECTS_EXPRESSIVE,
            Scheme::Standard => SLOW_EFFECTS_STANDARD,
        }
    }
}

/// A damping ratio and stiffness pair that defines a spring's motion.
///
/// Pass it to [`SimulatedSpring`] or [`SpringValue`] to animate a value.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Spring {
    /// Damping ratio. Values below `1.0` overshoot; `1.0` and above do not.
    pub damping: f32,
    /// Spring constant. Higher values settle faster.
    pub stiffness: f32,
}

impl Spring {
    /// Creates a spring from a damping ratio and a stiffness.
    pub const fn new(damping: f32, stiffness: f32) -> Self {
        Self { damping, stiffness }
    }

    /// Returns the fraction of the displacement the spring overshoots on its first peak.
    ///
    /// Returns `0.0` at a damping ratio of `1.0` or above, and `INFINITY` when
    /// the ratio is `NaN` or negative.
    pub fn overshoot_ratio(self) -> f32 {
        let zeta = self.damping;

        if zeta.is_nan() || zeta < 0.0 {
            return f32::INFINITY;
        }

        if zeta >= 1.0 {
            return 0.0;
        }

        let underdamped = (1.0 - zeta * zeta).sqrt();
        (-std::f32::consts::PI * zeta / underdamped).exp()
    }

    /// Returns how far the spring travels past its target on the first peak, as a fraction of
    /// `displacement`.
    pub fn overshoot_distance(self, displacement: f32) -> f32 {
        displacement.abs() * self.overshoot_ratio()
    }
}

/// A spring driven from `0.0` towards a target of `1.0` over time.
///
/// Position is normalized, so scale it against your own start and target values. Call
/// [`step`](Self::step) once per frame.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct SimulatedSpring {
    /// The spring model being simulated.
    pub model: Spring,
    /// Current position along the `0.0` to `1.0` range.
    pub position: f32,
    /// Current rate of change, in units per second.
    pub velocity: f32,
    /// When [`step`](Self::step) last ran.
    pub time: Instant,
}

impl SimulatedSpring {
    const TARGET: f32 = 1.0;
    const POSITION_EPSILON: f32 = 0.001;
    const VELOCITY_EPSILON: f32 = 0.001;

    /// Starts a spring at rest at `0.0`, with `now` as the first timestamp.
    pub fn new(spring: Spring, now: Instant) -> Self {
        Self {
            model: spring,
            position: 0.0,
            velocity: 0.0,
            time: now,
        }
    }

    /// Returns the spring to its starting position and zeroes its velocity.
    pub fn reset(&mut self, now: Instant) {
        self.position = 0.0;
        self.velocity = 0.0;
        self.time = now;
    }

    /// Advances the spring by the time elapsed since the last call.
    ///
    /// Snaps to the target the moment the spring settles, so a resting position reads exactly
    /// `1.0` instead of stopping short by the rest tolerance.
    ///
    /// Does nothing once the spring is at rest, so the caller can keep stepping
    /// every frame without checking first.
    pub fn step(&mut self, now: Instant) {
        let delta_time = now.duration_since(self.time).as_secs_f32();
        self.time = now;

        if self.is_at_rest() {
            self.snap();
            return;
        }

        if delta_time == 0.0 {
            return;
        }
        let zeta = self.model.damping.max(0.0);
        let omega = self.model.stiffness.max(0.0).sqrt();

        if omega == 0.0 {
            return;
        }

        // Solve relative to the target.
        let x0 = self.position - Self::TARGET;
        let v0 = self.velocity;

        let (x, v) = if zeta < 1.0 {
            // Underdamped: produces overshoot.
            let decay = -zeta * omega;
            let frequency = omega * (1.0 - zeta * zeta).sqrt();

            let a = x0;
            let b = (v0 - decay * x0) / frequency;

            let envelope = (decay * delta_time).exp();
            let angle = frequency * delta_time;
            let sin = angle.sin();
            let cos = angle.cos();

            let x = envelope * (a * cos + b * sin);
            let v =
                envelope * ((decay * a + frequency * b) * cos + (decay * b - frequency * a) * sin);
            (x, v)
        } else if zeta == 1.0 {
            // Critically damped: fastest motion without overshoot.
            let envelope = (-omega * delta_time).exp();
            let b = v0 + omega * x0;

            let x = envelope * (x0 + b * delta_time);
            let v = envelope * (v0 - omega * b * delta_time);
            (x, v)
        } else {
            // Overdamped: slower motion without overshoot.
            let root = (zeta * zeta - 1.0).sqrt();
            let r1 = -omega * (zeta - root);
            let r2 = -omega * (zeta + root);

            let a = (v0 - r2 * x0) / (r1 - r2);
            let b = x0 - a;

            let e1 = (r1 * delta_time).exp();
            let e2 = (r2 * delta_time).exp();

            let x = a * e1 + b * e2;
            let v = a * r1 * e1 + b * r2 * e2;
            (x, v)
        };

        self.position = Self::TARGET + x;
        self.velocity = v;

        if self.is_at_rest() {
            self.snap();
        }
    }

    /// Whether the spring has settled close enough to its target to stop.
    ///
    /// A spring brought to rest by [`step`](Self::step) sits exactly on the target.
    pub fn is_at_rest(&self) -> bool {
        (self.position - Self::TARGET).abs() <= Self::POSITION_EPSILON
            && self.velocity.abs() <= Self::VELOCITY_EPSILON
    }

    fn snap(&mut self) {
        self.position = Self::TARGET;
        self.velocity = 0.0;
    }
}

/// A value that can be blended linearly towards another value.
///
/// Implemented for `f32` and `f64`. The `iced` feature adds `Color`, `Radians` and `Radius`.
pub trait Interpolable {
    /// Returns the value `t` of the way from `self` to `other`, where `t` runs from `0.0` to `1.0`.
    fn interpolate(self, other: Self, t: f32) -> Self;
}

impl Interpolable for f32 {
    fn interpolate(self, other: Self, t: f32) -> Self {
        self * (1.0 - t) + other * t
    }
}

impl Interpolable for f64 {
    fn interpolate(self, other: Self, t: f32) -> Self {
        self * (1.0 - t as f64) + other * t as f64
    }
}

#[cfg(feature = "iced")]
mod iced {
    use crate::Interpolable;
    use iced_core::border::Radius;
    use iced_core::{Color, Radians};
    use palette::{IntoColor, LinSrgb, Oklab, Srgb};

    impl Interpolable for Color {
        fn interpolate(self, other: Self, t: f32) -> Self {
            mix_colors(self, other, t)
        }
    }

    impl Interpolable for Radians {
        fn interpolate(self, other: Self, t: f32) -> Self {
            Radians(self.0 * (1.0 - t) + other.0 * t)
        }
    }

    impl Interpolable for Radius {
        fn interpolate(self, other: Self, t: f32) -> Self {
            Self {
                top_left: self.top_left.interpolate(other.top_left, t),
                top_right: self.top_right.interpolate(other.top_right, t),
                bottom_right: self.bottom_right.interpolate(other.bottom_right, t),
                bottom_left: self.bottom_left.interpolate(other.bottom_left, t),
            }
        }
    }

    // TODO: Remove this after Oklab makes it into stable
    /// Blends two colors in the Oklab color space and interpolates the alpha channel directly.
    ///
    /// Oklab keeps perceived lightness even through strong hue shifts, so a blend between distant
    /// colors does not go gray in the middle.
    pub fn mix_colors(a: Color, b: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);

        let a_alpha = a.a;
        let b_alpha = b.a;

        let a_lab: Oklab = Srgb::new(a.r, a.g, a.b).into_linear().into_color();

        let b_lab: Oklab = Srgb::new(b.r, b.g, b.b).into_linear().into_color();

        let mixed_lab = Oklab::new(
            a_lab.l + (b_lab.l - a_lab.l) * t,
            a_lab.a + (b_lab.a - a_lab.a) * t,
            a_lab.b + (b_lab.b - a_lab.b) * t,
        );

        let linear_rgb: LinSrgb<f32> = mixed_lab.into_color();
        let rgb: Srgb<f32> = Srgb::from_linear(linear_rgb);

        Color {
            r: rgb.red.clamp(0.0, 1.0),
            g: rgb.green.clamp(0.0, 1.0),
            b: rgb.blue.clamp(0.0, 1.0),
            a: a_alpha + (b_alpha - a_alpha) * t,
        }
    }
}

#[cfg(feature = "iced")]
pub use iced::*;

/// A value animated by a [`Spring`] from `from` towards `to`.
///
/// Reads as the current interpolated value with [`value`](Self::value). When the target changes,
/// the spring picks up from where it is instead of restarting, so motion stays continuous through a
/// retarget.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct SpringValue<T>
where
    T: Interpolable + Clone + PartialEq,
{
    /// Where the current movement started.
    pub from: T,
    /// Where the movement is heading.
    pub to: T,
    /// The spring driving the movement.
    pub spring: SimulatedSpring,
}

impl<T> SpringValue<T>
where
    T: Interpolable + Clone + PartialEq,
{
    /// Starts a spring at rest at `initial_value`.
    pub fn new(initial_value: T, spring: Spring, now: Instant) -> Self {
        Self {
            from: initial_value.clone(),
            to: initial_value,
            spring: SimulatedSpring::new(spring, now),
        }
    }

    /// Returns the current interpolated value.
    ///
    /// Reads exactly `to` once the spring has settled.
    pub fn value(&self) -> T {
        self.from
            .clone()
            .interpolate(self.to.clone(), self.spring.position)
    }

    /// Advances the spring by the time elapsed since the last call.
    pub fn step(&mut self, now: Instant) {
        self.spring.step(now);
    }

    /// Aims the spring at `target`, starting from the current value.
    ///
    /// Does nothing if `target` already matches, so redundant targets are free.
    pub fn set_target(&mut self, target: T, now: Instant) {
        if self.to == target {
            return;
        }

        self.from = self.value();
        self.to = target;

        self.spring.reset(now);
    }

    /// Jumps to `value` and stops, discarding any motion in progress.
    pub fn reset(&mut self, value: T, now: Instant) {
        self.from = value.clone();
        self.to = value;

        self.spring.reset(now);
        self.spring.snap();
    }

    /// Whether the spring has settled close enough to its target to stop.
    pub fn is_at_rest(&self) -> bool {
        self.spring.is_at_rest()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const FRAME: Duration = Duration::from_millis(16);

    /// Steps once per frame until the spring reports rest, then runs one extra frame.
    fn settle(mut now: Instant, mut step: impl FnMut(Instant) -> bool) {
        for _ in 0..600 {
            now += FRAME;
            if step(now) {
                step(now + FRAME);
                return;
            }
        }
        panic!("spring never came to rest");
    }

    #[test]
    fn resting_spring_sits_exactly_on_the_target() {
        let start = Instant::now();
        let mut spring = SimulatedSpring::new(Spring::new(1.0, 4000.0), start);

        settle(start, |now| {
            spring.step(now);
            spring.is_at_rest()
        });

        assert_eq!(spring.position, 1.0);
        assert_eq!(spring.velocity, 0.0);
    }

    #[test]
    fn stepping_a_resting_spring_brings_it_to_the_target() {
        let start = Instant::now();
        let mut spring = SimulatedSpring::new(Spring::new(1.0, 4000.0), start);

        // Inside the rest tolerance, so the spring reads as settled without being on target.
        spring.position = SimulatedSpring::TARGET - SimulatedSpring::POSITION_EPSILON / 2.0;

        assert!(spring.is_at_rest());
        spring.step(start + FRAME);

        assert_eq!(spring.position, SimulatedSpring::TARGET);
    }

    #[test]
    fn settled_value_reaches_the_target_exactly() {
        let start = Instant::now();
        let mut value = SpringValue::new(10.0, Spring::new(1.0, 4000.0), start);
        value.set_target(100.0, start);

        settle(start, |now| {
            value.step(now);
            value.is_at_rest()
        });

        assert_eq!(value.value(), 100.0);
    }
}
