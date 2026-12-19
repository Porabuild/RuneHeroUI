//! Separator — HeroUI v3 horizontal or vertical divider rule (`role="separator"`).
//!
//! `variant` pairs with the surrounding [`Surface`](crate::components::display::Surface)
//! prominence so hairlines remain distinct on secondary and tertiary containers.

use crate::core::Orientation;
use rune::{El, el};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

/// Visual prominence of a [`Separator`], pairing with surface levels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SeparatorVariant {
    /// `--separator` (the default).
    #[default]
    Default,
    /// `theme.colors.separator_secondary()`.
    Secondary,
    /// `theme.colors.separator_tertiary()`.
    Tertiary,
}

impl SeparatorVariant {
    /// Every separator variant, in declaration order.
    pub const ALL: [SeparatorVariant; 3] = [
        SeparatorVariant::Default,
        SeparatorVariant::Secondary,
        SeparatorVariant::Tertiary,
    ];

    /// A human-readable label for this variant.
    pub fn label(self) -> &'static str {
        match self {
            SeparatorVariant::Default => "Default",
            SeparatorVariant::Secondary => "Secondary",
            SeparatorVariant::Tertiary => "Tertiary",
        }
    }
}

/// HeroUI v3 separator rule exposing `role="separator"` and `aria-orientation`.
pub struct Separator {
    key: Option<String>,
    orientation: Orientation,
    variant: SeparatorVariant,
    thickness: Option<f32>,
    inset_x: f32,
    inset_y: f32,
    decorative: bool,
}

impl Separator {
    /// Creates a horizontal separator with [`SeparatorVariant::Default`].
    pub fn new() -> Self {
        Self {
            key: None,
            orientation: Orientation::Horizontal,
            variant: SeparatorVariant::Default,
            thickness: None,
            inset_x: 0.0,
            inset_y: 0.0,
            decorative: false,
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the separator orientation (`Horizontal` or `Vertical`).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the separator prominence variant.
    pub fn variant(mut self, variant: SeparatorVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Overrides line thickness in logical points (defaults to `theme.layout.border_width`).
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(if thickness.is_finite() && thickness > 0.0 {
            thickness
        } else {
            1.0
        });
        self
    }

    /// Sets horizontal margin (`mx`) in logical points.
    pub fn mx(mut self, margin: f32) -> Self {
        self.inset_x = if margin.is_finite() { margin } else { 0.0 };
        self
    }

    /// Sets vertical margin (`my`) in logical points.
    pub fn my(mut self, margin: f32) -> Self {
        self.inset_y = if margin.is_finite() { margin } else { 0.0 };
        self
    }

    /// Marks the rule decorative (`a11y_hidden`) rather than semantic.
    pub fn decorative(mut self, decorative: bool) -> Self {
        self.decorative = decorative;
        self
    }

    /// Builds the separator element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let color = match self.variant {
            SeparatorVariant::Default => theme.colors.separator,
            SeparatorVariant::Secondary => theme.colors.separator_secondary(),
            SeparatorVariant::Tertiary => theme.colors.separator_tertiary(),
        };
        let weight = self.thickness.unwrap_or(theme.layout.border_width).max(0.5);
        let radius = weight * 0.5;

        let mut rule = el()
            .fill(color)
            .radius(radius)
            .mx(self.inset_x)
            .my(self.inset_y);
        rule = match self.orientation {
            Orientation::Horizontal => rule.w_full().h(weight),
            Orientation::Vertical => rule.h_full().min_h(8.0).w(weight),
        };
        if let Some(key) = self.key {
            rule = rule.key(key);
        }
        if self.decorative {
            rule = rule.a11y_hidden();
        } else {
            let aria_orientation = match self.orientation {
                Orientation::Horizontal => rune::Orientation::Horizontal,
                Orientation::Vertical => rune::Orientation::Vertical,
            };
            rule = rule.role("separator").orientation(aria_orientation);
        }
        rule
    }
}

impl Default for Separator {
    fn default() -> Self {
        Self::new()
    }
}
