//! HeroUI v3 `DateField` — segmented civil date input backed by
//! `rune_headless::DateField`.

use std::ops::RangeInclusive;

use rune::{El, KeyEvent, Tx, col, row};
use rune_headless::date_time::{
    DateField as HeadlessDateField, DateFieldFormat, DateFieldState, DateLabels, DateOrder,
    DateSegment, DateValue, Weekday,
};
use rune_kit::{Kit, State};

use crate::components::common::{control_height, hero_tokens, nonblank};
use crate::components::dates::{DateSegmentLook, date_field_shell, en_us_date_format};
use crate::components::forms::{Description, FieldError, Label, field_padding_x};
use crate::core::{FieldVariant, Size};

/// Segmented local civil date input styled with HeroUI v3 field chrome.
///
/// Wraps [`rune_headless::date_time::DateField`] (`show_picker(false)`) for full
/// `role="group"` / `role="spinbutton"` keyboard segment navigation, digit
/// entry, arrow stepping, paste handling, and validation bounds.
pub struct DateField {
    inner: HeadlessDateField,
    key: Option<String>,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    variant: FieldVariant,
    size: Size,
    width: Option<f32>,
    is_required: bool,
    is_invalid: bool,
    is_read_only: bool,
    is_disabled: bool,
    visual_state: State,
    force_leading_zeros: bool,
    has_custom_format: bool,
    highlight_segment: Option<DateSegment>,
    leading: Option<El>,
    trailing: Option<El>,
}

impl DateField {
    /// Creates a HeroUI segmented date field displaying `state`.
    ///
    /// Defaults to en-US `M / D / YYYY` order without forced leading zeros
    /// (matching HeroUI v3), [`FieldVariant::Primary`], and [`Size::Md`].
    pub fn new(state: &DateFieldState) -> Self {
        Self {
            inner: HeadlessDateField::new(state)
                .show_picker(false)
                .format(en_us_date_format()),
            key: None,
            label: None,
            description: None,
            error: None,
            variant: FieldVariant::Primary,
            size: Size::Md,
            width: None,
            is_required: false,
            is_invalid: false,
            is_read_only: false,
            is_disabled: false,
            visual_state: State::Rest,
            force_leading_zeros: false,
            has_custom_format: false,
            highlight_segment: None,
            leading: None,
            trailing: None,
        }
    }

    /// Sets an explicit key prefix for the field wrapper and inner segments.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        let key = nonblank(key);
        if let Some(ref k) = key {
            self.inner = self.inner.key(k.clone());
        }
        self.key = key;
        self
    }

    /// Sets the visible and accessible field label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = nonblank(label);
        if let Some(ref l) = label {
            self.inner = self.inner.label(l.clone());
        }
        self.label = label;
        self
    }

    /// Sets the muted helper description shown below the field.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        let description = nonblank(description);
        if let Some(ref d) = description {
            self.inner = self.inner.description(d.clone());
        }
        self.description = description;
        self
    }

    /// Sets an assertive validation error message shown below the field.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = nonblank(error);
        self
    }

    /// Sets the field emphasis variant (`Primary` carries the light-mode shadow).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets an explicit outer width in points (defaults to filling parent width).
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    /// Sets the date segment order (`Ymd`, `Mdy`, or `Dmy`).
    pub fn date_order(mut self, order: DateOrder) -> Self {
        self.has_custom_format = true;
        self.inner = self.inner.date_order(order);
        self
    }

    /// Sets the complete segment order, separators, trailing literal, and padding.
    pub fn format(mut self, format: DateFieldFormat) -> Self {
        self.has_custom_format = true;
        self.inner = self.inner.format(format);
        self
    }

    /// Sets both gap separators between date segments.
    pub fn separator(mut self, sep: &str) -> Self {
        self.has_custom_format = true;
        self.inner = self.inner.separator(sep);
        self
    }

    /// Sets explicit gap separators and optional trailing literal.
    pub fn separators(mut self, separators: [&str; 2], trailing: &str) -> Self {
        self.has_custom_format = true;
        self.inner = self.inner.separators(separators, trailing);
        self
    }

    /// Derives segment order and separators from a BCP 47 or POSIX locale tag.
    pub fn locale(mut self, locale: &str) -> Self {
        self.has_custom_format = true;
        self.inner = self.inner.locale(locale);
        self
    }

    /// Sets the first weekday column used when locale formatting is applied.
    pub fn first_day_of_week(mut self, day: Weekday) -> Self {
        self.inner = self.inner.first_day_of_week(day);
        self
    }

    /// Forces two-digit zero padding on month and day segments when `true`.
    pub fn should_force_leading_zeros(mut self, force: bool) -> Self {
        self.force_leading_zeros = force;
        self
    }

    /// Overrides localized accessible labels and placeholder text for segments.
    pub fn labels(mut self, labels: DateLabels) -> Self {
        self.inner = self.inner.labels(labels);
        self
    }

    /// Sets the inclusive minimum valid date.
    pub fn min(mut self, min: DateValue) -> Self {
        self.inner = self.inner.min(min);
        self
    }

    /// Sets the inclusive maximum valid date.
    pub fn max(mut self, max: DateValue) -> Self {
        self.inner = self.inner.max(max);
        self
    }

    /// Sets both inclusive minimum and maximum valid dates.
    pub fn range(mut self, range: RangeInclusive<DateValue>) -> Self {
        self.inner = self.inner.range(range);
        self
    }

    /// Controls whether clearing a segment produces `None` (default `true`).
    pub fn allow_empty(mut self, allow: bool) -> Self {
        self.inner = self.inner.allow_empty(allow);
        self
    }

    /// Marks the field as required (displays the required asterisk on [`Label`]).
    pub fn is_required(mut self, required: bool) -> Self {
        self.is_required = required;
        self
    }

    /// Marks the field invalid (`aria-invalid` and danger border/segment colors).
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self
    }

    /// Alias for [`Self::is_invalid`].
    pub fn invalid(self, invalid: bool) -> Self {
        self.is_invalid(invalid)
    }

    /// Keeps focus and navigation active while refusing edits.
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.is_read_only = read_only;
        self
    }

    /// Alias for [`Self::is_read_only`].
    pub fn read_only(self, read_only: bool) -> Self {
        self.is_read_only(read_only)
    }

    /// Disables the field, dimming it and dropping edit handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        if disabled {
            self.visual_state = State::Disabled;
        } else if self.visual_state == State::Disabled {
            self.visual_state = State::Rest;
        }
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Forces a visual state (`State::Rest` uses live interaction).
    pub fn state(mut self, state: State) -> Self {
        self.visual_state = state;
        self
    }

    /// Visually highlights a segment pill (useful for focused static showcases).
    pub fn highlight_segment(mut self, segment: Option<DateSegment>) -> Self {
        self.highlight_segment = segment;
        self
    }

    /// Places a decorative leading slot inside the field box before the segments.
    pub fn leading(mut self, leading: El) -> Self {
        self.leading = Some(leading);
        self
    }

    /// Places a trailing slot inside the field box after the segments.
    pub fn trailing(mut self, trailing: El) -> Self {
        self.trailing = Some(trailing);
        self
    }

    /// Binds this field to its [`DateFieldState`] in application state.
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut DateFieldState + 'static,
    ) -> Self {
        self.inner = self.inner.on_edit(f);
        self
    }

    /// Called whenever the accepted [`DateValue`] changes.
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<DateValue>) + 'static,
    ) -> Self {
        self.inner = self.inner.on_change(f);
        self
    }

    /// [`Self::on_change`] with access to [`Tx`].
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<DateValue>, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_change_tx(f);
        self
    }

    /// Called when the user commits a date via Enter, blur, or stepping.
    pub fn on_commit<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<DateValue>) + 'static,
    ) -> Self {
        self.inner = self.inner.on_commit(f);
        self
    }

    /// [`Self::on_commit`] with access to [`Tx`].
    pub fn on_commit_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<DateValue>, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_commit_tx(f);
        self
    }

    /// Called when focus enters (`true`) or leaves (`false`) the field.
    pub fn on_focus_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_focus_change(f);
        self
    }

    /// Intercepts keys while any segment has focus.
    pub fn on_key<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.inner = self.inner.on_key(f);
        self
    }

    /// Builds the date field element using HeroUI tokens from `k`.
    pub fn build(mut self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.visual_state == State::Disabled;
        let invalid =
            (self.is_invalid || self.error.is_some() || self.inner.state_ref().is_invalid())
                && !disabled;
        let is_focused = self.inner.state_ref().is_focused();
        let look = DateSegmentLook::from_kit(k, theme, self.size);
        let height = control_height(self.size);
        let px = field_padding_x(self.size);
        let highlight = self.highlight_segment;
        let force_zeros = self.force_leading_zeros;

        if !self.has_custom_format {
            let mut fmt = en_us_date_format();
            if force_zeros {
                fmt = fmt.with_padding(true, true);
            }
            self.inner = self.inner.format(fmt);
        }

        let box_base = row()
            .w_full()
            .h(height)
            .px(px)
            .gap(8.0)
            .center_y()
            .shrink()
            .min_w(0.0);
        let box_container = date_field_shell(
            k,
            box_base,
            self.variant,
            invalid,
            is_focused,
            self.visual_state,
        );

        let mut inner = self
            .inner
            .show_picker(false)
            .invalid(invalid)
            .read_only(self.is_read_only)
            .disabled(disabled)
            .container(box_container)
            .segments_container(row().grow(1.0).shrink().min_w(0.0).center_y().gap(1.0))
            .render_segment(move |seg| {
                let display = if force_zeros && !seg.placeholder && seg.segment != DateSegment::Year
                {
                    if let Ok(n) = seg.display.parse::<u32>() {
                        format!("{n:02}")
                    } else {
                        seg.display.to_owned()
                    }
                } else {
                    seg.display.to_owned()
                };
                look.render(seg, &display, highlight == Some(seg.segment))
            })
            .render_separator_str(move |glyph| look.date_separator(glyph, true));

        if let Some(leading) = self.leading {
            inner = inner.leading(leading);
        }

        let (field_box, _) = inner.build_parts();
        let field_box = match self.trailing {
            Some(trailing) => {
                // Keep the trailing slot inside the same visual surface by
                // wrapping `segments` + `trailing` cleanly on the right edge.
                field_box.child(trailing)
            }
            None => field_box,
        };

        let mut root = col().gap(2.0);
        if let Some(ref key) = self.key {
            root = root.key(format!("{key}-field"));
        }
        root = match self.width {
            Some(w) => root.w(w),
            None => root.w_full(),
        };
        if let Some(label) = self.label {
            root = root.child(
                Label::new(label)
                    .size(self.size)
                    .is_required(self.is_required)
                    .is_disabled(disabled)
                    .build(k),
            );
        }
        root = root.child(field_box);
        if let Some(error) = self.error {
            root = root.child(FieldError::new(error).build(k));
        } else if let Some(description) = self.description {
            root = root.child(Description::new(description).build(k));
        }
        root
    }
}
