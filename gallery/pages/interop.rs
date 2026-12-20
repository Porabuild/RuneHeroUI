//! Interop page: side-by-side native `rune-kit` widgets and HeroUI v3 components sharing one `Kit`.

use std::borrow::Cow;

use rune::{Align, El, col, row};
use rune_heroui::kit::{self, Kit};
use rune_heroui::{
    Alert, AlertStatus, Badge, BadgeVariant, Button, Chip, ChipVariant, Color, Kbd, KbdKey, Size,
    Switch, Text, TextColor, TextSize, TextWeight, Variant,
};

use crate::state::GalleryState;
use crate::ui::{page_header, section_card, wrap_row};

const CRATE_ROWS: [(&str, &str, &str, &str); 5] = [
    (
        "rune-heroui::core",
        env!("CARGO_PKG_VERSION"),
        "Pure",
        "Enums, OKLCH math, filter, selection, validation",
    ),
    (
        "rune-heroui::theme",
        env!("CARGO_PKG_VERSION"),
        "Tokens",
        "OKLCH palette, Lucide glyphs, Kit adapter",
    ),
    (
        "rune-heroui::components",
        env!("CARGO_PKG_VERSION"),
        "UI",
        "Display, buttons, forms, overlays, colors, dates",
    ),
    (
        "rune-heroui::kit",
        env!("CARGO_PKG_VERSION"),
        "Interop",
        "Native rune-kit controls sharing the same Kit",
    ),
    (
        "rune-heroui-gallery",
        env!("CARGO_PKG_VERSION"),
        "App",
        "Interactive desktop, headless & WebAssembly showcase",
    ),
];

pub fn view(s: &GalleryState, k: &Kit) -> El {
    let heroui_side = col()
        .key("interop-heroui-col")
        .w(0.0)
        .grow(1.0)
        .min_w(280.0)
        .gap(12.0)
        .child(
            Text::new("RuneHeroUI Components")
                .size(TextSize::Sm)
                .weight(TextWeight::Semibold)
                .build(k),
        )
        .child(
            Alert::new("RuneHeroUI Alert")
                .key("interop-heroui-alert")
                .status(AlertStatus::Success)
                .description("Styled from HeroTokens attached via Kit::with_ext.")
                .build(k),
        )
        .child(
            wrap_row("interop-heroui-chips", 8.0)
                .child(
                    Chip::new("Accent")
                        .variant(ChipVariant::Soft)
                        .color(Color::Accent)
                        .size(Size::Sm)
                        .build(k),
                )
                .child(
                    Badge::new(concat!("v", env!("CARGO_PKG_VERSION")))
                        .variant(BadgeVariant::Primary)
                        .color(Color::Success)
                        .size(Size::Sm)
                        .build(k),
                )
                .child(
                    Kbd::new()
                        .size(Size::Sm)
                        .abbr(KbdKey::Command)
                        .text("K")
                        .build(k),
                ),
        )
        .child(
            wrap_row("interop-heroui-actions", 10.0)
                .child(
                    Switch::new(s.interop_switch)
                        .key("interop-heroui-switch")
                        .label("Sync Kit")
                        .on_change(|st: &mut GalleryState, on: bool| st.interop_switch = on)
                        .build(k),
                )
                .child(
                    Button::new("RuneHeroUI Primary")
                        .key("interop-heroui-btn")
                        .variant(Variant::Primary)
                        .size(Size::Sm)
                        .build(k),
                ),
        );

    let mut kit_callout = kit::Callout::info()
        .title("Native rune-kit Callout")
        .description("Reads Palette, Elevation, Glyphs, and Metrics from the exact same Kit.")
        .on_close(|st: &mut GalleryState| st.interop_callout_open = false)
        .build(k)
        .key("interop-kit-callout");
    if !s.interop_callout_open {
        kit_callout = Button::new("Restore Callout")
            .key("interop-restore-callout")
            .variant(Variant::Ghost)
            .size(Size::Sm)
            .on_press(|st: &mut GalleryState| st.interop_callout_open = true)
            .build(k);
    }

    let kit_side = col()
        .key("interop-kit-col")
        .w(0.0)
        .grow(1.0)
        .min_w(280.0)
        .gap(12.0)
        .child(
            Text::new("Native rune-kit Widgets")
                .size(TextSize::Sm)
                .weight(TextWeight::Semibold)
                .build(k),
        )
        .child(kit_callout)
        .child(
            wrap_row("interop-kit-badges", 8.0)
                .child(
                    kit::Badge::new("Accent")
                        .variant(kit::BadgeVariant::Accent)
                        .build(k)
                        .key("kit-badge-accent"),
                )
                .child(
                    kit::Badge::new("Success")
                        .variant(kit::BadgeVariant::Success)
                        .build(k)
                        .key("kit-badge-success"),
                )
                .child(
                    kit::Badge::new("Warning")
                        .variant(kit::BadgeVariant::Warning)
                        .build(k)
                        .key("kit-badge-warning"),
                )
                .child(
                    kit::Badge::new("Danger")
                        .variant(kit::BadgeVariant::Danger)
                        .build(k)
                        .key("kit-badge-danger"),
                )
                .child(
                    kit::Keybind::new(&["Cmd", "K"])
                        .build(k)
                        .key("kit-keybind-cmdk"),
                ),
        )
        .child(
            kit::Callout::warning()
                .title("Switch theme presets above")
                .description("Watch both columns recolor simultaneously under one Kit.")
                .build(k)
                .key("interop-kit-warning"),
        );

    let side_by_side = section_card(
        "interop-compare-card",
        "Side-by-Side Token Parity",
        "RuneHeroUI components and native rune-kit widgets styled by the exact same to_kit(&theme).",
        row()
            .w_full()
            .gap(20.0)
            .flex_wrap()
            .child(heroui_side)
            .child(kit_side),
        k,
    );

    let table = kit::Table::new(
        |st: &GalleryState| &st.interop_table,
        |st: &mut GalleryState| &mut st.interop_table,
        |_| CRATE_ROWS.len(),
        |_, i| Cow::Owned(format!("crate-{i}")),
    )
    .name("RuneHeroUI modules")
    .column(kit::TableColumn::new("name", "Module").width(210.0))
    .column(
        kit::TableColumn::new("ver", "Version")
            .width(72.0)
            .align(Align::End)
            .resizable(false),
    )
    .column(
        kit::TableColumn::new("layer", "Layer")
            .width(84.0)
            .resizable(false),
    )
    .column(
        kit::TableColumn::new("role", "Responsibility")
            .flex(1.0)
            .min(200.0),
    )
    .cell(|_, i, col_id| {
        let (name, ver, layer, role) = CRATE_ROWS[i];
        match col_id {
            "name" => kit::Cell::text(name).mono(),
            "ver" => kit::Cell::text(ver).mono().muted(),
            "layer" => kit::Cell::text(layer),
            _ => kit::Cell::text(role).muted(),
        }
    })
    .zebra(true)
    .build(s, k)
    .w_full()
    .h(220.0);

    let table_card = section_card(
        "interop-table-card",
        "Native rune-kit Table",
        "High-density virtualized table inheriting RuneHeroUI surfaces, borders, accent focus, and typography.",
        table,
        k,
    );

    let tree = kit::Tree::new(
        |st: &GalleryState| &st.interop_files,
        |st: &mut GalleryState| &mut st.interop_files,
        kit::FileNode::label,
    )
    .name("RuneHeroUI source files")
    .row(kit::TreeItem::file)
    .on_select(|st: &mut GalleryState, id: &str, _| {
        st.interop_selected_file = id.to_owned();
    })
    .build(s, k)
    .w_full()
    .h(240.0);

    let tree_card = section_card(
        "interop-tree-card",
        "Native rune-kit FileTree",
        "Expandable source tree rendered with Lucide kit_glyphs() and shared selection tokens.",
        col().w_full().gap(10.0).child(tree).child(
            Text::new(format!("Selected file: {}", s.interop_selected_file))
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .mono(true)
                .build(k),
        ),
        k,
    );

    col()
        .key("page-interop")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "interop-header",
            "rune-kit Interop",
            "Compose RuneHeroUI components and rich rune-kit desktop primitives inside one unified Kit.",
            k,
        ))
        .child(side_by_side)
        .child(table_card)
        .child(tree_card)
}
