//! HeroUI v3 `Field`, `Label`, `Description`, and `FieldError` form primitives.

use crate::core::Size;
use rune::{El, col, row, text};
use rune_kit::Kit;

use crate::components::common::{control_font, hero_tokens, nonblank};
use crate::components::forms::danger_ink;

/// A HeroUI v3 form label with an optional required asterisk.
pub struct Label {
    key: Option<String>,
    text: String,
    is_required: bool,
    is_disabled: bool,
    size: Size,
}

impl Label {
    /// Creates a label displaying `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            key: None,
            text: text.into(),
            is_required: false,
            is_disabled: false,
            size: Size::Md,
        }
    }

    /// Sets an explicit element key on the label (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Appends a required indicator asterisk styled in `--danger`.
    pub fn is_required(mut self, required: bool) -> Self {
        self.is_required = required;
        self
    }

    /// Dims the label text to match a disabled control.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Sets the label size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Builds the label element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let font = rune::TextStyle {
            weight: 500.0,
            ..control_font(k, self.size)
        };
        let color = if self.is_disabled {
            theme.colors.muted
        } else {
            theme.colors.foreground
        };
        let mut r = row().gap(2.0).center_y();
        if let Some(key) = self.key {
            r = r.key(key);
        }
        r = r.child(text(self.text).key("text").font(font).color(color));
        if self.is_required {
            r = r.child(
                text("*")
                    .key("required")
                    .font(font)
                    .color(danger_ink(theme))
                    .a11y_hidden(),
            );
        }
        r
    }
}

/// Secondary muted helper text accompanying a form control.
pub struct Description {
    key: Option<String>,
    text: String,
}

impl Description {
    /// Creates a description displaying `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            key: None,
            text: text.into(),
        }
    }

    /// Sets an explicit element key on the description (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Builds the wrapped description element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let mut el = text(self.text)
            .font(k.ty.small)
            .color(tokens.theme.colors.muted)
            .wrap();
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// Assertive validation error message for a form control (`LiveRegion::Assertive`).
pub struct FieldError {
    key: Option<String>,
    message: String,
}

impl FieldError {
    /// Creates a field error message displaying `message`.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            key: None,
            message: message.into(),
        }
    }

    /// Sets an explicit element key on the error element (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Builds the assertive live-region error element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let mut el = text(self.message)
            .font(k.ty.small_medium)
            .color(danger_ink(&tokens.theme))
            .wrap();
        if let Some(key) = self.key {
            el = el.key(key);
        }
        rune_headless::TextField::error_live_region(el)
    }
}

/// A HeroUI v3 labelled form field wrapper combining [`Label`], optional
/// [`Description`], a control element, and an assertive [`FieldError`].
///
/// Delegates accessible grouping and control error attachment to
/// [`rune_headless::FieldGroup`] (matching [`rune_kit::Field`]) while honoring
/// HeroUI's required asterisk, typography, and `--danger` error color.
pub struct Field {
    key: Option<String>,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    is_required: bool,
    is_disabled: bool,
    size: Size,
    control: Option<El>,
}

impl Field {
    /// Creates an empty field wrapper.
    pub fn new() -> Self {
        Self {
            key: None,
            label: None,
            description: None,
            error: None,
            is_required: false,
            is_disabled: false,
            size: Size::Md,
            control: None,
        }
    }

    /// Sets an explicit element key on the field group (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the visible and accessible label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets helper description text (replaced visually by [`Self::error`] when present).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets or clears the assertive validation error message (blank strings clear it).
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = nonblank(error);
        self
    }

    /// Sets or clears the validation error message from an `Option`.
    pub fn error_opt(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.and_then(nonblank);
        self
    }

    /// Displays a required asterisk next to the label.
    pub fn is_required(mut self, required: bool) -> Self {
        self.is_required = required;
        self
    }

    /// Styles the label to match a disabled control.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Sets the label size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Mounts the field's inner control element (for example an `Input` or `TextArea`).
    pub fn control(mut self, control: El) -> Self {
        self.control = Some(control);
        self
    }

    /// Builds the field wrapper element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let trailing_desc = match (&self.error, &self.control) {
            (Some(err), None) => Some(err.as_str()),
            (Some(_), Some(_)) => None,
            (None, _) => self.description.as_deref(),
        };

        let mut container = col().gap(2.0).w_full().items_start();
        if let Some(key) = self.key {
            container = container.key(key);
        }

        let mut root = rune_headless::FieldGroup::new(container)
            .label_opt(self.label.clone())
            .description_opt(trailing_desc)
            .build();

        if let Some(label) = self.label {
            root = root.child(
                Label::new(label)
                    .key("label")
                    .is_required(self.is_required)
                    .is_disabled(self.is_disabled)
                    .size(self.size)
                    .build(k)
                    .a11y_hidden(),
            );
        }

        if let Some(mut control) = self.control {
            if let Some(err) = self.error.as_deref() {
                control = rune_headless::FieldGroup::attach_error(control, err);
            }
            root = root.child(control);
        }

        if let Some(err) = self.error {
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

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}
