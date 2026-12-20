//! Focused 1-to-1 interactive demos for the 12 Overlays & Layers components.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    AlertDialog, Autocomplete, AutocompleteOption, Avatar, Backdrop, Button, Color, ComboBox,
    ComboBoxOption, Drawer, DrawerSide, Dropdown, DropdownItem, DropdownSection, HoverCard,
    IconName, Kbd, KbdKey, KbdVariant, Modal, ModalSize, Placement, Popover, Select, SelectOption,
    Size, Text, TextColor, TextSize, TextWeight, Tooltip, Variant,
};

use crate::state::GalleryState;
use crate::ui::wrap_row;

use super::FocusedDemo;

pub fn render(slug: &str, s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> Option<FocusedDemo> {
    Some(match slug {
        "alertdialog" => FocusedDemo::center(alertdialog_demo(s, k, layer)),
        "commandpalette" => FocusedDemo::center(commandpalette_demo(s, k)),
        "drawer" => FocusedDemo::center(drawer_demo(s, k, layer)),
        "modal" => FocusedDemo::center(modal_demo(s, k, layer)),
        "toast" => FocusedDemo::center(toast_demo(s, k)),
        "tooltip" => FocusedDemo::center(tooltip_demo(s, k, layer)),
        "autocomplete" => FocusedDemo::upper_center(autocomplete_demo(s, k, layer)),
        "combobox" => FocusedDemo::upper_center(combobox_demo(s, k, layer)),
        "dropdown" => FocusedDemo::upper_center(dropdown_demo(s, k, layer)),
        "hovercard" => FocusedDemo::upper_center(hovercard_demo(s, k, layer)),
        "popover" => FocusedDemo::upper_center(popover_demo(s, k, layer)),
        "select" => FocusedDemo::upper_center(select_demo(s, k, layer)),
        _ => return None,
    })
}

fn status_caption(text: &str, k: &Kit) -> El {
    Text::new(text)
        .size(TextSize::Xs)
        .color(TextColor::Muted)
        .build(k)
}

fn alertdialog_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let trigger = AlertDialog::new("demo-alert-dialog")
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
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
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

    col()
        .key("focused-alertdialog-demo")
        .gap(12.0)
        .items_center()
        .child(trigger)
        .child(status_caption(&s.overlay_last_event, k))
}

fn commandpalette_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-commandpalette-demo")
        .gap(12.0)
        .items_center()
        .child(
            row()
                .gap(10.0)
                .center()
                .child(
                    Button::new("Open CommandPalette")
                        .key("trigger-command-palette")
                        .variant(Variant::Primary)
                        .leading_icon(IconName::Search)
                        .is_disabled(s.focused_disabled)
                        .is_pending(s.focused_pending)
                        .on_press(|st: &mut GalleryState| {
                            st.command_palette_open = true;
                            st.overlay_last_event = "Opened CommandPalette".to_owned();
                        })
                        .build(k),
                )
                .child(
                    Kbd::new()
                        .key("focused-cmd-kbd")
                        .abbr(KbdKey::Command)
                        .text("K")
                        .variant(KbdVariant::Default)
                        .build(k),
                ),
        )
        .child(status_caption(&s.overlay_last_event, k))
}

fn drawer_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let trigger = Drawer::new("demo-drawer")
        .open(s.drawer_open)
        .side(s.drawer_side)
        .backdrop(Backdrop::Blur)
        .title(format!("{} Drawer", s.drawer_side.label()))
        .description("Edge-anchored sheet with optional grabber handle on top/bottom sides.")
        .child(
            Text::new(
                "Switch drawer edge buttons to inspect Left, Right, Top, and Bottom placements.",
            )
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
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(|st: &mut GalleryState| st.drawer_open = true)
                .build(k),
        )
        .on_close(|st: &mut GalleryState| {
            st.drawer_open = false;
            st.overlay_last_event = "Drawer dismissed".to_owned();
        })
        .build(k, layer);

    let mut sides = wrap_row("focused-drawer-sides", 6.0).justify_center();
    for side in DrawerSide::ALL {
        sides = sides.child(
            Button::new(side.label())
                .key(format!("fdrawer-side-{side:?}"))
                .variant(if s.drawer_side == side {
                    Variant::Secondary
                } else {
                    Variant::Ghost
                })
                .size(Size::Sm)
                .is_disabled(s.focused_disabled)
                .on_press(move |st: &mut GalleryState| {
                    st.drawer_side = side;
                })
                .build(k),
        );
    }

    col()
        .key("focused-drawer-demo")
        .gap(12.0)
        .items_center()
        .child(trigger)
        .child(sides)
        .child(status_caption(&s.overlay_last_event, k))
}

fn modal_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let trigger = Modal::new("demo-modal")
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
                        "Focus return, scrim dismissal, and ARIA dialog attributes are handled automatically.",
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
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(|st: &mut GalleryState| st.modal_open = true)
                .build(k),
        )
        .on_close(|st: &mut GalleryState| {
            st.modal_open = false;
            st.overlay_last_event = "Modal closed".to_owned();
        })
        .build(k, layer);

    col()
        .key("focused-modal-demo")
        .gap(12.0)
        .items_center()
        .child(trigger)
        .child(status_caption(&s.overlay_last_event, k))
}

fn toast_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-toast-demo")
        .gap(12.0)
        .items_center()
        .child(
            wrap_row("focused-toast-buttons", 10.0)
                .justify_center()
                .child(
                    Button::new("Success Toast")
                        .key("ftoast-success")
                        .variant(Variant::Primary)
                        .leading_icon(IconName::CircleCheck)
                        .is_disabled(s.focused_disabled)
                        .is_pending(s.focused_pending)
                        .on_press(|st: &mut GalleryState| {
                            st.push_toast(
                                "Snapshot captured",
                                "Rendered cleanly in headless mode.",
                                Color::Success,
                            );
                        })
                        .build(k),
                )
                .child(
                    Button::new("Warning Toast")
                        .key("ftoast-warning")
                        .variant(Variant::Secondary)
                        .leading_icon(IconName::TriangleAlert)
                        .is_disabled(s.focused_disabled)
                        .is_pending(s.focused_pending)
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
                        .key("ftoast-danger")
                        .variant(Variant::DangerSoft)
                        .leading_icon(IconName::CircleX)
                        .is_disabled(s.focused_disabled)
                        .is_pending(s.focused_pending)
                        .on_press(|st: &mut GalleryState| {
                            st.push_toast(
                                "Connection dropped",
                                "Retrying background sync in 5 seconds.",
                                Color::Danger,
                            );
                        })
                        .build(k),
                ),
        )
        .child(status_caption(&s.overlay_last_event, k))
}

fn tooltip_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    Tooltip::new("demo-tooltip")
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
            .is_disabled(s.focused_disabled)
            .is_pending(s.focused_pending)
            .on_press(|st: &mut GalleryState| st.tooltip_open = !st.tooltip_open)
            .build(k),
        )
        .build(k, layer)
}

fn autocomplete_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    Autocomplete::new("demo-autocomplete", &s.autocomplete_query)
        .label("Language")
        .placeholder("Select a language…")
        .width(260.0)
        .open(s.autocomplete_open)
        .disabled(s.focused_disabled)
        .invalid(s.focused_invalid)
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
        .build(k, layer)
}

fn combobox_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    ComboBox::new("demo-combobox", &s.combobox_query)
        .label("Filter accent")
        .placeholder("Type to filter presets…")
        .width(260.0)
        .open(s.combobox_open)
        .disabled(s.focused_disabled)
        .invalid(s.focused_invalid)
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
        .build(k, layer)
}

fn dropdown_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let dd = Dropdown::new("demo-dropdown")
        .open(s.dropdown_open)
        .disabled(s.focused_disabled)
        .label("Document actions")
        .trigger(
            Button::new("Open Dropdown")
                .key("trigger-dropdown")
                .variant(Variant::Secondary)
                .trailing_icon(IconName::ChevronDown)
                .is_disabled(s.focused_disabled)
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

    col()
        .key("focused-dropdown-demo")
        .gap(12.0)
        .items_center()
        .child(dd)
        .child(status_caption(
            &format!("Last action: {}", s.dropdown_last),
            k,
        ))
}

fn hovercard_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let hc = HoverCard::new("demo-hover-card")
        .open(s.hover_card_open)
        .placement(Placement::Bottom)
        .width(268.0)
        .trigger(
            Button::new("Hover Profile Card")
                .key("trigger-hover-card")
                .variant(Variant::Outline)
                .leading_icon(IconName::CircleUser)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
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
    row().justify_center().child(hc)
}

fn popover_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let pop = Popover::new("demo-popover")
        .open(s.popover_open)
        .placement(Placement::Bottom)
        .title("Design tokens")
        .description("Live overlay shadows and hairline border.")
        .arrow(true)
        .trigger(
            Button::new("Toggle Popover")
                .key("trigger-popover")
                .variant(Variant::Outline)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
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
    row().justify_center().child(pop)
}

fn select_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    Select::new("demo-select")
        .label("Target runtime")
        .placeholder("Select runtime…")
        .description("Anchored listbox sharing field shells.")
        .width(260.0)
        .open(s.select_open)
        .disabled(s.focused_disabled)
        .invalid(s.focused_invalid)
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
        .build(k, layer)
}
