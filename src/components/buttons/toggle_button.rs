//! HeroUI v3 `ToggleButton` with `aria-pressed` semantics and accent active styling.

use crate::core::{Color as Role, Size, Variant};
use crate::theme::{IconName, button_skin, control_size};
use rune::{Color, El, IntoPressHandler, Tx, TxHandler};
use rune_kit::{ButtonSkin, Kit, State};

pub use crate::core::ToggleVariant;

use crate::components::common::{
    control_icon_size, hero_tokens, nonblank, soft_bg_for_role, soft_fg_for_role,
};

use super::{apply_opt_key, chain_press_handlers};

/// Pressable toggle button exposing `aria-pressed` through [`rune_kit::Button::pressed`]
/// (or [`rune_kit::IconButton::pressed`]) with HeroUI accent styling when selected.
pub struct ToggleButton {
    label: String,
    key: Option<String>,
    variant: ToggleVariant,
    emphasis: Option<Variant>,
    size: Size,
    state: State,
    is_selected: bool,
    is_disabled: bool,
    is_icon_only: bool,
    full_width: bool,
    press_on_return: bool,
    leading_icon: Option<IconName>,
    trailing_icon: Option<IconName>,
    help: Option<String>,
    handlers: Vec<TxHandler>,
}

impl ToggleButton {
    /// Creates an unselected default medium toggle button displaying `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            key: None,
            variant: ToggleVariant::Default,
            emphasis: None,
            size: Size::Md,
            state: State::Rest,
            is_selected: false,
            is_disabled: false,
            is_icon_only: false,
            full_width: false,
            press_on_return: true,
            leading_icon: None,
            trailing_icon: None,
            help: None,
            handlers: Vec::new(),
        }
    }

    /// Creates an icon-only toggle button rendering `icon` with accessible `label`.
    pub fn icon_only(icon: IconName, label: impl Into<String>) -> Self {
        Self::new(label).leading_icon(icon).is_icon_only(true)
    }

    /// Sets the element key attached to the built toggle button root.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the HeroUI [`ToggleVariant`] (`Default` or `Ghost`).
    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Overrides the base button [`Variant`] used for resting borders and fills.
    pub fn emphasis(mut self, variant: Variant) -> Self {
        self.emphasis = Some(variant);
        self
    }

    /// Sets the button [`Size`] (`Sm` 32 pt, `Md` 36 pt, `Lg` 40 pt).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Forces a visual [`State`] for stories and static previews.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Sets whether the toggle button is currently pressed/selected.
    pub fn is_selected(mut self, selected: bool) -> Self {
        self.is_selected = selected;
        self
    }

    /// Disables the toggle button and drops all toggle/press handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Renders a square icon-only toggle button.
    pub fn is_icon_only(mut self, icon_only: bool) -> Self {
        self.is_icon_only = icon_only;
        self
    }

    /// Stretches the toggle button to fill its parent's width.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Whether `Enter` toggles the button while focused in addition to `Space` (default `true`).
    pub fn press_on_return(mut self, enabled: bool) -> Self {
        self.press_on_return = enabled;
        self
    }

    /// Places a leading Lucide [`IconName`] before the label (or centered in icon-only mode).
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Places a trailing Lucide [`IconName`] after the label.
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Sets tooltip help text and accessible description.
    pub fn help(mut self, text: impl Into<String>) -> Self {
        self.help = nonblank(text);
        self
    }

    /// Attaches a callback receiving the toggled boolean (`!is_selected`) when activated.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let next = !self.is_selected;
        self.handlers
            .push(TxHandler::new(move |s: &mut S, _tx: &mut Tx| f(s, next)));
        self
    }

    /// Attaches a toggle callback receiving `&mut S`, the next selected state, and `&mut Tx`.
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let next = !self.is_selected;
        self.handlers
            .push(TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, next, tx)));
        self
    }

    /// Attaches a press handler invoked when the toggle button is activated.
    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.handlers.push(handler.into_tx_handler());
        self
    }

    /// Attaches a press handler receiving `&mut S` and `&mut Tx`.
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.handlers.push(TxHandler::new(f));
        self
    }

    /// Builds the toggle button element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.state == State::Disabled;
        let effective_state = if disabled {
            State::Disabled
        } else {
            self.state
        };
        let skin = resolve_toggle_skin(theme, self.variant, self.emphasis, self.is_selected);
        let ink = skin.ink;
        let icon_px = control_icon_size(self.size);
        let ctrl_size = control_size(self.size);

        let mut el = if self.is_icon_only {
            let name = self
                .leading_icon
                .or(self.trailing_icon)
                .unwrap_or(IconName::Check);
            let mut btn = rune_kit::IconButton::new(name.to_rune_icon())
                .control_size(ctrl_size)
                .skin(skin)
                .pressed(self.is_selected)
                .state(effective_state)
                .press_on_return(self.press_on_return);
            if !self.label.trim().is_empty() {
                btn = btn.label(self.label);
            }
            if let Some(help) = self.help {
                btn = btn.help(help);
            }
            btn.build(k)
        } else {
            let mut btn = rune_kit::Button::new(self.label)
                .control_size(ctrl_size)
                .skin(skin)
                .pressed(self.is_selected)
                .state(effective_state)
                .press_on_return(self.press_on_return);
            if let Some(leading) = self.leading_icon {
                btn = btn.icon(leading.to_rune_icon());
            }
            if let Some(trailing) = self.trailing_icon {
                btn = btn.trailing(
                    rune::icon(trailing.to_rune_icon(), icon_px)
                        .color(ink)
                        .a11y_hidden(),
                );
            }
            if let Some(help) = self.help {
                btn = btn.help(help);
            }
            btn.build(k)
        };

        el = chain_press_handlers(el, self.handlers, !disabled);
        if !disabled {
            el = el.press_scale(0.97).press_scale_snap_reduced_motion(true);
            if self.state == State::Pressed {
                el = el.scale(0.97);
            }
        }

        if self.full_width {
            el = el.w_full();
        }
        apply_opt_key(el, self.key)
    }
}

fn resolve_toggle_skin(
    theme: &crate::theme::Theme,
    variant: ToggleVariant,
    emphasis: Option<Variant>,
    selected: bool,
) -> ButtonSkin {
    if !selected {
        let base = emphasis.unwrap_or(match variant {
            ToggleVariant::Default => Variant::Tertiary,
            ToggleVariant::Ghost => Variant::Ghost,
        });
        return button_skin(theme, base);
    }

    let colors = &theme.colors;
    let solve = |c: Color| rune::theme::for_blend(c, colors.surface.background);
    if matches!(emphasis, Some(Variant::Outline)) {
        ButtonSkin {
            fill: soft_bg_for_role(theme, Role::Accent),
            ring: Some((theme.layout.border_width, colors.accent.color)),
            hover: solve(colors.accent.soft_hover()),
            pressed: solve(colors.accent.soft_hover()),
            ink: soft_fg_for_role(theme, Role::Accent),
            icon: soft_fg_for_role(theme, Role::Accent),
            ..button_skin(theme, Variant::Outline)
        }
    } else {
        ButtonSkin {
            fill: soft_bg_for_role(theme, Role::Accent),
            sheen: None,
            shadows: Vec::new(),
            ring: None,
            hover: solve(colors.accent.soft_hover()),
            pressed: solve(colors.accent.soft_hover()),
            ink: soft_fg_for_role(theme, Role::Accent),
            icon: soft_fg_for_role(theme, Role::Accent),
            icon_hover: None,
            icon_pressed: None,
            disabled_opacity: theme.layout.disabled_opacity,
        }
    }
}
