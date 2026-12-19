//! Avatar and AvatarGroup — HeroUI v3 user representation and stacked group.
//!
//! Supports optional raster [`rune::Image`] or [`rune::Pixels`] portraits
//! (`SurfaceFit::Fill`), automatic two-letter uppercase initials fallback,
//! semantic [`Color`] role tinting (`Default` and `Soft` variants), outer ring
//! borders, and overlapping [`AvatarGroup`] stacks with automatic `+N` overflow
//! count badges.

use crate::core::{Color, Size};
use crate::theme::role_color;
use rune::{El, Image, Pixels, Shadow, SurfaceFit, TextStyle, el, row, text};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank, soft_bg_for_role, soft_fg_for_role};

/// Size preset for [`Avatar`] and [`AvatarGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarSize {
    /// Small (`32` pt).
    Sm,
    /// Medium (`40` pt, the default).
    #[default]
    Md,
    /// Large (`48` pt).
    Lg,
}

impl AvatarSize {
    /// Every avatar size preset, smallest first.
    pub const ALL: [AvatarSize; 3] = [AvatarSize::Sm, AvatarSize::Md, AvatarSize::Lg];

    /// Edge length in logical points (`32 / 40 / 48`).
    pub const fn px(self) -> f32 {
        match self {
            AvatarSize::Sm => 32.0,
            AvatarSize::Md => 40.0,
            AvatarSize::Lg => 48.0,
        }
    }

    /// Fallback initials font size in logical points.
    pub const fn font_size(self) -> f32 {
        match self {
            AvatarSize::Sm => 12.0,
            AvatarSize::Md => 14.0,
            AvatarSize::Lg => 16.0,
        }
    }

    /// A human-readable label for this size.
    pub fn label(self) -> &'static str {
        match self {
            AvatarSize::Sm => "Sm",
            AvatarSize::Md => "Md",
            AvatarSize::Lg => "Lg",
        }
    }
}

impl From<Size> for AvatarSize {
    fn from(size: Size) -> Self {
        match size {
            Size::Sm => AvatarSize::Sm,
            Size::Md => AvatarSize::Md,
            Size::Lg => AvatarSize::Lg,
        }
    }
}

/// Visual fill variant for an avatar fallback.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarVariant {
    /// Base `bg-default` fill; semantic color tints the initials.
    #[default]
    Default,
    /// Soft role wash (`--{role}-soft`) with `--{role}-soft-foreground` initials.
    Soft,
}

impl AvatarVariant {
    /// Every avatar variant, in declaration order.
    pub const ALL: [AvatarVariant; 2] = [AvatarVariant::Default, AvatarVariant::Soft];

    /// A human-readable label for this variant.
    pub fn label(self) -> &'static str {
        match self {
            AvatarVariant::Default => "Default",
            AvatarVariant::Soft => "Soft",
        }
    }
}

/// How stacked avatars in an [`AvatarGroup`] separate visually.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarGroupOverlap {
    /// Separates overlapping followers with a background-colored seam ring.
    #[default]
    Clip,
    /// Applies a solid `--background` ring around every stacked avatar.
    Ring,
}

impl AvatarGroupOverlap {
    /// Every overlap mode, in declaration order.
    pub const ALL: [AvatarGroupOverlap; 2] = [AvatarGroupOverlap::Clip, AvatarGroupOverlap::Ring];

    /// A human-readable label for this overlap mode.
    pub fn label(self) -> &'static str {
        match self {
            AvatarGroupOverlap::Clip => "Clip",
            AvatarGroupOverlap::Ring => "Ring",
        }
    }
}

#[derive(Clone, Copy, Default)]
struct ExplicitProps {
    size: bool,
    color: bool,
    variant: bool,
}

#[derive(Clone, Copy, Default)]
struct GroupDecor {
    margin_start: Option<f32>,
    seam: Option<(f32, rune::Color)>,
}

/// HeroUI v3 avatar displaying a portrait image or initials fallback.
pub struct Avatar {
    key: Option<String>,
    name: String,
    label: Option<String>,
    size: AvatarSize,
    size_px: Option<f32>,
    color: Color,
    fallback_color: Option<Color>,
    variant: AvatarVariant,
    pixels: Option<Pixels>,
    fallback: Option<El>,
    radius: Option<f32>,
    ring: Option<(f32, rune::Color)>,
    explicit: ExplicitProps,
    group: GroupDecor,
    is_count: bool,
    count_text: Option<String>,
}

impl Avatar {
    /// Creates an empty medium default avatar.
    pub fn new() -> Self {
        Self {
            key: None,
            name: String::new(),
            label: None,
            size: AvatarSize::Md,
            size_px: None,
            color: Color::Default,
            fallback_color: None,
            variant: AvatarVariant::Default,
            pixels: None,
            fallback: None,
            radius: None,
            ring: None,
            explicit: ExplicitProps::default(),
            group: GroupDecor::default(),
            is_count: false,
            count_text: None,
        }
    }

    /// Computes up to two uppercase initials from whitespace-separated words in
    /// `name`, returning `"?"` when `name` has no word characters.
    pub fn initials(name: &str) -> String {
        let mut out = String::new();
        for word in name.split_whitespace().take(2) {
            if let Some(ch) = word.chars().next() {
                out.extend(ch.to_uppercase());
            }
        }
        if out.is_empty() { "?".to_owned() } else { out }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the represented person or entity name (used for initials and default a11y label).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Overrides the accessible label (`aria-label`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets the avatar size preset (`AvatarSize` or `Size`).
    pub fn size(mut self, size: impl Into<AvatarSize>) -> Self {
        self.size = size.into();
        self.size_px = None;
        self.explicit.size = true;
        self
    }

    /// Sets an explicit square edge length in logical points.
    pub fn size_px(mut self, px: f32) -> Self {
        self.size_px = Some(if px.is_finite() && px > 0.0 {
            px
        } else {
            AvatarSize::Md.px()
        });
        self.explicit.size = true;
        self
    }

    /// Sets the semantic [`Color`] role.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self.explicit.color = true;
        self
    }

    /// Overrides [`Self::color`] for the fallback fill and initials only.
    pub fn fallback_color(mut self, color: Color) -> Self {
        self.fallback_color = Some(color);
        self
    }

    /// Sets the fallback fill variant (`Default` or `Soft`).
    pub fn variant(mut self, variant: AvatarVariant) -> Self {
        self.variant = variant;
        self.explicit.variant = true;
        self
    }

    /// Sets the portrait image from a decoded [`rune::Image`].
    pub fn image(mut self, image: &Image) -> Self {
        self.pixels = Some(image.pixels().clone());
        self
    }

    /// Sets the portrait image from a [`rune::Pixels`] handle.
    pub fn pixels(mut self, pixels: &Pixels) -> Self {
        self.pixels = Some(pixels.clone());
        self
    }

    /// Replaces the generated initials fallback with custom element content.
    pub fn fallback(mut self, content: El) -> Self {
        self.fallback = Some(content);
        self
    }

    /// Overrides the corner radius (defaults to circular `radius_2xl` on `Sm`,
    /// `radius_3xl` on `Md`/`Lg`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(if radius.is_finite() {
            radius.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Draws a solid outer ring around the avatar without shrinking its box.
    pub fn ring(mut self, width: f32, color: rune::Color) -> Self {
        if width.is_finite() && width > 0.0 {
            self.ring = Some((width, color));
        } else {
            self.ring = None;
        }
        self
    }

    fn inherit(
        mut self,
        size: Option<AvatarSize>,
        color: Option<Color>,
        variant: Option<AvatarVariant>,
    ) -> Self {
        let explicit = self.explicit;
        if let (false, Some(size)) = (explicit.size, size) {
            self = self.size(size);
        }
        if let (false, Some(color)) = (explicit.color, color) {
            self = self.color(color);
        }
        if let (false, Some(variant)) = (explicit.variant, variant) {
            self = self.variant(variant);
        }
        self.explicit = explicit;
        self
    }

    fn group_decor(mut self, decor: GroupDecor) -> Self {
        self.group = decor;
        self
    }

    /// Builds the avatar element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let edge = self.size_px.unwrap_or_else(|| self.size.px());
        let default_radius = match self.size {
            AvatarSize::Sm => theme.layout.capped(theme.layout.radius_2xl()),
            AvatarSize::Md | AvatarSize::Lg => theme.layout.capped(theme.layout.radius_3xl()),
        };
        let radius = self.radius.unwrap_or(default_radius).min(edge * 0.5);

        let role = self.fallback_color.unwrap_or(self.color);
        let (bg, fg) = match (self.variant, role) {
            (AvatarVariant::Default, Color::Default) => {
                (theme.colors.default.color, theme.colors.default.foreground)
            }
            (AvatarVariant::Default, other) => {
                let role_colors = role_color(theme, other);
                (role_colors.color, role_colors.foreground)
            }
            (AvatarVariant::Soft, Color::Default) => {
                (theme.colors.default.color, theme.colors.default.foreground)
            }
            (AvatarVariant::Soft, other) => (
                soft_bg_for_role(theme, other),
                soft_fg_for_role(theme, other),
            ),
        };

        let accessible_label = self.label.or_else(|| nonblank(self.name.clone()));

        let mut root = el()
            .size(edge, edge)
            .radius(radius)
            .fill(bg)
            .center()
            .clip_rounded(radius);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if !self.is_count {
            root = root.role("img");
        }
        if let Some(label) = accessible_label {
            root = root.label(label);
        }
        if let Some(margin) = self.group.margin_start {
            root = root.ml(-margin);
        }
        if let Some((width, color)) = self.ring {
            root = root.box_shadow(Shadow {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: width,
                color,
                inset: false,
            });
        }
        if let Some((seam, color)) = self.group.seam {
            if seam > 0.0 {
                root = root.box_shadow(Shadow {
                    x: 0.0,
                    y: 0.0,
                    blur: 0.0,
                    spread: seam,
                    color,
                    inset: false,
                });
            }
        }

        if let Some(pixels) = self.pixels {
            root = root.child(
                el().key("image")
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(radius)
                    .pixels_fit(&pixels, SurfaceFit::Fill)
                    .a11y_hidden(),
            );
        } else if let Some(fallback) = self.fallback {
            root = root.child(fallback);
        } else if let Some(count_text) = self.count_text {
            let font = TextStyle::new(self.size.font_size() - 1.0, 500.0).lh(self.size.font_size());
            root = root.child(text(count_text).key("count-text").font(font).color(fg));
        } else {
            let initials = Self::initials(&self.name);
            let font = TextStyle::new(self.size.font_size(), 500.0).lh(self.size.font_size());
            root = root.child(text(initials).key("initials").font(font).color(fg));
        }

        root
    }
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

/// Overflow count item (`+N`) for [`AvatarGroup`].
pub struct AvatarGroupCount {
    key: Option<String>,
    size: Option<AvatarSize>,
    color: Option<Color>,
    variant: Option<AvatarVariant>,
    label: Option<String>,
    text: Option<String>,
    children: Vec<El>,
}

impl AvatarGroupCount {
    /// Creates a count badge displaying `text` (for example `"+3"`).
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            key: None,
            size: None,
            color: None,
            variant: None,
            label: None,
            text: Some(text.into()),
            children: Vec::new(),
        }
    }

    /// Creates an empty count badge for custom content.
    pub fn empty() -> Self {
        Self {
            key: None,
            size: None,
            color: None,
            variant: None,
            label: None,
            text: None,
            children: Vec::new(),
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Overrides the group's `size`.
    pub fn size(mut self, size: impl Into<AvatarSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Overrides the group's `color`.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the group's `variant`.
    pub fn variant(mut self, variant: AvatarVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Overrides the accessible label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Appends a custom child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    fn into_avatar(
        self,
        inherited_size: Option<AvatarSize>,
        inherited_color: Option<Color>,
        inherited_variant: Option<AvatarVariant>,
    ) -> Avatar {
        let mut avatar = Avatar::new();
        avatar.is_count = true;
        if let Some(key) = self.key {
            avatar = avatar.key(key);
        }
        if let Some(size) = self.size {
            avatar = avatar.size(size);
        }
        if let Some(color) = self.color {
            avatar = avatar.color(color);
        }
        if let Some(variant) = self.variant {
            avatar = avatar.variant(variant);
        }
        let label = self.label.or_else(|| self.text.clone());
        if let Some(label) = label {
            avatar = avatar.label(label);
        }
        if !self.children.is_empty() {
            avatar = avatar.fallback(row().center().children(self.children));
        } else {
            avatar.count_text = Some(self.text.unwrap_or_default());
        }
        avatar.inherit(inherited_size, inherited_color, inherited_variant)
    }

    /// Builds the count badge standalone outside an [`AvatarGroup`].
    pub fn build(self, k: &Kit) -> El {
        self.into_avatar(None, None, None).build(k)
    }
}

/// Overlapping row or wrapping grid of [`Avatar`] items with an automatic `+N` count.
pub struct AvatarGroup {
    key: Option<String>,
    size: AvatarSize,
    color: Option<Color>,
    variant: Option<AvatarVariant>,
    max: Option<usize>,
    is_grid: bool,
    overlap: AvatarGroupOverlap,
    overlap_distance: Option<f32>,
    seam: f32,
    seam_color: Option<rune::Color>,
    avatars: Vec<Avatar>,
    counts: Vec<AvatarGroupCount>,
}

impl AvatarGroup {
    /// Creates an empty stacked avatar group at [`AvatarSize::Md`].
    pub fn new() -> Self {
        Self {
            key: None,
            size: AvatarSize::Md,
            color: None,
            variant: None,
            max: None,
            is_grid: false,
            overlap: AvatarGroupOverlap::Clip,
            overlap_distance: None,
            seam: 2.0,
            seam_color: None,
            avatars: Vec::new(),
            counts: Vec::new(),
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the inherited size for direct children omitting their own.
    pub fn size(mut self, size: impl Into<AvatarSize>) -> Self {
        self.size = size.into();
        self
    }

    /// Sets the inherited color role for direct children omitting their own.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the inherited fallback variant for direct children omitting their own.
    pub fn variant(mut self, variant: AvatarVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Caps the number of displayed avatars and appends an automatic `+N` badge.
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// Switches to a wrapping grid with `12.0` pt gaps and no overlap.
    pub fn is_grid(mut self, is_grid: bool) -> Self {
        self.is_grid = is_grid;
        self
    }

    /// Selects the overlap separation style (`Clip` or `Ring`).
    pub fn overlap(mut self, overlap: AvatarGroupOverlap) -> Self {
        self.overlap = overlap;
        self
    }

    /// Overlap distance in logical points between adjacent stacked avatars.
    /// Defaults to `6.0` on [`AvatarSize::Sm`] and `8.0` on `Md`/`Lg`.
    pub fn overlap_distance(mut self, distance: f32) -> Self {
        self.overlap_distance = Some(if distance.is_finite() {
            distance.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Seam / ring border thickness in logical points (default `2.0`).
    pub fn seam(mut self, seam: f32) -> Self {
        self.seam = if seam.is_finite() { seam.max(0.0) } else { 0.0 };
        self
    }

    /// Color of the overlap seam / ring around stacked avatars. Defaults to
    /// `theme.colors.background`; pass `theme.colors.surface.background` when
    /// placing the group inside a [`Card`](crate::components::Card).
    pub fn seam_color(mut self, color: rune::Color) -> Self {
        self.seam_color = Some(color);
        self
    }

    /// Appends a direct [`Avatar`] child.
    pub fn child(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }

    /// Appends multiple direct [`Avatar`] children.
    pub fn children(mut self, avatars: impl IntoIterator<Item = Avatar>) -> Self {
        self.avatars.extend(avatars);
        self
    }

    /// Appends an explicit [`AvatarGroupCount`], suppressing the automatic `+N` badge.
    pub fn count(mut self, count: AvatarGroupCount) -> Self {
        self.counts.push(count);
        self
    }

    /// Builds the avatar group element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let seam_bg = self.seam_color.unwrap_or(tokens.theme.colors.background);
        let overlap_distance = self.overlap_distance.unwrap_or(match self.size {
            AvatarSize::Sm => 6.0,
            AvatarSize::Md | AvatarSize::Lg => 8.0,
        });
        let total = self.avatars.len();
        let mut avatars = self.avatars;
        if let Some(max) = self.max {
            avatars.truncate(max);
        }
        let remaining = total.saturating_sub(avatars.len());

        let mut items: Vec<Avatar> = avatars
            .into_iter()
            .map(|a| a.inherit(Some(self.size), self.color, self.variant))
            .collect();

        if !self.counts.is_empty() {
            items.extend(
                self.counts
                    .into_iter()
                    .map(|c| c.into_avatar(Some(self.size), self.color, self.variant)),
            );
        } else if remaining > 0 {
            let auto = AvatarGroupCount::new(format!("+{remaining}"))
                .key("count")
                .label(format!("{remaining} more"));
            items.push(auto.into_avatar(Some(self.size), self.color, self.variant));
        }

        let stacked = !self.is_grid;
        let mut root = row().items_center();
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if self.is_grid {
            root = root.flex_wrap().gap(12.0);
        }

        for (index, avatar) in items.into_iter().enumerate() {
            let follows = stacked && index > 0;
            let show_seam = match self.overlap {
                AvatarGroupOverlap::Ring => stacked,
                AvatarGroupOverlap::Clip => follows,
            };
            let decorated = avatar.group_decor(GroupDecor {
                margin_start: follows.then_some(overlap_distance),
                seam: show_seam.then_some((self.seam, seam_bg)),
            });
            root = root.child(decorated.build(k));
        }
        root
    }
}

impl Default for AvatarGroup {
    fn default() -> Self {
        Self::new()
    }
}
