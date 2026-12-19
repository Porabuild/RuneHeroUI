//! HeroUI v3 `ColorSwatch` previewing a single [`PickerColor`] with an alpha
//! checkerboard underneath translucent fills.

use crate::components::common::{disabled_opacity, hero_tokens, nonblank};
use crate::core::SizeXl;
use rune::{El, el};
use rune_kit::Kit;

use super::{PickerColor, color_surface_edge, transparency_checker};

/// Geometric shape of a [`ColorSwatch`] or [`crate::components::colors::ColorSwatchPicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorSwatchShape {
    /// Circular swatch (default).
    #[default]
    Circle,
    /// Rounded-square swatch (`radius-md`).
    Square,
}

impl ColorSwatchShape {
    /// Both swatch shapes, in display order.
    pub const ALL: [ColorSwatchShape; 2] = [ColorSwatchShape::Circle, ColorSwatchShape::Square];

    /// Human-readable name for this shape.
    pub fn label(self) -> &'static str {
        match self {
            ColorSwatchShape::Circle => "Circle",
            ColorSwatchShape::Square => "Square",
        }
    }
}

/// Previews a single [`PickerColor`], drawing a clipped checkerboard behind
/// translucent colors.
///
/// Uses [`SizeXl`] (`16 / 24 / 32 / 36 / 40` pt) matching HeroUI v3's swatch
/// scale. When [`Self::key`] is provided, the swatch exposes `role="img"` with
/// its resolved color name; otherwise it is decorative (`a11y_hidden`).
pub struct ColorSwatch {
    color: PickerColor,
    size: SizeXl,
    shape: ColorSwatchShape,
    color_name: Option<String>,
    aria_label: Option<String>,
    is_disabled: bool,
    key: Option<String>,
}

impl ColorSwatch {
    /// Creates a circular [`SizeXl::Md`] (`32` pt) swatch displaying `color`.
    pub fn new(color: PickerColor) -> Self {
        Self {
            color,
            size: SizeXl::Md,
            shape: ColorSwatchShape::Circle,
            color_name: None,
            aria_label: None,
            is_disabled: false,
            key: None,
        }
    }

    /// Sets an element key and exposes `role="img"` with the color's accessible name.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Replaces the displayed color value.
    pub fn color(mut self, color: PickerColor) -> Self {
        self.color = color;
        self
    }

    /// Sets the swatch edge scale (`Xs = 16`, `Sm = 24`, `Md = 32`, `Lg = 36`, `Xl = 40`).
    pub fn size(mut self, size: SizeXl) -> Self {
        self.size = size;
        self
    }

    /// Sets the swatch geometry ([`ColorSwatchShape::Circle`] or [`ColorSwatchShape::Square`]).
    pub fn shape(mut self, shape: ColorSwatchShape) -> Self {
        self.shape = shape;
        self
    }

    /// Overrides the generated color name exposed to assistive technology.
    pub fn color_name(mut self, name: impl Into<String>) -> Self {
        self.color_name = nonblank(name);
        self
    }

    /// Appends a purpose label after the color name (for example `"Primary brand color"`).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = nonblank(label);
        self
    }

    /// Dims the swatch to match a disabled parent item.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Computes the accessible label (`"{color}"` or `"{color}, {aria_label}"`).
    pub fn accessible_name(&self) -> String {
        let base = self.color_name.clone().unwrap_or_else(|| {
            if self.color.alpha <= 0.0 {
                "Transparent".to_owned()
            } else {
                self.color.to_hex()
            }
        });
        match &self.aria_label {
            Some(purpose) => format!("{base}, {purpose}"),
            None => base,
        }
    }

    /// Builds the swatch element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let edge = self.size.swatch_px();
        let radius = match self.shape {
            ColorSwatchShape::Circle => edge * 0.5,
            ColorSwatchShape::Square => theme.layout.radius_md(),
        };
        let fill = self.color.to_rune_color();
        let translucent = fill.a < 1.0;

        let mut layers = el().size(edge, edge).clip_rounded(radius);
        if translucent {
            let cell = match self.size {
                SizeXl::Xs => 4.0,
                SizeXl::Sm => 6.0,
                SizeXl::Md | SizeXl::Lg | SizeXl::Xl => 8.0,
            };
            layers =
                layers.child(transparency_checker(edge, edge, cell, radius).absolute(0.0, 0.0));
        }
        layers = layers
            .child(
                el().size(edge, edge)
                    .absolute(0.0, 0.0)
                    .radius(radius)
                    .fill(fill)
                    .a11y_hidden(),
            )
            .child(
                el().size(edge, edge)
                    .absolute(0.0, 0.0)
                    .radius(radius)
                    .border(1.0, color_surface_edge(theme.is_dark()))
                    .a11y_hidden(),
            );

        let name = self.accessible_name();
        let mut out = match self.key {
            Some(key) => layers.key(key).role("img").label(name),
            None => layers.a11y_hidden(),
        };
        if self.is_disabled {
            out = disabled_opacity(k, out, true);
        }
        out
    }
}
