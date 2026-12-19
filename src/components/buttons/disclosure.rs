//! HeroUI v3 `Disclosure` standalone collapsible trigger and animated body.

use std::f32::consts::PI;

use crate::core::Size;
use crate::theme::IconName;
use rune::{Cursor, El, IntoPressHandler, TextStyle, Tx, TxHandler, col, icon, row, text};
use rune_kit::{Kit, State};

use crate::components::common::{
    apply_focus_ring, control_icon_size, disabled_opacity, hero_tokens, scoped_key,
};

/// Standalone collapsible section pairing an accessible `aria-expanded` trigger
/// with an animated height/opacity content region.
///
/// Trigger key is `"{key}/trigger"` and body region key is `"{key}/content"`.
pub struct Disclosure {
    key: String,
    label: String,
    is_expanded: bool,
    is_disabled: bool,
    state: State,
    size: Size,
    show_chevron: bool,
    leading_icon: Option<IconName>,
    content: Vec<El>,
    handlers: Vec<TxHandler>,
}

impl Disclosure {
    /// Creates a collapsed medium disclosure keyed `key` with trigger text `label`.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            is_expanded: false,
            is_disabled: false,
            state: State::Rest,
            size: Size::Md,
            show_chevron: true,
            leading_icon: None,
            content: Vec::new(),
            handlers: Vec::new(),
        }
    }

    /// Sets whether the disclosure body is expanded.
    pub fn is_expanded(mut self, expanded: bool) -> Self {
        self.is_expanded = expanded;
        self
    }

    /// Disables the trigger and drops toggle handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Forces a visual [`State`] on the trigger for stories and static previews.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Sets the trigger height, font, and icon [`Size`].
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Shows or hides the rotating trailing chevron (default `true`).
    pub fn chevron(mut self, show: bool) -> Self {
        self.show_chevron = show;
        self
    }

    /// Places a leading Lucide [`IconName`] inside the trigger before the label.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Appends body content revealed when expanded.
    pub fn content(mut self, content: El) -> Self {
        self.content.push(content);
        self
    }

    /// Alias for [`Self::content`].
    pub fn child(self, child: El) -> Self {
        self.content(child)
    }

    /// Attaches a toggle callback invoked on click, `Space`, or `Enter` when enabled.
    pub fn on_toggle<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.handlers.push(handler.into_tx_handler());
        self
    }

    /// Attaches a toggle callback receiving `&mut S` and `&mut Tx` when enabled.
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.handlers.push(TxHandler::new(f));
        self
    }

    /// Builds the disclosure element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.state == State::Disabled;
        let trigger_key = scoped_key(&self.key, "trigger");
        let content_key = scoped_key(&self.key, "content");
        let radius = 999.0;
        let icon_px = control_icon_size(self.size);
        let (height, font_size, pad_x) = match self.size {
            Size::Sm => (32.0, 12.0, 12.0),
            Size::Md => (36.0, 14.0, 16.0),
            Size::Lg => (40.0, 16.0, 16.0),
        };
        let label_style = TextStyle::new(font_size, 500.0).lh(20.0);
        let ink = if self.is_expanded {
            crate::components::common::soft_fg_for_role(theme, crate::core::Color::Accent)
        } else {
            theme.colors.foreground
        };

        let mut trigger = row()
            .key(trigger_key.clone())
            .role("button")
            .label(self.label.clone())
            .expanded(self.is_expanded)
            .controls(content_key.clone())
            .h(height)
            .px(pad_x)
            .gap(6.0)
            .radius(radius)
            .fill(theme.colors.default.color)
            .center_y()
            .focusable(!disabled)
            .disabled(disabled);

        if let Some(name) = self.leading_icon {
            trigger = trigger.child(icon(name.to_rune_icon(), icon_px).color(ink).a11y_hidden());
        }
        trigger = trigger.child(text(self.label).font(label_style).color(ink).a11y_hidden());

        if self.show_chevron {
            trigger = trigger.child(
                icon(IconName::ChevronDown.to_rune_icon(), icon_px)
                    .key(scoped_key(&self.key, "chevron"))
                    .color(ink)
                    .icon_rotation(if self.is_expanded { PI } else { 0.0 })
                    .token_motion(k.motion.disclosure)
                    .a11y_hidden(),
            );
        }

        if self.state == State::Hover && !disabled {
            trigger = trigger.fill(theme.colors.default.hover());
        } else if !disabled {
            trigger = k
                .apply_hover_motion(trigger.hover(theme.colors.default.hover()))
                .cursor(Cursor::Pointer)
                .press_on_return();
            trigger = super::chain_press_handlers(trigger, self.handlers, true);
        }
        trigger = apply_focus_ring(k, trigger, radius, self.state == State::Focus && !disabled);
        trigger = disabled_opacity(k, trigger, disabled);

        let mut body_inner = col().pt(10.0).gap(6.0);
        for child in self.content {
            body_inner = body_inner.child(child);
        }

        let mut body = col()
            .key(content_key)
            .role("region")
            .labelled_by(trigger_key)
            .w_full()
            .animated_height_auto(self.is_expanded, k.motion.disclosure)
            .opacity(if self.is_expanded { 1.0 } else { 0.0 })
            .token_motion(k.motion.disclosure)
            .child(body_inner);
        if !self.is_expanded {
            body = body.a11y_hidden().inert();
        }

        col()
            .key(self.key)
            .role("group")
            .items_start()
            .child(trigger)
            .child(body)
    }
}
