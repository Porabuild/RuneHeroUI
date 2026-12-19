//! Typography — HeroUI v3 semantic headings, body copy, and inline code pill.
//!
//! Matches `@heroui/typography` v3.2.7 metrics:
//! - `H1`..`H6`: `36/40`, `30/36`, `24/32`, `20/28`, `18/28`, `16/24` semibold with tight tracking.
//! - [`Text`]: `Base` (`16/28`), `Sm` (`14/24`), `Xs` (`12/20`).
//! - [`Code`]: monospace `14/20` chip with `bg-default` and `radius_md`.

use crate::core::Color;
use rune::{Align, El, TextStyle, row, text};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank, soft_fg_for_role};

/// Heading level (`h1` through `h6`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HeadingLevel {
    /// Level-1 heading (`36 / 40`).
    H1,
    /// Level-2 heading (`30 / 36`).
    H2,
    /// Level-3 heading (`24 / 32`).
    #[default]
    H3,
    /// Level-4 heading (`20 / 28`).
    H4,
    /// Level-5 heading (`18 / 28`).
    H5,
    /// Level-6 heading (`16 / 24`).
    H6,
}

impl HeadingLevel {
    /// Every heading level, in order from `H1` to `H6`.
    pub const ALL: [HeadingLevel; 6] = [
        HeadingLevel::H1,
        HeadingLevel::H2,
        HeadingLevel::H3,
        HeadingLevel::H4,
        HeadingLevel::H5,
        HeadingLevel::H6,
    ];

    /// Numeric heading level (`1..=6`), exposed to assistive technology via `El::level`.
    pub const fn as_u8(self) -> u8 {
        match self {
            HeadingLevel::H1 => 1,
            HeadingLevel::H2 => 2,
            HeadingLevel::H3 => 3,
            HeadingLevel::H4 => 4,
            HeadingLevel::H5 => 5,
            HeadingLevel::H6 => 6,
        }
    }

    /// Maps a numeric heading level (`1..=6`), clamping outside values to `H1` or `H6`.
    pub const fn from_u8(level: u8) -> Self {
        match level {
            0 | 1 => HeadingLevel::H1,
            2 => HeadingLevel::H2,
            3 => HeadingLevel::H3,
            4 => HeadingLevel::H4,
            5 => HeadingLevel::H5,
            _ => HeadingLevel::H6,
        }
    }

    /// `(font_size, line_height)` in logical points.
    pub const fn metrics(self) -> (f32, f32) {
        match self {
            HeadingLevel::H1 => (36.0, 40.0),
            HeadingLevel::H2 => (30.0, 36.0),
            HeadingLevel::H3 => (24.0, 32.0),
            HeadingLevel::H4 => (20.0, 28.0),
            HeadingLevel::H5 => (18.0, 28.0),
            HeadingLevel::H6 => (16.0, 24.0),
        }
    }
}

/// Body text scale for [`Text`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextSize {
    /// Body size (`16 / 28`, the default).
    #[default]
    Base,
    /// Small body size (`14 / 24`).
    Sm,
    /// Extra-small body size (`12 / 20`).
    Xs,
}

impl TextSize {
    /// Every text size step, largest first.
    pub const ALL: [TextSize; 3] = [TextSize::Base, TextSize::Sm, TextSize::Xs];

    /// `(font_size, line_height)` in logical points.
    pub const fn metrics(self) -> (f32, f32) {
        match self {
            TextSize::Base => (16.0, 28.0),
            TextSize::Sm => (14.0, 24.0),
            TextSize::Xs => (12.0, 20.0),
        }
    }
}

/// Text alignment for [`Heading`] and [`Text`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextAlign {
    /// Start-aligned (left in LTR).
    #[default]
    Start,
    /// Horizontally centered.
    Center,
    /// End-aligned (right in LTR).
    End,
    /// Justified (falls back to [`Align::Start`] in Rune).
    Justify,
}

impl TextAlign {
    fn to_rune(self) -> Align {
        match self {
            TextAlign::Start | TextAlign::Justify => Align::Start,
            TextAlign::Center => Align::Center,
            TextAlign::End => Align::End,
        }
    }
}

/// Semantic text ink tone for [`Heading`] and [`Text`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextColor {
    /// Primary page foreground (`theme.colors.foreground`).
    #[default]
    Default,
    /// Secondary muted foreground (`theme.colors.muted`).
    Muted,
    /// Soft foreground ink derived from a semantic HeroUI [`Color`] role.
    Role(Color),
}

/// Font weight override for [`Heading`] and [`Text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextWeight {
    /// Regular weight (`400`).
    Normal,
    /// Medium weight (`500`).
    Medium,
    /// Semibold weight (`600`).
    Semibold,
    /// Bold weight (`700`).
    Bold,
}

impl TextWeight {
    /// Numeric OpenType weight value.
    pub const fn value(self) -> f32 {
        match self {
            TextWeight::Normal => 400.0,
            TextWeight::Medium => 500.0,
            TextWeight::Semibold => 600.0,
            TextWeight::Bold => 700.0,
        }
    }
}

fn resolve_text_color(theme: &crate::theme::Theme, tone: TextColor) -> rune::Color {
    match tone {
        TextColor::Default => theme.colors.foreground,
        TextColor::Muted => theme.colors.muted,
        TextColor::Role(Color::Default) => theme.colors.foreground,
        TextColor::Role(role) => soft_fg_for_role(theme, role),
    }
}

/// Semantic heading element (`role="heading"`, `aria-level` 1–6).
pub struct Heading {
    key: Option<String>,
    level: HeadingLevel,
    content: String,
    color: TextColor,
    custom_color: Option<rune::Color>,
    align: TextAlign,
    weight: TextWeight,
    truncate: bool,
    wrap: bool,
}

impl Heading {
    /// Creates a heading at `level` with `content`.
    pub fn new(level: HeadingLevel, content: impl Into<String>) -> Self {
        Self {
            key: None,
            level,
            content: content.into(),
            color: TextColor::Default,
            custom_color: None,
            align: TextAlign::Start,
            weight: TextWeight::Semibold,
            truncate: false,
            wrap: true,
        }
    }

    /// Creates a level-1 heading.
    pub fn h1(content: impl Into<String>) -> Self {
        Self::new(HeadingLevel::H1, content)
    }

    /// Creates a level-2 heading.
    pub fn h2(content: impl Into<String>) -> Self {
        Self::new(HeadingLevel::H2, content)
    }

    /// Creates a level-3 heading.
    pub fn h3(content: impl Into<String>) -> Self {
        Self::new(HeadingLevel::H3, content)
    }

    /// Creates a level-4 heading.
    pub fn h4(content: impl Into<String>) -> Self {
        Self::new(HeadingLevel::H4, content)
    }

    /// Creates a level-5 heading.
    pub fn h5(content: impl Into<String>) -> Self {
        Self::new(HeadingLevel::H5, content)
    }

    /// Creates a level-6 heading.
    pub fn h6(content: impl Into<String>) -> Self {
        Self::new(HeadingLevel::H6, content)
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the heading level.
    pub fn level(mut self, level: HeadingLevel) -> Self {
        self.level = level;
        self
    }

    /// Sets the semantic text tone.
    pub fn color(mut self, color: TextColor) -> Self {
        self.color = color;
        self.custom_color = None;
        self
    }

    /// Sets an explicit linear-sRGB text color.
    pub fn custom_color(mut self, color: rune::Color) -> Self {
        self.custom_color = Some(color);
        self
    }

    /// Sets text alignment.
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// Overrides the heading weight (defaults to [`TextWeight::Semibold`]).
    pub fn weight(mut self, weight: TextWeight) -> Self {
        self.weight = weight;
        self
    }

    /// Truncates the heading to a single line with an ellipsis when `true`.
    pub fn truncate(mut self, truncate: bool) -> Self {
        self.truncate = truncate;
        self
    }

    /// Enables or disables line wrapping (defaults to `true`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Builds the heading element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let (size, lh) = self.level.metrics();
        let style = TextStyle::new(size, self.weight.value())
            .lh(lh)
            .tracking(-0.025 * size);
        let ink = self
            .custom_color
            .unwrap_or_else(|| resolve_text_color(&tokens.theme, self.color));

        let mut el = text(self.content)
            .role("heading")
            .level(u32::from(self.level.as_u8()))
            .font(style)
            .color(ink)
            .align(self.align.to_rune());
        if let Some(key) = self.key {
            el = el.key(key);
        }
        if self.truncate {
            el = el.truncate();
        } else if self.wrap {
            el = el.wrap();
        }
        el
    }
}

/// Body text primitive matching HeroUI v3 typography roles.
pub struct Text {
    key: Option<String>,
    content: String,
    size: TextSize,
    color: TextColor,
    custom_color: Option<rune::Color>,
    align: TextAlign,
    weight: TextWeight,
    italic: bool,
    mono: bool,
    truncate: bool,
    wrap: bool,
    wrap_anywhere: bool,
}

impl Text {
    /// Creates a body text element at [`TextSize::Base`].
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            key: None,
            content: content.into(),
            size: TextSize::Base,
            color: TextColor::Default,
            custom_color: None,
            align: TextAlign::Start,
            weight: TextWeight::Normal,
            italic: false,
            mono: false,
            truncate: false,
            wrap: true,
            wrap_anywhere: false,
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the body text size step.
    pub fn size(mut self, size: TextSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the semantic text tone.
    pub fn color(mut self, color: TextColor) -> Self {
        self.color = color;
        self.custom_color = None;
        self
    }

    /// Sets an explicit linear-sRGB text color.
    pub fn custom_color(mut self, color: rune::Color) -> Self {
        self.custom_color = Some(color);
        self
    }

    /// Sets text alignment.
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// Overrides the font weight (defaults to [`TextWeight::Normal`]).
    pub fn weight(mut self, weight: TextWeight) -> Self {
        self.weight = weight;
        self
    }

    /// Uses the italic face when `true`.
    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// Uses the monospace font family when `true`.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Truncates the text to a single line with an ellipsis when `true`.
    pub fn truncate(mut self, truncate: bool) -> Self {
        self.truncate = truncate;
        self
    }

    /// Enables or disables line wrapping (defaults to `true`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Breaks long unbroken tokens (URLs, hashes, paths) anywhere when wrapping.
    pub fn wrap_anywhere(mut self, wrap_anywhere: bool) -> Self {
        self.wrap_anywhere = wrap_anywhere;
        self
    }

    /// Builds the text element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let (size, lh) = self.size.metrics();
        let mut style = TextStyle::new(size, self.weight.value()).lh(lh);
        if self.italic {
            style = style.italic();
        }
        if self.mono {
            style = style.mono();
        }
        let ink = self
            .custom_color
            .unwrap_or_else(|| resolve_text_color(&tokens.theme, self.color));

        let mut el = text(self.content)
            .font(style)
            .color(ink)
            .align(self.align.to_rune());
        if let Some(key) = self.key {
            el = el.key(key);
        }
        if self.truncate {
            el = el.truncate();
        } else if self.wrap_anywhere {
            el = el.wrap_anywhere();
        } else if self.wrap {
            el = el.wrap();
        }
        el
    }
}

/// Inline monospace code pill (`bg-default rounded-md px-1.5 py-0.5 text-sm`).
pub struct Code {
    key: Option<String>,
    content: String,
    size: f32,
    radius: Option<f32>,
    color: Option<rune::Color>,
    bg: Option<rune::Color>,
}

impl Code {
    /// Creates an inline monospace code pill.
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            key: None,
            content: content.into(),
            size: 14.0,
            radius: None,
            color: None,
            bg: None,
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Overrides the font size in logical points (defaults to `14.0`).
    pub fn size(mut self, size: f32) -> Self {
        self.size = if size.is_finite() && size > 0.0 {
            size
        } else {
            14.0
        };
        self
    }

    /// Overrides the pill corner radius (defaults to `theme.layout.radius_md()`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(if radius.is_finite() {
            radius.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Overrides the text color (defaults to `theme.colors.foreground`).
    pub fn color(mut self, color: rune::Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the pill background fill (defaults to `theme.colors.default.color`).
    pub fn bg(mut self, color: rune::Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Builds the inline code pill element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let radius = self
            .radius
            .unwrap_or_else(|| theme.layout.capped(theme.layout.radius_md()));
        let bg = self.bg.unwrap_or(theme.colors.default.color);
        let fg = self.color.unwrap_or(theme.colors.foreground);
        let lh = self.size * (20.0 / 14.0);
        let style = TextStyle::new(self.size, 400.0).mono().lh(lh);

        let mut pill = row()
            .w_fit()
            .items_center()
            .px(6.0)
            .py(2.0)
            .radius(radius)
            .fill(bg)
            .child(text(self.content).font(style).color(fg));
        if let Some(key) = self.key {
            pill = pill.key(key);
        }
        pill
    }
}
