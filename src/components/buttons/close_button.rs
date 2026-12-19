//! HeroUI v3 `CloseButton` rendering a compact circular dismiss control with `IconName::X`.

use crate::core::{Size, Variant};
use crate::theme::{IconName, button_skin, control_size};
use rune::{Cursor, El, IntoPressHandler, Tx, TxHandler, icon, row};
use rune_kit::{Kit, State};

use crate::components::common::{apply_focus_ring, disabled_opacity, hero_tokens, nonblank};

use super::{apply_opt_key, chain_press_handlers};

/// Icon-only dismiss button displaying Lucide `X` with an accessible `"Close"` default label.
///
/// Defaults to HeroUI v3's `24×24` circular [`Variant::Tertiary`] pill (`p-1`, `16 pt` icon).
/// Calling [`Self::size`] explicitly scales to the matching [`rune_kit::IconButton`] box
/// (`32 / 36 / 40 pt`).
pub struct CloseButton {
    key: Option<String>,
    label: String,
    variant: Variant,
    size: Option<Size>,
    state: State,
    is_disabled: bool,
    press_on_return: bool,
    handlers: Vec<TxHandler>,
}

impl Default for CloseButton {
    fn default() -> Self {
        Self::new()
    }
}

impl CloseButton {
    /// Creates a `24×24` tertiary circular close button labeled `"Close"`.
    pub fn new() -> Self {
        Self {
            key: None,
            label: "Close".to_owned(),
            variant: Variant::Tertiary,
            size: None,
            state: State::Rest,
            is_disabled: false,
            press_on_return: false,
            handlers: Vec::new(),
        }
    }

    /// Sets the element key attached to the built button root.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Overrides the accessible label (defaults to `"Close"`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        if let Some(non_empty) = nonblank(label) {
            self.label = non_empty;
        }
        self
    }

    /// Sets the HeroUI emphasis [`Variant`] (defaults to [`Variant::Tertiary`]).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Overrides the square button [`Size`] (`Sm` 32 pt, `Md` 36 pt, `Lg` 40 pt).
    ///
    /// Leave unset to keep HeroUI v3's default `24×24` close-button box.
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// Forces a visual [`State`] for stories and static previews.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Disables the close button and drops all press handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Whether `Enter` activates the button while focused in addition to `Space`.
    pub fn press_on_return(mut self, enabled: bool) -> Self {
        self.press_on_return = enabled;
        self
    }

    /// Attaches a press handler invoked when the close button is activated.
    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.handlers.push(handler.into_tx_handler());
        self
    }

    /// Attaches a press handler receiving `&mut S` and `&mut Tx` when enabled.
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.handlers.push(TxHandler::new(f));
        self
    }

    /// Builds the close button element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let skin = button_skin(theme, self.variant);
        let disabled = self.is_disabled || self.state == State::Disabled;
        let effective_state = if disabled {
            State::Disabled
        } else {
            self.state
        };

        let mut el = if let Some(size) = self.size {
            let btn = rune_kit::IconButton::new(IconName::X.to_rune_icon())
                .control_size(control_size(size))
                .skin(skin)
                .label(self.label)
                .state(effective_state)
                .press_on_return(self.press_on_return);
            chain_press_handlers(btn.build(k), self.handlers, !disabled)
        } else {
            let fill = match effective_state {
                State::Hover => skin.hover,
                State::Pressed => skin.pressed,
                State::Rest | State::Focus | State::Disabled => skin.fill,
            };
            let fg = if self.variant == Variant::Tertiary {
                theme.colors.muted
            } else {
                skin.icon
            };
            let mut btn = row()
                .role("button")
                .label(self.label)
                .size(24.0, 24.0)
                .padding(4.0)
                .center()
                .radius(999.0)
                .fill(fill)
                .focusable(!disabled)
                .disabled(disabled)
                .child(
                    icon(IconName::X.to_rune_icon(), 16.0)
                        .color(fg)
                        .a11y_hidden(),
                );
            if let Some((bw, bc)) = skin.ring {
                btn = btn.border(bw, bc);
            }
            if !disabled {
                if self.state == State::Rest {
                    btn = k.interactive_with(btn, skin.hover, skin.pressed);
                }
                btn = btn.cursor(Cursor::Pointer);
                if self.press_on_return {
                    btn = btn.press_on_return();
                }
                btn = chain_press_handlers(btn, self.handlers, true);
            }
            btn = apply_focus_ring(k, btn, 999.0, self.state == State::Focus && !disabled);
            disabled_opacity(k, btn, disabled)
        };

        if !disabled {
            el = el.press_scale(0.97).press_scale_snap_reduced_motion(true);
            if self.state == State::Pressed {
                el = el.scale(0.97);
            }
        }
        apply_opt_key(el, self.key)
    }
}
