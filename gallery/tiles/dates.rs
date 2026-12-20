//! HeroGPUI pixel-parity tile scenes for the 6 date and time components.

use rune::{El, col, text};
use rune_heroui::components::common::hero_tokens;
use rune_heroui::{
    Calendar, DateField, DateFieldState, DatePicker, DatePickerState, DateRange, DateRangePicker,
    DateRangePickerState, DateSegment, DateValue, HourCycle, RangeCalendar, TimeField,
    TimeFieldState, TimeSegment, TimeValue,
};
use rune_kit::Kit;

use crate::state::GalleryState;

/// Renders a bare, centered HeroUI v3 date/time tile matching HeroGPUI's
/// `.shots/<slug>-tile-{v3|dark-v3}.png` reference.
pub fn render(
    slug: &str,
    s: &GalleryState,
    k: &Kit,
    dark: bool,
    layer: &mut Vec<El>,
) -> Option<El> {
    let _ = (s, dark);
    let tokens = hero_tokens(k);
    let fg = tokens.theme.colors.foreground;
    let sep_5 = DateValue::new(2026, 9, 5).expect("valid date");
    let dec_25 = DateValue::new(2025, 12, 25).expect("valid date");
    let dec_8 = DateValue::new(2025, 12, 8).expect("valid date");
    let dec_14 = DateValue::new(2025, 12, 14).expect("valid date");

    let el = match slug {
        "calendar" => {
            let state = DatePickerState::for_month(2026, 9);
            Calendar::new(&state)
                .key("tile-calendar")
                .today(sep_5)
                .footer(text("No date selected").font(k.ty.ui).color(fg))
                .build(k)
        }
        "rangecalendar" => {
            let sep_12 = DateValue::new(2026, 9, 12).expect("valid date");
            let mut state = DatePickerState::for_month_range(2026, 9);
            state.set_selected_range(Some(DateRange::new(sep_5, sep_12)));
            RangeCalendar::new(&state)
                .key("tile-rangecalendar")
                .today(sep_5)
                .build(k)
        }
        "datefield" => {
            let state = DateFieldState::new(Some(dec_25));
            col()
                .w(256.0)
                .gap(20.0)
                .items_start()
                .child(
                    DateField::new(&state)
                        .key("tile-datefield")
                        .label("Start date")
                        .description("MM/DD/YYYY")
                        .highlight_segment(Some(DateSegment::Month))
                        .build(k),
                )
                .child(
                    text("Type digits, or step a segment with the arrow keys")
                        .font(k.ty.ui)
                        .color(fg)
                        .wrap(),
                )
        }
        "datepicker" => {
            let state = DateFieldState::new(Some(dec_25));
            DatePicker::new(&state)
                .key("tile-datepicker")
                .label("Due date")
                .width(Some(256.0))
                .today(sep_5)
                .highlight_segment(Some(DateSegment::Month))
                .build(k, layer)
        }
        "daterangepicker" => {
            let state = DateRangePickerState::new(Some(DateRange::new(dec_8, dec_14)));
            DateRangePicker::new(&state)
                .key("tile-daterangepicker")
                .label("Trip dates")
                .width(Some(320.0))
                .today(sep_5)
                .highlight_start_segment(Some(DateSegment::Month))
                .highlight_end_segment(Some(DateSegment::Month))
                .build(k, layer)
        }
        "timefield" => {
            let state = TimeFieldState::new(TimeValue::hm(9, 30));
            TimeField::new(&state)
                .key("tile-timefield")
                .label("Time")
                .width(Some(256.0))
                .hour_cycle(HourCycle::H12)
                .hide_steppers(false)
                .highlight_segment(Some(TimeSegment::Hour))
                .build(k)
        }
        _ => return None,
    };
    Some(el)
}
