use iced::time::Instant;

use crate::animation::{Interpolable, motion::ValueSpring};

/// Keeps a widget's style spring in sync with its current style.
///
/// A widget may be given a style externally (for example a custom motion
/// scheme). The first time it notices such a change the spring is *reset* so
/// the new style is applied immediately instead of animating from the default
/// one; afterwards the spring simply tracks `target`.
///
/// Returns `true` when the spring was reset, which callers can use to request a
/// redraw.
pub(crate) fn sync_style_spring<S, T>(
    style_spring: &mut ValueSpring<T>,
    style_checked: &mut bool,
    last_style: &mut S,
    style: S,
    target: T,
    now: Instant,
) -> bool
where
    S: PartialEq + Clone,
    T: Interpolable + Clone + PartialEq,
{
    if !*style_checked && *last_style != style {
        style_spring.reset(target, now);
        last_style.clone_from(&style);
        *style_checked = true;
        true
    } else {
        style_spring.set_target(target, now);
        false
    }
}
