//! Surfaces page: Surface, Card, Typography, Separator, Skeleton, Spinner, ScrollShadow, HeroIcon, Alert, Avatar.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::theme::SkeletonAnimation;
use rune_heroui::{
    Alert, AlertStatus, Avatar, AvatarGroup, AvatarGroupCount, AvatarGroupOverlap, AvatarSize,
    AvatarVariant, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, CardVariant,
    Chip, ChipVariant, Code, Color, Heading, HeadingLevel, HeroIcon, IconName, Orientation,
    ProgressCircle, Prominence, ScrollShadow, ScrollShadowVisibility, SelectionMode, Separator,
    SeparatorVariant, Size, Skeleton, Spinner, SpinnerSize, Surface, Table, TableAlign,
    TableColumn, TableRow, TableSortDirection, Text, TextColor, TextSize, TextWeight, Variant,
};

use crate::state::GalleryState;
use crate::ui::{page_header, section_card, wrap_row};

const ICON_SHOWCASE: [(&str, IconName); 24] = [
    ("Sparkles", IconName::Sparkles),
    ("Rocket", IconName::Rocket),
    ("ShieldCheck", IconName::ShieldCheck),
    ("Palette", IconName::Palette),
    ("Layers", IconName::Layers),
    ("Compass", IconName::Compass),
    ("Search", IconName::Search),
    ("Settings", IconName::Settings),
    ("Bell", IconName::Bell),
    ("Mail", IconName::Mail),
    ("Calendar", IconName::Calendar),
    ("Clock", IconName::Clock),
    ("FolderOpen", IconName::FolderOpen),
    ("FileCode", IconName::FileCode),
    ("GitBranch", IconName::GitBranch),
    ("Terminal", IconName::Terminal),
    ("Database", IconName::Database),
    ("Cloud", IconName::Cloud),
    ("Zap", IconName::Zap),
    ("Heart", IconName::Heart),
    ("Star", IconName::Star),
    ("User", IconName::User),
    ("Globe", IconName::Globe),
    ("Info", IconName::Info),
];

pub fn render_component(slug: &str, s: &GalleryState, k: &Kit) -> Option<El> {
    match slug {
        "surface" | "card" => Some(surface_card(k)),
        "typography" => Some(typo_card(k)),
        "separator" => Some(sep_card(k)),
        "progresscircle" | "table" => Some(progress_table_card(s, k)),
        "skeleton" | "spinner" | "scrollshadow" => Some(extras_cards(s, k).0),
        "heroicon" => Some(extras_cards(s, k).1),
        "alert" => Some(extras_cards(s, k).2),
        "avatar" => Some(extras_cards(s, k).3),
        _ => None,
    }
}

pub fn view(s: &GalleryState, k: &Kit) -> El {
    let surface_card = surface_card(k);
    let typo_card = typo_card(k);
    let progress_table_card = progress_table_card(s, k);
    let (feedback_card, icon_card, alert_card, avatar_card) = extras_cards(s, k);

    col()
        .key("page-surfaces")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "surfaces-header",
            "Surfaces & Display",
            "Containers, typography, tables, loaders, vector icons, alerts, and avatars.",
            k,
        ))
        .child(surface_card)
        .child(typo_card)
        .child(progress_table_card)
        .child(feedback_card)
        .child(icon_card)
        .child(alert_card)
        .child(avatar_card)
}

fn surface_card(k: &Kit) -> El {
    let mut surface_row = wrap_row("surface-prominences", 12.0);
    for p in Prominence::ALL {
        let mut tile = Surface::new()
            .key(format!("surface-{p:?}"))
            .variant(p)
            .w(212.0)
            .padding(14.0)
            .gap(4.0);
        if p == Prominence::Transparent {
            tile = tile.bordered(1.0);
        }
        surface_row = surface_row.child(
            tile.child(
                Text::new(p.label())
                    .size(TextSize::Sm)
                    .weight(TextWeight::Semibold)
                    .build(k),
            )
            .child(
                Text::new(format!("::{p:?}"))
                    .size(TextSize::Xs)
                    .color(TextColor::Muted)
                    .mono(true)
                    .wrap(true)
                    .build(k),
            )
            .build(k),
        );
    }

    let mut card_row = wrap_row("card-variants", 12.0);
    for cv in CardVariant::ALL {
        card_row = card_row.child(
            Card::new()
                .key(format!("card-var-{cv:?}"))
                .variant(cv)
                .w(212.0)
                .header(
                    CardHeader::new()
                        .child(CardTitle::new(cv.label()).build(k))
                        .child(CardDescription::new("Card surface slot").build(k))
                        .build(k),
                )
                .content(
                    CardContent::new()
                        .child(
                            Text::new("Consistent inner padding and corner radius.")
                                .size(TextSize::Xs)
                                .color(TextColor::Muted)
                                .wrap(true)
                                .build(k),
                        )
                        .build(k),
                )
                .build(k),
        );
    }

    section_card(
        "surfaces-ladder-card",
        "Surface & Card Ladder",
        "Background prominence steps for layered containers in light and dark appearances.",
        col().w_full().gap(16.0).child(surface_row).child(card_row),
        k,
    )
}

fn typo_card(k: &Kit) -> El {
    let mut headings = col().key("typo-headings").w_full().gap(4.0);
    for level in HeadingLevel::ALL {
        headings = headings.child(
            Heading::new(level, format!("Heading H{} — type scale", level.as_u8())).build(k),
        );
    }

    let body_copy = col()
        .key("typo-body")
        .w_full()
        .gap(8.0)
        .child(
            Text::new("Base text (16/28) — Designed for readable desktop prose.")
                .size(TextSize::Base)
                .wrap(true)
                .build(k),
        )
        .child(
            Text::new(
                "Small muted text (14/24) — Great for card descriptions and secondary metadata.",
            )
            .size(TextSize::Sm)
            .color(TextColor::Muted)
            .wrap(true)
            .build(k),
        )
        .child(
            wrap_row("typo-inline-row", 10.0)
                .child(
                    Text::new("Extra small (12/20) Accent role")
                        .size(TextSize::Xs)
                        .weight(TextWeight::Semibold)
                        .color(TextColor::Role(Color::Accent))
                        .build(k),
                )
                .child(Code::new("cargo test --all-features").build(k)),
        );

    section_card(
        "surfaces-typo-card",
        "Typography & Separator",
        "Semantic headings H1–H6, body text scales, inline Code chip, and Separator variants.",
        col()
            .w_full()
            .gap(14.0)
            .child(headings)
            .child(Separator::new().variant(SeparatorVariant::Default).build(k))
            .child(body_copy)
            .child(
                row()
                    .w_full()
                    .h(28.0)
                    .gap(12.0)
                    .center_y()
                    .child(Text::new("Left").size(TextSize::Xs).build(k))
                    .child(
                        Separator::new()
                            .orientation(Orientation::Vertical)
                            .variant(SeparatorVariant::Secondary)
                            .build(k),
                    )
                    .child(Text::new("Center").size(TextSize::Xs).build(k))
                    .child(
                        Separator::new()
                            .orientation(Orientation::Vertical)
                            .variant(SeparatorVariant::Tertiary)
                            .build(k),
                    )
                    .child(Text::new("Right").size(TextSize::Xs).build(k)),
            ),
        k,
    )
}

fn progress_table_card(s: &GalleryState, k: &Kit) -> El {
    let progress_circle_row = wrap_row("surfaces-progress-circle-row", 16.0)
        .child(
            ProgressCircle::new()
                .key("pc-sm")
                .size(Size::Sm)
                .value(s.progress_circle_val)
                .color(Color::Accent)
                .build(k),
        )
        .child(
            ProgressCircle::new()
                .key("pc-md")
                .size(Size::Md)
                .value(s.progress_circle_val)
                .color(Color::Success)
                .build(k),
        )
        .child(
            ProgressCircle::new()
                .key("pc-lg")
                .size(Size::Lg)
                .value(s.progress_circle_val)
                .color(Color::Warning)
                .build(k),
        )
        .child(
            ProgressCircle::new()
                .key("pc-indet")
                .size(Size::Md)
                .color(Color::Accent)
                .is_indeterminate(true)
                .build(k),
        );

    let status_chip = |label: &'static str, color: Color| {
        Chip::new(label)
            .color(color)
            .variant(ChipVariant::Soft)
            .size(Size::Sm)
            .build(k)
    };
    let mut table_builder = Table::new()
        .key("surfaces-heroui-table")
        .label("Team members")
        .w_full()
        .selection_mode(SelectionMode::Single)
        .column(TableColumn::new("Name").width(180.0).sortable(true))
        .column(
            TableColumn::new("Role")
                .width(140.0)
                .align(TableAlign::Center)
                .header_align(TableAlign::Start),
        )
        .column(
            TableColumn::new("Status")
                .width(120.0)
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
        .on_sort(|st: &mut GalleryState, col_name: &str| {
            let next_dir = match st.table_sort.as_ref() {
                Some(cur)
                    if cur.column == col_name && cur.direction == TableSortDirection::Ascending =>
                {
                    TableSortDirection::Descending
                }
                _ => TableSortDirection::Ascending,
            };
            st.table_sort = Some(rune_heroui::TableSort::new(col_name, next_dir));
        })
        .on_selection_change(|st: &mut GalleryState, row_key: &str| {
            st.table_selected = Some(row_key.to_owned());
        });
    if let Some(sort) = &s.table_sort {
        table_builder = table_builder.sort(sort.clone());
    }
    if let Some(sel) = &s.table_selected {
        table_builder = table_builder.selected_keys([sel.clone()]);
    }

    section_card(
        "surfaces-progress-table-card",
        "ProgressCircle & Table",
        "Circular determinate/indeterminate progress rings and primary tray data table.",
        col()
            .w_full()
            .gap(16.0)
            .child(progress_circle_row)
            .child(table_builder.build(k)),
        k,
    )
}

fn sep_card(k: &Kit) -> El {
    section_card(
        "surfaces-sep-card",
        "Separator",
        "Horizontal and vertical dividers across prominence variants.",
        col()
            .w_full()
            .gap(12.0)
            .child(
                Separator::new()
                    .key("sep-extras-default")
                    .variant(SeparatorVariant::Default)
                    .build(k),
            )
            .child(
                row()
                    .w_full()
                    .h(28.0)
                    .gap(12.0)
                    .center_y()
                    .child(Text::new("Left").size(TextSize::Xs).build(k))
                    .child(
                        Separator::new()
                            .key("sep-extras-v-secondary")
                            .orientation(Orientation::Vertical)
                            .variant(SeparatorVariant::Secondary)
                            .build(k),
                    )
                    .child(Text::new("Center").size(TextSize::Xs).build(k))
                    .child(
                        Separator::new()
                            .key("sep-extras-v-tertiary")
                            .orientation(Orientation::Vertical)
                            .variant(SeparatorVariant::Tertiary)
                            .build(k),
                    )
                    .child(Text::new("Right").size(TextSize::Xs).build(k)),
            ),
        k,
    )
}

/// Above-the-fold view showing `Separator`, `Skeleton`, `Spinner`, `ScrollShadow`, `HeroIcon`, `Alert`, and `Avatar`.
pub fn view_extras(s: &GalleryState, k: &Kit) -> El {
    let sep_card = sep_card(k);
    let (feedback_card, icon_card, alert_card, avatar_card) = extras_cards(s, k);

    col()
        .key("page-surfaces-extras")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "surfaces-extras-header",
            "Loaders, Icons, Alerts & Avatars",
            "Separators, skeletons, spinners, scroll shadow, Lucide icons, alerts, and avatars.",
            k,
        ))
        .child(sep_card)
        .child(feedback_card)
        .child(avatar_card)
        .child(alert_card)
        .child(icon_card)
}

fn extras_cards(s: &GalleryState, k: &Kit) -> (El, El, El, El) {
    let loading_row = row()
        .key("loading-row")
        .w_full()
        .gap(24.0)
        .flex_wrap()
        .child(
            row()
                .key("skeleton-demo")
                .gap(12.0)
                .center_y()
                .child(
                    Skeleton::new()
                        .key("skeleton-avatar")
                        .circle(42.0)
                        .animation(SkeletonAnimation::Shimmer)
                        .build(k),
                )
                .child(
                    col()
                        .gap(8.0)
                        .child(
                            Skeleton::new()
                                .key("skeleton-line-1")
                                .w(180.0)
                                .h(12.0)
                                .animation(SkeletonAnimation::Shimmer)
                                .build(k),
                        )
                        .child(
                            Skeleton::new()
                                .key("skeleton-lines")
                                .w(220.0)
                                .h(10.0)
                                .lines(2)
                                .animation(SkeletonAnimation::Pulse)
                                .build(k),
                        ),
                ),
        )
        .child(
            col()
                .key("spinner-demo")
                .gap(8.0)
                .child(
                    Text::new("Spinner sizes & colors")
                        .size(TextSize::Xs)
                        .weight(TextWeight::Semibold)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(
                    wrap_row("spinner-row", 14.0)
                        .child(
                            Spinner::new()
                                .key("spinner-sm-default")
                                .size(SpinnerSize::Sm)
                                .color(Color::Default)
                                .build(k),
                        )
                        .child(
                            Spinner::new()
                                .key("spinner-sm-accent")
                                .size(SpinnerSize::Sm)
                                .color(Color::Accent)
                                .build(k),
                        )
                        .child(
                            Spinner::new()
                                .key("spinner-md-success")
                                .size(SpinnerSize::Md)
                                .color(Color::Success)
                                .build(k),
                        )
                        .child(
                            Spinner::new()
                                .key("spinner-lg-warning")
                                .size(SpinnerSize::Lg)
                                .color(Color::Warning)
                                .build(k),
                        )
                        .child(
                            Spinner::new()
                                .key("spinner-xl-danger")
                                .size(SpinnerSize::Xl)
                                .color(Color::Danger)
                                .build(k),
                        ),
                ),
        );

    let scroll_items = (1..=10).map(|idx| {
        Surface::new()
            .key(format!("shadow-item-{idx}"))
            .variant(Prominence::Secondary)
            .w_full()
            .padding(10.0)
            .child(
                Text::new(format!(
                    "Scrollable entry #{idx} — smooth edge fade via ScrollShadow"
                ))
                .size(TextSize::Xs)
                .build(k),
            )
            .build(k)
    });
    let shadow_demo = ScrollShadow::new()
        .key("surfaces-scroll-shadow")
        .h(140.0)
        .visibility(ScrollShadowVisibility::Auto)
        .gap(8.0)
        .children(scroll_items)
        .build(k);

    let feedback_card = section_card(
        "surfaces-feedback-card",
        "Skeleton, Spinner & ScrollShadow",
        "Shimmer and pulse skeletons, role-colored spinners, and auto-fading scroll viewports.",
        col()
            .w_full()
            .gap(16.0)
            .child(loading_row)
            .child(Separator::new().key("sep-feedback-mid").build(k))
            .child(shadow_demo),
        k,
    );

    let mut icon_grid = wrap_row("hero-icon-grid", 10.0);
    for (label, name) in ICON_SHOWCASE {
        icon_grid = icon_grid.child(
            Surface::new()
                .key(format!("icon-tile-{label}"))
                .variant(Prominence::Secondary)
                .w(112.0)
                .padding(10.0)
                .gap(6.0)
                .child(
                    row().w_full().justify_center().child(
                        HeroIcon::new(name)
                            .size_px(20.0)
                            .role_color(Color::Accent)
                            .build(k),
                    ),
                )
                .child(
                    Text::new(label)
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .truncate(true)
                        .build(k),
                )
                .build(k),
        );
    }

    let icon_card = section_card(
        "surfaces-icons-card",
        "HeroIcon (Lucide Subset)",
        "Showing 24 of 245 bundled Lucide icons rendered directly as Rune vector icons.",
        icon_grid,
        k,
    );

    let mut alerts_col = col().key("surfaces-alerts").w_full().gap(10.0);
    let mut dismissed_any = false;
    for (idx, status) in AlertStatus::ALL.into_iter().enumerate() {
        if s.surfaces_alert_open[idx] {
            alerts_col = alerts_col.child(
                Alert::new(format!("{} Alert", status.label()))
                    .key(format!("alert-{status:?}"))
                    .status(status)
                    .description(format!(
                        "Semantic AlertStatus::{status:?} surface with role-tinted indicator and dismiss action."
                    ))
                    .on_dismiss(move |st: &mut GalleryState| {
                        st.surfaces_alert_open[idx] = false;
                    })
                    .build(k),
            );
        } else {
            dismissed_any = true;
        }
    }
    if dismissed_any {
        alerts_col = alerts_col.child(
            Button::new("Restore all alerts")
                .key("surfaces-restore-alerts")
                .variant(Variant::Outline)
                .size(Size::Sm)
                .leading_icon(IconName::RotateCcw)
                .on_press(|st: &mut GalleryState| st.surfaces_alert_open = [true; 5])
                .build(k),
        );
    }

    let alert_card = section_card(
        "surfaces-alert-card",
        "Alert",
        "All five semantic AlertStatus tones with interactive dismissal.",
        alerts_col,
        k,
    );

    let avatars_row = wrap_row("surfaces-avatars-row", 16.0)
        .child(
            Avatar::new()
                .key("av-sm")
                .name("Ada Lovelace")
                .size(AvatarSize::Sm)
                .color(Color::Accent)
                .build(k),
        )
        .child(
            Avatar::new()
                .key("av-md")
                .name("Grace Hopper")
                .size(AvatarSize::Md)
                .variant(AvatarVariant::Soft)
                .color(Color::Success)
                .build(k),
        )
        .child(
            Avatar::new()
                .key("av-lg")
                .name("Alan Turing")
                .size(AvatarSize::Lg)
                .color(Color::Warning)
                .build(k),
        )
        .child(
            AvatarGroup::new()
                .key("av-group-ring")
                .size(AvatarSize::Md)
                .overlap(AvatarGroupOverlap::Ring)
                .seam_color(k.c.bg_base)
                .child(
                    Avatar::new()
                        .key("avg-1")
                        .name("Linus Torvalds")
                        .color(Color::Accent),
                )
                .child(
                    Avatar::new()
                        .key("avg-2")
                        .name("Margaret Hamilton")
                        .color(Color::Success),
                )
                .child(
                    Avatar::new()
                        .key("avg-3")
                        .name("Ken Thompson")
                        .color(Color::Danger),
                )
                .count(AvatarGroupCount::new("+9").key("avg-count"))
                .build(k),
        );

    let avatar_card = section_card(
        "surfaces-avatar-card",
        "Avatar & AvatarGroup",
        "Initials fallback, Default and Soft variants, sizes Sm/Md/Lg, ring overlap, and +N overflow.",
        avatars_row,
        k,
    );

    (feedback_card, icon_card, alert_card, avatar_card)
}
