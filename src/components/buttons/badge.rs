//! HeroUI v3 `Badge` and `BadgeAnchor` for status dots and count overlays.

use crate::core::{Color, Size};
use crate::theme::ThemeColors;
use rune::{Color as Rgba, El, Shadow, TextStyle, el, row, text};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

use super::apply_opt_key;

/// Corner where a [`Badge`] is anchored relative to its [`BadgeAnchor`] child.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgePlacement {
    /// Top-left corner of the anchor child.
    TopLeft,
    /// Top-right corner of the anchor child.
    #[default]
    TopRight,
    /// Bottom-left corner of the anchor child.
    BottomLeft,
    /// Bottom-right corner of the anchor child.
    BottomRight,
}

/// Visual style of a [`Badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeVariant {
    /// Filled with the semantic role color.
    #[default]
    Primary,
    /// Filled with `default` and colored label text.
    Secondary,
    /// Filled with `--{role}-soft` and soft foreground text.
    Soft,
}

impl BadgeVariant {
    /// Every badge variant in declaration order.
    pub const ALL: [BadgeVariant; 3] = [
        BadgeVariant::Primary,
        BadgeVariant::Secondary,
        BadgeVariant::Soft,
    ];

    /// Human-readable label for this variant.
    pub const fn label(self) -> &'static str {
        match self {
            BadgeVariant::Primary => "Primary",
            BadgeVariant::Secondary => "Secondary",
            BadgeVariant::Soft => "Soft",
        }
    }
}

/// Compact count, status label, or dot indicator, usable standalone or anchored
/// over another element inside [`BadgeAnchor`].
pub struct Badge {
    label: String,
    key: Option<String>,
    variant: BadgeVariant,
    color: Color,
    size: Size,
    placement: BadgePlacement,
    is_dot: bool,
    count: Option<usize>,
    max: Option<usize>,
}

impl Default for Badge {
    fn default() -> Self {
        Self::new("")
    }
}

impl Badge {
    /// Creates a primary neutral medium badge displaying `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            key: None,
            variant: BadgeVariant::Primary,
            color: Color::Default,
            size: Size::Md,
            placement: BadgePlacement::TopRight,
            is_dot: false,
            count: None,
            max: None,
        }
    }

    /// Creates a dot-only badge with no text label.
    pub fn dot() -> Self {
        Self::new("").is_dot(true)
    }

    /// Creates a numeric badge displaying `value` (optionally capped via [`Self::max`]).
    pub fn count(value: usize) -> Self {
        let mut badge = Self::new(value.to_string());
        badge.count = Some(value);
        badge
    }

    /// Sets the element key attached to the badge root.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the visual [`BadgeVariant`].
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the semantic [`Color`] role.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the badge [`Size`] (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the preferred anchor corner when rendered inside [`BadgeAnchor`].
    pub fn placement(mut self, placement: BadgePlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Switches the badge between a dot indicator and a labeled pill.
    pub fn is_dot(mut self, is_dot: bool) -> Self {
        self.is_dot = is_dot;
        self
    }

    /// Caps numeric badges created via [`Self::count`] at `limit` (rendering `"{limit}+"`).
    pub fn max(mut self, limit: usize) -> Self {
        self.max = Some(limit);
        self
    }

    fn resolved_label(&self) -> String {
        if let (Some(value), Some(limit)) = (self.count, self.max)
            && value > limit
        {
            return format!("{limit}+");
        }
        self.label.clone()
    }

    fn dimensions(&self) -> (f32, f32, f32, f32) {
        if self.is_dot {
            let dot = match self.size {
                Size::Sm => 8.0,
                Size::Md => 10.0,
                Size::Lg => 12.0,
            };
            (dot, dot, 0.0, 0.0)
        } else {
            match self.size {
                Size::Sm => (16.0, 16.0, 3.0, 10.0),
                Size::Md => (20.0, 20.0, 6.0, 12.0),
                Size::Lg => (24.0, 24.0, 8.0, 13.0),
            }
        }
    }

    fn build_el(&self, k: &Kit, cutout_ring: bool, cutout_color: Option<Rgba>) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let (bg, fg) = resolve_badge_colors(&theme.colors, self.variant, self.color);
        let (height, min_w, pad_x, font_size) = self.dimensions();

        let mut badge = if self.is_dot {
            el().size(height, height).radius(999.0).fill(bg)
        } else {
            let label = self.resolved_label();
            let font = TextStyle::new(font_size, 500.0).lh(height);
            row()
                .min_w(min_w)
                .h(height)
                .px(pad_x)
                .center()
                .radius(999.0)
                .fill(bg)
                .child(text(label).font(font).color(fg))
        };

        if cutout_ring {
            badge = badge.box_shadow(Shadow {
                spread: 1.0,
                color: cutout_color.unwrap_or(theme.colors.surface.background),
                ..Shadow::default()
            });
        }

        apply_opt_key(badge, self.key.clone())
    }

    /// Builds a standalone badge element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        self.build_el(k, false, None)
    }
}

/// Positioning wrapper that overlays one or more [`Badge`]s on the corners of `child`.
pub struct BadgeAnchor {
    key: Option<String>,
    child: El,
    badges: Vec<Badge>,
    placement: Option<BadgePlacement>,
    cutout_color: Option<Rgba>,
}

impl BadgeAnchor {
    /// Creates an anchor hugging `child`.
    pub fn new(child: El) -> Self {
        Self {
            key: None,
            child,
            badges: Vec::new(),
            placement: None,
            cutout_color: None,
        }
    }

    /// Sets the element key attached to the anchor wrapper.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Overrides placement for every badge attached to this anchor.
    pub fn placement(mut self, placement: BadgePlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Overrides the cutout seam ring color painted around anchored badges.
    ///
    /// Defaults to `theme.colors.surface.background` so badges sit cleanly on cards
    /// and surfaces; pass `theme.colors.background` when anchoring directly on the page.
    pub fn cutout_color(mut self, color: Rgba) -> Self {
        self.cutout_color = Some(color);
        self
    }

    /// Attaches a [`Badge`] overlay anchored over `child`.
    pub fn badge(mut self, badge: Badge) -> Self {
        self.badges.push(badge);
        self
    }

    /// Builds the anchor container with positioned badge overlays.
    pub fn build(self, k: &Kit) -> El {
        let mut root = row().child(self.child);
        for badge in self.badges {
            let placement = self.placement.unwrap_or(badge.placement);
            let (height, _, _, _) = badge.dimensions();
            let offset_y = height * 0.25;
            let offset_x = offset_y;
            let built = badge.build_el(k, true, self.cutout_color);
            let placed = match placement {
                BadgePlacement::TopRight => built.pin(None, Some(-offset_y), Some(-offset_x), None),
                BadgePlacement::TopLeft => built.pin(Some(-offset_x), Some(-offset_y), None, None),
                BadgePlacement::BottomRight => {
                    built.pin(None, None, Some(-offset_x), Some(-offset_y))
                }
                BadgePlacement::BottomLeft => {
                    built.pin(Some(-offset_x), None, None, Some(-offset_y))
                }
            };
            root = root.child(placed);
        }
        apply_opt_key(root, self.key)
    }
}

fn resolve_badge_colors(colors: &ThemeColors, variant: BadgeVariant, color: Color) -> (Rgba, Rgba) {
    let role = colors.role(color);
    let soft_fg = if color == Color::Default {
        colors.default.foreground
    } else {
        role.soft_foreground(colors.foreground)
    };
    match variant {
        BadgeVariant::Primary => (role.color, role.foreground),
        BadgeVariant::Secondary => (colors.default.color, soft_fg),
        BadgeVariant::Soft => (
            rune::theme::for_blend(role.soft(), colors.surface.background),
            soft_fg,
        ),
    }
}
