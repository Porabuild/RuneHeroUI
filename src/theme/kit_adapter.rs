//! Adapter mapping a HeroUI v3 [`Theme`] onto Rune's [`Kit`] and [`KitTheme`].
//!
//! [`to_kit`] translates semantic colors, layout metrics, shadows, typography,
//! motion, and the Lucide [`crate::theme::icons::kit_glyphs`] table onto [`Kit`],
//! attaching [`HeroTokens`] via [`Kit::with_ext`] so HeroUI-native components
//! read full HeroUI tokens without forking `rune-kit`.

use std::sync::OnceLock;

use crate::core::with_alpha;
use rune::{Anim, Color, Curve, Easing, Shadow, Spring, TextStyle};
use rune_kit_core::{
    AccordionMetrics, BadgeMetrics, ButtonMetrics, BySize, CalloutMetrics, CheckboxColors,
    CheckboxMetrics, ControlSize, DialogMetrics, Elevation, FieldMetrics, FocusRingMetrics,
    IconButtonMetrics, KeybindMetrics, Kit, KitExt, KitExtensions, KitTheme, MenuCheckPlacement,
    MenuMetrics, Metrics, Motion, PopoverMetrics, PopupRowMetrics, ProgressMetrics, RadioLook,
    Radius, SegmentedLook, SegmentedMetrics, SelectMetrics, StandardSwitchMetrics, StateColors,
    SwitchLook, SwitchMetrics, TabStripMetrics, TextAreaMetrics, TextRole, TextRoles, Type,
};

use crate::theme::builder::Theme;
use crate::theme::icons::kit_glyphs;
use crate::theme::semantic::{RoleColor, black, white};

/// Typed HeroUI v3 token payload carried inside [`Kit::extensions`].
///
/// Components read the active HeroUI [`Theme`] via `kit.ext::<HeroTokens>()`.
/// When a plain `rune-kit` [`Kit`] has no attached override, [`KitExt::derive`]
/// falls back to [`Theme::dark`] or [`Theme::light`] matching `kit.dark`.
#[derive(Clone, Debug, PartialEq)]
pub struct HeroTokens {
    /// The full HeroUI v3 [`Theme`] attached to the [`Kit`].
    pub theme: Theme,
}

impl KitExt for HeroTokens {
    fn derive(kit: &Kit) -> Self {
        HeroTokens {
            theme: if kit.dark {
                Theme::dark()
            } else {
                Theme::light()
            },
        }
    }
}

/// Returns the cached default HeroUI v3 [`Kit`] for `dark`, resolved for the
/// current thread's blend mode (`rune::theme::blends_srgb`).
///
/// Retrieve this inside view construction rather than caching it across a
/// blend-mode switch.
pub fn kit(dark: bool) -> &'static Kit {
    static KITS: [[OnceLock<Kit>; 2]; 2] = [const { [const { OnceLock::new() }; 2] }; 2];
    let srgb = rune::theme::blends_srgb();
    KITS[usize::from(dark)][usize::from(srgb)].get_or_init(|| {
        rune::theme::with_blend(srgb, || {
            let theme = if dark { Theme::dark() } else { Theme::light() };
            to_kit(&theme)
        })
    })
}

/// Wraps a single [`Theme`] in a subtree-scoped [`KitTheme`].
///
/// The returned [`KitTheme`] keeps `theme` regardless of [`rune_kit_core::KitEnv::dark`]
/// while still rebuilding translucent colors and shadows for `env.srgb_blend`.
pub fn kit_theme(theme: Theme) -> KitTheme {
    KitTheme::new(move |_env| to_kit(&theme))
}

/// Wraps a `(light, dark)` [`Theme`] pair in a [`KitTheme`] that follows
/// [`rune_kit_core::KitEnv::dark`] and [`rune_kit_core::KitEnv::srgb_blend`].
pub fn kit_theme_pair(light: Theme, dark: Theme) -> KitTheme {
    KitTheme::new(move |env| {
        if env.dark {
            to_kit(&dark)
        } else {
            to_kit(&light)
        }
    })
}

/// Maps a HeroUI v3 [`Theme`] onto a [`Kit`] with [`HeroTokens`] attached.
///
/// Translucent palette entries and elevation shadows are resolved through
/// [`rune::theme::for_blend`] over `theme.colors.surface.background`, matching
/// Rune's blend-mode contract in both sRGB and linear-light windows.
pub fn to_kit(theme: &Theme) -> Kit {
    let dark = theme.is_dark();
    let colors = &theme.colors;
    let layout = &theme.layout;
    let blend = colors.surface.background;
    let solve = |c: Color| rune::theme::for_blend(c, blend);

    let state = |role: &RoleColor| StateColors {
        bg: solve(role.soft()),
        fg: role.soft_foreground(colors.foreground),
        border: solve(role.with_alpha(0.28)),
        icon: role.color,
    };

    // Straight-alpha overlays painted with `Kit::on` against accent surfaces
    // intentionally bypass `solve` and follow `accent.foreground` polarity.
    let contrast_hover = with_alpha(colors.accent.foreground, 0.10);
    let contrast_pressed = with_alpha(colors.accent.foreground, 0.16);

    let palette = rune_kit_core::Palette {
        page: colors.background,
        bg_base: blend,
        bg_deep: colors.background_secondary(),
        layer_01: colors.surface.background,
        layer_02: colors.surface_secondary,
        layer_03: colors.surface_tertiary,
        // `layer_04` backs the unchecked `Switch` track in `rune-kit-core`.
        // Light mode uses `--separator` (`#e4e4e7`) so the white thumb pops;
        // dark mode lifts one step above `--default` (`#2e2e31`).
        layer_04: if dark {
            colors.default.hover()
        } else {
            colors.separator
        },
        bg_inverse: colors.background_inverse(),
        // `rune-kit` pairs `BadgeVariant::Accent` with `(bg_accent, text_contrast)`
        // and `ButtonVariant::Contrast` with `(bg_contrast, text_contrast)`.
        // Align both to `colors.accent` so custom OKLCH accents (e.g. Emerald
        // light) agree with HeroUI `Primary` ink via `readable_color`.
        bg_contrast: colors.accent.color,
        bg_button_neutral: colors.default.color,
        bg_icon_button_contrast: colors.accent.color,
        bg_accent: colors.accent.color,
        submit_highlight: Color::WHITE.alpha(0.0),
        submit_hover: with_alpha(colors.accent.foreground, 0.10),
        submit_fg: colors.accent.foreground,
        submit_icon: colors.accent.foreground,

        text_base: colors.foreground,
        text_muted: colors.muted,
        text_faint: solve(with_alpha(colors.muted, 0.75)),
        text_inverse: colors.background,
        text_contrast: colors.accent.foreground,
        text_accent: colors.accent.soft_foreground(colors.foreground),

        icon_base: colors.foreground,
        icon_muted: colors.muted,
        icon_faint: solve(with_alpha(colors.muted, 0.75)),
        icon_inverse: colors.background,
        icon_contrast: colors.accent.foreground,
        icon_accent: colors.accent.color,

        border_muted: colors.separator,
        border_base: colors.border,
        border_strong: colors.border_secondary(),
        border_focus: colors.focus,

        hover: solve(with_alpha(colors.foreground, 0.06)),
        pressed: solve(with_alpha(colors.foreground, 0.12)),
        contrast_hover,
        contrast_pressed,
        scrim: solve(colors.backdrop),
        depth_top: Color::WHITE,
        depth_bottom: Color::WHITE.alpha(0.0),
        white: white(),
        black: black(),
        knob: white(),
        knob_on: white(),

        success: state(&colors.success),
        warning: state(&colors.warning),
        danger: state(&colors.danger),
        info: state(&colors.accent),

        surface_base: colors.surface.background,
        surface_weak: colors.surface_secondary,
        surface_hover: colors.surface.hover(),
        surface_raised: colors.overlay.background,
        surface_raised_base: colors.overlay.background,
        surface_raised_hover: colors.overlay.hover(),
        surface_float: colors.overlay.background,
        surface_disabled: solve(with_alpha(colors.default.color, layout.disabled_opacity)),
        border_weak: colors.separator,
        border_hover: colors.border_secondary(),
        border_active: colors.focus,
        border_disabled: solve(with_alpha(colors.border, layout.disabled_opacity)),
        text_strong: colors.foreground,
        text_weak: colors.muted,
        text_invert_strong: colors.background,
        icon_weaker: colors.muted,
        std_border: colors.border,
        std_icon: colors.foreground,
        std_icon_invert: colors.background,
        std_icon_strong: colors.foreground,
        std_text: colors.foreground,
    };

    let solve_shadow = |s: &Shadow| Shadow {
        color: solve(s.color),
        ..*s
    };
    let mut overlay: Vec<Shadow> = layout.overlay_shadow.iter().map(solve_shadow).collect();
    if let Some(hairline) = layout.overlay_hairline {
        // Front-to-back CSS order: the 1 pt inset highlight sits on top.
        overlay.insert(
            0,
            Shadow {
                spread: 1.0,
                color: solve(hairline),
                inset: true,
                ..Shadow::default()
            },
        );
    }
    let raised: Vec<Shadow> = layout.surface_shadow.iter().map(solve_shadow).collect();
    let field: Vec<Shadow> = layout.field_shadow.iter().map(solve_shadow).collect();
    let mut elevation = Elevation::default().with_input(field);
    elevation.raised = raised.clone();
    elevation.floating = overlay.clone();
    elevation.overlay = overlay.clone();
    elevation.elements = raised;
    elevation.md = overlay;
    elevation.knob = if dark {
        Vec::new()
    } else {
        vec![solve_shadow(&Shadow {
            y: 1.0,
            blur: 2.0,
            color: Color::BLACK.alpha(0.12),
            ..Shadow::default()
        })]
    };

    let ty = Type {
        ui: TextStyle::new(14.0, 400.0).lh(20.0),
        ui_medium: TextStyle::new(14.0, 500.0).lh(20.0),
        ui_compact: TextStyle::new(14.0, 400.0).lh(16.0),
        small: TextStyle::new(12.0, 400.0).lh(16.0),
        small_medium: TextStyle::new(12.0, 500.0).lh(16.0),
        body: TextStyle::new(14.0, 400.0).lh(21.0),
        body_medium: TextStyle::new(14.0, 500.0).lh(21.0),
        text_small: TextStyle::new(13.0, 400.0).lh(19.5),
        text_small_medium: TextStyle::new(13.0, 500.0).lh(19.5),
        text_xsmall: TextStyle::new(12.0, 400.0).lh(16.0),
        text_xsmall_medium: TextStyle::new(12.0, 500.0).lh(16.0),
        mono: TextStyle::new(12.0, 400.0).mono().lh(18.0),
    };

    let radius = Radius {
        xs: layout.capped(layout.radius_xs()),
        sm: layout.capped(layout.radius_sm()),
        md: layout.capped(layout.radius_md()),
        lg: layout.capped(layout.radius_lg()),
        xl: layout.capped(layout.radius_xl()),
    };

    let hover_fade = if layout.hover_fade_ms == 0 {
        Anim::INSTANT
    } else {
        Anim::new(Curve::tween(
            layout.hover_fade_ms as f32 / 1000.0,
            Easing::EASE_OUT,
        ))
    };
    let motion = Motion {
        control: Spring::new(0.18, 0.0),
        overlay: Spring::new(0.20, 0.0),
        disclosure: Spring::new(0.26, 0.0),
        hover: Some((hover_fade, hover_fade)),
        press: None,
    };

    let roles = TextRoles::default()
        .with(TextRole::Meta, colors.muted)
        .with(TextRole::Link, colors.link)
        .with(
            TextRole::Added,
            colors.success.soft_foreground(colors.foreground),
        )
        .with(
            TextRole::Removed,
            colors.danger.soft_foreground(colors.foreground),
        )
        .with(
            TextRole::Error,
            colors.danger.soft_foreground(colors.foreground),
        );

    let mut kit = Kit {
        dark,
        c: palette,
        elevation,
        glyph: kit_glyphs(),
        ty,
        radius,
        motion,
        blend_over: Some(blend),
        ring: None,
        invalid_text: false,
        segments_fit_labels: false,
        popover_escape: true,
        forced: None,
        metrics: Metrics::default(),
        roles,
        extensions: KitExtensions::new(),
    };

    let hairline_border_width = if layout.overlay_hairline.is_some() {
        layout.border_width
    } else {
        0.0
    };
    let hairline_border_color = layout.overlay_hairline.map(solve);

    let control_fill_unchecked = if dark {
        colors.default.color
    } else {
        colors.field.background
    };
    let control_border_unchecked = if dark {
        colors.border_tertiary()
    } else {
        colors.border_secondary()
    };
    let switch_look = SwitchLook {
        track_border: if dark { layout.border_width } else { 0.0 },
        track_border_off: colors.border_secondary(),
        track_border_on: Color::TRANSPARENT,
        ..SwitchLook::flat(&kit)
    };
    let radio_look = RadioLook {
        size: 18.0,
        dot_size: 8.0,
        border_width: layout.border_width,
        unchecked_fill: Some(control_fill_unchecked),
        unchecked_border: Some(control_border_unchecked),
        checked_fill: Some(colors.accent.color),
        checked_border: Some(colors.accent.color),
        dot_fill: Some(colors.accent.foreground),
        ..RadioLook::flat(&kit)
    };
    let segmented_look = SegmentedLook {
        track_fill: colors.default.color,
        indicator_fill: colors.segment.background,
        active_ink: colors.segment.foreground,
        inactive_ink: colors.muted,
        ..SegmentedLook::flat(&kit)
    };
    let text_area_style = TextStyle {
        line_height: 20.0,
        ..kit.ty.ui
    };
    let keybind_label = kit.ty.small_medium;

    let m = &mut kit.metrics;
    m.button = Some(BySize {
        mini: ButtonMetrics {
            height: 28.0,
            padding_x: 10.0,
            radius: 14.0,
            icon: 12.0,
        },
        small: ButtonMetrics {
            height: 32.0,
            padding_x: 12.0,
            radius: 16.0,
            icon: 14.0,
        },
        regular: ButtonMetrics {
            height: 36.0,
            padding_x: 16.0,
            radius: 18.0,
            icon: 16.0,
        },
        large: ButtonMetrics {
            height: 40.0,
            padding_x: 16.0,
            radius: 20.0,
            icon: 18.0,
        },
        extra_large: ButtonMetrics {
            height: 44.0,
            padding_x: 20.0,
            radius: 22.0,
            icon: 20.0,
        },
    });
    m.icon_button = Some(BySize {
        mini: IconButtonMetrics {
            size: 28.0,
            radius: 14.0,
            icon: 12.0,
        },
        small: IconButtonMetrics {
            size: 32.0,
            radius: 16.0,
            icon: 14.0,
        },
        regular: IconButtonMetrics {
            size: 36.0,
            radius: 18.0,
            icon: 16.0,
        },
        large: IconButtonMetrics {
            size: 40.0,
            radius: 20.0,
            icon: 18.0,
        },
        extra_large: IconButtonMetrics {
            size: 44.0,
            radius: 22.0,
            icon: 20.0,
        },
    });
    m.switch = Some(BySize {
        mini: SwitchMetrics {
            track_width: 28.0,
            track_height: 16.0,
            knob_width: 12.0,
            knob_height: 12.0,
            inset: 2.0,
        },
        small: SwitchMetrics {
            track_width: 32.0,
            track_height: 20.0,
            knob_width: 16.0,
            knob_height: 16.0,
            inset: 2.0,
        },
        regular: SwitchMetrics {
            track_width: 40.0,
            track_height: 24.0,
            knob_width: 20.0,
            knob_height: 20.0,
            inset: 2.0,
        },
        large: SwitchMetrics {
            track_width: 48.0,
            track_height: 28.0,
            knob_width: 24.0,
            knob_height: 24.0,
            inset: 2.0,
        },
        extra_large: SwitchMetrics {
            track_width: 56.0,
            track_height: 32.0,
            knob_width: 28.0,
            knob_height: 28.0,
            inset: 2.0,
        },
    });
    m.switch_look = Some(switch_look);
    m.field = Some(FieldMetrics {
        height: 36.0,
        large_height: 40.0,
        padding_x: 12.0,
        radius: layout.capped(layout.field_radius),
        focus_width: 2.0,
        focus_offset: layout.ring_offset_width,
    });
    m.text_area = Some(TextAreaMetrics {
        style: text_area_style,
        padding: 12.0,
    });
    m.focus_ring = Some(FocusRingMetrics {
        width: 2.0,
        offset: layout.ring_offset_width,
    });
    m.checkbox = Some(CheckboxColors {
        fill: colors.accent.color,
        border: colors.accent.color,
        mark: colors.accent.foreground,
        unchecked_fill: Some(control_fill_unchecked),
        unchecked_border: Some(control_border_unchecked),
        size: 18.0,
        radius: layout.capped(layout.radius_md()),
        border_width: layout.border_width,
    });
    m.checkbox_metrics = Some(CheckboxMetrics {
        gap: 10.0,
        text_gap: 2.0,
        label_line_height: 20.0,
        description_line_height: 16.0,
    });
    m.radio_look = Some(radio_look);
    m.segmented = Some(SegmentedMetrics {
        height: 36.0,
        padding_x: 12.0,
        radius: layout.capped(layout.radius_xl()),
        inset: 4.0,
        gap: 2.0,
    });
    m.segmented_look = Some(segmented_look);
    m.disclosure_header_height = Some(44.0);
    m.progress = Some(ProgressMetrics {
        height: 8.0,
        border_width: 0.0,
        track_radius: 999.0,
        fill_radius: 999.0,
    });
    m.divider_thickness = Some(layout.border_width);
    m.keybind = Some(KeybindMetrics {
        height: 20.0,
        padding_x: 6.0,
        radius: layout.capped(layout.radius_md()),
        border_width: layout.border_width,
        border_color: colors.border,
        label: keybind_label,
        fill: Some(colors.default.color),
        text_color: Some(colors.muted),
    });
    m.text_area_min_height = Some(80.0);
    m.standard_switch = Some(StandardSwitchMetrics {
        track_width: 40.0,
        track_height: 24.0,
        thumb: 20.0,
        inset: 2.0,
    });
    m.badge = Some(BadgeMetrics {
        height: 20.0,
        padding_x: 8.0,
        radius: 999.0,
        border_width: 0.0,
    });
    m.callout = Some(CalloutMetrics {
        padding_x: 16.0,
        padding_y: 12.0,
        gap: 12.0,
        radius: layout.capped(layout.radius_xl()),
        border_width: layout.border_width,
        neutral_fill: Some(colors.surface.background),
        neutral_border: Some(colors.border),
    });
    m.accordion = Some(AccordionMetrics {
        radius: layout.capped(layout.radius_xl()),
        border_width: 0.0,
        border_color: Some(colors.separator),
        header_padding_x: 16.0,
        header_padding_y: 12.0,
        gap: 0.0,
        chevron: true,
        header_fill: Some(colors.surface.background),
        content_fill: Some(colors.surface.background),
    });
    m.tab_strip = Some(TabStripMetrics {
        radius: layout.capped(layout.radius_lg()),
    });
    m.dialog = Some(DialogMetrics {
        radius: layout.capped(layout.radius_2xl()),
        padding: 24.0,
        title: Some(TextStyle::new(18.0, 600.0).lh(24.0)),
        fill: Some(colors.overlay.background),
        border_width: hairline_border_width,
        border_color: hairline_border_color,
        close_button_size: Some(ControlSize::Small),
    });
    m.popup_row = Some(PopupRowMetrics {
        height: 32.0,
        radius: layout.capped(layout.radius_lg()),
        selected_fill: Some(solve(colors.accent.soft())),
    });
    m.select = Some(SelectMetrics {
        chevron: 16.0,
        chevron_box: 20.0,
    });
    m.popover = Some(PopoverMetrics {
        min_width: 200.0,
        max_width: 360.0,
        border_width: hairline_border_width,
        border_color: hairline_border_color,
    });
    m.menu = Some(MenuMetrics {
        padding: 4.0,
        standard_padding: 4.0,
        separator_above: 4.0,
        separator_below: 4.0,
        standard_separator_above: 4.0,
        standard_separator_below: 4.0,
        standard_inner_border: hairline_border_width,
        border_width: hairline_border_width,
        border_color: hairline_border_color,
        fill: Some(colors.overlay.background),
        check_placement: MenuCheckPlacement::Trailing,
        check_color: Some(colors.overlay.foreground),
        selected_fill: Some(solve(colors.default.soft())),
    });

    kit.set_ext(HeroTokens {
        theme: theme.clone(),
    });
    kit
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use crate::core::oklch;
    use rune_kit_core::KitEnv;

    use super::*;
    use crate::theme::icons::IconName;

    #[test]
    fn hero_tokens_ext_attaches_and_derives_fallback() {
        let neutral_light = Kit::neutral(false);
        let neutral_dark = Kit::neutral(true);
        assert!(matches!(neutral_light.ext::<HeroTokens>(), Cow::Owned(_)));
        assert!(!neutral_light.ext::<HeroTokens>().theme.is_dark());
        assert!(neutral_dark.ext::<HeroTokens>().theme.is_dark());
        assert_eq!(
            neutral_light.ext::<HeroTokens>().theme.colors.background,
            Theme::light().colors.background
        );
        assert_eq!(
            neutral_dark.ext::<HeroTokens>().theme.colors.background,
            Theme::dark().colors.background
        );

        let custom = Theme::builder("ocean", Theme::light())
            .accent(oklch(0.55, 0.2, 220.0))
            .build();
        let k = to_kit(&custom);
        let ext = k.ext::<HeroTokens>();
        assert!(matches!(ext, Cow::Borrowed(_)));
        assert_eq!(&*ext.theme.id, "ocean");
        assert_eq!(ext.theme.colors.accent.color, custom.colors.accent.color);
    }

    #[test]
    fn kit_singleton_and_blend_modes_work() {
        for dark in [false, true] {
            let srgb = rune::theme::with_blend(true, || kit(dark));
            let linear = rune::theme::with_blend(false, || kit(dark));
            assert_eq!(srgb.dark, dark);
            assert_eq!(linear.dark, dark);
            assert!(std::ptr::eq(kit(dark), srgb));

            let authored = with_alpha(srgb.c.text_base, 0.06);
            assert_eq!(srgb.c.hover, authored);
            assert_eq!(
                linear.c.hover,
                rune::theme::srgb_equivalent(authored, linear.c.bg_base)
            );
            assert_ne!(linear.c.hover.a, authored.a);

            if !dark {
                assert_eq!(srgb.elevation.raised.len(), 3);
                assert_eq!(srgb.elevation.overlay.len(), 3);
                assert_eq!(srgb.elevation.input().len(), 3);
                assert!(srgb.metrics.dialog.unwrap().border_width == 0.0);
            } else {
                assert!(srgb.elevation.raised.is_empty());
                assert!(srgb.elevation.input().is_empty());
                assert_eq!(srgb.elevation.overlay.len(), 1);
                assert!(srgb.elevation.overlay[0].inset);
                assert!((srgb.metrics.dialog.unwrap().border_width - 1.0).abs() < f32::EPSILON);
            }
        }
    }

    #[test]
    fn kit_theme_and_kit_theme_pair_follow_env() {
        let light = Theme::builder("brand-light", Theme::light())
            .accent(oklch(0.60, 0.20, 260.0))
            .build();
        let dark = Theme::builder("brand-dark", Theme::dark())
            .accent(oklch(0.70, 0.18, 150.0))
            .build();

        let single = kit_theme(light.clone());
        let env_light = KitEnv::new(false);
        let env_dark = KitEnv::new(true);
        assert_eq!(
            &*single.kit(&env_light).ext::<HeroTokens>().theme.id,
            "brand-light"
        );
        assert_eq!(
            &*single.kit(&env_dark).ext::<HeroTokens>().theme.id,
            "brand-light"
        );

        let pair = kit_theme_pair(light.clone(), dark.clone());
        let built_light = pair.kit(&env_light);
        let built_dark = pair.kit(&env_dark);
        assert!(!built_light.dark);
        assert!(built_dark.dark);
        assert_eq!(
            built_light.ext::<HeroTokens>().theme.colors.accent.color,
            light.colors.accent.color
        );
        assert_eq!(
            built_dark.ext::<HeroTokens>().theme.colors.accent.color,
            dark.colors.accent.color
        );

        let linear_dark = pair.kit(&env_dark.srgb_blend(false));
        assert_ne!(linear_dark.c.hover.a, built_dark.c.hover.a);
    }

    #[test]
    fn metrics_and_glyphs_match_heroui_v3_and_lucide_catalog() {
        let k = kit(false);
        assert!(k.popover_escape);
        assert!(!k.invalid_text);
        assert!(k.metrics.button.is_some());
        assert!(k.metrics.icon_button.is_some());
        assert!(k.metrics.switch.is_some());
        assert!(!k.metrics.switch_look.unwrap().sheen);
        assert!(k.metrics.field.is_some());
        assert!(k.metrics.text_area.is_some());
        assert!(k.metrics.focus_ring.is_some());
        assert!(k.metrics.checkbox.is_some());
        assert!(k.metrics.checkbox_metrics.is_some());
        assert!(k.metrics.radio_look.is_some());
        assert!(k.metrics.segmented.is_some());
        assert!(k.metrics.segmented_look.unwrap().flat);
        assert!(k.metrics.badge.is_some());
        assert!(k.metrics.callout.is_some());
        assert!(k.metrics.dialog.is_some());
        assert!(k.metrics.popover.is_some());
        assert!(k.metrics.menu.is_some());
        assert!(k.metrics.select.is_some());
        assert!(k.metrics.progress.is_some());
        assert!(k.metrics.accordion.unwrap().chevron);
        assert!(k.metrics.tab_strip.is_some());
        assert!(k.metrics.keybind.is_some());

        let buttons = k.metrics.button.unwrap();
        assert!((buttons.get(ControlSize::Small).height - 32.0).abs() < f32::EPSILON);
        assert!((buttons.get(ControlSize::Regular).height - 36.0).abs() < f32::EPSILON);
        assert!((buttons.get(ControlSize::Large).height - 40.0).abs() < f32::EPSILON);

        let g = k.glyph;
        let slots = [
            g.check,
            g.check_small,
            g.chevron_down,
            g.chevron_up,
            g.caret_right,
            g.triangle_down,
            g.triangle_right,
            g.close,
            g.clear,
            g.copy,
            g.search,
            g.lock,
            g.eye,
            g.eye_off,
            g.circle_x,
            g.dash,
        ];
        assert_eq!(IconName::ALL.len(), 245);
        for &variant in IconName::ALL {
            let icon = variant.to_rune_icon();
            assert!(!icon.body.is_empty(), "{} body is empty", icon.name);
            assert!((icon.view - 24.0).abs() < f32::EPSILON);
            assert!(!icon.body.contains("<svg"));
            assert!(!icon.body.contains("<g"));
            assert!(!icon.body.contains("<!--"));
            assert!(icon.body.contains("stroke=") || icon.body.contains("fill="));
        }
        for slot in slots {
            assert!(IconName::from_name(slot.name).is_some());
        }
    }

    #[test]
    fn custom_accent_contrast_matches_across_badge_and_buttons() {
        let emerald = Theme::builder("emerald", Theme::light())
            .accent(oklch(0.60, 0.17, 156.0))
            .build();
        let k = to_kit(&emerald);
        let accent = &emerald.colors.accent;
        // `readable_color` picks black on Emerald light; every rune-kit accent
        // surface/ink pair must agree with HeroUI `Primary`.
        assert_eq!(accent.foreground, Color::BLACK);
        assert_eq!(k.c.bg_accent, accent.color);
        assert_eq!(k.c.bg_contrast, accent.color);
        assert_eq!(k.c.bg_icon_button_contrast, accent.color);
        assert_eq!(k.c.text_contrast, accent.foreground);
        assert_eq!(k.c.icon_contrast, accent.foreground);
        assert_eq!(k.c.submit_fg, accent.foreground);
        assert_eq!(k.c.submit_icon, accent.foreground);
        assert_eq!(k.c.contrast_hover, with_alpha(accent.foreground, 0.10));
        assert_eq!(k.c.contrast_pressed, with_alpha(accent.foreground, 0.16));
        assert_eq!(k.c.submit_hover, with_alpha(accent.foreground, 0.10));
    }

    #[test]
    fn unchecked_controls_have_distinct_dark_and_light_contrast() {
        let dark_theme = Theme::dark();
        let dark_kit = to_kit(&dark_theme);
        let cb = dark_kit.metrics.checkbox.unwrap();
        let radio = dark_kit.metrics.radio_look.unwrap();
        let sw = dark_kit.metrics.switch_look.unwrap();
        assert_eq!(cb.unchecked_fill, Some(dark_theme.colors.default.color));
        assert_eq!(
            cb.unchecked_border,
            Some(dark_theme.colors.border_tertiary())
        );
        assert_eq!(radio.unchecked_fill, cb.unchecked_fill);
        assert_eq!(radio.unchecked_border, cb.unchecked_border);
        assert!(
            cb.unchecked_border.unwrap().to_oklab()[0] > dark_theme.colors.border.to_oklab()[0]
        );
        assert!(
            dark_kit.c.layer_04.to_oklab()[0] > dark_theme.colors.surface.background.to_oklab()[0]
        );
        assert!((sw.track_border - dark_theme.layout.border_width).abs() < f32::EPSILON);
        assert!((sw.track_border_on.a - 0.0).abs() < f32::EPSILON);

        let light_theme = Theme::light();
        let light_kit = to_kit(&light_theme);
        let light_sw = light_kit.metrics.switch_look.unwrap();
        assert!((light_sw.track_border - 0.0).abs() < f32::EPSILON);
        assert_eq!(light_kit.c.layer_04, light_theme.colors.separator);
        assert_eq!(
            light_kit.metrics.checkbox.unwrap().unchecked_border,
            Some(light_theme.colors.border_secondary())
        );
    }
}
