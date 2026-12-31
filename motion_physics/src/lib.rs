//! Material Design 3 motion physics.
//!
//! Motion runs on physics instead of durations and easing curves. A spring has a damping ratio
//! and a stiffness, so an animation can be interrupted and retargeted mid-flight. It continues from
//! its current velocity instead of jumping.
//!
//! [Motion spec](https://m3.material.io/styles/motion/overview)
//!
//! **Note**: Enable the `iced` feature to interpolate `Color`, `Point`, `Radians`
//! and `Radius`.
//!
//! A [`SpringModel`] is the behavior, a [`Spring`] is the running simulation you step it through,
//! and a [`ValueSpring`] animates an [`Interpolable`] value with one. [`SpatialModel`] may
//! overshoot; [`EffectsModel`] never does; [`NoSpring`] lands on the target in a single step.
//!
//! Pick presets through [`Scheme::fast_spatial`] and its siblings rather than by hand. They
//! resolve from the scheme they are called on, so switching schemes updates every animation at
//! once.
//!
//! Preset names read as `<speed>_<kind>_<scheme>`. Values come from the official spring tokens
//! `md.sys.motion.spring.<speed>.<kind>`, which carry no scheme: the scheme is picked at the
//! product level and resolves the same token name to a different value.
//!
//! **Kind**
//!
//! `spatial` springs move things: position, size, rotation, shape. They may overshoot.
//!
//! `effects` springs change how a thing looks: color, opacity, elevation. They never overshoot, so
//! a color never flashes a wrong shade on the way. Their values are the same in both schemes.
//!
//! **Speed**
//!
//! `fast` for small components, `default` for most transitions, `slow` for large or full-screen
//! movement.
//!
//! **Scheme**
//!
//! [`Scheme::Standard`] is calm and utilitarian. [`Scheme::Expressive`] overshoots for bounce.

#![cfg_attr(docsrs, feature(doc_cfg))]

/// A timestamp that springs can measure elapsed time from.
///
/// Implement this for your own timestamp type to run springs on it. `std::time::Instant` is
/// implemented by default, and the `iced` feature also implements it for `iced_core::time::Instant`
/// on targets where that is a distinct type (such as `wasm32-unknown-unknown`).
pub trait Timestamp: Copy {
    /// Returns the time elapsed from `earlier` to `self`, in seconds.
    fn seconds_since(self, earlier: Self) -> f32;
}

impl Timestamp for std::time::Instant {
    fn seconds_since(self, earlier: Self) -> f32 {
        self.saturating_duration_since(earlier).as_secs_f32()
    }
}

#[cfg(all(feature = "iced", all(target_family = "wasm", target_os = "unknown")))]
impl Timestamp for iced_core::time::Instant {
    fn seconds_since(self, earlier: Self) -> f32 {
        self.saturating_duration_since(earlier).as_secs_f32()
    }
}

/// The timestamp type used when a caller does not pick one.
///
/// With the `iced` feature this is `iced_core::time::Instant`, so springs line up with the
/// timestamps widgets already receive. Without it, this is `std::time::Instant`.
#[cfg(feature = "iced")]
pub type DefaultInstant = iced_core::time::Instant;
/// The timestamp type used when a caller does not pick one.
///
/// With the `iced` feature this is `iced_core::time::Instant`, so springs line up with the
/// timestamps widgets already receive. Without it, this is `std::time::Instant`.
#[cfg(not(feature = "iced"))]
pub type DefaultInstant = std::time::Instant;

/// Spatial spring for small, fast movement. Settles without visible bounce.
pub const FAST_SPATIAL_STANDARD: SpatialModel = SpatialModel::new(0.9, 1400.0);
/// Effects spring for quick color and opacity changes. Never overshoots.
pub const FAST_EFFECTS_STANDARD: EffectsModel = EffectsModel::new(1.0, 3800.0);
/// Spatial spring for most movement. Settles without visible bounce.
pub const DEFAULT_SPATIAL_STANDARD: SpatialModel = SpatialModel::new(0.9, 700.0);
/// Effects spring for most color and opacity changes. Never overshoots.
pub const DEFAULT_EFFECTS_STANDARD: EffectsModel = EffectsModel::new(1.0, 1600.0);
/// Spatial spring for large or full-screen movement. Settles without visible bounce.
pub const SLOW_SPATIAL_STANDARD: SpatialModel = SpatialModel::new(0.9, 300.0);
/// Effects spring for slow fades, such as a full-screen scrim. Never overshoots.
pub const SLOW_EFFECTS_STANDARD: EffectsModel = EffectsModel::new(1.0, 800.0);

/// Spatial spring for small, fast movement. The bounciest spring in the system.
pub const FAST_SPATIAL_EXPRESSIVE: SpatialModel = SpatialModel::new(0.6, 800.0);
/// Effects spring for quick color and opacity changes. Never overshoots.
pub const FAST_EFFECTS_EXPRESSIVE: EffectsModel = EffectsModel::new(1.0, 3800.0);
/// Spatial spring for most movement. Overshoots slightly on arrival.
pub const DEFAULT_SPATIAL_EXPRESSIVE: SpatialModel = SpatialModel::new(0.8, 380.0);
/// Effects spring for most color and opacity changes. Never overshoots.
pub const DEFAULT_EFFECTS_EXPRESSIVE: EffectsModel = EffectsModel::new(1.0, 1600.0);
/// Spatial spring for large or full-screen movement. Overshoots slightly on arrival.
pub const SLOW_SPATIAL_EXPRESSIVE: SpatialModel = SpatialModel::new(0.8, 200.0);
/// Effects spring for slow fades, such as a full-screen scrim. Never overshoots.
pub const SLOW_EFFECTS_EXPRESSIVE: EffectsModel = EffectsModel::new(1.0, 800.0);

/// Selects a Material Design 3 motion scheme.
///
#[cfg_attr(
    feature = "expressive-defaults",
    doc = "**Note**: `Scheme::default()` is [`Scheme::Expressive`], because the `expressive-defaults` feature is enabled."
)]
#[cfg_attr(
    not(feature = "expressive-defaults"),
    doc = "**Note**: `Scheme::default()` is [`Scheme::Standard`], because the `expressive-defaults` feature is disabled."
)]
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
    pub fn fast_spatial(self) -> SpatialModel {
        match self {
            Scheme::Expressive => FAST_SPATIAL_EXPRESSIVE,
            Scheme::Standard => FAST_SPATIAL_STANDARD,
        }
    }

    /// Returns the fast effects spring.
    ///
    /// Use for quick color and opacity changes.
    pub fn fast_effects(self) -> EffectsModel {
        match self {
            Scheme::Expressive => FAST_EFFECTS_EXPRESSIVE,
            Scheme::Standard => FAST_EFFECTS_STANDARD,
        }
    }

    /// Returns the default spatial spring.
    ///
    /// Use for most movement.
    pub fn default_spatial(self) -> SpatialModel {
        match self {
            Scheme::Expressive => DEFAULT_SPATIAL_EXPRESSIVE,
            Scheme::Standard => DEFAULT_SPATIAL_STANDARD,
        }
    }

    /// Returns the default effects spring.
    ///
    /// Use for most color and opacity changes.
    pub fn default_effects(self) -> EffectsModel {
        match self {
            Scheme::Expressive => DEFAULT_EFFECTS_EXPRESSIVE,
            Scheme::Standard => DEFAULT_EFFECTS_STANDARD,
        }
    }

    /// Returns the slow spatial spring.
    ///
    /// Use for large or full-screen movement.
    pub fn slow_spatial(self) -> SpatialModel {
        match self {
            Scheme::Expressive => SLOW_SPATIAL_EXPRESSIVE,
            Scheme::Standard => SLOW_SPATIAL_STANDARD,
        }
    }

    /// Returns the slow effects spring.
    ///
    /// Use for slow fades, such as a full-screen scrim.
    pub fn slow_effects(self) -> EffectsModel {
        match self {
            Scheme::Expressive => SLOW_EFFECTS_EXPRESSIVE,
            Scheme::Standard => SLOW_EFFECTS_STANDARD,
        }
    }
}

/// How a spring reacts to being away from its target.
///
/// Implemented by [`SpatialModel`] and [`EffectsModel`]. Implement it to add your own behavior,
/// then pass it to [`Spring::step`].
pub trait SpringModel {
    /// Returns the position and velocity after `delta_time` seconds of motion towards `target`.
    ///
    /// `velocity` is in units per second.
    fn step(&self, position: f32, velocity: f32, target: f32, delta_time: f32) -> (f32, f32);
}

/// Integrates a damped spring one step, returning `(position, velocity)`.
fn solve(
    damping: f32,
    stiffness: f32,
    position: f32,
    velocity: f32,
    target: f32,
    delta_time: f32,
) -> (f32, f32) {
    // No time passed, so the physics are the identity. Kept here rather than in `Spring::step`
    // so a model that does not use this solver can still act on a zero step.
    if delta_time == 0.0 {
        return (position, velocity);
    }

    let zeta = damping.max(0.0);
    let omega = stiffness.max(0.0).sqrt();

    if omega == 0.0 {
        return (position, velocity);
    }

    // Solve relative to the target.
    let x0 = position - target;
    let v0 = velocity;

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
        let v = envelope * ((decay * a + frequency * b) * cos + (decay * b - frequency * a) * sin);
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

    (target + x, v)
}

/// Clamps a spring parameter into `min..=f32::MAX`, so a negative or non-finite value cannot be
/// built.
///
/// NaN fails the comparison and lands on the lower bound. The second pass then turns infinities
/// into the upper bound.
const fn clamp_parameter(value: f32, min: f32) -> f32 {
    let value = if value >= min { value } else { min };

    if value <= f32::MAX { value } else { f32::MAX }
}

/// A spring model with no damping constraint beyond `0.0`, so it may overshoot its target.
///
/// Pass it to [`Spring::step`] or [`ValueSpring::step`] to animate a value.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct SpatialModel {
    damping: f32,
    stiffness: f32,
}

impl SpatialModel {
    /// Creates a model from a damping ratio and a stiffness.
    ///
    /// `damping` is clamped into `0.0..=f32::MAX` and `stiffness` into `0.0..=f32::MAX`, so a
    /// negative ratio or a non-finite value cannot be built. A stiffness of `0.0` applies no force,
    /// so the spring never moves.
    pub const fn new(damping: f32, stiffness: f32) -> Self {
        Self {
            damping: clamp_parameter(damping, 0.0),
            stiffness: clamp_parameter(stiffness, 0.0),
        }
    }

    /// Returns the damping ratio in use.
    pub fn damping(self) -> f32 {
        self.damping
    }

    /// Returns the spring constant.
    pub fn stiffness(self) -> f32 {
        self.stiffness
    }

    /// Returns the fraction of the displacement the spring overshoots on its first peak.
    ///
    /// Returns `0.0` at a damping ratio of `1.0` or above.
    pub fn overshoot_ratio(self) -> f32 {
        let zeta = self.damping;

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

impl SpringModel for SpatialModel {
    fn step(&self, position: f32, velocity: f32, target: f32, delta_time: f32) -> (f32, f32) {
        solve(
            self.damping,
            self.stiffness,
            position,
            velocity,
            target,
            delta_time,
        )
    }
}

/// A spring model that settles without bouncing past its target.
///
/// The damping ratio is clamped into `1.0..=f32::MAX`, which makes the spring critically damped
/// or overdamped. Use it for color, opacity and elevation changes, where a bounce would flash a
/// wrong value on the way.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct EffectsModel {
    damping: f32,
    stiffness: f32,
}

impl EffectsModel {
    /// Creates a model from a damping ratio and a stiffness.
    ///
    /// `damping` is clamped into `1.0..=f32::MAX` and `stiffness` into `0.0..=f32::MAX`, so the
    /// model cannot be built to overshoot, and a non-finite value cannot be built at all.
    pub const fn new(damping: f32, stiffness: f32) -> Self {
        Self {
            damping: clamp_parameter(damping, 1.0),
            stiffness: clamp_parameter(stiffness, 0.0),
        }
    }

    /// Returns the damping ratio in use, always `1.0` or above.
    pub fn damping(self) -> f32 {
        self.damping
    }

    /// Returns the spring constant. Higher values settle faster.
    pub fn stiffness(self) -> f32 {
        self.stiffness
    }
}

impl SpringModel for EffectsModel {
    fn step(&self, position: f32, velocity: f32, target: f32, delta_time: f32) -> (f32, f32) {
        // Clamped a second time so the motion stays critically damped or overdamped even if a
        // construction path added later inside this crate bypasses `new`.
        solve(
            self.damping.max(1.0),
            self.stiffness,
            position,
            velocity,
            target,
            delta_time,
        )
    }
}

impl From<EffectsModel> for SpatialModel {
    fn from(effects: EffectsModel) -> Self {
        SpatialModel::new(effects.damping, effects.stiffness)
    }
}

/// A model that puts the spring on its target in a single step, with no motion in between.
///
/// Use it to turn animation off while keeping the same code path, such as for reduced motion.
/// Pass it to [`Spring::step`] or [`ValueSpring::step`] like any other model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoSpring;

impl SpringModel for NoSpring {
    fn step(&self, _position: f32, _velocity: f32, target: f32, _delta_time: f32) -> (f32, f32) {
        (target, 0.0)
    }
}

/// A running spring simulation: position, velocity and the last timestamp.
///
/// The simulation holds no behavior of its own. Pass the [`SpringModel`] to
/// [`step`](Self::step) on every call, so the model comes from the same place as the rest of your
/// widget's properties and never has to be copied into state.
///
/// Position is normalized, so scale it against your own start and target values. Call
/// [`step`](Self::step) once per frame.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Spring<T = DefaultInstant> {
    /// Current position along the `0.0` to `1.0` range.
    pub position: f32,
    /// Current rate of change, in units per second.
    pub velocity: f32,
    /// When [`step`](Self::step) last ran.
    pub time: T,
}

impl<T: Timestamp> Spring<T> {
    const TARGET: f32 = 1.0;
    const POSITION_EPSILON: f32 = 0.001;
    const VELOCITY_EPSILON: f32 = 0.001;

    /// Starts the spring at position `0.0` with no velocity, using `now` as the first timestamp.
    #[must_use]
    pub fn new(now: T) -> Self {
        Self {
            position: 0.0,
            velocity: 0.0,
            time: now,
        }
    }

    /// Starts the spring at position `0.0` already moving at `velocity`, using `now` as the first
    /// timestamp.
    ///
    /// `velocity` is in units per second along the `0.0` to `1.0` range, so a gesture released at
    /// speed hands its momentum to the spring instead of starting from rest.
    #[must_use]
    pub fn with_velocity(velocity: f32, now: T) -> Self {
        Self {
            position: 0.0,
            velocity,
            time: now,
        }
    }

    /// Returns the spring to its starting position and zeroes its velocity.
    pub fn reset(&mut self, now: T) {
        self.position = 0.0;
        self.velocity = 0.0;
        self.time = now;
    }

    /// Advances the spring by the time elapsed since the last call, under `model`.
    ///
    /// Snaps to the target the moment the spring settles, so a resting position reads exactly
    /// `1.0` instead of stopping short by the rest tolerance.
    ///
    /// Does nothing once the spring is at rest, so the caller can keep stepping
    /// every frame without checking first.
    pub fn step(&mut self, model: impl SpringModel, now: T) {
        let delta_time = now.seconds_since(self.time);
        self.time = now;

        if self.is_at_rest() {
            self.snap();
            return;
        }

        let (position, velocity) =
            model.step(self.position, self.velocity, Self::TARGET, delta_time);

        self.position = position;
        self.velocity = velocity;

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
/// Implemented for `f32` and `f64`. The `iced` feature adds `Color`, `Point`, `Radians` and
/// `Radius`.
pub trait Interpolable {
    /// Returns the value `t` of the way from `self` to `other`, where `t` runs from `0.0` to `1.0`.
    fn interpolate(self, other: Self, t: f32) -> Self;

    /// Returns the signed distance from `self` to `other`, or `None` when the type has no
    /// single axis to measure along.
    ///
    /// Springs simulate progress from `0.0` to `1.0`, so this distance converts between a
    /// value's own speed and progress speed when the target changes or
    /// [`ValueSpring::set_velocity`] supplies a speed. Multi-axis types such as colors
    /// return `None` and start from rest on a retarget.
    fn span_to(self, _other: Self) -> Option<f32>
    where
        Self: Sized,
    {
        None
    }
}

// Progress and span travel as `f32`, so wider floats convert through it.
macro_rules! impl_interpolable_float {
    ($($ty:ty),+ $(,)?) => {
        $(
            #[allow(clippy::unnecessary_cast)]
            impl Interpolable for $ty {
                fn interpolate(self, other: Self, t: f32) -> Self {
                    let t = t as $ty;
                    self * (1.0 - t) + other * t
                }

                fn span_to(self, other: Self) -> Option<f32> {
                    Some((other - self) as f32)
                }
            }
        )+
    };
}

impl_interpolable_float!(f32, f64);

#[cfg(feature = "iced")]
mod iced {
    use crate::Interpolable;
    use iced_core::border::Radius;
    use iced_core::{Color, Point, Radians};
    use palette::{IntoColor, LinSrgb, Oklab, Srgb};

    impl Interpolable for Color {
        fn interpolate(self, other: Self, t: f32) -> Self {
            mix_colors(self, other, t)
        }
    }

    impl Interpolable for Point {
        fn interpolate(self, other: Self, t: f32) -> Self {
            Self::new(
                self.x * (1.0 - t) + other.x * t,
                self.y * (1.0 - t) + other.y * t,
            )
        }
    }

    impl Interpolable for Radians {
        fn interpolate(self, other: Self, t: f32) -> Self {
            Radians(self.0 * (1.0 - t) + other.0 * t)
        }

        fn span_to(self, other: Self) -> Option<f32> {
            Some(other.0 - self.0)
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
        let t = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };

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
            a: (a_alpha + (b_alpha - a_alpha) * t).clamp(0.0, 1.0),
        }
    }
}

#[cfg(feature = "iced")]
pub use iced::*;

/// A value animated by a [`SpringModel`] from `from` towards `to`.
///
/// Reads as the current interpolated value with [`value`](Self::value). When the target changes,
/// the spring picks up from where it is instead of restarting, so motion stays continuous through a
/// retarget.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct ValueSpring<T, I = DefaultInstant>
where
    T: Interpolable + Clone + PartialEq,
    I: Timestamp,
{
    /// Where the current movement started.
    pub from: T,
    /// Where the movement is heading.
    pub to: T,
    /// The spring driving the movement.
    ///
    /// Its `velocity` is in `0.0`-to-`1.0` progress units per second; use
    /// [`set_velocity`](Self::set_velocity) to set it in value units instead.
    pub spring: Spring<I>,
}

impl<T, I> ValueSpring<T, I>
where
    T: Interpolable + Clone + PartialEq,
    I: Timestamp,
{
    /// Starts the value at `initial_value`, with `now` as the first timestamp.
    pub fn new(initial_value: T, now: I) -> Self {
        Self {
            from: initial_value.clone(),
            to: initial_value,
            spring: Spring::new(now),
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

    /// Advances the spring by the time elapsed since the last call, under `model`.
    pub fn step(&mut self, model: impl SpringModel, now: I) {
        self.spring.step(model, now);
    }

    /// Aims the spring at `target`, starting from the current value.
    ///
    /// Keeps the speed the value already has, rescaled to the new distance, so an interrupted
    /// movement continues instead of stopping dead. Types with no single axis, such as colors,
    /// have no distance to rescale against and start from rest.
    ///
    /// Does nothing if `target` already matches, so redundant targets are free.
    pub fn set_target(&mut self, target: T, now: I) {
        if self.to == target {
            return;
        }

        let from = self.value();
        let old_span = self.from.clone().span_to(self.to.clone());
        let new_span = from.clone().span_to(target.clone());
        let old_velocity = self.spring.velocity;

        self.from = from;
        self.to = target;

        self.spring.reset(now);

        if let (Some(old_span), Some(new_span)) = (old_span, new_span)
            && new_span != 0.0
        {
            self.spring.velocity = old_velocity * old_span / new_span;
        }
    }

    /// Sets how fast the value is moving, in value units per second, positive when the value
    /// rises.
    ///
    /// Call it after [`set_target`](Self::set_target) to hand a released gesture its speed. Does
    /// nothing when the type has no measurable span, where value speed has no spring to convert
    /// to.
    pub fn set_velocity(&mut self, velocity: f32) {
        if let Some(span) = self.from.clone().span_to(self.to.clone())
            && span != 0.0
        {
            self.spring.velocity = velocity / span;
        }
    }

    /// Jumps to `value` and stops, discarding any motion in progress.
    pub fn reset(&mut self, value: T, now: I) {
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
    use std::time::{Duration, Instant};

    type Sim = Spring<Instant>;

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

    /// Runs `frames` frames and returns the highest position reached.
    fn peak_position(model: impl SpringModel + Copy, frames: u32) -> f32 {
        let start = Instant::now();
        let mut spring = Sim::new(start);
        let mut now = start;
        let mut peak = f32::MIN;

        for _ in 0..frames {
            now += FRAME;
            spring.step(model, now);
            peak = peak.max(spring.position);
        }

        peak
    }

    #[test]
    fn resting_spring_sits_exactly_on_the_target() {
        let model = SpatialModel::new(1.0, 4000.0);
        let start = Instant::now();
        let mut spring = Sim::new(start);

        settle(start, |now| {
            spring.step(model, now);
            spring.is_at_rest()
        });

        assert_eq!(spring.position, 1.0);
        assert_eq!(spring.velocity, 0.0);
    }

    #[test]
    fn stepping_a_resting_spring_brings_it_to_the_target() {
        let model = SpatialModel::new(1.0, 4000.0);
        let start = Instant::now();
        let mut spring = Sim::new(start);

        // Inside the rest tolerance, so the spring reads as settled without being on target.
        spring.position = Sim::TARGET - Sim::POSITION_EPSILON / 2.0;

        assert!(spring.is_at_rest());
        spring.step(model, start + FRAME);

        assert_eq!(spring.position, Sim::TARGET);
    }

    #[test]
    fn settled_value_reaches_the_target_exactly() {
        let model = SpatialModel::new(1.0, 4000.0);
        let start = Instant::now();
        let mut value = ValueSpring::new(10.0, start);
        value.set_target(100.0, start);

        settle(start, |now| {
            value.step(model, now);
            value.is_at_rest()
        });

        assert_eq!(value.value(), 100.0);
    }

    #[test]
    fn models_clamp_their_damping_into_range() {
        assert_eq!(SpatialModel::new(0.6, 700.0).damping(), 0.6);
        assert_eq!(SpatialModel::new(-1.0, 700.0).damping(), 0.0);
        assert_eq!(SpatialModel::new(f32::NAN, 700.0).damping(), 0.0);
        assert_eq!(SpatialModel::new(f32::INFINITY, 700.0).damping(), f32::MAX);

        assert_eq!(EffectsModel::new(1.4, 1600.0).damping(), 1.4);
        assert_eq!(EffectsModel::new(0.5, 1600.0).damping(), 1.0);
        assert_eq!(EffectsModel::new(f32::NAN, 1600.0).damping(), 1.0);
        assert_eq!(EffectsModel::new(f32::INFINITY, 1600.0).damping(), f32::MAX);
    }

    #[test]
    fn effects_model_never_passes_the_target() {
        // A damping ratio that would bounce if the model did not clamp it.
        let peak = peak_position(EffectsModel::new(0.5, 800.0), 600);

        assert!(peak <= 1.0, "peaked at {peak}");
    }

    #[test]
    fn spatial_model_overshoots_the_target() {
        let peak = peak_position(SpatialModel::new(0.6, 800.0), 600);

        assert!(peak > 1.0, "peaked at {peak}");
    }

    #[test]
    fn effects_model_converts_into_a_spatial_model() {
        let effects = EffectsModel::new(1.4, 1600.0);
        let spatial = SpatialModel::from(effects);

        assert_eq!(spatial.damping(), effects.damping());
        assert_eq!(spatial.stiffness(), effects.stiffness());
    }

    #[test]
    fn no_spring_lands_on_the_target_in_one_step() {
        let start = Instant::now();
        let mut spring = Spring::new(start);

        // Same timestamp as construction, so a zero time step must not hold it back.
        spring.step(NoSpring, start);

        assert_eq!(spring.position, 1.0);
        assert_eq!(spring.velocity, 0.0);
        assert!(spring.is_at_rest());
    }

    #[test]
    fn no_spring_value_switches_to_the_target_at_once() {
        let start = Instant::now();
        let mut value = ValueSpring::new(10.0, start);
        value.set_target(100.0, start);
        value.step(NoSpring, start);

        assert_eq!(value.value(), 100.0);
        assert!(value.is_at_rest());
    }

    #[test]
    fn a_zero_step_leaves_a_spatial_spring_untouched() {
        let model = SpatialModel::new(0.6, 800.0);
        let start = Instant::now();
        let mut spring = Sim::new(start);

        spring.step(model, start);

        assert_eq!(spring.position, 0.0);
        assert_eq!(spring.velocity, 0.0);
    }

    #[test]
    fn stepping_with_a_new_model_picks_it_up_mid_flight() {
        let start = Instant::now();
        let mut spring = Sim::new(start);
        spring.step(SpatialModel::new(0.6, 800.0), start + FRAME);

        let mid_flight = spring.position;
        assert!(mid_flight > 0.0 && mid_flight < 1.0);

        // The next frame runs under the new model, from the position and velocity already there.
        spring.step(NoSpring, start + 2 * FRAME);

        assert_eq!(spring.position, 1.0);
        assert_eq!(spring.velocity, 0.0);
        assert!(mid_flight < spring.position);
    }

    #[test]
    fn starting_with_velocity_beats_a_resting_start() {
        let model = SpatialModel::new(0.6, 800.0);
        let start = Instant::now();
        let mut moving = Spring::with_velocity(2.0, start);
        let mut resting = Spring::new(start);

        moving.step(model, start + FRAME);
        resting.step(model, start + FRAME);

        assert!(moving.position > resting.position);
    }

    #[test]
    fn retargeting_keeps_the_values_speed() {
        let start = Instant::now();
        let mut value = ValueSpring::new(0.0, start);
        value.set_target(100.0, start);
        value.set_velocity(50.0);

        let speed_before = value.spring.velocity * value.from.span_to(value.to).unwrap();

        value.set_target(300.0, start);

        let speed_after = value.spring.velocity * value.from.span_to(value.to).unwrap();

        assert_eq!(speed_before, 50.0);
        assert!((speed_after - speed_before).abs() < 1e-4);
    }

    #[test]
    fn set_velocity_converts_value_speed_into_spring_speed() {
        let start = Instant::now();
        let mut value = ValueSpring::new(0.0, start);
        value.set_target(100.0, start);

        value.set_velocity(50.0);

        assert_eq!(value.spring.velocity, 0.5);
    }

    #[test]
    fn retargeting_a_type_without_a_span_starts_from_rest() {
        /// Two independent axes, so there is no single distance to measure along.
        #[derive(Debug, Clone, Copy, PartialEq)]
        struct Pair(f32, f32);

        impl Interpolable for Pair {
            fn interpolate(self, other: Self, t: f32) -> Self {
                Pair(
                    self.0 * (1.0 - t) + other.0 * t,
                    self.1 * (1.0 - t) + other.1 * t,
                )
            }
        }

        let start = Instant::now();
        let mut value = ValueSpring::new(Pair(0.0, 0.0), start);
        value.set_target(Pair(100.0, 0.0), start);
        value.spring.velocity = 0.5;
        value.set_velocity(50.0);

        value.set_target(Pair(100.0, 100.0), start);

        assert_eq!(value.spring.velocity, 0.0);
    }

    #[test]
    fn stiffness_is_clamped_like_damping() {
        assert_eq!(SpatialModel::new(0.6, -100.0).stiffness(), 0.0);
        assert_eq!(SpatialModel::new(0.6, f32::NAN).stiffness(), 0.0);
        assert_eq!(SpatialModel::new(0.6, f32::INFINITY).stiffness(), f32::MAX);

        assert_eq!(EffectsModel::new(1.0, -100.0).stiffness(), 0.0);
        assert_eq!(EffectsModel::new(1.0, f32::NAN).stiffness(), 0.0);
        assert_eq!(EffectsModel::new(1.0, f32::INFINITY).stiffness(), f32::MAX);
    }
}
