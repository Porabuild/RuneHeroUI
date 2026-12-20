//! Overlays page: Modal, AlertDialog, Drawer, Popover, Tooltip, HoverCard, Dropdown, Select,
//! ComboBox, ToastRegion triggers, and CommandPalette trigger.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Alert, AlertDialog, AlertStatus, Autocomplete, AutocompleteOption, Avatar, Backdrop, Button,
    Color, ComboBox, ComboBoxOption, Drawer, DrawerSide, Dropdown, DropdownItem, DropdownSection,
    HoverCard, IconName, Modal, ModalSize, Placement, Popover, Select, SelectOption, Size, Text,
    TextColor, TextSize, TextWeight, Tooltip, Variant,
};

use crate::state::GalleryState;
use crate::ui::{page_header, section_card, wrap_row};

pub fn render_component(slug: &str, s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> Option<El> {
    match slug {
        "modal" | "alertdialog" | "drawer" => Some(dialogs_card(s, k, layer)),
        "popover" | "tooltip" | "hovercard" | "dropdown" => Some(anchored_card(s, k, layer)),
        "select" | "combobox" | "autocomplete" => Some(pickers_card(s, k, layer)),
        "toast" | "commandpalette" => Some(toasts_card(k)),
        _ => None,
    }
}

pub fn view(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let status_banner = Alert::new("Overlay layer status")
        .key("overlays-status-alert")
        .status(AlertStatus::Default)
        .description(&s.overlay_last_event)
        .build(k);

    let dialogs_card = dialogs_card(s, k, layer);
    let anchored_card = anchored_card(s, k, layer);
    let pickers_card = pickers_card(s, k, layer);
    let toasts_card = toasts_card(k);

    col()
        .key("page-overlays")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "overlays-header",
            "Overlays & Layers",
            "Every overlay renders cleanly via layer: Vec<El> passed into rune_heroui::kit::root(body, layer).",
            k,
        ))
        .child(status_banner)
        .child(dialogs_card)
        .child(anchored_card)
        .child(pickers_card)
        .child(toasts_card)
}

fn dialogs_card(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let modal_trigger = Modal::new("demo-modal")
        .open(s.modal_open)
        .size(ModalSize::Md)
        .backdrop(Backdrop::Blur)
        .title("Edit Workspace Settings")
        .description("Modals render into the root overlay layer with backdrop blur and Escape dismissal.")
        .body(
            col()
                .w_full()
                .gap(10.0)
                .child(
                    Text::new(
                        "All focus return, outside-click scrim dismissal, and ARIA dialog attributes are delegated to rune_headless::Dialog.",
                    )
                    .size(TextSize::Sm)
                    .color(TextColor::Muted)
                    .wrap(true)
                    .build(k),
                )
                .child(
                    Text::new("Press Escape, click outside, or use the footer button to close.")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                ),
        )
        .footer(
            row()
                .gap(8.0)
                .child(
                    Button::new("Cancel")
                        .key("modal-cancel-btn")
                        .variant(Variant::Tertiary)
                        .on_press(|st: &mut GalleryState| {
                            st.modal_open = false;
                            st.overlay_last_event = "Modal cancelled".to_owned();
                        })
                        .build(k),
                )
                .child(
                    Button::new("Save Changes")
                        .key("modal-save-btn")
                        .variant(Variant::Primary)
                        .on_press(|st: &mut GalleryState| {
                            st.modal_open = false;
                            st.overlay_last_event = "Modal saved changes".to_owned();
                        })
                        .build(k),
                ),
        )
        .trigger(
            Button::new("Open Modal")
                .key("trigger-modal")
                .variant(Variant::Primary)
                .leading_icon(IconName::Maximize2)
                .on_press(|st: &mut GalleryState| st.modal_open = true)
                .build(k),
        )
        .on_close(|st: &mut GalleryState| {
            st.modal_open = false;
            st.overlay_last_event = "Modal closed".to_owned();
        })
        .build(k, layer);

    let alert_dialog_trigger = AlertDialog::new("demo-alert-dialog")
        .open(s.alert_dialog_open)
        .color(Color::Danger)
        .title("Delete project snapshot?")
        .description(
            "This action removes the cached preview bundle permanently. Outside clicks are blocked by default.",
        )
        .cancel_label("Keep")
        .confirm_label("Delete")
        .trigger(
            Button::new("Open AlertDialog")
                .key("trigger-alert-dialog")
                .variant(Variant::DangerSoft)
                .leading_icon(IconName::Trash2)
                .on_press(|st: &mut GalleryState| st.alert_dialog_open = true)
                .build(k),
        )
        .on_cancel(|st: &mut GalleryState| {
            st.alert_dialog_open = false;
            st.overlay_last_event = "AlertDialog cancelled".to_owned();
        })
        .on_confirm(|st: &mut GalleryState| {
            st.alert_dialog_open = false;
            st.overlay_last_event = "AlertDialog confirmed delete".to_owned();
        })
        .build(k, layer);

    let drawer_trigger = Drawer::new("demo-drawer")
        .open(s.drawer_open)
        .side(s.drawer_side)
        .backdrop(Backdrop::Blur)
        .title(format!("{} Drawer", s.drawer_side.label()))
        .description("Edge-anchored sheet with optional grabber handle on top/bottom sides.")
        .child(
            Text::new("Switch drawer edge buttons on the Overlays page to inspect Left, Right, Top, and Bottom placements.")
                .size(TextSize::Sm)
                .color(TextColor::Muted)
                .wrap(true)
                .build(k),
        )
        .footer(
            Button::new("Close Drawer")
                .key("drawer-close-action")
                .variant(Variant::Primary)
                .on_press(|st: &mut GalleryState| {
                    st.drawer_open = false;
                    st.overlay_last_event = "Drawer closed".to_owned();
                })
                .build(k),
        )
        .trigger(
            Button::new("Open Drawer")
                .key("trigger-drawer")
                .variant(Variant::Secondary)
                .leading_icon(IconName::PanelRight)
                .on_press(|st: &mut GalleryState| st.drawer_open = true)
                .build(k),
        )
        .on_close(|st: &mut GalleryState| {
            st.drawer_open = false;
            st.overlay_last_event = "Drawer dismissed".to_owned();
        })
        .build(k, layer);

    let mut drawer_sides = wrap_row("drawer-side-picker", 6.0);
    for side in DrawerSide::ALL {
        drawer_sides = drawer_sides.child(
            Button::new(side.label())
                .key(format!("drawer-side-{side:?}"))
                .variant(if s.drawer_side == side {
                    Variant::Secondary
                } else {
                    Variant::Ghost
                })
                .size(Size::Sm)
                .on_press(move |st: &mut GalleryState| {
                    st.drawer_side = side;
                })
                .build(k),
        );
    }

    section_card(
        "overlays-dialogs-card",
        "Modal, AlertDialog & Drawer",
        "Full-layer modal sheets with scrim backdrops, focus handling, and side placement switching.",
        col()
            .w_full()
            .gap(14.0)
            .child(
                wrap_row("dialog-triggers-row", 10.0)
                    .child(modal_trigger)
                    .child(alert_dialog_trigger)
                    .child(drawer_trigger),
            )
            .child(drawer_sides),
        k,
    )
}

fn anchored_card(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let popover_el = Popover::new("demo-popover")
        .open(s.popover_open)
        .placement(Placement::BottomStart)
        .title("Design tokens")
        .description("Live overlay shadows and hairline border.")
        .arrow(true)
        .trigger(
            Button::new("Toggle Popover")
                .key("trigger-popover")
                .variant(Variant::Outline)
                .on_press(|st: &mut GalleryState| st.popover_open = !st.popover_open)
                .build(k),
        )
        .child(
            Button::new("Got it")
                .key("popover-dismiss-btn")
                .variant(Variant::Primary)
                .size(Size::Sm)
                .on_press(|st: &mut GalleryState| {
                    st.popover_open = false;
                    st.overlay_last_event = "Popover acknowledged".to_owned();
                })
                .build(k),
        )
        .on_close(|st: &mut GalleryState| {
            st.popover_open = false;
        })
        .build(k, layer);

    let tooltip_el = Tooltip::new("demo-tooltip")
        .open(s.tooltip_open)
        .placement(Placement::Bottom)
        .label("Press ⌘K anywhere to search")
        .trigger(
            Button::new(if s.tooltip_open {
                "Hide Tooltip"
            } else {
                "Show Tooltip"
            })
            .key("trigger-tooltip")
            .variant(Variant::Tertiary)
            .leading_icon(IconName::Info)
            .on_press(|st: &mut GalleryState| st.tooltip_open = !st.tooltip_open)
            .build(k),
        )
        .build(k, layer);

    let hover_card_el = HoverCard::new("demo-hover-card")
        .open(s.hover_card_open)
        .placement(Placement::BottomStart)
        .width(260.0)
        .trigger(
            Button::new("Hover Profile Card")
                .key("trigger-hover-card")
                .variant(Variant::Outline)
                .leading_icon(IconName::CircleUser)
                .on_press(|st: &mut GalleryState| st.hover_card_open = !st.hover_card_open)
                .build(k),
        )
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(
                    Avatar::new()
                        .name("Ada Lovelace")
                        .color(Color::Accent)
                        .build(k),
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            Text::new("Ada Lovelace")
                                .size(TextSize::Sm)
                                .weight(TextWeight::Semibold)
                                .build(k),
                        )
                        .child(
                            Text::new("Analytical Engine · @ada")
                                .size(TextSize::Xs)
                                .color(TextColor::Muted)
                                .build(k),
                        ),
                ),
        )
        .on_hover(|st: &mut GalleryState, hovered: bool| {
            st.hover_card_open = hovered;
        })
        .build(k, layer);

    let dropdown_el = Dropdown::new("demo-dropdown")
        .open(s.dropdown_open)
        .label("Document actions")
        .trigger(
            Button::new("Open Dropdown")
                .key("trigger-dropdown")
                .variant(Variant::Secondary)
                .trailing_icon(IconName::ChevronDown)
                .build(k),
        )
        .section(
            DropdownSection::new([
                DropdownItem::new("new", "New File")
                    .icon(IconName::FilePlus)
                    .shortcut("⌘N"),
                DropdownItem::new("duplicate", "Duplicate")
                    .icon(IconName::Copy)
                    .shortcut("⌘D"),
                DropdownItem::new("wrap", "Word Wrap")
                    .icon(IconName::TextAlignStart)
                    .checked(s.dropdown_wrap),
            ])
            .title("Editor"),
        )
        .section(
            DropdownSection::new([DropdownItem::new("delete", "Delete")
                .description("Remove from workspace")
                .icon(IconName::Trash2)
                .danger(true)])
            .show_divider(true),
        )
        .on_toggle(|st: &mut GalleryState| st.dropdown_open = !st.dropdown_open)
        .on_close(|st: &mut GalleryState| st.dropdown_open = false)
        .on_action(|st: &mut GalleryState, id: &str| {
            if id == "wrap" {
                st.dropdown_wrap = !st.dropdown_wrap;
            }
            st.dropdown_last = id.to_owned();
            st.overlay_last_event = format!("Dropdown action: {id}");
        })
        .build(k, layer);

    section_card(
        "overlays-anchored-card",
        "Popover, Tooltip, HoverCard & Dropdown",
        "Anchored floating panels mounted into the shared layer vector.",
        wrap_row("anchored-triggers-row", 12.0)
            .child(popover_el)
            .child(tooltip_el)
            .child(hover_card_el)
            .child(dropdown_el),
        k,
    )
}

fn pickers_card(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let select_el = Select::new("demo-select")
        .label("Target runtime")
        .placeholder("Select runtime…")
        .description("Anchored listbox sharing field shells.")
        .width(260.0)
        .open(s.select_open)
        .selected(s.select_value.as_deref())
        .options([
            SelectOption::new("rust", "Rune Native")
                .description("GPU wgpu + headless runtime")
                .icon(IconName::Cpu),
            SelectOption::new("wasm", "WebAssembly")
                .description("Browser canvas build")
                .icon(IconName::Globe),
            SelectOption::new("ios", "iOS / Android")
                .description("Mobile embedder target")
                .icon(IconName::Smartphone),
        ])
        .on_toggle(|st: &mut GalleryState| st.select_open = !st.select_open)
        .on_close(|st: &mut GalleryState| st.select_open = false)
        .on_select(|st: &mut GalleryState, val: &str| {
            st.select_value = Some(val.to_owned());
            st.select_open = false;
            st.overlay_last_event = format!("Select picked: {val}");
        })
        .build(k, layer);

    let combobox_el = ComboBox::new("demo-combobox", &s.combobox_query)
        .label("Filter accent")
        .placeholder("Type to filter presets…")
        .width(260.0)
        .open(s.combobox_open)
        .selected(s.combobox_value.as_deref())
        .options([
            ComboBoxOption::new("blue", "Default Blue")
                .description("Default blue accent")
                .icon(IconName::Droplet),
            ComboBoxOption::new("emerald", "Emerald")
                .description("OKLCH hue 162°")
                .icon(IconName::Palette),
            ComboBoxOption::new("rose", "Rose")
                .description("OKLCH hue 12°")
                .icon(IconName::Heart),
            ComboBoxOption::new("amber", "Amber")
                .description("OKLCH hue 70°")
                .icon(IconName::Sun),
        ])
        .on_edit(|st: &mut GalleryState| &mut st.combobox_query)
        .on_toggle(|st: &mut GalleryState| st.combobox_open = !st.combobox_open)
        .on_close(|st: &mut GalleryState| st.combobox_open = false)
        .on_select(|st: &mut GalleryState, val: &str| {
            st.combobox_value = Some(val.to_owned());
            st.combobox_open = false;
            st.overlay_last_event = format!("ComboBox selected: {val}");
        })
        .build(k, layer);

    let autocomplete_el = Autocomplete::new("demo-autocomplete", &s.autocomplete_query)
        .label("Language")
        .placeholder("Select a language…")
        .width(260.0)
        .open(s.autocomplete_open)
        .selected(s.autocomplete_value.as_deref())
        .options([
            AutocompleteOption::new("rust", "Rust"),
            AutocompleteOption::new("ts", "TypeScript"),
            AutocompleteOption::new("py", "Python"),
            AutocompleteOption::new("go", "Go"),
        ])
        .on_edit(|st: &mut GalleryState| &mut st.autocomplete_query)
        .on_toggle(|st: &mut GalleryState| st.autocomplete_open = !st.autocomplete_open)
        .on_close(|st: &mut GalleryState| st.autocomplete_open = false)
        .on_select(|st: &mut GalleryState, val: &str| {
            st.autocomplete_value = Some(val.to_owned());
            st.overlay_last_event = format!("Autocomplete picked: {val}");
        })
        .build(k, layer);

    section_card(
        "overlays-pickers-card",
        "Select, ComboBox & Autocomplete",
        "Searchable and static floating option pickers with live filtering and checkmark state.",
        row()
            .w_full()
            .gap(20.0)
            .flex_wrap()
            .child(select_el)
            .child(combobox_el)
            .child(autocomplete_el),
        k,
    )
}

fn toasts_card(k: &Kit) -> El {
    section_card(
        "overlays-toasts-card",
        "ToastRegion & CommandPalette",
        "Push live status notifications into the bottom-end ToastRegion or launch the global Cmd/Ctrl+K palette.",
        wrap_row("toast-triggers-row", 10.0)
            .child(
                Button::new("Success Toast")
                    .key("toast-push-success")
                    .variant(Variant::Primary)
                    .leading_icon(IconName::CircleCheck)
                    .on_press(|st: &mut GalleryState| {
                        st.push_toast(
                            "Snapshot captured",
                            "Rendered cleanly in 1200×800 headless mode.",
                            Color::Success,
                        );
                    })
                    .build(k),
            )
            .child(
                Button::new("Warning Toast")
                    .key("toast-push-warning")
                    .variant(Variant::Secondary)
                    .leading_icon(IconName::TriangleAlert)
                    .on_press(|st: &mut GalleryState| {
                        st.push_toast(
                            "Theme contrast check",
                            "Verify custom OKLCH seeds in dark mode.",
                            Color::Warning,
                        );
                    })
                    .build(k),
            )
            .child(
                Button::new("Danger Toast")
                    .key("toast-push-danger")
                    .variant(Variant::DangerSoft)
                    .leading_icon(IconName::CircleX)
                    .on_press(|st: &mut GalleryState| {
                        st.push_toast(
                            "Connection dropped",
                            "Retrying background sync in 5 seconds.",
                            Color::Danger,
                        );
                    })
                    .build(k),
            )
            .child(
                Button::new("Open CommandPalette")
                    .key("trigger-command-palette")
                    .variant(Variant::Outline)
                    .leading_icon(IconName::Search)
                    .on_press(|st: &mut GalleryState| {
                        st.command_palette_open = true;
                        st.overlay_last_event = "Opened CommandPalette".to_owned();
                    })
                    .build(k),
            ),
        k,
    )
}
