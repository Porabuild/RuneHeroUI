//! Buttons page: Button matrix, ButtonGroup, CloseButton, ToggleButton, Chip, Badge, Kbd, Link.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Badge, BadgeAnchor, BadgePlacement, BadgeVariant, Button, ButtonGroup, Chip, ChipVariant,
    CloseButton, Color, HeroIcon, IconName, Kbd, KbdKey, KbdVariant, Link, LinkUnderline,
    Orientation, Size, Text, TextColor, TextSize, TextWeight, ToggleButton, ToggleVariant, Toolbar,
    Variant,
};

use crate::state::{DEFAULT_CHIPS, GalleryState};
use crate::ui::{page_header, section_card, wrap_row};

pub fn render_component(slug: &str, s: &GalleryState, k: &Kit) -> Option<El> {
    match slug {
        "button" => Some(button_card(s, k)),
        "buttongroup" | "togglebutton" | "closebutton" => Some(group_card(s, k)),
        "toolbar" => Some(toolbar_card(s, k)),
        "chip" => Some(extras_cards(s, k).0),
        "badge" | "kbd" | "link" => Some(extras_cards(s, k).1),
        _ => None,
    }
}

pub fn view(s: &GalleryState, k: &Kit) -> El {
    let button_card = button_card(s, k);
    let group_card = group_card(s, k);
    let toolbar_card = toolbar_card(s, k);
    let (chip_card, misc_card) = extras_cards(s, k);

    col()
        .key("page-buttons")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "buttons-header",
            "Buttons & Actions",
            "Complete trigger, grouping, toggle, toolbar, chip, badge, keycap, and link catalog.",
            k,
        ))
        .child(button_card)
        .child(group_card)
        .child(toolbar_card)
        .child(chip_card)
        .child(misc_card)
}

fn button_card(s: &GalleryState, k: &Kit) -> El {
    let mut matrix = col().key("btn-matrix").w_full().gap(10.0);
    for size in Size::ALL {
        let mut r = wrap_row(&format!("btn-row-{size:?}"), 8.0).child(
            row().w(64.0).child(
                Text::new(size.label())
                    .size(TextSize::Xs)
                    .weight(TextWeight::Semibold)
                    .color(TextColor::Muted)
                    .build(k),
            ),
        );
        for variant in Variant::ALL {
            r = r.child(
                Button::new(variant.label())
                    .key(format!("btn-{size:?}-{variant:?}"))
                    .variant(variant)
                    .size(size)
                    .on_press(move |st: &mut GalleryState| {
                        st.btn_presses += 1;
                        st.btn_last_action =
                            format!("Pressed {} ({})", variant.label(), size.label());
                    })
                    .build(k),
            );
        }
        matrix = matrix.child(r);
    }

    let states_row = wrap_row("btn-states-row", 10.0)
        .child(
            Button::new("Leading Icon")
                .key("btn-leading")
                .variant(Variant::Primary)
                .leading_icon(IconName::Rocket)
                .on_press(|st: &mut GalleryState| {
                    st.btn_presses += 1;
                    st.btn_last_action = "Launched with leading icon".to_owned();
                })
                .build(k),
        )
        .child(
            Button::new("Export")
                .key("btn-trailing")
                .variant(Variant::Secondary)
                .trailing_icon(IconName::Download)
                .build(k),
        )
        .child(
            Button::icon_only(IconName::Plus, "Add item")
                .key("btn-icon-only")
                .variant(Variant::Outline)
                .build(k),
        )
        .child(
            Button::new(if s.btn_pending { "Saving…" } else { "Save" })
                .key("btn-pending")
                .variant(Variant::Primary)
                .is_pending(s.btn_pending)
                .build(k),
        )
        .child(
            Button::new(if s.btn_pending {
                "Stop pending"
            } else {
                "Simulate pending"
            })
            .key("btn-toggle-pending")
            .variant(Variant::Ghost)
            .size(Size::Sm)
            .on_press(|st: &mut GalleryState| {
                st.btn_pending = !st.btn_pending;
                st.btn_last_action = format!("Pending state: {}", st.btn_pending);
            })
            .build(k),
        )
        .child(
            Button::new("Disabled")
                .key("btn-disabled")
                .variant(Variant::Primary)
                .is_disabled(true)
                .build(k),
        );

    section_card(
        "buttons-matrix-card",
        "Button Variants & Sizes",
        "All 7 variants across Sm, Md, and Lg, plus icons, pending spinner, and disabled state.",
        col()
            .w_full()
            .gap(14.0)
            .child(matrix)
            .child(states_row)
            .child(
                Text::new(format!(
                    "Presses: {} · Last action: {}",
                    s.btn_presses, s.btn_last_action
                ))
                .key("btn-status-readout")
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
            ),
        k,
    )
}

fn group_card(s: &GalleryState, k: &Kit) -> El {
    let groups_row = row()
        .key("groups-and-toggles")
        .w_full()
        .gap(20.0)
        .flex_wrap()
        .child(
            ButtonGroup::new()
                .key("btn-group-h")
                .label("Alignment")
                .variant(Variant::Secondary)
                .button(
                    Button::new("Left")
                        .key("bg-left")
                        .leading_icon(IconName::TextAlignStart),
                )
                .button(
                    Button::new("Center")
                        .key("bg-center")
                        .leading_icon(IconName::TextAlignCenter),
                )
                .button(
                    Button::new("Right")
                        .key("bg-right")
                        .leading_icon(IconName::TextAlignEnd),
                )
                .build(k),
        )
        .child(
            ButtonGroup::new()
                .key("btn-group-v")
                .label("Zoom controls")
                .variant(Variant::Outline)
                .size(Size::Sm)
                .orientation(Orientation::Vertical)
                .button(
                    Button::new("Zoom In")
                        .key("bg-in")
                        .leading_icon(IconName::ZoomIn),
                )
                .button(
                    Button::new("Zoom Out")
                        .key("bg-out")
                        .leading_icon(IconName::ZoomOut),
                )
                .build(k),
        )
        .child(
            wrap_row("toggle-and-close-row", 8.0)
                .child(
                    ToggleButton::new("Bold")
                        .key("toggle-bold")
                        .is_selected(s.btn_toggle_bold)
                        .leading_icon(IconName::Bold)
                        .on_toggle(|st: &mut GalleryState, on: bool| st.btn_toggle_bold = on)
                        .build(k),
                )
                .child(
                    ToggleButton::new("Italic")
                        .key("toggle-italic")
                        .variant(ToggleVariant::Ghost)
                        .is_selected(s.btn_toggle_italic)
                        .leading_icon(IconName::Italic)
                        .on_toggle(|st: &mut GalleryState, on: bool| st.btn_toggle_italic = on)
                        .build(k),
                )
                .child(
                    ToggleButton::icon_only(IconName::Pin, "Pin panel")
                        .key("toggle-pin")
                        .is_selected(s.btn_toggle_pin)
                        .on_toggle(|st: &mut GalleryState, on: bool| st.btn_toggle_pin = on)
                        .build(k),
                )
                .child(
                    CloseButton::new()
                        .key("demo-close-btn")
                        .variant(Variant::Tertiary)
                        .on_press(|st: &mut GalleryState| {
                            st.btn_last_action = "CloseButton pressed".to_owned();
                        })
                        .build(k),
                ),
        );

    section_card(
        "buttons-group-card",
        "ButtonGroup, ToggleButton & CloseButton",
        "Joined seams inheriting variant and size defaults, stateful toggle buttons, and dismiss trigger.",
        groups_row,
        k,
    )
}

fn toolbar_card(s: &GalleryState, k: &Kit) -> El {
    section_card(
        "buttons-toolbar-card",
        "Toolbar",
        "Roving-focus horizontal action bars in detached and attached pill styles.",
        wrap_row("toolbar-demos", 16.0)
            .child(
                Toolbar::new()
                    .key("buttons-toolbar-default")
                    .label("Clipboard actions")
                    .child(
                        Button::new("Cut")
                            .key("tb-cut")
                            .variant(Variant::Tertiary)
                            .size(Size::Sm)
                            .leading_icon(IconName::Scissors)
                            .on_press(|st: &mut GalleryState| {
                                st.toolbar_last = "Cut".to_owned();
                            })
                            .build(k),
                    )
                    .child(
                        Button::new("Copy")
                            .key("tb-copy")
                            .variant(Variant::Tertiary)
                            .size(Size::Sm)
                            .leading_icon(IconName::Copy)
                            .on_press(|st: &mut GalleryState| {
                                st.toolbar_last = "Copy".to_owned();
                            })
                            .build(k),
                    )
                    .separator()
                    .child(
                        Button::new("Paste")
                            .key("tb-paste")
                            .variant(Variant::Tertiary)
                            .size(Size::Sm)
                            .leading_icon(IconName::Clipboard)
                            .on_press(|st: &mut GalleryState| {
                                st.toolbar_last = "Paste".to_owned();
                            })
                            .build(k),
                    )
                    .build(k),
            )
            .child(
                Toolbar::new()
                    .key("buttons-toolbar-attached")
                    .label("Formatting actions")
                    .is_attached(true)
                    .child(
                        Button::icon_only(IconName::Bold, "Bold")
                            .key("tb-bold")
                            .variant(Variant::Ghost)
                            .size(Size::Sm)
                            .on_press(|st: &mut GalleryState| {
                                st.toolbar_last = "Bold".to_owned();
                            })
                            .build(k),
                    )
                    .child(
                        Button::icon_only(IconName::Italic, "Italic")
                            .key("tb-italic")
                            .variant(Variant::Ghost)
                            .size(Size::Sm)
                            .on_press(|st: &mut GalleryState| {
                                st.toolbar_last = "Italic".to_owned();
                            })
                            .build(k),
                    )
                    .separator()
                    .child(
                        Text::new(format!("Last: {}", s.toolbar_last))
                            .size(TextSize::Xs)
                            .color(TextColor::Muted)
                            .build(k),
                    )
                    .build(k),
            ),
        k,
    )
}

/// Above-the-fold view showing `Chip`, `Badge`/`BadgeAnchor`, `Kbd`, and `Link`.
pub fn view_extras(s: &GalleryState, k: &Kit) -> El {
    let (chip_card, misc_card) = extras_cards(s, k);

    col()
        .key("page-buttons-extras")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "buttons-extras-header",
            "Chips, Badges, Kbd & Links",
            "Semantic chip matrix, cutout badges, keycaps, and links above the fold.",
            k,
        ))
        .child(chip_card)
        .child(misc_card)
}

fn extras_cards(s: &GalleryState, k: &Kit) -> (El, El) {
    let mut chip_matrix = col().key("chip-matrix").w_full().gap(10.0);
    for variant in ChipVariant::ALL {
        let mut r = wrap_row(&format!("chip-row-{variant:?}"), 8.0).child(
            row().w(76.0).child(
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
                    .key(format!("chip-{variant:?}-{color:?}"))
                    .variant(variant)
                    .color(color)
                    .size(Size::Sm)
                    .build(k),
            );
        }
        chip_matrix = chip_matrix.child(r);
    }

    let mut removable_chips = wrap_row("chip-removable-row", 8.0);
    for label in &s.btn_chips {
        let chip_label = *label;
        removable_chips = removable_chips.child(
            Chip::new(chip_label)
                .key(format!("rem-chip-{chip_label}"))
                .variant(ChipVariant::Soft)
                .color(Color::Accent)
                .leading_icon(IconName::Tag)
                .on_dismiss(move |st: &mut GalleryState| {
                    st.btn_chips.retain(|item| *item != chip_label);
                    st.btn_last_action = format!("Dismissed chip `{chip_label}`");
                })
                .build(k),
        );
    }
    if s.btn_chips.len() < DEFAULT_CHIPS.len() {
        removable_chips = removable_chips.child(
            Button::new("Restore chips")
                .key("btn-restore-chips")
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .on_press(|st: &mut GalleryState| st.btn_chips = DEFAULT_CHIPS.to_vec())
                .build(k),
        );
    }

    let chip_card = section_card(
        "buttons-chip-card",
        "Chip",
        "All 4 chip styles across every semantic color role, plus interactive dismissible chips.",
        col()
            .w_full()
            .gap(14.0)
            .child(chip_matrix)
            .child(removable_chips),
        k,
    );

    let badge_row = wrap_row("badge-row", 20.0)
        .child(
            BadgeAnchor::new(
                Button::icon_only(IconName::Bell, "Notifications")
                    .key("badge-bell-btn")
                    .variant(Variant::Secondary)
                    .build(k),
            )
            .key("badge-anchor-count")
            .placement(BadgePlacement::TopRight)
            .badge(Badge::count(12).max(9).color(Color::Danger).size(Size::Sm))
            .build(k),
        )
        .child(
            BadgeAnchor::new(
                Button::icon_only(IconName::MessageSquare, "Messages")
                    .key("badge-msg-btn")
                    .variant(Variant::Secondary)
                    .build(k),
            )
            .key("badge-anchor-dot")
            .placement(BadgePlacement::BottomRight)
            .badge(Badge::dot().color(Color::Success))
            .build(k),
        )
        .child(
            Badge::new("New")
                .key("badge-soft-new")
                .variant(BadgeVariant::Soft)
                .color(Color::Accent)
                .build(k),
        )
        .child(
            Badge::new("Beta")
                .key("badge-sec-beta")
                .variant(BadgeVariant::Secondary)
                .color(Color::Warning)
                .build(k),
        )
        .child(
            Badge::new("Stable")
                .key("badge-pri-stable")
                .variant(BadgeVariant::Primary)
                .color(Color::Success)
                .build(k),
        );

    let kbd_row = wrap_row("kbd-row", 12.0)
        .child(
            Kbd::new()
                .key("kbd-cmd-k")
                .abbr(KbdKey::Command)
                .text("K")
                .variant(KbdVariant::Default)
                .build(k),
        )
        .child(
            Kbd::new()
                .key("kbd-cmd-shift-p")
                .abbr(KbdKey::Command)
                .abbr(KbdKey::Shift)
                .text("P")
                .variant(KbdVariant::Light)
                .build(k),
        )
        .child(
            Kbd::combo(&["Ctrl", "Enter"])
                .key("kbd-ctrl-enter")
                .build(k),
        )
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(HeroIcon::new(IconName::Keyboard).size_px(15.0).build(k))
                .child(
                    Text::new("Press")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(
                    Kbd::new()
                        .key("kbd-esc")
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
        );

    let link_row = wrap_row("link-row", 16.0)
        .child(
            Link::new("Default Link")
                .key("link-accent")
                .color(Color::Accent)
                .underline(LinkUnderline::Hover)
                .on_press(|st: &mut GalleryState| {
                    st.btn_last_action = "Clicked Default Link".to_owned();
                })
                .build(k),
        )
        .child(
            Link::new("External Docs")
                .key("link-external")
                .color(Color::Default)
                .is_external(true)
                .href("https://github.com/Porabuild/RuneHeroUI")
                .build(k),
        )
        .child(
            Link::new("Danger Action")
                .key("link-danger")
                .color(Color::Danger)
                .underline(LinkUnderline::Always)
                .build(k),
        )
        .child(
            Link::new("Disabled Link")
                .key("link-disabled")
                .is_disabled(true)
                .build(k),
        );

    let misc_card = section_card(
        "buttons-misc-card",
        "Badge, Kbd & Link",
        "Cutout count and dot badges, keyboard shortcut keycaps, and semantic links.",
        col()
            .w_full()
            .gap(16.0)
            .child(badge_row)
            .child(kbd_row)
            .child(link_row),
        k,
    );

    (chip_card, misc_card)
}
