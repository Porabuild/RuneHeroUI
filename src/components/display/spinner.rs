//! Spinner — HeroUI v3 rotating arc activity indicator (`role="status"`).
//!
//! Wraps [`rune_kit::Loader`] so it renders a crisp rotating circular arc
//! (matching HeroUI v3 rather than OpenCode's dot radar) tinted with the
//! requested HeroUI semantic [`Color`] role or explicit `current_color`.

use crate::core::{Color, Size, SizeXl};
use crate::theme::role_color;
use rune::El;
use rune_kit::{Kit, Loader};

use crate::components::common::{hero_tokens, nonblank};

/// Diameter preset for [`Spinner`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpinnerSize {
    /// Small (`16` pt).
    Sm,
    /// Medium (`24` pt, the default).
    #[default]
    Md,
    /// Large (`32` pt).
    Lg,
    /// Extra large (`40` pt).
    Xl,
}

impl SpinnerSize {
    /// Every spinner size preset, smallest first.
    pub const ALL: [SpinnerSize; 4] = [
        SpinnerSize::Sm,
        SpinnerSize::Md,
        SpinnerSize::Lg,
        SpinnerSize::Xl,
    ];

    /// Diameter in logical points.
    pub const fn px(self) -> f32 {
        match self {
            SpinnerSize::Sm => 16.0,
            SpinnerSize::Md => 24.0,
            SpinnerSize::Lg => 32.0,
            SpinnerSize::Xl => 40.0,
        }
    }

    /// A human-readable label for this size.
    pub fn label(self) -> &'static str {
        match self {
            SpinnerSize::Sm => "Sm",
            SpinnerSize::Md => "Md",
            SpinnerSize::Lg => "Lg",
            SpinnerSize::Xl => "Xl",
        }
    }
}

impl From<Size> for SpinnerSize {
    fn from(size: Size) -> Self {
        match size {
            Size::Sm => SpinnerSize::Sm,
            Size::Md => SpinnerSize::Md,
            Size::Lg => SpinnerSize::Lg,
        }
    }
}

impl From<SizeXl> for SpinnerSize {
    fn from(size: SizeXl) -> Self {
        match size {
            SizeXl::Xs | SizeXl::Sm => SpinnerSize::Sm,
            SizeXl::Md => SpinnerSize::Md,
            SizeXl::Lg => SpinnerSize::Lg,
            SizeXl::Xl => SpinnerSize::Xl,
        }
    }
}

/// HeroUI v3 rotating arc spinner exposing `role="status"`.
pub struct Spinner {
    key: Option<String>,
    size: SpinnerSize,
    size_px: Option<f32>,
    color: Color,
    current_color: Option<rune::Color>,
    duration_ms: u64,
    paused: bool,
    essential: bool,
    label: Option<String>,
}

impl Spinner {
    /// Creates a medium accent spinner rotating once every `750 ms`
    /// (HeroUI v3's `animate-spin-fast` token).
    pub fn new() -> Self {
        Self {
            key: None,
            size: SpinnerSize::Md,
            size_px: None,
            color: Color::Accent,
            current_color: None,
            duration_ms: 750,
            paused: false,
            essential: false,
            label: None,
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the spinner diameter preset (`SpinnerSize`, `Size`, or `SizeXl`).
    pub fn size(mut self, size: impl Into<SpinnerSize>) -> Self {
        self.size = size.into();
        self.size_px = None;
        self
    }

    /// Sets an explicit diameter in logical points, overriding [`Self::size`].
    pub fn size_px(mut self, diameter: f32) -> Self {
        self.size_px = Some(if diameter.is_finite() && diameter > 0.0 {
            diameter
        } else {
            SpinnerSize::Md.px()
        });
        self
    }

    /// Sets the HeroUI semantic [`Color`] role (`Color::Default` resolves to `muted`).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self.current_color = None;
        self
    }

    /// Sets an explicit linear-sRGB color (HeroUI's `color="current"`).
    pub fn current_color(mut self, color: rune::Color) -> Self {
        self.current_color = Some(color);
        self
    }

    /// Sets one full revolution duration in milliseconds (clamped to `>= 1`).
    pub fn duration_ms(mut self, ms: u64) -> Self {
        self.duration_ms = ms.max(1);
        self
    }

    /// Freezes the rotating arc in place when `true`.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Keeps spinning under reduced motion when `true`.
    pub fn essential(mut self, essential: bool) -> Self {
        self.essential = essential;
        self
    }

    /// Overrides the accessible label (defaults to Rune's localized `"Loading"`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Builds the spinner element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let ink = self.current_color.unwrap_or_else(|| match self.color {
            Color::Default => theme.colors.muted,
            role => role_color(theme, role).color,
        });
        let diameter = self.size_px.unwrap_or_else(|| self.size.px());
        let label = self
            .label
            .unwrap_or_else(|| rune::labels::label(rune::Label::Loading));

        let mut loader = Loader::new()
            .size(diameter)
            .color(ink)
            .period(self.duration_ms as f64 / 1000.0)
            .paused(self.paused)
            .essential(self.essential)
            .build(k)
            .role("status")
            .label(label);
        if let Some(key) = self.key {
            loader = loader.key(key);
        }
        loader
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}
