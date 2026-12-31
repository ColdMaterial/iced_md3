//! Material Design 3 shapes and shape morphing for Iced.
//!
//! Shapes are built with [`polymorpher::RoundedPolygon`] and drawn by [`MaterialShape`].
//! Enable the `expressive-defaults` feature to make the default motion scheme expressive.

#![cfg_attr(docsrs, feature(doc_cfg))]

use iced_widget::{
    Canvas,
    canvas::{self, Cache, Fill, Path, Stroke, fill::Rule},
    core::{Color, Element, Event, Point, Rectangle, Size, Vector, time::Instant},
};

pub use polymorpher;
use polymorpher::{Morph, RoundedPolygon};

use motion_physics::{SpatialModel, Spring};

/// Converts Material cubic curves into an Iced path, fitted to the smaller side of `size`.
pub fn cubics_to_iced_path(cubics: &[polymorpher::Cubic], size: Size) -> Path {
    let side = size.width.min(size.height);
    let offset_x = (size.width - side) * 0.5;
    let offset_y = (size.height - side) * 0.5;

    let map =
        |p: polymorpher::geometry::Point| Point::new(offset_x + p.x * side, offset_y + p.y * side);

    Path::new(|builder| {
        if let Some(first) = cubics.first() {
            builder.move_to(map(first.anchor0()));

            for cubic in cubics {
                builder.bezier_curve_to(
                    map(cubic.control0()),
                    map(cubic.control1()),
                    map(cubic.anchor1()),
                );
            }

            builder.close();
        }
    })
}

/// Converts a Material rounded polygon into an Iced path, fitted to the smaller side of `size`.
pub fn to_iced_path(polygon: &RoundedPolygon, size: Size) -> Path {
    let polygon = polygon.clone().normalized();
    cubics_to_iced_path(&polygon.cubics, size)
}

/// Fill and optional stroke of a [`MaterialShape`].
#[derive(Debug, Clone, Copy)]
pub struct Style<'a> {
    pub fill: canvas::Style,
    pub stroke: Option<Stroke<'a>>,
}

impl<'a> Style<'a> {
    /// Creates a solid fill from any color or gradient accepted by the canvas.
    pub fn new(fill: impl Into<canvas::Style>) -> Self {
        Self {
            fill: fill.into(),
            stroke: None,
        }
    }

    /// Creates a solid-fill style.
    pub fn solid(color: Color) -> Self {
        Self::new(color)
    }

    /// Sets the outline drawn around the shape.
    #[must_use]
    pub fn stroke(mut self, stroke: Stroke<'a>) -> Self {
        self.stroke = Some(stroke);
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
struct MorphTransition {
    spring: Spring,
    morph: Morph,
}

impl MorphTransition {
    fn new(morph: Morph, now: Instant) -> Self {
        Self {
            spring: Spring::new(now),
            morph,
        }
    }

    fn value(&self, size: Size) -> Path {
        let cubics = self.morph.as_cubics(self.spring.position);
        cubics_to_iced_path(&cubics, size)
    }

    fn set_target(&mut self, last_target: RoundedPolygon, target: RoundedPolygon, now: Instant) {
        self.morph = Morph::new(last_target, target);
        self.spring.reset(now);
    }

    fn step(&mut self, spring: SpatialModel, now: Instant) {
        self.spring.step(spring, now);
    }
}

/// Margin added around a shape canvas so a morph spring can overshoot without clipping.
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub enum OvershootMargin {
    /// No extra margin (default).
    #[default]
    None,
    /// Fixed margin in pixels.
    Fixed(f32),
    /// Margin estimated from the spring's overshoot distance.
    Auto,
}

impl OvershootMargin {
    fn value(&self, spring: &SpatialModel, size: f32) -> f32 {
        match self {
            OvershootMargin::None => 0.0,
            OvershootMargin::Fixed(value) => *value,
            // SpatialModel::overshoot_distance assumes a full-canvas displacement, which is
            // larger than real shape morphs ever produce.
            OvershootMargin::Auto => spring.overshoot_distance(size) / 4.0,
        }
    }
}

/// Draws a Material shape and morphs it when the polygon changes.
///
/// Morphing is disabled by default for performance reasons. You have to manually pass a spring to
/// the shape to morph it.
pub struct MaterialShape<'a, Renderer>
where
    Renderer: iced_widget::renderer::geometry::Renderer,
{
    polygon: RoundedPolygon,
    style: Style<'a>,
    size: f32,
    cache: Cache<Renderer>,
    spring: Option<SpatialModel>,
    overshoot_margin: OvershootMargin,
}

impl<'a, Renderer> MaterialShape<'a, Renderer>
where
    Renderer: iced_widget::renderer::geometry::Renderer,
{
    /// Creates a shape widget displaying `polygon`.
    #[must_use]
    pub fn new(polygon: RoundedPolygon, style: Style<'a>) -> Self {
        Self {
            polygon,
            style,
            size: 100.0,
            cache: Cache::default(),
            spring: None,
            overshoot_margin: OvershootMargin::default(),
        }
    }

    /// Sets the side length of the square canvas in pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Sets the spring used to animate changes between polygons.
    #[must_use]
    pub fn transition_spring(mut self, spring: SpatialModel) -> Self {
        self.spring = Some(spring);
        self
    }

    /// Sets the transition spring, or disables morphing when `None`.
    #[must_use]
    pub fn transition_spring_maybe(mut self, spring: Option<SpatialModel>) -> Self {
        self.spring = spring;
        self
    }

    /// Sets the [`OvershootMargin`] of the shape.
    #[must_use]
    pub fn overshoot_margin(mut self, margin: OvershootMargin) -> Self {
        self.overshoot_margin = margin;
        self
    }
}

/// Canvas state that keeps the running morph in sync with the current polygon.
#[derive(Default)]
pub struct State {
    transition: Option<MorphTransition>,
    prev_polygon: Option<RoundedPolygon>,
}

impl<'a, Message, Theme, Renderer> canvas::Program<Message, Theme, Renderer>
    for MaterialShape<'a, Renderer>
where
    Renderer: iced_widget::renderer::geometry::Renderer,
{
    type State = State;

    fn update(
        &self,
        state: &mut Self::State,
        _event: &Event,
        _bounds: Rectangle,
        _cursor: iced_widget::core::mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        match self.spring {
            Some(_) => {
                if state.transition.is_none() {
                    state.transition = Some(MorphTransition::new(
                        Morph::new(self.polygon.clone(), self.polygon.clone()),
                        Instant::now(),
                    ));
                }
            }
            None => {
                if state.transition.is_some() {
                    state.transition = None
                }
            }
        }

        if let Some(transition) = &mut state.transition
            && let Some(spring) = self.spring
        {
            let now = Instant::now();
            if Some(&self.polygon) != state.prev_polygon.as_ref() {
                transition.set_target(
                    state.prev_polygon.clone().unwrap_or(self.polygon.clone()),
                    self.polygon.clone(),
                    now,
                );
                state.prev_polygon = Some(self.polygon.clone());
            }

            let is_at_rest = transition.spring.is_at_rest();
            transition.step(spring, now);
            self.cache.clear();

            if !is_at_rest {
                return Some(canvas::Action::request_redraw());
            }
        }

        None
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced_widget::core::mouse::Cursor,
    ) -> Vec<canvas::Geometry<Renderer>> {
        let padding = self
            .spring
            .as_ref()
            .map(|s| self.overshoot_margin.value(s, self.size))
            .unwrap_or(0.0);
        let shape_size = Size::new(
            (bounds.width - 2.0 * padding).max(0.0),
            (bounds.height - 2.0 * padding).max(0.0),
        );

        let geometry = self.cache.draw(renderer, bounds.size(), |frame| {
            let path = state
                .transition
                .as_ref()
                .map(|t| t.value(shape_size))
                .unwrap_or(to_iced_path(&self.polygon, shape_size));

            frame.translate(Vector::new(padding, padding));
            frame.fill(
                &path,
                Fill {
                    style: self.style.fill,
                    rule: Rule::NonZero,
                },
            );

            if let Some(stroke) = self.style.stroke {
                frame.stroke(&path, stroke);
            }
        });

        vec![geometry]
    }
}

impl<'a, Message, Theme, Renderer> From<MaterialShape<'a, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: 'a + iced_widget::renderer::geometry::Renderer,
{
    fn from(value: MaterialShape<'a, Renderer>) -> Self {
        let size = value.size;
        Element::new(Canvas::new(value).width(size).height(size))
    }
}
