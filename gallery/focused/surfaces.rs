//! Focused 1-to-1 interactive demos for the 12 Display & Surfaces components.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::theme::SkeletonAnimation;
use rune_heroui::{
    Alert, AlertStatus, Avatar, AvatarGroup, AvatarGroupCount, AvatarGroupOverlap, AvatarSize,
    AvatarVariant, Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
    CardVariant, Chip, ChipVariant, Code, Color, Heading, HeadingLevel, HeroIcon, IconName,
    Orientation, ProgressCircle, Prominence, ScrollShadow, ScrollShadowVisibility, SelectionMode,
    Separator, SeparatorVariant, Size, Skeleton, Spinner, SpinnerSize, Surface, Table, TableAlign,
    TableColumn, TableRow, TableSort, TableSortDirection, Text, TextColor, TextSize, TextWeight,
    Variant,
};

use crate::state::GalleryState;
use crate::ui::wrap_row;

use super::FocusedDemo;

const HERO_ICONS: [(&str, IconName); 18] = [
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
    ("Zap", IconName::Zap),
    ("Globe", IconName::Globe),
];

pub fn render(slug: &str, s: &GalleryState, k: &Kit) -> Option<FocusedDemo> {
    let body = match slug {
        "alert" => alert_demo(s, k),
        "avatar" => avatar_demo(k),
        "card" => card_demo(s, k),
        "heroicon" => heroicon_demo(k),
        "progresscircle" => progress_circle_demo(s, k),
        "scrollshadow" => scroll_shadow_demo(k),
        "separator" => separator_demo(k),
        "skeleton" => skeleton_demo(k),
        "spinner" => spinner_demo(k),
        "surface" => surface_demo(k),
        "table" => table_demo(s, k),
        "typography" => typography_demo(k),
        _ => return None,
    };
    Some(FocusedDemo::center(body))
}

fn alert_demo(s: &GalleryState, k: &Kit) -> El {
    let tones = [
        (
            0,
            AlertStatus::Default,
            "Default",
            "Role-tinted status indicator with dismiss action.",
        ),
        (
            1,
            AlertStatus::Success,
            "Success",
            "All headless runtime checks passed cleanly.",
        ),
        (
            2,
            AlertStatus::Danger,
            "Danger",
            "Verification failed on one or more targets.",
        ),
    ];
    let mut stack = col().key("focused-alerts").w(540.0).max_w_full().gap(10.0);
    let mut dismissed_any = false;
    for (idx, status, title, desc) in tones {
        if s.surfaces_alert_open[idx] {
            stack = stack.child(
                Alert::new(format!("{title} Alert"))
                    .key(format!("focused-alert-{status:?}"))
                    .status(status)
                    .description(desc)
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
        stack = stack.child(
            row().justify_center().child(
                Button::new("Restore alerts")
                    .key("focused-restore-alerts")
                    .variant(Variant::Outline)
                    .size(Size::Sm)
                    .leading_icon(IconName::RotateCcw)
                    .on_press(|st: &mut GalleryState| {
                        st.surfaces_alert_open[0] = true;
                        st.surfaces_alert_open[1] = true;
                        st.surfaces_alert_open[2] = true;
                    })
                    .build(k),
            ),
        );
    }
    stack
}

fn avatar_demo(k: &Kit) -> El {
    row()
        .key("focused-avatar-row")
        .gap(16.0)
        .flex_wrap()
        .center()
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
        )
}

fn card_demo(s: &GalleryState, k: &Kit) -> El {
    col().w(400.0).max_w_full().child(
        Card::new()
            .key("focused-card")
            .variant(CardVariant::Default)
            .w_full()
            .header(
                CardHeader::new()
                    .child(CardTitle::new("Workspace Snapshot").build(k))
                    .child(
                        CardDescription::new(
                            "Consistent inner padding, border hairline, and slots.",
                        )
                        .build(k),
                    )
                    .build(k),
            )
            .content(
                CardContent::new()
                    .child(
                        Text::new(format!("Card action count: {}", s.btn_presses))
                            .size(TextSize::Sm)
                            .color(TextColor::Muted)
                            .build(k),
                    )
                    .build(k),
            )
            .footer(
                CardFooter::new()
                    .child(
                        Button::new("Trigger action")
                            .key("focused-card-action")
                            .variant(Variant::Primary)
                            .size(Size::Sm)
                            .is_disabled(s.focused_disabled)
                            .is_pending(s.focused_pending)
                            .on_press(|st: &mut GalleryState| {
                                st.btn_presses += 1;
                                st.btn_last_action = "Card action pressed".to_owned();
                            })
                            .build(k),
                    )
                    .build(k),
            )
            .build(k),
    )
}

fn heroicon_demo(k: &Kit) -> El {
    let mut grid = col().key("focused-heroicon-grid").gap(10.0).items_center();
    for (idx, chunk) in HERO_ICONS.chunks(6).enumerate() {
        let mut r = wrap_row(&format!("focused-heroicon-row-{idx}"), 10.0).justify_center();
        for &(label, name) in chunk {
            r = r.child(
                Surface::new()
                    .key(format!("focused-icon-{label}"))
                    .variant(Prominence::Secondary)
                    .w(104.0)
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
                        row().w_full().justify_center().child(
                            Text::new(label)
                                .size(TextSize::Xs)
                                .color(TextColor::Muted)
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

fn progress_circle_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-progress-circle")
        .gap(18.0)
        .items_center()
        .child(
            row()
                .gap(20.0)
                .center_y()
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
                ),
        )
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new("-10%")
                        .key("pc-dec")
                        .variant(Variant::Secondary)
                        .size(Size::Sm)
                        .on_press(|st: &mut GalleryState| {
                            st.progress_circle_val = (st.progress_circle_val - 10.0).max(0.0);
                        })
                        .build(k),
                )
                .child(
                    Text::new(format!("{:.0}%", s.progress_circle_val))
                        .key("pc-readout")
                        .size(TextSize::Sm)
                        .weight(TextWeight::Semibold)
                        .mono(true)
                        .build(k),
                )
                .child(
                    Button::new("+10%")
                        .key("pc-inc")
                        .variant(Variant::Primary)
                        .size(Size::Sm)
                        .on_press(|st: &mut GalleryState| {
                            st.progress_circle_val = (st.progress_circle_val + 10.0).min(100.0);
                        })
                        .build(k),
                ),
        )
}

fn scroll_shadow_demo(k: &Kit) -> El {
    let items = (1..=14).map(|idx| {
        Surface::new()
            .key(format!("focused-shadow-item-{idx}"))
            .variant(Prominence::Secondary)
            .w_full()
            .padding(10.0)
            .child(
                Text::new(format!("Scrollable entry #{idx} — smooth edge fade"))
                    .size(TextSize::Xs)
                    .build(k),
            )
            .build(k)
    });
    col().w(360.0).max_w_full().child(
        ScrollShadow::new()
            .key("focused-scroll-shadow")
            .h(220.0)
            .visibility(ScrollShadowVisibility::Auto)
            .gap(8.0)
            .children(items)
            .build(k),
    )
}

fn separator_demo(k: &Kit) -> El {
    col()
        .key("focused-separator")
        .w(420.0)
        .max_w_full()
        .gap(16.0)
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(
                    Text::new("Default")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(
                    Separator::new()
                        .key("focused-sep-default")
                        .variant(SeparatorVariant::Default)
                        .build(k),
                )
                .child(
                    Text::new("Secondary")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(
                    Separator::new()
                        .key("focused-sep-secondary")
                        .variant(SeparatorVariant::Secondary)
                        .build(k),
                )
                .child(
                    Text::new("Tertiary")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(
                    Separator::new()
                        .key("focused-sep-tertiary")
                        .variant(SeparatorVariant::Tertiary)
                        .build(k),
                ),
        )
        .child(
            row()
                .w_full()
                .h(28.0)
                .gap(14.0)
                .center()
                .child(Text::new("Left").size(TextSize::Xs).build(k))
                .child(
                    Separator::new()
                        .key("focused-sep-v1")
                        .orientation(Orientation::Vertical)
                        .variant(SeparatorVariant::Secondary)
                        .build(k),
                )
                .child(Text::new("Center").size(TextSize::Xs).build(k))
                .child(
                    Separator::new()
                        .key("focused-sep-v2")
                        .orientation(Orientation::Vertical)
                        .variant(SeparatorVariant::Tertiary)
                        .build(k),
                )
                .child(Text::new("Right").size(TextSize::Xs).build(k)),
        )
}

fn skeleton_demo(k: &Kit) -> El {
    row()
        .key("focused-skeleton")
        .gap(14.0)
        .center_y()
        .child(
            Skeleton::new()
                .key("focused-sk-avatar")
                .circle(48.0)
                .animation(SkeletonAnimation::Shimmer)
                .build(k),
        )
        .child(
            col()
                .gap(10.0)
                .child(
                    Skeleton::new()
                        .key("focused-sk-line")
                        .w(200.0)
                        .h(14.0)
                        .animation(SkeletonAnimation::Shimmer)
                        .build(k),
                )
                .child(
                    Skeleton::new()
                        .key("focused-sk-lines")
                        .w(260.0)
                        .h(11.0)
                        .lines(2)
                        .animation(SkeletonAnimation::Pulse)
                        .build(k),
                ),
        )
}

fn spinner_demo(k: &Kit) -> El {
    row()
        .key("focused-spinner-row")
        .gap(18.0)
        .center()
        .child(
            Spinner::new()
                .key("sp-sm-default")
                .size(SpinnerSize::Sm)
                .color(Color::Default)
                .build(k),
        )
        .child(
            Spinner::new()
                .key("sp-sm-accent")
                .size(SpinnerSize::Sm)
                .color(Color::Accent)
                .build(k),
        )
        .child(
            Spinner::new()
                .key("sp-md-success")
                .size(SpinnerSize::Md)
                .color(Color::Success)
                .build(k),
        )
        .child(
            Spinner::new()
                .key("sp-lg-warning")
                .size(SpinnerSize::Lg)
                .color(Color::Warning)
                .build(k),
        )
        .child(
            Spinner::new()
                .key("sp-xl-danger")
                .size(SpinnerSize::Xl)
                .color(Color::Danger)
                .build(k),
        )
}

fn surface_demo(k: &Kit) -> El {
    let mut grid = row()
        .key("focused-surfaces")
        .w(560.0)
        .max_w_full()
        .gap(12.0)
        .flex_wrap()
        .center();
    for p in Prominence::ALL {
        let mut tile = Surface::new()
            .key(format!("focused-surface-{p:?}"))
            .variant(p)
            .w(240.0)
            .padding(16.0)
            .gap(4.0);
        if p == Prominence::Transparent {
            tile = tile.bordered(1.0);
        }
        grid = grid.child(
            tile.child(
                Text::new(p.label())
                    .size(TextSize::Sm)
                    .weight(TextWeight::Semibold)
                    .build(k),
            )
            .child(
                Text::new(format!("Prominence::{p:?}"))
                    .size(TextSize::Xs)
                    .color(TextColor::Muted)
                    .mono(true)
                    .build(k),
            )
            .build(k),
        );
    }
    grid
}

fn table_demo(s: &GalleryState, k: &Kit) -> El {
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
                .el_cell(status_chip("Active", Color::Success))
                .disabled(s.focused_disabled),
        )
        .row(
            TableRow::new("zoey")
                .text_value("Zoey Lang")
                .text_cell("Zoey Lang")
                .text_cell("Tech Lead")
                .el_cell(status_chip("Paused", Color::Warning))
                .disabled(s.focused_disabled),
        )
        .row(
            TableRow::new("jane")
                .text_value("Jane Fisher")
                .text_cell("Jane Fisher")
                .text_cell("Designer")
                .el_cell(status_chip("Vacation", Color::Danger))
                .disabled(s.focused_disabled),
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
            st.table_sort = Some(TableSort::new(col_name, next_dir));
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
    let selected_label = s.table_selected.as_deref().unwrap_or("none");
    col()
        .key("focused-table-wrap")
        .w(500.0)
        .max_w_full()
        .gap(10.0)
        .child(table_builder.build(k))
        .child(
            Text::new(format!("Selected row: {selected_label}"))
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
        )
}

fn typography_demo(k: &Kit) -> El {
    col()
        .key("focused-typography")
        .w(520.0)
        .max_w_full()
        .gap(8.0)
        .child(Heading::new(HeadingLevel::H2, "Heading H2 — type scale").build(k))
        .child(Heading::new(HeadingLevel::H3, "Heading H3 — section title").build(k))
        .child(Heading::new(HeadingLevel::H4, "Heading H4 — card header").build(k))
        .child(Heading::new(HeadingLevel::H5, "Heading H5 — subsection").build(k))
        .child(
            Text::new("Base text (16/28) — Designed for readable desktop prose.")
                .size(TextSize::Base)
                .wrap(true)
                .build(k),
        )
        .child(
            Text::new("Small muted text (14/24) — Secondary metadata and descriptions.")
                .size(TextSize::Sm)
                .color(TextColor::Muted)
                .wrap(true)
                .build(k),
        )
        .child(
            wrap_row("focused-typo-inline", 10.0)
                .child(
                    Text::new("Extra small Accent role")
                        .size(TextSize::Xs)
                        .weight(TextWeight::Semibold)
                        .color(TextColor::Role(Color::Accent))
                        .build(k),
                )
                .child(Code::new("cargo test --all-features").build(k)),
        )
}
