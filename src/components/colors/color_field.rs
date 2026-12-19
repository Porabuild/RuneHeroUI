//! HeroUI v3 `ColorField` for editing a hex color or individual [`ColorChannel`]
//! inside a [`FieldVariant`] surface with an optional leading [`ColorSwatch`].

use crate::components::common::{control_height, hero_tokens, nonblank};
use crate::components::forms::{Field, apply_field_surface, field_padding_x, field_text_style};
use crate::core::{FieldVariant, Size, SizeXl};
use rune::{El, Key, KeyEvent, TextEdit, Tx, row};
use rune_kit::{Kit, State};

use super::{
    ColorChannel, ColorSpace, ColorSwatch, PickerColor, channel_page_step, channel_step,
    parse_color_input,
};

type StepChannelWire =
    Box<dyn FnOnce(rune_headless::EditActs, PickerColor) -> rune_headless::EditActs>;
type SubmitColorWire = Box<
    dyn FnOnce(
        rune_headless::EditActs,
        PickerColor,
        Option<ColorChannel>,
        ColorSpace,
    ) -> rune_headless::EditActs,
>;

/// Editable text field for entering a `#RRGGBB` / `#RRGGBBAA` hex color or a
/// single numeric [`ColorChannel`] value, with validation and an optional
/// leading [`ColorSwatch`].
pub struct ColorField {
    key: Option<String>,
    edit: Box<rune::el::InputSpec>,
    raw_text: String,
    value: Option<PickerColor>,
    channel: Option<ColorChannel>,
    color_space: ColorSpace,
    variant: FieldVariant,
    size: Size,
    show_swatch: bool,
    prefix: Option<El>,
    suffix: Option<El>,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    placeholder: String,
    width: Option<f32>,
    is_invalid: bool,
    validate_input: bool,
    is_disabled: bool,
    is_read_only: bool,
    is_required: bool,
    state: State,
    edits: rune_headless::EditActs,
    step_wire: Option<StepChannelWire>,
    submit_wire: Option<SubmitColorWire>,
}

impl ColorField {
    /// Creates a color field bound to `edit`.
    pub fn new(edit: &TextEdit) -> Self {
        let raw_text = edit.text.clone();
        Self {
            key: None,
            edit: rune::el::InputSpec::acquire_snapshot(edit),
            raw_text,
            value: None,
            channel: None,
            color_space: ColorSpace::Hsb,
            variant: FieldVariant::Primary,
            size: Size::Md,
            show_swatch: true,
            prefix: None,
            suffix: None,
            label: None,
            description: None,
            error: None,
            placeholder: String::new(),
            width: None,
            is_invalid: false,
            validate_input: false,
            is_disabled: false,
            is_read_only: false,
            is_required: false,
            state: State::Rest,
            edits: rune_headless::EditActs::default(),
            step_wire: None,
            submit_wire: None,
        }
    }

    /// Sets an explicit element key on the outer field or input shell.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the displayed/committed [`PickerColor`]; when omitted, the leading
    /// swatch parses `edit.text`.
    pub fn value(mut self, value: impl Into<Option<PickerColor>>) -> Self {
        self.value = value.into();
        self
    }

    /// Switches this field to edit a single numeric [`ColorChannel`] instead of hex.
    pub fn channel(mut self, channel: ColorChannel) -> Self {
        self.channel = Some(channel);
        self
    }

    /// Sets the color space used when interpreting [`Self::channel`].
    pub fn color_space(mut self, space: ColorSpace) -> Self {
        self.color_space = space;
        self
    }

    /// Sets the HeroUI [`FieldVariant`] (`Primary` or `Secondary`).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the HeroUI [`Size`] scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Shows or hides the automatic leading [`ColorSwatch`] (default `true`).
    pub fn show_swatch(mut self, show: bool) -> Self {
        self.show_swatch = show;
        self
    }

    /// Replaces the leading swatch with custom prefix content.
    pub fn prefix(mut self, el: El) -> Self {
        self.prefix = Some(el);
        self
    }

    /// Adds trailing suffix content inside the field box.
    pub fn suffix(mut self, el: El) -> Self {
        self.suffix = Some(el);
        self
    }

    /// Sets the visible label displayed above the field via [`Field`].
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets muted helper description text beneath the field.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets an assertive validation error message (marks the field invalid).
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = nonblank(error);
        self
    }

    /// Sets placeholder text shown when the editor is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets an explicit width in logical points instead of filling the parent.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = Some(width);
        }
        self
    }

    /// Explicitly marks the field invalid.
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self
    }

    /// Automatically marks non-empty unparseable text invalid with a default error message.
    pub fn validate_input(mut self, enabled: bool) -> Self {
        self.validate_input = enabled;
        self
    }

    /// Disables the field, dimming it and dropping edit handlers.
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

    /// Marks the input read-only (`aria-readonly`).
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.is_read_only = read_only;
        self
    }

    /// Marks the field required (`aria-required` and required asterisk on label).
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
        self.edits.edit(f);
        self
    }

    /// Called when the input text changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    /// Parses the live editor buffer through `lens` on Return and invokes `f`
    /// with `Some(color)` when valid or `None` when empty/unparseable.
    pub fn on_submit_color<S: 'static>(
        mut self,
        lens: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
        f: impl Fn(&mut S, Option<PickerColor>) + 'static,
    ) -> Self {
        self.submit_wire = Some(Box::new(move |mut edits, base, channel, space| {
            edits.submit(move |s: &mut S, _tx: &mut Tx| {
                let text = lens(s).text.clone();
                let parsed = parse_color_input(base, channel, space, &text);
                f(s, parsed);
            });
            edits
        }));
        self
    }

    /// Steps [`Self::channel`] on `Up`/`Down`/`PageUp`/`PageDown`/`Home`/`End`
    /// when editing a single numeric channel.
    pub fn on_step_channel<S: 'static>(
        mut self,
        f: impl Fn(&mut S, PickerColor) + 'static,
    ) -> Self {
        let ch = self.channel;
        let space = self.color_space;
        self.step_wire = Some(Box::new(move |mut edits, base| {
            if let Some(channel) = ch {
                edits.key(move |s: &mut S, ev: &KeyEvent, _tx: &mut Tx| {
                    let Some(next) = step_channel_from_key(ev, base, channel, space) else {
                        return false;
                    };
                    f(s, next);
                    true
                });
            }
            edits
        }));
        self
    }

    /// Called when the user submits the input (Return).
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    /// Called when the input loses focus.
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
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

    /// Validates `text` against hex syntax (or numeric channel bounds when
    /// `channel` is set), returning the parsed [`PickerColor`] on success.
    pub fn parse_text(
        base: PickerColor,
        channel: Option<ColorChannel>,
        space: ColorSpace,
        text: &str,
    ) -> Option<PickerColor> {
        parse_color_input(base, channel, space, text)
    }

    /// Builds the color field element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.state == State::Disabled;
        let focused = self.edit.edit.focused;
        let height = control_height(self.size);
        let pad_x = field_padding_x(self.size);
        let radius = theme.layout.capped(theme.layout.field_radius);
        let style = field_text_style(k, self.size);

        let base_color = self.value.unwrap_or_default();
        let parsed = parse_color_input(base_color, self.channel, self.color_space, &self.raw_text);
        let swatch_color = self.value.or(parsed);

        let text_nonempty = !self.raw_text.trim().is_empty();
        let auto_invalid = self.validate_input && text_nonempty && parsed.is_none();
        let invalid = self.is_invalid || self.error.is_some() || auto_invalid;
        let effective_error = self.error.or_else(|| {
            auto_invalid.then(|| match self.channel {
                Some(ch) => format!("Enter a valid {} value.", ch.label()),
                None => "Enter a valid hex color.".to_owned(),
            })
        });

        let placeholder = if self.placeholder.is_empty() {
            match self.channel {
                Some(ch) => ch.label().to_owned(),
                None => "#000000".to_owned(),
            }
        } else {
            self.placeholder
        };

        let mut edits = self.edits;
        if !disabled && !self.is_read_only {
            if let Some(wire) = self.submit_wire {
                edits = wire(edits, base_color, self.channel, self.color_space);
            }
            if let Some(wire) = self.step_wire {
                edits = wire(edits, base_color);
            }
        }

        let raw = self
            .edit
            .into_text_input(style)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(theme.colors.field.foreground)
            .placeholder(placeholder.clone(), theme.colors.field.placeholder)
            .caret(theme.colors.field.foreground, k.selection());

        let input = rune_headless::TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone())
            .placeholder_text(placeholder)
            .description_opt(self.description.clone())
            .disabled(disabled)
            .invalid(invalid)
            .read_only(self.is_read_only)
            .required(self.is_required)
            .with_edits(edits)
            .build();

        let mut inner = row()
            .w_full()
            .h(height)
            .px(pad_x)
            .gap(8.0)
            .center_y()
            .clip_rounded(radius);

        if let Some(prefix) = self.prefix {
            inner = inner.child(row().key("prefix").center_y().child(prefix));
        } else if self.show_swatch {
            if let Some(color) = swatch_color {
                inner = inner.child(
                    row()
                        .key("swatch")
                        .center_y()
                        .child(ColorSwatch::new(color).size(SizeXl::Xs).build(k)),
                );
            }
        }
        inner = inner.child(input);
        if let Some(suffix) = self.suffix {
            inner = inner.child(row().key("suffix").center_y().child(suffix));
        }

        let mut shell = rune_headless::TextField::textbox_container(row())
            .h(height)
            .child(inner);
        shell = match self.width {
            Some(w) => shell.w(w),
            None => shell.w_full(),
        };

        let surface_state = if disabled {
            State::Disabled
        } else {
            self.state
        };
        let styled = apply_field_surface(
            k,
            shell,
            self.variant,
            radius,
            invalid,
            focused,
            surface_state,
        );

        if self.label.is_some() || self.description.is_some() || effective_error.is_some() {
            let mut field = Field::new()
                .is_required(self.is_required)
                .is_disabled(disabled)
                .size(self.size)
                .control(styled);
            if let Some(key) = self.key {
                field = field.key(key);
            }
            if let Some(label) = self.label {
                field = field.label(label);
            }
            if let Some(desc) = self.description {
                field = field.description(desc);
            }
            if let Some(err) = effective_error {
                field = field.error(err);
            }
            field.build(k)
        } else if let Some(key) = self.key {
            styled.key(key)
        } else {
            styled
        }
    }
}

fn step_channel_from_key(
    ev: &KeyEvent,
    cur: PickerColor,
    channel: ColorChannel,
    space: ColorSpace,
) -> Option<PickerColor> {
    if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt {
        return None;
    }
    let (min, max) = channel.range();
    let step = if ev.mods.shift {
        channel_page_step(channel)
    } else {
        channel_step(channel)
    };
    let now = cur.channel_in(channel, space);
    let next = match ev.key {
        Key::Up | Key::PageUp => now + step,
        Key::Down | Key::PageDown => now - step,
        Key::Home => min,
        Key::End => max,
        _ => return None,
    };
    Some(cur.with_channel_in(channel, space, next.clamp(min, max)))
}
