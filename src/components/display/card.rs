//! Card — HeroUI v3 elevated surface card container and section slots.
//!
//! Unlike `rune-kit`'s left-rule `Card`, this matches `@heroui/card` v3.2.7:
//! a rounded surface container (`bg-surface`, `bg-surface-secondary`,
//! `bg-surface-tertiary`, or transparent) carrying `theme.layout.surface_shadow`
//! in light mode and flat surface layering in dark mode, with
//! [`CardHeader`], [`CardTitle`], [`CardDescription`], [`CardContent`], and
//! [`CardFooter`] parts.

use crate::core::Prominence;
use crate::theme::surface_bg;
use rune::{El, TextStyle, col, row, text};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};
use crate::components::display::surface::apply_shadows;

/// Card prominence level matching HeroUI v3's `Card` variant vocabulary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardVariant {
    /// No background fill or shadow — for cards with custom painting.
    Transparent,
    /// `bg-surface` with `surface_shadow`.
    #[default]
    Default,
    /// `bg-surface-secondary` with `surface_shadow`.
    Secondary,
    /// `bg-surface-tertiary` with `surface_shadow`.
    Tertiary,
}

impl CardVariant {
    /// Every card variant, in declaration order.
    pub const ALL: [CardVariant; 4] = [
        CardVariant::Transparent,
        CardVariant::Default,
        CardVariant::Secondary,
        CardVariant::Tertiary,
    ];

    /// A human-readable label for this variant.
    pub fn label(self) -> &'static str {
        match self {
            CardVariant::Transparent => "Transparent",
            CardVariant::Default => "Default",
            CardVariant::Secondary => "Secondary",
            CardVariant::Tertiary => "Tertiary",
        }
    }

    /// Converts this card variant to the corresponding [`Prominence`].
    pub const fn prominence(self) -> Prominence {
        match self {
            CardVariant::Transparent => Prominence::Transparent,
            CardVariant::Default => Prominence::Default,
            CardVariant::Secondary => Prominence::Secondary,
            CardVariant::Tertiary => Prominence::Tertiary,
        }
    }
}

impl From<Prominence> for CardVariant {
    fn from(prominence: Prominence) -> Self {
        match prominence {
            Prominence::Transparent => CardVariant::Transparent,
            Prominence::Default => CardVariant::Default,
            Prominence::Secondary => CardVariant::Secondary,
            Prominence::Tertiary => CardVariant::Tertiary,
        }
    }
}

impl From<CardVariant> for Prominence {
    fn from(variant: CardVariant) -> Self {
        variant.prominence()
    }
}

/// HeroUI v3 elevated surface card container.
///
/// Upstream `.card` uses `flex flex-col gap-3 p-4 rounded-3xl` with its parts
/// carrying zero outer padding so insets never double up.
pub struct Card {
    key: Option<String>,
    variant: CardVariant,
    width: Option<f32>,
    full_width: bool,
    radius: Option<f32>,
    padding: f32,
    gap: f32,
    elevated: bool,
    border: Option<(f32, Option<rune::Color>)>,
    role: Option<&'static str>,
    label: Option<String>,
    header: Option<El>,
    content: Option<El>,
    footer: Option<El>,
    children: Vec<El>,
}

impl Card {
    /// Creates an empty card with [`CardVariant::Default`].
    pub fn new() -> Self {
        Self {
            key: None,
            variant: CardVariant::Default,
            width: None,
            full_width: false,
            radius: None,
            padding: 16.0,
            gap: 12.0,
            elevated: true,
            border: None,
            role: None,
            label: None,
            header: None,
            content: None,
            footer: None,
            children: Vec::new(),
        }
    }

    /// Sets the element key for reconciliation and test lookups.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the card surface variant (`CardVariant` or `Prominence`).
    pub fn variant(mut self, variant: impl Into<CardVariant>) -> Self {
        self.variant = variant.into();
        self
    }

    /// Fixes the card width in logical points.
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(if width.is_finite() {
            width.max(0.0)
        } else {
            0.0
        });
        self.full_width = false;
        self
    }

    /// Stretches the card to fill its parent's width.
    pub fn w_full(mut self) -> Self {
        self.full_width = true;
        self.width = None;
        self
    }

    /// Overrides the corner radius (defaults to `min(32.0, --radius-3xl)` = `24.0` pt).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(if radius.is_finite() {
            radius.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Overrides the card's uniform padding (defaults to `16.0` pt).
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = if padding.is_finite() {
            padding.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// Overrides the vertical gap between card sections (defaults to `12.0` pt).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
        self
    }

    /// Controls whether `theme.layout.surface_shadow` is applied on non-transparent
    /// variants (defaults to `true`).
    pub fn elevated(mut self, elevated: bool) -> Self {
        self.elevated = elevated;
        self
    }

    /// Draws a theme border (`theme.colors.border`) reserving layout space.
    pub fn bordered(mut self, width: f32) -> Self {
        self.border = Some((width, None));
        self
    }

    /// Draws a custom-colored border reserving layout space.
    pub fn border(mut self, width: f32, color: rune::Color) -> Self {
        self.border = Some((width, Some(color)));
        self
    }

    /// Sets an explicit accessibility role (for example `"article"` or `"region"`).
    pub fn role(mut self, role: &'static str) -> Self {
        self.role = Some(role);
        self
    }

    /// Sets an accessible name for the card.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets the card header slot, emitted before [`Self::content`] and children.
    pub fn header(mut self, header: El) -> Self {
        self.header = Some(header);
        self
    }

    /// Sets the card content slot, emitted after [`Self::header`] and before
    /// additional [`Self::child`] entries and [`Self::footer`].
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Sets the card footer slot, emitted last.
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Appends a child element to the card.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements to the card.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the card element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let radius = self
            .radius
            .unwrap_or_else(|| theme.layout.capped(theme.layout.radius_3xl()));
        let bg = surface_bg(theme, self.variant.prominence());

        let mut root = col()
            .gap(self.gap)
            .padding(self.padding)
            .radius(radius)
            .fill(bg);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if let Some(w) = self.width {
            root = root.w(w);
        } else if self.full_width {
            root = root.w_full();
        }
        let has_shadow = self.elevated
            && self.variant != CardVariant::Transparent
            && !theme.layout.surface_shadow.is_empty();
        if let Some((bw, color)) = self.border {
            let width = if bw.is_finite() { bw.max(0.0) } else { 0.0 };
            if width > 0.0 {
                let border_color = color.unwrap_or(theme.colors.border);
                root = root.border(width, border_color).border_layout();
            }
        } else if self.variant == CardVariant::Default && !has_shadow {
            root = root.border(theme.layout.border_width, theme.colors.border);
        }
        if has_shadow {
            root = apply_shadows(
                root,
                &theme.layout.surface_shadow,
                theme.colors.surface.background,
            );
        }
        if let Some(role) = self.role {
            root = root.role(role);
        }
        if let Some(label) = self.label {
            root = root.label(label);
        }
        if let Some(header) = self.header {
            root = root.child(header);
        }
        if let Some(content) = self.content {
            root = root.child(content);
        }
        root = root.children(self.children);
        if let Some(footer) = self.footer {
            root = root.child(footer);
        }
        root
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

/// Card header section (`.card__header`: a vertical column with no own padding).
pub struct CardHeader {
    key: Option<String>,
    gap: f32,
    children: Vec<El>,
}

impl CardHeader {
    /// Creates an empty card header.
    pub fn new() -> Self {
        Self {
            key: None,
            gap: 0.0,
            children: Vec::new(),
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Vertical gap between header children in logical points.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
        self
    }

    /// Appends a child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the card header element.
    pub fn build(self, _k: &Kit) -> El {
        let mut root = col().w_full().gap(self.gap);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root.children(self.children)
    }
}

impl Default for CardHeader {
    fn default() -> Self {
        Self::new()
    }
}

/// Card title (`.card__title`: `text-sm leading-6 font-medium text-foreground`).
pub struct CardTitle {
    key: Option<String>,
    title: Option<String>,
    children: Vec<El>,
}

impl CardTitle {
    /// Creates a card title displaying `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            key: None,
            title: Some(title.into()),
            children: Vec::new(),
        }
    }

    /// Creates an empty card title container for custom child elements.
    pub fn empty() -> Self {
        Self {
            key: None,
            title: None,
            children: Vec::new(),
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Appends a custom child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Builds the card title element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let style = TextStyle::new(14.0, 500.0).lh(24.0);
        let fg = tokens.theme.colors.foreground;

        if self.children.is_empty()
            && let Some(title) = self.title
        {
            let mut t = text(title).font(style).color(fg).wrap().w_full();
            if let Some(key) = self.key {
                t = t.key(key);
            }
            return t;
        }

        let mut root = row().w_full().items_center().gap(6.0);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if let Some(title) = self.title {
            root = root.child(text(title).font(style).color(fg).wrap().shrink());
        }
        root.children(self.children)
    }
}

/// Card description (`.card__description`: `text-sm leading-5 text-muted`).
pub struct CardDescription {
    key: Option<String>,
    description: Option<String>,
    children: Vec<El>,
}

impl CardDescription {
    /// Creates a card description displaying `description`.
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            key: None,
            description: Some(description.into()),
            children: Vec::new(),
        }
    }

    /// Creates an empty card description container for custom child elements.
    pub fn empty() -> Self {
        Self {
            key: None,
            description: None,
            children: Vec::new(),
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Appends a custom child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Builds the card description element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let style = TextStyle::new(14.0, 400.0).lh(20.0);
        let muted = tokens.theme.colors.muted;

        if self.children.is_empty()
            && let Some(description) = self.description
        {
            let mut d = text(description).font(style).color(muted).wrap().w_full();
            if let Some(key) = self.key {
                d = d.key(key);
            }
            return d;
        }

        let mut root = col().w_full().gap(4.0);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if let Some(description) = self.description {
            root = root.child(text(description).font(style).color(muted).wrap().w_full());
        }
        root.children(self.children)
    }
}

/// Card content section (`.card__content`: `flex flex-col gap-1`).
pub struct CardContent {
    key: Option<String>,
    gap: f32,
    children: Vec<El>,
}

impl CardContent {
    /// Creates an empty card content section.
    pub fn new() -> Self {
        Self {
            key: None,
            gap: 4.0,
            children: Vec::new(),
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Vertical gap between content children (defaults to `4.0` pt).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
        self
    }

    /// Appends a child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the card content element.
    pub fn build(self, _k: &Kit) -> El {
        let mut root = col().w_full().gap(self.gap);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root.children(self.children)
    }
}

impl Default for CardContent {
    fn default() -> Self {
        Self::new()
    }
}

/// Card footer section (`.card__footer`: `flex flex-row items-center`).
pub struct CardFooter {
    key: Option<String>,
    gap: f32,
    children: Vec<El>,
}

impl CardFooter {
    /// Creates an empty card footer row.
    pub fn new() -> Self {
        Self {
            key: None,
            gap: 8.0,
            children: Vec::new(),
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Horizontal gap between footer children (defaults to `8.0` pt).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
        self
    }

    /// Appends a child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the card footer element.
    pub fn build(self, _k: &Kit) -> El {
        let mut root = row().w_full().items_center().gap(self.gap);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root.children(self.children)
    }
}

impl Default for CardFooter {
    fn default() -> Self {
        Self::new()
    }
}
