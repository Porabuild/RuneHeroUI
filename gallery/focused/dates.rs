//! Focused 1-to-1 interactive demos for the 6 Dates & Time components.

use rune::{El, text};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Calendar, DateField, DatePicker, DateRange, DateRangePicker, DateValue, HourCycle,
    RangeCalendar, TimeField, TimeValue, format_date_range, format_short_date,
};

use crate::state::GalleryState;

use super::FocusedDemo;

pub fn render(slug: &str, s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> Option<FocusedDemo> {
    let today = DateValue::new(2026, 9, 5).expect("valid date");
    Some(match slug {
        "calendar" => FocusedDemo::center(calendar_demo(s, k, today)),
        "rangecalendar" => FocusedDemo::center(range_calendar_demo(s, k, today)),
        "datefield" => FocusedDemo::center(datefield_demo(s, k)),
        "timefield" => FocusedDemo::center(timefield_demo(s, k)),
        "datepicker" => FocusedDemo::upper_center(datepicker_demo(s, k, today, layer)),
        "daterangepicker" => FocusedDemo::upper_center(daterangepicker_demo(s, k, today, layer)),
        _ => return None,
    })
}

fn calendar_demo(s: &GalleryState, k: &Kit, today: DateValue) -> El {
    let footer = s
        .date_cal_state
        .selected()
        .map_or_else(|| "No date selected".to_owned(), format_short_date);
    Calendar::new(&s.date_cal_state)
        .key("focused-calendar")
        .today(today)
        .is_disabled(s.focused_disabled)
        .footer(text(footer).font(k.ty.ui).color(k.c.text_muted))
        .on_edit(|st: &mut GalleryState| &mut st.date_cal_state)
        .build(k)
}

fn range_calendar_demo(s: &GalleryState, k: &Kit, today: DateValue) -> El {
    let footer = s.date_range_cal_state.selected_range().map_or_else(
        || "Select a start and end date".to_owned(),
        format_date_range,
    );
    RangeCalendar::new(&s.date_range_cal_state)
        .key("focused-range-calendar")
        .today(today)
        .is_disabled(s.focused_disabled)
        .footer(text(footer).font(k.ty.ui).color(k.c.text_muted))
        .on_edit(|st: &mut GalleryState| &mut st.date_range_cal_state)
        .on_select_range(|st: &mut GalleryState, _range: DateRange| {
            let _ = st.date_range_cal_state.selected_range();
        })
        .build(k)
}

fn datefield_demo(s: &GalleryState, k: &Kit) -> El {
    DateField::new(&s.date_field_state)
        .key("focused-date-field")
        .label("Start date")
        .description("MM/DD/YYYY — type digits or use arrow keys.")
        .width(Some(260.0))
        .is_disabled(s.focused_disabled)
        .is_invalid(s.focused_invalid)
        .on_edit(|st: &mut GalleryState| &mut st.date_field_state)
        .build(k)
}

fn timefield_demo(s: &GalleryState, k: &Kit) -> El {
    TimeField::new(&s.time_field_state)
        .key("focused-time-field")
        .label("Meeting time")
        .description("12-hour cycle with chevron steppers.")
        .width(Some(260.0))
        .hour_cycle(HourCycle::H12)
        .hide_steppers(false)
        .is_disabled(s.focused_disabled)
        .is_invalid(s.focused_invalid)
        .on_edit(|st: &mut GalleryState| &mut st.time_field_state)
        .on_change(|_st: &mut GalleryState, _val: Option<TimeValue>| {})
        .build(k)
}

fn datepicker_demo(s: &GalleryState, k: &Kit, today: DateValue, layer: &mut Vec<El>) -> El {
    DatePicker::new(&s.date_picker_field)
        .key("focused-date-picker")
        .label("Due date")
        .width(Some(260.0))
        .today(today)
        .is_disabled(s.focused_disabled)
        .is_invalid(s.focused_invalid)
        .on_edit(|st: &mut GalleryState| &mut st.date_picker_field)
        .build(k, layer)
}

fn daterangepicker_demo(s: &GalleryState, k: &Kit, today: DateValue, layer: &mut Vec<El>) -> El {
    DateRangePicker::new(&s.date_range_picker_state)
        .key("focused-date-range-picker")
        .label("Trip dates")
        .width(Some(320.0))
        .today(today)
        .is_disabled(s.focused_disabled)
        .is_invalid(s.focused_invalid)
        .on_edit(|st: &mut GalleryState| &mut st.date_range_picker_state)
        .build(k, layer)
}
