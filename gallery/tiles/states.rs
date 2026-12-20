//! 18 interactive/open/non-default state scenes rendered bare at `624×361`.

use rune::{El, TextEdit, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Alert, AlertStatus, Autocomplete, AutocompleteOption, Badge, BadgeAnchor, BadgePlacement,
    BadgeVariant, Button, Checkbox, Chip, ChipVariant, Color, ColorPicker, ComboBox,
    ComboBoxOption, DateFieldState, DatePicker, DateRange, DateRangePicker, DateRangePickerState,
    DateValue, Dropdown, DropdownItem, DropdownSection, Input, Orientation, PickerColor, Placement,
    Select, SelectOption, Size, Slider, State, Switch, TabItem, Tabs, TabsVariant, Text, TextColor,
    TextSize, TextWeight, ToastItem, ToastPlacement, ToastRegion, Tooltip, Variant,
};

use crate::state::GalleryState;

fn top_anchor(key: &str, pt: f32, child: El) -> El {
    col()
        .key(key)
        .w_full()
        .h_full()
        .pt(pt)
        .items_center()
        .child(child)
}

fn labeled(key: String, label: &str, child: El, k: &Kit) -> El {
    col()
        .key(key)
        .gap(4.0)
        .items_center()
        .child(
            Text::new(label)
                .size(TextSize::Xs)
                .weight(TextWeight::Medium)
                .color(TextColor::Muted)
                .build(k),
        )
        .child(child)
}

/// Renders one of the 18 interactive/open/variant state scenes at `624×361`.
pub fn render(
    slug: &str,
    s: &GalleryState,
    k: &Kit,
    dark: bool,
    layer: &mut Vec<El>,
) -> Option<El> {
    let _ = (s, dark);
    let el = match slug {
        // ---- Open overlays (9) ----
        "dropdown-open" => {
            let dd = Dropdown::new("st-dropdown")
                .open(true)
                .label("Document actions")
                .trigger(
                    Button::new("Actions")
                        .key("st-dropdown-trigger")
                        .variant(Variant::Secondary)
                        .build(k),
                )
                .section(
                    DropdownSection::new([
                        DropdownItem::new("new", "New File")
                            .icon(rune_heroui::IconName::FilePlus)
                            .shortcut("⌘N"),
                        DropdownItem::new("dup", "Duplicate")
                            .icon(rune_heroui::IconName::Copy)
                            .shortcut("⌘D"),
                        DropdownItem::new("wrap", "Word Wrap").checked(true),
                    ])
                    .title("Editor"),
                )
                .section(
                    DropdownSection::new([DropdownItem::new("del", "Delete")
                        .icon(rune_heroui::IconName::Trash2)
                        .danger(true)])
                    .show_divider(true),
                )
                .build(k, layer);
            top_anchor("st-dropdown-wrap", 24.0, dd)
        }
        "select-open" => {
            let sel = Select::new("st-select")
                .label("Runtime")
                .placeholder("Select runtime…")
                .width(256.0)
                .open(true)
                .selected(Some("rust"))
                .options([
                    SelectOption::new("rust", "Rune Native")
                        .description("GPU wgpu + headless")
                        .icon(rune_heroui::IconName::Cpu),
                    SelectOption::new("wasm", "WebAssembly")
                        .description("Browser canvas")
                        .icon(rune_heroui::IconName::Globe),
                    SelectOption::new("mobile", "Mobile")
                        .description("iOS / Android")
                        .icon(rune_heroui::IconName::Smartphone),
                ])
                .build(k, layer);
            top_anchor("st-select-wrap", 24.0, sel)
        }
        "combobox-open" => {
            let query = TextEdit::new("");
            let cb = ComboBox::new("st-combobox", &query)
                .label("Preset")
                .placeholder("Filter accents…")
                .width(256.0)
                .open(true)
                .selected(Some("emerald"))
                .options([
                    ComboBoxOption::new("blue", "Default Blue"),
                    ComboBoxOption::new("emerald", "Emerald"),
                    ComboBoxOption::new("rose", "Rose"),
                    ComboBoxOption::new("amber", "Amber"),
                ])
                .build(k, layer);
            top_anchor("st-combobox-wrap", 24.0, cb)
        }
        "autocomplete-open" => {
            let query = TextEdit::new("");
            let ac = Autocomplete::new("st-autocomplete", &query)
                .label("Language")
                .placeholder("Select a language")
                .width(256.0)
                .open(true)
                .selected(Some("rust"))
                .options([
                    AutocompleteOption::new("rust", "Rust"),
                    AutocompleteOption::new("ts", "TypeScript"),
                    AutocompleteOption::new("py", "Python"),
                    AutocompleteOption::new("go", "Go"),
                ])
                .build(k, layer);
            top_anchor("st-autocomplete-wrap", 20.0, ac)
        }
        "tooltip-open" => Tooltip::new("st-tooltip")
            .open(true)
            .placement(Placement::Top)
            .show_arrow(true)
            .label("Press ⌘K anywhere to search")
            .trigger(
                Button::new("Hover target")
                    .key("st-tooltip-trigger")
                    .variant(Variant::Secondary)
                    .build(k),
            )
            .build(k, layer),
        "toast-open" => {
            let items = vec![
                ToastItem::new("st-toast-1", "Changes saved")
                    .description("Synced 69 components to workspace.")
                    .color(Color::Success)
                    .action_label("Undo"),
                ToastItem::new("st-toast-2", "Contrast warning")
                    .description("Review light mode secondary accent.")
                    .color(Color::Warning),
            ];
            let _ = ToastRegion::new()
                .key("st-toast-region")
                .placement(ToastPlacement::BottomEnd)
                .items(items)
                .build(k, layer);
            col()
                .key("st-toast-anchor")
                .w_full()
                .h_full()
                .px(24.0)
                .pt(24.0)
                .items_start()
                .child(
                    Text::new("ToastRegion (BottomEnd)")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                )
        }
        "colorpicker-open" => {
            let accent = PickerColor::from_hex("#0085F5").unwrap_or_default();
            let hex = TextEdit::new("#0085F5");
            let cp = ColorPicker::new("st-colorpicker", accent)
                .label("Accent")
                .open(true)
                .placement(Placement::Right)
                .show_alpha(false)
                .hex_field(&hex)
                .build(k, layer);
            row()
                .key("st-colorpicker-wrap")
                .w_full()
                .h_full()
                .items_center()
                .pl(36.0)
                .child(cp)
        }
        "datepicker-open" => {
            let sep_5 = DateValue::new(2026, 9, 5).expect("valid date");
            let mut df = DateFieldState::new(Some(sep_5));
            let _ = df.open_picker(Some(sep_5));
            let dp = DatePicker::new(&df)
                .key("st-datepicker")
                .label("Due date")
                .width(Some(256.0))
                .today(sep_5)
                .placement(Placement::Bottom)
                .build(k, layer);
            top_anchor("st-datepicker-wrap", 10.0, dp)
        }
        "daterangepicker-open" => {
            let sep_5 = DateValue::new(2026, 9, 5).expect("valid date");
            let sep_12 = DateValue::new(2026, 9, 12).expect("valid date");
            let mut dr = DateRangePickerState::new(Some(DateRange::new(sep_5, sep_12)));
            let _ = dr.open_picker(Some(sep_5));
            let dp = DateRangePicker::new(&dr)
                .key("st-daterangepicker")
                .label("Trip dates")
                .width(Some(320.0))
                .today(sep_5)
                .placement(Placement::Bottom)
                .build(k, layer);
            top_anchor("st-daterangepicker-wrap", 10.0, dp)
        }

        // ---- Variants & forced states (9) ----
        "button-variants" => {
            let mut variants_row = row().gap(8.0).flex_wrap().center();
            for v in Variant::ALL {
                variants_row = variants_row.child(
                    Button::new(v.label())
                        .key(format!("st-bv-{v:?}"))
                        .variant(v)
                        .size(Size::Sm)
                        .build(k),
                );
            }
            let states_row = row()
                .gap(10.0)
                .flex_wrap()
                .center()
                .child(
                    Button::new("Pressed")
                        .key("st-bs-pressed")
                        .variant(Variant::Primary)
                        .size(Size::Sm)
                        .state(State::Pressed)
                        .build(k),
                )
                .child(
                    Button::new("Focus")
                        .key("st-bs-focus")
                        .variant(Variant::Primary)
                        .size(Size::Sm)
                        .state(State::Focus)
                        .build(k),
                )
                .child(
                    Button::new("Disabled")
                        .key("st-bs-disabled")
                        .variant(Variant::Primary)
                        .size(Size::Sm)
                        .state(State::Disabled)
                        .build(k),
                )
                .child(
                    Button::new("Pending")
                        .key("st-bs-pending")
                        .variant(Variant::Primary)
                        .size(Size::Sm)
                        .is_pending(true)
                        .build(k),
                );
            col()
                .key("st-button-variants")
                .gap(20.0)
                .center()
                .px(24.0)
                .child(variants_row)
                .child(states_row)
        }
        "input-states" => {
            let edit = TextEdit::new("Ada Lovelace");
            col()
                .key("st-input-states")
                .gap(16.0)
                .center()
                .child(
                    row()
                        .gap(16.0)
                        .child(labeled(
                            "st-in-rest".to_owned(),
                            "Rest",
                            Input::new(&edit)
                                .key("st-input-rest")
                                .label("Rest input")
                                .width(Some(220.0))
                                .state(State::Rest)
                                .build(k),
                            k,
                        ))
                        .child(labeled(
                            "st-in-focus".to_owned(),
                            "Focus",
                            Input::new(&edit)
                                .key("st-input-focus")
                                .label("Focus input")
                                .width(Some(220.0))
                                .state(State::Focus)
                                .build(k),
                            k,
                        )),
                )
                .child(
                    row()
                        .gap(16.0)
                        .child(labeled(
                            "st-in-invalid".to_owned(),
                            "Invalid",
                            Input::new(&edit)
                                .key("st-input-invalid")
                                .label("Invalid input")
                                .width(Some(220.0))
                                .is_invalid(true)
                                .build(k),
                            k,
                        ))
                        .child(labeled(
                            "st-in-disabled".to_owned(),
                            "Disabled",
                            Input::new(&edit)
                                .key("st-input-disabled")
                                .label("Disabled input")
                                .width(Some(220.0))
                                .state(State::Disabled)
                                .build(k),
                            k,
                        )),
                )
        }
        "checkbox-states" => row()
            .key("st-checkbox-states")
            .gap(20.0)
            .flex_wrap()
            .center()
            .child(
                Checkbox::new(false)
                    .key("st-cb-off")
                    .label("Unchecked")
                    .build(k),
            )
            .child(
                Checkbox::new(true)
                    .key("st-cb-on")
                    .label("Checked")
                    .build(k),
            )
            .child(
                Checkbox::new(false)
                    .key("st-cb-indet")
                    .label("Mixed")
                    .is_indeterminate(true)
                    .build(k),
            )
            .child(
                Checkbox::new(true)
                    .key("st-cb-disabled")
                    .label("Disabled")
                    .is_disabled(true)
                    .build(k),
            ),
        "switch-states" => row()
            .key("st-switch-states")
            .gap(18.0)
            .flex_wrap()
            .center()
            .child(labeled(
                "st-sw-off".to_owned(),
                "Off",
                Switch::new(false)
                    .key("st-switch-off")
                    .label("Sync")
                    .build(k),
                k,
            ))
            .child(labeled(
                "st-sw-on".to_owned(),
                "On",
                Switch::new(true).key("st-switch-on").label("Sync").build(k),
                k,
            ))
            .child(labeled(
                "st-sw-hover".to_owned(),
                "Hover",
                Switch::new(true)
                    .key("st-switch-hover")
                    .label("Sync")
                    .state(State::Hover)
                    .build(k),
                k,
            ))
            .child(labeled(
                "st-sw-pressed".to_owned(),
                "Pressed",
                Switch::new(true)
                    .key("st-switch-pressed")
                    .label("Sync")
                    .state(State::Pressed)
                    .build(k),
                k,
            ))
            .child(labeled(
                "st-sw-disabled".to_owned(),
                "Disabled",
                Switch::new(true)
                    .key("st-switch-disabled")
                    .label("Sync")
                    .state(State::Disabled)
                    .build(k),
                k,
            )),
        "tabs-secondary" => {
            let h_tabs = Tabs::new("st-tabs-h")
                .variant(TabsVariant::Secondary)
                .selected("tokens")
                .tab(
                    TabItem::new("tokens", "Tokens").panel(
                        Text::new("Horizontal underline tabs")
                            .size(TextSize::Xs)
                            .color(TextColor::Muted)
                            .build(k),
                    ),
                )
                .tab(TabItem::new("layout", "Layout"))
                .tab(TabItem::new("motion", "Motion"))
                .build(k);
            let v_tabs = Tabs::new("st-tabs-v")
                .variant(TabsVariant::Secondary)
                .orientation(Orientation::Vertical)
                .selected("general")
                .tab(
                    TabItem::new("general", "General").panel(
                        Text::new("Vertical secondary panel")
                            .size(TextSize::Xs)
                            .color(TextColor::Muted)
                            .build(k),
                    ),
                )
                .tab(TabItem::new("themes", "Themes"))
                .tab(TabItem::new("keys", "Shortcuts"))
                .build(k);
            col()
                .key("st-tabs-secondary")
                .w(420.0)
                .gap(20.0)
                .child(h_tabs)
                .child(v_tabs)
        }
        "alert-statuses" => {
            let make_alert = |status: AlertStatus| {
                Alert::new(format!("{} status", status.label()))
                    .key(format!("st-alert-{status:?}"))
                    .status(status)
                    .description(format!("AlertStatus::{status:?}"))
                    .build(k)
                    .w(280.0)
            };
            col()
                .key("st-alert-statuses")
                .w(576.0)
                .gap(10.0)
                .items_center()
                .child(
                    row()
                        .gap(10.0)
                        .child(make_alert(AlertStatus::Default))
                        .child(make_alert(AlertStatus::Accent)),
                )
                .child(
                    row()
                        .gap(10.0)
                        .child(make_alert(AlertStatus::Success))
                        .child(make_alert(AlertStatus::Warning)),
                )
                .child(make_alert(AlertStatus::Danger))
        }
        "badge-variants" => row()
            .key("st-badge-variants")
            .gap(20.0)
            .flex_wrap()
            .center()
            .child(
                Badge::new("Primary")
                    .key("st-badge-pri")
                    .variant(BadgeVariant::Primary)
                    .color(Color::Accent)
                    .build(k),
            )
            .child(
                Badge::new("Soft")
                    .key("st-badge-soft")
                    .variant(BadgeVariant::Soft)
                    .color(Color::Success)
                    .build(k),
            )
            .child(
                Badge::new("Secondary")
                    .key("st-badge-sec")
                    .variant(BadgeVariant::Secondary)
                    .color(Color::Warning)
                    .build(k),
            )
            .child(
                BadgeAnchor::new(
                    Button::icon_only(rune_heroui::IconName::Bell, "Alerts")
                        .key("st-badge-bell")
                        .variant(Variant::Secondary)
                        .build(k),
                )
                .key("st-badge-anchor-count")
                .placement(BadgePlacement::TopRight)
                .cutout_color(k.c.page)
                .badge(Badge::count(12).max(9).color(Color::Danger).size(Size::Sm))
                .build(k),
            )
            .child(
                BadgeAnchor::new(
                    Button::icon_only(rune_heroui::IconName::MessageSquare, "Chat")
                        .key("st-badge-chat")
                        .variant(Variant::Secondary)
                        .build(k),
                )
                .key("st-badge-anchor-dot")
                .placement(BadgePlacement::BottomRight)
                .cutout_color(k.c.page)
                .badge(Badge::dot().color(Color::Success))
                .build(k),
            ),
        "chip-variants" => {
            let mut grid = col().key("st-chip-variants").gap(10.0).center();
            for variant in ChipVariant::ALL {
                let mut r = row().gap(8.0).center_y();
                for color in Color::ALL {
                    r = r.child(
                        Chip::new(color.label())
                            .key(format!("st-chip-{variant:?}-{color:?}"))
                            .variant(variant)
                            .color(color)
                            .size(Size::Sm)
                            .build(k),
                    );
                }
                grid = grid.child(r);
            }
            grid
        }
        "slider-states" => {
            let states = [
                ("Rest", State::Rest),
                ("Hover", State::Hover),
                ("Pressed", State::Pressed),
                ("Focus", State::Focus),
                ("Disabled", State::Disabled),
            ];
            let mut list = col().key("st-slider-states").w(360.0).gap(12.0);
            for (name, st) in states {
                list = list.child(
                    row()
                        .gap(12.0)
                        .center_y()
                        .child(
                            row().w(68.0).child(
                                Text::new(name)
                                    .size(TextSize::Xs)
                                    .weight(TextWeight::Medium)
                                    .color(TextColor::Muted)
                                    .build(k),
                            ),
                        )
                        .child(
                            Slider::new(format!("st-slider-{name}"), 60.0)
                                .range(0.0..=100.0)
                                .width(260.0)
                                .label(format!("{name} slider"))
                                .hide_label()
                                .show_output(false)
                                .color(Color::Accent)
                                .state(st)
                                .build(k),
                        ),
                );
            }
            list
        }
        _ => return None,
    };
    Some(el)
}
