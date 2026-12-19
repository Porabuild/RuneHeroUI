//! Overview page: hero banner, quick stats, live interactive preview, and theme guide.

use rune::{El, TextStyle, col, el, row, text};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Alert, AlertStatus, Avatar, AvatarGroup, AvatarGroupCount, AvatarGroupOverlap, AvatarSize,
    Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardVariant, Chip,
    ChipVariant, Code, Color, Heading, HeadingLevel, HeroIcon, IconName, Kbd, KbdKey, Size, Switch,
    Text, TextColor, TextSize, TextWeight, Variant,
};

use crate::state::{AccentPreset, Category, GalleryState};
use crate::ui::{page_header, section_card, wrap_row};

pub fn view(s: &GalleryState, k: &Kit, dark: bool) -> El {
    let hero = Card::new()
        .key("overview-hero")
        .variant(CardVariant::Default)
        .w_full()
        .header(
            CardHeader::new()
                .gap(8.0)
                .child(
                    wrap_row("hero-badges", 8.0)
                        .child(
                            Chip::new("HeroUI v3.2.7")
                                .variant(ChipVariant::Soft)
                                .color(Color::Accent)
                                .size(Size::Sm)
                                .leading_icon(IconName::Sparkles)
                                .build(k),
                        )
                        .child(
                            Chip::new("Hybrid rune-kit")
                                .variant(ChipVariant::Secondary)
                                .color(Color::Success)
                                .size(Size::Sm)
                                .build(k),
                        )
                        .child(
                            Chip::new(if dark { "Dark mode" } else { "Light mode" })
                                .variant(ChipVariant::Secondary)
                                .size(Size::Sm)
                                .build(k),
                        ),
                )
                .child(Heading::new(HeadingLevel::H1, "RuneHeroUI Gallery").build(k))
                .child(
                    Text::new(
                        "Native Rust desktop and headless UI components porting HeroUI v3.2.7 OKLCH design tokens, accessibility semantics, and elevation onto anomalyco/rune and rune-kit.",
                    )
                    .size(TextSize::Base)
                    .color(TextColor::Muted)
                    .wrap(true)
                    .build(k),
                )
                .build(k),
        )
        .footer(
            CardFooter::new()
                .gap(10.0)
                .child(
                    wrap_row("hero-actions", 10.0)
                        .child(
                            Button::new("Explore Buttons")
                                .key("hero-btn-buttons")
                                .variant(Variant::Primary)
                                .trailing_icon(IconName::ArrowRight)
                                .on_press(|st: &mut GalleryState| st.category = Category::Buttons)
                                .build(k),
                        )
                        .child(
                            Button::new("Try Overlays")
                                .key("hero-btn-overlays")
                                .variant(Variant::Secondary)
                                .on_press(|st: &mut GalleryState| st.category = Category::Overlays)
                                .build(k),
                        )
                        .child(
                            Button::new("Open Palette")
                                .key("hero-btn-palette")
                                .variant(Variant::Outline)
                                .trailing(
                                    Kbd::new()
                                        .size(Size::Sm)
                                        .abbr(KbdKey::Command)
                                        .text("K")
                                        .build(k),
                                )
                                .on_press(|st: &mut GalleryState| st.command_palette_open = true)
                                .build(k),
                        ),
                )
                .build(k),
        )
        .build(k);

    let stats = row()
        .key("overview-stats")
        .w_full()
        .gap(14.0)
        .flex_wrap()
        .child(stat_card(
            "stat-components",
            "HeroUI Components",
            "66",
            "Display, buttons, forms, overlays, colors, dates",
            IconName::LayoutGrid,
            Color::Accent,
            k,
        ))
        .child(stat_card(
            "stat-icons",
            "Lucide Icons",
            "245",
            "Mapped via IconName & kit_glyphs",
            IconName::Sparkles,
            Color::Success,
            k,
        ))
        .child(stat_card(
            "stat-themes",
            "OKLCH Presets",
            "4",
            "Live Light/Dark + accent builder",
            IconName::Palette,
            Color::Warning,
            k,
        ))
        .child(stat_card(
            "stat-interop",
            "Hybrid Layer",
            "1 Kit",
            "HeroUI + native rune-kit widgets",
            IconName::Puzzle,
            Color::Default,
            k,
        ));

    let mut preview_col = col().w_full().gap(16.0);
    preview_col = preview_col.child(
        wrap_row("overview-live-controls", 14.0)
            .child(
                Button::new(format!("Clicks: {}", s.overview_clicks))
                    .key("overview-click-btn")
                    .variant(Variant::Primary)
                    .leading_icon(IconName::Zap)
                    .on_press(|st: &mut GalleryState| st.overview_clicks += 1)
                    .build(k),
            )
            .child(
                Switch::new(s.overview_notifications)
                    .key("overview-notif-switch")
                    .label("Live notifications")
                    .color(Color::Success)
                    .on_change(|st: &mut GalleryState, on: bool| {
                        st.overview_notifications = on;
                    })
                    .build(k),
            )
            .child(
                AvatarGroup::new()
                    .key("overview-avatar-group")
                    .size(AvatarSize::Sm)
                    .overlap(AvatarGroupOverlap::Ring)
                    .seam_color(k.c.bg_base)
                    .child(
                        Avatar::new()
                            .key("ov-av-1")
                            .name("Ada Lovelace")
                            .color(Color::Accent),
                    )
                    .child(
                        Avatar::new()
                            .key("ov-av-2")
                            .name("Grace Hopper")
                            .color(Color::Success),
                    )
                    .child(
                        Avatar::new()
                            .key("ov-av-3")
                            .name("Alan Turing")
                            .color(Color::Warning),
                    )
                    .count(AvatarGroupCount::new("+4").key("ov-av-count"))
                    .build(k),
            ),
    );
    if s.overview_alert_visible {
        preview_col = preview_col.child(
            Alert::new("Unified token pipeline active")
                .key("overview-alert")
                .status(AlertStatus::Accent)
                .description(
                    "Switch the accent preset or Light/Dark mode in the top toolbar to see both HeroUI components and native rune-kit widgets update immediately.",
                )
                .on_dismiss(|st: &mut GalleryState| st.overview_alert_visible = false)
                .build(k),
        );
    } else {
        preview_col = preview_col.child(
            Button::new("Restore status alert")
                .key("overview-restore-alert")
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .leading_icon(IconName::RotateCcw)
                .on_press(|st: &mut GalleryState| st.overview_alert_visible = true)
                .build(k),
        );
    }

    let preview = section_card(
        "overview-preview-card",
        "Interactive Preview",
        "Stateful controls updating directly through Rune's pure view model.",
        preview_col,
        k,
    );

    let mut swatch_row = wrap_row("overview-preset-swatches", 10.0);
    for preset in AccentPreset::ALL {
        let active = s.accent == preset;
        let dot = el()
            .key(format!("ov-swatch-{}", preset.id()))
            .size(12.0, 12.0)
            .radius(6.0)
            .fill(preset.swatch(dark))
            .a11y_hidden();
        swatch_row = swatch_row.child(
            Button::new(preset.label())
                .key(format!("ov-preset-btn-{}", preset.id()))
                .variant(if active {
                    Variant::Primary
                } else {
                    Variant::Outline
                })
                .size(Size::Sm)
                .leading(dot)
                .on_press(move |st: &mut GalleryState| st.accent = preset)
                .build(k),
        );
    }

    let theme_card = section_card(
        "overview-theme-card",
        "Theme Customization",
        "Override one OKLCH accent seed and let hover, soft, and focus tokens derive automatically.",
        col().w_full().gap(12.0).child(swatch_row).child(
            wrap_row("overview-code-hint", 8.0)
                .child(
                    Text::new("Built with")
                        .size(TextSize::Sm)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(
                    Code::new("Theme::builder(id, base).accent(oklch(l, c, h)).build()").build(k),
                )
                .child(
                    Text::new("→")
                        .size(TextSize::Sm)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(Code::new("to_kit(&theme)").build(k)),
        ),
        k,
    );

    col()
        .key("page-overview")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "overview-header",
            "Overview",
            "Welcome to the interactive RuneHeroUI component showcase.",
            k,
        ))
        .child(hero)
        .child(stats)
        .child(preview)
        .child(theme_card)
}

fn stat_card(
    key: &str,
    label: &str,
    value: &str,
    detail: &str,
    icon_name: IconName,
    role: Color,
    k: &Kit,
) -> El {
    Card::new()
        .key(key)
        .variant(CardVariant::Secondary)
        .w(212.0)
        .header(
            CardHeader::new()
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(
                            Text::new(label)
                                .size(TextSize::Xs)
                                .weight(TextWeight::Medium)
                                .color(TextColor::Muted)
                                .build(k),
                        )
                        .child(
                            HeroIcon::new(icon_name)
                                .size_px(16.0)
                                .role_color(role)
                                .build(k),
                        ),
                )
                .child(
                    text(value)
                        .font(TextStyle::new(26.0, 700.0).lh(30.0))
                        .color(k.c.text_base),
                )
                .build(k),
        )
        .content(
            CardContent::new()
                .child(CardDescription::new(detail).build(k))
                .build(k),
        )
        .build(k)
}
