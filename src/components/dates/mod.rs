//! HeroUI v3 date and time components backed by `rune_headless::date_time` and
//! `rune_kit::Popover`.
//!
//! Includes [`Calendar`], [`RangeCalendar`], [`DateField`], [`TimeField`],
//! [`DatePicker`], and [`DateRangePicker`] plus re-exported civil date, time,
//! and range primitives from `calendar_value`.

mod calendar;
mod calendar_value;
mod date_field;
mod date_picker;
mod date_range_picker;
mod range_calendar;
mod time_field;

pub use calendar::Calendar;
pub use calendar_value::{
    CalendarDay, CalendarDayState, CalendarMonth, CalendarNavAction, CalendarNavState,
    CalendarRangeState, CalendarWeekdayState, DateFieldFormat, DateFieldState, DateLabels,
    DateOrder, DatePickerEffect, DatePickerEvent, DatePickerPhase, DatePickerState,
    DatePopoverPhase, DateRange, DateSegment, DateSelectionMode, DateSep, DateTimeValue, DateValue,
    HourCycle, MonthGrid, ParseDateTimeError, RangeRole, SegmentEditPhase, TimeFieldState,
    TimeSegment, TimeSeparator, TimeValue, Weekday, add_days, add_months, add_years,
    en_us_calendar_labels, en_us_date_format, format_date_range, format_short_date,
};
pub use date_field::DateField;
pub use date_picker::DatePicker;
pub use date_range_picker::{DateRangePicker, DateRangePickerState};
pub use range_calendar::RangeCalendar;
pub use time_field::TimeField;

use crate::core::{Color, FieldVariant, Placement, Size};
use crate::theme::{IconName, Theme};
use rune::{Color as Rgba, Cursor, El, TextStyle, icon, row, text};
use rune_headless::date_time::{
    CalendarDayState as HeadlessDayState, CalendarMonth as HeadlessMonth,
    CalendarNavAction as HeadlessNavAction, CalendarNavState as HeadlessNavState,
    CalendarWeekdayState as HeadlessWeekdayState, DateLabels as HeadlessDateLabels,
    RangeRole as HeadlessRangeRole, SegmentState, Weekday as HeadlessWeekday,
};
use rune_kit::{Kit, Popover as KitPopover, State};

use crate::components::common::{hero_tokens, soft_bg_for_role, soft_fg_for_role};
use crate::components::forms::{apply_field_surface, danger_ink};
use crate::components::overlays::{overlay_shadows, to_kit_placement};

#[cfg(test)]
mod tests;

/// Width of one 7-column HeroUI month grid (`7 * 36.0`).
pub(crate) const CALENDAR_WIDTH: f32 = 252.0;
/// Diameter of one circular HeroUI day cell.
pub(crate) const DAY_CELL_SIZE: f32 = 36.0;
/// Corner radius of a circular day cell (`DAY_CELL_SIZE * 0.5`).
pub(crate) const DAY_CELL_RADIUS: f32 = 18.0;
/// Horizontal spacing between side-by-side month grids.
pub(crate) const MULTI_MONTH_GAP: f32 = 32.0;
/// Vertical spacing between week rows in [`RangeCalendar`].
pub(crate) const WEEK_ROW_GAP: f32 = 4.0;
/// Static day-number strings indexed by day of month (`1..=31`).
const DAY_LABELS: [&str; 32] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
    "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31",
];

/// Returns `true` when the 6th row of `month`'s grid contains at least one in-month day.
pub(crate) fn month_has_sixth_row(
    month: HeadlessMonth,
    first_day_of_week: HeadlessWeekday,
) -> bool {
    let grid = MonthGrid::build(month, first_day_of_week);
    grid.weeks[5].iter().flatten().any(|d| d.in_month)
}

/// Copy-only visual tokens shared across [`Calendar`] and [`RangeCalendar`]
/// render closures so builders never clone [`Kit`] or [`Theme`] per cell.
#[derive(Clone, Copy)]
pub(crate) struct CalendarStyleTokens {
    pub(crate) cell_size: f32,
    pub(crate) cell_radius: f32,
    pub(crate) edge_radius: f32,
    pub(crate) day_font: TextStyle,
    pub(crate) heading_font: TextStyle,
    pub(crate) weekday_font: TextStyle,
    pub(crate) fg: Rgba,
    pub(crate) muted: Rgba,
    pub(crate) accent: Rgba,
    pub(crate) accent_fg: Rgba,
    pub(crate) accent_hover: Rgba,
    pub(crate) accent_soft: Rgba,
    pub(crate) accent_soft_hover: Rgba,
    pub(crate) accent_soft_fg: Rgba,
    pub(crate) preview_track: Rgba,
    pub(crate) preview_cap: Rgba,
    pub(crate) default_bg: Rgba,
    pub(crate) default_hover: Rgba,
    pub(crate) focus: Rgba,
    pub(crate) ring_offset: f32,
    pub(crate) disabled_opacity: f32,
    pub(crate) cursor_interactive: Cursor,
}

impl CalendarStyleTokens {
    /// Captures HeroUI calendar colors, radii, typography, and interaction
    /// metrics from `k` and `theme`.
    pub(crate) fn from_kit(k: &Kit, theme: &Theme) -> Self {
        let blend = theme.colors.surface.background;
        let solve = |c: Rgba| rune::theme::for_blend(c, blend);
        let accent = theme.colors.accent;
        let preview_mix = if theme.is_dark() { 0.08 } else { 0.10 };
        let preview_cap_mix = if theme.is_dark() { 0.24 } else { 0.26 };
        Self {
            cell_size: DAY_CELL_SIZE,
            cell_radius: DAY_CELL_RADIUS,
            edge_radius: theme.layout.capped(theme.layout.radius_lg()),
            day_font: TextStyle::new(14.0, 500.0).lh(20.0),
            heading_font: TextStyle::new(14.0, 500.0).lh(20.0),
            weekday_font: k.ty.small_medium,
            fg: theme.colors.foreground,
            muted: theme.colors.muted,
            accent: accent.color,
            accent_fg: accent.foreground,
            accent_hover: accent.hover(),
            accent_soft: soft_bg_for_role(theme, Color::Accent),
            accent_soft_hover: solve(accent.soft_hover()),
            accent_soft_fg: soft_fg_for_role(theme, Color::Accent),
            preview_track: solve(accent.color.alpha(preview_mix)),
            preview_cap: solve(accent.color.alpha(preview_cap_mix)),
            default_bg: theme.colors.default.color,
            default_hover: theme.colors.default.hover(),
            focus: theme.colors.focus,
            ring_offset: theme.layout.ring_offset_width,
            disabled_opacity: theme.layout.disabled_opacity,
            cursor_interactive: theme.layout.cursor_interactive,
        }
    }
}

/// Computes total calendar width for `months` side-by-side panes.
pub(crate) fn calendar_total_width(months: usize) -> f32 {
    let count = months.clamp(1, 12) as f32;
    CALENDAR_WIDTH * count + MULTI_MONTH_GAP * (count - 1.0)
}

/// Renders one calendar header navigation button (`<`, `>`, `<<`, `>>`).
pub(crate) fn style_calendar_nav(tok: CalendarStyleTokens, nav: HeadlessNavState<'_>) -> El {
    let glyph = match nav.action {
        HeadlessNavAction::PrevYear => IconName::ChevronsLeft,
        HeadlessNavAction::PrevMonth => IconName::ChevronLeft,
        HeadlessNavAction::NextMonth => IconName::ChevronRight,
        HeadlessNavAction::NextYear => IconName::ChevronsRight,
    };
    let ink = if nav.active { tok.accent } else { tok.muted };
    let btn = row()
        .size(tok.cell_size, 24.0)
        .center()
        .radius(12.0)
        .child(icon(glyph.to_rune_icon(), 16.0).color(ink).a11y_hidden());
    if !nav.active {
        return btn.opacity(tok.disabled_opacity);
    }
    btn.hover(tok.default_bg)
        .press(rune_kit::press_over(tok.default_bg, tok.default_hover))
        .cursor(tok.cursor_interactive)
        .focus_ring(2.0, tok.ring_offset, tok.focus)
        .focus_ring_radius(12.0)
}

/// Renders the live-region month heading (`"September 2026"` with optional chevron).
pub(crate) fn style_calendar_heading(
    tok: CalendarStyleTokens,
    labels: Option<&HeadlessDateLabels>,
    month: HeadlessMonth,
    show_chevron: bool,
) -> El {
    let title = labels.map_or_else(|| month.title(), |l| l.month_title(month));
    let mut r = row().grow(1.0).shrink().min_w(0.0).center().gap(4.0).child(
        text(title)
            .font(tok.heading_font)
            .color(tok.fg)
            .unselectable(),
    );
    if show_chevron {
        r = r.child(
            icon(IconName::ChevronDown.to_rune_icon(), 14.0)
                .color(tok.muted)
                .a11y_hidden(),
        );
    }
    r
}

/// Renders one weekday header column (`Sun` through `Sat`).
pub(crate) fn style_calendar_weekday(
    tok: CalendarStyleTokens,
    labels: Option<&HeadlessDateLabels>,
    wd: HeadlessWeekdayState,
) -> El {
    let short = labels.map_or(wd.weekday.short_name(), |l| l.weekday_short(wd.weekday));
    row().size(tok.cell_size, 20.0).center().child(
        text(short)
            .font(tok.weekday_font)
            .color(tok.muted)
            .unselectable()
            .a11y_hidden(),
    )
}

/// Returns the static day number label element for `day` (`1..=31`).
fn day_number_text(day: u8, font: TextStyle, color: Rgba) -> El {
    let label = match DAY_LABELS.get(usize::from(day)) {
        Some(&s) => text(s),
        None => text(format_args!("{day}")),
    };
    label.font(font).color(color).unselectable().a11y_hidden()
}

/// Renders a single-date calendar day cell matching HeroUI v3 styling.
pub(crate) fn style_calendar_day(tok: CalendarStyleTokens, d: HeadlessDayState) -> El {
    let mut cell = row()
        .size(tok.cell_size, tok.cell_size)
        .center()
        .radius(tok.cell_radius);
    let interactive = !d.widget_disabled && !d.day_disabled;

    let fg = if !d.day.in_month {
        tok.muted
    } else if d.selected && !d.day_disabled {
        cell = cell.fill(tok.accent);
        if interactive {
            cell = cell
                .hover(tok.accent_hover)
                .press(rune_kit::press_over(tok.accent_hover, tok.accent_hover))
                .cursor(tok.cursor_interactive);
        }
        tok.accent_fg
    } else if d.today {
        cell = cell.fill(tok.accent_soft);
        if interactive {
            cell = cell
                .hover(tok.accent_soft_hover)
                .press(rune_kit::press_over(tok.accent_soft_hover, tok.default_bg))
                .cursor(tok.cursor_interactive);
        }
        tok.accent_soft_fg
    } else if d.day_disabled {
        cell = cell.opacity(tok.disabled_opacity);
        tok.muted
    } else {
        if interactive {
            cell = cell
                .hover(tok.default_bg)
                .press(rune_kit::press_over(tok.default_bg, tok.default_hover))
                .cursor(tok.cursor_interactive);
        }
        tok.fg
    };

    if !d.widget_disabled && d.day.in_month {
        cell = cell
            .focus_ring(2.0, tok.ring_offset, tok.focus)
            .focus_ring_radius(tok.cell_radius);
    }

    cell.child(day_number_text(d.day.date.day(), tok.day_font, fg))
}

/// Renders a range-selection calendar day cell with continuous soft accent
/// track fills and circular solid endpoint caps.
pub(crate) fn style_range_calendar_day(tok: CalendarStyleTokens, d: HeadlessDayState) -> El {
    let interactive = !d.widget_disabled && !d.day_disabled;
    let col_idx = d.column_index.saturating_sub(1);
    let is_first_col = col_idx == 0;
    let is_last_col = col_idx == 6;

    if !d.day.in_month {
        let mut cell = row()
            .size(tok.cell_size, tok.cell_size)
            .center()
            .radius(tok.cell_radius);
        if d.day_disabled {
            cell = cell.opacity(tok.disabled_opacity);
        }
        return cell.child(day_number_text(d.day.date.day(), tok.day_font, tok.muted));
    }

    let role = d.range_role;
    let track_bg = if d.range_preview {
        tok.preview_track
    } else {
        tok.accent_soft
    };

    let mut cell = match role {
        HeadlessRangeRole::Start => {
            let right = if is_last_col { tok.edge_radius } else { 0.0 };
            let cap_fill = if d.range_preview && !d.selected {
                tok.preview_cap
            } else {
                tok.accent
            };
            let cap_fg = if d.range_preview && !d.selected {
                tok.fg
            } else {
                tok.accent_fg
            };
            let mut inner = row()
                .size(tok.cell_size, tok.cell_size)
                .center()
                .radius(tok.cell_radius)
                .fill(cap_fill)
                .child(day_number_text(d.day.date.day(), tok.day_font, cap_fg));
            if interactive {
                inner = inner
                    .hover(tok.accent_hover)
                    .press(rune_kit::press_over(tok.accent_hover, tok.accent_hover))
                    .cursor(tok.cursor_interactive);
            }
            row()
                .size(tok.cell_size, tok.cell_size)
                .corners([tok.cell_radius, right, right, tok.cell_radius])
                .fill(track_bg)
                .child(inner)
        }
        HeadlessRangeRole::End => {
            let left = if is_first_col { tok.edge_radius } else { 0.0 };
            let cap_fill = if d.range_preview && !d.selected {
                tok.preview_cap
            } else {
                tok.accent
            };
            let cap_fg = if d.range_preview && !d.selected {
                tok.fg
            } else {
                tok.accent_fg
            };
            let mut inner = row()
                .size(tok.cell_size, tok.cell_size)
                .center()
                .radius(tok.cell_radius)
                .fill(cap_fill)
                .child(day_number_text(d.day.date.day(), tok.day_font, cap_fg));
            if interactive {
                inner = inner
                    .hover(tok.accent_hover)
                    .press(rune_kit::press_over(tok.accent_hover, tok.accent_hover))
                    .cursor(tok.cursor_interactive);
            }
            row()
                .size(tok.cell_size, tok.cell_size)
                .corners([left, tok.cell_radius, tok.cell_radius, left])
                .fill(track_bg)
                .child(inner)
        }
        HeadlessRangeRole::Middle => {
            let left = if is_first_col { tok.edge_radius } else { 0.0 };
            let right = if is_last_col { tok.edge_radius } else { 0.0 };
            let fg = if d.today { tok.accent_soft_fg } else { tok.fg };
            let mut inner = row()
                .size(tok.cell_size, tok.cell_size)
                .center()
                .radius(tok.cell_radius)
                .child(day_number_text(d.day.date.day(), tok.day_font, fg));
            if d.today {
                inner = inner.fill(tok.accent_soft);
            }
            if interactive {
                inner = inner.cursor(tok.cursor_interactive);
            }
            let mut track = row()
                .size(tok.cell_size, tok.cell_size)
                .corners([left, right, right, left])
                .fill(track_bg)
                .child(inner);
            if d.day_disabled {
                track = track.opacity(tok.disabled_opacity);
            }
            track
        }
        HeadlessRangeRole::Single => {
            let cap_fill = if d.range_preview && !d.selected {
                tok.preview_cap
            } else {
                tok.accent
            };
            let cap_fg = if d.range_preview && !d.selected {
                tok.fg
            } else {
                tok.accent_fg
            };
            let mut cap = row()
                .size(tok.cell_size, tok.cell_size)
                .center()
                .radius(tok.cell_radius)
                .fill(cap_fill)
                .child(day_number_text(d.day.date.day(), tok.day_font, cap_fg));
            if interactive {
                cap = cap
                    .hover(tok.accent_hover)
                    .press(rune_kit::press_over(tok.accent_hover, tok.accent_hover))
                    .cursor(tok.cursor_interactive);
            }
            cap
        }
        HeadlessRangeRole::None => {
            let mut plain = row()
                .size(tok.cell_size, tok.cell_size)
                .center()
                .radius(tok.cell_radius);
            let fg = if d.today {
                plain = plain.fill(tok.accent_soft);
                if interactive {
                    plain = plain
                        .hover(tok.accent_soft_hover)
                        .press(rune_kit::press_over(tok.accent_soft_hover, tok.default_bg))
                        .cursor(tok.cursor_interactive);
                }
                tok.accent_soft_fg
            } else if d.day_disabled {
                plain = plain.opacity(tok.disabled_opacity);
                tok.muted
            } else {
                if interactive {
                    plain = plain
                        .hover(tok.default_bg)
                        .press(rune_kit::press_over(tok.default_bg, tok.default_hover))
                        .cursor(tok.cursor_interactive);
                }
                tok.fg
            };
            plain.child(day_number_text(d.day.date.day(), tok.day_font, fg))
        }
    };

    if !d.widget_disabled {
        cell = cell
            .focus_ring(2.0, tok.ring_offset, tok.focus)
            .focus_ring_radius(tok.cell_radius);
    }
    cell
}

/// Copy-only visual tokens for segmented date and time field render closures.
#[derive(Clone, Copy)]
pub(crate) struct DateSegmentLook {
    pub(crate) radius: f32,
    pub(crate) style: TextStyle,
    pub(crate) fg: Rgba,
    pub(crate) placeholder_fg: Rgba,
    pub(crate) danger_fg: Rgba,
    pub(crate) accent_soft: Rgba,
    pub(crate) accent_soft_fg: Rgba,
    pub(crate) danger_soft: Rgba,
    pub(crate) danger_soft_fg: Rgba,
    pub(crate) hover_bg: Rgba,
    pub(crate) disabled_opacity: f32,
}

impl DateSegmentLook {
    /// Captures HeroUI segmented field colors, radius, and typography from `k` and `theme`.
    pub(crate) fn from_kit(k: &Kit, theme: &Theme, size: Size) -> Self {
        let style = match size {
            Size::Sm => k.ty.small,
            Size::Md => TextStyle::new(14.0, 400.0).lh(20.0),
            Size::Lg => TextStyle::new(16.0, 400.0).lh(24.0),
        };
        Self {
            radius: theme.layout.capped(theme.layout.radius_md()),
            style,
            fg: theme.colors.field.foreground,
            placeholder_fg: theme.colors.field.placeholder,
            danger_fg: danger_ink(theme),
            accent_soft: soft_bg_for_role(theme, Color::Accent),
            accent_soft_fg: soft_fg_for_role(theme, Color::Accent),
            danger_soft: soft_bg_for_role(theme, Color::Danger),
            danger_soft_fg: soft_fg_for_role(theme, Color::Danger),
            hover_bg: theme.colors.default.color,
            disabled_opacity: theme.layout.disabled_opacity,
        }
    }

    /// Renders one editable `role="spinbutton"` segment pill matching HeroUI's
    /// `date_segment_chrome`.
    pub(crate) fn render<Seg: Copy + Eq>(
        self,
        seg: SegmentState<'_, Seg>,
        display: &str,
        highlighted: bool,
    ) -> El {
        let mut pill = row().px(2.0).py(1.0).center().radius(self.radius);
        if seg.disabled {
            pill = pill.opacity(self.disabled_opacity);
        }
        let active = !seg.disabled && (seg.active || highlighted);
        let fg = if active {
            if seg.invalid {
                pill = pill.fill(self.danger_soft);
                self.danger_soft_fg
            } else {
                pill = pill.fill(self.accent_soft);
                self.accent_soft_fg
            }
        } else if seg.invalid {
            self.danger_fg
        } else if seg.placeholder {
            self.placeholder_fg
        } else {
            self.fg
        };
        if !seg.disabled {
            pill = pill.no_focus_ring();
            if !active {
                pill = pill.hover(self.hover_bg);
            }
        }
        pill.child(
            text(display.to_owned())
                .font(self.style)
                .color(fg)
                .unselectable()
                .a11y_hidden(),
        )
    }

    /// Renders a muted literal separator (`":"`, `"-"`) between segments.
    pub(crate) fn separator(self, glyph: &str, muted: bool) -> El {
        let color = if muted { self.placeholder_fg } else { self.fg };
        text(glyph.to_owned())
            .font(self.style)
            .color(color)
            .unselectable()
            .a11y_hidden()
    }

    /// Renders a compact date separator (`"/"` with `1.5` pt side padding)
    /// matching HeroGPUI's `DateField` / `DatePicker` slash spacing.
    pub(crate) fn date_separator(self, glyph: &str, muted: bool) -> El {
        let color = if muted { self.placeholder_fg } else { self.fg };
        let trimmed = glyph.trim();
        let shown = if trimmed.is_empty() { glyph } else { trimmed };
        row().px(1.5).center_y().a11y_hidden().child(
            text(shown.to_owned())
                .font(self.style)
                .color(color)
                .unselectable(),
        )
    }
}

/// Applies HeroUI [`FieldVariant`] shell chrome (fill, shadow/hairline, focus
/// ring, invalid outline, disabled opacity) to a segmented date/time box.
pub(crate) fn date_field_shell(
    k: &Kit,
    el: El,
    variant: FieldVariant,
    is_invalid: bool,
    is_focused: bool,
    state: State,
) -> El {
    let tokens = hero_tokens(k);
    let theme = &tokens.theme;
    let radius = theme.layout.capped(theme.layout.field_radius);
    apply_field_surface(k, el, variant, radius, is_invalid, is_focused, state)
}

/// Builds a HeroUI-styled [`KitPopover`] for [`DatePicker`] and
/// [`DateRangePicker`] calendar dropdowns.
pub(crate) fn styled_calendar_popover(
    k: &Kit,
    key: &str,
    trigger: El,
    label: impl Into<String>,
    placement: Placement,
    open: bool,
) -> (KitPopover, Kit) {
    let tokens = hero_tokens(k);
    let theme = &tokens.theme;
    let shadows = overlay_shadows(theme);
    let pop = KitPopover::new(key)
        .trigger(trigger)
        .label(label)
        .placement(to_kit_placement(placement))
        .gutter(6.0)
        .padding(12.0)
        .open(open)
        .surface_fill(theme.colors.overlay.background)
        .shadows(shadows);
    let mut pop_k = k.clone();
    pop_k.radius.md = theme.layout.capped(theme.layout.radius_3xl());
    (pop, pop_k)
}
