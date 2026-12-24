//! Headless `rune::{Env, Runtime}` behavior and ARIA tests for HeroUI form
//! components.

use crate::core::{
    Color, FieldVariant, InputGroupRole, SelectionMode, SharedString, Size, ValidationBehavior,
    ValidationErrors,
};
use crate::theme::{IconName, kit};
use rune::rune_json::{Value, json};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Orientation, Runtime, TextEdit, col};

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

fn states_of(node: &Value) -> Vec<&str> {
    let mut states: Vec<&str> = node["states"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|&s| s != "focused")
        .collect();
    states.sort_unstable();
    states
}

fn press_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

fn type_text<S: 'static>(rt: &mut Runtime<S>, text: &str) {
    for ch in text.chars() {
        press_key(rt, Key::Text(ch.to_string()));
    }
}

#[test]
fn switch_flips_with_keyboard_and_blocks_when_disabled() {
    #[derive(Default)]
    struct App {
        on: bool,
        changes: Vec<bool>,
        disabled_hits: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .padding(8.0)
            .gap(8.0)
            .child(
                Switch::new(s.on)
                    .key("sw")
                    .label("Notifications")
                    .color(Color::Success)
                    .size(Size::Md)
                    .on_change(|s: &mut App, next| {
                        s.on = next;
                        s.changes.push(next);
                    })
                    .build(k),
            )
            .child(
                Switch::new(false)
                    .key("sw-dis")
                    .label("Locked")
                    .is_disabled(true)
                    .on_toggle(|s: &mut App| s.disabled_hits += 1)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(App::default(), view, (320.0, 160.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let sw = find_a11y(&tree, "sw").expect("switch node");
    assert_eq!(sw["role"], "switch");
    assert_eq!(states_of(sw), vec!["unchecked"]);

    rt.update(|_, tx| tx.focus("sw", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Text(" ".to_owned()));
    assert!(rt.state.on);
    assert_eq!(rt.state.changes, vec![true]);

    press_key(&mut rt, Key::Enter);
    assert!(!rt.state.on);
    assert_eq!(rt.state.changes, vec![true, false]);

    let els = rt.elements();
    let sw_root = els
        .iter()
        .find(|e| e.key.as_deref() == Some("sw"))
        .expect("switch root");
    let sw_ctrl = els
        .iter()
        .find(|e| e.path.starts_with(&sw_root.path) && e.key.as_deref() == Some("control"))
        .expect("switch control");
    let sw_label = els
        .iter()
        .find(|e| e.path.starts_with(&sw_root.path) && e.key.as_deref() == Some("label"))
        .expect("switch label");
    assert!(
        sw_ctrl.rect[0] < sw_label.rect[0],
        "switch track must sit to the left of label"
    );

    let dis_el = els
        .into_iter()
        .find(|e| e.key.as_deref() == Some("sw-dis"))
        .expect("disabled switch rect");
    let dis_rect = dis_el.rect;
    let dis_label = rt
        .elements()
        .into_iter()
        .find(|e| e.path.starts_with(&dis_el.path) && e.key.as_deref() == Some("label"))
        .expect("disabled switch label");
    assert!(
        dis_label.layer_opacity < 0.7,
        "disabled switch label must dim with control"
    );
    rt.pointer_down(dis_rect[0] + 4.0, dis_rect[1] + 4.0);
    rt.pointer_up(dis_rect[0] + 4.0, dis_rect[1] + 4.0);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.disabled_hits, 0);
}

#[test]
fn checkbox_toggles_and_group_exposes_mixed_and_invalid_states() {
    #[derive(Default)]
    struct App {
        agree: bool,
        opt_a: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .padding(8.0)
            .gap(12.0)
            .child(
                Checkbox::new(s.agree)
                    .key("agree")
                    .label("Accept terms")
                    .is_selected(s.agree)
                    .on_change(|s: &mut App, next| s.agree = next)
                    .build(k),
            )
            .child(
                Checkbox::new(false)
                    .key("mixed")
                    .label("Select all")
                    .is_indeterminate(true)
                    .is_invalid(true)
                    .build(k),
            )
            .child(
                CheckboxGroup::new()
                    .key("prefs")
                    .label("Preferences")
                    .error_message("Pick at least one")
                    .item(
                        CheckboxItem::new("Email updates", s.opt_a)
                            .key("opt-a")
                            .on_change(|s: &mut App, next| s.opt_a = next),
                    )
                    .build(k),
            )
    }

    let mut rt = Runtime::new(App::default(), view, (360.0, 260.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let mixed = find_a11y(&tree, "mixed").expect("mixed checkbox");
    assert!(states_of(mixed).contains(&"mixed"));
    assert!(states_of(mixed).contains(&"invalid"));

    let els = rt.elements();
    let mixed_el = els
        .iter()
        .find(|e| e.key.as_deref() == Some("mixed"))
        .expect("mixed checkbox el");
    let mixed_label = els
        .iter()
        .find(|e| e.path.starts_with(&mixed_el.path) && e.key.as_deref() == Some("label"))
        .expect("mixed checkbox label");
    assert_eq!(
        mixed_label.text_color,
        Some(Theme::light().colors.foreground)
    );

    let prefs = find_a11y(&tree, "prefs").expect("checkbox group");
    assert!(states_of(prefs).contains(&"invalid"));

    rt.update(|_, tx| tx.focus("agree", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Text(" ".to_owned()));
    assert!(rt.state.agree);

    rt.update(|_, tx| tx.focus("opt-a", true));
    rt.frame(0.0);
    // WAI-ARIA APG Checkbox: Enter does not toggle; Space toggles.
    press_key(&mut rt, Key::Enter);
    assert!(!rt.state.opt_a);
    press_key(&mut rt, Key::Text(" ".to_owned()));
    assert!(rt.state.opt_a);
}

#[test]
fn radio_group_picks_option_and_skips_disabled() {
    #[derive(Default)]
    struct App {
        choice: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(8.0).child(
            RadioGroup::new()
                .key("plan")
                .label("Plan")
                .orientation(Orientation::Horizontal)
                .item(
                    RadioItem::new("Free", s.choice == 0)
                        .key("free")
                        .on_select(|s: &mut App| s.choice = 0),
                )
                .item(
                    RadioItem::new("Enterprise", s.choice == 1)
                        .key("ent")
                        .is_disabled(true)
                        .on_select(|s: &mut App| s.choice = 1),
                )
                .item(
                    RadioItem::new("Pro", s.choice == 2)
                        .key("pro")
                        .on_select(|s: &mut App| s.choice = 2),
                )
                .build(k),
        )
    }

    let mut rt = Runtime::new(App::default(), view, (360.0, 120.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let group = find_a11y(&tree, "plan").expect("radio group");
    assert_eq!(group["role"], "radio-group");
    assert_eq!(group["orientation"], "horizontal");

    rt.update(|_, tx| tx.focus("pro", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(rt.state.choice, 2);

    let ent_rect = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("ent"))
        .expect("disabled radio rect")
        .rect;
    rt.pointer_down(ent_rect[0] + 4.0, ent_rect[1] + 4.0);
    rt.pointer_up(ent_rect[0] + 4.0, ent_rect[1] + 4.0);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.choice, 2);
}

#[test]
fn slider_changes_value_with_keyboard() {
    struct App {
        value: f32,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(16.0).child(
            Slider::new("vol", s.value)
                .range(0.0..=100.0)
                .step(10.0)
                .label("Volume")
                .format_value(|v| format!("{v:.0}%"))
                .width(200.0)
                .on_change(|s: &mut App, v| s.value = v)
                .build(k),
        )
    }

    let mut rt = Runtime::new(
        App { value: 40.0 },
        view,
        (320.0, 120.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let slider = find_a11y(&tree, "vol").expect("slider node");
    assert_eq!(slider["role"], "slider");
    assert_eq!(slider["value"], "40%");

    let els = rt.elements();
    let track = els
        .iter()
        .find(|e| e.key.as_deref() == Some("track"))
        .expect("slider track");
    let knob = els
        .iter()
        .find(|e| e.key.as_deref() == Some("knob"))
        .expect("slider knob");
    assert!(track.rect[3] >= 15.5, "HeroUI Md slider track is 16pt tall");
    assert!(
        (knob.rect[2] - 24.0).abs() < 0.5 && (knob.rect[3] - 16.0).abs() < 0.5,
        "HeroUI Md slider thumb is a 24x16 capsule, got {:?}",
        knob.rect
    );

    rt.update(|_, tx| tx.focus("vol", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Right);
    assert!((rt.state.value - 50.0).abs() < 1e-3);
    press_key(&mut rt, Key::End);
    assert!((rt.state.value - 100.0).abs() < 1e-3);
}

#[test]
fn input_and_textarea_accept_focus_typing_and_newlines() {
    struct App {
        name: TextEdit,
        notes: TextEdit,
        submitted: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .padding(12.0)
            .gap(12.0)
            .child(
                Field::new()
                    .key("name-field")
                    .label("Name")
                    .is_required(true)
                    .control(
                        Input::new(&s.name)
                            .key("name")
                            .variant(FieldVariant::Primary)
                            .size(Size::Md)
                            .label("Name")
                            .placeholder("Ada")
                            .on_edit(|s: &mut App| &mut s.name)
                            .on_submit(|s: &mut App, _| s.submitted += 1)
                            .build(k),
                    )
                    .build(k),
            )
            .child(
                TextArea::new(&s.notes)
                    .key("notes")
                    .variant(FieldVariant::Secondary)
                    .label("Notes")
                    .rows(2)
                    .on_edit(|s: &mut App| &mut s.notes)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(
        App {
            name: TextEdit::default(),
            notes: TextEdit::default(),
            submitted: 0,
        },
        view,
        (360.0, 260.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    rt.update(|_, tx| tx.focus("name", false));
    rt.frame(0.0);
    type_text(&mut rt, "Hero");
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.name.text, "Hero");
    assert_eq!(rt.state.submitted, 1);

    rt.update(|_, tx| tx.focus("notes", false));
    rt.frame(0.0);
    type_text(&mut rt, "a");
    press_key(&mut rt, Key::Enter);
    type_text(&mut rt, "b");
    assert_eq!(rt.state.notes.text, "a\nb");
}

#[test]
fn input_group_renders_addons_and_types_into_embedded_input() {
    struct App {
        host: TextEdit,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(12.0).child(
            InputGroup::new(&s.host)
                .key("domain")
                .role(InputGroupRole::Group)
                .label("Domain")
                .prefix_text("https://")
                .suffix_icon(IconName::Check)
                .placeholder("example.com")
                .on_edit(|s: &mut App| &mut s.host)
                .build(k),
        )
    }

    let mut rt = Runtime::new(
        App {
            host: TextEdit::default(),
        },
        view,
        (360.0, 120.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let els = rt.elements();
    assert!(els.iter().any(|e| e.key.as_deref() == Some("prefix")));
    assert!(els.iter().any(|e| e.key.as_deref() == Some("suffix")));

    rt.update(|_, tx| tx.focus("input", false));
    rt.frame(0.0);
    type_text(&mut rt, "rune.dev");
    assert_eq!(rt.state.host.text, "rune.dev");
}

#[test]
fn input_otp_renders_slots_handles_digits_backspace_and_complete() {
    #[derive(Default)]
    struct App {
        code: String,
        completed: Option<String>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(12.0).child(
            InputOtp::new("otp", 4, &s.code)
                .label("Verification code")
                .on_change(|s: &mut App, v| s.code = v.to_owned())
                .on_complete(|s: &mut App, v| s.completed = Some(v.to_owned()))
                .build(k),
        )
    }

    let mut rt = Runtime::new(App::default(), view, (320.0, 140.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let els = rt.elements();
    for i in 0..4 {
        let slot_key = format!("otp/slot{i}");
        assert!(els.iter().any(|e| e.key.as_deref() == Some(&slot_key)));
    }

    rt.update(|_, tx| tx.focus("otp", true));
    rt.frame(0.0);
    type_text(&mut rt, "12a3");
    assert_eq!(rt.state.code, "123");
    assert_eq!(rt.state.completed, None);

    press_key(&mut rt, Key::Backspace);
    assert_eq!(rt.state.code, "12");

    type_text(&mut rt, "34");
    assert_eq!(rt.state.code, "1234");
    assert_eq!(rt.state.completed.as_deref(), Some("1234"));
}

#[test]
fn form_displays_validation_errors_and_gates_submit() {
    struct App {
        errors: ValidationErrors,
        behavior: ValidationBehavior,
        submits: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        let email_err = Form::field_error(&s.errors, "email");
        col().padding(12.0).child(
            Form::new()
                .key("signup")
                .validation_errors(s.errors.clone())
                .validation_behavior(s.behavior)
                .on_submit(|s: &mut App| s.submits += 1)
                .child(
                    Field::new()
                        .key("email-field")
                        .label("Email")
                        .error_opt(email_err)
                        .control(col().key("email-box").size(120.0, 32.0).focusable(true))
                        .build(k),
                )
                .build(k),
        )
    }

    let errors = ValidationErrors::new().set("email", "Already taken");
    let mut rt = Runtime::new(
        App {
            errors,
            behavior: ValidationBehavior::Native,
            submits: 0,
        },
        view,
        (360.0, 220.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let form = find_a11y(&tree, "signup").expect("form node");
    assert_eq!(form["role"], "form");
    assert!(states_of(form).contains(&"invalid"));

    let alert = find_a11y(&tree, "signup/errors").expect("error summary alert");
    assert_eq!(alert["role"], "alert");
    assert!(states_of(alert).contains(&"live-assertive"));

    // Blocked under ValidationBehavior::Native.
    rt.update(|_, tx| tx.focus("email-box", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.submits, 0);

    // Allowed under ValidationBehavior::Allow.
    rt.update(|s, _| s.behavior = ValidationBehavior::Allow);
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.submits, 1);
}

#[test]
fn progress_bar_and_meter_expose_semantic_aria_ranges() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        col()
            .padding(12.0)
            .gap(12.0)
            .child(
                ProgressBar::new(75.0)
                    .key("pb")
                    .min_value(0.0)
                    .max_value(150.0)
                    .label("Upload")
                    .show_value_label(true)
                    .build(k),
            )
            .child(
                ProgressBar::indeterminate()
                    .key("pb-ind")
                    .label("Loading")
                    .build(k),
            )
            .child(
                Meter::new(90.0)
                    .key("disk")
                    .min_value(0.0)
                    .max_value(100.0)
                    .label("Storage")
                    .value_label("90 GB")
                    .build(k),
            )
    }

    let mut rt = Runtime::new((), view, (320.0, 200.0), Env::new(false, 1.0));
    rt.frame(0.0);

    let els_t0 = rt.elements();
    let ind_root = els_t0
        .iter()
        .find(|e| e.key.as_deref() == Some("pb-ind"))
        .expect("pb-ind root");
    let ind_track = els_t0
        .iter()
        .find(|e| e.path.starts_with(&ind_root.path) && e.key.as_deref() == Some("track"))
        .expect("pb-ind track");
    let ind_fill = els_t0
        .iter()
        .find(|e| e.path.starts_with(&ind_root.path) && e.key.as_deref() == Some("fill"))
        .expect("pb-ind fill");
    assert!(
        ind_fill.rect[0] >= ind_track.rect[0] - 0.5
            && ind_fill.rect[0] < ind_track.rect[0] + ind_track.rect[2],
        "indeterminate fill {:?} must sit visibly inside track {:?} at t=0",
        ind_fill.rect,
        ind_track.rect
    );

    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let pb = find_a11y(&tree, "pb").expect("progressbar");
    assert_eq!(pb["role"], "progress-indicator");
    assert_eq!(pb["range"], json!([75.0, 0.0, 150.0, null]));
    assert_eq!(pb["value"], "50%");

    let pb_ind = find_a11y(&tree, "pb-ind").expect("indeterminate progressbar");
    assert_eq!(pb_ind["role"], "progress-indicator");
    assert!(pb_ind["range"].is_null());

    let disk = find_a11y(&tree, "disk").expect("meter");
    assert_eq!(disk["role"], "meter");
    assert_eq!(disk["range"], json!([90.0, 0.0, 100.0, null]));
    assert_eq!(disk["value"], "90 GB");

    let els = rt.elements();
    let disk_el = els
        .iter()
        .find(|e| e.key.as_deref() == Some("disk"))
        .expect("disk el");
    let disk_value = els
        .iter()
        .find(|e| e.path.starts_with(&disk_el.path) && e.key.as_deref() == Some("value"))
        .expect("disk value");
    assert_eq!(
        disk_value.text_color,
        Some(Theme::light().colors.foreground)
    );
}

#[test]
fn list_box_handles_single_and_multiple_selection() {
    #[derive(Default)]
    struct App {
        selected: Vec<SharedString>,
        last_action: Option<String>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(12.0).child(
            ListBox::new("fruits")
                .label("Fruits")
                .selection_mode(SelectionMode::Multiple)
                .selected_keys(s.selected.clone())
                .section(
                    ListBoxSection::new("Citrus")
                        .item(ListBoxItem::new("lemon", "Lemon").icon(IconName::Check))
                        .item(ListBoxItem::new("lime", "Lime").is_disabled(true)),
                )
                .item(ListBoxItem::new("apple", "Apple").shortcut("A"))
                .on_select(|s: &mut App, id| s.last_action = Some(id.to_owned()))
                .on_selection_change(|s: &mut App, keys| s.selected = keys)
                .build(k),
        )
    }

    let mut rt = Runtime::new(App::default(), view, (320.0, 220.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    let tree = rt.accessibility_json();
    let lb = find_a11y(&tree, "fruits").expect("listbox node");
    assert_eq!(lb["role"], "list-box");
    assert!(states_of(lb).contains(&"multiselectable"));

    rt.update(|_, tx| tx.focus("fruits/item-lemon", true));
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.last_action.as_deref(), Some("lemon"));
    assert_eq!(rt.state.selected, vec![SharedString::from("lemon")]);

    let tree = rt.accessibility_json();
    let lemon = find_a11y(&tree, "fruits/item-lemon").expect("lemon option");
    assert_eq!(lemon["role"], "list-box-option");
    assert!(states_of(lemon).contains(&"selected"));

    press_key(&mut rt, Key::Down);
    press_key(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(
        rt.state.selected,
        vec![SharedString::from("lemon"), SharedString::from("apple")]
    );
}

#[test]
fn number_field_steps_value_within_bounds() {
    struct App {
        qty: NumberFieldState,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(12.0).child(
            NumberField::new(&s.qty)
                .key("qty")
                .label("Quantity")
                .range(1.0..=5.0)
                .step(1.0)
                .integer()
                .on_edit(|s: &mut App| &mut s.qty)
                .build(k),
        )
    }

    let mut rt = Runtime::new(
        App {
            qty: NumberFieldState::new(Some(3.0)),
        },
        view,
        (320.0, 120.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    rt.update(|_, tx| tx.focus("qty", false));
    rt.frame(0.0);
    press_key(&mut rt, Key::Up);
    assert!((rt.state.qty.value().expect("qty") - 4.0).abs() < 1e-6);
}

#[test]
fn number_field_keyboard_arrow_step_and_clamp() {
    struct App {
        qty: NumberFieldState,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(12.0).child(
            NumberField::new(&s.qty)
                .key("kqty")
                .label("Workers")
                .range(1.0..=3.0)
                .step(1.0)
                .integer()
                .on_edit(|s: &mut App| &mut s.qty)
                .build(k),
        )
    }

    let mut rt = Runtime::new(
        App {
            qty: NumberFieldState::new(Some(2.0)),
        },
        view,
        (320.0, 120.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);

    rt.update(|_, tx| tx.focus("kqty", false));
    rt.frame(0.0);
    press_key(&mut rt, Key::Up);
    assert!((rt.state.qty.value().expect("qty") - 3.0).abs() < 1e-6);
    press_key(&mut rt, Key::Up);
    assert!(
        (rt.state.qty.value().expect("qty") - 3.0).abs() < 1e-6,
        "ArrowUp must clamp at max 3"
    );

    press_key(&mut rt, Key::Down);
    press_key(&mut rt, Key::Down);
    press_key(&mut rt, Key::Down);
    assert!(
        (rt.state.qty.value().expect("qty") - 1.0).abs() < 1e-6,
        "ArrowDown must clamp at min 1"
    );
}

#[test]
fn switch_pressed_differs_from_rest_and_thumb_glides_across_frames() {
    #[derive(Default)]
    struct App {
        on: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .padding(8.0)
            .gap(8.0)
            .child(Switch::new(s.on).key("anim-sw").label("Animated").build(k))
            .child(Switch::new(true).key("sw-rest").state(State::Rest).build(k))
            .child(
                Switch::new(true)
                    .key("sw-pressed")
                    .state(State::Pressed)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(App::default(), view, (240.0, 160.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let els = rt.elements();
    let rest_ctrl = els
        .iter()
        .find(|e| e.path.ends_with("sw-rest/control"))
        .expect("rest control");
    let press_ctrl = els
        .iter()
        .find(|e| e.path.ends_with("sw-pressed/control"))
        .expect("pressed control");
    assert_ne!(
        rest_ctrl.fill, press_ctrl.fill,
        "Switch Pressed fill must differ from Rest fill"
    );

    let off_x = els
        .iter()
        .find(|e| e.path.ends_with("anim-sw/control/thumb"))
        .expect("thumb off")
        .rect[0];

    rt.update(|s, _| s.on = true);
    rt.frame(0.0);
    rt.frame(0.04);
    let mid_x = rt
        .elements()
        .into_iter()
        .find(|e| e.path.ends_with("anim-sw/control/thumb"))
        .expect("thumb mid")
        .rect[0];
    rt.settle_all();
    rt.frame(0.0);
    let on_x = rt
        .elements()
        .into_iter()
        .find(|e| e.path.ends_with("anim-sw/control/thumb"))
        .expect("thumb on")
        .rect[0];
    assert!(
        off_x < mid_x && mid_x < on_x,
        "Switch thumb must glide smoothly: off={off_x}, mid={mid_x}, on={on_x}"
    );
}

#[test]
fn slider_knob_glides_smoothly_across_frames() {
    struct App {
        value: f32,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().padding(8.0).child(
            Slider::new("anim-sl", s.value)
                .range(0.0..=100.0)
                .width(200.0)
                .build(k),
        )
    }

    let mut rt = Runtime::new(
        App { value: 10.0 },
        view,
        (240.0, 80.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);
    let start_x = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("knob"))
        .expect("start knob")
        .rect[0];

    rt.update(|s, _| s.value = 90.0);
    rt.frame(0.0);
    rt.frame(0.04);
    let mid_x = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("knob"))
        .expect("mid knob")
        .rect[0];
    rt.settle_all();
    rt.frame(0.0);
    let end_x = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("knob"))
        .expect("end knob")
        .rect[0];
    assert!(
        start_x < mid_x && mid_x < end_x,
        "Slider knob must glide smoothly: start={start_x}, mid={mid_x}, end={end_x}"
    );
}

#[test]
fn progress_indeterminate_visible_at_zero_moves_and_holds_reduced_motion() {
    fn view(reduced: &bool, cx: &mut Cx<bool>) -> El {
        cx.reduced_motion(*reduced);
        let k = kit(false);
        col().padding(8.0).child(
            ProgressBar::indeterminate()
                .key("ind")
                .label("Syncing")
                .color(Color::Accent)
                .build(k),
        )
    }

    let fill_x_at = |rt: &Runtime<bool>| {
        let track = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("track"))
            .expect("track");
        let inst = rt
            .instances
            .iter()
            .find(|i| {
                (i.rect[1] - track.rect[1]).abs() < 1.0
                    && (i.rect[3] - track.rect[3]).abs() < 1.0
                    && i.rect[2] > 10.0
                    && i.rect[2] < track.rect[2] * 0.6
            })
            .expect("indeterminate fill quad");
        (track.rect, inst.rect[0])
    };

    let mut rt = Runtime::new(false, view, (240.0, 80.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let (track, x0) = fill_x_at(&rt);
    assert!(
        x0 >= track[0] - 0.5 && x0 < track[0] + track[2],
        "indeterminate fill x0={x0} must be visible inside track {track:?}"
    );
    rt.frame(0.35);
    let (_, x1) = fill_x_at(&rt);
    rt.frame(0.35);
    let (_, x2) = fill_x_at(&rt);
    assert!(
        x0 < x1 && x1 < x2,
        "indeterminate fill must slide forward: x0={x0}, x1={x1}, x2={x2}"
    );

    let mut rm = Runtime::new(true, view, (240.0, 80.0), Env::new(false, 1.0));
    rm.frame(0.0);
    let (_, rm0) = fill_x_at(&rm);
    rm.frame(0.35);
    let (_, rm1) = fill_x_at(&rm);
    assert!(
        (rm0 - rm1).abs() < 0.5,
        "reduced-motion indeterminate fill must stay calm: rm0={rm0}, rm1={rm1}"
    );
}

#[test]
fn dark_primary_fields_and_otp_slots_expose_visible_boundaries() {
    struct App {
        name: TextEdit,
        host: TextEdit,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(true);
        col()
            .padding(12.0)
            .gap(12.0)
            .child(
                Input::new(&s.name)
                    .key("d-input")
                    .label("Name")
                    .on_edit(|s: &mut App| &mut s.name)
                    .build(k),
            )
            .child(
                InputGroup::new(&s.host)
                    .key("d-group")
                    .role(InputGroupRole::Presentation)
                    .label("Host")
                    .prefix_text("https://")
                    .on_edit(|s: &mut App| &mut s.host)
                    .build(k),
            )
            .child(InputOtp::new("d-otp", 4, "42").build(k))
    }

    let mut rt = Runtime::new(
        App {
            name: TextEdit::default(),
            host: TextEdit::default(),
        },
        view,
        (360.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let els = rt.elements();
    let group_el = els
        .iter()
        .find(|e| e.key.as_deref() == Some("d-group"))
        .expect("dark input group");
    assert!(
        group_el.border_color.is_some_and(|c| c.a > 0.0),
        "dark Primary InputGroup must expose a visible border"
    );

    for i in 0..4 {
        let slot_key = format!("d-otp/slot{i}");
        let slot = els
            .iter()
            .find(|e| e.key.as_deref() == Some(&slot_key))
            .expect("dark otp slot");
        assert!(
            slot.border_color.is_some_and(|c| c.a > 0.0),
            "dark Primary OTP slot {i} must expose a visible border"
        );
    }

    // Wrapped rune_kit::TextInput renders its dark Primary hairline via a 1pt inset shadow ring.
    let shadows = field_shadows(&hero_tokens(kit(true)).theme, FieldVariant::Primary);
    assert_eq!(shadows.len(), 1);
    assert!(shadows[0].inset && shadows[0].color.a > 0.0);
}

#[test]
fn round2_form_geometry_and_disabled_parity() {
    struct App {
        qty: NumberFieldState,
        note: TextEdit,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .padding(8.0)
            .gap(12.0)
            .child(
                Checkbox::new(false)
                    .key("dis-cb")
                    .label("Push")
                    .is_disabled(true)
                    .build(k),
            )
            .child(Switch::new(false).key("off-sw").label("Share").build(k))
            .child(
                RadioGroup::new()
                    .key("rg-geo")
                    .label("Plan")
                    .item(RadioItem::new("Free", true).key("rg-0"))
                    .item(RadioItem::new("Pro", false).key("rg-1"))
                    .build(k),
            )
            .child(
                InputOtp::new("hidden-otp", 3, "")
                    .label("Digits 1 to 3")
                    .hide_label(true)
                    .build(k),
            )
            .child(
                TextArea::new(&s.note)
                    .key("ta6")
                    .rows(6)
                    .placeholder("Update")
                    .build(k),
            )
            .child(
                NumberField::new(&s.qty)
                    .key("nf-flank")
                    .label("Quantity")
                    .range(1.0..=10.0)
                    .step(1.0)
                    .integer()
                    .on_edit(|s: &mut App| &mut s.qty)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(
        App {
            qty: NumberFieldState::new(Some(3.0)),
            note: TextEdit::default(),
        },
        view,
        (420.0, 520.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let els = rt.elements();
    let dis_cb = els
        .iter()
        .find(|e| e.key.as_deref() == Some("dis-cb"))
        .expect("disabled checkbox");
    assert!(
        dis_cb.layer_opacity < 0.7,
        "disabled Checkbox must dim via layer_opacity, got {}",
        dis_cb.layer_opacity
    );

    let off_ctrl = els
        .iter()
        .find(|e| e.path.ends_with("off-sw/control"))
        .expect("switch off control");
    let off_thumb = els
        .iter()
        .find(|e| e.path.ends_with("off-sw/control/thumb"))
        .expect("switch off thumb");
    assert!((off_ctrl.rect[2] - 40.0).abs() < 0.5 && (off_ctrl.rect[3] - 20.0).abs() < 0.5);
    assert!((off_thumb.rect[2] - 22.0).abs() < 0.5 && (off_thumb.rect[3] - 16.0).abs() < 0.5);
    assert_eq!(off_ctrl.fill, Theme::light().colors.default.color);

    let rg0 = els
        .iter()
        .find(|e| e.key.as_deref() == Some("rg-0"))
        .expect("rg-0");
    let rg1 = els
        .iter()
        .find(|e| e.key.as_deref() == Some("rg-1"))
        .expect("rg-1");
    let rg_gap = rg1.rect[1] - (rg0.rect[1] + rg0.rect[3]);
    assert!(
        (rg_gap - 16.0).abs() < 1.0,
        "RadioGroup vertical gap should be ~16pt, got {rg_gap}"
    );
    let rg0_ctrl = els
        .iter()
        .find(|e| e.path.starts_with(&rg0.path) && e.key.as_deref() == Some("control"))
        .expect("rg-0 control");
    assert!((rg0_ctrl.rect[2] - 16.0).abs() < 0.5 && (rg0_ctrl.rect[3] - 16.0).abs() < 0.5);

    // InputOtp::hide_label hides the visible heading while preserving aria-label.
    let tree = rt.accessibility_json();
    let otp = find_a11y(&tree, "hidden-otp").expect("hidden-otp a11y");
    assert_eq!(otp["name"], "Digits 1 to 3");
    assert!(
        !els.iter()
            .any(|e| e.path.ends_with("hidden-otp/field/label")),
        "InputOtp::hide_label must suppress visible label element"
    );
    let otp_slot = els
        .iter()
        .find(|e| e.key.as_deref() == Some("hidden-otp/slot0"))
        .expect("otp slot 0");
    assert!(
        (otp_slot.rect[2] - 38.0).abs() < 0.5 && (otp_slot.rect[3] - 40.0).abs() < 0.5,
        "InputOtp Md slot must be 38x40, got {:?}",
        otp_slot.rect
    );

    let ta6 = els
        .iter()
        .find(|e| e.key.as_deref() == Some("ta6"))
        .expect("ta6");
    assert!(
        (ta6.rect[3] - 144.0).abs() < 2.5,
        "TextArea rows(6) height should match 12pt padding ~144pt, got {}",
        ta6.rect[3]
    );

    // Flanked NumberField renders decrement and increment cells and updates value on press.
    let dec = els
        .iter()
        .find(|e| e.key.as_deref() == Some("decrement"))
        .expect("decrement")
        .rect;
    let inc = els
        .iter()
        .find(|e| e.key.as_deref() == Some("increment"))
        .expect("increment")
        .rect;
    assert!(dec[0] < inc[0], "decrement sits left of increment");
    rt.pointer_down(inc[0] + inc[2] * 0.5, inc[1] + inc[3] * 0.5);
    rt.pointer_up(inc[0] + inc[2] * 0.5, inc[1] + inc[3] * 0.5);
    rt.frame(1.0 / 60.0);
    assert!((rt.state.qty.value().expect("qty") - 4.0).abs() < 1e-6);
}

#[test]
fn checkbox_description_uses_muted_ink() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        col().padding(8.0).child(
            Checkbox::new(false)
                .key("cb-desc")
                .label("Email")
                .description("Product news and offers")
                .build(k),
        )
    }

    let mut rt = Runtime::new((), view, (320.0, 100.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let els = rt.elements();
    let cb_root = els
        .iter()
        .find(|e| e.key.as_deref() == Some("cb-desc"))
        .expect("checkbox root");
    let desc = els
        .iter()
        .find(|e| e.path.starts_with(&cb_root.path) && e.key.as_deref() == Some("description"))
        .expect("checkbox description");
    assert_eq!(desc.text_color, Some(Theme::light().colors.muted));
}

#[test]
fn fieldset_groups_legend_fields_and_actions() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        let street = TextEdit::new("");
        col().w(280.0).padding(8.0).child(
            Fieldset::new()
                .key("fs")
                .label("Shipping address")
                .child(
                    FieldsetLegend::new("Shipping address")
                        .key("legend")
                        .build(k),
                )
                .child(
                    FieldsetDescription::new("Where orders ship.")
                        .key("desc")
                        .build(k),
                )
                .child(
                    FieldsetFieldGroup::new()
                        .key("fg")
                        .child(
                            Field::new()
                                .key("street-field")
                                .label("Street")
                                .control(Input::new(&street).key("street").build(k))
                                .build(k),
                        )
                        .build(k),
                )
                .child(
                    FieldsetActions::new()
                        .key("actions")
                        .child(
                            crate::components::buttons::Button::new("Save")
                                .key("save")
                                .build(k),
                        )
                        .build(k),
                )
                .build(k),
        )
    }

    let mut rt = Runtime::new((), view, (320.0, 260.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let tree = rt.accessibility_json();
    let fs = find_a11y(&tree, "fs").expect("fieldset group");
    assert_eq!(fs["role"], "group");
    assert_eq!(fs["name"], "Shipping address");

    let els = rt.elements();
    let legend = els
        .iter()
        .find(|e| e.key.as_deref() == Some("legend"))
        .expect("legend");
    let fg = els
        .iter()
        .find(|e| e.key.as_deref() == Some("fg"))
        .expect("field group");
    let actions = els
        .iter()
        .find(|e| e.key.as_deref() == Some("actions"))
        .expect("actions");
    assert!(legend.rect[1] < fg.rect[1] && fg.rect[1] < actions.rect[1]);
}

#[test]
fn search_field_clears_via_button_and_escape() {
    struct App {
        query: TextEdit,
        cleared: usize,
        changes: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col().w(280.0).padding(8.0).child(
            SearchField::new(&s.query)
                .key("sf")
                .label("Search docs")
                .placeholder("Search components")
                .on_edit(|s: &mut App| &mut s.query)
                .on_change(|s: &mut App| s.changes += 1)
                .on_clear(|s: &mut App| s.cleared += 1)
                .build(k),
        )
    }

    let mut rt = Runtime::new(
        App {
            query: TextEdit::new("button"),
            cleared: 0,
            changes: 0,
        },
        view,
        (320.0, 120.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let tree = rt.accessibility_json();
    let input = find_a11y(&tree, "input").expect("searchbox input");
    assert_eq!(input["role"], "search-input");

    // Clicking the trailing clear CloseButton clears the query and fires callbacks.
    let clear_rect = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("sf/clear"))
        .expect("clear button")
        .rect;
    rt.pointer_down(
        clear_rect[0] + clear_rect[2] * 0.5,
        clear_rect[1] + clear_rect[3] * 0.5,
    );
    rt.pointer_up(
        clear_rect[0] + clear_rect[2] * 0.5,
        clear_rect[1] + clear_rect[3] * 0.5,
    );
    rt.frame(1.0 / 60.0);
    assert!(rt.state.query.text.is_empty());
    assert_eq!(rt.state.cleared, 1);
    assert_eq!(rt.state.changes, 1);

    // Typing again restores clear button; Escape clears the query.
    rt.update(|s, _| s.query = TextEdit::new("tabs"));
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus("input", false));
    rt.frame(0.0);
    press_key(&mut rt, Key::Escape);
    assert!(rt.state.query.text.is_empty());
    assert_eq!(rt.state.cleared, 2);
}

#[test]
fn checkbox_disabled_keeps_full_tokens_and_dims_once() {
    struct App {
        dark: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(s.dark);
        col()
            .padding(8.0)
            .gap(8.0)
            .child(
                Checkbox::new(true)
                    .key("cb-dis-on")
                    .label("Checked disabled")
                    .is_disabled(true)
                    .build(k),
            )
            .child(
                Checkbox::new(false)
                    .key("cb-dis-off")
                    .label("Unchecked disabled")
                    .is_disabled(true)
                    .build(k),
            )
    }

    for dark in [false, true] {
        let theme = if dark { Theme::dark() } else { Theme::light() };
        let mut rt = Runtime::new(App { dark }, view, (320.0, 120.0), Env::new(dark, 1.0));
        rt.frame(0.0);
        rt.settle_all();
        rt.frame(0.0);
        let els = rt.elements();

        let on_root = els
            .iter()
            .find(|e| e.key.as_deref() == Some("cb-dis-on"))
            .expect("cb-dis-on root");
        let on_ctrl = els
            .iter()
            .find(|e| e.path.starts_with(&on_root.path) && e.key.as_deref() == Some("control"))
            .expect("cb-dis-on control");
        let on_mark = els
            .iter()
            .find(|e| e.path.starts_with(&on_root.path) && e.key.as_deref() == Some("mark"))
            .expect("cb-dis-on mark");
        assert!(on_root.layer_opacity < 0.7);
        assert_eq!(on_ctrl.fill, theme.colors.accent.color);
        assert_eq!(on_mark.text_color, Some(theme.colors.accent.foreground));

        let off_root = els
            .iter()
            .find(|e| e.key.as_deref() == Some("cb-dis-off"))
            .expect("cb-dis-off root");
        let off_ctrl = els
            .iter()
            .find(|e| e.path.starts_with(&off_root.path) && e.key.as_deref() == Some("control"))
            .expect("cb-dis-off control");
        let expected_unchecked = if dark {
            theme.colors.default.color
        } else {
            theme.colors.field.background
        };
        assert!(off_root.layer_opacity < 0.7);
        assert_eq!(off_ctrl.fill, expected_unchecked);
        assert!(off_ctrl.border_color.is_some_and(|c| c.a > 0.9));
    }
}

#[test]
fn textarea_padding_matches_field_padding_x_across_sizes() {
    struct App {
        note: TextEdit,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        col()
            .padding(8.0)
            .gap(8.0)
            .child(
                TextArea::new(&s.note)
                    .key("ta-sm")
                    .size(Size::Sm)
                    .rows(2)
                    .placeholder("Small")
                    .build(k),
            )
            .child(
                TextArea::new(&s.note)
                    .key("ta-md")
                    .size(Size::Md)
                    .rows(2)
                    .placeholder("Medium")
                    .build(k),
            )
            .child(
                TextArea::new(&s.note)
                    .key("ta-lg")
                    .size(Size::Lg)
                    .rows(2)
                    .placeholder("Large")
                    .build(k),
            )
    }

    let mut rt = Runtime::new(
        App {
            note: TextEdit::default(),
        },
        view,
        (360.0, 320.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let els = rt.elements();
    for (key, expected_pad) in [("ta-sm", 10.0), ("ta-md", 12.0), ("ta-lg", 14.0)] {
        let box_el = els
            .iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("missing {key}"));
        let prefix = format!("{}/", box_el.path);
        let input_el = els
            .iter()
            .find(|e| e.path.starts_with(&prefix) && e.rect[2] > 0.0)
            .unwrap_or_else(|| panic!("missing inner editor for {key}"));
        let x_inset = input_el.rect[0] - box_el.rect[0];
        assert!(
            (box_el.inset[0] - expected_pad).abs() < 1.5 && (x_inset - expected_pad).abs() < 1.5,
            "{key} inset/x_inset should be ~{expected_pad}pt, got inset={:?}, x_inset={x_inset}",
            box_el.inset
        );
    }
}

#[test]
fn input_group_respects_explicit_width_in_flex_wrap_row() {
    struct App {
        a: TextEdit,
        b: TextEdit,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(false);
        rune::row()
            .w(600.0)
            .gap(16.0)
            .flex_wrap()
            .child(
                InputGroup::new(&s.a)
                    .key("ig-group")
                    .role(InputGroupRole::Group)
                    .label("Group")
                    .width(220.0)
                    .build(k),
            )
            .child(
                InputGroup::new(&s.b)
                    .key("ig-region")
                    .role(InputGroupRole::Region)
                    .label("Region")
                    .width(180.0)
                    .build(k),
            )
    }

    let mut rt = Runtime::new(
        App {
            a: TextEdit::default(),
            b: TextEdit::default(),
        },
        view,
        (640.0, 120.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let els = rt.elements();
    let r1 = els
        .iter()
        .find(|e| e.key.as_deref() == Some("ig-group"))
        .expect("ig-group");
    let r2 = els
        .iter()
        .find(|e| e.key.as_deref() == Some("ig-region"))
        .expect("ig-region");
    assert!(
        (r1.rect[2] - 220.0).abs() < 1.0,
        "ig-group width {:?}",
        r1.rect
    );
    assert!(
        (r2.rect[2] - 180.0).abs() < 1.0,
        "ig-region width {:?}",
        r2.rect
    );
    assert!(
        (r1.rect[1] - r2.rect[1]).abs() < 1.0 && r2.rect[0] > r1.rect[0] + 200.0,
        "explicit-width InputGroups should share one row: r1={:?}, r2={:?}",
        r1.rect,
        r2.rect
    );
}

#[test]
fn radio_unselected_uses_contrast_fill_and_inset_border_shadow() {
    struct App {
        dark: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let k = kit(s.dark);
        col().padding(8.0).child(
            RadioGroup::new()
                .key("rg-contrast")
                .label("Plan")
                .item(RadioItem::new("Free", true).key("rgc-free"))
                .item(RadioItem::new("Pro", false).key("rgc-pro"))
                .build(k),
        )
    }

    for dark in [false, true] {
        let theme = if dark { Theme::dark() } else { Theme::light() };
        let mut rt = Runtime::new(App { dark }, view, (320.0, 140.0), Env::new(dark, 1.0));
        rt.frame(0.0);
        rt.settle_all();
        rt.frame(0.0);
        let els = rt.elements();

        let pro = els
            .iter()
            .find(|e| e.key.as_deref() == Some("rgc-pro"))
            .expect("rgc-pro");
        let ctrl = els
            .iter()
            .find(|e| e.path.starts_with(&pro.path) && e.key.as_deref() == Some("control"))
            .expect("rgc-pro control");
        let expected_fill = if dark {
            theme.colors.default.color
        } else {
            theme.colors.field.background
        };
        assert_eq!(ctrl.fill, expected_fill);
        let pose = rt.presented_pose(&ctrl.path).expect("radio control pose");
        assert!(
            pose.shadows().iter().any(|sh| sh.inset && sh.color.a > 0.0),
            "unselected radio should render inset border shadow in dark={dark}: {:?}",
            pose.shadows()
        );
    }
}

#[test]
fn input_otp_light_mode_slots_show_neutral_border() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let k = kit(false);
        col()
            .padding(8.0)
            .child(InputOtp::new("otp-light", 4, "").label("Code").build(k))
    }

    let mut rt = Runtime::new((), view, (320.0, 120.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let slot0 = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("otp-light/slot0"))
        .expect("otp-light/slot0");
    assert_eq!(
        slot0.border_color,
        Some(Theme::light().colors.border),
        "light-mode Primary InputOtp slot should carry neutral border"
    );
}

#[test]
fn list_box_large_selection_marks_rows_and_toggles_in_order() {
    struct App {
        selected: Vec<SharedString>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        ListBox::new("big")
            .selection_mode(SelectionMode::Multiple)
            .selected_keys(s.selected.iter().cloned())
            .items((0..14).map(|i| ListBoxItem::new(format!("k{i}"), format!("Item {i}"))))
            .on_selection_change(|a: &mut App, next| a.selected = next)
            .build(kit(false))
    }

    let keys = |ids: &[usize]| -> Vec<SharedString> {
        ids.iter().map(|i| format!("k{i}").into()).collect()
    };
    let mut rt = Runtime::new(
        App {
            selected: keys(&[11, 10, 9, 8, 7, 6, 5, 4, 3, 2]),
        },
        view,
        (300.0, 900.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    for (id, expected) in [
        ("k7", vec![11, 10, 9, 8, 6, 5, 4, 3, 2]),
        ("k0", vec![11, 10, 9, 8, 6, 5, 4, 3, 2, 0]),
    ] {
        let (x, y) = rt.find(&format!("big/item-{id}")).expect("row");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.selected, keys(&expected));
    }

    let tree = rt.accessibility_json();
    for i in 0..14 {
        let row = find_a11y(&tree, &format!("big/item-k{i}")).expect("row a11y");
        let expected = [11, 10, 9, 8, 6, 5, 4, 3, 2, 0].contains(&i);
        assert_eq!(states_of(row).contains(&"selected"), expected, "row {i}");
    }
}
