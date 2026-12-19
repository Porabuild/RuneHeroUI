//! HeroUI v3 `Input` and `TextArea` wrapping `rune_kit::TextInput` and
//! `rune_kit::TextArea` with HeroUI `FieldVariant`, `Size`, and invalid styling.

use crate::core::{FieldVariant, Size};
use rune::{El, Icon, TextEdit, Tx};
use rune_kit::{Kit, State};

use crate::components::common::nonblank;
use crate::components::forms::{field_text_style, themed_field_kit};

/// A single-line text input wrapping [`rune_kit::TextInput`] with HeroUI
/// [`FieldVariant`], [`Size`], focus ring, and invalid styling.
///
/// [`Self::label`] and [`Self::description`] are accessibility-only, matching
/// [`rune_kit::TextInput`]; wrap in [`crate::components::forms::Field`] for a visible label
/// and error message.
pub struct Input {
    key: Option<String>,
    variant: FieldVariant,
    size: Size,
    is_invalid: bool,
    is_disabled: bool,
    state: State,
    width: Option<Option<f32>>,
    inner: rune_kit::TextInput,
}

impl Input {
    /// Creates a single-line input bound to `edit`.
    pub fn new(edit: &TextEdit) -> Self {
        Self {
            key: None,
            variant: FieldVariant::Primary,
            size: Size::Md,
            is_invalid: false,
            is_disabled: false,
            state: State::Rest,
            width: Some(None),
            inner: rune_kit::TextInput::new(edit),
        }
    }

    /// Sets an explicit element key on the outer field container (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the field emphasis variant (`Primary` carries the light-mode field shadow;
    /// `Secondary` is flat).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the placeholder text shown when empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.inner = self.inner.placeholder(placeholder);
        self
    }

    /// Sets the accessible name of the input (not drawn; wrap in [`crate::components::forms::Field`]
    /// for a visible label).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.inner = self.inner.label(label);
        self
    }

    /// Sets the accessible description of the input (not drawn).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.inner = self.inner.description(description);
        self
    }

    /// Marks the input invalid (`aria-invalid` and danger border/ring).
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self.inner = self.inner.invalid(invalid);
        self
    }

    /// Disables the input, dimming it and dropping edit handlers.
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

    /// Makes the input read-only (`aria-readonly`).
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.inner = self.inner.read_only(read_only);
        self
    }

    /// Marks the input as required (`aria-required`).
    pub fn is_required(mut self, required: bool) -> Self {
        self.inner = self.inner.required(required);
        self
    }

    /// Masks entered text like a password field.
    pub fn secure(mut self) -> Self {
        self.inner = self.inner.secure();
        self
    }

    /// Caps input length to `n` Unicode scalar values.
    pub fn max_len(mut self, n: usize) -> Self {
        self.inner = self.inner.max_len(n);
        self
    }

    /// Adds a leading static icon inside the input box.
    pub fn leading_icon(mut self, icon: &'static Icon) -> Self {
        self.inner = self.inner.leading_icon(icon);
        self
    }

    /// Adds a leading element inside the input box.
    pub fn leading(mut self, el: El) -> Self {
        self.inner = self.inner.leading(el);
        self
    }

    /// Adds a trailing element inside the input box.
    pub fn trailing(mut self, el: El) -> Self {
        self.inner = self.inner.trailing(el);
        self
    }

    /// Enables the built-in clear button.
    pub fn clear_button(mut self) -> Self {
        self.inner = self.inner.clear_button();
        self
    }

    /// Enables the built-in copy button (hidden when [`Self::secure`] is set).
    pub fn copy_button(mut self) -> Self {
        self.inner = self.inner.copy_button();
        self
    }

    /// Sets an explicit width in points, or `None` to fill the parent width (default).
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = Some(width);
        self
    }

    /// Forces a visual state (`State::Rest` uses live interaction).
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Connects the mutable [`TextEdit`] lens in application state.
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.inner = self.inner.on_edit(f);
        self
    }

    /// Fallible version of [`Self::on_edit`].
    pub fn on_edit_opt<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> Option<&'a mut TextEdit> + 'static,
    ) -> Self {
        self.inner = self.inner.on_edit_opt(f);
        self
    }

    /// Called when the input text changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_change(f);
        self
    }

    /// Called when the user submits the input (Return).
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_submit(f);
        self
    }

    /// Called when the input loses focus (including window deactivation).
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_blur(f);
        self
    }

    /// Called on in-window focus gain (`true`) and loss (`false`).
    pub fn on_focus_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_focus_change(f);
        self
    }

    /// Intercepts key events on the inner editor.
    pub fn on_key<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &rune::KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.inner = self.inner.on_key(f);
        self
    }

    /// Builds the input element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let themed = themed_field_kit(k, self.variant, self.size, self.is_invalid);
        let style = field_text_style(&themed, self.size);
        let mut input = self
            .inner
            .text_style(style)
            .width(self.width.flatten())
            .state(if self.is_disabled {
                State::Disabled
            } else {
                self.state
            });
        if self.size == Size::Lg {
            input = input.large();
        }
        let mut el = input.build(&themed);
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// A multi-line text area wrapping [`rune_kit::TextArea`] with HeroUI
/// [`FieldVariant`], [`Size`], and newline-on-Return defaults.
///
/// Unlike `rune_kit::TextArea` (which defaults to submit-on-Return for chat
/// composers), HeroUI `TextArea` defaults to `.return_inserts_newline(true)`.
pub struct TextArea {
    key: Option<String>,
    variant: FieldVariant,
    size: Size,
    is_invalid: bool,
    is_disabled: bool,
    state: State,
    width: Option<Option<f32>>,
    inner: rune_kit::TextArea,
}

impl TextArea {
    /// Creates a multi-line text area bound to `edit`, defaulting to
    /// `return_inserts_newline(true)` and 3 visible rows.
    pub fn new(edit: &TextEdit) -> Self {
        Self {
            key: None,
            variant: FieldVariant::Primary,
            size: Size::Md,
            is_invalid: false,
            is_disabled: false,
            state: State::Rest,
            width: Some(None),
            inner: rune_kit::TextArea::new(edit).return_inserts_newline(true),
        }
    }

    /// Sets an explicit element key on the outer container (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the field emphasis variant (`Primary` or `Secondary`).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the minimum visible row count.
    pub fn rows(mut self, rows: usize) -> Self {
        self.inner = self.inner.rows(rows);
        self
    }

    /// Automatically grows between `min_rows` and `max_rows` as text wraps.
    pub fn auto_grow(mut self, min_rows: usize, max_rows: usize) -> Self {
        self.inner = self.inner.auto_grow(min_rows, max_rows);
        self
    }

    /// Caps the maximum height in logical points.
    pub fn max_height(mut self, height: f32) -> Self {
        self.inner = self.inner.max_height(height);
        self
    }

    /// Overrides whether plain `Return` inserts a newline (defaults to `true`).
    pub fn return_inserts_newline(mut self, on: bool) -> Self {
        self.inner = self.inner.return_inserts_newline(on);
        self
    }

    /// Sets the placeholder text shown when empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.inner = self.inner.placeholder(placeholder);
        self
    }

    /// Sets the accessible name (not drawn; wrap in [`crate::components::forms::Field`] for a visible label).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.inner = self.inner.label(label);
        self
    }

    /// Sets the accessible description (not drawn).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.inner = self.inner.description(description);
        self
    }

    /// Marks the text area invalid (`aria-invalid` and danger border/ring).
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self.inner = self.inner.invalid(invalid);
        self
    }

    /// Disables the text area, dimming it and dropping edit handlers.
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

    /// Makes the text area read-only (`aria-readonly`).
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.inner = self.inner.read_only(read_only);
        self
    }

    /// Marks the text area required (`aria-required`).
    pub fn is_required(mut self, required: bool) -> Self {
        self.inner = self.inner.required(required);
        self
    }

    /// Caps input length to `n` Unicode scalar values.
    pub fn max_len(mut self, n: usize) -> Self {
        self.inner = self.inner.max_len(n);
        self
    }

    /// Sets an explicit width in points, or `None` to fill the parent width (default).
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = Some(width);
        self
    }

    /// Forces a visual state (`State::Rest` uses live interaction).
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Connects the mutable [`TextEdit`] lens in application state.
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.inner = self.inner.on_edit(f);
        self
    }

    /// Fallible version of [`Self::on_edit`].
    pub fn on_edit_opt<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> Option<&'a mut TextEdit> + 'static,
    ) -> Self {
        self.inner = self.inner.on_edit_opt(f);
        self
    }

    /// Called when the text changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_change(f);
        self
    }

    /// Called when the user submits (`Cmd/Ctrl+Return` by default).
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_submit(f);
        self
    }

    /// Called when the text area loses focus.
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_blur(f);
        self
    }

    /// Called on in-window focus gain (`true`) and loss (`false`).
    pub fn on_focus_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_focus_change(f);
        self
    }

    /// Intercepts key events on the inner editor.
    pub fn on_key<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &rune::KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.inner = self.inner.on_key(f);
        self
    }

    /// Builds the text area element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let themed = themed_field_kit(k, self.variant, self.size, self.is_invalid);
        let mut el = self
            .inner
            .width(self.width.flatten())
            .state(if self.is_disabled {
                State::Disabled
            } else {
                self.state
            })
            .build(&themed);
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}
