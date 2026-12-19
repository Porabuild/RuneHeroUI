//! Civil date, time, and range types and helpers backed by `rune_headless::date_time`.

pub use rune_headless::date_time::{
    CalendarDay, CalendarDayState, CalendarMonth, CalendarNavAction, CalendarNavState,
    CalendarRangeState, CalendarWeekdayState, DateFieldFormat, DateFieldState, DateLabels,
    DateOrder, DatePickerEffect, DatePickerEvent, DatePickerPhase, DatePickerState,
    DatePopoverPhase, DateRange, DateSegment, DateSelectionMode, DateSep, DateTimeValue, DateValue,
    HourCycle, MonthGrid, ParseDateTimeError, RangeRole, SegmentEditPhase, TimeFieldState,
    TimeSegment, TimeSeparator, TimeValue, Weekday,
};

/// Returns the default HeroUI en-US segmented date format (`M / D / YYYY`,
/// space-slash-space separators, no forced leading zeros on month or day).
pub fn en_us_date_format() -> DateFieldFormat {
    DateFieldFormat::custom(DateOrder::Mdy, " / ", " / ", "", false, false)
}

/// Returns default en-US calendar labels with three-letter weekday headers
/// (`Sun` through `Sat`).
pub fn en_us_calendar_labels() -> DateLabels {
    DateLabels::new().weekdays_short(["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"])
}

/// Formats `date` using [`en_us_date_format`] (for example `"12 / 25 / 2025"`).
pub fn format_short_date(date: DateValue) -> String {
    date.format_with(&en_us_date_format())
}

/// Formats an inclusive [`DateRange`] as `"{start} - {end}"` using
/// [`en_us_date_format`].
pub fn format_date_range(range: DateRange) -> String {
    let n = range.normalized();
    format!(
        "{} - {}",
        format_short_date(n.start),
        format_short_date(n.end)
    )
}

/// Adds signed `days` to `date`, returning `None` outside `0001-01-01..=9999-12-31`.
pub const fn add_days(date: DateValue, days: i32) -> Option<DateValue> {
    date.add_days(days)
}

/// Adds signed `months` to `date`, clamping day to the target month's length.
pub const fn add_months(date: DateValue, months: i32) -> Option<DateValue> {
    date.add_months(months)
}

/// Adds signed `years` to `date`, clamping Feb 29 to Feb 28 in non-leap years.
pub const fn add_years(date: DateValue, years: i32) -> Option<DateValue> {
    date.add_years(years)
}
