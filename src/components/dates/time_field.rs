//! HeroUI v3 `TimeField` — segmented civil time input backed by
//! `rune_headless::TimeField`.

use std::ops::RangeInclusive;
use std::rc::Rc;

use rune::{El, KeyEvent, Tx, TxHandler, col, el, icon, row};
use rune_headless::date_time::{
    DateLabels, HourCycle, TimeField as HeadlessTimeField, TimeFieldState, TimeSegment,
    TimeSeparator, TimeValue,
};
use rune_kit::{Kit, State};

use crate::components::common::{control_height, hero_tokens, nonblank};
use crate::components::dates::{DateSegmentLook, date_field_shell};
use crate::components::forms::{Description, FieldError, Label, field_padding_x};
use crate::core::{FieldVariant, Size};
use crate::theme::IconName;

type StepLens = Rc<dyn Fn(rune::StateAccess<'_>, i32, u8, u8, &mut Tx)>;

/// Segmented local wall-clock time input styled with HeroUI v3 field chrome.
///
/// Wraps [`rune_headless::date_time::TimeField`] for full `role="group"` /
/// `role="spinbutton"` keyboard segment navigation, 12-hour and 24-hour cycles,
/// digit entry, arrow stepping, paste handling, and validation bounds.
pub struct TimeField {
    inner: HeadlessTimeField,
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
    cycle: HourCycle,
    minute_step: u8,
    second_step: u8,
    force_leading_zeros: bool,
    hide_steppers: bool,
    highlight_segment: Option<TimeSegment>,
    leading: Option<El>,
    trailing: Option<El>,
    step_lens: Option<StepLens>,
}

impl TimeField {
    /// Creates a HeroUI segmented time field displaying `state`.
    ///
    /// Defaults to 12-hour mode (`HH : MM AM/PM`) without forced leading zeros
    /// on the hour segment, showing the trailing up/down chevron stepper.
    pub fn new(state: &TimeFieldState) -> Self {
        Self {
            inner: HeadlessTimeField::new(state).hour_cycle(HourCycle::H12),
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
            cycle: HourCycle::H12,
            minute_step: 1,
            second_step: 1,
            force_leading_zeros: false,
            hide_steppers: false,
            highlight_segment: None,
            leading: None,
            trailing: None,
            step_lens: None,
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

    /// Sets the 12-hour or 24-hour display cycle (default [`HourCycle::H12`]).
    pub fn hour_cycle(mut self, cycle: HourCycle) -> Self {
        self.cycle = cycle;
        self.inner = self.inner.hour_cycle(cycle);
        self
    }

    /// Shorthand for selecting 12-hour (`true`) vs 24-hour (`false`) mode.
    pub fn hour_12(self, use_12_hour: bool) -> Self {
        self.hour_cycle(if use_12_hour {
            HourCycle::H12
        } else {
            HourCycle::H24
        })
    }

    /// Derives the 12-hour vs 24-hour cycle from a BCP 47 or POSIX locale tag.
    pub fn locale(mut self, locale: &str) -> Self {
        if let Some(cycle) = rune::hour_cycle::from_locale_tag(locale) {
            self.cycle = cycle;
        }
        self.inner = self.inner.locale(locale);
        self
    }

    /// Shows or hides the seconds segment (`HH : MM : SS`).
    pub fn show_seconds(mut self, show: bool) -> Self {
        self.inner = self.inner.show_seconds(show);
        self
    }

    /// Sets the minute increment used by `Up`/`Down` stepping (default `1`).
    pub fn minute_step(mut self, step: u8) -> Self {
        self.minute_step = step.clamp(1, 59);
        self.inner = self.inner.minute_step(self.minute_step);
        self
    }

    /// Sets the second increment used by `Up`/`Down` stepping (default `1`).
    pub fn second_step(mut self, step: u8) -> Self {
        self.second_step = step.clamp(1, 59);
        self.inner = self.inner.second_step(self.second_step);
        self
    }

    /// Forces two-digit zero padding on the 12-hour hour segment when `true`.
    pub fn should_force_leading_zeros(mut self, force: bool) -> Self {
        self.force_leading_zeros = force;
        self
    }

    /// Hides the trailing up/down chevron stepper control when `true` (default `false`).
    pub fn hide_steppers(mut self, hide: bool) -> Self {
        self.hide_steppers = hide;
        self
    }

    /// Overrides localized accessible labels and placeholder text for segments.
    pub fn labels(mut self, labels: DateLabels) -> Self {
        self.inner = self.inner.labels(labels);
        self
    }

    /// Sets the inclusive minimum valid time.
    pub fn min(mut self, min: TimeValue) -> Self {
        self.inner = self.inner.min(min);
        self
    }

    /// Sets the inclusive maximum valid time.
    pub fn max(mut self, max: TimeValue) -> Self {
        self.inner = self.inner.max(max);
        self
    }

    /// Sets both inclusive minimum and maximum valid times.
    pub fn range(mut self, range: RangeInclusive<TimeValue>) -> Self {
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
    pub fn highlight_segment(mut self, segment: Option<TimeSegment>) -> Self {
        self.highlight_segment = segment;
        self
    }

    /// Places a decorative leading slot inside the field box before the segments.
    pub fn leading(mut self, leading: El) -> Self {
        self.leading = Some(leading);
        self
    }

    /// Places a custom trailing slot inside the field box (replaces the default stepper).
    pub fn trailing(mut self, trailing: El) -> Self {
        self.trailing = Some(trailing);
        self
    }

    /// Binds this field to its [`TimeFieldState`] in application state.
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut TimeFieldState + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let for_step = Rc::clone(&f);
        self.step_lens = Some(Rc::new(move |s, delta, min_step, sec_step, _tx| {
            if let Some(app) = s.cast::<S>() {
                step_time_state(for_step(app), delta, min_step, sec_step);
            }
        }));
        self.inner = self.inner.on_edit(move |s: &mut S| f(s));
        self
    }

    /// Called whenever the accepted [`TimeValue`] changes.
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<TimeValue>) + 'static,
    ) -> Self {
        self.inner = self.inner.on_change(f);
        self
    }

    /// [`Self::on_change`] with access to [`Tx`].
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<TimeValue>, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_change_tx(f);
        self
    }

    /// Called when the user commits a time via Enter, blur, or stepping.
    pub fn on_commit<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<TimeValue>) + 'static,
    ) -> Self {
        self.inner = self.inner.on_commit(f);
        self
    }

    /// [`Self::on_commit`] with access to [`Tx`].
    pub fn on_commit_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<TimeValue>, &mut Tx) + 'static,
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

    /// Builds the time field element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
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
        let cycle = self.cycle;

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
            .invalid(invalid)
            .read_only(self.is_read_only)
            .disabled(disabled)
            .container(box_container)
            .segments_container(row().grow(1.0).shrink().min_w(0.0).center_y().gap(1.0))
            .render_segment(move |seg| {
                let display = if seg.segment == TimeSegment::Hour
                    && cycle == HourCycle::H12
                    && !force_zeros
                    && !seg.placeholder
                {
                    if let Ok(n) = seg.display.parse::<u32>() {
                        format!("{n}")
                    } else {
                        seg.display.to_owned()
                    }
                } else {
                    seg.display.to_owned()
                };
                look.render(seg, &display, highlight == Some(seg.segment))
            })
            .render_separator(move |kind| match kind {
                TimeSeparator::Colon => look.separator(":", true),
                TimeSeparator::Space => el().w(6.0).a11y_hidden(),
            });

        if let Some(leading) = self.leading {
            inner = inner.leading(leading);
        }

        let trailing = self.trailing.or_else(|| {
            (!self.hide_steppers).then(|| {
                let prefix = self.key.as_deref().unwrap_or("time-field");
                let icon_color = theme.colors.muted;
                let interactive = !disabled && !self.is_read_only;
                let min_step = self.minute_step;
                let sec_step = self.second_step;
                let mut col_btn = col().key(format!("{prefix}-steppers")).center().gap(0.0);
                if interactive && let Some(lens) = self.step_lens {
                    let lens_up = Rc::clone(&lens);
                    let up = row()
                        .key(format!("{prefix}-step-up"))
                        .role("button")
                        .label("Increment time")
                        .size(18.0, 12.0)
                        .center()
                        .cursor(theme.layout.cursor_interactive)
                        .hit()
                        .hover(theme.colors.default.color)
                        .child(
                            icon(IconName::ChevronUp.to_rune_icon(), 12.0)
                                .color(icon_color)
                                .a11y_hidden(),
                        )
                        .on_press(TxHandler::from_erased(move |s, tx| {
                            lens_up(s, 1, min_step, sec_step, tx);
                        }));
                    let down = row()
                        .key(format!("{prefix}-step-down"))
                        .role("button")
                        .label("Decrement time")
                        .size(18.0, 12.0)
                        .center()
                        .cursor(theme.layout.cursor_interactive)
                        .hit()
                        .hover(theme.colors.default.color)
                        .child(
                            icon(IconName::ChevronDown.to_rune_icon(), 12.0)
                                .color(icon_color)
                                .a11y_hidden(),
                        )
                        .on_press(TxHandler::from_erased(move |s, tx| {
                            lens(s, -1, min_step, sec_step, tx);
                        }));
                    col_btn = col_btn.child(up).child(down);
                } else {
                    col_btn = col_btn.child(
                        icon(IconName::ChevronsUpDown.to_rune_icon(), 14.0)
                            .color(icon_color)
                            .a11y_hidden(),
                    );
                }
                col_btn
            })
        });
        if let Some(trailing) = trailing {
            inner = inner.trailing(trailing);
        }

        let field_box = inner.build();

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

/// Steps the active segment (or `Hour` when idle) of `state` by `delta` (`+1` or `-1`).
fn step_time_state(state: &mut TimeFieldState, delta: i32, minute_step: u8, second_step: u8) {
    let base = state.value().unwrap_or(TimeValue::MIDNIGHT);
    let active = state.phase().active_segment().unwrap_or(TimeSegment::Hour);
    let next = match active {
        TimeSegment::Hour => {
            let h = (i32::from(base.hour()) + delta).rem_euclid(24) as u8;
            base.with_hour(h).unwrap_or(base)
        }
        TimeSegment::Minute => {
            let step = i32::from(minute_step.max(1));
            let m = (i32::from(base.minute()) + delta * step).rem_euclid(60) as u8;
            base.with_minute(m).unwrap_or(base)
        }
        TimeSegment::Second => {
            let step = i32::from(second_step.max(1));
            let sec = (i32::from(base.second()) + delta * step).rem_euclid(60) as u8;
            base.with_second(sec).unwrap_or(base)
        }
        TimeSegment::Period => base.with_pm(!base.is_pm()),
    };
    state.set_value(Some(next));
}
