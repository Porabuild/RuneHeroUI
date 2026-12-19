//! HeroUI v3 `RangeCalendar` — two-pick inclusive date-range month grid backed
//! by `rune_headless::DatePicker`.

use std::ops::RangeInclusive;
use std::rc::Rc;

use rune::{El, Tx, col, el, row};
use rune_headless::date_time::{
    CalendarMonth, DateLabels, DatePicker as HeadlessDatePicker, DatePickerState, DateRange,
    DateValue, Weekday,
};
use rune_kit::{Kit, State};

use crate::components::common::{hero_tokens, nonblank};
use crate::components::dates::{
    CalendarStyleTokens, MULTI_MONTH_GAP, WEEK_ROW_GAP, calendar_total_width,
    en_us_calendar_labels, month_has_sixth_row, style_calendar_heading, style_calendar_nav,
    style_calendar_weekday, style_range_calendar_day,
};

/// Two-pick inclusive date-range calendar styled with HeroUI v3 tokens.
///
/// Pass a [`DatePickerState`] created with [`DatePickerState::new_range`],
/// [`DatePickerState::for_month_range`], or
/// [`DatePickerState::with_range_focus`]. Renders continuous soft-accent range
/// tracks with circular solid endpoint caps and live hover/keyboard previews.
pub struct RangeCalendar {
    inner: HeadlessDatePicker,
    view_month: CalendarMonth,
    explicit_first_day: Option<Weekday>,
    locale_first_day: Option<Weekday>,
    months: usize,
    show_month_chevron: bool,
    has_custom_labels: bool,
    visual_state: State,
    footer: Option<El>,
}

impl RangeCalendar {
    /// Creates a HeroUI range calendar displaying `state`.
    pub fn new(state: &DatePickerState) -> Self {
        Self {
            inner: HeadlessDatePicker::new(state)
                .year_navigation(false)
                .labels(en_us_calendar_labels()),
            view_month: state.view_month(),
            explicit_first_day: None,
            locale_first_day: None,
            months: 1,
            show_month_chevron: true,
            has_custom_labels: false,
            visual_state: State::Rest,
            footer: None,
        }
    }

    /// Sets an explicit key prefix for the calendar and its controls.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        if let Some(key) = nonblank(key) {
            self.inner = self.inner.key(key);
        }
        self
    }

    /// Sets the accessible name for the range calendar grid.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.inner = self.inner.label(label);
        self
    }

    /// Overrides the localized month, weekday, navigation, and day labels.
    pub fn labels(mut self, labels: DateLabels) -> Self {
        self.has_custom_labels = true;
        self.inner = self.inner.labels(labels);
        self
    }

    /// Highlights `date` as today with a soft accent circle (`aria-current="date"`).
    pub fn today(mut self, date: DateValue) -> Self {
        self.inner = self.inner.today(date);
        self
    }

    /// Sets the inclusive minimum selectable date.
    pub fn min(mut self, min: DateValue) -> Self {
        self.inner = self.inner.min(min);
        self
    }

    /// Sets the inclusive maximum selectable date.
    pub fn max(mut self, max: DateValue) -> Self {
        self.inner = self.inner.max(max);
        self
    }

    /// Sets both inclusive minimum and maximum selectable dates.
    pub fn range(mut self, range: RangeInclusive<DateValue>) -> Self {
        self.inner = self.inner.range(range);
        self
    }

    /// Sets the first weekday column (overrides any [`Self::locale`]).
    pub fn first_day_of_week(mut self, day: Weekday) -> Self {
        self.explicit_first_day = Some(day);
        self.inner = self.inner.first_day_of_week(day);
        self
    }

    /// Derives the first weekday column from a BCP 47 or POSIX locale tag.
    pub fn locale(mut self, locale: &str) -> Self {
        self.locale_first_day = Weekday::try_first_day_from_locale(locale);
        self.inner = self.inner.locale(locale);
        self
    }

    /// Marks dates matching `f` as disabled and non-selectable.
    pub fn is_disabled_date(mut self, f: impl Fn(DateValue) -> bool + 'static) -> Self {
        self.inner = self.inner.is_disabled(f);
        self
    }

    /// Sets the inclusive minimum number of days allowed in a committed range.
    pub fn min_span(mut self, days: u32) -> Self {
        self.inner = self.inner.min_span(days);
        self
    }

    /// Sets the inclusive maximum number of days allowed in a committed range.
    pub fn max_span(mut self, days: u32) -> Self {
        self.inner = self.inner.max_span(days);
        self
    }

    /// Controls whether a selected range may span across interior disabled days (default `true`).
    pub fn allow_disabled_in_range(mut self, allow: bool) -> Self {
        self.inner = self.inner.allow_disabled_in_range(allow);
        self
    }

    /// Shows or hides the previous/next year double-chevron buttons (default `false`).
    pub fn year_navigation(mut self, show: bool) -> Self {
        self.inner = self.inner.year_navigation(show);
        self
    }

    /// Displays `count` consecutive months side by side (default `1`, clamped to `1..=12`).
    pub fn months(mut self, count: usize) -> Self {
        self.months = count.clamp(1, 12);
        self.inner = self.inner.months(self.months);
        self
    }

    /// Shows or hides the decorative downward chevron next to the month heading (default `true`).
    pub fn show_month_chevron(mut self, show: bool) -> Self {
        self.show_month_chevron = show;
        self
    }

    /// Attaches an optional footer element below the month grid.
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Forces a visual state (`State::Disabled` disables interaction and dims the grid).
    pub fn state(mut self, state: State) -> Self {
        self.visual_state = state;
        self
    }

    /// Disables the entire range calendar widget.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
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

    /// Binds this range calendar to its [`DatePickerState`] in application state.
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut DatePickerState + 'static,
    ) -> Self {
        self.inner = self.inner.on_edit(f);
        self
    }

    /// Binds this range calendar to an optional [`DatePickerState`] in application state.
    pub fn on_edit_opt<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> Option<&'a mut DatePickerState> + 'static,
    ) -> Self {
        self.inner = self.inner.on_edit_opt(f);
        self
    }

    /// Called when the second pick commits a normalized [`DateRange`].
    pub fn on_select_range<S: 'static>(mut self, f: impl Fn(&mut S, DateRange) + 'static) -> Self {
        self.inner = self.inner.on_select_range(f);
        self
    }

    /// [`Self::on_select_range`] with access to [`Tx`].
    pub fn on_select_range_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, DateRange, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_select_range_tx(f);
        self
    }

    /// Called when the first pick anchors the range start date.
    pub fn on_range_anchor<S: 'static>(mut self, f: impl Fn(&mut S, DateValue) + 'static) -> Self {
        self.inner = self.inner.on_range_anchor(f);
        self
    }

    /// Called when `Escape` cancels an in-progress range anchor.
    pub fn on_range_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_range_cancel(f);
        self
    }

    /// Called when `Escape` is pressed while no range anchor is active.
    pub fn on_escape<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_escape(f);
        self
    }

    /// Builds the range calendar element using HeroUI tokens from `k`.
    pub fn build(mut self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let tok = CalendarStyleTokens::from_kit(k, theme);
        let disabled = self.visual_state == State::Disabled;
        if !self.has_custom_labels {
            self.inner = self.inner.labels(en_us_calendar_labels());
        }
        let shared_labels: Option<Rc<DateLabels>> = self.inner.labels_ref().cloned().map(Rc::new);
        let heading_labels = shared_labels.clone();
        let wd_labels = shared_labels;
        let show_chevron = self.show_month_chevron;
        let first_day = self
            .explicit_first_day
            .or(self.locale_first_day)
            .unwrap_or(Weekday::Sunday);
        let show_sixth_row = self.months > 1 || month_has_sixth_row(self.view_month, first_day);

        let mut root_container = col().w(calendar_total_width(self.months));
        if disabled {
            root_container = root_container.opacity(tok.disabled_opacity);
        }

        let grid_el = self
            .inner
            .disabled(disabled)
            .root_container(root_container)
            .header_container(row().w_full().center_y().pb(14.0))
            .months_container(row().gap(MULTI_MONTH_GAP))
            .grid_container(col().gap(0.0))
            .render_grid_container(|_| col().gap(0.0))
            .weekdays_row(row().pb(8.0))
            .render_weekdays_row(|_| row().pb(8.0))
            .render_week_row(move |idx| {
                if idx == 5 && !show_sixth_row {
                    row().h(0.0)
                } else if idx < 4 || (idx == 4 && show_sixth_row) {
                    row().pb(WEEK_ROW_GAP)
                } else {
                    row()
                }
            })
            .render_empty_cell(move || el().size(tok.cell_size, tok.cell_size))
            .render_nav(move |nav| style_calendar_nav(tok, nav))
            .render_heading(move |month| {
                style_calendar_heading(tok, heading_labels.as_deref(), month, show_chevron)
            })
            .render_weekday(move |wd| style_calendar_weekday(tok, wd_labels.as_deref(), wd))
            .render_day(move |d| {
                if d.row_index == 7 && !show_sixth_row {
                    el().size(0.0, 0.0)
                } else {
                    style_range_calendar_day(tok, d)
                }
            })
            .build();

        match self.footer {
            Some(footer) => col()
                .w(calendar_total_width(self.months))
                .gap(12.0)
                .child(grid_el)
                .child(footer),
            None => grid_el,
        }
    }
}
