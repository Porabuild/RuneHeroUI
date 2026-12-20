//! Headless `rune::{Env, Runtime}` behavior and ARIA tests for HeroUI date and
//! time components.

use rune::rune_json::Value;
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_headless::date_time::day_key;
use rune_kit::root;

use crate::theme::kit;

use super::*;

fn find_a11y<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    if node.get("key").and_then(Value::as_str) == Some(key) {
        return Some(node);
    }
    node.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| find_a11y(c, key))
}

fn press_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

fn click<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("missing clickable element {key:?}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    rt.settle_all();
    rt.frame(0.0);
}

#[test]
fn date_helpers_format_and_step_cleanly() {
    let dec_8 = DateValue::new(2025, 12, 8).expect("valid date");
    let dec_14 = DateValue::new(2025, 12, 14).expect("valid date");
    assert_eq!(format_short_date(dec_8), "12 / 8 / 2025");
    assert_eq!(
        format_date_range(DateRange::new(dec_14, dec_8)),
        "12 / 8 / 2025 - 12 / 14 / 2025"
    );
    assert_eq!(add_days(dec_8, 6), Some(dec_14));
    assert_eq!(add_months(dec_8, 1), DateValue::new(2026, 1, 8));
    assert_eq!(add_years(dec_8, 1), DateValue::new(2026, 12, 8));
    let labels = en_us_calendar_labels();
    assert_eq!(labels.weekday_short(Weekday::Sunday), "Sun");
    assert_eq!(labels.weekday_short(Weekday::Saturday), "Sat");
    assert!(!month_has_sixth_row(
        CalendarMonth::new(2026, 9).expect("valid month"),
        Weekday::Sunday
    ));
    assert!(month_has_sixth_row(
        CalendarMonth::new(2026, 5).expect("valid month"),
        Weekday::Sunday
    ));
}

#[test]
fn calendar_navigates_months_and_selects_date() {
    struct App {
        cal: DatePickerState,
        picked: Option<DateValue>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let sep_5 = DateValue::new(2026, 9, 5).expect("valid date");
        col().padding(8.0).child(
            Calendar::new(&s.cal)
                .key("cal")
                .today(sep_5)
                .on_edit(|s: &mut App| &mut s.cal)
                .on_select(|s: &mut App, d| s.picked = Some(d))
                .build(k),
        )
    }

    let app = App {
        cal: DatePickerState::for_month(2026, 9),
        picked: None,
    };
    let mut rt = Runtime::new(app, view, (320.0, 320.0), Env::new(false, 1.0));
    rt.frame(0.0);

    let tree = rt.accessibility_json();
    assert_eq!(
        find_a11y(&tree, "cal-grid").and_then(|n| n.get("role").and_then(Value::as_str)),
        Some("grid")
    );
    assert_eq!(rt.state.cal.year(), 2026);
    assert_eq!(rt.state.cal.month(), 9);

    click(&mut rt, "cal-next-month");
    assert_eq!((rt.state.cal.year(), rt.state.cal.month()), (2026, 10));

    click(&mut rt, "cal-prev-month");
    assert_eq!((rt.state.cal.year(), rt.state.cal.month()), (2026, 9));

    let target = DateValue::new(2026, 9, 15).expect("valid date");
    rt.update(|_, tx| tx.focus(day_key("cal", target), true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.picked, Some(target));
}

#[test]
fn range_calendar_commits_normalized_range_and_cancels_anchor() {
    struct App {
        cal: DatePickerState,
        committed: Option<DateRange>,
        cancelled: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(8.0).child(
            RangeCalendar::new(&s.cal)
                .key("rc")
                .on_edit(|s: &mut App| &mut s.cal)
                .on_select_range(|s: &mut App, r| s.committed = Some(r))
                .on_range_cancel(|s: &mut App, _| s.cancelled += 1)
                .build(k),
        )
    }

    let app = App {
        cal: DatePickerState::for_month_range(2026, 9),
        committed: None,
        cancelled: 0,
    };
    let mut rt = Runtime::new(app, view, (320.0, 320.0), Env::new(false, 1.0));
    rt.frame(0.0);

    let d_start = DateValue::new(2026, 9, 10).expect("valid date");
    let d_end = DateValue::new(2026, 9, 18).expect("valid date");

    // First pick anchors, Escape cancels without committing.
    rt.update(|_, tx| tx.focus(day_key("rc", d_start), true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.cal.range_anchor(), Some(d_start));
    press_key(&mut rt, Key::Escape);
    assert_eq!(rt.state.cal.range_anchor(), None);
    assert_eq!(rt.state.cancelled, 1);
    assert_eq!(rt.state.committed, None);

    // Reverse order picks normalize to start <= end.
    rt.update(|_, tx| tx.focus(day_key("rc", d_end), true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    rt.update(|_, tx| tx.focus(day_key("rc", d_start), true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.committed, Some(DateRange::new(d_start, d_end)));
}

#[test]
fn date_field_steps_segments_with_arrow_keys() {
    struct App {
        date: DateFieldState,
        changes: Vec<Option<DateValue>>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(8.0).child(
            DateField::new(&s.date)
                .key("df")
                .label("Start date")
                .on_edit(|s: &mut App| &mut s.date)
                .on_change(|s: &mut App, v| s.changes.push(v))
                .build(k),
        )
    }

    let initial = DateValue::new(2025, 12, 25).expect("valid date");
    let app = App {
        date: DateFieldState::new(Some(initial)),
        changes: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, (320.0, 120.0), Env::new(false, 1.0));
    rt.frame(0.0);

    rt.update(|_, tx| tx.focus("df-day", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Up);
    assert_eq!(rt.state.date.value(), DateValue::new(2025, 12, 26));
    assert_eq!(
        rt.state.changes.last().copied().flatten(),
        DateValue::new(2025, 12, 26)
    );

    press_key(&mut rt, Key::Right);
    press_key(&mut rt, Key::Up);
    assert_eq!(rt.state.date.value(), DateValue::new(2026, 12, 26));
}

#[test]
fn time_field_steps_segments_and_toggles_period() {
    struct App {
        time: TimeFieldState,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(8.0).child(
            TimeField::new(&s.time)
                .key("tf")
                .label("Time")
                .hour_cycle(HourCycle::H12)
                .minute_step(15)
                .on_edit(|s: &mut App| &mut s.time)
                .build(k),
        )
    }

    let app = App {
        time: TimeFieldState::new(TimeValue::hm(9, 30)),
    };
    let mut rt = Runtime::new(app, view, (320.0, 120.0), Env::new(false, 1.0));
    rt.frame(0.0);

    rt.update(|_, tx| tx.focus("tf-hour", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Up);
    assert_eq!(rt.state.time.value(), TimeValue::hm(10, 30));

    rt.update(|_, tx| tx.focus("tf-minute", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Up);
    assert_eq!(rt.state.time.value(), TimeValue::hm(10, 45));

    rt.update(|_, tx| tx.focus("tf-period", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Up);
    assert_eq!(rt.state.time.value(), TimeValue::hm(22, 45));
}

#[test]
fn date_picker_opens_selects_and_closes_popover() {
    struct App {
        date: DateFieldState,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let el = DatePicker::new(&s.date)
            .key("dp")
            .label("Due date")
            .on_edit(|s: &mut App| &mut s.date)
            .build(k, &mut layer);
        root(col().padding(8.0).child(el), layer)
    }

    let initial = DateValue::new(2026, 9, 5).expect("valid date");
    let app = App {
        date: DateFieldState::new(Some(initial)),
    };
    let mut rt = Runtime::new(app, view, (400.0, 480.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert!(!rt.state.date.is_picker_open());

    click(&mut rt, "dp-picker");
    assert!(rt.state.date.is_picker_open());

    let target = DateValue::new(2026, 9, 20).expect("valid date");
    rt.update(|_, tx| tx.focus(day_key("dp-calendar", target), true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    assert!(!rt.state.date.is_picker_open());
    assert_eq!(rt.state.date.value(), Some(target));
}

#[test]
fn date_range_picker_opens_commits_and_closes_popover() {
    struct App {
        range: DateRangePickerState,
        changes: Vec<Option<DateRange>>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let el = DateRangePicker::new(&s.range)
            .key("drp")
            .label("Trip dates")
            .on_edit(|s: &mut App| &mut s.range)
            .on_change(|s: &mut App, r| s.changes.push(r))
            .build(k, &mut layer);
        root(col().padding(8.0).child(el), layer)
    }

    let app = App {
        range: DateRangePickerState::for_month(2026, 9),
        changes: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, (420.0, 480.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert!(!rt.state.range.is_open());

    click(&mut rt, "drp-picker");
    assert!(rt.state.range.is_open());

    let d1 = DateValue::new(2026, 9, 8).expect("valid date");
    let d2 = DateValue::new(2026, 9, 14).expect("valid date");
    rt.update(|_, tx| tx.focus(day_key("drp-calendar", d1), true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    assert!(rt.state.range.is_open());

    rt.update(|_, tx| tx.focus(day_key("drp-calendar", d2), true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    assert!(!rt.state.range.is_open());
    assert_eq!(rt.state.range.value(), Some(DateRange::new(d1, d2)));
    assert_eq!(rt.state.changes, vec![Some(DateRange::new(d1, d2))]);
}

#[test]
fn date_picker_and_range_picker_escape_closes_popover() {
    struct App {
        date: DateFieldState,
        range: DateRangePickerState,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let dp = DatePicker::new(&s.date)
            .key("esc-dp")
            .label("Due date")
            .on_edit(|s: &mut App| &mut s.date)
            .build(k, &mut layer);
        let drp = DateRangePicker::new(&s.range)
            .key("esc-drp")
            .label("Trip dates")
            .on_edit(|s: &mut App| &mut s.range)
            .build(k, &mut layer);
        root(col().padding(8.0).gap(12.0).child(dp).child(drp), layer)
    }

    let initial = DateValue::new(2026, 9, 5).expect("valid date");
    let mut rt = Runtime::new(
        App {
            date: DateFieldState::new(Some(initial)),
            range: DateRangePickerState::for_month(2026, 9),
        },
        view,
        (460.0, 520.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "esc-dp-picker");
    assert!(rt.state.date.is_picker_open());
    press_key(&mut rt, Key::Right);
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.date.is_picker_open());
    assert_eq!(rt.state.date.value(), Some(initial));

    click(&mut rt, "esc-drp-picker");
    assert!(rt.state.range.is_open());
    press_key(&mut rt, Key::Escape);
    assert!(!rt.state.range.is_open());
    assert_eq!(rt.state.range.value(), None);
}

#[test]
fn time_field_and_date_picker_trailing_controls_align_flush_right() {
    struct App {
        time: TimeFieldState,
        date: DateFieldState,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let mut layer = Vec::new();
        let tf = TimeField::new(&s.time)
            .key("tf")
            .label("Meeting time")
            .width(Some(256.0))
            .hour_cycle(HourCycle::H12)
            .hide_steppers(false)
            .on_edit(|s: &mut App| &mut s.time)
            .build(k);
        let dp = DatePicker::new(&s.date)
            .key("dp")
            .label("Due date")
            .width(Some(256.0))
            .on_edit(|s: &mut App| &mut s.date)
            .build(k, &mut layer);
        root(col().padding(8.0).gap(16.0).child(tf).child(dp), layer)
    }

    let app = App {
        time: TimeFieldState::new(TimeValue::hm(9, 30)),
        date: DateFieldState::new(DateValue::new(2026, 9, 5)),
    };
    let mut rt = Runtime::new(app, view, (320.0, 220.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let els = rt.elements();
    let tf_box = els
        .iter()
        .find(|e| e.key.as_deref() == Some("tf"))
        .expect("tf box");
    let tf_steppers = els
        .iter()
        .find(|e| e.key.as_deref() == Some("tf-steppers"))
        .expect("tf steppers");
    let tf_trailing_gap =
        (tf_box.rect[0] + tf_box.rect[2]) - (tf_steppers.rect[0] + tf_steppers.rect[2]);
    assert!(
        tf_trailing_gap <= 16.0,
        "TimeField steppers should sit flush right (gap={tf_trailing_gap}, box={:?}, steppers={:?})",
        tf_box.rect,
        tf_steppers.rect
    );

    let dp_box = els
        .iter()
        .find(|e| e.key.as_deref() == Some("dp"))
        .expect("dp box");
    let dp_picker = els
        .iter()
        .find(|e| e.key.as_deref() == Some("dp-picker"))
        .expect("dp picker");
    let dp_trailing_gap =
        (dp_box.rect[0] + dp_box.rect[2]) - (dp_picker.rect[0] + dp_picker.rect[2]);
    assert!(
        dp_trailing_gap <= 16.0,
        "DatePicker trigger should sit flush right (gap={dp_trailing_gap}, box={:?}, picker={:?})",
        dp_box.rect,
        dp_picker.rect
    );
}
