//! Surface — HeroUI v3 container prominence primitive.
//!
//! Applies a HeroUI v3 surface fill and paired foreground color resolved from
//! [`HeroTokens`](crate::theme::HeroTokens) via [`surface_bg`] and
//! [`surface_fg`], with optional elevation shadow (`theme.layout.surface_shadow`),
//! border (with [`El::border_layout`] so it occupies layout space), corner radius,
//! padding, and gap.

use crate::core::Prominence;
use crate::theme::{surface_bg, surface_fg};
use rune::{El, Shadow, col};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

/// Alias for [`Prominence`], matching HeroGPUI's `SurfaceVariant` naming.
pub type SurfaceVariant = Prominence;

/// Applies a stack of elevation shadows to `el`, solving translucent shadow
/// colors for the active blend mode over `blend_bg`.
pub(crate) fn apply_shadows(mut el: El, shadows: &[Shadow], blend_bg: rune::Color) -> El {
    for shadow in shadows {
        el = el.box_shadow(Shadow {
            color: rune::theme::for_blend(shadow.color, blend_bg),
            ..*shadow
        });
    }
    el
}

/// HeroUI v3 surface container builder.
///
/// ```
/// use rune_heroui::theme::kit;
/// use rune_heroui::{Prominence, Surface};
///
/// let k = kit(false);
/// let _el = Surface::new()
///     .variant(Prominence::Secondary)
///     .padding(16.0)
///     .gap(8.0)
///     .elevated(true)
///     .build(k);
/// ```
pub struct Surface {
    key: Option<String>,
    variant: Prominence,
    padding: f32,
    gap: f32,
    radius: Option<f32>,
    elevated: bool,
    border: Option<(f32, Option<rune::Color>)>,
    width: Option<f32>,
    full_width: bool,
    clip: bool,
    role: Option<&'static str>,
    label: Option<String>,
    children: Vec<El>,
}

impl Surface {
    /// Creates a surface with [`Prominence::Default`], zero padding/gap, and
    /// no elevation shadow or border.
    pub fn new() -> Self {
        Self {
            key: None,
            variant: Prominence::Default,
            padding: 0.0,
            gap: 0.0,
            radius: None,
            elevated: false,
            border: None,
            width: None,
            full_width: false,
            clip: false,
            role: None,
            label: None,
            children: Vec::new(),
        }
    }

    /// Sets the element key for reconciliation and test lookups.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the surface prominence level (`transparent | default | secondary | tertiary`).
    pub fn variant(mut self, variant: Prominence) -> Self {
        self.variant = variant;
        self
    }

    /// Uniform inner padding in logical points.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = if padding.is_finite() {
            padding.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// Vertical gap between children in logical points.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
        self
    }

    /// Overrides the corner radius in logical points. Defaults to
    /// `theme.layout.capped(theme.layout.radius_xl())` across all variants.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(if radius.is_finite() {
            radius.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Applies `theme.layout.surface_shadow` when `elevated` is `true` and the
    /// surface variant is not [`Prominence::Transparent`].
    pub fn elevated(mut self, elevated: bool) -> Self {
        self.elevated = elevated;
        self
    }

    /// Draws a theme-token border (`theme.colors.border`) of `width` logical
    /// points that reserves layout space.
    pub fn bordered(mut self, width: f32) -> Self {
        self.border = Some((width, None));
        self
    }

    /// Draws a border of `width` logical points in `color` that reserves layout
    /// space.
    pub fn border(mut self, width: f32, color: rune::Color) -> Self {
        self.border = Some((width, Some(color)));
        self
    }

    /// Fixes the surface width in logical points.
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(if width.is_finite() {
            width.max(0.0)
        } else {
            0.0
        });
        self.full_width = false;
        self
    }

    /// Stretches the surface to fill its parent's width.
    pub fn w_full(mut self) -> Self {
        self.full_width = true;
        self.width = None;
        self
    }

    /// Clips descendant painting to the resolved corner radius.
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    /// Sets an explicit accessibility role on the surface container.
    pub fn role(mut self, role: &'static str) -> Self {
        self.role = Some(role);
        self
    }

    /// Sets an accessible label on the surface container.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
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

    /// Builds the surface element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let bg = surface_bg(theme, self.variant);
        let _fg = surface_fg(theme, self.variant);

        let radius = self
            .radius
            .unwrap_or_else(|| theme.layout.capped(theme.layout.radius_xl()));
        let has_shadow = self.elevated
            && self.variant != Prominence::Transparent
            && !theme.layout.surface_shadow.is_empty();

        let mut root = col().gap(self.gap).padding(self.padding).fill(bg);
        if radius > 0.0 {
            root = root.radius(radius);
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if let Some(w) = self.width {
            root = root.w(w);
        } else if self.full_width {
            root = root.w_full();
        }
        let explicit_border = self.border.and_then(|(bw, color)| {
            let width = if bw.is_finite() { bw.max(0.0) } else { 0.0 };
            (width > 0.0).then_some((width, color))
        });
        if let Some((width, color)) = explicit_border {
            let border_color = color.unwrap_or(theme.colors.border);
            root = root.border(width, border_color).border_layout();
        } else if self.variant == Prominence::Default {
            root = root.border(theme.layout.border_width, theme.colors.border);
        }
        if has_shadow {
            root = apply_shadows(
                root,
                &theme.layout.surface_shadow,
                theme.colors.surface.background,
            );
        }
        if self.clip {
            root = root.clip_rounded(radius);
        }
        if let Some(role) = self.role {
            root = root.role(role);
        }
        if let Some(label) = self.label {
            root = root.label(label);
        }
        root.children(self.children)
    }
}

impl Default for Surface {
    fn default() -> Self {
        Self::new()
    }
}
