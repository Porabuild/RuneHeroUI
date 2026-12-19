//! The [`Theme`] type plus [`ThemeBuilder`] for sparse custom themes.
//!
//! Mirrors how HeroUI v3 themes are authored: override a handful of base
//! variables and let every hover / soft / surface-level value derive from them.

use crate::core::{Color as ColorRole, SharedString, readable_color, with_alpha};
use rune::{Color, Cursor};

use crate::theme::layout::LayoutTheme;
use crate::theme::semantic::{SurfaceColor, ThemeColors};

/// Visual appearance of a theme (`color-scheme`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Appearance {
    /// The light `color-scheme`.
    Light,
    /// The dark `color-scheme`.
    Dark,
}

impl Appearance {
    /// Whether this appearance is [`Appearance::Dark`].
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

impl From<bool> for Appearance {
    fn from(dark: bool) -> Self {
        if dark { Self::Dark } else { Self::Light }
    }
}

/// A complete HeroUI v3 theme: semantic colors plus layout tokens.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Theme {
    /// Unique id the theme is registered and activated under.
    pub id: SharedString,
    /// Whether the theme is light or dark.
    pub appearance: Appearance,
    /// Semantic color tokens.
    pub colors: ThemeColors,
    /// Layout tokens: radii, border width, shadows, opacities, and timings.
    pub layout: LayoutTheme,
}

impl Theme {
    /// The default light theme.
    pub fn light() -> Self {
        Self {
            id: SharedString::from("light"),
            appearance: Appearance::Light,
            colors: ThemeColors::light(),
            layout: LayoutTheme::light(),
        }
    }

    /// The default dark theme.
    pub fn dark() -> Self {
        Self {
            id: SharedString::from("dark"),
            appearance: Appearance::Dark,
            colors: ThemeColors::dark(),
            layout: LayoutTheme::dark(),
        }
    }

    /// Starts a custom theme extending `base` — the equivalent of overriding
    /// CSS variables under a `[data-theme]` selector.
    ///
    /// A JSON document of the same sparse overrides lives behind this crate's
    /// `serde` feature (`ThemeDocument`): it applies through this builder so
    /// derived hover / soft mixes stay live.
    pub fn builder(id: impl Into<SharedString>, base: Theme) -> ThemeBuilder {
        ThemeBuilder { theme: base }.id(id)
    }

    /// Whether this theme's appearance is [`Appearance::Dark`].
    pub fn is_dark(&self) -> bool {
        self.appearance.is_dark()
    }
}

/// Builder for custom themes. `#[must_use]`: a chain whose result is never
/// built triggers an `unused_must_use` warning.
#[must_use = "a ThemeBuilder does nothing until `build` is called"]
pub struct ThemeBuilder {
    theme: Theme,
}

impl ThemeBuilder {
    /// Sets the theme id.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.theme.id = id.into();
        self
    }

    /// Sets the theme's [`Appearance`] (`color-scheme`).
    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.theme.appearance = appearance;
        self
    }

    // -- layout -------------------------------------------------------------

    /// Sets `--radius`; `--field-radius` follows as `radius * 1.5` unless
    /// overridden afterwards with [`Self::field_radius`].
    pub fn radius(mut self, radius: f32) -> Self {
        self.theme.layout.radius = radius;
        self.theme.layout.field_radius = radius * 1.5;
        self
    }

    /// Sets `--field-radius`, overriding the value derived from `--radius`.
    pub fn field_radius(mut self, radius: f32) -> Self {
        self.theme.layout.field_radius = radius;
        self
    }

    /// Sets `--border-width`.
    pub fn border_width(mut self, width: f32) -> Self {
        self.theme.layout.border_width = width;
        self
    }

    /// Sets `--disabled-opacity`.
    pub fn disabled_opacity(mut self, v: f32) -> Self {
        self.theme.layout.disabled_opacity = v;
        self
    }

    /// Sets the cursor every interactive control shows on hover. Defaults to
    /// [`Cursor::Pointer`], v3's `cursor: pointer`.
    pub fn cursor_interactive(mut self, cursor: Cursor) -> Self {
        self.theme.layout.cursor_interactive = cursor;
        self
    }

    /// Sets the opacity a hovered `Tabs` item drops to. Finite values are
    /// clamped to `0.0..=1.0`; non-finite values keep the default `0.7`.
    pub fn tabs_hover_opacity(mut self, v: f32) -> Self {
        self.theme.layout.tabs_hover_opacity = if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.7
        };
        self
    }

    /// Sets the warm window (ms) after the pointer leaves a tooltip during
    /// which the next tip opens without its delay.
    pub fn tooltip_cooldown_ms(mut self, ms: u64) -> Self {
        self.theme.layout.tooltip_cooldown_ms = ms;
        self
    }

    /// Sets how long a long-press trigger waits before opening (ms).
    pub fn long_press_ms(mut self, ms: u64) -> Self {
        self.theme.layout.long_press_ms = ms;
        self
    }

    /// Sets the hover background fade duration (ms). Zero resolves immediately.
    pub fn hover_fade_ms(mut self, ms: u64) -> Self {
        self.theme.layout.hover_fade_ms = ms;
        self
    }

    /// Sets `--tooltip-delay` (ms).
    pub fn tooltip_delay_ms(mut self, ms: u64) -> Self {
        self.theme.layout.tooltip_delay_ms = ms;
        self
    }

    /// Sets `--tooltip-close-delay` (ms).
    pub fn tooltip_close_delay_ms(mut self, ms: u64) -> Self {
        self.theme.layout.tooltip_close_delay_ms = ms;
        self
    }

    // -- base colors --------------------------------------------------------

    /// Sets `--background`.
    pub fn background(mut self, c: Color) -> Self {
        self.theme.colors.background = c;
        self
    }

    /// Sets `--foreground`; the scrollbar color is re-derived from it at 15% alpha.
    pub fn foreground(mut self, c: Color) -> Self {
        self.theme.colors.foreground = c;
        self.theme.colors.scrollbar = with_alpha(c, 0.15);
        self
    }

    /// Sets `--muted`.
    pub fn muted(mut self, c: Color) -> Self {
        self.theme.colors.muted = c;
        self
    }

    /// Sets `--border`.
    pub fn border(mut self, c: Color) -> Self {
        self.theme.colors.border = c;
        self
    }

    /// Sets `--separator`.
    pub fn separator(mut self, c: Color) -> Self {
        self.theme.colors.separator = c;
        self
    }

    /// Sets `--focus`.
    pub fn focus(mut self, c: Color) -> Self {
        self.theme.colors.focus = c;
        self
    }

    /// Sets `--link`.
    pub fn link(mut self, c: Color) -> Self {
        self.theme.colors.link = c;
        self
    }

    /// Sets `--backdrop`.
    pub fn backdrop(mut self, c: Color) -> Self {
        self.theme.colors.backdrop = c;
        self
    }

    // -- containers ---------------------------------------------------------

    /// Sets `--surface` and `--surface-foreground`.
    pub fn surface(mut self, background: Color, foreground: Color) -> Self {
        self.theme.colors.surface = SurfaceColor {
            background,
            foreground,
        };
        self
    }

    /// Sets `--surface-secondary` and `--surface-tertiary`.
    pub fn surface_levels(mut self, secondary: Color, tertiary: Color) -> Self {
        self.theme.colors.surface_secondary = secondary;
        self.theme.colors.surface_tertiary = tertiary;
        self
    }

    /// Sets `--overlay` and `--overlay-foreground`.
    pub fn overlay(mut self, background: Color, foreground: Color) -> Self {
        self.theme.colors.overlay = SurfaceColor {
            background,
            foreground,
        };
        self
    }

    /// Sets `--segment` and `--segment-foreground`.
    pub fn segment(mut self, background: Color, foreground: Color) -> Self {
        self.theme.colors.segment = SurfaceColor {
            background,
            foreground,
        };
        self
    }

    // -- roles --------------------------------------------------------------

    /// Sets a role's base value and foreground. Like overriding a CSS
    /// variable, the role's hover and soft mix weights carry over — only the
    /// inputs change. `--focus` tracks `--accent` unless overridden afterwards,
    /// and `--field-background` tracks `--default`.
    pub fn role(mut self, role: ColorRole, color: Color, foreground: Color) -> Self {
        let slot = self.theme.colors.role_mut(role);
        slot.color = color;
        slot.foreground = foreground;
        match role {
            ColorRole::Default => self.theme.colors.field.background = color,
            ColorRole::Accent => self.theme.colors.focus = color,
            ColorRole::Success | ColorRole::Warning | ColorRole::Danger => {}
        }
        self
    }

    /// HeroUI's opt-in `[data-vibrant-palette="true"]` block: reweights
    /// accent, success, warning, and danger `*-soft-foreground` mixes to 92%
    /// role over 8% page foreground in both appearances.
    pub fn vibrant_palette(mut self, vibrant: bool) -> Self {
        self.theme.colors.set_vibrant_palette(vibrant);
        self
    }

    /// Sets `--accent` and derives `--accent-foreground` for maximal WCAG
    /// contrast.
    pub fn accent(self, color: Color) -> Self {
        let fg = readable_color(color);
        self.role(ColorRole::Accent, color, fg)
    }

    /// Names a role's `*-hover` shade outright, in place of the derived mix.
    pub fn role_hover(mut self, role: ColorRole, hover: Color) -> Self {
        let slot = self.theme.colors.role_mut(role);
        *slot = slot.with_hover(hover);
        self
    }

    /// [`Self::role_hover`] for `accent`.
    pub fn accent_hover(self, hover: Color) -> Self {
        self.role_hover(ColorRole::Accent, hover)
    }

    // -- fields -------------------------------------------------------------

    /// Sets `--field-background` and `--field-foreground`.
    pub fn field(mut self, background: Color, foreground: Color) -> Self {
        self.theme.colors.field.background = background;
        self.theme.colors.field.foreground = foreground;
        self
    }

    /// Sets `--field-placeholder`.
    pub fn field_placeholder(mut self, c: Color) -> Self {
        self.theme.colors.field.placeholder = c;
        self
    }

    /// Sets `--field-border`.
    pub fn field_border(mut self, c: Color) -> Self {
        self.theme.colors.field.border = c;
        self
    }

    /// Finishes the builder and returns the [`Theme`].
    pub fn build(self) -> Theme {
        self.theme
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{mix_oklab, oklch};

    #[test]
    fn builder_overrides_cursor_and_preserves_other_tokens() {
        let base = Theme::light();
        assert_eq!(base.layout.cursor_interactive, Cursor::Pointer);

        let theme = Theme::builder("arrow", base.clone())
            .cursor_interactive(Cursor::Default)
            .build();

        assert_eq!(theme.layout.cursor_interactive, Cursor::Default);
        assert!((theme.layout.radius - base.layout.radius).abs() < f32::EPSILON);
        assert!(
            (theme.layout.disabled_opacity - base.layout.disabled_opacity).abs() < f32::EPSILON
        );
        assert_eq!(theme.colors.background, base.colors.background);
    }

    #[test]
    fn radius_cascades_to_field_radius_until_overridden() {
        let cascaded = Theme::builder("r", Theme::light()).radius(10.0).build();
        assert!((cascaded.layout.radius - 10.0).abs() < f32::EPSILON);
        assert!((cascaded.layout.field_radius - 15.0).abs() < f32::EPSILON);

        let overridden = Theme::builder("r2", Theme::light())
            .radius(10.0)
            .field_radius(4.0)
            .build();
        assert!((overridden.layout.radius - 10.0).abs() < f32::EPSILON);
        assert!((overridden.layout.field_radius - 4.0).abs() < f32::EPSILON);
    }

    #[test]
    fn customisation_tokens_flow_through_and_clamp() {
        let theme = Theme::builder("custom", Theme::light())
            .tabs_hover_opacity(2.0)
            .tooltip_cooldown_ms(250)
            .long_press_ms(350)
            .hover_fade_ms(0)
            .tooltip_delay_ms(50)
            .tooltip_close_delay_ms(75)
            .build();
        assert!((theme.layout.tabs_hover_opacity - 1.0).abs() < 1e-6);
        assert_eq!(theme.layout.tooltip_cooldown_ms, 250);
        assert_eq!(theme.layout.long_press_ms, 350);
        assert_eq!(theme.layout.hover_fade_ms, 0);
        assert_eq!(theme.layout.tooltip_delay_ms, 50);
        assert_eq!(theme.layout.tooltip_close_delay_ms, 75);

        let nan = Theme::builder("nan", Theme::light())
            .tabs_hover_opacity(f32::NAN)
            .build();
        assert!((nan.layout.tabs_hover_opacity - 0.7).abs() < f32::EPSILON);
    }

    #[test]
    fn overriding_foreground_recomputes_scrollbar() {
        let base = Theme::light();
        let foreground = oklch(0.30, 0.05, 120.0);
        let background = oklch(0.90, 0.01, 286.0);
        let theme = Theme::builder("brand", base.clone())
            .background(background)
            .foreground(foreground)
            .build();

        assert_eq!(theme.colors.scrollbar, with_alpha(foreground, 0.15));
        assert_eq!(theme.colors.background, background);
        assert_eq!(theme.colors.muted, base.colors.muted);
        assert_eq!(theme.colors.border, base.colors.border);
        assert_eq!(theme.colors.separator, base.colors.separator);
        assert_eq!(theme.colors.focus, base.colors.focus);
    }

    #[test]
    fn overriding_roles_preserves_mix_weights_and_linked_tokens() {
        let accent = oklch(0.55, 0.22, 295.0);
        let default_bg = oklch(0.90, 0.01, 286.0);
        let theme = Theme::builder("brand", Theme::light())
            .accent(accent)
            .role(ColorRole::Default, default_bg, oklch(0.20, 0.01, 286.0))
            .role(
                ColorRole::Success,
                oklch(0.55, 0.18, 145.0),
                oklch(1.0, 0.0, 0.0),
            )
            .build();

        assert_eq!(theme.colors.focus, accent);
        assert_eq!(theme.colors.field.background, default_bg);
        assert!((theme.colors.default.soft().a - 0.50).abs() < 1e-4);
        assert!((theme.colors.default.soft_hover().a - 0.60).abs() < 1e-4);
        assert!((theme.colors.success.soft().a - 0.15).abs() < 1e-4);
        assert_eq!(
            theme
                .colors
                .success
                .soft_foreground(theme.colors.foreground),
            mix_oklab(
                theme.colors.success.color,
                theme.colors.foreground,
                60.0 / 140.0
            )
        );
    }

    #[test]
    fn vibrant_palette_reweights_only_mixing_soft_foregrounds() {
        for base in [Theme::light(), Theme::dark()] {
            let plain = Theme::builder("plain", base.clone()).build();
            let vibrant = Theme::builder("vibrant", base.clone())
                .vibrant_palette(true)
                .build();
            assert!(!plain.colors.vibrant_palette());
            assert!(vibrant.colors.vibrant_palette());

            for role in [
                ColorRole::Accent,
                ColorRole::Success,
                ColorRole::Warning,
                ColorRole::Danger,
            ] {
                let r = vibrant.colors.role(role);
                assert_eq!(
                    r.soft_foreground(vibrant.colors.foreground),
                    mix_oklab(r.color, vibrant.colors.foreground, 0.08)
                );
                assert_ne!(
                    r.soft_foreground(vibrant.colors.foreground),
                    plain
                        .colors
                        .role(role)
                        .soft_foreground(plain.colors.foreground)
                );
            }
            assert_eq!(
                vibrant
                    .colors
                    .default
                    .soft_foreground(vibrant.colors.foreground),
                plain.colors.default.foreground
            );

            let off = Theme::builder("off", base)
                .vibrant_palette(true)
                .vibrant_palette(false)
                .build();
            assert!(!off.colors.vibrant_palette());
            assert_eq!(
                off.colors.accent.soft_foreground(off.colors.foreground),
                plain.colors.accent.soft_foreground(plain.colors.foreground)
            );
        }
    }
}
