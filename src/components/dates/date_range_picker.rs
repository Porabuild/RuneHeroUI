//! HeroUI v3 `DateRangePicker` — segmented start/end date range field with a
//! trailing calendar trigger opening a HeroUI-styled `Popover` containing
//! `RangeCalendar`.

use std::any::Any;
use std::ops::RangeInclusive;
use std::rc::Rc;

use rune::{El, HasPopup, Tx, TxHandler, col, icon, row, text};
use rune_headless::date_time::{
    DateField as HeadlessDateField, DateFieldFormat, DateFieldState, DateLabels, DateOrder,
    DatePickerState, DateRange, DateSegment, DateValue, Weekday,
};
use rune_kit::{Kit, Popover as KitPopover, State};

use crate::components::common::{control_height, hero_tokens, nonblank};
use crate::components::dates::{
    DateSegmentLook, RangeCalendar, date_field_shell, en_us_date_format, styled_calendar_popover,
};
use crate::components::forms::{Description, FieldError, Label, field_padding_x};
use crate::core::{FieldVariant, Placement, Size};
use crate::theme::IconName;

type RangeEditFn = Box<dyn FnOnce(RangeWire) -> RangeWire>;
type RangeChangeFn = Rc<dyn Fn(&mut dyn Any, Option<DateRange>, &mut Tx)>;

/// State container for [`DateRangePicker`], synchronizing start/end segmented
/// fields with the floating [`RangeCalendar`] state and open flag.
#[derive(Clone, Debug)]
pub struct DateRangePickerState {
    /// Start date segmented field state.
    pub start: DateFieldState,
    /// End date segmented field state.
    pub end: DateFieldState,
    /// Embedded range calendar state used while the popover is open.
    pub calendar: DatePickerState,
    /// Whether the calendar popover is currently open.
    pub open: bool,
}

impl Default for DateRangePickerState {
    fn default() -> Self {
        Self::empty()
    }
}

impl DateRangePickerState {
    /// Creates a range picker state seeded with an optional committed `range`.
    pub fn new(range: Option<DateRange>) -> Self {
        let normalized = range.map(DateRange::normalized);
        Self {
            start: DateFieldState::new(normalized.map(|r| r.start)),
            end: DateFieldState::new(normalized.map(|r| r.end)),
            calendar: DatePickerState::new_range(normalized),
            open: false,
        }
    }

    /// Creates an empty range picker state (`value() == None`).
    pub fn empty() -> Self {
        Self::new(None)
    }

    /// Creates an empty range picker state whose calendar opens on `year`/`month`.
    pub fn for_month(year: i32, month: u8) -> Self {
        Self {
            start: DateFieldState::empty(),
            end: DateFieldState::empty(),
            calendar: DatePickerState::for_month_range(year, month),
            open: false,
        }
    }

    /// Returns the committed inclusive [`DateRange`] when both start and end are
    /// present (normalized so `start <= end`).
    pub fn value(&self) -> Option<DateRange> {
        match (self.start.value(), self.end.value()) {
            (Some(s), Some(e)) => Some(DateRange::new(s, e)),
            _ => None,
        }
    }

    /// Whether either segmented field currently holds keyboard focus.
    pub fn is_focused(&self) -> bool {
        self.start.is_focused() || self.end.is_focused()
    }

    /// Whether either segmented field is currently invalid.
    pub fn is_invalid(&self) -> bool {
        self.start.is_invalid() || self.end.is_invalid()
    }

    /// Whether the calendar popover is currently open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Replaces the range across start, end, and the embedded calendar state.
    pub fn set_value(&mut self, range: Option<DateRange>) {
        let normalized = range.map(DateRange::normalized);
        self.start.set_value(normalized.map(|r| r.start));
        self.end.set_value(normalized.map(|r| r.end));
        self.calendar.set_selected_range(normalized);
    }

    /// Opens the range calendar popover, focusing the current start date or
    /// `fallback` if empty.
    pub fn open_picker(&mut self, fallback: Option<DateValue>) -> DateValue {
        if let Some(range) = self.value() {
            self.calendar.set_selected_range(Some(range));
        } else if let Some(d) = self.start.value().or(fallback) {
            self.calendar.focus_date(d);
        }
        self.open = true;
        self.calendar.focused()
    }

    /// Closes the range calendar popover and clears any uncommitted anchor.
    pub fn close_picker(&mut self) {
        self.open = false;
        self.calendar.clear_range_anchor();
    }
}

struct RangeWire {
    start: HeadlessDateField,
    end: HeadlessDateField,
    calendar: RangeCalendar,
    popover: Option<KitPopover>,
    toggle: Option<TxHandler>,
    btn_key: String,
    today: Option<DateValue>,
    on_change: Option<RangeChangeFn>,
}

/// Start–end segmented date range field paired with a trailing calendar trigger
/// that opens a HeroUI-styled floating [`RangeCalendar`] popover.
pub struct DateRangePicker {
    state: DateRangePickerState,
    key: Option<String>,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    variant: FieldVariant,
    size: Size,
    width: Option<f32>,
    placement: Placement,
    format: DateFieldFormat,
    locale: Option<String>,
    today: Option<DateValue>,
    min: Option<DateValue>,
    max: Option<DateValue>,
    first_day_of_week: Option<Weekday>,
    labels: Option<DateLabels>,
    allow_empty: bool,
    force_leading_zeros: bool,
    year_navigation: bool,
    is_required: bool,
    is_invalid: bool,
    is_read_only: bool,
    is_disabled: bool,
    visual_state: State,
    highlight_start: Option<DateSegment>,
    highlight_end: Option<DateSegment>,
    leading: Option<El>,
    bind_edit: Option<RangeEditFn>,
    on_change: Option<RangeChangeFn>,
}

impl DateRangePicker {
    /// Creates a HeroUI date range picker displaying `state`.
    pub fn new(state: &DateRangePickerState) -> Self {
        Self {
            state: state.clone(),
            key: None,
            label: None,
            description: None,
            error: None,
            variant: FieldVariant::Primary,
            size: Size::Md,
            width: None,
            placement: Placement::BottomStart,
            format: en_us_date_format(),
            locale: None,
            today: None,
            min: None,
            max: None,
            first_day_of_week: None,
            labels: None,
            allow_empty: true,
            force_leading_zeros: false,
            year_navigation: false,
            is_required: false,
            is_invalid: false,
            is_read_only: false,
            is_disabled: false,
            visual_state: State::Rest,
            highlight_start: None,
            highlight_end: None,
            leading: None,
            bind_edit: None,
            on_change: None,
        }
    }

    /// Sets an explicit key prefix for the field, segments, trigger, and popover.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the visible and accessible field label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets the muted helper description shown below the field.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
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

    /// Sets the preferred floating placement for the range calendar popover.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the date segment order (`Ymd`, `Mdy`, or `Dmy`).
    pub fn date_order(mut self, order: DateOrder) -> Self {
        self.format = DateFieldFormat::from_order(order);
        self
    }

    /// Sets the complete segment order, separators, trailing literal, and padding.
    pub fn format(mut self, format: DateFieldFormat) -> Self {
        self.format = format;
        self
    }

    /// Derives segment format and first weekday from a BCP 47 or POSIX locale tag.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = nonblank(locale);
        self
    }

    /// Forces two-digit zero padding on month and day segments when `true`.
    pub fn should_force_leading_zeros(mut self, force: bool) -> Self {
        self.force_leading_zeros = force;
        self
    }

    /// Highlights `date` as today in the range calendar popover.
    pub fn today(mut self, date: DateValue) -> Self {
        self.today = Some(date);
        self
    }

    /// Sets the inclusive minimum valid date.
    pub fn min(mut self, min: DateValue) -> Self {
        self.min = Some(min);
        self
    }

    /// Sets the inclusive maximum valid date.
    pub fn max(mut self, max: DateValue) -> Self {
        self.max = Some(max);
        self
    }

    /// Sets both inclusive minimum and maximum valid dates.
    pub fn range(mut self, range: RangeInclusive<DateValue>) -> Self {
        self.min = Some(*range.start());
        self.max = Some(*range.end());
        self
    }

    /// Sets the first weekday column in the range calendar popover.
    pub fn first_day_of_week(mut self, day: Weekday) -> Self {
        self.first_day_of_week = Some(day);
        self
    }

    /// Overrides localized accessible labels and placeholder text.
    pub fn labels(mut self, labels: DateLabels) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Shows or hides year-navigation buttons in the range calendar popover.
    pub fn year_navigation(mut self, show: bool) -> Self {
        self.year_navigation = show;
        self
    }

    /// Controls whether clearing a segment produces `None` (default `true`).
    pub fn allow_empty(mut self, allow: bool) -> Self {
        self.allow_empty = allow;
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

    /// Keeps focus and navigation active while refusing edits and popover opening.
    pub fn is_read_only(mut self, read_only: bool) -> Self {
        self.is_read_only = read_only;
        self
    }

    /// Alias for [`Self::is_read_only`].
    pub fn read_only(self, read_only: bool) -> Self {
        self.is_read_only(read_only)
    }

    /// Disables the picker, dimming it and dropping edit and popup handlers.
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

    /// Visually highlights a segment pill inside the start date field.
    pub fn highlight_start_segment(mut self, segment: Option<DateSegment>) -> Self {
        self.highlight_start = segment;
        self
    }

    /// Visually highlights a segment pill inside the end date field.
    pub fn highlight_end_segment(mut self, segment: Option<DateSegment>) -> Self {
        self.highlight_end = segment;
        self
    }

    /// Places a decorative leading slot inside the field box before the start segments.
    pub fn leading(mut self, leading: El) -> Self {
        self.leading = Some(leading);
        self
    }

    /// Binds this range picker to its [`DateRangePickerState`] in application state.
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut DateRangePickerState + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.bind_edit = Some(Box::new(move |mut wire: RangeWire| {
            let f_start = Rc::clone(&f);
            let f_start_sync = Rc::clone(&f);
            let f_end = Rc::clone(&f);
            let f_end_sync = Rc::clone(&f);
            let f_cal = Rc::clone(&f);
            let f_sel = Rc::clone(&f);
            let f_esc = Rc::clone(&f);
            let f_close = Rc::clone(&f);
            let f_toggle = Rc::clone(&f);
            let on_change_start = wire.on_change.clone();
            let on_change_end = wire.on_change.clone();
            let on_change_sel = wire.on_change.clone();
            let btn_key_sel = wire.btn_key.clone();
            let btn_key_esc = wire.btn_key.clone();
            let btn_key_close = wire.btn_key.clone();
            let btn_key_toggle = wire.btn_key.clone();
            let today = wire.today;

            wire.start = wire
                .start
                .on_edit(move |s: &mut S| &mut f_start(s).start)
                .on_change_tx(move |s: &mut S, _v, tx| {
                    let next = {
                        let st = f_start_sync(s);
                        let r = st.value();
                        st.calendar.set_selected_range(r);
                        r
                    };
                    if let Some(cb) = &on_change_start {
                        cb(s, next, tx);
                    }
                });
            wire.end = wire
                .end
                .on_edit(move |s: &mut S| &mut f_end(s).end)
                .on_change_tx(move |s: &mut S, _v, tx| {
                    let next = {
                        let st = f_end_sync(s);
                        let r = st.value();
                        st.calendar.set_selected_range(r);
                        r
                    };
                    if let Some(cb) = &on_change_end {
                        cb(s, next, tx);
                    }
                });
            wire.calendar = wire
                .calendar
                .on_edit(move |s: &mut S| &mut f_cal(s).calendar)
                .on_select_range_tx(move |s: &mut S, range, tx| {
                    {
                        let st = f_sel(s);
                        st.set_value(Some(range));
                        st.open = false;
                    }
                    tx.focus(btn_key_sel.clone(), true);
                    if let Some(cb) = &on_change_sel {
                        cb(s, Some(range), tx);
                    }
                })
                .on_escape(move |s: &mut S, tx| {
                    f_esc(s).close_picker();
                    tx.focus(btn_key_esc.clone(), true);
                });
            wire.popover = wire.popover.map(|pop| {
                pop.on_close_tx(move |s: &mut S, tx: &mut Tx| {
                    f_close(s).close_picker();
                    tx.focus(btn_key_close.clone(), true);
                })
            });
            wire.toggle = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let st = f_toggle(s);
                if st.open {
                    st.close_picker();
                    tx.focus(btn_key_toggle.clone(), true);
                } else {
                    st.open_picker(today);
                }
            }));
            wire
        }));
        self
    }

    /// Called whenever the committed [`DateRange`] changes.
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<DateRange>) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, range, _tx| {
            if let Some(app) = s.downcast_mut::<S>() {
                f(app, range);
            }
        }));
        self
    }

    /// [`Self::on_change`] with access to [`Tx`].
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<DateRange>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, range, tx| {
            if let Some(app) = s.downcast_mut::<S>() {
                f(app, range, tx);
            }
        }));
        self
    }

    /// Builds the range picker trigger in place and mounts its open
    /// [`RangeCalendar`] popover into `layer`.
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.visual_state == State::Disabled;
        let invalid =
            (self.is_invalid || self.error.is_some() || self.state.is_invalid()) && !disabled;
        let open = !disabled && !self.is_read_only && self.state.is_open();
        let is_focused = self.state.is_focused() || open;
        let prefix = self
            .key
            .clone()
            .unwrap_or_else(|| format!("date-range-{}", self.state.start.id()));
        let btn_key = format!("{prefix}-picker");
        let pop_key = format!("{prefix}-popover");
        let cal_key = format!("{prefix}-calendar");

        let look = DateSegmentLook::from_kit(k, theme, self.size);
        let height = control_height(self.size);
        let px = field_padding_x(self.size);
        let force_zeros = self.force_leading_zeros;
        let highlight_start = self.highlight_start;
        let highlight_end = self.highlight_end;

        let mut fmt = self.format;
        if force_zeros {
            fmt = fmt.with_padding(true, true);
        }

        let make_part = |part_state: &DateFieldState,
                         part_key: String,
                         part_label: &str,
                         highlight: Option<DateSegment>| {
            let mut f = HeadlessDateField::new(part_state)
                .key(part_key)
                .label(part_label)
                .show_picker(false)
                .format(fmt)
                .allow_empty(self.allow_empty)
                .invalid(invalid)
                .read_only(self.is_read_only)
                .disabled(disabled)
                .container(row().center_y())
                .segments_container(row().center_y().gap(1.0))
                .render_segment(move |seg| {
                    let display =
                        if force_zeros && !seg.placeholder && seg.segment != DateSegment::Year {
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
            if let Some(ref loc) = self.locale {
                f = f.locale(loc);
            }
            if let Some(min) = self.min {
                f = f.min(min);
            }
            if let Some(max) = self.max {
                f = f.max(max);
            }
            if let Some(ref labels) = self.labels {
                f = f.labels(labels.clone());
            }
            f
        };

        let start = make_part(
            &self.state.start,
            format!("{prefix}-start"),
            "Start date",
            highlight_start,
        );
        let end = make_part(
            &self.state.end,
            format!("{prefix}-end"),
            "End date",
            highlight_end,
        );

        let mut calendar = RangeCalendar::new(&self.state.calendar)
            .key(cal_key)
            .year_navigation(self.year_navigation)
            .disabled(disabled);
        if let Some(today) = self.today {
            calendar = calendar.today(today);
        }
        if let Some(min) = self.min {
            calendar = calendar.min(min);
        }
        if let Some(max) = self.max {
            calendar = calendar.max(max);
        }
        if let Some(fdow) = self.first_day_of_week {
            calendar = calendar.first_day_of_week(fdow);
        }
        if let Some(ref loc) = self.locale {
            calendar = calendar.locale(loc);
        }
        if let Some(ref labels) = self.labels {
            calendar = calendar.labels(labels.clone());
        }

        let pop_label = self
            .label
            .clone()
            .unwrap_or_else(|| "Choose date range".to_owned());
        let wire = RangeWire {
            start,
            end,
            calendar,
            popover: open.then(|| {
                KitPopover::new(pop_key.clone())
                    .label(pop_label.clone())
                    .gutter(6.0)
                    .padding(12.0)
                    .open(true)
            }),
            toggle: None,
            btn_key: btn_key.clone(),
            today: self.today,
            on_change: self.on_change,
        };
        let wire = match self.bind_edit {
            Some(bind) => bind(wire),
            None => wire,
        };

        let (start_el, _) = wire.start.build_parts();
        let (end_el, _) = wire.end.build_parts();
        let sep_el = row().px(4.0).center_y().a11y_hidden().child(
            text("-")
                .font(look.style)
                .color(look.placeholder_fg)
                .unselectable(),
        );

        let btn_radius = theme.layout.capped(theme.layout.radius_md());
        let mut trigger_btn = row()
            .key(btn_key)
            .role("button")
            .label("Choose date range")
            .has_popup(HasPopup::Dialog)
            .expanded(open)
            .size(28.0, 28.0)
            .center()
            .radius(btn_radius)
            .disabled(disabled || self.is_read_only)
            .child(
                icon(IconName::Calendar.to_rune_icon(), 16.0)
                    .color(theme.colors.muted)
                    .a11y_hidden(),
            );
        if disabled || self.is_read_only {
            trigger_btn = trigger_btn.opacity(theme.layout.disabled_opacity);
        } else {
            trigger_btn = trigger_btn
                .focusable(true)
                .hit()
                .hover(theme.colors.default.color)
                .press(rune_kit::press_over(
                    theme.colors.default.color,
                    theme.colors.default.hover(),
                ))
                .cursor(theme.layout.cursor_interactive);
            if let Some(toggle) = wire.toggle {
                trigger_btn = trigger_btn.on_press(toggle);
            }
        }

        let inputs = row()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .center_y()
            .child(start_el.grow(1.0))
            .child(sep_el)
            .child(end_el.grow(1.0));
        let mut field_row = row()
            .w_full()
            .h(height)
            .px(px)
            .gap(6.0)
            .center_y()
            .shrink()
            .min_w(0.0);
        if let Some(leading) = self.leading {
            field_row = field_row.child(leading);
        }
        field_row = field_row.child(inputs).child(trigger_btn);
        let field_box = date_field_shell(
            k,
            field_row,
            self.variant,
            invalid,
            is_focused,
            self.visual_state,
        )
        .role("group");

        let control = if open {
            let (fallback_pop, pop_k) =
                styled_calendar_popover(k, &pop_key, row(), pop_label, self.placement, true);
            let shadows = crate::components::overlays::overlay_shadows(theme);
            let pop = wire
                .popover
                .unwrap_or(fallback_pop)
                .trigger(field_box)
                .placement(crate::components::overlays::to_kit_placement(
                    self.placement,
                ))
                .surface_fill(theme.colors.overlay.background)
                .shadows(shadows)
                .child(wire.calendar.build(k));
            pop.build(&pop_k, layer)
        } else {
            field_box
        };

        let mut root = col().gap(2.0);
        if let Some(ref key) = self.key {
            root = root.key(format!("{key}-range-field"));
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
        root = root.child(control);
        if let Some(error) = self.error {
            root = root.child(FieldError::new(error).build(k));
        } else if let Some(description) = self.description {
            root = root.child(Description::new(description).build(k));
        }
        root
    }
}
