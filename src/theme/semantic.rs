//! Semantic color tokens — a faithful port of HeroUI v3.2.7's
//! `packages/styles/themes/default/variables.css`.
//!
//! Every base value below is transcribed verbatim from that stylesheet in
//! `oklch()`. Derived tokens (`*-hover`, `*-soft`, `background-secondary`,
//! `separator-secondary`, …) are computed with the same
//! `color-mix(in oklab, …)` weights so a RuneHeroUI theme and a HeroUI theme
//! resolve to identical pixels.
//!
//! **Color space:** [`rune::Color`] stores **linear sRGB** channels with
//! straight alpha. Every base token and mix helper in this module operates
//! directly in linear sRGB / OKLab with no double gamma encode/decode.

use crate::core::{Color as ColorRole, mix_oklab, oklch, soft_mix, with_alpha};
use rune::Color;

// ---------------------------------------------------------------------------
// Base colors — identical in light and dark ("do not change between modes")
// ---------------------------------------------------------------------------

/// `--white: oklch(100% 0 0)`
pub fn white() -> Color {
    oklch(1.0, 0.0, 0.0)
}

/// `--black: oklch(0% 0 0)`
pub fn black() -> Color {
    oklch(0.0, 0.0, 0.0)
}

/// `--snow: oklch(0.9911 0 0)`
pub fn snow() -> Color {
    oklch(0.9911, 0.0, 0.0)
}

/// `--eclipse: oklch(0.2103 0.0059 285.89)`
pub fn eclipse() -> Color {
    oklch(0.2103, 0.0059, 285.89)
}

/// How a role resolves `--role-soft-foreground`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SoftForeground {
    /// `--default-soft-foreground: var(--default-foreground)`
    RoleForeground,
    /// `color-mix(in oklab, var(--role) C%, var(--foreground) F%)`. CSS
    /// normalises the weights, so the role contributes `C / (C + F)`.
    Mix {
        /// Weight of the role color (`C`).
        color: f32,
        /// Weight of the page foreground (`F`).
        foreground: f32,
    },
}

/// A semantic color role (`accent`, `default`, `success`, `warning`, `danger`).
///
/// v3 removed numbered scales; a role carries only its base value and readable
/// foreground, and every other shade is derived.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoleColor {
    /// e.g. `--accent`.
    pub color: Color,
    /// e.g. `--accent-foreground`.
    pub foreground: Color,
    /// Weight of `foreground` in the `*-hover` mix. `0.10` for the status and
    /// accent roles, `0.04` for `default`.
    pub hover_mix: f32,
    /// An explicit `*-hover`, in place of the `hover_mix` derivation.
    ///
    /// Upstream derives every hover shade by mixing the role toward its own
    /// foreground, which moves a dark accent lighter and a light one darker.
    /// A design system whose hover moves the other way — or to an unrelated
    /// value — has no weight that expresses it, so it can name the color
    /// instead. Set through [`RoleColor::with_hover`].
    hover_override: Option<Color>,
    /// Share of the role color in `*-soft`, over transparent.
    soft_mix: f32,
    /// Share of the role color in `*-soft-hover`.
    soft_hover_mix: f32,
    /// How `*-soft-foreground` resolves.
    soft_foreground: SoftForeground,
    /// `[data-vibrant-palette="true"]` (variables.css:317-330): the opt-in
    /// palette reweights every mixing role's `*-soft-foreground` to
    /// `92%` role over `8%` page foreground, in both appearances. Roles that
    /// resolve to [`SoftForeground::RoleForeground`] (`default`) are untouched,
    /// exactly as upstream leaves `--default-soft-foreground` alone.
    vibrant_palette: bool,
}

impl RoleColor {
    /// Creates a role from its base color and on-color foreground, with the
    /// default hover, soft, and soft-foreground mixes.
    pub fn new(color: Color, foreground: Color) -> Self {
        Self {
            color,
            foreground,
            hover_mix: 0.10,
            hover_override: None,
            soft_mix: 0.15,
            soft_hover_mix: 0.20,
            soft_foreground: SoftForeground::Mix {
                color: 70.0,
                foreground: 30.0,
            },
            vibrant_palette: false,
        }
    }

    /// Sets the foreground mix weight for `*-hover` (`default` uses `0.04`).
    ///
    /// Ignored once [`RoleColor::with_hover`] has named the shade outright.
    pub fn with_hover_mix(mut self, hover_mix: f32) -> Self {
        self.hover_mix = hover_mix;
        self
    }

    /// Replaces the derived `*-hover` shade with an explicit color.
    ///
    /// Leaves `*-soft-hover` alone: that shade is an alpha of the role over
    /// transparent and does not mix the foreground in.
    pub fn with_hover(mut self, hover: Color) -> Self {
        self.hover_override = Some(hover);
        self
    }

    /// The explicit `*-hover`, when one was named.
    pub fn hover_override(&self) -> Option<Color> {
        self.hover_override
    }

    /// Sets the shares of the role color in `--role-soft` and
    /// `--role-soft-hover` (`default` sits at 50/60, the rest at 15/20 in
    /// light and 12/16 in dark for the cooler roles).
    pub fn with_soft_mix(mut self, soft: f32, soft_hover: f32) -> Self {
        self.soft_mix = soft;
        self.soft_hover_mix = soft_hover;
        self
    }

    /// `--role-soft-foreground: color-mix(in oklab, var(--role) C%, var(--foreground) F%)`
    pub fn with_soft_foreground_mix(mut self, color: f32, foreground: f32) -> Self {
        self.soft_foreground = SoftForeground::Mix { color, foreground };
        self
    }

    /// Opts this role into `[data-vibrant-palette="true"]`. Set through
    /// [`crate::theme::ThemeBuilder::vibrant_palette`], which fans the flag out over
    /// every mixing role at once, the way the attribute selector does.
    pub fn with_vibrant_palette(mut self, vibrant: bool) -> Self {
        self.vibrant_palette = vibrant;
        self
    }

    /// Whether this role resolves its soft foreground with the vibrant weights.
    pub fn is_vibrant_palette(&self) -> bool {
        self.vibrant_palette
    }

    /// `--default-soft-foreground: var(--default-foreground)`
    pub fn with_soft_foreground_role(mut self) -> Self {
        self.soft_foreground = SoftForeground::RoleForeground;
        self
    }

    /// `--color-accent-hover: color-mix(in oklab, var(--accent) 90%, var(--accent-foreground) 10%)`
    ///
    /// [`RoleColor::with_hover`] replaces this derivation with a named color.
    pub fn hover(&self) -> Color {
        self.hover_override
            .unwrap_or_else(|| mix_oklab(self.color, self.foreground, self.hover_mix))
    }

    /// `--color-accent-soft: color-mix(in oklab, var(--accent) 15%, transparent)`
    pub fn soft(&self) -> Color {
        soft_mix(self.color, self.soft_mix)
    }

    /// `--color-accent-soft-hover: color-mix(in oklab, var(--accent) 20%, transparent)`
    pub fn soft_hover(&self) -> Color {
        soft_mix(self.color, self.soft_hover_mix)
    }

    /// `--color-accent-soft-foreground: color-mix(in oklab, var(--accent) 70%, var(--foreground) 30%)`
    ///
    /// The mixing roles blend against the page foreground, so pass the live
    /// `ThemeColors::foreground` — a `ThemeBuilder::foreground` override then
    /// flows through without rebuilding the theme.
    pub fn soft_foreground(&self, page_foreground: Color) -> Color {
        match self.soft_foreground {
            SoftForeground::RoleForeground => self.foreground,
            // variables.css:318-321 (light) / :326-329 (dark): the vibrant
            // palette replaces the per-role weights with one 92/8 mix.
            SoftForeground::Mix { .. } if self.vibrant_palette => {
                mix_oklab(self.color, page_foreground, 8.0 / 100.0)
            }
            SoftForeground::Mix { color, foreground } => {
                // `mix_oklab`'s `t` is the weight of its *second* argument, so
                // the page foreground's normalised share goes here.
                mix_oklab(
                    self.color,
                    page_foreground,
                    foreground / (color + foreground),
                )
            }
        }
    }

    /// Returns the role color with the given straight alpha.
    pub fn with_alpha(&self, alpha: f32) -> Color {
        with_alpha(self.color, alpha)
    }
}

/// A layered container color: `surface`, `overlay`, or `segment`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceColor {
    /// The container background.
    pub background: Color,
    /// The foreground drawn on the background.
    pub foreground: Color,
}

impl SurfaceColor {
    /// `--surface-hover: color-mix(in oklab, var(--surface) 92%, var(--surface-foreground) 8%)`
    pub fn hover(&self) -> Color {
        mix_oklab(self.background, self.foreground, 0.08)
    }
}

/// Form-field tokens. v3 keeps these separate from buttons so inputs can be
/// styled independently.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct FieldColors {
    /// `--field-background`
    pub background: Color,
    /// `--field-foreground`
    pub foreground: Color,
    /// `--field-placeholder`
    pub placeholder: Color,
    /// `--field-border` — `transparent` by default.
    pub border: Color,
}

impl FieldColors {
    /// `--color-field-hover: color-mix(in oklab, var(--field-background) 90%, var(--field-foreground) 2%)`
    ///
    /// CSS normalises the 90/2 weights, so the foreground contributes 2/92.
    pub fn hover(&self) -> Color {
        mix_oklab(self.background, self.foreground, 2.0 / 92.0)
    }

    /// `--color-field-focus: var(--field-background)`
    pub fn focus(&self) -> Color {
        self.background
    }

    /// `--field-border-hover: color-mix(in oklab, var(--field-border) 88%, var(--field-foreground) 10%)`
    ///
    /// The weights sum to 98, which CSS normalises, so the foreground
    /// contributes 10/98.
    pub fn border_hover(&self) -> Color {
        mix_oklab(self.border, self.foreground, 10.0 / 98.0)
    }

    /// `--field-border-focus: color-mix(in oklab, var(--field-border) 74%, var(--field-foreground) 22%)`
    pub fn border_focus(&self) -> Color {
        mix_oklab(self.border, self.foreground, 22.0 / 96.0)
    }
}

/// All semantic color tokens of one appearance.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ThemeColors {
    // -- base ---------------------------------------------------------------
    /// `--background`
    pub background: Color,
    /// `--foreground`
    pub foreground: Color,
    /// `--muted` — de-emphasised body text and icons.
    pub muted: Color,
    /// `--scrollbar: var(--scrollbar-thumb)`
    pub scrollbar: Color,

    // -- containers ---------------------------------------------------------
    /// `--surface` / `--surface-foreground` — non-floating components
    /// (cards, accordions, disclosure groups).
    pub surface: SurfaceColor,
    /// `--surface-secondary`
    pub surface_secondary: Color,
    /// `--surface-tertiary`
    pub surface_tertiary: Color,
    /// `--overlay` / `--overlay-foreground` — floating components
    /// (tooltips, popovers, modals, menus).
    pub overlay: SurfaceColor,
    /// `--segment` / `--segment-foreground` — selected segment of a
    /// segmented control (tabs, toggle groups).
    pub segment: SurfaceColor,

    // -- roles --------------------------------------------------------------
    /// `--default` — the neutral backbone of the system.
    pub default: RoleColor,
    /// `--accent` — the brand color (v2 `primary`).
    pub accent: RoleColor,
    /// `--success`
    pub success: RoleColor,
    /// `--warning`
    pub warning: RoleColor,
    /// `--danger`
    pub danger: RoleColor,

    // -- fields -------------------------------------------------------------
    /// The form-field colors (`--field-*`).
    pub field: FieldColors,

    // -- misc ---------------------------------------------------------------
    /// `--border`
    pub border: Color,
    /// `--separator`
    pub separator: Color,
    /// `--focus`
    pub focus: Color,
    /// `--link`
    pub link: Color,
    /// `--backdrop` — the scrim behind modals and drawers.
    pub backdrop: Color,
}

impl ThemeColors {
    /// Whether `[data-vibrant-palette="true"]` is enabled (variables.css:317-330).
    ///
    /// The flag lives on each mixing [`RoleColor`]; `accent` answers for all.
    pub fn vibrant_palette(&self) -> bool {
        self.accent.is_vibrant_palette()
    }

    /// Fans `[data-vibrant-palette="true"]` out over the roles the selector
    /// lists: accent, success, warning, and danger. `default` keeps
    /// `--default-soft-foreground`.
    pub fn set_vibrant_palette(&mut self, vibrant: bool) {
        self.accent = self.accent.with_vibrant_palette(vibrant);
        self.success = self.success.with_vibrant_palette(vibrant);
        self.warning = self.warning.with_vibrant_palette(vibrant);
        self.danger = self.danger.with_vibrant_palette(vibrant);
    }

    // -- derived backgrounds ------------------------------------------------

    /// `color-mix(in oklab, var(--background) 96%, var(--foreground) 4%)`
    pub fn background_secondary(&self) -> Color {
        mix_oklab(self.background, self.foreground, 0.04)
    }

    /// `color-mix(in oklab, var(--background) 92%, var(--foreground) 8%)`
    pub fn background_tertiary(&self) -> Color {
        mix_oklab(self.background, self.foreground, 0.08)
    }

    /// `--color-background-inverse: var(--foreground)`
    pub fn background_inverse(&self) -> Color {
        self.foreground
    }

    // -- derived separators -------------------------------------------------

    /// `color-mix(in oklab, var(--surface) 85%, var(--surface-foreground) 15%)`
    pub fn separator_secondary(&self) -> Color {
        mix_oklab(self.surface.background, self.surface.foreground, 0.15)
    }

    /// `color-mix(in oklab, var(--surface) 81%, var(--surface-foreground) 19%)`
    pub fn separator_tertiary(&self) -> Color {
        mix_oklab(self.surface.background, self.surface.foreground, 0.19)
    }

    // -- derived borders ----------------------------------------------------

    /// `--border-secondary: color-mix(in oklab, var(--surface) 78%, var(--surface-foreground) 22%)`
    pub fn border_secondary(&self) -> Color {
        mix_oklab(self.surface.background, self.surface.foreground, 0.22)
    }

    /// `--border-tertiary: color-mix(in oklab, var(--surface) 66%, var(--surface-foreground) 34%)`
    pub fn border_tertiary(&self) -> Color {
        mix_oklab(self.surface.background, self.surface.foreground, 0.34)
    }

    /// `--surface-secondary-foreground: var(--foreground)`
    pub fn surface_secondary_foreground(&self) -> Color {
        self.foreground
    }

    /// `--surface-tertiary-foreground: var(--foreground)`
    pub fn surface_tertiary_foreground(&self) -> Color {
        self.foreground
    }

    /// The tokens of one semantic color role.
    pub fn role(&self, role: ColorRole) -> &RoleColor {
        match role {
            ColorRole::Default => &self.default,
            ColorRole::Accent => &self.accent,
            ColorRole::Success => &self.success,
            ColorRole::Warning => &self.warning,
            ColorRole::Danger => &self.danger,
        }
    }

    /// Mutable access to one role's tokens, for [`crate::theme::ThemeBuilder`].
    pub(crate) fn role_mut(&mut self, role: ColorRole) -> &mut RoleColor {
        match role {
            ColorRole::Default => &mut self.default,
            ColorRole::Accent => &mut self.accent,
            ColorRole::Success => &mut self.success,
            ColorRole::Warning => &mut self.warning,
            ColorRole::Danger => &mut self.danger,
        }
    }

    // -- light --------------------------------------------------------------

    /// The built-in HeroUI v3.2.7 light palette.
    pub fn light() -> Self {
        let foreground = eclipse();
        let muted = oklch(0.5517, 0.0138, 285.94);
        let accent = RoleColor::new(oklch(0.6204, 0.195, 253.83), snow())
            .with_soft_mix(0.15, 0.20)
            .with_soft_foreground_mix(70.0, 30.0);
        Self {
            background: oklch(0.9702, 0.0, 0.0),
            foreground,
            muted,
            scrollbar: with_alpha(foreground, 0.15),

            surface: SurfaceColor {
                background: white(),
                foreground,
            },
            surface_secondary: oklch(0.9524, 0.0013, 286.37),
            surface_tertiary: oklch(0.9373, 0.0013, 286.37),
            overlay: SurfaceColor {
                background: white(),
                foreground,
            },
            segment: SurfaceColor {
                background: white(),
                foreground: eclipse(),
            },

            default: RoleColor::new(oklch(0.94, 0.001, 286.375), eclipse())
                .with_hover_mix(0.04)
                .with_soft_mix(0.50, 0.60)
                .with_soft_foreground_role(),
            accent,
            success: RoleColor::new(oklch(0.7329, 0.1935, 150.81), eclipse())
                .with_soft_foreground_mix(80.0, 60.0),
            warning: RoleColor::new(oklch(0.7819, 0.1585, 72.33), eclipse())
                .with_soft_foreground_mix(80.0, 70.0),
            danger: RoleColor::new(oklch(0.6532, 0.2328, 25.74), snow())
                .with_soft_foreground_mix(70.0, 40.0),

            field: FieldColors {
                background: white(),
                foreground: oklch(0.2103, 0.0059, 285.89),
                placeholder: muted,
                border: with_alpha(black(), 0.0),
            },

            border: oklch(0.9, 0.004, 286.32),
            separator: oklch(0.92, 0.004, 286.32),
            focus: accent.color,
            link: foreground,
            backdrop: with_alpha(black(), 0.5),
        }
    }

    // -- dark ---------------------------------------------------------------

    /// The built-in HeroUI v3.2.7 dark palette.
    pub fn dark() -> Self {
        let foreground = snow();
        let muted = oklch(0.705, 0.015, 286.067);
        let accent = RoleColor::new(oklch(0.6204, 0.195, 253.83), snow())
            .with_soft_mix(0.12, 0.16)
            .with_soft_foreground_mix(80.0, 30.0);
        let default = RoleColor::new(oklch(0.274, 0.006, 286.033), snow())
            .with_hover_mix(0.04)
            .with_soft_mix(0.50, 0.60)
            .with_soft_foreground_role();
        Self {
            background: oklch(0.12, 0.005, 285.823),
            foreground,
            muted,
            scrollbar: with_alpha(foreground, 0.15),

            surface: SurfaceColor {
                background: oklch(0.2103, 0.0059, 285.89),
                foreground,
            },
            surface_secondary: oklch(0.257, 0.0037, 286.14),
            surface_tertiary: oklch(0.2721, 0.0024, 247.91),
            // `--overlay` equals `--surface` in dark mode; the inset hairline
            // separates floating panels from the surface beneath.
            overlay: SurfaceColor {
                background: oklch(0.2103, 0.0059, 285.89),
                foreground,
            },
            segment: SurfaceColor {
                background: oklch(0.3964, 0.01, 285.93),
                foreground,
            },

            default,
            accent,
            success: RoleColor::new(oklch(0.7329, 0.1935, 150.81), eclipse())
                .with_soft_mix(0.12, 0.16)
                .with_soft_foreground_mix(80.0, 30.0),
            warning: RoleColor::new(oklch(0.8203, 0.1388, 76.34), eclipse())
                .with_soft_mix(0.12, 0.16)
                .with_soft_foreground_mix(80.0, 30.0),
            danger: RoleColor::new(oklch(0.594, 0.1967, 24.63), snow())
                .with_soft_foreground_mix(80.0, 30.0),

            field: FieldColors {
                background: oklch(0.2103, 0.0059, 285.89),
                foreground,
                placeholder: muted,
                border: with_alpha(black(), 0.0),
            },

            border: oklch(0.28, 0.006, 286.033),
            separator: oklch(0.25, 0.006, 286.033),
            focus: accent.color,
            link: foreground,
            backdrop: with_alpha(black(), 0.6),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb8(c: Color) -> (u8, u8, u8) {
        let enc = |v: f32| (rune::theme::srgb_encode(v.clamp(0.0, 1.0)) * 255.0).round() as u8;
        (enc(c.r), enc(c.g), enc(c.b))
    }

    #[test]
    fn explicit_role_hover_replaces_derived_mix() {
        let stock = ThemeColors::light();
        let derived = stock.accent.hover();
        let named = Color::srgb_u8(15, 70, 210);
        let role = stock.accent.with_hover(named);
        assert_ne!(rgb8(derived), rgb8(named), "the fixture must differ");
        assert_eq!(rgb8(role.hover()), rgb8(named));
        assert_eq!(role.hover_override(), Some(named));
        assert_eq!(rgb8(role.soft()), rgb8(stock.accent.soft()));
        assert_eq!(rgb8(role.soft_hover()), rgb8(stock.accent.soft_hover()));
        assert_eq!(rgb8(role.color), rgb8(stock.accent.color));
    }

    #[test]
    fn named_role_hover_outranks_hover_mix_in_either_order() {
        let base = ThemeColors::light().accent;
        let named = Color::srgb_u8(180, 90, 20);
        assert_eq!(
            rgb8(base.with_hover(named).with_hover_mix(0.5).hover()),
            rgb8(named)
        );
        assert_eq!(
            rgb8(base.with_hover_mix(0.5).with_hover(named).hover()),
            rgb8(named)
        );
    }

    #[test]
    fn scrollbar_tracks_foreground_at_fifteen_percent() {
        let light = ThemeColors::light();
        let dark = ThemeColors::dark();
        assert_eq!(light.scrollbar, with_alpha(light.foreground, 0.15));
        assert_eq!(dark.scrollbar, with_alpha(dark.foreground, 0.15));
    }

    #[test]
    fn soft_matrix_matches_pinned_stylesheet() {
        let light = ThemeColors::light();
        let dark = ThemeColors::dark();
        for (colors, role_name, soft, soft_hover, foreground) in [
            (&light, "default", 0.50_f32, 0.60_f32, None),
            (&light, "accent", 0.15, 0.20, Some((70.0_f32, 30.0_f32))),
            (&light, "success", 0.15, 0.20, Some((80.0, 60.0))),
            (&light, "warning", 0.15, 0.20, Some((80.0, 70.0))),
            (&light, "danger", 0.15, 0.20, Some((70.0, 40.0))),
            (&dark, "default", 0.50, 0.60, None),
            (&dark, "accent", 0.12, 0.16, Some((80.0, 30.0))),
            (&dark, "success", 0.12, 0.16, Some((80.0, 30.0))),
            (&dark, "warning", 0.12, 0.16, Some((80.0, 30.0))),
            (&dark, "danger", 0.15, 0.20, Some((80.0, 30.0))),
        ] {
            let role = colors.role(ColorRole::from_token(role_name).unwrap());
            assert!(
                (role.soft().a - soft).abs() < 1e-4,
                "{role_name} soft alpha"
            );
            assert!(
                (role.soft_hover().a - soft_hover).abs() < 1e-4,
                "{role_name} soft-hover alpha"
            );
            match foreground {
                Some((color, page)) => assert_eq!(
                    role.soft_foreground(colors.foreground),
                    mix_oklab(role.color, colors.foreground, page / (color + page)),
                    "{role_name} soft-foreground mix"
                ),
                None => assert_eq!(
                    role.soft_foreground(colors.foreground),
                    role.foreground,
                    "{role_name} soft-foreground follows the role"
                ),
            }
        }
    }

    #[test]
    fn every_token_resolves_to_stylesheet_pixels() {
        type Pick = fn(&ThemeColors) -> Color;
        type Row = (&'static str, Pick, (u8, u8, u8, f32), (u8, u8, u8, f32));
        #[rustfmt::skip]
        let table: &[Row] = &[
            ("accent", |c| c.accent.color, (4, 133, 247, 1.00), (4, 133, 247, 1.00)),
            ("accent_foreground", |c| c.accent.foreground, (252, 252, 252, 1.00), (252, 252, 252, 1.00)),
            ("accent_hover", |c| c.accent.hover(), (53, 146, 249, 1.00), (53, 146, 249, 1.00)),
            ("accent_soft", |c| c.accent.soft(), (4, 133, 247, 0.15), (4, 133, 247, 0.12)),
            ("accent_soft_foreground", |c| c.accent.soft_foreground(c.foreground), (30, 99, 174, 1.00), (97, 168, 251, 1.00)),
            ("backdrop", |c| c.backdrop, (0, 0, 0, 0.50), (0, 0, 0, 0.60)),
            ("background", |c| c.background, (245, 245, 245, 1.00), (6, 6, 7, 1.00)),
            ("background_inverse", |c| c.background_inverse(), (24, 24, 27, 1.00), (252, 252, 252, 1.00)),
            ("background_secondary", |c| c.background_secondary(), (235, 235, 235, 1.00), (12, 12, 14, 1.00)),
            ("background_tertiary", |c| c.background_tertiary(), (225, 225, 225, 1.00), (19, 19, 22, 1.00)),
            ("border", |c| c.border, (221, 222, 224, 1.00), (40, 40, 44, 1.00)),
            ("border_secondary", |c| c.border_secondary(), (198, 198, 199, 1.00), (67, 67, 69, 1.00)),
            ("border_tertiary", |c| c.border_tertiary(), (168, 168, 169, 1.00), (92, 92, 95, 1.00)),
            ("danger", |c| c.danger.color, (255, 56, 60, 1.00), (219, 59, 62, 1.00)),
            ("danger_foreground", |c| c.danger.foreground, (252, 252, 252, 1.00), (252, 252, 252, 1.00)),
            ("danger_hover", |c| c.danger.hover(), (255, 85, 81, 1.00), (225, 84, 81, 1.00)),
            ("danger_soft", |c| c.danger.soft(), (255, 56, 60, 0.15), (219, 59, 62, 0.15)),
            ("danger_soft_foreground", |c| c.danger.soft_foreground(c.foreground), (164, 53, 51, 1.00), (235, 120, 114, 1.00)),
            ("default", |c| c.default.color, (235, 235, 236, 1.00), (39, 39, 42, 1.00)),
            ("default_foreground", |c| c.default.foreground, (24, 24, 27, 1.00), (252, 252, 252, 1.00)),
            ("default_hover", |c| c.default.hover(), (225, 225, 226, 1.00), (46, 46, 49, 1.00)),
            ("default_soft", |c| c.default.soft(), (235, 235, 235, 0.50), (39, 39, 42, 0.50)),
            ("default_soft_foreground", |c| c.default.soft_foreground(c.foreground), (24, 24, 27, 1.00), (252, 252, 252, 1.00)),
            ("field_background", |c| c.field.background, (255, 255, 255, 1.00), (24, 24, 27, 1.00)),
            ("field_foreground", |c| c.field.foreground, (24, 24, 27, 1.00), (252, 252, 252, 1.00)),
            ("field_placeholder", |c| c.field.placeholder, (113, 113, 122, 1.00), (159, 159, 169, 1.00)),
            ("focus", |c| c.focus, (4, 133, 247, 1.00), (4, 133, 247, 1.00)),
            ("foreground", |c| c.foreground, (24, 24, 27, 1.00), (252, 252, 252, 1.00)),
            ("link", |c| c.link, (24, 24, 27, 1.00), (252, 252, 252, 1.00)),
            ("muted", |c| c.muted, (113, 113, 122, 1.00), (159, 159, 169, 1.00)),
            ("overlay", |c| c.overlay.background, (255, 255, 255, 1.00), (24, 24, 27, 1.00)),
            ("overlay_foreground", |c| c.overlay.foreground, (24, 24, 27, 1.00), (252, 252, 252, 1.00)),
            ("scrollbar", |c| c.scrollbar, (24, 24, 27, 0.15), (255, 255, 255, 0.15)),
            ("segment", |c| c.segment.background, (255, 255, 255, 1.00), (70, 70, 76, 1.00)),
            ("segment_foreground", |c| c.segment.foreground, (24, 24, 27, 1.00), (252, 252, 252, 1.00)),
            ("separator", |c| c.separator, (228, 228, 231, 1.00), (33, 33, 36, 1.00)),
            ("separator_secondary", |c| c.separator_secondary(), (216, 216, 216, 1.00), (52, 52, 55, 1.00)),
            ("separator_tertiary", |c| c.separator_tertiary(), (205, 205, 206, 1.00), (60, 60, 63, 1.00)),
            ("success", |c| c.success.color, (23, 201, 100, 1.00), (23, 201, 100, 1.00)),
            ("success_foreground", |c| c.success.foreground, (24, 24, 27, 1.00), (24, 24, 27, 1.00)),
            ("success_hover", |c| c.success.hover(), (33, 181, 93, 1.00), (33, 181, 93, 1.00)),
            ("success_soft", |c| c.success.soft(), (23, 201, 100, 0.15), (23, 201, 100, 0.12)),
            ("success_soft_foreground", |c| c.success.soft_foreground(c.foreground), (43, 119, 69, 1.00), (116, 216, 143, 1.00)),
            ("surface", |c| c.surface.background, (255, 255, 255, 1.00), (24, 24, 27, 1.00)),
            ("surface_foreground", |c| c.surface.foreground, (24, 24, 27, 1.00), (252, 252, 252, 1.00)),
            ("surface_hover", |c| c.surface.hover(), (234, 234, 234, 1.00), (39, 39, 42, 1.00)),
            ("surface_secondary", |c| c.surface_secondary, (239, 239, 240, 1.00), (35, 35, 37, 1.00)),
            ("surface_tertiary", |c| c.surface_tertiary, (234, 234, 235, 1.00), (38, 39, 40, 1.00)),
            ("warning", |c| c.warning.color, (245, 165, 36, 1.00), (247, 183, 80, 1.00)),
            ("warning_foreground", |c| c.warning.foreground, (24, 24, 27, 1.00), (24, 24, 27, 1.00)),
            ("warning_hover", |c| c.warning.hover(), (220, 150, 42, 1.00), (222, 165, 76, 1.00)),
            ("warning_soft", |c| c.warning.soft(), (245, 165, 36, 0.15), (247, 183, 80, 0.12)),
            ("warning_soft_foreground", |c| c.warning.soft_foreground(c.foreground), (133, 95, 46, 1.00), (249, 203, 134, 1.00)),
        ];
        for (name, pick, light, dark) in table {
            for (mode, c, want) in [
                ("light", ThemeColors::light(), light),
                ("dark", ThemeColors::dark(), dark),
            ] {
                let got = pick(&c);
                let (r, g, b) = rgb8(got);
                let slack = (2.0 / want.3).ceil() as i32;
                let near = |a: u8, b: u8| (a as i32 - b as i32).abs() <= slack;
                assert!(
                    near(r, want.0)
                        && near(g, want.1)
                        && near(b, want.2)
                        && (got.a - want.3).abs() < 0.011,
                    "{name} ({mode}) resolved to ({r}, {g}, {b}, {:.3}), upstream resolves ({}, {}, {}, {:.3})",
                    got.a,
                    want.0,
                    want.1,
                    want.2,
                    want.3
                );
            }
        }
    }

    #[test]
    fn custom_foreground_stays_live_in_soft_foreground_mix() {
        let base = ThemeColors::light();
        let custom = ThemeColors {
            foreground: oklch(0.30, 0.05, 120.0),
            ..base
        };
        assert_eq!(
            custom.accent.soft_foreground(custom.foreground),
            mix_oklab(custom.accent.color, custom.foreground, 0.30)
        );
        assert_ne!(
            custom.accent.soft_foreground(custom.foreground),
            base.accent.soft_foreground(base.foreground)
        );
        assert_eq!(
            custom.default.soft_foreground(custom.foreground),
            custom.default.foreground
        );
    }

    #[test]
    fn derived_ladders_and_surface_invariants_hold() {
        let light = ThemeColors::light();
        let steps = [
            light.separator_secondary(),
            light.border_secondary(),
            light.border_tertiary(),
        ];
        for pair in steps.windows(2) {
            assert!(
                pair[1].to_oklab()[0] < pair[0].to_oklab()[0],
                "each border step is darker than the last on a light surface"
            );
        }
        assert!(light.background.to_oklab()[0] > light.background_secondary().to_oklab()[0]);
        assert!(
            light.background_secondary().to_oklab()[0] > light.background_tertiary().to_oklab()[0]
        );
        assert_eq!(light.surface_secondary_foreground(), light.foreground);
        assert_eq!(light.surface_tertiary_foreground(), light.foreground);
        assert_eq!(light.field.focus(), light.field.background);
        assert_ne!(light.field.border_hover(), light.field.border);
        assert_ne!(light.field.border_focus(), light.field.border_hover());

        let dark = ThemeColors::dark();
        assert_eq!(dark.surface.background, dark.overlay.background);
        assert!(dark.background.to_oklab()[0] < dark.surface.background.to_oklab()[0]);
    }
}
