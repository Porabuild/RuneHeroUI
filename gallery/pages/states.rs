//! States page: side-by-side matrix of forced interaction and validation states.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Button, Checkbox, Chip, ChipVariant, CloseButton, Color, Disclosure, IconName, Input,
    InputGroup, Link, LinkUnderline, RadioGroup, RadioItem, Select, SelectOption, Size, Slider,
    State, Switch, Text, TextColor, TextSize, TextWeight, ToggleButton, Variant,
};

use crate::state::GalleryState;
use crate::ui::{page_header, section_card, wrap_row};

const STATES: [(&str, State); 5] = [
    ("Rest", State::Rest),
    ("Hover", State::Hover),
    ("Pressed", State::Pressed),
    ("Focus", State::Focus),
    ("Disabled", State::Disabled),
];

fn labeled_cell(key: String, label: &str, control: El, k: &Kit) -> El {
    col()
        .key(key)
        .gap(3.0)
        .child(
            Text::new(label)
                .size(TextSize::Xs)
                .weight(TextWeight::Medium)
                .color(TextColor::Muted)
                .build(k),
        )
        .child(control)
}

fn state_row(key: &str, title: &str, items: impl IntoIterator<Item = El>, k: &Kit) -> El {
    col()
        .key(key)
        .w_full()
        .gap(5.0)
        .child(
            Text::new(title)
                .size(TextSize::Sm)
                .weight(TextWeight::Semibold)
                .build(k),
        )
        .child(wrap_row(&format!("{key}-cells"), 16.0).children(items))
}

pub fn view(s: &GalleryState, k: &Kit) -> El {
    let mut button_cells: Vec<El> = STATES
        .into_iter()
        .map(|(name, st)| {
            labeled_cell(
                format!("cell-btn-{name}"),
                name,
                Button::new("Button")
                    .key(format!("state-btn-{name}"))
                    .variant(Variant::Primary)
                    .size(Size::Sm)
                    .state(st)
                    .build(k),
                k,
            )
        })
        .collect();
    button_cells.push(labeled_cell(
        "cell-btn-Pending".to_owned(),
        "Pending",
        Button::new("Saving…")
            .key("state-btn-Pending")
            .variant(Variant::Primary)
            .size(Size::Sm)
            .is_pending(true)
            .build(k),
        k,
    ));

    let close_cells = STATES.into_iter().map(|(name, st)| {
        labeled_cell(
            format!("cell-close-{name}"),
            name,
            CloseButton::new()
                .key(format!("state-close-{name}"))
                .variant(Variant::Tertiary)
                .size(Size::Md)
                .state(st)
                .build(k),
            k,
        )
    });

    let mut toggle_cells: Vec<El> = STATES
        .into_iter()
        .map(|(name, st)| {
            labeled_cell(
                format!("cell-toggle-{name}"),
                name,
                ToggleButton::new("Pin")
                    .key(format!("state-toggle-{name}"))
                    .leading_icon(IconName::Pin)
                    .size(Size::Sm)
                    .state(st)
                    .build(k),
                k,
            )
        })
        .collect();
    toggle_cells.push(labeled_cell(
        "cell-toggle-Selected".to_owned(),
        "Selected",
        ToggleButton::new("Pinned")
            .key("state-toggle-Selected")
            .leading_icon(IconName::Pin)
            .size(Size::Sm)
            .is_selected(true)
            .build(k),
        k,
    ));

    let buttons_card = section_card(
        "states-buttons-card",
        "Buttons & Triggers",
        "Forced State::{Rest, Hover, Pressed, Focus, Disabled} plus Pending and Selected variants.",
        col()
            .w_full()
            .gap(10.0)
            .child(state_row(
                "row-state-btn",
                "Button (Primary)",
                button_cells,
                k,
            ))
            .child(state_row("row-state-close", "CloseButton", close_cells, k))
            .child(state_row(
                "row-state-toggle",
                "ToggleButton",
                toggle_cells,
                k,
            )),
        k,
    );

    let switch_cells = STATES.into_iter().map(|(name, st)| {
        labeled_cell(
            format!("cell-switch-{name}"),
            name,
            Switch::new(true)
                .key(format!("state-switch-{name}"))
                .label("Sync")
                .size(Size::Sm)
                .state(st)
                .build(k),
            k,
        )
    });

    let mut checkbox_cells: Vec<El> = STATES
        .into_iter()
        .map(|(name, st)| {
            labeled_cell(
                format!("cell-cb-{name}"),
                name,
                Checkbox::new(true)
                    .key(format!("state-cb-{name}"))
                    .label("Checked")
                    .size(Size::Sm)
                    .state(st)
                    .build(k),
                k,
            )
        })
        .collect();
    checkbox_cells.push(labeled_cell(
        "cell-cb-Invalid".to_owned(),
        "Invalid",
        Checkbox::new(false)
            .key("state-cb-Invalid")
            .label("Terms")
            .size(Size::Sm)
            .is_invalid(true)
            .build(k),
        k,
    ));

    let radio_group = RadioGroup::new()
        .key("state-radio-group")
        .label("RadioItem")
        .horizontal()
        .gap(18.0)
        .items(STATES.into_iter().map(|(name, st)| {
            RadioItem::new(name, true)
                .key(format!("state-radio-{name}"))
                .state(st)
        }))
        .build(k);

    let slider_cells = STATES.into_iter().map(|(name, st)| {
        labeled_cell(
            format!("cell-slider-{name}"),
            name,
            Slider::new(format!("state-slider-{name}"), s.state_slider)
                .range(0.0..=100.0)
                .width(148.0)
                .hide_label()
                .show_output(false)
                .color(Color::Accent)
                .size(Size::Sm)
                .state(st)
                .build(k),
            k,
        )
    });

    let choices_card = section_card(
        "states-choices-card",
        "Switches, Checkboxes, Radios & Sliders",
        "Forced states across boolean, single-choice, and continuous range controls.",
        col()
            .w_full()
            .gap(10.0)
            .child(state_row("row-state-switch", "Switch", switch_cells, k))
            .child(state_row("row-state-cb", "Checkbox", checkbox_cells, k))
            .child(radio_group)
            .child(state_row("row-state-slider", "Slider", slider_cells, k)),
        k,
    );

    let mut input_cells: Vec<El> = STATES
        .into_iter()
        .map(|(name, st)| {
            labeled_cell(
                format!("cell-input-{name}"),
                name,
                Input::new(&s.state_input_edit)
                    .key(format!("state-input-{name}"))
                    .width(Some(140.0))
                    .size(Size::Sm)
                    .state(st)
                    .build(k),
                k,
            )
        })
        .collect();
    input_cells.push(labeled_cell(
        "cell-input-Invalid".to_owned(),
        "Invalid",
        Input::new(&s.state_input_edit)
            .key("state-input-Invalid")
            .width(Some(140.0))
            .size(Size::Sm)
            .is_invalid(true)
            .build(k),
        k,
    ));

    let mut group_cells: Vec<El> = STATES
        .into_iter()
        .map(|(name, st)| {
            labeled_cell(
                format!("cell-group-{name}"),
                name,
                InputGroup::new(&s.state_group_edit)
                    .key(format!("state-group-{name}"))
                    .prefix_text("@")
                    .width(140.0)
                    .size(Size::Sm)
                    .state(st)
                    .build(k),
                k,
            )
        })
        .collect();
    group_cells.push(labeled_cell(
        "cell-group-Invalid".to_owned(),
        "Invalid",
        InputGroup::new(&s.state_group_edit)
            .key("state-group-Invalid")
            .prefix_text("@")
            .width(140.0)
            .size(Size::Sm)
            .is_invalid(true)
            .build(k),
        k,
    ));

    let mut dummy_layer = Vec::new();
    let select_cells = [
        labeled_cell(
            "cell-select-Rest".to_owned(),
            "Rest",
            Select::new("state-select-Rest")
                .placeholder("Choose")
                .width(160.0)
                .size(Size::Sm)
                .option(SelectOption::new("a", "Option A"))
                .build(k, &mut dummy_layer),
            k,
        ),
        labeled_cell(
            "cell-select-Invalid".to_owned(),
            "Invalid",
            Select::new("state-select-Invalid")
                .placeholder("Choose")
                .width(160.0)
                .size(Size::Sm)
                .invalid(true)
                .option(SelectOption::new("a", "Option A"))
                .build(k, &mut dummy_layer),
            k,
        ),
        labeled_cell(
            "cell-select-Disabled".to_owned(),
            "Disabled",
            Select::new("state-select-Disabled")
                .placeholder("Choose")
                .width(160.0)
                .size(Size::Sm)
                .disabled(true)
                .option(SelectOption::new("a", "Option A"))
                .build(k, &mut dummy_layer),
            k,
        ),
    ];

    let fields_card = section_card(
        "states-fields-card",
        "Inputs & Select",
        "Input and InputGroup support full State; Select exposes Rest, Invalid, and Disabled.",
        col()
            .w_full()
            .gap(10.0)
            .child(state_row("row-state-input", "Input", input_cells, k))
            .child(state_row("row-state-group", "InputGroup", group_cells, k))
            .child(state_row(
                "row-state-select",
                "Select (no .state(State) API)",
                select_cells,
                k,
            )),
        k,
    );

    let disclosure_cells = STATES.into_iter().map(|(name, st)| {
        labeled_cell(
            format!("cell-disc-{name}"),
            name,
            Disclosure::new(format!("state-disc-{name}"), "Details")
                .size(Size::Sm)
                .state(st)
                .build(k),
            k,
        )
    });

    let link_cells = STATES.into_iter().map(|(name, st)| {
        labeled_cell(
            format!("cell-link-{name}"),
            name,
            Link::new("Docs link")
                .key(format!("state-link-{name}"))
                .color(Color::Accent)
                .underline(LinkUnderline::Hover)
                .size(Size::Sm)
                .state(st)
                .build(k),
            k,
        )
    });

    let chip_cells = [
        labeled_cell(
            "cell-chip-Rest".to_owned(),
            "Rest (Soft)",
            Chip::new("Active")
                .key("state-chip-Rest")
                .variant(ChipVariant::Soft)
                .color(Color::Accent)
                .size(Size::Sm)
                .build(k),
            k,
        ),
        labeled_cell(
            "cell-chip-Primary".to_owned(),
            "Primary",
            Chip::new("Active")
                .key("state-chip-Primary")
                .variant(ChipVariant::Primary)
                .color(Color::Accent)
                .size(Size::Sm)
                .build(k),
            k,
        ),
        labeled_cell(
            "cell-chip-Secondary".to_owned(),
            "Secondary",
            Chip::new("Neutral")
                .key("state-chip-Secondary")
                .variant(ChipVariant::Secondary)
                .size(Size::Sm)
                .build(k),
            k,
        ),
        labeled_cell(
            "cell-chip-Disabled".to_owned(),
            "Disabled",
            Chip::new("Disabled")
                .key("state-chip-Disabled")
                .variant(ChipVariant::Soft)
                .color(Color::Accent)
                .size(Size::Sm)
                .is_disabled(true)
                .build(k),
            k,
        ),
    ];

    let nav_misc_card = section_card(
        "states-misc-card",
        "Disclosure, Link & Chip",
        "Forced states for Disclosure and Link; Chip exposes Rest/Disabled and variants (no .state(State) API).",
        col()
            .w_full()
            .gap(10.0)
            .child(state_row(
                "row-state-disc",
                "Disclosure",
                disclosure_cells,
                k,
            ))
            .child(state_row("row-state-link", "Link", link_cells, k))
            .child(state_row("row-state-chip", "Chip", chip_cells, k)),
        k,
    );

    col()
        .key("page-states")
        .w_full()
        .gap(12.0)
        .child(page_header(
            "states-header",
            "Interaction States",
            "Side-by-side forced states matrix across core RuneHeroUI controls.",
            k,
        ))
        .child(row().w_full().child(buttons_card))
        .child(choices_card)
        .child(fields_card)
        .child(nav_misc_card)
}
