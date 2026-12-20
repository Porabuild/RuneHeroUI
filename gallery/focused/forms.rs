//! Focused 1-to-1 interactive demos for the 18 Forms & Inputs components.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Alert, AlertStatus, Button, Checkbox, CheckboxGroup, CheckboxItem, Color, Description, Field,
    FieldError, FieldVariant, Fieldset, FieldsetActions, FieldsetDescription, FieldsetFieldGroup,
    FieldsetLegend, Form, IconName, Input, InputGroup, InputOtp, Label, ListBox, ListBoxItem,
    ListBoxSection, Meter, NumberField, ProgressBar, RadioGroup, RadioItem, SearchField,
    SelectionMode, SharedString, Size, Slider, Switch, Text, TextArea, TextColor, TextSize,
    Variant,
};

use crate::state::GalleryState;
use crate::ui::wrap_row;

use super::FocusedDemo;

pub fn render(slug: &str, s: &GalleryState, k: &Kit) -> Option<FocusedDemo> {
    let body = match slug {
        "checkbox" => checkbox_demo(s, k),
        "checkboxgroup" => checkboxgroup_demo(s, k),
        "fieldset" => fieldset_demo(s, k),
        "form" => form_demo(s, k),
        "input" => input_demo(s, k),
        "inputgroup" => inputgroup_demo(s, k),
        "inputotp" => inputotp_demo(s, k),
        "label-messages" => label_messages_demo(s, k),
        "listbox" => listbox_demo(s, k),
        "meter" => meter_demo(s, k),
        "numberfield" => numberfield_demo(s, k),
        "progressbar" => progressbar_demo(s, k),
        "radiogroup" => radiogroup_demo(s, k),
        "searchfield" => searchfield_demo(s, k),
        "slider" => slider_demo(s, k),
        "switch" => switch_demo(s, k),
        "textarea" => textarea_demo(s, k),
        "textfield" => textfield_demo(s, k),
        _ => return None,
    };
    Some(FocusedDemo::center(body))
}

fn checkbox_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-checkbox-demo")
        .gap(12.0)
        .items_start()
        .child(
            Checkbox::new(s.form_cb_terms)
                .key("fcb-terms")
                .label("Accept workspace terms")
                .is_disabled(s.focused_disabled)
                .is_invalid(s.focused_invalid)
                .on_change(|st: &mut GalleryState, on: bool| st.form_cb_terms = on)
                .build(k),
        )
        .child(
            Checkbox::new(s.form_cb_newsletter)
                .key("fcb-news")
                .label("Subscribe to release updates")
                .is_disabled(s.focused_disabled)
                .is_invalid(s.focused_invalid)
                .on_change(|st: &mut GalleryState, on: bool| st.form_cb_newsletter = on)
                .build(k),
        )
        .child(
            Checkbox::new(false)
                .key("fcb-disabled")
                .label("Locked organization setting")
                .is_disabled(true)
                .build(k),
        )
}

fn checkboxgroup_demo(s: &GalleryState, k: &Kit) -> El {
    CheckboxGroup::new()
        .key("focused-checkbox-group")
        .label("Enabled modules")
        .description("Select features enabled in rune-heroui.")
        .is_disabled(s.focused_disabled)
        .is_invalid(s.focused_invalid)
        .item(
            CheckboxItem::new("rune_heroui::core", s.form_cb_group[0])
                .key("fcb-core")
                .on_change(|st: &mut GalleryState, on: bool| st.form_cb_group[0] = on),
        )
        .item(
            CheckboxItem::new("rune_heroui::theme", s.form_cb_group[1])
                .key("fcb-theme")
                .on_change(|st: &mut GalleryState, on: bool| st.form_cb_group[1] = on),
        )
        .item(
            CheckboxItem::new("rune_heroui::components", s.form_cb_group[2])
                .key("fcb-components")
                .on_change(|st: &mut GalleryState, on: bool| st.form_cb_group[2] = on),
        )
        .build(k)
}

fn fieldset_demo(s: &GalleryState, k: &Kit) -> El {
    col().w(360.0).max_w_full().child(
        Fieldset::new()
            .key("focused-fieldset")
            .label("Shipping address")
            .surface(true)
            .is_disabled(s.focused_disabled)
            .child(FieldsetLegend::new("Shipping address").build(k))
            .child(FieldsetDescription::new("Where should hardware kits ship?").build(k))
            .child(
                FieldsetFieldGroup::new()
                    .child(
                        Field::new()
                            .label("Street")
                            .is_disabled(s.focused_disabled)
                            .control(
                                Input::new(&s.fieldset_street)
                                    .key("ffset-street")
                                    .label("Street")
                                    .is_disabled(s.focused_disabled)
                                    .is_invalid(s.focused_invalid)
                                    .on_edit(|st: &mut GalleryState| &mut st.fieldset_street)
                                    .build(k),
                            )
                            .build(k),
                    )
                    .child(
                        Field::new()
                            .label("City")
                            .is_disabled(s.focused_disabled)
                            .control(
                                Input::new(&s.fieldset_city)
                                    .key("ffset-city")
                                    .label("City")
                                    .is_disabled(s.focused_disabled)
                                    .is_invalid(s.focused_invalid)
                                    .on_edit(|st: &mut GalleryState| &mut st.fieldset_city)
                                    .build(k),
                            )
                            .build(k),
                    )
                    .build(k),
            )
            .child(
                FieldsetActions::new()
                    .child(
                        Button::new("Cancel")
                            .key("ffset-cancel")
                            .variant(Variant::Tertiary)
                            .size(Size::Sm)
                            .is_disabled(s.focused_disabled)
                            .build(k),
                    )
                    .child(
                        Button::new("Save")
                            .key("ffset-save")
                            .variant(Variant::Primary)
                            .size(Size::Sm)
                            .is_disabled(s.focused_disabled)
                            .is_pending(s.focused_pending)
                            .build(k),
                    )
                    .build(k),
            )
            .build(k),
    )
}

fn form_demo(s: &GalleryState, k: &Kit) -> El {
    let name_err = s
        .form_errors
        .as_ref()
        .and_then(|e| Form::field_error(e, "name"));
    let email_err = s
        .form_errors
        .as_ref()
        .and_then(|e| Form::field_error(e, "email"));
    let terms_err = s
        .form_errors
        .as_ref()
        .and_then(|e| Form::field_error(e, "terms"));

    let mut form_el = Form::new()
        .key("focused-form")
        .is_disabled(s.focused_disabled)
        .validation_errors_opt(s.form_errors.clone())
        .on_submit(|st: &mut GalleryState| st.validate_and_submit_form())
        .child(
            Field::new()
                .key("fform-field-name")
                .label("Display name")
                .is_required(true)
                .is_disabled(s.focused_disabled)
                .error_opt(name_err.as_deref())
                .control(
                    Input::new(&s.form_name)
                        .key("fform-name")
                        .placeholder("Ada Lovelace")
                        .clear_button()
                        .is_disabled(s.focused_disabled)
                        .is_invalid(name_err.is_some() || s.focused_invalid)
                        .on_edit(|st: &mut GalleryState| &mut st.form_name)
                        .build(k),
                )
                .build(k),
        )
        .child(
            Field::new()
                .key("fform-field-email")
                .label("Work email")
                .is_required(true)
                .is_disabled(s.focused_disabled)
                .error_opt(email_err.as_deref())
                .control(
                    Input::new(&s.form_email)
                        .key("fform-email")
                        .placeholder("ada@example.com")
                        .is_disabled(s.focused_disabled)
                        .is_invalid(email_err.is_some() || s.focused_invalid)
                        .on_edit(|st: &mut GalleryState| &mut st.form_email)
                        .build(k),
                )
                .build(k),
        )
        .child(
            Field::new()
                .key("fform-field-terms")
                .is_disabled(s.focused_disabled)
                .error_opt(terms_err.as_deref())
                .control(
                    Checkbox::new(s.form_cb_terms)
                        .key("fform-cb-terms")
                        .label("Accept workspace terms")
                        .is_disabled(s.focused_disabled)
                        .is_invalid(terms_err.is_some() || s.focused_invalid)
                        .on_change(|st: &mut GalleryState, on: bool| st.form_cb_terms = on)
                        .build(k),
                )
                .build(k),
        )
        .child(
            wrap_row("fform-actions", 10.0)
                .child(
                    Button::new("Validate & Submit")
                        .key("fform-submit")
                        .variant(Variant::Primary)
                        .size(Size::Sm)
                        .leading_icon(IconName::Check)
                        .is_disabled(s.focused_disabled)
                        .is_pending(s.focused_pending)
                        .on_press(|st: &mut GalleryState| st.validate_and_submit_form())
                        .build(k),
                )
                .child(
                    Button::new("Clear Errors")
                        .key("fform-clear")
                        .variant(Variant::Secondary)
                        .size(Size::Sm)
                        .is_disabled(s.focused_disabled)
                        .on_press(|st: &mut GalleryState| {
                            st.form_errors = None;
                            st.form_submitted = false;
                        })
                        .build(k),
                ),
        );

    if s.form_submitted {
        form_el = form_el.child(
            Alert::new("Workspace saved")
                .key("fform-success")
                .status(AlertStatus::Success)
                .description(format!(
                    "Validated {} ({}).",
                    s.form_name.text.trim(),
                    s.form_email.text.trim()
                ))
                .build(k),
        );
    }

    col().w(440.0).max_w_full().child(form_el.build(k))
}

fn input_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-input-demo")
        .w(320.0)
        .max_w_full()
        .gap(14.0)
        .child(
            Input::new(&s.form_name)
                .key("finput-primary")
                .placeholder("Ada Lovelace")
                .leading_icon(IconName::User.to_rune_icon())
                .clear_button()
                .is_disabled(s.focused_disabled)
                .is_invalid(s.focused_invalid)
                .on_edit(|st: &mut GalleryState| &mut st.form_name)
                .build(k),
        )
        .child(
            Input::new(&s.form_email)
                .key("finput-secondary")
                .variant(FieldVariant::Secondary)
                .placeholder("ada@example.com")
                .leading_icon(IconName::Mail.to_rune_icon())
                .copy_button()
                .is_disabled(s.focused_disabled)
                .is_invalid(s.focused_invalid)
                .on_edit(|st: &mut GalleryState| &mut st.form_email)
                .build(k),
        )
}

fn inputgroup_demo(s: &GalleryState, k: &Kit) -> El {
    InputGroup::new(&s.form_domain)
        .key("focused-input-group")
        .label("Subdomain")
        .description("Prefix and suffix addons inside one unified field shell.")
        .prefix_text("https://")
        .suffix_text(".runeheroui.dev")
        .width(360.0)
        .is_disabled(s.focused_disabled)
        .is_invalid(s.focused_invalid)
        .on_edit(|st: &mut GalleryState| &mut st.form_domain)
        .build(k)
}

fn inputotp_demo(s: &GalleryState, k: &Kit) -> El {
    InputOtp::new("focused-otp", 6, &s.form_otp)
        .label("One-time passcode")
        .description(if s.form_otp_done {
            "6-digit code captured!"
        } else {
            "Type digits or click any slot to enter code."
        })
        .is_disabled(s.focused_disabled)
        .is_invalid(s.focused_invalid)
        .on_change(|st: &mut GalleryState, value: &str| {
            st.form_otp = value.to_owned();
            st.form_otp_done = value.len() == 6;
        })
        .on_complete(|st: &mut GalleryState, _| {
            st.form_otp_done = true;
        })
        .build(k)
}

fn label_messages_demo(s: &GalleryState, k: &Kit) -> El {
    let invalid = s.form_name.text.trim().is_empty() || s.focused_invalid;
    let mut stack = col()
        .key("focused-label-messages")
        .w(320.0)
        .max_w_full()
        .gap(6.0)
        .child(
            Label::new("Display name")
                .key("flm-label")
                .is_required(true)
                .is_disabled(s.focused_disabled)
                .build(k),
        )
        .child(
            Input::new(&s.form_name)
                .key("flm-input")
                .placeholder("Enter display name…")
                .is_disabled(s.focused_disabled)
                .is_invalid(invalid)
                .clear_button()
                .on_edit(|st: &mut GalleryState| &mut st.form_name)
                .build(k),
        )
        .child(
            Description::new("Shown in workspace reviews and commit history.")
                .key("flm-desc")
                .build(k),
        );
    if invalid {
        stack = stack.child(
            FieldError::new("Display name cannot be empty.")
                .key("flm-error")
                .build(k),
        );
    }
    stack
}

fn listbox_demo(s: &GalleryState, k: &Kit) -> El {
    let list_box = ListBox::new("focused-listbox")
        .label("Workspace modules")
        .selection_mode(SelectionMode::Multiple)
        .selected_keys(s.form_list_selected.iter().cloned())
        .section(
            ListBoxSection::new("Core Modules")
                .item(
                    ListBoxItem::new("core", "rune_heroui::core")
                        .description("Enums, OKLCH math, selection & validation")
                        .icon(IconName::Box)
                        .is_disabled(s.focused_disabled),
                )
                .item(
                    ListBoxItem::new("theme", "rune_heroui::theme")
                        .description("OKLCH semantic tokens & Kit adapter")
                        .icon(IconName::Palette)
                        .is_disabled(s.focused_disabled),
                )
                .item(
                    ListBoxItem::new("components", "rune_heroui::components")
                        .description("Display, buttons, forms, and overlays")
                        .icon(IconName::Layers)
                        .is_disabled(s.focused_disabled),
                ),
        )
        .section(
            ListBoxSection::new("Danger Zone").show_divider(true).item(
                ListBoxItem::new("reset", "Reset defaults")
                    .description("Clear local preferences")
                    .icon(IconName::RotateCcw)
                    .is_destructive(true)
                    .is_disabled(s.focused_disabled),
            ),
        )
        .on_selection_change(|st: &mut GalleryState, next: Vec<SharedString>| {
            st.form_list_selected = next;
        })
        .build(k);

    col()
        .key("focused-listbox-demo")
        .w(360.0)
        .max_w_full()
        .gap(10.0)
        .child(list_box)
        .child(
            Text::new(format!("Selected keys: {:?}", s.form_list_selected))
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
        )
}

fn meter_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-meter-demo")
        .w(320.0)
        .max_w_full()
        .gap(14.0)
        .items_center()
        .child(
            Meter::new(s.form_slider)
                .key("focused-meter")
                .label("Memory usage")
                .thresholds(0.65, 0.85)
                .show_value_label(true)
                .build(k),
        )
        .child(
            row()
                .gap(8.0)
                .center()
                .child(
                    Button::new("35%")
                        .key("fmeter-35")
                        .variant(Variant::Secondary)
                        .size(Size::Sm)
                        .on_press(|st: &mut GalleryState| st.form_slider = 35.0)
                        .build(k),
                )
                .child(
                    Button::new("72%")
                        .key("fmeter-72")
                        .variant(Variant::Secondary)
                        .size(Size::Sm)
                        .on_press(|st: &mut GalleryState| st.form_slider = 72.0)
                        .build(k),
                )
                .child(
                    Button::new("92%")
                        .key("fmeter-92")
                        .variant(Variant::DangerSoft)
                        .size(Size::Sm)
                        .on_press(|st: &mut GalleryState| st.form_slider = 92.0)
                        .build(k),
                ),
        )
}

fn numberfield_demo(s: &GalleryState, k: &Kit) -> El {
    NumberField::new(&s.form_qty)
        .key("focused-number-field")
        .label("Worker threads")
        .description("Integer stepper clamped to 1..=64.")
        .range(1.0..=64.0)
        .integer()
        .stepper(true)
        .width(Some(200.0))
        .is_disabled(s.focused_disabled)
        .is_invalid(s.focused_invalid)
        .on_edit(|st: &mut GalleryState| &mut st.form_qty)
        .build(k)
}

fn progressbar_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-progressbar-demo")
        .w(320.0)
        .max_w_full()
        .gap(14.0)
        .items_center()
        .child(
            ProgressBar::new(s.form_slider)
                .key("focused-progress")
                .label("Build progress")
                .show_value_label(true)
                .color(Color::Accent)
                .build(k),
        )
        .child(
            ProgressBar::indeterminate()
                .key("focused-progress-indet")
                .label("Syncing theme tokens…")
                .size(Size::Sm)
                .color(Color::Accent)
                .build(k),
        )
        .child(
            row()
                .gap(8.0)
                .center()
                .child(
                    Button::new("-15%")
                        .key("fpb-dec")
                        .variant(Variant::Secondary)
                        .size(Size::Sm)
                        .on_press(|st: &mut GalleryState| {
                            st.form_slider = (st.form_slider - 15.0).max(0.0);
                        })
                        .build(k),
                )
                .child(
                    Button::new("+15%")
                        .key("fpb-inc")
                        .variant(Variant::Primary)
                        .size(Size::Sm)
                        .on_press(|st: &mut GalleryState| {
                            st.form_slider = (st.form_slider + 15.0).min(100.0);
                        })
                        .build(k),
                ),
        )
}

fn radiogroup_demo(s: &GalleryState, k: &Kit) -> El {
    RadioGroup::new()
        .key("focused-radio-group")
        .label("Release channel")
        .description("Pick your update cadence.")
        .color(Color::Accent)
        .is_disabled(s.focused_disabled)
        .is_invalid(s.focused_invalid)
        .item(
            RadioItem::new("Starter", s.form_radio_plan == "starter")
                .key("fradio-starter")
                .description("Quarterly stable builds")
                .on_select(|st: &mut GalleryState| st.form_radio_plan = "starter"),
        )
        .item(
            RadioItem::new("Pro", s.form_radio_plan == "pro")
                .key("fradio-pro")
                .description("Monthly releases with parity checks")
                .on_select(|st: &mut GalleryState| st.form_radio_plan = "pro"),
        )
        .item(
            RadioItem::new("Nightly", s.form_radio_plan == "nightly")
                .key("fradio-nightly")
                .description("Latest Rune commits")
                .on_select(|st: &mut GalleryState| st.form_radio_plan = "nightly"),
        )
        .build(k)
}

fn searchfield_demo(s: &GalleryState, k: &Kit) -> El {
    col().w(300.0).max_w_full().child(
        SearchField::new(&s.search_query)
            .key("focused-search-field")
            .label("Search docs")
            .placeholder("Search components…")
            .description("Press Escape or × to clear.")
            .is_disabled(s.focused_disabled)
            .is_invalid(s.focused_invalid)
            .on_edit(|st: &mut GalleryState| &mut st.search_query)
            .build(k),
    )
}

fn slider_demo(s: &GalleryState, k: &Kit) -> El {
    col().w(340.0).max_w_full().child(
        Slider::new("focused-slider", s.form_slider)
            .range(0.0..=100.0)
            .step(1.0)
            .label("Allocation level")
            .format_value(|v| format!("{v:.0}%"))
            .color(Color::Accent)
            .is_disabled(s.focused_disabled)
            .on_change(|st: &mut GalleryState, val: f32| st.form_slider = val)
            .build(k),
    )
}

fn switch_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-switch-demo")
        .gap(14.0)
        .items_start()
        .child(
            Switch::new(s.form_switch_on)
                .key("fswitch-main")
                .label("Enable live preview")
                .description("Rebuild tokens immediately when editing presets.")
                .color(Color::Accent)
                .is_disabled(s.focused_disabled)
                .on_change(|st: &mut GalleryState, on: bool| st.form_switch_on = on)
                .build(k),
        )
        .child(
            Switch::new(s.form_switch_beta)
                .key("fswitch-beta")
                .label("Vibrant palette")
                .color(Color::Success)
                .is_disabled(s.focused_disabled)
                .on_change(|st: &mut GalleryState, on: bool| st.form_switch_beta = on)
                .build(k),
        )
        .child(
            Switch::new(false)
                .key("fswitch-disabled")
                .label("Locked enterprise policy")
                .is_disabled(true)
                .build(k),
        )
}

fn textarea_demo(s: &GalleryState, k: &Kit) -> El {
    col().w(420.0).max_w_full().child(
        TextArea::new(&s.form_bio)
            .key("focused-textarea")
            .label("Project notes")
            .description("Auto-growing multi-line text area.")
            .auto_grow(3, 6)
            .is_disabled(s.focused_disabled)
            .is_invalid(s.focused_invalid)
            .on_edit(|st: &mut GalleryState| &mut st.form_bio)
            .build(k),
    )
}

fn textfield_demo(s: &GalleryState, k: &Kit) -> El {
    let invalid = s.form_name.text.trim().is_empty() || s.focused_invalid;
    col().w(320.0).max_w_full().child(
        Field::new()
            .key("focused-textfield")
            .label("Display name")
            .description("Shown in workspace reviews and logs.")
            .is_required(true)
            .is_disabled(s.focused_disabled)
            .error_opt(invalid.then_some("Display name is required."))
            .control(
                Input::new(&s.form_name)
                    .key("ftextfield-input")
                    .placeholder("Ada Lovelace")
                    .leading_icon(IconName::User.to_rune_icon())
                    .clear_button()
                    .is_disabled(s.focused_disabled)
                    .is_invalid(invalid)
                    .on_edit(|st: &mut GalleryState| &mut st.form_name)
                    .build(k),
            )
            .build(k),
    )
}
