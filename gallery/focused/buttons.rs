//! Focused 1-to-1 interactive demos for the 9 Buttons & Actions components.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Badge, BadgeAnchor, BadgePlacement, BadgeVariant, Button, ButtonGroup, Chip, ChipVariant,
    CloseButton, Color, HeroIcon, IconName, Kbd, KbdKey, KbdVariant, Link, LinkUnderline,
    Orientation, Size, Text, TextColor, TextSize, TextWeight, ToggleButton, ToggleVariant, Toolbar,
    Variant,
};

use crate::state::{DEFAULT_CHIPS, GalleryState};
use crate::ui::wrap_row;

use super::FocusedDemo;

pub fn render(slug: &str, s: &GalleryState, k: &Kit) -> Option<FocusedDemo> {
    let body = match slug {
        "badge" => badge_demo(k),
        "button" => button_demo(s, k),
        "buttongroup" => buttongroup_demo(s, k),
        "chip" => chip_demo(s, k),
        "closebutton" => closebutton_demo(s, k),
        "kbd" => kbd_demo(k),
        "link" => link_demo(s, k),
        "togglebutton" => togglebutton_demo(s, k),
        "toolbar" => toolbar_demo(s, k),
        _ => return None,
    };
    Some(FocusedDemo::center(body))
}

fn badge_demo(k: &Kit) -> El {
    wrap_row("focused-badge-row", 20.0)
        .justify_center()
        .child(
            BadgeAnchor::new(
                Button::icon_only(IconName::Bell, "Notifications")
                    .key("focused-badge-bell")
                    .variant(Variant::Secondary)
                    .build(k),
            )
            .key("focused-badge-anchor-count")
            .placement(BadgePlacement::TopRight)
            .badge(Badge::count(12).max(9).color(Color::Danger).size(Size::Sm))
            .build(k),
        )
        .child(
            BadgeAnchor::new(
                Button::icon_only(IconName::MessageSquare, "Messages")
                    .key("focused-badge-msg")
                    .variant(Variant::Secondary)
                    .build(k),
            )
            .key("focused-badge-anchor-dot")
            .placement(BadgePlacement::BottomRight)
            .badge(Badge::dot().color(Color::Success))
            .build(k),
        )
        .child(
            Badge::new("New")
                .key("focused-badge-soft")
                .variant(BadgeVariant::Soft)
                .color(Color::Accent)
                .build(k),
        )
        .child(
            Badge::new("Beta")
                .key("focused-badge-sec")
                .variant(BadgeVariant::Secondary)
                .color(Color::Warning)
                .build(k),
        )
        .child(
            Badge::new("Stable")
                .key("focused-badge-pri")
                .variant(BadgeVariant::Primary)
                .color(Color::Success)
                .build(k),
        )
}

fn button_demo(s: &GalleryState, k: &Kit) -> El {
    let mut variants = wrap_row("focused-btn-variants", 8.0).justify_center();
    for variant in Variant::ALL {
        variants = variants.child(
            Button::new(variant.label())
                .key(format!("btn-Md-{variant:?}"))
                .variant(variant)
                .size(Size::Md)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(move |st: &mut GalleryState| {
                    st.btn_presses += 1;
                    st.btn_last_action = format!("Pressed {}", variant.label());
                })
                .build(k),
        );
    }

    let pending_save = s.btn_pending || s.focused_pending;
    let states = wrap_row("focused-btn-states", 10.0)
        .justify_center()
        .child(
            Button::new("Leading Icon")
                .key("focused-btn-leading")
                .variant(Variant::Primary)
                .leading_icon(IconName::Rocket)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(|st: &mut GalleryState| {
                    st.btn_presses += 1;
                    st.btn_last_action = "Launched".to_owned();
                })
                .build(k),
        )
        .child(
            Button::new("Export")
                .key("focused-btn-trailing")
                .variant(Variant::Secondary)
                .trailing_icon(IconName::Download)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .on_press(|st: &mut GalleryState| {
                    st.btn_presses += 1;
                    st.btn_last_action = "Exported".to_owned();
                })
                .build(k),
        )
        .child(
            Button::icon_only(IconName::Plus, "Add item")
                .key("focused-btn-icon-only")
                .variant(Variant::Outline)
                .is_disabled(s.focused_disabled)
                .is_pending(s.focused_pending)
                .build(k),
        )
        .child(
            Button::new(if pending_save { "Saving…" } else { "Save" })
                .key("focused-btn-pending")
                .variant(Variant::Primary)
                .is_disabled(s.focused_disabled)
                .is_pending(pending_save)
                .build(k),
        )
        .child(
            Button::new(if s.btn_pending {
                "Stop pending"
            } else {
                "Simulate pending"
            })
            .key("focused-btn-toggle-pending")
            .variant(Variant::Ghost)
            .size(Size::Sm)
            .is_disabled(s.focused_disabled)
            .on_press(|st: &mut GalleryState| {
                st.btn_pending = !st.btn_pending;
                st.btn_last_action = format!("Pending: {}", st.btn_pending);
            })
            .build(k),
        )
        .child(
            Button::new("Disabled")
                .key("focused-btn-disabled")
                .variant(Variant::Primary)
                .is_disabled(true)
                .build(k),
        );

    col()
        .key("focused-button-demo")
        .w_full()
        .gap(14.0)
        .items_center()
        .child(variants)
        .child(states)
        .child(
            Text::new(format!(
                "Presses: {} · Last action: {}",
                s.btn_presses, s.btn_last_action
            ))
            .key("btn-status-readout")
            .size(TextSize::Xs)
            .color(TextColor::Muted)
            .build(k),
        )
}

fn buttongroup_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-buttongroup-demo")
        .gap(14.0)
        .items_center()
        .child(
            row()
                .gap(20.0)
                .flex_wrap()
                .center()
                .child(
                    ButtonGroup::new()
                        .key("focused-bg-h")
                        .label("Alignment")
                        .variant(Variant::Secondary)
                        .is_disabled(s.focused_disabled)
                        .button(
                            Button::new("Left")
                                .key("fbg-left")
                                .leading_icon(IconName::TextAlignStart)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.btn_last_action = "Aligned Left".to_owned();
                                }),
                        )
                        .button(
                            Button::new("Center")
                                .key("fbg-center")
                                .leading_icon(IconName::TextAlignCenter)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.btn_last_action = "Aligned Center".to_owned();
                                }),
                        )
                        .button(
                            Button::new("Right")
                                .key("fbg-right")
                                .leading_icon(IconName::TextAlignEnd)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.btn_last_action = "Aligned Right".to_owned();
                                }),
                        )
                        .build(k),
                )
                .child(
                    ButtonGroup::new()
                        .key("focused-bg-v")
                        .label("Zoom controls")
                        .variant(Variant::Outline)
                        .size(Size::Sm)
                        .orientation(Orientation::Vertical)
                        .is_disabled(s.focused_disabled)
                        .button(
                            Button::new("Zoom In")
                                .key("fbg-in")
                                .leading_icon(IconName::ZoomIn)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.btn_last_action = "Zoomed In".to_owned();
                                }),
                        )
                        .button(
                            Button::new("Zoom Out")
                                .key("fbg-out")
                                .leading_icon(IconName::ZoomOut)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.btn_last_action = "Zoomed Out".to_owned();
                                }),
                        )
                        .build(k),
                ),
        )
        .child(
            Text::new(format!("Last action: {}", s.btn_last_action))
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
        )
}

fn chip_demo(s: &GalleryState, k: &Kit) -> El {
    let mut matrix = col().key("focused-chip-matrix").gap(8.0).items_center();
    for variant in ChipVariant::ALL {
        let mut r = row().gap(8.0).flex_wrap().center_y().child(
            row().w(72.0).child(
                Text::new(variant.label())
                    .size(TextSize::Xs)
                    .weight(TextWeight::Semibold)
                    .color(TextColor::Muted)
                    .build(k),
            ),
        );
        for color in Color::ALL {
            r = r.child(
                Chip::new(color.label())
                    .key(format!("fchip-{variant:?}-{color:?}"))
                    .variant(variant)
                    .color(color)
                    .size(Size::Sm)
                    .is_disabled(s.focused_disabled)
                    .build(k),
            );
        }
        matrix = matrix.child(r);
    }

    let mut removable = wrap_row("focused-chip-removable", 8.0).justify_center();
    for label in &s.btn_chips {
        let chip_label = *label;
        removable = removable.child(
            Chip::new(chip_label)
                .key(format!("frem-chip-{chip_label}"))
                .variant(ChipVariant::Soft)
                .color(Color::Accent)
                .leading_icon(IconName::Tag)
                .is_disabled(s.focused_disabled)
                .on_dismiss(move |st: &mut GalleryState| {
                    st.btn_chips.retain(|item| *item != chip_label);
                })
                .build(k),
        );
    }
    if s.btn_chips.len() < DEFAULT_CHIPS.len() {
        removable = removable.child(
            Button::new("Restore")
                .key("fchip-restore")
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .is_disabled(s.focused_disabled)
                .on_press(|st: &mut GalleryState| st.btn_chips = DEFAULT_CHIPS.to_vec())
                .build(k),
        );
    }

    col()
        .key("focused-chip-demo")
        .gap(16.0)
        .items_center()
        .child(matrix)
        .child(removable)
}

fn closebutton_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-closebutton-demo")
        .gap(14.0)
        .items_center()
        .child(
            row()
                .gap(14.0)
                .center()
                .child(
                    CloseButton::new()
                        .key("fcb-sm")
                        .size(Size::Sm)
                        .variant(Variant::Tertiary)
                        .is_disabled(s.focused_disabled)
                        .on_press(|st: &mut GalleryState| {
                            st.btn_presses += 1;
                            st.btn_last_action = "Closed (Sm)".to_owned();
                        })
                        .build(k),
                )
                .child(
                    CloseButton::new()
                        .key("fcb-md")
                        .size(Size::Md)
                        .variant(Variant::Secondary)
                        .is_disabled(s.focused_disabled)
                        .on_press(|st: &mut GalleryState| {
                            st.btn_presses += 1;
                            st.btn_last_action = "Closed (Md)".to_owned();
                        })
                        .build(k),
                )
                .child(
                    CloseButton::new()
                        .key("fcb-lg")
                        .size(Size::Lg)
                        .variant(Variant::Ghost)
                        .is_disabled(s.focused_disabled)
                        .on_press(|st: &mut GalleryState| {
                            st.btn_presses += 1;
                            st.btn_last_action = "Closed (Lg)".to_owned();
                        })
                        .build(k),
                ),
        )
        .child(
            Text::new(format!(
                "Presses: {} · {}",
                s.btn_presses, s.btn_last_action
            ))
            .size(TextSize::Xs)
            .color(TextColor::Muted)
            .build(k),
        )
}

fn kbd_demo(k: &Kit) -> El {
    col()
        .key("focused-kbd-demo")
        .gap(16.0)
        .items_center()
        .child(
            row()
                .gap(14.0)
                .flex_wrap()
                .center()
                .child(
                    Kbd::new()
                        .key("fkbd-cmd-k")
                        .abbr(KbdKey::Command)
                        .text("K")
                        .variant(KbdVariant::Default)
                        .build(k),
                )
                .child(
                    Kbd::new()
                        .key("fkbd-cmd-shift-p")
                        .abbr(KbdKey::Command)
                        .abbr(KbdKey::Shift)
                        .text("P")
                        .variant(KbdVariant::Light)
                        .build(k),
                )
                .child(
                    Kbd::combo(&["Ctrl", "Enter"])
                        .key("fkbd-ctrl-enter")
                        .build(k),
                ),
        )
        .child(
            row()
                .gap(6.0)
                .center()
                .child(HeroIcon::new(IconName::Keyboard).size_px(15.0).build(k))
                .child(
                    Text::new("Press")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(
                    Kbd::new()
                        .key("fkbd-esc")
                        .size(Size::Sm)
                        .abbr(KbdKey::Escape)
                        .build(k),
                )
                .child(
                    Text::new("to dismiss overlays")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                ),
        )
}

fn link_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-link-demo")
        .gap(14.0)
        .items_center()
        .child(
            wrap_row("focused-link-row", 18.0)
                .justify_center()
                .child(
                    Link::new("Default Link")
                        .key("flink-accent")
                        .color(Color::Accent)
                        .underline(LinkUnderline::Hover)
                        .is_disabled(s.focused_disabled)
                        .on_press(|st: &mut GalleryState| {
                            st.btn_last_action = "Clicked Default Link".to_owned();
                        })
                        .build(k),
                )
                .child(
                    Link::new("External Docs")
                        .key("flink-external")
                        .color(Color::Default)
                        .is_external(true)
                        .is_disabled(s.focused_disabled)
                        .href("https://github.com/Porabuild/RuneHeroUI")
                        .build(k),
                )
                .child(
                    Link::new("Danger Action")
                        .key("flink-danger")
                        .color(Color::Danger)
                        .underline(LinkUnderline::Always)
                        .is_disabled(s.focused_disabled)
                        .on_press(|st: &mut GalleryState| {
                            st.btn_last_action = "Clicked Danger Action".to_owned();
                        })
                        .build(k),
                )
                .child(
                    Link::new("Disabled Link")
                        .key("flink-disabled")
                        .is_disabled(true)
                        .build(k),
                ),
        )
        .child(
            Text::new(format!("Last action: {}", s.btn_last_action))
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
        )
}

fn togglebutton_demo(s: &GalleryState, k: &Kit) -> El {
    row()
        .key("focused-togglebutton-row")
        .gap(12.0)
        .center()
        .child(
            ToggleButton::new("Bold")
                .key("ftoggle-bold")
                .is_selected(s.btn_toggle_bold)
                .is_disabled(s.focused_disabled)
                .leading_icon(IconName::Bold)
                .on_toggle(|st: &mut GalleryState, on: bool| st.btn_toggle_bold = on)
                .build(k),
        )
        .child(
            ToggleButton::new("Italic")
                .key("ftoggle-italic")
                .variant(ToggleVariant::Ghost)
                .is_selected(s.btn_toggle_italic)
                .is_disabled(s.focused_disabled)
                .leading_icon(IconName::Italic)
                .on_toggle(|st: &mut GalleryState, on: bool| st.btn_toggle_italic = on)
                .build(k),
        )
        .child(
            ToggleButton::icon_only(IconName::Pin, "Pin panel")
                .key("ftoggle-pin")
                .is_selected(s.btn_toggle_pin)
                .is_disabled(s.focused_disabled)
                .on_toggle(|st: &mut GalleryState, on: bool| st.btn_toggle_pin = on)
                .build(k),
        )
}

fn toolbar_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-toolbar-demo")
        .gap(14.0)
        .items_center()
        .child(
            row()
                .gap(16.0)
                .flex_wrap()
                .center()
                .child(
                    Toolbar::new()
                        .key("focused-toolbar-default")
                        .label("Clipboard actions")
                        .child(
                            Button::new("Cut")
                                .key("ftb-cut")
                                .variant(Variant::Tertiary)
                                .size(Size::Sm)
                                .leading_icon(IconName::Scissors)
                                .is_disabled(s.focused_disabled)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.toolbar_last = "Cut".to_owned();
                                })
                                .build(k),
                        )
                        .child(
                            Button::new("Copy")
                                .key("ftb-copy")
                                .variant(Variant::Tertiary)
                                .size(Size::Sm)
                                .leading_icon(IconName::Copy)
                                .is_disabled(s.focused_disabled)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.toolbar_last = "Copy".to_owned();
                                })
                                .build(k),
                        )
                        .separator()
                        .child(
                            Button::new("Paste")
                                .key("ftb-paste")
                                .variant(Variant::Tertiary)
                                .size(Size::Sm)
                                .leading_icon(IconName::Clipboard)
                                .is_disabled(s.focused_disabled)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.toolbar_last = "Paste".to_owned();
                                })
                                .build(k),
                        )
                        .build(k),
                )
                .child(
                    Toolbar::new()
                        .key("focused-toolbar-attached")
                        .label("Formatting actions")
                        .is_attached(true)
                        .child(
                            Button::icon_only(IconName::Bold, "Bold")
                                .key("ftb-bold")
                                .variant(Variant::Ghost)
                                .size(Size::Sm)
                                .is_disabled(s.focused_disabled)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.toolbar_last = "Bold".to_owned();
                                })
                                .build(k),
                        )
                        .child(
                            Button::icon_only(IconName::Italic, "Italic")
                                .key("ftb-italic")
                                .variant(Variant::Ghost)
                                .size(Size::Sm)
                                .is_disabled(s.focused_disabled)
                                .is_pending(s.focused_pending)
                                .on_press(|st: &mut GalleryState| {
                                    st.toolbar_last = "Italic".to_owned();
                                })
                                .build(k),
                        )
                        .build(k),
                ),
        )
        .child(
            Text::new(format!("Last: {}", s.toolbar_last))
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
        )
}
