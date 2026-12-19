//! Overlay and disclosure components styled with HeroUI v3 semantic tokens.
//!
//! Every floating overlay follows Rune's two-part layer contract:
//! `.build(&kit, &mut layer) -> El` returns the trigger (or an empty placeholder
//! element for standalone overlays) in place and pushes scrims and floating
//! surfaces into `layer` to be mounted at the root with `rune_kit::root`.

use std::rc::Rc;

use crate::core::{Backdrop, Color, FieldVariant, Placement, Size, Variant, with_alpha};
use crate::theme::{IconName, Theme, button_skin, control_size, field_bg};
use rune::{Color as Rgba, El, Icon, Shadow, StateAccess, Tx, TxHandler, el, icon, row, text};
use rune_kit::{Button, Kit, Placement as KitPlacement};

use crate::components::common::{
    apply_focus_ring, hero_tokens, soft_bg_for_role, soft_fg_for_role,
};

pub mod alert_dialog;
pub mod autocomplete;
pub mod combo_box;
pub mod command_palette;
pub mod drawer;
pub mod dropdown;
pub mod hover_card;
pub mod modal;
pub mod popover;
pub mod select;
pub mod toast;
pub mod tooltip;

pub use alert_dialog::AlertDialog;
pub use autocomplete::{Autocomplete, AutocompleteOption};
pub use combo_box::{ComboBox, ComboBoxOption};
pub use command_palette::{CommandGroup, CommandItem, CommandPalette};
pub use drawer::{Drawer, DrawerSide};
pub use dropdown::{Dropdown, DropdownItem, DropdownSection};
pub use hover_card::HoverCard;
pub use modal::{Modal, ModalSize};
pub use popover::Popover;
pub use select::{Select, SelectOption};
pub use toast::{Toast, ToastItem, ToastPlacement, ToastRegion};
pub use tooltip::Tooltip;

#[cfg(test)]
mod tests;

/// Erased callback receiving mutable app state, the chosen item ID, and [`Tx`].
pub(crate) type ActionFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Blur sigma used by [`Backdrop::Blur`] scrims (matching `backdrop-blur-md`).
pub(crate) const BACKDROP_BLUR_SIGMA: f32 = 12.0;

/// Maps HeroUI's 22-value [`Placement`] onto `rune-kit`'s 12-value [`KitPlacement`].
pub(crate) const fn to_kit_placement(placement: Placement) -> KitPlacement {
    match placement {
        Placement::Bottom => KitPlacement::Bottom,
        Placement::BottomStart | Placement::BottomLeft => KitPlacement::BottomStart,
        Placement::BottomEnd | Placement::BottomRight => KitPlacement::BottomEnd,
        Placement::Top => KitPlacement::Top,
        Placement::TopStart | Placement::TopLeft => KitPlacement::TopStart,
        Placement::TopEnd | Placement::TopRight => KitPlacement::TopEnd,
        Placement::Left | Placement::Start => KitPlacement::Left,
        Placement::LeftTop | Placement::StartTop => KitPlacement::LeftStart,
        Placement::LeftBottom | Placement::StartBottom => KitPlacement::LeftEnd,
        Placement::Right | Placement::End => KitPlacement::Right,
        Placement::RightTop | Placement::EndTop => KitPlacement::RightStart,
        Placement::RightBottom | Placement::EndBottom => KitPlacement::RightEnd,
    }
}

/// Builds a full-window modal backdrop element matching HeroUI's [`Backdrop`] variant.
pub(crate) fn backdrop_scrim(theme: &Theme, backdrop: Backdrop) -> El {
    let page = theme.colors.background;
    let raw = theme.colors.backdrop;
    match backdrop {
        Backdrop::Opaque => el().fill(rune::theme::for_blend(raw, page)),
        Backdrop::Blur => {
            let lighter = with_alpha(raw, raw.a * 0.6);
            el().fill(rune::theme::for_blend(lighter, page))
                .backdrop_blur(BACKDROP_BLUR_SIGMA)
        }
        Backdrop::Transparent => el().fill(Rgba::TRANSPARENT),
    }
}

/// Collects HeroUI's overlay drop shadows (light mode) and dark-mode inset
/// hairline, solved for the active blend mode over `theme.colors.surface.background`.
pub(crate) fn overlay_shadows(theme: &Theme) -> Vec<Shadow> {
    let solve = |c: Rgba| rune::theme::for_blend(c, theme.colors.surface.background);
    let mut layers: Vec<Shadow> = theme
        .layout
        .overlay_shadow
        .iter()
        .map(|s| Shadow {
            color: solve(s.color),
            ..*s
        })
        .collect();
    if let Some(hairline) = theme.layout.overlay_hairline {
        layers.insert(
            0,
            Shadow {
                spread: 1.0,
                color: solve(hairline),
                inset: true,
                ..Shadow::default()
            },
        );
    }
    layers
}

/// Styles a floating panel with HeroUI overlay fill, corner radius, shadow stack,
/// and dark-mode inset hairline.
pub(crate) fn apply_overlay_surface(k: &Kit, panel: El, radius: f32) -> El {
    let theme = hero_tokens(k).theme.clone();
    let layers = overlay_shadows(&theme);
    let styled = panel.fill(theme.colors.overlay.background).radius(radius);
    k.elevate(styled, &layers)
}

/// Styles a floating panel with explicit per-corner radii (`[tl, tr, br, bl]`),
/// HeroUI overlay fill, shadow stack, and dark-mode inset hairline.
pub(crate) fn apply_overlay_corners(k: &Kit, panel: El, corners: [f32; 4]) -> El {
    let theme = hero_tokens(k).theme.clone();
    let layers = overlay_shadows(&theme);
    let styled = panel.fill(theme.colors.overlay.background).corners(corners);
    k.elevate(styled, &layers)
}

/// Resolves `(disc_bg, glyph_color, icon)` for status-tinted alert dialogs and toasts.
pub(crate) fn status_presentation(theme: &Theme, role: Color) -> (Rgba, Rgba, &'static Icon) {
    match role {
        Color::Default => (
            theme.colors.default.color,
            theme.colors.foreground,
            IconName::Info.to_rune_icon(),
        ),
        Color::Accent => (
            soft_bg_for_role(theme, Color::Accent),
            soft_fg_for_role(theme, Color::Accent),
            IconName::Info.to_rune_icon(),
        ),
        Color::Success => (
            soft_bg_for_role(theme, Color::Success),
            soft_fg_for_role(theme, Color::Success),
            IconName::CircleCheck.to_rune_icon(),
        ),
        Color::Warning => (
            soft_bg_for_role(theme, Color::Warning),
            soft_fg_for_role(theme, Color::Warning),
            IconName::TriangleAlert.to_rune_icon(),
        ),
        Color::Danger => (
            soft_bg_for_role(theme, Color::Danger),
            soft_fg_for_role(theme, Color::Danger),
            IconName::CircleAlert.to_rune_icon(),
        ),
    }
}

/// Builds a compact rounded close button for modals, drawers, and toasts.
pub(crate) fn close_button_el(k: &Kit, key: &str, label: &str, on_close: Option<TxHandler>) -> El {
    let theme = hero_tokens(k).theme.clone();
    let side = 24.0;
    let radius = side * 0.5;
    let pressed = crate::core::mix_oklab(
        theme.colors.default.color,
        theme.colors.default.foreground,
        0.10,
    );
    let mut btn = row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .size(side, side)
        .center()
        .radius(radius)
        .fill(theme.colors.default.color)
        .cursor(theme.layout.cursor_interactive)
        .focusable(true)
        .child(
            icon(IconName::X.to_rune_icon(), 16.0)
                .color(theme.colors.muted)
                .a11y_hidden(),
        );
    btn = k.interactive_with(btn, theme.colors.default.hover(), pressed);
    btn = apply_focus_ring(k, btn, radius, false);
    if let Some(handler) = on_close {
        btn = btn.on_press(handler);
    }
    btn
}

/// Builds a HeroUI-skinned `rune-kit` action [`Button`] at `size`.
pub(crate) fn action_button_el(
    k: &Kit,
    label: &str,
    variant: Variant,
    size: Size,
    disabled: bool,
    on_press: Option<TxHandler>,
) -> El {
    let theme = hero_tokens(k).theme.clone();
    let mut btn = Button::new(label)
        .skin(button_skin(&theme, variant))
        .control_size(control_size(size))
        .disabled(disabled);
    if let Some(handler) = on_press {
        btn = btn.on_press(handler);
    }
    btn.build(k)
}

/// Builds a horizontal hairline divider matching HeroUI's `--separator` token.
pub(crate) fn separator_line(theme: &Theme) -> El {
    el().w_full()
        .h(theme.layout.border_width)
        .fill(theme.colors.separator)
        .a11y_hidden()
}

/// Builds a muted keyboard-shortcut chip for dropdown and command items.
pub(crate) fn shortcut_chip(k: &Kit, theme: &Theme, shortcut: &str) -> El {
    let radius = theme.layout.capped(theme.layout.radius_md());
    row()
        .h(20.0)
        .px(6.0)
        .center()
        .radius(radius)
        .fill(theme.colors.default.color)
        .a11y_hidden()
        .child(
            text(shortcut.to_owned())
                .font(k.ty.small_medium)
                .color(theme.colors.muted),
        )
}

/// Styles a form-field trigger shell matching HeroUI [`FieldVariant`] tokens.
pub(crate) fn apply_field_trigger_shell(
    k: &Kit,
    theme: &Theme,
    el: El,
    variant: FieldVariant,
    radius: f32,
    open: bool,
    invalid: bool,
) -> El {
    let fill = field_bg(theme, variant);
    let mut out = el.fill(fill).radius(radius);
    if invalid {
        out = out
            .border_layout()
            .border(theme.layout.border_width, theme.colors.danger.color);
    } else if open {
        out = out
            .border_layout()
            .border(theme.layout.border_width, theme.colors.focus);
    } else if theme.is_dark() && variant == FieldVariant::Primary {
        out = out
            .border_layout()
            .border(theme.layout.border_width, theme.colors.border);
    }
    if variant == FieldVariant::Primary
        && !invalid
        && !open
        && !theme.layout.field_shadow.is_empty()
    {
        let solve = |c: Rgba| rune::theme::for_blend(c, theme.colors.surface.background);
        let shadows: Vec<Shadow> = theme
            .layout
            .field_shadow
            .iter()
            .map(|s| Shadow {
                color: solve(s.color),
                ..*s
            })
            .collect();
        out = k.elevate(out, &shadows);
    }
    out
}

/// Wraps a type-erased [`ActionFn`] callback accepting `(state, id)`.
pub(crate) fn make_action_fn<S: 'static>(f: impl Fn(&mut S, &str) + 'static) -> ActionFn {
    Rc::new(move |state: StateAccess<'_>, id: &str, _tx: &mut Tx| {
        if let Some(s) = state.cast::<S>() {
            f(s, id);
        }
    })
}

/// Wraps a type-erased [`ActionFn`] callback accepting `(state, id, tx)`.
pub(crate) fn make_action_fn_tx<S: 'static>(
    f: impl Fn(&mut S, &str, &mut Tx) + 'static,
) -> ActionFn {
    Rc::new(move |state: StateAccess<'_>, id: &str, tx: &mut Tx| {
        if let Some(s) = state.cast::<S>() {
            f(s, id, tx);
        }
    })
}
