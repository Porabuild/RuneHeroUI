//! HeroUI v3 `Switch` built on `rune_headless::Switch` with HeroUI anatomy
//! (leading track on the left, label stacked above muted description on the
//! right), `Size`, `Color`, spring physics, and disabled-safe toggle callbacks.

use crate::core::{Color, Size, mix_oklab};
use crate::theme::white;
use rune::{El, TextStyle, Tx, TxHandler, col, el, row, text};
use rune_kit::{Kit, State};

use crate::components::common::{
    apply_focus_ring, control_font, disabled_opacity, hero_tokens, nonblank,
};
use crate::components::forms::active_role_fill;

type SwitchHandlerFn = Box<dyn FnOnce(bool) -> TxHandler>;

fn switch_dimensions(size: Size) -> (f32, f32, f32, f32, f32, f32, f32, f32) {
    // (track_w, track_h, thumb_w, thumb_h, track_r, thumb_r, inset, label_lh)
    // Matches HeroGPUI `switch.rs:735-738`.
    match size {
        Size::Sm => (32.0, 16.0, 16.5, 12.0, 8.0, 6.0, 2.0, 20.0),
        Size::Md => (40.0, 20.0, 22.0, 16.0, 12.0, 8.0, 2.0, 20.0),
        Size::Lg => (48.0, 24.0, 27.5, 20.0, 12.0, 12.0, 2.0, 24.0),
    }
}

/// A HeroUI v3 toggle switch built on [`rune_headless::Switch`] with semantic
/// colors, sizing (`sm | md | lg`), leading track placement, and vertically
/// stacked label + muted description.
pub struct Switch {
    key: Option<String>,
    is_selected: bool,
    size: Size,
    color: Color,
    label: Option<String>,
    hide_label: bool,
    description: Option<String>,
    state: State,
    handlers: Vec<SwitchHandlerFn>,
}

impl Switch {
    /// Creates a switch reflecting `is_selected`.
    pub fn new(is_selected: bool) -> Self {
        Self {
            key: None,
            is_selected,
            size: Size::Md,
            color: Color::Accent,
            label: None,
            hide_label: false,
            description: None,
            state: State::Rest,
            handlers: Vec::new(),
        }
    }

    /// Sets an explicit element key on the switch root (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets whether the switch is selected (checked).
    pub fn is_selected(mut self, selected: bool) -> Self {
        self.is_selected = selected;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the active track color role (default [`Color::Accent`]).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the switch label text (also exposed as the accessible name).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Keeps [`Self::label`] for accessibility while hiding the visible label text.
    pub fn hide_label(mut self) -> Self {
        self.hide_label = true;
        self
    }

    /// Sets secondary description text stacked beneath [`Self::label`].
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Forces a visual state (`State::Rest` uses live interaction).
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Disables the switch, dimming track and text and dropping toggle handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        if disabled {
            self.state = State::Disabled;
        } else if self.state == State::Disabled {
            self.state = State::Rest;
        }
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Called when the user flips the switch (toggle your own boolean state here).
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.handlers
            .push(Box::new(move |_| TxHandler::new(move |s: &mut S, _| f(s))));
        self
    }

    /// [`Self::on_toggle`] with access to the commit transaction [`Tx`].
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.handlers.push(Box::new(move |_| TxHandler::new(f)));
        self
    }

    /// Convenience callback receiving the next selected boolean (`!is_selected`).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.handlers.push(Box::new(move |current| {
            let next = !current;
            TxHandler::new(move |s: &mut S, _| f(s, next))
        }));
        self
    }

    /// Builds the switch element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.state == State::Disabled;
        let (tw, th, thumb_w, thumb_h, track_r, thumb_r, inset, label_lh) =
            switch_dimensions(self.size);

        let on_fill = active_role_fill(theme, self.color);
        let off_fill = theme.colors.default.color;
        let base_fill = if self.is_selected { on_fill } else { off_fill };
        let hover_fill = if self.is_selected {
            mix_oklab(on_fill, white(), 0.14)
        } else {
            mix_oklab(off_fill, theme.colors.foreground, 0.08)
        };
        let press_fill = if self.is_selected {
            mix_oklab(on_fill, rune::Color::BLACK, 0.24)
        } else {
            mix_oklab(off_fill, theme.colors.foreground, 0.18)
        };
        let track_fill = match self.state {
            State::Hover => hover_fill,
            State::Pressed => press_fill,
            _ => base_fill,
        };
        let hover_overlay = if self.is_selected {
            k.on(k.c.contrast_hover, on_fill)
        } else {
            k.c.hover
        };
        let press_overlay = if self.is_selected {
            k.on(rune::Color::BLACK.alpha(0.24), on_fill)
        } else {
            k.on(theme.colors.foreground.alpha(0.18), off_fill)
        };

        let thumb_fill = if self.is_selected && self.color == Color::Default {
            theme.colors.background
        } else {
            white()
        };
        let stretch = match self.state {
            State::Hover => (thumb_h * 0.12).round(),
            State::Pressed => (thumb_h * 0.24).round(),
            _ => 0.0,
        };
        let w = (thumb_w + stretch).min(tw - inset * 2.0);
        let x = if self.is_selected {
            tw - inset - w
        } else {
            inset
        };

        let mut thumb = el()
            .key("thumb")
            .size(w, thumb_h)
            .absolute(x, inset)
            .radius(thumb_r)
            .fill(thumb_fill)
            .motion(k.motion.control);
        if !k.elevation.knob.is_empty() {
            thumb = k.elevate(thumb, &k.elevation.knob);
        }

        let mut track = el()
            .key("control")
            .size(tw, th)
            .radius(track_r)
            .fill(track_fill)
            .motion(k.motion.control)
            .child(thumb);
        if self.state == State::Rest && !disabled {
            track = k
                .interactive_with(track, hover_overlay, press_overlay)
                .press_scale(0.96)
                .press_scale_snap_reduced_motion(true);
        }
        let track = apply_focus_ring(k, track, track_r, self.state == State::Focus);

        let visible_label = self
            .label
            .as_deref()
            .filter(|l| !self.hide_label && !l.is_empty());
        let visible_desc = self.description.as_deref().filter(|d| !d.is_empty());
        let has_text = visible_label.is_some() || visible_desc.is_some();

        let mut root = if has_text {
            let r = row().gap(12.0);
            if visible_desc.is_some() {
                r.items_start()
            } else {
                r.center_y()
            }
        } else {
            row().center_y()
        };

        if visible_desc.is_some() {
            let top_pad = ((label_lh - th) * 0.5).max(0.0);
            root = root.child(el().pt(top_pad).child(track).a11y_hidden());
        } else {
            root = root.child(track.a11y_hidden());
        }

        if has_text {
            let mut copy = col().key("text").gap(2.0).shrink().min_w(0.0).a11y_hidden();
            if let Some(l) = visible_label {
                let label_style = TextStyle {
                    weight: 500.0,
                    line_height: label_lh,
                    ..control_font(k, self.size)
                };
                copy = copy.child(
                    text(l)
                        .key("label")
                        .font(label_style)
                        .color(theme.colors.foreground),
                );
            }
            if let Some(d) = visible_desc {
                copy = copy.child(
                    text(d)
                        .key("description")
                        .font(k.ty.small)
                        .color(theme.colors.muted)
                        .wrap(),
                );
            }
            root = root.child(copy);
        }

        root = disabled_opacity(k, root, disabled);

        let mut sw = rune_headless::Switch::new(self.is_selected, root)
            .disabled(disabled)
            .press_on_return(true);
        if let Some(label) = self.label {
            sw = sw.label(label);
        }
        if let Some(desc) = self.description {
            sw = sw.description(desc);
        }
        let mut el = sw.build();
        if !disabled {
            el = el.cursor(theme.layout.cursor_interactive);
            for make_handler in self.handlers {
                el = el.chain_on_press(make_handler(self.is_selected));
            }
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}
