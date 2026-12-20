//! HeroUI v3 `InputOtp` segmented one-time-passcode control with keyboard
//! entry, backspace handling, masking, validation state, and completion callback.

use std::rc::Rc;

use crate::core::{FieldVariant, Size};
use rune::{
    El, Key, KeyEvent, KeyHandler, StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};
use rune_kit::{Kit, State};

use crate::components::common::{hero_tokens, nonblank, scoped_key};
use crate::components::forms::field::{Description, FieldError, Label};
use crate::components::forms::{apply_field_surface, field_text_style};

type StrTxCb = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

fn slot_dimensions(size: Size) -> (f32, f32, f32) {
    // (width, height, gap) — Md matches HeroGPUI `input_otp.rs:882`.
    match size {
        Size::Sm => (32.0, 34.0, 6.0),
        Size::Md => (38.0, 40.0, 8.0),
        Size::Lg => (44.0, 46.0, 10.0),
    }
}

/// A segmented one-time-passcode input built on `rune` and `rune-headless`.
///
/// Focus the control (or click any slot) and type digits (or alphanumeric
/// characters when [`Self::alphanumeric`] is enabled); press `Backspace` or
/// `Delete` to remove the last entered character.
pub struct InputOtp {
    key: String,
    length: usize,
    value: String,
    mask: bool,
    alphanumeric: bool,
    variant: FieldVariant,
    size: Size,
    label: Option<String>,
    hide_label: bool,
    description: Option<String>,
    error_message: Option<String>,
    is_invalid: bool,
    is_disabled: bool,
    is_read_only: bool,
    is_required: bool,
    is_focused: bool,
    state: State,
    on_change: Option<StrTxCb>,
    on_complete: Option<StrTxCb>,
}

impl InputOtp {
    /// Creates an OTP input with `length` slots displaying `value`.
    pub fn new(key: impl Into<String>, length: usize, value: impl Into<String>) -> Self {
        let length = length.max(1);
        let value = value.into();
        Self {
            key: nonblank(key).unwrap_or_else(|| "input-otp".to_owned()),
            length,
            value,
            mask: false,
            alphanumeric: false,
            variant: FieldVariant::Primary,
            size: Size::Md,
            label: None,
            hide_label: false,
            description: None,
            error_message: None,
            is_invalid: false,
            is_disabled: false,
            is_read_only: false,
            is_required: false,
            is_focused: false,
            state: State::Rest,
            on_change: None,
            on_complete: None,
        }
    }

    /// Sets the number of OTP slots (at least `1`).
    pub fn length(mut self, length: usize) -> Self {
        self.length = length.max(1);
        self
    }

    /// Sets the current entered code string.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Masks entered characters with bullet glyphs (`•`).
    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = mask;
        self
    }

    /// Allows ASCII alphanumeric characters in addition to digits.
    pub fn alphanumeric(mut self, allow: bool) -> Self {
        self.alphanumeric = allow;
        self
    }

    /// Sets the slot surface variant (`Primary` or `Secondary`).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the visible and accessible label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Keeps [`Self::label`] for accessibility while hiding the visible label heading.
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.hide_label = hide;
        self
    }

    /// Sets optional helper description text.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets a validation error message (marks the control invalid).
    pub fn error_message(mut self, message: impl Into<String>) -> Self {
        self.error_message = nonblank(message);
        self
    }

    /// Marks the OTP input invalid (`aria-invalid` and danger slot borders).
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self
    }

    /// Disables the OTP input, dimming all slots and dropping input handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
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

    /// Prevents editing while keeping focus and selection readable.
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.is_read_only = read_only;
        self
    }

    /// Marks the OTP input required (`aria-required`).
    pub fn is_required(mut self, required: bool) -> Self {
        self.is_required = required;
        self
    }

    /// Highlights the active slot as focused when driven by controlled focus state.
    pub fn is_focused(mut self, focused: bool) -> Self {
        self.is_focused = focused;
        self
    }

    /// Forces a visual state (`State::Rest` uses live interaction).
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Called whenever the OTP code changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, val, _tx| {
            if let Some(s) = s.cast::<S>() {
                f(s, val);
            }
        }));
        self
    }

    /// [`Self::on_change`] with access to [`Tx`].
    pub fn on_change_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, val, tx| {
            if let Some(s) = s.cast::<S>() {
                f(s, val, tx);
            }
        }));
        self
    }

    /// Called when the entered code reaches [`Self::length`] characters.
    pub fn on_complete<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_complete = Some(Rc::new(move |s, val, _tx| {
            if let Some(s) = s.cast::<S>() {
                f(s, val);
            }
        }));
        self
    }

    /// [`Self::on_complete`] with access to [`Tx`].
    pub fn on_complete_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_complete = Some(Rc::new(move |s, val, tx| {
            if let Some(s) = s.cast::<S>() {
                f(s, val, tx);
            }
        }));
        self
    }

    /// Builds the segmented OTP input element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.state == State::Disabled;
        let invalid = self.is_invalid || self.error_message.is_some();
        let (slot_w, slot_h, gap) = slot_dimensions(self.size);
        let radius = theme.layout.capped(theme.layout.field_radius);
        let chars: Vec<char> = self.value.chars().take(self.length).collect();
        let active_idx = chars.len().min(self.length.saturating_sub(1));
        let focused = (self.is_focused || self.state == State::Focus) && !disabled;

        let font = TextStyle {
            weight: 600.0,
            ..field_text_style(k, self.size)
        };

        let mut slots = row()
            .key(self.key.clone())
            .role("group")
            .gap(gap)
            .center_y()
            .focusable(!disabled)
            .disabled(disabled)
            .invalid(invalid)
            .required(self.is_required)
            .a11y_value(if self.mask {
                "•".repeat(chars.len())
            } else {
                chars.iter().collect::<String>()
            });
        if let Some(label) = &self.label {
            slots = slots.label(label.clone());
        } else {
            slots = slots.label("One-time passcode");
        }
        if let Some(err) = &self.error_message {
            slots = slots.description(err.clone());
        } else if let Some(desc) = &self.description {
            slots = slots.description(desc.clone());
        }

        for idx in 0..self.length {
            let ch = chars.get(idx).copied();
            let slot_focused = focused && idx == active_idx;
            let slot_state = if disabled {
                State::Disabled
            } else if slot_focused {
                State::Focus
            } else {
                self.state
            };
            let content = match ch {
                Some(_) if self.mask => text("•")
                    .font(font)
                    .color(theme.colors.field.foreground)
                    .a11y_hidden(),
                Some(c) => text(c.to_string())
                    .font(font)
                    .color(theme.colors.field.foreground)
                    .a11y_hidden(),
                None if slot_focused => el()
                    .key("caret")
                    .w(1.5)
                    .h((slot_h * 0.45).round())
                    .radius(1.0)
                    .fill(theme.colors.focus)
                    .a11y_hidden(),
                None => text("").font(font).a11y_hidden(),
            };

            let slot_label = match (&self.label, ch) {
                (Some(base), Some(c)) => {
                    format!("{base}, slot {} of {}: {c}", idx + 1, self.length)
                }
                (Some(base), None) => format!("{base}, slot {} of {}", idx + 1, self.length),
                (None, Some(c)) => format!("Slot {} of {}: {c}", idx + 1, self.length),
                (None, None) => format!("Slot {} of {}", idx + 1, self.length),
            };
            let mut box_el = el()
                .key(scoped_key(&self.key, &format!("slot{idx}")))
                .label(slot_label)
                .size(slot_w, slot_h)
                .center()
                .child(content);
            box_el = apply_field_surface(
                k,
                box_el,
                self.variant,
                radius,
                invalid,
                slot_focused,
                slot_state,
            );
            if !invalid
                && !disabled
                && !slot_focused
                && self.variant == FieldVariant::Primary
                && !theme.is_dark()
                && theme.colors.field.border.a == 0.0
            {
                box_el = box_el
                    .border_layout()
                    .border(theme.layout.border_width, theme.colors.border);
            }
            if !disabled {
                let focus_key = self.key.clone();
                box_el = box_el.hit().on_press(TxHandler::any(move |tx| {
                    tx.focus(focus_key.clone(), false);
                }));
            }
            slots = slots.child(box_el);
        }

        if !disabled && !self.is_read_only {
            let length = self.length;
            let current = self.value.clone();
            let alphanumeric = self.alphanumeric;
            let on_change = self.on_change.clone();
            let on_complete = self.on_complete.clone();
            let handler = KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| -> bool {
                let mut next: String = current.chars().take(length).collect();
                let changed = match &ev.key {
                    Key::Text(txt) => {
                        let before = next.chars().count();
                        for c in txt.chars() {
                            if next.chars().count() >= length {
                                break;
                            }
                            let allowed = if alphanumeric {
                                c.is_ascii_alphanumeric()
                            } else {
                                c.is_ascii_digit()
                            };
                            if allowed {
                                next.push(c);
                            }
                        }
                        next.chars().count() != before
                    }
                    Key::Backspace | Key::Delete => next.pop().is_some(),
                    _ => false,
                };
                if !changed {
                    return false;
                }
                if let Some(cb) = &on_change {
                    cb(s.reborrow(), &next, tx);
                }
                if next.chars().count() == length
                    && let Some(cb) = &on_complete
                {
                    cb(s, &next, tx);
                }
                true
            });
            slots = slots.on_key_handler(handler);
        }

        let show_label = !self.hide_label && self.label.is_some();
        if !show_label && self.description.is_none() && self.error_message.is_none() {
            return slots;
        }

        let mut root = col()
            .key(scoped_key(&self.key, "field"))
            .gap(4.0)
            .items_start();
        if show_label && let Some(label) = self.label {
            root = root.child(
                Label::new(label)
                    .key("label")
                    .is_required(self.is_required)
                    .is_disabled(disabled)
                    .size(self.size)
                    .build(k)
                    .a11y_hidden(),
            );
        }
        root = root.child(slots);
        if let Some(err) = self.error_message {
            root = root.child(FieldError::new(err).key("error").build(k));
        } else if let Some(desc) = self.description {
            root = root.child(
                Description::new(desc)
                    .key("description")
                    .build(k)
                    .a11y_hidden(),
            );
        }
        root
    }
}
