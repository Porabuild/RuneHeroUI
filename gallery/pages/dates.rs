//! Dates page: Calendar, RangeCalendar, DateField, TimeField, DatePicker, and DateRangePicker.

use rune::{El, col, row, text};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Calendar, DateField, DatePicker, DateRange, DateRangePicker, DateValue, HourCycle,
    RangeCalendar, TimeField, TimeValue, format_date_range, format_short_date,
};

use crate::state::GalleryState;
use crate::ui::{page_header, section_card};

pub fn render_component(slug: &str, s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> Option<El> {
    match slug {
        "calendar" | "rangecalendar" => Some(calendars_card(s, k)),
        "datefield" | "timefield" => Some(fields_card(s, k)),
        "datepicker" | "daterangepicker" => Some(pickers_card(s, k, layer)),
        _ => None,
    }
}

pub fn view(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let calendars_card = calendars_card(s, k);
    let fields_card = fields_card(s, k);
    let pickers_card = pickers_card(s, k, layer);

    col()
        .key("page-dates")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "dates-header",
            "Dates & Time",
            "Calendars, range selection, segmented date/time fields, and popover pickers.",
            k,
        ))
        .child(calendars_card)
        .child(fields_card)
        .child(pickers_card)
}

fn calendars_card(s: &GalleryState, k: &Kit) -> El {
    let today = DateValue::new(2026, 9, 5).expect("valid date");

    let single_footer = s
        .date_cal_state
        .selected()
        .map_or_else(|| "No date selected".to_owned(), format_short_date);
    let range_footer = s.date_range_cal_state.selected_range().map_or_else(
        || "Select a start and end date".to_owned(),
        format_date_range,
    );

    section_card(
        "dates-calendars-card",
        "Calendar & RangeCalendar",
        "Single-date and continuous-range month grids with keyboard navigation and month stepping.",
        row()
            .w_full()
            .gap(24.0)
            .flex_wrap()
            .child(
                Calendar::new(&s.date_cal_state)
                    .key("dates-calendar")
                    .today(today)
                    .footer(text(single_footer).font(k.ty.ui).color(k.c.text_muted))
                    .on_edit(|st: &mut GalleryState| &mut st.date_cal_state)
                    .build(k),
            )
            .child(
                RangeCalendar::new(&s.date_range_cal_state)
                    .key("dates-range-calendar")
                    .today(today)
                    .footer(text(range_footer).font(k.ty.ui).color(k.c.text_muted))
                    .on_edit(|st: &mut GalleryState| &mut st.date_range_cal_state)
                    .on_select_range(|st: &mut GalleryState, _range: DateRange| {
                        let _ = st.date_range_cal_state.selected_range();
                    })
                    .build(k),
            ),
        k,
    )
}

fn fields_card(s: &GalleryState, k: &Kit) -> El {
    section_card(
        "dates-fields-card",
        "DateField & TimeField",
        "Segmented date and time entry supporting digit typing, arrow stepping, and 12/24-hour cycles.",
        row()
            .w_full()
            .gap(20.0)
            .flex_wrap()
            .child(
                DateField::new(&s.date_field_state)
                    .key("dates-field")
                    .label("Start date")
                    .description("MM/DD/YYYY — type digits or use arrow keys.")
                    .width(Some(256.0))
                    .on_edit(|st: &mut GalleryState| &mut st.date_field_state)
                    .build(k),
            )
            .child(
                TimeField::new(&s.time_field_state)
                    .key("dates-time-field")
                    .label("Meeting time")
                    .description("12-hour cycle with chevron steppers.")
                    .width(Some(256.0))
                    .hour_cycle(HourCycle::H12)
                    .hide_steppers(false)
                    .on_edit(|st: &mut GalleryState| &mut st.time_field_state)
                    .on_change(|_st: &mut GalleryState, _val: Option<TimeValue>| {})
                    .build(k),
            ),
        k,
    )
}

fn pickers_card(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let today = DateValue::new(2026, 9, 5).expect("valid date");

    section_card(
        "dates-pickers-card",
        "DatePicker & DateRangePicker",
        "Segmented date fields paired with calendar popover triggers mounted into the overlay layer.",
        row()
            .w_full()
            .gap(20.0)
            .flex_wrap()
            .child(
                DatePicker::new(&s.date_picker_field)
                    .key("dates-picker")
                    .label("Due date")
                    .width(Some(256.0))
                    .today(today)
                    .on_edit(|st: &mut GalleryState| &mut st.date_picker_field)
                    .build(k, layer),
            )
            .child(
                DateRangePicker::new(&s.date_range_picker_state)
                    .key("dates-range-picker")
                    .label("Trip dates")
                    .width(Some(320.0))
                    .today(today)
                    .on_edit(|st: &mut GalleryState| &mut st.date_range_picker_state)
                    .build(k, layer),
            ),
        k,
    )
}
