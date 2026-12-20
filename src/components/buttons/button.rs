//! HeroUI v3 `Button` wrapping [`rune_kit::Button`] and [`rune_kit::IconButton`].

use crate::core::{Size, Variant};
use crate::theme::{IconName, button_skin, control_size};
use rune::{El, IntoPressHandler, Tx, TxHandler};
use rune_kit::{Kit, Loader, State};

use crate::components::common::{control_icon_size, hero_tokens, nonblank};

use super::{apply_opt_key, chain_press_handlers};

enum Slot {
    Icon(IconName),
    El(El),
}

/// Action button with all seven HeroUI v3 [`Variant`]s, desktop [`Size`] tiers,
/// full-width, icon-only, pending spinner, and disabled-safe press handling.
///
/// Built on [`rune_kit::Button`] (or [`rune_kit::IconButton`] when
/// [`Self::is_icon_only`] is set) using [`button_skin`] so HeroUI v3.2.7 fills,
/// hover washes, focus rings, and pill radii flow directly from the active
/// [`crate::components::common::hero_tokens`].
pub struct Button {
    label: String,
    key: Option<String>,
    variant: Variant,
    variant_set: bool,
    size: Size,
    size_set: bool,
    state: State,
    is_disabled: bool,
    disabled_set: bool,
    aria_disabled: bool,
    full_width: bool,
    full_width_set: bool,
    is_icon_only: bool,
    is_pending: bool,
    press_on_return: bool,
    help: Option<String>,
    shortcut: Option<String>,
    leading: Option<Slot>,
    trailing: Option<Slot>,
    corners: Option<[f32; 4]>,
    group_border_sides: Option<[f32; 4]>,
    handlers: Vec<TxHandler>,
}

impl Button {
    /// Creates a primary, medium button displaying `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            key: None,
            variant: Variant::Primary,
            variant_set: false,
            size: Size::Md,
            size_set: false,
            state: State::Rest,
            is_disabled: false,
            disabled_set: false,
            aria_disabled: false,
            full_width: false,
            full_width_set: false,
            is_icon_only: false,
            is_pending: false,
            press_on_return: false,
            help: None,
            shortcut: None,
            leading: None,
            trailing: None,
            corners: None,
            group_border_sides: None,
            handlers: Vec::new(),
        }
    }

    /// Creates an icon-only button rendering `icon` with accessible `label`.
    pub fn icon_only(icon: IconName, label: impl Into<String>) -> Self {
        Self::new(label).leading_icon(icon).is_icon_only(true)
    }

    /// Sets the element key attached to the built button root.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the HeroUI emphasis [`Variant`].
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self.variant_set = true;
        self
    }

    /// Sets the button [`Size`] (`Sm` 32 pt, `Md` 36 pt, `Lg` 40 pt).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self.size_set = true;
        self
    }

    /// Forces a visual [`State`] for stories and static previews.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Disables the button, dimming it and dropping all press handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self.disabled_set = true;
        self
    }

    /// Marks the button `aria-disabled` while keeping it focusable and dropping handlers.
    pub fn aria_disabled(mut self, aria_disabled: bool) -> Self {
        self.aria_disabled = aria_disabled;
        self
    }

    /// Stretches the button to fill its container's width.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self.full_width_set = true;
        self
    }

    /// Renders a square icon-only button using [`rune_kit::IconButton`].
    ///
    /// Uses [`Self::leading_icon`] / [`Self::leading`] (or [`Self::trailing_icon`]
    /// / [`Self::trailing`] if no leading slot is set) as the centered glyph.
    pub fn is_icon_only(mut self, icon_only: bool) -> Self {
        self.is_icon_only = icon_only;
        self
    }

    /// Shows an inline loading spinner and blocks press activation and focus.
    pub fn is_pending(mut self, pending: bool) -> Self {
        self.is_pending = pending;
        self
    }

    /// Whether `Enter` activates the button while focused in addition to `Space`.
    pub fn press_on_return(mut self, enabled: bool) -> Self {
        self.press_on_return = enabled;
        self
    }

    /// Sets tooltip help text and accessible description.
    pub fn help(mut self, text: impl Into<String>) -> Self {
        self.help = nonblank(text);
        self
    }

    /// Sets a shortcut hint exposed to assistive technology and tooltips.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = nonblank(shortcut);
        self
    }

    /// Places a Lucide [`IconName`] before the label (or centered in icon-only mode).
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading = Some(Slot::Icon(icon));
        self
    }

    /// Places a custom leading [`El`] before the label (or centered in icon-only mode).
    pub fn leading(mut self, el: El) -> Self {
        self.leading = Some(Slot::El(el));
        self
    }

    /// Places a Lucide [`IconName`] after the label.
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing = Some(Slot::Icon(icon));
        self
    }

    /// Places a custom trailing [`El`] after the label.
    pub fn trailing(mut self, el: El) -> Self {
        self.trailing = Some(Slot::El(el));
        self
    }

    /// Attaches a press handler invoked on activation when enabled and not pending.
    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.handlers.push(handler.into_tx_handler());
        self
    }

    /// Attaches a press handler receiving `&mut S` and `&mut Tx` when enabled and not pending.
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.handlers.push(TxHandler::new(f));
        self
    }

    pub(crate) fn with_group_defaults(
        mut self,
        variant: Variant,
        size: Size,
        is_disabled: bool,
        full_width: bool,
    ) -> Self {
        if !self.variant_set {
            self.variant = variant;
        }
        if !self.size_set {
            self.size = size;
        }
        if !self.disabled_set && is_disabled {
            self.is_disabled = true;
        }
        if !self.full_width_set && full_width {
            self.full_width = true;
        }
        self
    }

    pub(crate) fn group_corners(mut self, corners: [f32; 4]) -> Self {
        self.corners = Some(corners);
        self
    }

    pub(crate) fn group_border_sides(mut self, sides: [f32; 4]) -> Self {
        self.group_border_sides = Some(sides);
        self
    }

    pub(crate) fn resolved_variant(&self) -> Variant {
        self.variant
    }

    pub(crate) fn resolved_disabled(&self) -> bool {
        self.is_disabled || self.state == State::Disabled
    }

    /// Builds the button element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let mut skin = button_skin(&tokens.theme, self.variant);
        let outline_border_color = skin.ring.map(|(_, c)| c);
        let collapse_outline =
            self.variant == Variant::Outline && self.group_border_sides.is_some();
        if collapse_outline {
            skin.ring = None;
        }
        let hard_disabled = self.is_disabled || self.state == State::Disabled;
        let blocked = hard_disabled || self.is_pending;
        let effective_state = if blocked { State::Disabled } else { self.state };
        if self.is_pending && !hard_disabled {
            skin.disabled_opacity = 1.0;
        }
        let icon_px = control_icon_size(self.size);
        let ink = skin.ink;
        let ctrl_size = control_size(self.size);

        let mut el = if self.is_icon_only {
            let mut btn = if self.is_pending {
                let spinner = Loader::new().size(icon_px).color(ink).build(k);
                rune_kit::IconButton::from_el(spinner)
            } else {
                match self.leading.or(self.trailing) {
                    Some(Slot::Icon(name)) => rune_kit::IconButton::new(name.to_rune_icon()),
                    Some(Slot::El(custom)) => rune_kit::IconButton::from_el(custom),
                    None => rune_kit::IconButton::new(IconName::Ellipsis.to_rune_icon()),
                }
            }
            .control_size(ctrl_size)
            .skin(skin)
            .state(effective_state)
            .aria_disabled(self.aria_disabled)
            .press_on_return(self.press_on_return);
            if !self.label.trim().is_empty() {
                btn = btn.label(self.label);
            }
            if let Some(help) = self.help {
                btn = btn.help(help);
            }
            if let Some(shortcut) = self.shortcut {
                btn = btn.shortcut(shortcut);
            }
            btn.build(k)
        } else {
            let mut btn = rune_kit::Button::new(self.label)
                .control_size(ctrl_size)
                .skin(skin)
                .state(effective_state)
                .aria_disabled(self.aria_disabled)
                .press_on_return(self.press_on_return);
            if self.is_pending {
                let spinner = Loader::new().size(icon_px).color(ink).build(k);
                btn = btn.leading(spinner);
            } else if let Some(leading) = self.leading {
                btn = match leading {
                    Slot::Icon(name) => btn.icon(name.to_rune_icon()),
                    Slot::El(custom) => btn.leading(custom),
                };
            }
            if let Some(trailing) = self.trailing {
                btn = match trailing {
                    Slot::Icon(name) => btn.trailing(
                        rune::icon(name.to_rune_icon(), icon_px)
                            .color(ink)
                            .a11y_hidden(),
                    ),
                    Slot::El(custom) => btn.trailing(custom),
                };
            }
            if let Some(help) = self.help {
                btn = btn.help(help);
            }
            if let Some(shortcut) = self.shortcut {
                btn = btn.shortcut(shortcut);
            }
            btn.build(k)
        };

        el = chain_press_handlers(el, self.handlers, !blocked && !self.aria_disabled);

        if !blocked && !self.aria_disabled && self.corners.is_none() {
            el = el.press_scale(0.97).press_scale_snap_reduced_motion(true);
            if self.state == State::Pressed {
                el = el.scale(0.97);
            }
        }
        if self.is_pending {
            el = el.busy(true);
        }
        if self.full_width {
            el = el.w_full();
        }
        if let Some(corners) = self.corners {
            el = el.corners(corners);
        }
        if let (true, Some(sides), Some(border_color)) = (
            collapse_outline,
            self.group_border_sides,
            outline_border_color,
        ) {
            el = el.border_sides(sides, border_color);
        }
        apply_opt_key(el, self.key)
    }
}
