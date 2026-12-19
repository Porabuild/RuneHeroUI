//! Component skin and token-resolution helpers mapping HeroUI v3 vocabularies
//! onto `rune-kit-core` types and [`rune::Color`] values.

use crate::core::{
    ChipVariant, Color as ColorRole, FieldVariant, Prominence, Size, Variant, mix_oklab, soft_mix,
};
use rune::Color;
use rune_kit_core::{ButtonSkin, ControlSize};

use crate::theme::builder::Theme;
use crate::theme::semantic::{RoleColor, black};

/// Maps a HeroUI v3 [`Size`] (`sm | md | lg`) onto [`ControlSize`].
pub const fn control_size(size: Size) -> ControlSize {
    match size {
        Size::Sm => ControlSize::Small,
        Size::Md => ControlSize::Regular,
        Size::Lg => ControlSize::Large,
    }
}

/// Returns the [`RoleColor`] backing a HeroUI v3 semantic [`ColorRole`].
pub fn role_color(theme: &Theme, color: ColorRole) -> &RoleColor {
    theme.colors.role(color)
}

/// Resolves the background fill for a container [`Prominence`].
pub fn surface_bg(theme: &Theme, prominence: Prominence) -> Color {
    match prominence {
        Prominence::Transparent => Color::TRANSPARENT,
        Prominence::Default => theme.colors.surface.background,
        Prominence::Secondary => theme.colors.surface_secondary,
        Prominence::Tertiary => theme.colors.surface_tertiary,
    }
}

/// Resolves the foreground ink for a container [`Prominence`].
pub fn surface_fg(theme: &Theme, prominence: Prominence) -> Color {
    match prominence {
        Prominence::Transparent | Prominence::Default => theme.colors.surface.foreground,
        Prominence::Secondary => theme.colors.surface_secondary_foreground(),
        Prominence::Tertiary => theme.colors.surface_tertiary_foreground(),
    }
}

/// Resolves the resting background fill for a form-control [`FieldVariant`].
pub fn field_bg(theme: &Theme, variant: FieldVariant) -> Color {
    match variant {
        FieldVariant::Primary => theme.colors.field.background,
        FieldVariant::Secondary => theme.colors.default.color,
    }
}

/// Resolves `(background, foreground)` for a HeroUI v3.2.7 `Chip` from its
/// [`ChipVariant`] and semantic [`ColorRole`].
///
/// Matches HeroUI v3.2.7's `.chip` cascade (and HeroGPUI's `chip.rs` /
/// `chip_deep.rs`): `Secondary` fills with `--default`, `Soft` fills with
/// `--role-soft`, and `Tertiary` clears `--chip-bg` with no border (all four
/// variants share one borderless box; older `chip-v3.png` captures predate that
/// removal).
pub fn chip_colors(theme: &Theme, variant: ChipVariant, color: ColorRole) -> (Color, Color) {
    let role = role_color(theme, color);
    let fg = theme.colors.foreground;
    match variant {
        ChipVariant::Primary => (role.color, role.foreground),
        ChipVariant::Secondary => (theme.colors.default.color, role.soft_foreground(fg)),
        ChipVariant::Tertiary => (Color::TRANSPARENT, role.soft_foreground(fg)),
        ChipVariant::Soft => (
            rune::theme::for_blend(role.soft(), theme.colors.surface.background),
            role.soft_foreground(fg),
        ),
    }
}

/// Resolves a [`ButtonSkin`] matching HeroUI v3.2.7 for all seven [`Variant`]s.
///
/// Translucent fills and hover overlays (`Outline` hover, `DangerSoft` fill and
/// hover) are resolved with [`rune::theme::for_blend`] over
/// `theme.colors.surface.background`.
pub fn button_skin(theme: &Theme, variant: Variant) -> ButtonSkin {
    let c = &theme.colors;
    let layout = &theme.layout;
    let solve = |color: Color| rune::theme::for_blend(color, c.surface.background);
    let disabled_opacity = layout.disabled_opacity;

    match variant {
        Variant::Primary => ButtonSkin {
            fill: c.accent.color,
            sheen: None,
            shadows: Vec::new(),
            ring: None,
            hover: c.accent.hover(),
            pressed: mix_oklab(c.accent.color, black(), 0.14),
            ink: c.accent.foreground,
            icon: c.accent.foreground,
            icon_hover: None,
            icon_pressed: None,
            disabled_opacity,
        },
        // Matches HeroUI v3.2.7 / HeroGPUI `button.rs:558-560`: `--button-secondary-fg`
        // resolves to `--accent-soft-foreground` in both light and dark modes
        // (older `button-dark-v3.png` captures predate that parity fix).
        Variant::Secondary => ButtonSkin {
            fill: c.default.color,
            sheen: None,
            shadows: Vec::new(),
            ring: None,
            hover: c.default.hover(),
            pressed: mix_oklab(c.default.color, c.default.foreground, 0.10),
            ink: c.accent.soft_foreground(c.foreground),
            icon: c.accent.soft_foreground(c.foreground),
            icon_hover: None,
            icon_pressed: None,
            disabled_opacity,
        },
        Variant::Tertiary => ButtonSkin {
            fill: c.default.color,
            sheen: None,
            shadows: Vec::new(),
            ring: None,
            hover: c.default.hover(),
            pressed: mix_oklab(c.default.color, c.default.foreground, 0.10),
            ink: c.foreground,
            icon: c.foreground,
            icon_hover: None,
            icon_pressed: None,
            disabled_opacity,
        },
        Variant::Outline => ButtonSkin {
            fill: Color::TRANSPARENT,
            sheen: None,
            shadows: Vec::new(),
            ring: Some((layout.border_width, c.border)),
            hover: solve(c.default.with_alpha(0.6)),
            pressed: c.default.color,
            ink: c.default.foreground,
            icon: c.default.foreground,
            icon_hover: None,
            icon_pressed: None,
            disabled_opacity,
        },
        Variant::Ghost => ButtonSkin {
            fill: Color::TRANSPARENT,
            sheen: None,
            shadows: Vec::new(),
            ring: None,
            hover: c.default.color,
            pressed: mix_oklab(c.default.color, c.default.foreground, 0.10),
            ink: c.default.foreground,
            icon: c.default.foreground,
            icon_hover: None,
            icon_pressed: None,
            disabled_opacity,
        },
        Variant::Danger => ButtonSkin {
            fill: c.danger.color,
            sheen: None,
            shadows: Vec::new(),
            ring: None,
            hover: c.danger.hover(),
            pressed: mix_oklab(c.danger.color, black(), 0.14),
            ink: c.danger.foreground,
            icon: c.danger.foreground,
            icon_hover: None,
            icon_pressed: None,
            disabled_opacity,
        },
        Variant::DangerSoft => ButtonSkin {
            fill: solve(c.danger.soft()),
            sheen: None,
            shadows: Vec::new(),
            ring: None,
            hover: solve(c.danger.soft_hover()),
            pressed: solve(soft_mix(c.danger.color, 0.28)),
            ink: c.danger.soft_foreground(c.foreground),
            icon: c.danger.soft_foreground(c.foreground),
            icon_hover: None,
            icon_pressed: None,
            disabled_opacity,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_seven_button_skins_match_heroui_v3() {
        for theme in [Theme::light(), Theme::dark()] {
            let c = &theme.colors;
            for variant in Variant::ALL {
                let skin = button_skin(&theme, variant);
                assert!(skin.sheen.is_none());
                assert!(skin.shadows.is_empty());
                assert!(
                    (skin.disabled_opacity - theme.layout.disabled_opacity).abs() < f32::EPSILON
                );
                assert_eq!(skin.ink, skin.icon);
                match variant {
                    Variant::Primary => {
                        assert_eq!(skin.fill, c.accent.color);
                        assert_eq!(skin.hover, c.accent.hover());
                        assert_eq!(skin.pressed, mix_oklab(c.accent.color, black(), 0.14));
                        assert_eq!(skin.ink, c.accent.foreground);
                        assert_eq!(skin.ring, None);
                    }
                    Variant::Secondary => {
                        assert_eq!(skin.fill, c.default.color);
                        assert_eq!(skin.hover, c.default.hover());
                        assert_eq!(
                            skin.pressed,
                            mix_oklab(c.default.color, c.default.foreground, 0.10)
                        );
                        assert_eq!(skin.ink, c.accent.soft_foreground(c.foreground));
                        assert_eq!(skin.ring, None);
                    }
                    Variant::Tertiary => {
                        assert_eq!(skin.fill, c.default.color);
                        assert_eq!(skin.hover, c.default.hover());
                        assert_eq!(
                            skin.pressed,
                            mix_oklab(c.default.color, c.default.foreground, 0.10)
                        );
                        assert_eq!(skin.ink, c.foreground);
                        assert_eq!(skin.ring, None);
                    }
                    Variant::Outline => {
                        assert_eq!(skin.fill, Color::TRANSPARENT);
                        assert_eq!(skin.ring, Some((theme.layout.border_width, c.border)));
                        assert!((skin.hover.a - 0.6).abs() < 1e-4);
                        assert_eq!(skin.pressed, c.default.color);
                        assert_eq!(skin.ink, c.default.foreground);
                    }
                    Variant::Ghost => {
                        assert_eq!(skin.fill, Color::TRANSPARENT);
                        assert_eq!(skin.ring, None);
                        assert_eq!(skin.hover, c.default.color);
                        assert_eq!(
                            skin.pressed,
                            mix_oklab(c.default.color, c.default.foreground, 0.10)
                        );
                        assert_eq!(skin.ink, c.default.foreground);
                    }
                    Variant::Danger => {
                        assert_eq!(skin.fill, c.danger.color);
                        assert_eq!(skin.hover, c.danger.hover());
                        assert_eq!(skin.pressed, mix_oklab(c.danger.color, black(), 0.14));
                        assert_eq!(skin.ink, c.danger.foreground);
                        assert_eq!(skin.ring, None);
                    }
                    Variant::DangerSoft => {
                        assert!((skin.fill.a - 0.15).abs() < 1e-4);
                        assert!((skin.hover.a - 0.20).abs() < 1e-4);
                        assert!((skin.pressed.a - 0.28).abs() < 1e-4);
                        assert_eq!(skin.ink, c.danger.soft_foreground(c.foreground));
                        assert_eq!(skin.ring, None);
                    }
                }
            }
        }
    }

    #[test]
    fn button_skin_pressed_differs_from_hover_and_fill_for_all_variants() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in Variant::ALL {
                let skin = button_skin(&theme, variant);
                assert_ne!(
                    skin.pressed, skin.hover,
                    "{variant:?} ({:?}) pressed must differ from hover",
                    theme.appearance
                );
                assert_ne!(
                    skin.pressed, skin.fill,
                    "{variant:?} ({:?}) pressed must differ from resting fill",
                    theme.appearance
                );
                if matches!(variant, Variant::Primary | Variant::Danger) {
                    assert!(
                        skin.pressed.to_oklab()[0] < skin.hover.to_oklab()[0],
                        "{variant:?} ({:?}) pressed must be darker than hover",
                        theme.appearance
                    );
                }
            }
        }
    }

    #[test]
    fn resolvers_map_heroui_vocabularies() {
        assert_eq!(control_size(Size::Sm), ControlSize::Small);
        assert_eq!(control_size(Size::Md), ControlSize::Regular);
        assert_eq!(control_size(Size::Lg), ControlSize::Large);

        let theme = Theme::light();
        assert_eq!(
            role_color(&theme, ColorRole::Accent).color,
            theme.colors.accent.color
        );
        assert_eq!(
            role_color(&theme, ColorRole::Danger).color,
            theme.colors.danger.color
        );
        assert_eq!(
            surface_bg(&theme, Prominence::Transparent),
            Color::TRANSPARENT
        );
        assert_eq!(
            surface_bg(&theme, Prominence::Default),
            theme.colors.surface.background
        );
        assert_eq!(
            surface_bg(&theme, Prominence::Secondary),
            theme.colors.surface_secondary
        );
        assert_eq!(
            surface_bg(&theme, Prominence::Tertiary),
            theme.colors.surface_tertiary
        );
        assert_eq!(
            surface_fg(&theme, Prominence::Default),
            theme.colors.surface.foreground
        );
        assert_eq!(
            field_bg(&theme, FieldVariant::Primary),
            theme.colors.field.background
        );
        assert_eq!(
            field_bg(&theme, FieldVariant::Secondary),
            theme.colors.default.color
        );

        let (soft_bg, soft_fg) = chip_colors(&theme, ChipVariant::Soft, ColorRole::Success);
        assert!((soft_bg.a - 0.15).abs() < 1e-4);
        assert_eq!(
            soft_fg,
            theme
                .colors
                .success
                .soft_foreground(theme.colors.foreground)
        );
        assert_eq!(
            chip_colors(&theme, ChipVariant::Tertiary, ColorRole::Warning).0,
            Color::TRANSPARENT
        );
    }
}
