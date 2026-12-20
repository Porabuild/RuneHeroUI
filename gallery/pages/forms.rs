//! Forms page: Switch, Checkbox, RadioGroup, Slider, ProgressBar, Meter, Input, TextArea,
//! InputGroup, InputOtp, NumberField, Field, Form, and ListBox.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Alert, AlertStatus, Button, Checkbox, CheckboxGroup, CheckboxItem, Color, Field, FieldVariant,
    Fieldset, FieldsetActions, FieldsetDescription, FieldsetFieldGroup, FieldsetLegend, Form,
    IconName, Input, InputGroup, InputOtp, ListBox, ListBoxItem, ListBoxSection, Meter,
    NumberField, ProgressBar, RadioGroup, RadioItem, SearchField, SelectionMode, SharedString,
    Size, Slider, Switch, Text, TextArea, TextColor, TextSize, Variant,
};

use crate::state::GalleryState;
use crate::ui::{page_header, section_card, wrap_row};

pub fn view(s: &GalleryState, k: &Kit) -> El {
    let toggles_card = toggles_card(s, k);
    let meters_card = meters_card(s, k);
    let search_fieldset_card = search_fieldset_card(s, k);
    let (form_card, listbox_card) = input_cards(s, k);

    col()
        .key("page-forms")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "forms-header",
            "Forms & Data Entry",
            "Accessible form primitives, sliders, meters, search, fieldset, OTP, and validation.",
            k,
        ))
        .child(toggles_card)
        .child(meters_card)
        .child(search_fieldset_card)
        .child(form_card)
        .child(listbox_card)
}

fn toggles_card(s: &GalleryState, k: &Kit) -> El {
    let toggles_row = row()
        .key("forms-toggles-grid")
        .w_full()
        .gap(28.0)
        .flex_wrap()
        .child(
            col()
                .gap(12.0)
                .child(
                    Switch::new(s.form_switch_on)
                        .key("form-switch-main")
                        .label("Enable live preview")
                        .description("Rebuild tokens immediately when editing presets.")
                        .color(Color::Accent)
                        .on_change(|st: &mut GalleryState, on: bool| st.form_switch_on = on)
                        .build(k),
                )
                .child(
                    Switch::new(s.form_switch_beta)
                        .key("form-switch-beta")
                        .label("Vibrant palette")
                        .color(Color::Success)
                        .on_change(|st: &mut GalleryState, on: bool| st.form_switch_beta = on)
                        .build(k),
                )
                .child(
                    Switch::new(false)
                        .key("form-switch-disabled")
                        .label("Locked enterprise policy")
                        .is_disabled(true)
                        .build(k),
                ),
        )
        .child(
            CheckboxGroup::new()
                .key("form-checkbox-group")
                .label("Enabled modules")
                .description("Select features enabled in rune-heroui.")
                .item(
                    CheckboxItem::new("rune_heroui::core", s.form_cb_group[0])
                        .key("cb-core")
                        .on_change(|st: &mut GalleryState, on: bool| st.form_cb_group[0] = on),
                )
                .item(
                    CheckboxItem::new("rune_heroui::theme", s.form_cb_group[1])
                        .key("cb-theme")
                        .on_change(|st: &mut GalleryState, on: bool| st.form_cb_group[1] = on),
                )
                .item(
                    CheckboxItem::new("rune_heroui::components", s.form_cb_group[2])
                        .key("cb-components")
                        .on_change(|st: &mut GalleryState, on: bool| st.form_cb_group[2] = on),
                )
                .build(k),
        )
        .child(
            RadioGroup::new()
                .key("form-radio-group")
                .label("Release channel")
                .description("Pick your update cadence.")
                .color(Color::Accent)
                .item(
                    RadioItem::new("Starter", s.form_radio_plan == "starter")
                        .key("radio-starter")
                        .description("Quarterly stable builds")
                        .on_select(|st: &mut GalleryState| st.form_radio_plan = "starter"),
                )
                .item(
                    RadioItem::new("Pro", s.form_radio_plan == "pro")
                        .key("radio-pro")
                        .description("Monthly releases with parity checks")
                        .on_select(|st: &mut GalleryState| st.form_radio_plan = "pro"),
                )
                .item(
                    RadioItem::new("Nightly", s.form_radio_plan == "nightly")
                        .key("radio-nightly")
                        .description("Latest Rune commits")
                        .on_select(|st: &mut GalleryState| st.form_radio_plan = "nightly"),
                )
                .build(k),
        );

    section_card(
        "forms-toggles-card",
        "Switch, CheckboxGroup & RadioGroup",
        "Boolean and single-choice controls built on rune-kit with HeroUI v3 styling.",
        toggles_row,
        k,
    )
}

fn meters_card(s: &GalleryState, k: &Kit) -> El {
    section_card(
        "forms-meters-card",
        "Slider, ProgressBar & Meter",
        "Drag the slider to update determinate progress bars, ring indicator, and threshold meter live.",
        col()
            .w_full()
            .gap(16.0)
            .child(
                Slider::new("form-slider", s.form_slider)
                    .range(0.0..=100.0)
                    .step(1.0)
                    .label("Allocation level")
                    .format_value(|v| format!("{v:.0}%"))
                    .color(Color::Accent)
                    .on_change(|st: &mut GalleryState, val: f32| st.form_slider = val)
                    .build(k),
            )
            .child(
                row()
                    .w_full()
                    .gap(20.0)
                    .flex_wrap()
                    .center_y()
                    .child(
                        col()
                            .w(280.0)
                            .gap(10.0)
                            .child(
                                ProgressBar::new(s.form_slider)
                                    .key("form-progress")
                                    .label("Build progress")
                                    .show_value_label(true)
                                    .color(Color::Accent)
                                    .build(k),
                            )
                            .child(
                                ProgressBar::indeterminate()
                                    .key("form-progress-indet")
                                    .label("Syncing theme tokens…")
                                    .size(Size::Sm)
                                    .color(Color::Accent)
                                    .build(k),
                            ),
                    )
                    .child(
                        ProgressBar::new(s.form_slider)
                            .key("form-progress-circle")
                            .circle(true)
                            .circle_size(52.0)
                            .label("Completion")
                            .color(Color::Success)
                            .build(k),
                    )
                    .child(
                        col().w(260.0).child(
                            Meter::new(s.form_slider)
                                .key("form-meter")
                                .label("Memory usage")
                                .thresholds(0.65, 0.85)
                                .show_value_label(true)
                                .build(k),
                        ),
                    ),
            ),
        k,
    )
}

fn search_fieldset_card(s: &GalleryState, k: &Kit) -> El {
    section_card(
        "forms-search-fieldset-card",
        "SearchField & Fieldset",
        "Clearable search box with Escape support and structured fieldset grouping.",
        row()
            .w_full()
            .gap(24.0)
            .flex_wrap()
            .child(
                col().w(280.0).child(
                    SearchField::new(&s.search_query)
                        .key("forms-search-field")
                        .label("Search docs")
                        .placeholder("Search components…")
                        .description("Press Escape or × to clear.")
                        .on_edit(|st: &mut GalleryState| &mut st.search_query)
                        .build(k),
                ),
            )
            .child(
                col().w(340.0).child(
                    Fieldset::new()
                        .key("forms-fieldset")
                        .label("Shipping address")
                        .surface(true)
                        .child(FieldsetLegend::new("Shipping address").build(k))
                        .child(
                            FieldsetDescription::new("Where should hardware kits ship?").build(k),
                        )
                        .child(
                            FieldsetFieldGroup::new()
                                .child(
                                    Field::new()
                                        .label("Street")
                                        .control(
                                            Input::new(&s.fieldset_street)
                                                .key("fieldset-street")
                                                .label("Street")
                                                .on_edit(|st: &mut GalleryState| {
                                                    &mut st.fieldset_street
                                                })
                                                .build(k),
                                        )
                                        .build(k),
                                )
                                .child(
                                    Field::new()
                                        .label("City")
                                        .control(
                                            Input::new(&s.fieldset_city)
                                                .key("fieldset-city")
                                                .label("City")
                                                .on_edit(|st: &mut GalleryState| {
                                                    &mut st.fieldset_city
                                                })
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
                                        .key("fieldset-cancel")
                                        .variant(Variant::Tertiary)
                                        .size(Size::Sm)
                                        .build(k),
                                )
                                .child(
                                    Button::new("Save")
                                        .key("fieldset-save")
                                        .variant(Variant::Primary)
                                        .size(Size::Sm)
                                        .build(k),
                                )
                                .build(k),
                        )
                        .build(k),
                ),
            ),
        k,
    )
}

/// Above-the-fold view showing `Field`, `Input`, `TextArea`, `InputGroup`, `InputOtp`, `NumberField`, `Form`, and `ListBox`.
pub fn view_inputs(s: &GalleryState, k: &Kit) -> El {
    let (form_card, listbox_card) = input_cards(s, k);

    col()
        .key("page-forms-inputs")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "forms-inputs-header",
            "Inputs, OTP, Form & ListBox",
            "Text entry, addon groups, numeric steppers, OTP slots, validation, and list selection.",
            k,
        ))
        .child(form_card)
        .child(listbox_card)
}

fn input_cards(s: &GalleryState, k: &Kit) -> (El, El) {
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
        .key("gallery-demo-form")
        .validation_errors_opt(s.form_errors.clone())
        .on_submit(|st: &mut GalleryState| st.validate_and_submit_form())
        .child(
            row()
                .w_full()
                .gap(16.0)
                .flex_wrap()
                .child(
                    col().w(300.0).child(
                        Field::new()
                            .key("field-name")
                            .label("Display name")
                            .description("Shown in workspace reviews and logs.")
                            .is_required(true)
                            .error_opt(name_err.as_deref())
                            .control(
                                Input::new(&s.form_name)
                                    .key("form-input-name")
                                    .placeholder("Ada Lovelace")
                                    .leading_icon(IconName::User.to_rune_icon())
                                    .clear_button()
                                    .is_invalid(name_err.is_some())
                                    .on_edit(|st: &mut GalleryState| &mut st.form_name)
                                    .build(k),
                            )
                            .build(k),
                    ),
                )
                .child(
                    col().w(300.0).child(
                        Field::new()
                            .key("field-email")
                            .label("Work email")
                            .description("Used for build notifications.")
                            .is_required(true)
                            .error_opt(email_err.as_deref())
                            .control(
                                Input::new(&s.form_email)
                                    .key("form-input-email")
                                    .variant(FieldVariant::Secondary)
                                    .placeholder("ada@example.com")
                                    .leading_icon(IconName::Mail.to_rune_icon())
                                    .copy_button()
                                    .is_invalid(email_err.is_some())
                                    .on_edit(|st: &mut GalleryState| &mut st.form_email)
                                    .build(k),
                            )
                            .build(k),
                    ),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(16.0)
                .flex_wrap()
                .items_start()
                .child(
                    col().w(340.0).child(
                        Field::new()
                            .key("field-subdomain")
                            .label("Subdomain")
                            .description("Prefix and suffix addons inside one unified field shell.")
                            .control(
                                InputGroup::new(&s.form_domain)
                                    .key("form-input-group")
                                    .label("Subdomain")
                                    .description(
                                        "Prefix and suffix addons inside one unified field shell.",
                                    )
                                    .prefix_text("https://")
                                    .suffix_text(".runeheroui.dev")
                                    .width(340.0)
                                    .on_edit(|st: &mut GalleryState| &mut st.form_domain)
                                    .build(k),
                            )
                            .build(k),
                    ),
                )
                .child(
                    col().w(200.0).child(
                        Field::new()
                            .key("field-qty")
                            .label("Worker threads")
                            .description("Integer stepper clamped to 1..=64.")
                            .control(
                                NumberField::new(&s.form_qty)
                                    .key("form-number-field")
                                    .label("Worker threads")
                                    .description("Integer stepper clamped to 1..=64.")
                                    .range(1.0..=64.0)
                                    .integer()
                                    .stepper(true)
                                    .width(Some(180.0))
                                    .on_edit(|st: &mut GalleryState| &mut st.form_qty)
                                    .build(k),
                            )
                            .build(k),
                    ),
                ),
        )
        .child(
            TextArea::new(&s.form_bio)
                .key("form-textarea")
                .label("Project notes")
                .description("Auto-growing multi-line text area.")
                .auto_grow(2, 5)
                .on_edit(|st: &mut GalleryState| &mut st.form_bio)
                .build(k),
        )
        .child(
            InputOtp::new("form-otp", 6, &s.form_otp)
                .label("One-time passcode")
                .description(if s.form_otp_done {
                    "6-digit code captured!"
                } else {
                    "Type digits or click any slot to enter code."
                })
                .on_change(|st: &mut GalleryState, value: &str| {
                    st.form_otp = value.to_owned();
                    st.form_otp_done = value.len() == 6;
                })
                .on_complete(|st: &mut GalleryState, _| {
                    st.form_otp_done = true;
                })
                .build(k),
        )
        .child(
            Field::new()
                .key("field-terms")
                .error_opt(terms_err.as_deref())
                .control(
                    Checkbox::new(s.form_cb_terms)
                        .key("form-cb-terms")
                        .label("Accept workspace terms")
                        .is_invalid(terms_err.is_some())
                        .on_change(|st: &mut GalleryState, on: bool| {
                            st.form_cb_terms = on;
                        })
                        .build(k),
                )
                .build(k),
        )
        .child(
            wrap_row("form-submit-row", 10.0)
                .child(
                    Button::new("Validate & Submit")
                        .key("form-submit-btn")
                        .variant(Variant::Primary)
                        .leading_icon(IconName::Check)
                        .on_press(|st: &mut GalleryState| st.validate_and_submit_form())
                        .build(k),
                )
                .child(
                    Button::new("Clear Errors")
                        .key("form-clear-btn")
                        .variant(Variant::Secondary)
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
                .key("form-success-alert")
                .status(AlertStatus::Success)
                .description(format!(
                    "Validated profile for {} ({}).",
                    s.form_name.text.trim(),
                    s.form_email.text.trim()
                ))
                .build(k),
        );
    }

    let form_card = section_card(
        "forms-validation-card",
        "Fields, Inputs, OTP, NumberField & Form Validation",
        "Clear Name or Email (or uncheck Terms) and press Submit to trigger ValidationErrors routing.",
        form_el.build(k),
        k,
    );

    let list_box = ListBox::new("form-listbox")
        .label("Workspace modules")
        .selection_mode(SelectionMode::Multiple)
        .selected_keys(s.form_list_selected.iter().cloned())
        .section(
            ListBoxSection::new("Core Modules")
                .item(
                    ListBoxItem::new("core", "rune_heroui::core")
                        .description("Enums, OKLCH math, selection & validation")
                        .icon(IconName::Box),
                )
                .item(
                    ListBoxItem::new("theme", "rune_heroui::theme")
                        .description("OKLCH semantic tokens & Kit adapter")
                        .icon(IconName::Palette),
                )
                .item(
                    ListBoxItem::new("components", "rune_heroui::components")
                        .description("Display, buttons, forms, and overlays")
                        .icon(IconName::Layers),
                ),
        )
        .section(
            ListBoxSection::new("Danger Zone").show_divider(true).item(
                ListBoxItem::new("reset", "Reset defaults")
                    .description("Clear local preferences")
                    .icon(IconName::RotateCcw)
                    .is_destructive(true),
            ),
        )
        .on_selection_change(|st: &mut GalleryState, next: Vec<SharedString>| {
            st.form_list_selected = next;
        })
        .build(k);

    let listbox_card = section_card(
        "forms-listbox-card",
        "ListBox",
        "Multi-select accessible listbox with sections, descriptions, icons, and destructive styling.",
        col().w_full().gap(10.0).child(list_box).child(
            Text::new(format!("Selected keys: {:?}", s.form_list_selected))
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
        ),
        k,
    );

    (form_card, listbox_card)
}
