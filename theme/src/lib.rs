//! Material Design 3 color system for Iced.
//!
//! [`Theme`] holds light and dark [`Palette`] values and resolves the active one through [`Mode`].
//! [`ColorScheme`] exposes semantic color roles to widgets, and [`Accent`] selects among the
//! primary, secondary, and tertiary accents.
//!
//! [Color system](https://m3.material.io/styles/color/system)

#![cfg_attr(docsrs, feature(doc_cfg))]
#![deny(missing_docs)]

#[cfg(test)]
mod tests;

use iced_widget::core::{Color, color};

/// Selects one of the three Material color accents.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Accent {
    /// Primary accent color role.
    #[default]
    Primary,
    /// Secondary accent color role.
    Secondary,
    /// Tertiary accent color role.
    Tertiary,
}

impl Accent {
    /// Returns the accent color.
    pub fn color(&self, theme: &(impl ColorScheme + ?Sized)) -> Color {
        match self {
            Accent::Primary => theme.primary(),
            Accent::Secondary => theme.secondary(),
            Accent::Tertiary => theme.tertiary(),
        }
    }

    /// Returns the color used on top of the accent color.
    pub fn on_color(&self, theme: &(impl ColorScheme + ?Sized)) -> Color {
        match self {
            Accent::Primary => theme.on_primary(),
            Accent::Secondary => theme.on_secondary(),
            Accent::Tertiary => theme.on_tertiary(),
        }
    }

    /// Returns the accent container color.
    pub fn color_container(&self, theme: &(impl ColorScheme + ?Sized)) -> Color {
        match self {
            Accent::Primary => theme.primary_container(),
            Accent::Secondary => theme.secondary_container(),
            Accent::Tertiary => theme.tertiary_container(),
        }
    }

    /// Returns the color used on top of the accent container color.
    pub fn on_color_container(&self, theme: &(impl ColorScheme + ?Sized)) -> Color {
        match self {
            Accent::Primary => theme.on_primary_container(),
            Accent::Secondary => theme.on_secondary_container(),
            Accent::Tertiary => theme.on_tertiary_container(),
        }
    }

    /// Returns the accent color that stays the same across modes.
    pub fn color_fixed(&self, theme: &(impl ColorScheme + ?Sized)) -> Color {
        match self {
            Accent::Primary => theme.primary_fixed(),
            Accent::Secondary => theme.secondary_fixed(),
            Accent::Tertiary => theme.tertiary_fixed(),
        }
    }

    /// Returns the color used on top of the fixed accent color.
    pub fn on_color_fixed(&self, theme: &(impl ColorScheme + ?Sized)) -> Color {
        match self {
            Accent::Primary => theme.on_primary_fixed(),
            Accent::Secondary => theme.on_secondary_fixed(),
            Accent::Tertiary => theme.on_tertiary_fixed(),
        }
    }

    /// Returns the dimmer fixed accent color.
    pub fn color_fixed_dim(&self, theme: &(impl ColorScheme + ?Sized)) -> Color {
        match self {
            Accent::Primary => theme.primary_fixed_dim(),
            Accent::Secondary => theme.secondary_fixed_dim(),
            Accent::Tertiary => theme.tertiary_fixed_dim(),
        }
    }

    /// Returns the variant color used on top of fixed accent containers.
    pub fn on_color_fixed_variant(&self, theme: &(impl ColorScheme + ?Sized)) -> Color {
        match self {
            Accent::Primary => theme.on_primary_fixed_variant(),
            Accent::Secondary => theme.on_secondary_fixed_variant(),
            Accent::Tertiary => theme.on_tertiary_fixed_variant(),
        }
    }
}

/// Provides Material Design 3 semantic color roles.
pub trait ColorScheme {
    /// Primary accent color, used for the highest-emphasis actions.
    fn primary(&self) -> Color;
    /// Color used on top of the primary accent color.
    fn on_primary(&self) -> Color;
    /// Lower-emphasis container color for primary accents.
    fn primary_container(&self) -> Color;
    /// Color used on top of the primary container color.
    fn on_primary_container(&self) -> Color;
    /// Primary color that stays the same in light and dark modes.
    fn primary_fixed(&self) -> Color;
    /// Color used on top of the fixed primary color.
    fn on_primary_fixed(&self) -> Color;
    /// Dimmer variant of the fixed primary color for dark surfaces.
    fn primary_fixed_dim(&self) -> Color;
    /// Variant color used on top of fixed primary containers.
    fn on_primary_fixed_variant(&self) -> Color;
    /// Primary color for use on inverse surfaces.
    fn inverse_primary(&self) -> Color;

    /// Secondary accent color, used for supporting actions.
    fn secondary(&self) -> Color;
    /// Color used on top of the secondary accent color.
    fn on_secondary(&self) -> Color;
    /// Lower-emphasis container color for secondary accents.
    fn secondary_container(&self) -> Color;
    /// Color used on top of the secondary container color.
    fn on_secondary_container(&self) -> Color;
    /// Secondary color that stays the same in light and dark modes.
    fn secondary_fixed(&self) -> Color;
    /// Color used on top of the fixed secondary color.
    fn on_secondary_fixed(&self) -> Color;
    /// Dimmer variant of the fixed secondary color for dark surfaces.
    fn secondary_fixed_dim(&self) -> Color;
    /// Variant color used on top of fixed secondary containers.
    fn on_secondary_fixed_variant(&self) -> Color;

    /// Tertiary accent color, used for contrasting accents.
    fn tertiary(&self) -> Color;
    /// Color used on top of the tertiary accent color.
    fn on_tertiary(&self) -> Color;
    /// Lower-emphasis container color for tertiary accents.
    fn tertiary_container(&self) -> Color;
    /// Color used on top of the tertiary container color.
    fn on_tertiary_container(&self) -> Color;
    /// Tertiary color that stays the same in light and dark modes.
    fn tertiary_fixed(&self) -> Color;
    /// Color used on top of the fixed tertiary color.
    fn on_tertiary_fixed(&self) -> Color;
    /// Dimmer variant of the fixed tertiary color for dark surfaces.
    fn tertiary_fixed_dim(&self) -> Color;
    /// Variant color used on top of fixed tertiary containers.
    fn on_tertiary_fixed_variant(&self) -> Color;

    /// Color indicating an error or destructive action.
    fn error(&self) -> Color;
    /// Color used on top of the error color.
    fn on_error(&self) -> Color;
    /// Container color for error messages and states.
    fn error_container(&self) -> Color;
    /// Color used on top of the error container color.
    fn on_error_container(&self) -> Color;

    /// Default background color for surfaces.
    fn surface(&self) -> Color;
    /// Color used on top of the surface color.
    fn on_surface(&self) -> Color;
    /// Subtle variant of the surface color.
    fn surface_variant(&self) -> Color;
    /// Color used on top of the surface variant color.
    fn on_surface_variant(&self) -> Color;
    /// Highest-emphasis surface container color.
    fn surface_container_highest(&self) -> Color;
    /// High-emphasis surface container color.
    fn surface_container_high(&self) -> Color;
    /// Default surface container color.
    fn surface_container(&self) -> Color;
    /// Low-emphasis surface container color.
    fn surface_container_low(&self) -> Color;
    /// Lowest-emphasis surface container color.
    fn surface_container_lowest(&self) -> Color;
    /// Surface color for use on inverse surfaces.
    fn inverse_surface(&self) -> Color;
    /// Color used on top of the inverse surface color.
    fn inverse_on_surface(&self) -> Color;

    /// Background color behind surfaces.
    fn background(&self) -> Color;
    /// Color used on top of the background color.
    fn on_background(&self) -> Color;
    /// Bright surface color for high-contrast areas.
    fn surface_bright(&self) -> Color;
    /// Dimmed surface color for low-contrast areas.
    fn surface_dim(&self) -> Color;
    /// Color used for modal scrims.
    fn scrim(&self) -> Color;
    /// Color used for shadows.
    fn shadow(&self) -> Color;
    /// Color for outlines and borders.
    fn outline(&self) -> Color;
    /// Subtle color for decorative outlines and dividers.
    fn outline_variant(&self) -> Color;
}

/// Concrete color values for a Material theme in one mode.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    /// Primary accent color, used for the highest-emphasis actions.
    pub primary: Color,
    /// Color used on top of the primary accent color.
    pub on_primary: Color,
    /// Lower-emphasis container color for primary accents.
    pub primary_container: Color,
    /// Color used on top of the primary container color.
    pub on_primary_container: Color,
    /// Primary color that stays the same in light and dark modes.
    pub primary_fixed: Color,
    /// Color used on top of the fixed primary color.
    pub on_primary_fixed: Color,
    /// Dimmer variant of the fixed primary color for dark surfaces.
    pub primary_fixed_dim: Color,
    /// Variant color used on top of fixed primary containers.
    pub on_primary_fixed_variant: Color,
    /// Primary color for use on inverse surfaces.
    pub inverse_primary: Color,

    /// Secondary accent color, used for supporting actions.
    pub secondary: Color,
    /// Color used on top of the secondary accent color.
    pub on_secondary: Color,
    /// Lower-emphasis container color for secondary accents.
    pub secondary_container: Color,
    /// Color used on top of the secondary container color.
    pub on_secondary_container: Color,
    /// Secondary color that stays the same in light and dark modes.
    pub secondary_fixed: Color,
    /// Color used on top of the fixed secondary color.
    pub on_secondary_fixed: Color,
    /// Dimmer variant of the fixed secondary color for dark surfaces.
    pub secondary_fixed_dim: Color,
    /// Variant color used on top of fixed secondary containers.
    pub on_secondary_fixed_variant: Color,

    /// Tertiary accent color, used for contrasting accents.
    pub tertiary: Color,
    /// Color used on top of the tertiary accent color.
    pub on_tertiary: Color,
    /// Lower-emphasis container color for tertiary accents.
    pub tertiary_container: Color,
    /// Color used on top of the tertiary container color.
    pub on_tertiary_container: Color,
    /// Tertiary color that stays the same in light and dark modes.
    pub tertiary_fixed: Color,
    /// Color used on top of the fixed tertiary color.
    pub on_tertiary_fixed: Color,
    /// Dimmer variant of the fixed tertiary color for dark surfaces.
    pub tertiary_fixed_dim: Color,
    /// Variant color used on top of fixed tertiary containers.
    pub on_tertiary_fixed_variant: Color,

    /// Color indicating an error or destructive action.
    pub error: Color,
    /// Color used on top of the error color.
    pub on_error: Color,
    /// Container color for error messages and states.
    pub error_container: Color,
    /// Color used on top of the error container color.
    pub on_error_container: Color,

    /// Default background color for surfaces.
    pub surface: Color,
    /// Color used on top of the surface color.
    pub on_surface: Color,
    /// Subtle variant of the surface color.
    pub surface_variant: Color,
    /// Color used on top of the surface variant color.
    pub on_surface_variant: Color,
    /// Highest-emphasis surface container color.
    pub surface_container_highest: Color,
    /// High-emphasis surface container color.
    pub surface_container_high: Color,
    /// Default surface container color.
    pub surface_container: Color,
    /// Low-emphasis surface container color.
    pub surface_container_low: Color,
    /// Lowest-emphasis surface container color.
    pub surface_container_lowest: Color,
    /// Surface color for use on inverse surfaces.
    pub inverse_surface: Color,
    /// Color used on top of the inverse surface color.
    pub inverse_on_surface: Color,
    /// Background color behind surfaces.
    pub background: Color,
    /// Color used on top of the background color.
    pub on_background: Color,
    /// Bright surface color for high-contrast areas.
    pub surface_bright: Color,
    /// Dimmed surface color for low-contrast areas.
    pub surface_dim: Color,
    /// Color used for modal scrims.
    pub scrim: Color,
    /// Color used for shadows.
    pub shadow: Color,

    /// Color for outlines and borders.
    pub outline: Color,
    /// Subtle color for decorative outlines and dividers.
    pub outline_variant: Color,
}

impl Palette {
    /// Returns the default Material dark color palette.
    pub const fn default_dark() -> Self {
        Self {
            primary: color!(0xD0BCFF),
            on_primary: color!(0x381E72),
            primary_container: color!(0x4F378B),
            on_primary_container: color!(0xEADDFF),
            primary_fixed: color!(0xEADDFF),
            on_primary_fixed: color!(0x21005D),
            primary_fixed_dim: color!(0xD0BCFF),
            on_primary_fixed_variant: color!(0x4F378B),
            inverse_primary: color!(0x6750A4),

            secondary: color!(0xCCC2DC),
            on_secondary: color!(0x332D41),
            secondary_container: color!(0x4A4458),
            on_secondary_container: color!(0xE8DEF8),
            secondary_fixed: color!(0xE8DEF8),
            on_secondary_fixed: color!(0x1D192B),
            secondary_fixed_dim: color!(0xCCC2DC),
            on_secondary_fixed_variant: color!(0x4A4458),

            tertiary: color!(0xEFB8C8),
            on_tertiary: color!(0x492532),
            tertiary_container: color!(0x633B48),
            on_tertiary_container: color!(0xFFD8E4),
            tertiary_fixed: color!(0xFFD8E4),
            on_tertiary_fixed: color!(0x31111D),
            tertiary_fixed_dim: color!(0xEFB8C8),
            on_tertiary_fixed_variant: color!(0x633B48),

            error: color!(0xF2B8B5),
            on_error: color!(0x601410),
            error_container: color!(0x8C1D18),
            on_error_container: color!(0xF9DEDC),

            surface: color!(0x141218),
            on_surface: color!(0xE6E0E9),
            surface_variant: color!(0x49454F),
            on_surface_variant: color!(0xCAC4D0),
            surface_container_highest: color!(0x36343B),
            surface_container_high: color!(0x2B2930),
            surface_container: color!(0x211F26),
            surface_container_low: color!(0x1D1B20),
            surface_container_lowest: color!(0x0F0D13),
            inverse_surface: color!(0xE6E0E9),
            inverse_on_surface: color!(0x322F35),
            background: color!(0x141218),
            on_background: color!(0xE6E0E9),
            surface_bright: color!(0x3B383E),
            surface_dim: color!(0x141218),
            scrim: color!(0x000000),
            shadow: color!(0x000000),

            outline: color!(0x938F99),
            outline_variant: color!(0x49454F),
        }
    }

    /// Returns the default Material light color palette.
    pub const fn default_light() -> Self {
        Self {
            primary: color!(0x6750A4),
            on_primary: color!(0xFFFFFF),
            primary_container: color!(0xEADDFF),
            on_primary_container: color!(0x4F378B),
            primary_fixed: color!(0xEADDFF),
            on_primary_fixed: color!(0x21005D),
            primary_fixed_dim: color!(0xD0BCFF),
            on_primary_fixed_variant: color!(0x4F378B),
            inverse_primary: color!(0xD0BCFF),

            secondary: color!(0x625B71),
            on_secondary: color!(0xFFFFFF),
            secondary_container: color!(0xE8DEF8),
            on_secondary_container: color!(0x4A4458),
            secondary_fixed: color!(0xE8DEF8),
            on_secondary_fixed: color!(0x1D192B),
            secondary_fixed_dim: color!(0xCCC2DC),
            on_secondary_fixed_variant: color!(0x4A4458),

            tertiary: color!(0x7D5260),
            on_tertiary: color!(0xFFFFFF),
            tertiary_container: color!(0xFFD8E4),
            on_tertiary_container: color!(0x633B48),
            tertiary_fixed: color!(0xFFD8E4),
            on_tertiary_fixed: color!(0x31111D),
            tertiary_fixed_dim: color!(0xEFB8C8),
            on_tertiary_fixed_variant: color!(0x633B48),

            error: color!(0xB3261E),
            on_error: color!(0xFFFFFF),
            error_container: color!(0xF9DEDC),
            on_error_container: color!(0x8C1D18),

            surface: color!(0xFEF7FF),
            on_surface: color!(0x1D1B20),
            surface_variant: color!(0xE7E0EC),
            on_surface_variant: color!(0x49454F),
            surface_container_highest: color!(0xE6E0E9),
            surface_container_high: color!(0xECE6F0),
            surface_container: color!(0xF3EDF7),
            surface_container_low: color!(0xF7F2FA),
            surface_container_lowest: color!(0xFFFFFF),
            inverse_surface: color!(0x322F35),
            inverse_on_surface: color!(0xF5EFF7),
            background: color!(0xFEF7FF),
            on_background: color!(0x1D1B20),
            surface_bright: color!(0xFEF7FF),
            surface_dim: color!(0xDED8E1),
            scrim: color!(0x000000),
            shadow: color!(0x000000),

            outline: color!(0x79747E),
            outline_variant: color!(0xCAC4D0),
        }
    }
}

macro_rules! impl_color_scheme {
    ($($name:ident),* $(,)?) => {
        impl ColorScheme for Palette {
            $(fn $name(&self) -> Color {
                self.$name
            })*
        }

        impl ColorScheme for Theme {
            $(fn $name(&self) -> Color {
                self.current().$name
            })*
        }
    };
}

impl_color_scheme! {
    primary,
    on_primary,
    primary_container,
    on_primary_container,
    primary_fixed,
    on_primary_fixed,
    primary_fixed_dim,
    on_primary_fixed_variant,
    inverse_primary,
    secondary,
    on_secondary,
    secondary_container,
    on_secondary_container,
    secondary_fixed,
    on_secondary_fixed,
    secondary_fixed_dim,
    on_secondary_fixed_variant,
    tertiary,
    on_tertiary,
    tertiary_container,
    on_tertiary_container,
    tertiary_fixed,
    on_tertiary_fixed,
    tertiary_fixed_dim,
    on_tertiary_fixed_variant,
    error,
    on_error,
    error_container,
    on_error_container,
    surface,
    on_surface,
    surface_variant,
    on_surface_variant,
    surface_container_highest,
    surface_container_high,
    surface_container,
    surface_container_low,
    surface_container_lowest,
    inverse_surface,
    inverse_on_surface,
    background,
    on_background,
    surface_bright,
    surface_dim,
    scrim,
    shadow,
    outline,
    outline_variant,
}

/// Theme mode preference.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mode {
    /// Follow the system preference.
    #[default]
    System,
    /// Always use the light palette.
    Light,
    /// Always use the dark palette.
    Dark,
}

impl Mode {
    /// Returns `true` when the mode follows the system preference.
    pub fn is_system(self) -> bool {
        matches!(self, Self::System)
    }

    /// Resolves this preference against the current system mode.
    pub fn resolve(self, system: Mode) -> Mode {
        match (self, system) {
            (Mode::System, Mode::Dark) => Mode::Dark,
            (Mode::System, Mode::Light | Mode::System) => Mode::Light,
            (mode, _) => mode,
        }
    }
}

impl From<iced_widget::core::theme::Mode> for Mode {
    fn from(value: iced_widget::core::theme::Mode) -> Self {
        match value {
            iced_widget::core::theme::Mode::None => Self::System,
            iced_widget::core::theme::Mode::Light => Self::Light,
            iced_widget::core::theme::Mode::Dark => Self::Dark,
        }
    }
}

/// Complete Material theme with palettes for both light and dark modes.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    /// Palette used when the resolved mode is dark.
    pub dark: Palette,
    /// Palette used when the resolved mode is light.
    pub light: Palette,
    /// Selected mode preference.
    pub mode: Mode,
    /// Current system mode, used when `mode` is [`Mode::System`].
    pub system_mode: Mode,
}

impl Theme {
    /// Returns the palette for the resolved mode.
    pub fn current(&self) -> &Palette {
        match self.resolved_mode() {
            Mode::Light | Mode::System => &self.light,
            Mode::Dark => &self.dark,
        }
    }

    /// Returns the mode after applying the system preference.
    pub fn resolved_mode(&self) -> Mode {
        self.mode.resolve(self.system_mode)
    }

    /// Creates a theme with the default palettes for the given mode preference.
    pub fn default(mode: Mode) -> Self {
        Self {
            dark: Palette::default_dark(),
            light: Palette::default_light(),
            mode,
            system_mode: Mode::Light,
        }
    }
}

impl iced_widget::scrollable::Catalog for Theme {
    type Class<'a> = iced_widget::scrollable::StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(|_theme, _status| iced_widget::scrollable::Style {
            container: iced_widget::container::Style::default(),
            vertical_rail: iced_widget::scrollable::Rail {
                background: None,
                border: iced_widget::core::Border::default(),
                scroller: iced_widget::scrollable::Scroller {
                    background: iced_widget::core::Background::Color(
                        iced_widget::core::Color::TRANSPARENT,
                    ),
                    border: iced_widget::core::Border::default(),
                },
            },
            horizontal_rail: iced_widget::scrollable::Rail {
                background: None,
                border: iced_widget::core::Border::default(),
                scroller: iced_widget::scrollable::Scroller {
                    background: iced_widget::core::Background::Color(
                        iced_widget::core::Color::TRANSPARENT,
                    ),
                    border: iced_widget::core::Border::default(),
                },
            },
            gap: None,
            auto_scroll: iced_widget::scrollable::AutoScroll {
                background: iced_widget::core::Background::Color(
                    iced_widget::core::Color::TRANSPARENT,
                ),
                border: iced_widget::core::Border::default(),
                shadow: iced_widget::core::Shadow::default(),
                icon: iced_widget::core::Color::TRANSPARENT,
            },
        })
    }

    fn style(
        &self,
        class: &Self::Class<'_>,
        status: iced_widget::scrollable::Status,
    ) -> iced_widget::scrollable::Style {
        class(self, status)
    }
}
