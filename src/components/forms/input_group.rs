//! HeroUI v3 `InputGroup` combining prefix/suffix addons and an embedded
//! `TextEdit` input inside one shared `FieldVariant` surface, focus ring, and
//! invalid border.

use crate::core::{FieldVariant, InputGroupRole, Size};
use crate::theme::IconName;
use rune::{El, TextEdit, Tx, icon, row, text};
use rune_kit::{Kit, State};

use crate::components::common::{control_height, control_icon_size, hero_tokens, nonblank};
use crate::components::forms::{apply_field_surface, field_padding_x, field_text_style};

enum Addon {
    Text(String),
    Icon(IconName),
    Element(El),
}

/// A composite input group sharing one HeroUI [`FieldVariant`] surface, focus
/// ring, and invalid border across optional prefix/suffix addons and an
/// embedded [`TextEdit`] input.
pub struct InputGroup {
    key: Option<String>,
    edit: Box<rune::el::InputSpec>,
    variant: FieldVariant,
    size: Size,
    role: InputGroupRole,
    placeholder: String,
    label: Option<String>,
    description: Option<String>,
    prefix: Option<Addon>,
    suffix: Option<Addon>,
    width: Option<f32>,
    is_invalid: bool,
    is_disabled: bool,
    is_read_only: bool,
    is_required: bool,
    secure: bool,
    max_len: Option<usize>,
    state: State,
    edits: rune_headless::EditActs,
}

impl InputGroup {
    /// Creates an input group bound to `edit`.
    pub fn new(edit: &TextEdit) -> Self {
        Self {
            key: None,
            edit: rune::el::InputSpec::acquire_snapshot(edit),
            variant: FieldVariant::Primary,
            size: Size::Md,
            role: InputGroupRole::Group,
            placeholder: String::new(),
            label: None,
            description: None,
            prefix: None,
            suffix: None,
            width: None,
            is_invalid: false,
            is_disabled: false,
            is_read_only: false,
            is_required: false,
            secure: false,
            max_len: None,
            state: State::Rest,
            edits: rune_headless::EditActs::default(),
        }
    }

    /// Sets an explicit element key on the outer group container (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the shared field surface variant (`Primary` or `Secondary`).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the container ARIA role (`Group`, `Region`, or `Presentation`).
    pub fn role(mut self, role: InputGroupRole) -> Self {
        self.role = role;
        self
    }

    /// Sets the embedded input placeholder text.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the accessible name on the embedded input.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets the accessible description on the embedded input.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets a custom element prefix addon inside the shared field box.
    pub fn prefix(mut self, el: El) -> Self {
        self.prefix = Some(Addon::Element(el));
        self
    }

    /// Sets a muted text prefix addon (for example `"https://"` or `"$"`).
    pub fn prefix_text(mut self, text: impl Into<String>) -> Self {
        self.prefix = Some(Addon::Text(text.into()));
        self
    }

    /// Sets a Lucide icon prefix addon.
    pub fn prefix_icon(mut self, icon_name: IconName) -> Self {
        self.prefix = Some(Addon::Icon(icon_name));
        self
    }

    /// Sets a custom element suffix addon inside the shared field box.
    pub fn suffix(mut self, el: El) -> Self {
        self.suffix = Some(Addon::Element(el));
        self
    }

    /// Sets a muted text suffix addon (for example `".com"` or `"USD"`).
    pub fn suffix_text(mut self, text: impl Into<String>) -> Self {
        self.suffix = Some(Addon::Text(text.into()));
        self
    }

    /// Sets a Lucide icon suffix addon.
    pub fn suffix_icon(mut self, icon_name: IconName) -> Self {
        self.suffix = Some(Addon::Icon(icon_name));
        self
    }

    /// Sets an explicit width in logical points instead of filling the parent.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Marks the input group invalid (`aria-invalid`, danger border, and focus ring).
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self
    }

    /// Disables the input group, dimming it and dropping edit handlers.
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

    /// Makes the embedded editor read-only (`aria-readonly`).
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.is_read_only = read_only;
        self
    }

    /// Marks the embedded editor required (`aria-required`).
    pub fn is_required(mut self, required: bool) -> Self {
        self.is_required = required;
        self
    }

    /// Masks entered text like a password field.
    pub fn secure(mut self) -> Self {
        self.secure = true;
        self
    }

    /// Caps input length to `n` Unicode scalar values.
    pub fn max_len(mut self, n: usize) -> Self {
        self.max_len = Some(n);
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
        self.edits.edit(f);
        self
    }

    /// Fallible version of [`Self::on_edit`].
    pub fn on_edit_opt<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> Option<&'a mut TextEdit> + 'static,
    ) -> Self {
        self.edits.edit_opt(f);
        self
    }

    /// Called when the embedded input text changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    /// Called when the user submits the embedded input.
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    /// Called when the embedded input loses focus.
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
        self
    }

    /// Called on in-window focus gain (`true`) and loss (`false`).
    pub fn on_focus_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.edits.focus_change(f);
        self
    }

    /// Intercepts key events on the embedded editor.
    pub fn on_key<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &rune::KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.edits.key(f);
        self
    }

    /// Builds the input group element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.state == State::Disabled;
        let focused = self.edit.edit.focused;
        let height = control_height(self.size);
        let pad_x = field_padding_x(self.size);
        let radius = theme.layout.capped(theme.layout.field_radius);
        let style = field_text_style(k, self.size);
        let icon_side = control_icon_size(self.size);

        let mut raw = self
            .edit
            .into_text_input(style)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(theme.colors.field.foreground)
            .placeholder(self.placeholder.clone(), theme.colors.field.placeholder)
            .caret(theme.colors.field.foreground, k.selection());
        if let Some(max_len) = self.max_len {
            raw = raw.max_len(max_len);
        }

        let input = rune_headless::TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone())
            .placeholder_text(self.placeholder)
            .description_opt(self.description)
            .disabled(disabled)
            .invalid(self.is_invalid)
            .read_only(self.is_read_only)
            .required(self.is_required)
            .secure(self.secure)
            .with_edits(self.edits)
            .build();

        let render_addon = |key: &'static str, addon: Addon| -> El {
            match addon {
                Addon::Text(s) => row()
                    .key(key)
                    .center_y()
                    .child(text(s).font(style).color(theme.colors.muted)),
                Addon::Icon(name) => row()
                    .key(key)
                    .center()
                    .child(icon(name.to_rune_icon(), icon_side).color(theme.colors.muted))
                    .a11y_hidden(),
                Addon::Element(e) => row().key(key).center_y().child(e),
            }
        };

        let mut inner = row()
            .w_full()
            .h(height)
            .px(pad_x)
            .gap(8.0)
            .center_y()
            .clip_rounded(radius);
        if let Some(prefix) = self.prefix {
            inner = inner.child(render_addon("prefix", prefix));
        }
        inner = inner.child(input);
        if let Some(suffix) = self.suffix {
            inner = inner.child(render_addon("suffix", suffix));
        }

        // Keep `clip_rounded` on the inner row so `apply_field_surface`'s
        // outer `--field-shadow` drop shadow is never clipped away.
        let mut shell = rune_headless::TextField::textbox_container(row())
            .h(height)
            .child(inner);
        shell = match self.width {
            Some(w) => shell.w(w),
            None => shell.w_full(),
        };

        let state = if disabled {
            State::Disabled
        } else {
            self.state
        };
        let styled = apply_field_surface(
            k,
            shell,
            self.variant,
            radius,
            self.is_invalid,
            focused,
            state,
        );

        let width = self.width;
        let mut out = match self.role {
            InputGroupRole::Group => {
                let mut g = row().role("group").child(styled);
                g = match width {
                    Some(w) => g.w(w),
                    None => g.w_full(),
                };
                if let Some(label) = self.label {
                    g = g.label(label);
                }
                g
            }
            InputGroupRole::Region => {
                let mut g = row().role("region").child(styled);
                g = match width {
                    Some(w) => g.w(w),
                    None => g.w_full(),
                };
                if let Some(label) = self.label {
                    g = g.label(label);
                }
                g
            }
            InputGroupRole::Presentation => styled,
        };
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}
