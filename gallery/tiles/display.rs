//! Parity tile renderers for the 9 display components vs HeroGPUI's `.shots/*-tile*-v3.png`.

use rune::{El, TextStyle, col, row, text};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Alert, AlertStatus, Avatar, AvatarSize, Card, CardDescription, CardFooter, CardHeader,
    CardTitle, Chip, ChipVariant, Color, HeroIcon, IconName, Link, ProgressCircle, Prominence,
    ScrollShadow, ScrollShadowVisibility, Separator, Size, Skeleton, Spinner, SpinnerSize, Surface,
    Table, TableAlign, TableColumn, TableRow, Text, TextSize,
};

use crate::state::GalleryState;

/// Renders one display parity tile (`624×361` centered stage supplied by caller).
pub fn render(
    slug: &str,
    s: &GalleryState,
    k: &Kit,
    dark: bool,
    _layer: &mut Vec<El>,
) -> Option<El> {
    let theme = s.accent.build_theme(dark);
    let el = match slug {
        "alert" => col().w(560.0).child(
            Alert::new("New features available")
                .key("tile-alert")
                .status(AlertStatus::Default)
                .radius(24.0)
                .description(
                    "Check out our latest updates including dark mode support and improved accessibility features.",
                )
                .build(k),
        ),
        "avatar" => Avatar::new()
            .key("tile-avatar")
            .name("Jane Doe")
            .size(AvatarSize::Md)
            .build(k),
        "card" => Card::new()
            .key("tile-card")
            .w(400.0)
            .radius(24.0)
            .child(
                HeroIcon::new(IconName::Key)
                    .size_px(24.0)
                    .role_color(Color::Accent)
                    .build(k),
            )
            .child(
                CardHeader::new()
                    .child(CardTitle::new("Become an Acme Creator!").build(k))
                    .child(
                        CardDescription::new(
                            "Visit the Acme Creator Hub to sign up today and start earning credits from your fans and followers.",
                        )
                        .build(k),
                    )
                    .build(k),
            )
            .footer(
                CardFooter::new()
                    .child(
                        Link::new("Creator Hub")
                            .href("https://porabuild.com/runeheroui")
                            .is_external(true)
                            .color(Color::Default)
                            .size(Size::Md)
                            .build(k),
                    )
                    .build(k),
            )
            .build(k),
        "heroicon" => {
            const ICONS: [(&str, IconName); 12] = [
                ("Sparkles", IconName::Sparkles),
                ("Rocket", IconName::Rocket),
                ("ShieldCheck", IconName::ShieldCheck),
                ("Palette", IconName::Palette),
                ("Layers", IconName::Layers),
                ("Search", IconName::Search),
                ("Settings", IconName::Settings),
                ("Terminal", IconName::Terminal),
                ("Calendar", IconName::Calendar),
                ("GitBranch", IconName::GitBranch),
                ("Zap", IconName::Zap),
                ("Globe", IconName::Globe),
            ];
            let mut grid = col().key("tile-heroicon").gap(12.0).items_center();
            for chunk in ICONS.chunks(4) {
                let mut r = row().gap(12.0).items_center();
                for &(label, icon_name) in chunk {
                    r = r.child(
                        Surface::new()
                            .key(format!("tile-heroicon-{label}"))
                            .variant(Prominence::Secondary)
                            .w(118.0)
                            .padding(12.0)
                            .gap(6.0)
                            .child(
                                row().w_full().justify_center().child(
                                    HeroIcon::new(icon_name)
                                        .size_px(20.0)
                                        .role_color(Color::Accent)
                                        .build(k),
                                ),
                            )
                            .child(
                                row().w_full().justify_center().child(
                                    Text::new(label)
                                        .size(TextSize::Xs)
                                        .color(rune_heroui::TextColor::Muted)
                                        .truncate(true)
                                        .build(k),
                                ),
                            )
                            .build(k),
                    );
                }
                grid = grid.child(r);
            }
            grid
        }
        "progresscircle" => ProgressCircle::new()
            .key("tile-progresscircle")
            .value(60.0)
            .size(Size::Md)
            .color(Color::Accent)
            .label("Loading progress")
            .build(k),
        "scrollshadow" => {
            let rows = (1..=14).map(|i| {
                row().w_full().h(40.0).justify_center().items_start().child(
                    text(format!("Row {i} of fourteen"))
                        .font(TextStyle::new(14.0, 400.0).lh(14.0))
                        .color(theme.colors.foreground),
                )
            });
            ScrollShadow::new()
                .key("tile-scrollshadow")
                .w(140.0)
                .h(180.0)
                .gap(0.0)
                .padding(0.0)
                .size(40.0)
                .visibility(ScrollShadowVisibility::Auto)
                .child(col().w_full().pt(10.0).children(rows))
                .build(k)
        }
        "separator" => col()
            .key("tile-separator")
            .gap(12.0)
            .child(
                text("Above")
                    .font(TextStyle::new(14.0, 400.0).lh(20.0))
                    .color(theme.colors.foreground),
            )
            .child(Separator::new().build(k))
            .child(
                text("Below")
                    .font(TextStyle::new(14.0, 400.0).lh(20.0))
                    .color(theme.colors.foreground),
            ),
        "skeleton" => col()
            .key("tile-skeleton")
            .w(250.0)
            .items_start()
            .gap(20.0)
            .child(Skeleton::new().size(218.0, 128.0).radius(8.0).build(k))
            .child(
                col()
                    .items_start()
                    .gap(12.0)
                    .child(
                        Skeleton::new()
                            .size(218.0 * 0.6, 12.0)
                            .radius(8.0)
                            .build(k),
                    )
                    .child(
                        Skeleton::new()
                            .size(218.0 * 0.8, 12.0)
                            .radius(8.0)
                            .build(k),
                    )
                    .child(
                        Skeleton::new()
                            .size(218.0 * 0.4, 12.0)
                            .radius(8.0)
                            .build(k),
                    ),
            ),
        "spinner" => Spinner::new()
            .key("tile-spinner")
            .size(SpinnerSize::Md)
            .color(Color::Accent)
            .build(k),
        "surface" => Surface::new()
            .key("tile-surface")
            .variant(Prominence::Default)
            .padding(24.0)
            .radius(0.0)
            .elevated(false)
            .child(
                text("A surface groups related content.")
                    .font(TextStyle::new(14.0, 400.0).lh(20.0))
                    .color(theme.colors.foreground),
            )
            .build(k),
        "table" => {
            let status_chip = |label: &'static str, color: Color| {
                Chip::new(label)
                    .color(color)
                    .variant(ChipVariant::Soft)
                    .size(Size::Sm)
                    .build(k)
            };
            Table::new()
                .key("tile-table")
                .label("Team members")
                .w(287.0)
                .column(TableColumn::new("Name").width(114.0))
                .column(
                    TableColumn::new("Role")
                        .width(86.0)
                        .align(TableAlign::Center)
                        .header_align(TableAlign::Start),
                )
                .column(
                    TableColumn::new("Status")
                        .width(79.0)
                        .align(TableAlign::Center)
                        .header_align(TableAlign::Start),
                )
                .row(
                    TableRow::new("tony")
                        .text_value("Tony Reichert")
                        .text_cell("Tony Reichert")
                        .text_cell("CEO")
                        .el_cell(status_chip("Active", Color::Success)),
                )
                .row(
                    TableRow::new("zoey")
                        .text_value("Zoey Lang")
                        .text_cell("Zoey Lang")
                        .text_cell("Tech Lead")
                        .el_cell(status_chip("Paused", Color::Warning)),
                )
                .row(
                    TableRow::new("jane")
                        .text_value("Jane Fisher")
                        .text_cell("Jane Fisher")
                        .text_cell("Designer")
                        .el_cell(status_chip("Vacation", Color::Danger)),
                )
                .build(k)
        }
        "typography" => Text::new(
            "Typography sets the size, weight and line height of a run of text.",
        )
        .key("tile-typography")
        .size(TextSize::Base)
        .wrap(false)
        .build(k),
        _ => return None,
    };
    Some(el)
}
