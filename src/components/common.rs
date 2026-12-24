//! Shared helpers for RuneHeroUI component builders.
//!
//! All four component modules (`display`, `buttons`, `forms`, `overlays`) reuse
//! these helpers so token lookups, key scoping, sizing metrics, focus rings,
//! disabled dimming, and semantic role colors stay consistent.

use std::borrow::Cow;
use std::collections::HashSet;

use crate::core::{Color, Size};
use crate::theme::{HeroTokens, Theme, role_color};
use rune::{El, TextStyle};
use rune_kit::Kit;

/// Reads the active HeroUI [`HeroTokens`] from `k`, falling back to
/// [`Theme::light`] or [`Theme::dark`] matching `k.dark`.
pub fn hero_tokens(k: &Kit) -> Cow<'_, HeroTokens> {
    k.ext::<HeroTokens>()
}

/// Returns `Some(s)` if `s` contains non-whitespace characters, else `None`.
///
/// Used by builders so blank keys fall back cleanly to default scoping.
pub fn nonblank(s: impl Into<String>) -> Option<String> {
    let s = s.into();
    if s.trim().is_empty() { None } else { Some(s) }
}

/// Scopes a child element key beneath a component's base key (`"{base}/{child}"`).
pub fn scoped_key(base: &str, child: &str) -> String {
    format!("{base}/{child}")
}

/// Selected keys indexed once per build, so checking a row does not search the
/// whole selection again.
pub(crate) struct SelectedKeys<'a> {
    keys: Vec<&'a str>,
    index: Option<HashSet<&'a str>>,
}

impl<'a> SelectedKeys<'a> {
    /// Up to this many keys, comparing each one is cheaper than hashing.
    const LINEAR_MAX: usize = 8;

    pub(crate) fn new(keys: impl IntoIterator<Item = &'a str>) -> Self {
        let keys: Vec<&str> = keys.into_iter().collect();
        let index = (keys.len() > Self::LINEAR_MAX).then(|| keys.iter().copied().collect());
        Self { keys, index }
    }

    pub(crate) fn contains(&self, key: &str) -> bool {
        match &self.index {
            Some(index) => index.contains(key),
            None => self.keys.contains(&key),
        }
    }
}

/// Desktop control height in logical points for `size` (`32 / 36 / 40`).
pub fn control_height(size: Size) -> f32 {
    size.control_height()
}

/// Horizontal padding in logical points for HeroUI buttons (`12 / 16 / 16`).
pub fn button_px(size: Size) -> f32 {
    match size {
        Size::Sm => 12.0,
        Size::Md | Size::Lg => 16.0,
    }
}

/// Default leading/trailing icon size in logical points for controls (`14 / 16 / 18`).
pub fn control_icon_size(size: Size) -> f32 {
    match size {
        Size::Sm => 14.0,
        Size::Md => 16.0,
        Size::Lg => 18.0,
    }
}

/// Default icon-to-label gap in logical points for controls (`6 / 8 / 8`).
pub fn control_gap(size: Size) -> f32 {
    match size {
        Size::Sm => 6.0,
        Size::Md | Size::Lg => 8.0,
    }
}

/// Text style for a control at `size` (`12 / 14 / 16` pt).
pub fn control_font(k: &Kit, size: Size) -> TextStyle {
    match size {
        Size::Sm => k.ty.small,
        Size::Md => k.ty.ui,
        Size::Lg => TextStyle::new(16.0, 400.0).lh(24.0),
    }
}

/// Attaches the HeroUI keyboard focus ring to `el` with an explicit outer
/// `radius`, painting the ring immediately when `focused` is `true` (for
/// example under `State::Focus`).
pub fn apply_focus_ring(k: &Kit, el: El, radius: f32, focused: bool) -> El {
    let (width, offset) = match k.metrics.focus_ring {
        Some(m) => (m.width, m.offset),
        None => (2.0, hero_tokens(k).theme.layout.ring_offset_width),
    };
    k.focus_ring_state(el, width, offset, focused)
        .focus_ring_radius(radius)
}

/// Applies HeroUI's disabled layer opacity when `disabled` is `true`.
pub fn disabled_opacity(k: &Kit, el: El, disabled: bool) -> El {
    let alpha = hero_tokens(k).theme.layout.disabled_opacity;
    k.disabled_dim_alpha(el, disabled, alpha)
}

/// Resolves the semantic border color for `role` over `theme.colors.surface.background`.
///
/// `Color::Default` returns `theme.colors.border`; semantic roles return their
/// 28% alpha tint solved for the current blend mode, matching `to_kit`.
pub fn border_color_for_role(theme: &Theme, role: Color) -> rune::Color {
    if role == Color::Default {
        return theme.colors.border;
    }
    rune::theme::for_blend(
        role_color(theme, role).with_alpha(0.28),
        theme.colors.surface.background,
    )
}

/// Resolves the soft background fill (`--{role}-soft`) for `role`, solved for
/// the current blend mode over `theme.colors.surface.background`.
pub fn soft_bg_for_role(theme: &Theme, role: Color) -> rune::Color {
    rune::theme::for_blend(
        role_color(theme, role).soft(),
        theme.colors.surface.background,
    )
}

/// Resolves the soft foreground ink (`--{role}-soft-foreground`) for `role`.
pub fn soft_fg_for_role(theme: &Theme, role: Color) -> rune::Color {
    role_color(theme, role).soft_foreground(theme.colors.foreground)
}

#[cfg(test)]
mod tests {
    use crate::theme::kit;
    use rune::el;

    use super::*;

    #[test]
    fn key_helpers_filter_blanks_and_scope() {
        assert_eq!(nonblank(""), None);
        assert_eq!(nonblank("   \t\n"), None);
        assert_eq!(nonblank("save"), Some("save".to_owned()));
        assert_eq!(scoped_key("modal", "close"), "modal/close");
    }

    #[test]
    fn selected_keys_agree_with_a_linear_search_at_every_size() {
        for count in [0, 1, 8, 9, 40] {
            let mut keys: Vec<String> = (0..count).map(|i| format!("k{i}")).collect();
            keys.extend(keys.first().cloned());
            let selected = SelectedKeys::new(keys.iter().map(String::as_str));
            for probe in ["k0", "k7", "k8", "k9", "k39", "k40", "K0", ""] {
                assert_eq!(
                    selected.contains(probe),
                    keys.iter().any(|key| key == probe),
                    "{count} keys, probe `{probe}`"
                );
            }
        }
    }

    #[test]
    fn size_metrics_match_heroui_kit_adapter() {
        let k = kit(false);
        assert!((control_height(Size::Sm) - 32.0).abs() < f32::EPSILON);
        assert!((control_height(Size::Md) - 36.0).abs() < f32::EPSILON);
        assert!((control_height(Size::Lg) - 40.0).abs() < f32::EPSILON);

        assert!((button_px(Size::Sm) - 12.0).abs() < f32::EPSILON);
        assert!((button_px(Size::Md) - 16.0).abs() < f32::EPSILON);
        assert!((button_px(Size::Lg) - 16.0).abs() < f32::EPSILON);

        assert!((control_icon_size(Size::Sm) - 14.0).abs() < f32::EPSILON);
        assert!((control_icon_size(Size::Md) - 16.0).abs() < f32::EPSILON);
        assert!((control_icon_size(Size::Lg) - 18.0).abs() < f32::EPSILON);

        assert!((control_gap(Size::Sm) - 6.0).abs() < f32::EPSILON);
        assert!((control_gap(Size::Md) - 8.0).abs() < f32::EPSILON);
        assert!((control_gap(Size::Lg) - 8.0).abs() < f32::EPSILON);

        assert!((control_font(k, Size::Sm).size - 12.0).abs() < f32::EPSILON);
        assert!((control_font(k, Size::Md).size - 14.0).abs() < f32::EPSILON);
        assert!((control_font(k, Size::Lg).size - 16.0).abs() < f32::EPSILON);
    }

    #[test]
    fn token_and_role_color_helpers_resolve_cleanly() {
        let k = kit(true);
        let tokens = hero_tokens(k);
        assert!(tokens.theme.is_dark());
        let theme = &tokens.theme;

        assert_eq!(
            border_color_for_role(theme, Color::Default),
            theme.colors.border
        );
        assert_eq!(
            border_color_for_role(theme, Color::Danger),
            rune::theme::for_blend(
                role_color(theme, Color::Danger).with_alpha(0.28),
                theme.colors.surface.background,
            )
        );
        assert_eq!(
            soft_bg_for_role(theme, Color::Accent),
            rune::theme::for_blend(
                role_color(theme, Color::Accent).soft(),
                theme.colors.surface.background,
            )
        );
        rune::theme::with_blend(true, || {
            assert!((border_color_for_role(theme, Color::Danger).a - 0.28).abs() < 1e-4);
            assert!((soft_bg_for_role(theme, Color::Accent).a - 0.12).abs() < 1e-4);
            let light = hero_tokens(kit(false));
            assert!((soft_bg_for_role(&light.theme, Color::Accent).a - 0.15).abs() < 1e-4);
        });
        assert_eq!(
            soft_fg_for_role(theme, Color::Success),
            role_color(theme, Color::Success).soft_foreground(theme.colors.foreground)
        );

        let _focused = apply_focus_ring(k, el(), 12.0, true);
        let _unfocused = apply_focus_ring(k, el(), 12.0, false);
        let _disabled = disabled_opacity(k, el(), true);
        let _enabled = disabled_opacity(k, el(), false);
    }
}
