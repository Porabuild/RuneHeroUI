//! HeroUI v3 form, selection, input, and progress components built on `rune-kit`
//! and `rune-headless`.
//!
//! Non-overlay form builders follow `rune-kit` conventions (`.key(...)`,
//! `.state(State)`, callbacks mutating `&mut S`, disabled controls dropping
//! handlers, finishing in `.build(&k) -> El`) while reading HeroUI v3 semantic
//! tokens through [`crate::components::common::hero_tokens`].

mod checkbox;
mod field;
mod fieldset;
mod form;
mod input;
mod input_group;
mod input_otp;
mod list_box;
mod number_field;
mod progress;
mod radio;
mod search_field;
mod slider;
mod switch;

pub use checkbox::{Checkbox, CheckboxGroup, CheckboxItem};
pub use field::{Description, Field, FieldError, Label};
pub use fieldset::{
    Fieldset, FieldsetActions, FieldsetDescription, FieldsetFieldGroup, FieldsetLegend,
};
pub use form::Form;
pub use input::{Input, TextArea};
pub use input_group::InputGroup;
pub use input_otp::InputOtp;
pub use list_box::{ListBox, ListBoxItem, ListBoxSection};
pub use number_field::{NumberField, NumberFieldState};
pub use progress::{Meter, ProgressBar};
pub use radio::{RadioGroup, RadioItem};
pub use search_field::SearchField;
pub use slider::Slider;
pub use switch::Switch;

use crate::core::{Color, FieldVariant, Size};
use crate::theme::{Theme, field_bg, role_color};
use rune::{El, Shadow, TextStyle};
use rune_kit::{FieldMetrics, Kit, State, TextAreaMetrics};

use crate::components::common::{apply_focus_ring, control_height, disabled_opacity, hero_tokens};

/// Resolves the solid active fill color for form controls (`Switch`, `Checkbox`,
/// `Radio`, `Slider`, `ProgressBar`, `Meter`).
///
/// `Color::Default` uses `theme.colors.foreground` so neutral selected controls
/// remain clearly legible against track/field backgrounds.
pub(crate) fn active_role_fill(theme: &Theme, role: Color) -> rune::Color {
    match role {
        Color::Default => theme.colors.foreground,
        other => role_color(theme, other).color,
    }
}

/// Resolves the contrasting ink (check mark, dot, indicator glyph) painted over
/// [`active_role_fill`].
pub(crate) fn active_role_fg(theme: &Theme, role: Color) -> rune::Color {
    match role {
        Color::Default => theme.colors.background,
        other => role_color(theme, other).foreground,
    }
}

/// Maps a HeroUI [`Size`] onto the horizontal padding used inside text fields.
pub(crate) fn field_padding_x(size: Size) -> f32 {
    match size {
        Size::Sm => 10.0,
        Size::Md => 12.0,
        Size::Lg => 14.0,
    }
}

/// Maps a HeroUI [`Size`] onto the control's text style (`12 / 14 / 16` pt).
pub(crate) fn field_text_style(k: &Kit, size: Size) -> TextStyle {
    match size {
        Size::Sm => k.ty.small,
        Size::Md => k.ty.ui_compact,
        Size::Lg => TextStyle::new(16.0, 400.0).lh(20.0),
    }
}

/// Resolves the blend-safe field drop shadows for `variant` (light-mode
/// `Primary` fields carry `--field-shadow`; dark-mode `Primary` fields carry a
/// 1 pt inset hairline so wrapped `rune_kit` inputs stay visible on dark cards;
/// `Secondary` fields are flat).
pub(crate) fn field_shadows(theme: &Theme, variant: FieldVariant) -> Vec<Shadow> {
    if variant == FieldVariant::Secondary {
        return Vec::new();
    }
    if theme.layout.field_shadow.is_empty() {
        let border = if theme.colors.field.border.a > 0.0 {
            theme.colors.field.border
        } else {
            crate::core::mix_oklab(
                theme.colors.surface.background,
                theme.colors.foreground,
                0.14,
            )
        };
        return vec![Shadow {
            spread: 1.0,
            color: border,
            inset: true,
            ..Shadow::default()
        }];
    }
    let blend = theme.colors.surface.background;
    theme
        .layout
        .field_shadow
        .iter()
        .map(|s| Shadow {
            color: rune::theme::for_blend(s.color, blend),
            ..*s
        })
        .collect()
}

/// Unified invalid border/outline width matching `theme.layout.border_width`
/// and `overlays::apply_field_trigger_shell` across `Input`, `TextArea`,
/// `NumberField`, `InputGroup`, `InputOtp`, and `Select`.
pub(crate) const INVALID_BORDER_WIDTH: f32 = 1.0;

/// Clones `k` and applies HeroUI [`FieldVariant`], [`Size`], and `is_invalid`
/// field metrics for wrapped `rune-kit` inputs (`TextInput`, `TextArea`, `NumberField`).
pub(crate) fn themed_field_kit(
    k: &Kit,
    variant: FieldVariant,
    size: Size,
    is_invalid: bool,
) -> Kit {
    let tokens = hero_tokens(k);
    let theme = &tokens.theme;
    let mut out = k.clone();

    let bg = field_bg(theme, variant);
    let hover_bg = if variant == FieldVariant::Secondary {
        theme.colors.default.hover()
    } else {
        theme.colors.field.hover()
    };
    out.c.bg_base = bg;
    out.c.text_base = theme.colors.field.foreground;
    out.c.hover = hover_bg;
    out.c.border_focus = if is_invalid {
        theme.colors.danger.color
    } else {
        theme.colors.focus
    };
    out.c.danger.fg = theme.colors.danger.color;
    if theme.layout.field_shadow.is_empty() && variant == FieldVariant::Primary {
        out.ring = None;
    }
    out.elevation = out.elevation.with_input(field_shadows(theme, variant));

    let height = control_height(size);
    let radius = theme.layout.capped(theme.layout.field_radius);
    let ring_offset = theme.layout.ring_offset_width;
    out.metrics.field = Some(FieldMetrics {
        height,
        large_height: control_height(Size::Lg),
        padding_x: field_padding_x(size),
        radius,
        focus_width: if is_invalid {
            INVALID_BORDER_WIDTH
        } else {
            2.0
        },
        focus_offset: if is_invalid { 0.0 } else { ring_offset },
    });
    out.metrics.text_area = Some(TextAreaMetrics {
        style: TextStyle {
            line_height: match size {
                Size::Sm => 18.0,
                Size::Md => 20.0,
                Size::Lg => 24.0,
            },
            ..field_text_style(&out, size)
        },
        // Match `Input`/`InputGroup` horizontal padding (`10 / 12 / 14` pt) and
        // `kit_adapter.rs`'s `12.0` Md default; `rows(6)` at Md is `144pt`.
        padding: field_padding_x(size),
    });
    out
}

/// Styles a HeroUI field surface container directly (used by `InputGroup` and
/// `InputOtp`), sharing `FieldVariant` fill, shadow, invalid border, focus ring,
/// and disabled opacity with wrapped `rune-kit` fields.
pub(crate) fn apply_field_surface(
    k: &Kit,
    el: El,
    variant: FieldVariant,
    radius: f32,
    is_invalid: bool,
    is_focused: bool,
    state: State,
) -> El {
    let tokens = hero_tokens(k);
    let theme = &tokens.theme;
    let disabled = state == State::Disabled;
    let hover = state == State::Hover && !disabled && !is_focused;
    let focused = (is_focused || state == State::Focus) && !disabled;

    let base_bg = if hover {
        if variant == FieldVariant::Secondary {
            theme.colors.default.hover()
        } else {
            theme.colors.field.hover()
        }
    } else {
        field_bg(theme, variant)
    };

    let mut out = el.radius(radius).fill(base_bg);
    if is_invalid && !disabled {
        out = out
            .border_layout()
            .border(INVALID_BORDER_WIDTH, theme.colors.danger.color);
    } else if variant == FieldVariant::Primary
        && (theme.colors.field.border.a > 0.0 || theme.layout.field_shadow.is_empty())
    {
        let border = if theme.colors.field.border.a > 0.0 {
            theme.colors.field.border
        } else {
            crate::core::mix_oklab(
                theme.colors.surface.background,
                theme.colors.foreground,
                0.14,
            )
        };
        out = out
            .border_layout()
            .border(theme.layout.border_width, border);
    }

    if !disabled && !focused && !is_invalid && !theme.layout.field_shadow.is_empty() {
        let shadows = field_shadows(theme, variant);
        if !shadows.is_empty() {
            out = k.elevate(out, &shadows);
        }
    }

    if disabled {
        return disabled_opacity(k, out, true);
    }

    if is_invalid && focused {
        out.outline(
            2.0,
            theme.layout.ring_offset_width,
            theme.colors.danger.color,
        )
        .focus_ring_radius(radius)
    } else {
        apply_focus_ring(k, out, radius, focused)
    }
}

/// Ensures invalid error text color matches HeroUI's `--danger`.
pub(crate) fn danger_ink(theme: &Theme) -> rune::Color {
    theme.colors.danger.color
}

#[cfg(test)]
mod tests;
