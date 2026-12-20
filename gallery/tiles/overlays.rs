//! Overlay component parity tiles matching HeroGPUI's `.shots/*-tile-*.png` references.

use rune::{El, TextStyle, col, el, icon, row, text};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Autocomplete, AutocompleteOption, Avatar, Backdrop, Button, Color, ComboBox, ComboBoxOption,
    CommandGroup, CommandItem, CommandPalette, DialogRole, Drawer, DrawerSide, Dropdown,
    DropdownItem, HoverCard, IconName, Modal, ModalSize, Placement, Popover, Select, SelectOption,
    Size, Text, TextColor, TextSize, TextWeight, ToastRegion, Tooltip, Variant,
};

use crate::state::GalleryState;

/// Renders one of the 10 overlay parity tiles, returning `None` for non-overlay slugs.
pub fn render(
    slug: &str,
    s: &GalleryState,
    k: &Kit,
    dark: bool,
    layer: &mut Vec<El>,
) -> Option<El> {
    let theme = s.accent.build_theme(dark);
    Some(match slug {
        "alertdialog" => {
            let trigger = Button::new("Delete project")
                .variant(Variant::Danger)
                .size(Size::Md)
                .build(k);
            let body = col()
                .w_full()
                .gap(8.0)
                .child(
                    row().w_full().pr(24.0).child(
                        text("Delete this project?")
                            .font(TextStyle::new(16.0, 500.0).lh(24.0))
                            .color(theme.colors.overlay.foreground)
                            .wrap()
                            .shrink(),
                    ),
                )
                .child(
                    text("This removes the project and every deployment. This action cannot be undone.")
                        .font(k.ty.ui)
                        .color(theme.colors.muted)
                        .wrap()
                        .w_full(),
                );
            let footer = row()
                .gap(8.0)
                .items_center()
                .child(
                    Button::new("Cancel")
                        .variant(Variant::Tertiary)
                        .size(Size::Md)
                        .build(k),
                )
                .child(
                    Button::new("Delete")
                        .variant(Variant::Danger)
                        .size(Size::Md)
                        .build(k),
                );
            let _ = Modal::new("tile-alertdialog")
                .role(DialogRole::AlertDialog)
                .open(true)
                .size(ModalSize::Md)
                .backdrop(Backdrop::Opaque)
                .close_button(true)
                .body(body)
                .footer(footer)
                .on_close(|_: &mut GalleryState| {})
                .build(k, layer);
            col()
                .w_full()
                .h_full()
                .items_center()
                .justify_start()
                .pt(60.0)
                .child(trigger)
        }
        "autocomplete" => Autocomplete::new("tile-autocomplete", &s.combobox_query)
            .label("Language")
            .placeholder("Select a language")
            .width(256.0)
            .open(false)
            .options([
                AutocompleteOption::new("rs", "Rust"),
                AutocompleteOption::new("ts", "TypeScript"),
                AutocompleteOption::new("py", "Python"),
            ])
            .build(k, layer),
        "combobox" => ComboBox::new("tile-combobox", &s.combobox_query)
            .label("Language")
            .placeholder("Pick or type")
            .width(256.0)
            .open(false)
            .options([
                ComboBoxOption::new("rs", "Rust"),
                ComboBoxOption::new("ts", "TypeScript"),
                ComboBoxOption::new("py", "Python"),
            ])
            .build(k, layer),
        "commandpalette" => {
            let nav_group = CommandGroup::new(
                "Navigate",
                [CommandItem::new("nav:buttons", "Buttons")
                    .description("Triggers, groups, toolbars, chips, badges.")
                    .icon(IconName::MousePointer)],
            );
            let theme_group = CommandGroup::new(
                "Themes",
                [CommandItem::new("theme:toggle", "Toggle Light / Dark Mode")
                    .description("Switch light and dark mode")
                    .icon(IconName::SunMoon)],
            );
            let _ = CommandPalette::new("tile-command-palette", &s.command_query)
                .open(true)
                .backdrop(Backdrop::Opaque)
                .width(460.0)
                .max_height(260.0)
                .placeholder("Type a command or search…")
                .group(nav_group)
                .group(theme_group)
                .on_close(|_: &mut GalleryState| {})
                .build(k, layer);
            el()
        }
        "drawer" => {
            let _ = Drawer::new("tile-drawer")
                .open(true)
                .side(DrawerSide::Right)
                .extent(380.0)
                .backdrop(Backdrop::Opaque)
                .grabber(true)
                .title("Settings")
                .close_button(true)
                .child(
                    text("Panel content goes here.")
                        .font(k.ty.ui)
                        .color(theme.colors.muted)
                        .wrap()
                        .w_full(),
                )
                .footer(
                    Button::new("Done")
                        .variant(Variant::Primary)
                        .size(Size::Md)
                        .build(k),
                )
                .on_close(|_: &mut GalleryState| {})
                .build(k, layer);
            el()
        }
        "dropdown" => {
            let dd = Dropdown::new("tile-dropdown")
                .open(false)
                .trigger(
                    Button::new("Actions")
                        .variant(Variant::Secondary)
                        .size(Size::Md)
                        .build(k),
                )
                .item(DropdownItem::new("new", "New file"))
                .item(DropdownItem::new("copy", "Copy link"))
                .item(DropdownItem::new("delete", "Delete file").danger(true))
                .build(k, layer);
            col().gap(14.0).items_start().child(dd).child(
                text("Last action: none")
                    .font(k.ty.ui)
                    .color(theme.colors.foreground),
            )
        }
        "hovercard" => {
            let hc = HoverCard::new("tile-hover-card")
                .open(true)
                .placement(Placement::Bottom)
                .gutter(10.0)
                .width(268.0)
                .trigger(
                    Button::new("@ada")
                        .variant(Variant::Secondary)
                        .size(Size::Md)
                        .leading_icon(IconName::CircleUser)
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
                .build(k, layer);
            col()
                .w_full()
                .h_full()
                .items_center()
                .justify_start()
                .pt(96.0)
                .child(row().justify_center().child(hc))
        }
        "modal" => {
            let trigger = Button::new("Open modal")
                .variant(Variant::Primary)
                .size(Size::Md)
                .build(k);
            let icon_disc = row()
                .size(40.0, 40.0)
                .center()
                .radius(20.0)
                .fill(theme.colors.default.color)
                .a11y_hidden()
                .child(icon(IconName::Mail.to_rune_icon(), 20.0).color(theme.colors.foreground));
            let body = col()
                .w_full()
                .gap(8.0)
                .child(
                    col().gap(12.0).child(icon_disc).child(
                        text("Create account")
                            .font(TextStyle::new(16.0, 500.0).lh(24.0))
                            .color(theme.colors.overlay.foreground)
                            .wrap()
                            .w_full(),
                    ),
                )
                .child(
                    text("Sign up to get started with RuneHeroUI.")
                        .font(k.ty.ui)
                        .color(theme.colors.muted)
                        .wrap()
                        .w_full(),
                );
            let footer = row()
                .gap(8.0)
                .items_center()
                .child(
                    Button::new("Cancel")
                        .variant(Variant::Tertiary)
                        .size(Size::Md)
                        .build(k),
                )
                .child(
                    Button::new("Sign up")
                        .variant(Variant::Primary)
                        .size(Size::Md)
                        .build(k),
                );
            let _ = Modal::new("tile-modal")
                .open(true)
                .size(ModalSize::Md)
                .backdrop(Backdrop::Opaque)
                .close_button(true)
                .body(body)
                .footer(footer)
                .on_close(|_: &mut GalleryState| {})
                .build(k, layer);
            col()
                .w_full()
                .h_full()
                .items_center()
                .justify_start()
                .pt(40.0)
                .child(trigger)
        }
        "popover" => {
            let pop = Popover::new("tile-popover")
                .open(true)
                .placement(Placement::BottomStart)
                .gutter(8.0)
                .width(260.0)
                .arrow(false)
                .title("Quick note")
                .trigger(
                    Button::new("Open popover")
                        .variant(Variant::Secondary)
                        .size(Size::Md)
                        .build(k),
                )
                .child(
                    text("Popovers are anchored to their trigger.")
                        .font(k.ty.ui)
                        .color(theme.colors.overlay.foreground)
                        .wrap()
                        .w_full(),
                )
                .build(k, layer);
            col()
                .w_full()
                .h_full()
                .items_center()
                .justify_start()
                .pt(100.0)
                .child(col().w(260.0).items_start().child(pop))
        }
        "select" => Select::new("tile-select")
            .label("Language")
            .placeholder("Choose one")
            .width(256.0)
            .open(false)
            .options([
                SelectOption::new("rs", "Rust"),
                SelectOption::new("ts", "TypeScript"),
                SelectOption::new("py", "Python"),
            ])
            .build(k, layer),
        "toast" => {
            let _ = ToastRegion::new().build(k, layer);
            Button::new("Show a toast")
                .variant(Variant::Secondary)
                .size(Size::Md)
                .build(k)
        }
        "tooltip" => {
            let top = Tooltip::new("tile-tooltip-top")
                .trigger(
                    Button::new("Top")
                        .variant(Variant::Secondary)
                        .size(Size::Md)
                        .build(k),
                )
                .label("Above trigger")
                .placement(Placement::Top)
                .open(false)
                .build(k, layer);
            let bottom = Tooltip::new("tile-tooltip-bottom")
                .trigger(
                    Button::new("Bottom")
                        .variant(Variant::Secondary)
                        .size(Size::Md)
                        .build(k),
                )
                .label("Below trigger")
                .placement(Placement::Bottom)
                .open(false)
                .build(k, layer);
            row().gap(12.0).items_center().child(top).child(bottom)
        }
        _ => return None,
    })
}
