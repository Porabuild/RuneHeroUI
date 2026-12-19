//! HeroUI v3 `SearchField` combining a leading search icon, live `TextEdit`,
//! trailing clear `CloseButton` when non-empty, `Escape` clear, and optional
//! `Field` label/description/error chrome.

use std::rc::Rc;

use crate::components::buttons::CloseButton;
use crate::components::common::{
    control_height, control_icon_size, hero_tokens, nonblank, scoped_key,
};
use crate::components::forms::field::Field;
use crate::components::forms::{apply_field_surface, field_padding_x, field_text_style};
use crate::core::{FieldVariant, Size, Variant};
use crate::theme::IconName;
use rune::{El, Key, KeyEvent, KeyHandler, StateAccess, TextEdit, Tx, TxHandler, icon, row};
use rune_kit::{Kit, State};

type ClearLens = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;
type ActionCb = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;

/// A HeroUI v3 search input (`role="searchbox"`) with leading magnifying glass,
/// trailing clear [`CloseButton`] when non-empty, and `Escape` clearing.
pub struct SearchField {
    key: Option<String>,
    edit: Box<rune::el::InputSpec>,
    value_empty: bool,
    variant: FieldVariant,
    size: Size,
    placeholder: String,
    label: Option<String>,
    hide_label: bool,
    description: Option<String>,
    error_message: Option<String>,
    width: Option<f32>,
    is_invalid: bool,
    is_disabled: bool,
    is_read_only: bool,
    is_required: bool,
    state: State,
    edits: rune_headless::EditActs,
    clear_lens: Option<ClearLens>,
    on_change_cbs: Vec<ActionCb>,
    on_clear_cbs: Vec<ActionCb>,
}

impl SearchField {
    /// Creates a search field bound to `edit`.
    pub fn new(edit: &TextEdit) -> Self {
        Self {
            key: None,
            value_empty: edit.text.is_empty(),
            edit: rune::el::InputSpec::acquire_snapshot(edit),
            variant: FieldVariant::Primary,
            size: Size::Md,
            placeholder: "Search…".to_owned(),
            label: None,
            hide_label: false,
            description: None,
            error_message: None,
            width: None,
            is_invalid: false,
            is_disabled: false,
            is_read_only: false,
            is_required: false,
            state: State::Rest,
            edits: rune_headless::EditActs::default(),
            clear_lens: None,
            on_change_cbs: Vec::new(),
            on_clear_cbs: Vec::new(),
        }
    }

    /// Sets an explicit element key on the search field root (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the field surface variant (`Primary` or `Secondary`).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets placeholder text shown when the query is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the visible and accessible label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Keeps [`Self::label`] for accessibility while hiding the visible label text.
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.hide_label = hide;
        self
    }

    /// Sets optional supporting description text below the field.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets a validation error message (marks the field invalid).
    pub fn error_message(mut self, message: impl Into<String>) -> Self {
        self.error_message = nonblank(message);
        self
    }

    /// Sets an explicit width in logical points instead of filling the parent.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Marks the search field invalid (`aria-invalid` and danger border).
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self
    }

    /// Disables the search field, dimming it and dropping handlers.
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

    /// Makes the search field read-only (`aria-readonly`).
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.is_read_only = read_only;
        self
    }

    /// Marks the search field required (`aria-required`).
    pub fn is_required(mut self, required: bool) -> Self {
        self.is_required = required;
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
        let lens = Rc::new(f);
        let lens_edit = Rc::clone(&lens);
        self.edits.edit(move |s: &mut S| lens_edit(s));
        self.clear_lens = Some(Rc::new(move |s, _tx| {
            if let Some(app) = s.cast::<S>() {
                lens(app).clear();
            }
        }));
        self
    }

    /// Fallible version of [`Self::on_edit`].
    pub fn on_edit_opt<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> Option<&'a mut TextEdit> + 'static,
    ) -> Self {
        let lens = Rc::new(f);
        let lens_edit = Rc::clone(&lens);
        self.edits.edit_opt(move |s: &mut S| lens_edit(s));
        self.clear_lens = Some(Rc::new(move |s, _tx| {
            if let Some(app) = s.cast::<S>()
                && let Some(edit) = lens(app)
            {
                edit.clear();
            }
        }));
        self
    }

    /// Called whenever the query text changes or is cleared.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let cb = Rc::new(f);
        let cb_edit = Rc::clone(&cb);
        self.edits.change(move |s: &mut S, _tx| cb_edit(s));
        self.on_change_cbs.push(Rc::new(move |s, _tx| {
            if let Some(app) = s.cast::<S>() {
                cb(app);
            }
        }));
        self
    }

    /// [`Self::on_change`] with access to [`Tx`].
    pub fn on_change_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let cb = Rc::new(f);
        let cb_edit = Rc::clone(&cb);
        self.edits.change(move |s: &mut S, tx| cb_edit(s, tx));
        self.on_change_cbs.push(Rc::new(move |s, tx| {
            if let Some(app) = s.cast::<S>() {
                cb(app, tx);
            }
        }));
        self
    }

    /// Called when the user submits the search query via Enter.
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.edits.submit(move |s: &mut S, _tx| f(s));
        self
    }

    /// [`Self::on_submit`] with access to [`Tx`].
    pub fn on_submit_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    /// Called when the query is cleared via the trailing clear button or `Escape`.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let cb = Rc::new(f);
        self.on_clear_cbs.push(Rc::new(move |s, _tx| {
            if let Some(app) = s.cast::<S>() {
                cb(app);
            }
        }));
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

    /// Intercepts key events on the inner editor.
    pub fn on_key<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.edits.key(f);
        self
    }

    /// Builds the search field element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.state == State::Disabled;
        let invalid = self.is_invalid || self.error_message.is_some();
        let focused = self.edit.edit.focused;
        let height = control_height(self.size);
        let pad_x = field_padding_x(self.size);
        let radius = theme.layout.capped(theme.layout.field_radius);
        let style = field_text_style(k, self.size);
        let icon_side = control_icon_size(self.size);
        let base_key = self.key.as_deref().unwrap_or("search-field");

        let mut edits = self.edits;
        if !disabled && !self.is_read_only && !self.value_empty {
            let clear_lens = self.clear_lens.clone();
            let change_cbs = self.on_change_cbs.clone();
            let clear_cbs = self.on_clear_cbs.clone();
            edits.key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                if ev.key != Key::Escape {
                    return false;
                }
                if let Some(lens) = &clear_lens {
                    lens(s.reborrow(), tx);
                }
                for cb in &change_cbs {
                    cb(s.reborrow(), tx);
                }
                for cb in &clear_cbs {
                    cb(s.reborrow(), tx);
                }
                true
            }));
        }

        let raw = self
            .edit
            .into_text_input(style)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(theme.colors.field.foreground)
            .placeholder(self.placeholder.clone(), theme.colors.field.placeholder)
            .caret(theme.colors.field.foreground, k.selection());

        let input = rune_headless::TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone())
            .placeholder_text(self.placeholder)
            .description_opt(
                self.error_message
                    .clone()
                    .or_else(|| self.description.clone()),
            )
            .disabled(disabled)
            .invalid(invalid)
            .read_only(self.is_read_only)
            .required(self.is_required)
            .with_edits(edits)
            .build()
            .role("searchbox");

        let mut inner = row()
            .w_full()
            .h(height)
            .px(pad_x)
            .gap(8.0)
            .center_y()
            .clip_rounded(radius)
            .child(
                icon(IconName::Search.to_rune_icon(), icon_side)
                    .key("search-icon")
                    .color(theme.colors.muted)
                    .a11y_hidden(),
            )
            .child(input);

        if !self.value_empty && !self.is_read_only && !disabled {
            let clear_lens = self.clear_lens;
            let change_cbs = self.on_change_cbs;
            let clear_cbs = self.on_clear_cbs;
            let mut clear_el = CloseButton::new()
                .key(scoped_key(base_key, "clear"))
                .label("Clear search")
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .build(k);
            if clear_lens.is_some() || !change_cbs.is_empty() || !clear_cbs.is_empty() {
                clear_el = clear_el.chain_on_press(TxHandler::from_erased(move |mut s, tx| {
                    if let Some(lens) = &clear_lens {
                        lens(s.reborrow(), tx);
                    }
                    for cb in &change_cbs {
                        cb(s.reborrow(), tx);
                    }
                    for cb in &clear_cbs {
                        cb(s.reborrow(), tx);
                    }
                }));
            }
            inner = inner.child(clear_el);
        }

        // Keep `clip_rounded` inside `apply_field_surface` so light-mode
        // `--field-shadow` paints unclipped.
        let mut shell = rune_headless::TextField::textbox_container(row())
            .h(height)
            .child(inner);
        shell = match self.width {
            Some(w) => shell.w(w),
            None => shell.w_full(),
        };
        let styled = apply_field_surface(
            k,
            shell,
            self.variant,
            radius,
            invalid,
            focused,
            if disabled {
                State::Disabled
            } else {
                self.state
            },
        );
        let control = if let Some(key) = &self.key {
            styled.key(key.clone())
        } else {
            styled
        };

        let show_label = !self.hide_label && self.label.is_some();
        if !show_label && self.description.is_none() && self.error_message.is_none() {
            return control;
        }

        let mut field = Field::new()
            .key(scoped_key(base_key, "field"))
            .is_required(self.is_required)
            .is_disabled(disabled)
            .size(self.size)
            .control(control);
        if show_label && let Some(label) = self.label {
            field = field.label(label);
        }
        if let Some(desc) = self.description {
            field = field.description(desc);
        }
        if let Some(err) = self.error_message {
            field = field.error(err);
        }
        field.build(k)
    }
}
