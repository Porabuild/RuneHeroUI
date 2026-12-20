//! Shared layout shell, top toolbar, sidebar navigation, and section cards.

use rune::{Current, Cursor, Cx, El, ScrollSpec, TextStyle, col, el, row, text};
use rune_heroui::kit::{Kit, ScrollBar};
use rune_heroui::{
    Button, Card, CardContent, CardDescription, CardHeader, CardTitle, CardVariant, Chip,
    ChipVariant, Color, Heading, HeadingLevel, HeroIcon, Kbd, KbdKey, Size, Text, TextColor,
    TextSize, Variant,
};

use crate::focused::{FocusedDemo, StageAlign};
use crate::state::{AccentPreset, Category, GalleryState};

const RUNE_SHORT_REV: &str = "cd842ba";

fn focused_display_name(slug: &str) -> &str {
    if slug == "theme-preview" {
        "Theme Studio"
    } else {
        crate::pages::match_component(slug).map_or(slug, |(_, name, _)| name)
    }
}

/// Draws the gallery shell: top toolbar, sidebar navigation, and scrollable stage.
pub fn shell(s: &GalleryState, cx: &mut Cx<GalleryState>, k: &Kit, dark: bool, body: El) -> El {
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let width = cx.window_size().0;
    let compact = width < 960.0 || s.embedded;
    let narrow = width < 680.0;

    let bar = topbar(s, k, dark, compact, narrow);
    let side = sidebar(s, k, dark, narrow);
    let stage = main_stage(s, k, body, narrow);

    let split = row()
        .key("gallery-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(side)
        .child(
            el().key("gallery-side-rule")
                .w(1.0)
                .h_full()
                .fill(k.c.border_muted)
                .a11y_hidden(),
        )
        .child(stage);

    col()
        .key("gallery-root")
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .fill(k.c.page)
        .child(bar)
        .child(
            el().key("gallery-top-rule")
                .w_full()
                .h(1.0)
                .fill(k.c.border_muted)
                .a11y_hidden(),
        )
        .child(split)
}

fn focused_demo_stage(
    cx: &Cx<GalleryState>,
    k: &Kit,
    slug: &str,
    demo: FocusedDemo,
    top_chrome: f32,
) -> El {
    let [top, _, bottom, _] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let (width, height) = cx.window_size();
    let narrow = width < 640.0;
    let pad_x = if narrow { 12.0 } else { 20.0 };
    let pad_y = if narrow { 12.0 } else { 20.0 };
    let inner_h = (height - top - bottom - top_chrome).max(0.0);

    let stage_box = col()
        .key(format!("focused-demo-{slug}"))
        .w_full()
        .min_h(inner_h)
        .px(pad_x)
        .py(pad_y)
        .child(demo.body);
    let aligned = match demo.align {
        StageAlign::Center => stage_box.center(),
        StageAlign::UpperCenter => stage_box.items_center().justify_start().pt(36.0),
    };

    col()
        .key("focused-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(aligned)
        .scroll_bar(k)
}

/// Chromeless single-component stage for `?component=<slug>&embed=1` iframes.
pub fn embedded_stage(
    cx: &mut Cx<GalleryState>,
    k: &Kit,
    page_bg: rune::Color,
    slug: &str,
    demo: FocusedDemo,
) -> El {
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let display_name = focused_display_name(slug);
    let stage = focused_demo_stage(cx, k, slug, demo, 0.0);

    col()
        .key("focused-root")
        .role("main")
        .label(display_name)
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .fill(page_bg)
        .child(stage)
}

/// Compact sidebar-free shell for standalone non-embedded `?component=<slug>` views.
pub fn focused_shell(
    s: &GalleryState,
    cx: &mut Cx<GalleryState>,
    k: &Kit,
    dark: bool,
    slug: &str,
    demo: FocusedDemo,
) -> El {
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let width = cx.window_size().0;
    let narrow = width < 640.0;
    let display_name = focused_display_name(slug);

    let mut presets = row()
        .key("focused-accent-presets")
        .role("group")
        .label("Accent theme presets")
        .gap(4.0)
        .center_y();
    for preset in AccentPreset::ALL {
        let active = s.accent == preset;
        let dot = el()
            .key(format!("focused-swatch-{}", preset.id()))
            .size(10.0, 10.0)
            .radius(5.0)
            .fill(preset.swatch(dark))
            .a11y_hidden();
        presets = presets.child(
            Button::new(preset.label())
                .key(format!("focused-preset-{}", preset.id()))
                .variant(if active {
                    Variant::Secondary
                } else {
                    Variant::Ghost
                })
                .size(Size::Sm)
                .is_icon_only(true)
                .leading(dot)
                .help(preset.label())
                .on_press(move |st: &mut GalleryState| {
                    st.custom_theme = None;
                    st.accent = preset;
                })
                .build(k),
        );
    }

    let mut controls = row()
        .key("focused-controls")
        .gap(8.0)
        .center_y()
        .shrink()
        .child(presets);
    if !s.embedded {
        let theme_label = if dark { "Light" } else { "Dark" };
        let theme_icon = if dark {
            rune_heroui::IconName::Sun
        } else {
            rune_heroui::IconName::Moon
        };
        controls = controls.child(
            Button::icon_only(theme_icon, theme_label)
                .key("focused-theme-toggle")
                .variant(Variant::Outline)
                .size(Size::Sm)
                .help(theme_label)
                .on_press(move |st: &mut GalleryState| st.toggle_appearance(dark))
                .build(k),
        );
    }
    controls = controls.child(
        Button::new("Full category")
            .key("focused-full-category")
            .variant(Variant::Tertiary)
            .size(Size::Sm)
            .trailing_icon(rune_heroui::IconName::ArrowUpRight)
            .on_press(|st: &mut GalleryState| st.component = None)
            .build(k),
    );

    let title_group = row()
        .key("focused-title-group")
        .gap(8.0)
        .center_y()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(
            row()
                .key("focused-logo")
                .size(26.0, 26.0)
                .radius(k.radius.md)
                .fill(k.c.bg_accent)
                .center()
                .child(
                    HeroIcon::new(rune_heroui::IconName::Sparkles)
                        .size_px(14.0)
                        .color(k.c.submit_fg)
                        .build(k),
                ),
        )
        .child(
            Chip::new(display_name)
                .key("focused-component-chip")
                .variant(ChipVariant::Soft)
                .color(Color::Accent)
                .size(Size::Sm)
                .build(k),
        );

    let bar = row()
        .key("focused-topbar")
        .role("banner")
        .w_full()
        .min_h(46.0)
        .px(if narrow { 12.0 } else { 16.0 })
        .py(6.0)
        .gap(10.0)
        .center_y()
        .justify_between()
        .fill(k.c.layer_01)
        .child(title_group)
        .child(controls);

    let stage = focused_demo_stage(cx, k, slug, demo, 47.0);

    col()
        .key("focused-root")
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .fill(k.c.page)
        .child(bar)
        .child(
            el().key("focused-top-rule")
                .w_full()
                .h(1.0)
                .fill(k.c.border_muted)
                .a11y_hidden(),
        )
        .child(
            col()
                .key("focused-stage")
                .role("main")
                .label(display_name)
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .fill(k.c.page)
                .child(stage),
        )
}

fn topbar(s: &GalleryState, k: &Kit, dark: bool, compact: bool, narrow: bool) -> El {
    let mut heading_row = row().gap(8.0).center_y().shrink().min_w(0.0);
    if !narrow {
        heading_row = heading_row.child(
            text("RuneHeroUI")
                .font(TextStyle::new(14.5, 700.0).lh(18.0))
                .color(k.c.text_base)
                .single_line(),
        );
    }
    heading_row = heading_row.child(
        Chip::new(s.category.label())
            .key("topbar-category-chip")
            .variant(ChipVariant::Soft)
            .color(Color::Accent)
            .size(Size::Sm)
            .build(k),
    );

    let mut heading_stack = col()
        .key("topbar-heading-stack")
        .gap(1.0)
        .shrink()
        .min_w(0.0)
        .child(heading_row);
    if !compact {
        heading_stack = heading_stack.child(
            text(s.category.subtitle())
                .font(TextStyle::new(11.5, 400.0).lh(15.0))
                .color(k.c.text_muted)
                .shrink()
                .truncate(),
        );
    }

    let logo_px = if compact { 26.0 } else { 30.0 };
    let title_block = row()
        .key("topbar-title-group")
        .gap(if compact { 8.0 } else { 10.0 })
        .center_y()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(
            row()
                .key("topbar-logo")
                .size(logo_px, logo_px)
                .radius(k.radius.md)
                .fill(k.c.bg_accent)
                .center()
                .child(
                    HeroIcon::new(rune_heroui::IconName::Sparkles)
                        .size_px(if compact { 14.0 } else { 16.0 })
                        .color(k.c.submit_fg)
                        .build(k),
                ),
        )
        .child(heading_stack);

    let mut presets = row()
        .key("topbar-accent-presets")
        .role("group")
        .label("Accent theme presets")
        .gap(if compact { 4.0 } else { 6.0 })
        .center_y();
    for preset in AccentPreset::ALL {
        let active = s.accent == preset;
        let dot = el()
            .key(format!("swatch-dot-{}", preset.id()))
            .size(10.0, 10.0)
            .radius(5.0)
            .fill(preset.swatch(dark))
            .a11y_hidden();
        let variant = if active {
            Variant::Secondary
        } else {
            Variant::Ghost
        };
        let btn = if compact {
            Button::new(preset.label())
                .key(format!("preset-{}", preset.id()))
                .variant(variant)
                .size(Size::Sm)
                .is_icon_only(true)
                .leading(dot)
                .help(preset.label())
                .on_press(move |st: &mut GalleryState| {
                    st.custom_theme = None;
                    st.accent = preset;
                })
                .build(k)
        } else {
            Button::new(preset.label())
                .key(format!("preset-{}", preset.id()))
                .variant(variant)
                .size(Size::Sm)
                .leading(dot)
                .on_press(move |st: &mut GalleryState| {
                    st.custom_theme = None;
                    st.accent = preset;
                })
                .build(k)
        };
        presets = presets.child(btn);
    }

    let palette_btn = if narrow {
        Button::icon_only(rune_heroui::IconName::Search, "Search")
            .key("topbar-command-palette")
            .variant(Variant::Tertiary)
            .size(Size::Sm)
            .shortcut("⌘K")
            .on_press(|st: &mut GalleryState| st.command_palette_open = true)
            .build(k)
    } else {
        Button::new("Search")
            .key("topbar-command-palette")
            .variant(Variant::Tertiary)
            .size(Size::Sm)
            .leading_icon(rune_heroui::IconName::Search)
            .trailing(
                Kbd::new()
                    .size(Size::Sm)
                    .abbr(KbdKey::Command)
                    .text("K")
                    .build(k),
            )
            .on_press(|st: &mut GalleryState| st.command_palette_open = true)
            .build(k)
    };

    let mut controls = row()
        .key("topbar-controls")
        .gap(if compact { 6.0 } else { 8.0 })
        .center_y()
        .shrink()
        .child(presets);
    if !s.embedded {
        let theme_label = if dark { "Light" } else { "Dark" };
        let theme_icon = if dark {
            rune_heroui::IconName::Sun
        } else {
            rune_heroui::IconName::Moon
        };
        let theme_btn = if compact {
            Button::icon_only(theme_icon, theme_label)
                .key("topbar-theme-toggle")
                .variant(Variant::Outline)
                .size(Size::Sm)
                .help(theme_label)
                .on_press(move |st: &mut GalleryState| st.toggle_appearance(dark))
                .build(k)
        } else {
            Button::new(theme_label)
                .key("topbar-theme-toggle")
                .variant(Variant::Outline)
                .size(Size::Sm)
                .leading_icon(theme_icon)
                .on_press(move |st: &mut GalleryState| st.toggle_appearance(dark))
                .build(k)
        };
        controls = controls.child(theme_btn);
    }
    controls = controls.child(palette_btn);

    row()
        .key("gallery-topbar")
        .role("banner")
        .w_full()
        .min_h(if compact { 46.0 } else { 58.0 })
        .px(if narrow { 12.0 } else { 16.0 })
        .py(if compact { 6.0 } else { 8.0 })
        .gap(if compact { 10.0 } else { 16.0 })
        .center_y()
        .justify_between()
        .fill(k.c.layer_01)
        .child(title_block)
        .child(controls)
}

fn sidebar(s: &GalleryState, k: &Kit, dark: bool, narrow: bool) -> El {
    let mut items = col().key("sidebar-nav-items").w_full().gap(4.0);
    for cat in Category::ALL {
        let active = s.category == cat;
        let fill = if active {
            rune::theme::for_blend(
                k.c.bg_accent.alpha(if dark { 0.18 } else { 0.11 }),
                k.c.layer_01,
            )
        } else {
            rune::Color::TRANSPARENT
        };
        let fg = if active {
            k.c.text_accent
        } else {
            k.c.text_muted
        };
        let mut item = row()
            .key(format!("sidebar-{}", cat.id()))
            .role("button")
            .label(cat.label())
            .focusable(true)
            .cursor(Cursor::Pointer)
            .w_full()
            .h(36.0)
            .px(if narrow { 8.0 } else { 10.0 })
            .gap(if narrow { 8.0 } else { 10.0 })
            .radius(k.radius.md)
            .center_y()
            .fill(fill)
            .hover(k.c.hover)
            .on_press(move |st: &mut GalleryState| {
                st.category = cat;
                st.subview = crate::state::SubView::Default;
            })
            .child(HeroIcon::new(cat.icon()).size_px(16.0).color(fg).build(k))
            .child(
                text(cat.label())
                    .font(TextStyle::new(13.0, if active { 600.0 } else { 500.0 }).lh(18.0))
                    .color(fg)
                    .single_line(),
            );
        if active {
            item = item.current(Current::Page);
        }
        items = items.child(item);
    }

    let scroll = col()
        .key("gallery-sidebar-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(if narrow { 8.0 } else { 12.0 })
        .gap(10.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(
            text("CATEGORIES")
                .font(TextStyle::new(10.5, 600.0).lh(14.0))
                .color(k.c.text_faint)
                .px(8.0),
        )
        .child(items)
        .scroll_bar(k);

    let mode_label = match s.appearance {
        None => {
            if dark {
                "System (Dark)"
            } else {
                "System (Light)"
            }
        }
        Some(a) => {
            if a.is_dark() {
                "Dark"
            } else {
                "Light"
            }
        }
    };

    let footer = col()
        .key("sidebar-footer")
        .w_full()
        .padding(if narrow { 8.0 } else { 12.0 })
        .gap(4.0)
        .child(
            el().key("sidebar-footer-rule")
                .w_full()
                .h(1.0)
                .fill(k.c.border_muted)
                .a11y_hidden(),
        )
        .child(
            col()
                .pt(8.0)
                .gap(2.0)
                .child(
                    text(format!("{} · {mode_label}", s.accent.label()))
                        .font(TextStyle::new(11.5, 600.0).lh(15.0))
                        .color(k.c.text_base)
                        .single_line(),
                )
                .child(
                    text(format!(
                        "v{} · Rune {RUNE_SHORT_REV}",
                        env!("CARGO_PKG_VERSION")
                    ))
                    .font(TextStyle::new(11.0, 400.0).lh(15.0))
                    .color(k.c.text_faint)
                    .single_line(),
                ),
        );

    col()
        .key("gallery-sidebar")
        .role("navigation")
        .label("Gallery categories")
        .w(if narrow { 164.0 } else { 224.0 })
        .h_full()
        .min_h(0.0)
        .fill(k.c.layer_01)
        .child(scroll)
        .child(footer)
}

fn main_stage(s: &GalleryState, k: &Kit, body: El, narrow: bool) -> El {
    let scroller = col()
        .key("gallery-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(if narrow { 16.0 } else { 24.0 })
        .gap(if narrow { 14.0 } else { 20.0 })
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(body)
        .scroll_bar(k);

    col()
        .key("gallery-stage")
        .role("main")
        .label(s.category.label())
        .w(0.0)
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(k.c.page)
        .child(scroller)
}

/// Consistent header at the top of each gallery page.
pub fn page_header(key: &str, title: &str, subtitle: &str, k: &Kit) -> El {
    col()
        .key(key)
        .w_full()
        .gap(4.0)
        .child(Heading::new(HeadingLevel::H2, title).build(k))
        .child(
            Text::new(subtitle)
                .size(TextSize::Sm)
                .color(TextColor::Muted)
                .wrap(true)
                .build(k),
        )
}

/// Rounded HeroUI section card wrapping a group of related component demos.
pub fn section_card(key: &str, title: &str, description: &str, content: El, k: &Kit) -> El {
    Card::new()
        .key(key)
        .variant(CardVariant::Default)
        .w_full()
        .header(
            CardHeader::new()
                .child(CardTitle::new(title).build(k))
                .child(CardDescription::new(description).build(k))
                .build(k),
        )
        .content(CardContent::new().gap(12.0).child(content).build(k))
        .build(k)
}

/// Convenience helper for wrapping horizontal demo rows.
pub fn wrap_row(key: &str, gap: f32) -> El {
    row().key(key).w_full().gap(gap).flex_wrap().center_y()
}
