//! Focused 1-to-1 interactive demos for the 6 Navigation & Collections components.

use rune::{El, col};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Accordion, AccordionItem, AccordionVariant, BreadcrumbItem, Breadcrumbs, Button, Color,
    Disclosure, IconName, Pagination, SelectionMode, Size, TabItem, Tabs, TabsVariant, TagGroup,
    TagItem, Text, TextColor, TextSize, Variant,
};

use crate::state::{DEFAULT_TAGS, GalleryState};
use crate::ui::wrap_row;

use super::FocusedDemo;

pub fn render(slug: &str, s: &GalleryState, k: &Kit) -> Option<FocusedDemo> {
    let body = match slug {
        "accordion" => accordion_demo(s, k),
        "breadcrumbs" => breadcrumbs_demo(s, k),
        "disclosure" => disclosure_demo(s, k),
        "pagination" => pagination_demo(s, k),
        "tabs" => tabs_demo(s, k),
        "taggroup" => taggroup_demo(s, k),
        _ => return None,
    };
    Some(FocusedDemo::center(body))
}

fn accordion_demo(s: &GalleryState, k: &Kit) -> El {
    col().w(520.0).max_w_full().child(
        Accordion::new("focused-accordion")
            .variant(AccordionVariant::Surface)
            .multiple(true)
            .is_disabled(s.focused_disabled)
            .expanded_keys(&s.nav_accordion_open)
            .item(
                AccordionItem::new("what", "How does hybrid rune-kit theming work?")
                    .subtitle("Single Kit carries both Rune and RuneHeroUI tokens")
                    .leading_icon(IconName::Palette)
                    .content(
                        Text::new(
                            "to_kit(&theme) populates rune-kit Palette, Elevation, Glyphs, and Metrics while attaching HeroTokens via Kit::with_ext.",
                        )
                        .size(TextSize::Sm)
                        .color(TextColor::Muted)
                        .wrap(true)
                        .build(k),
                    ),
            )
            .item(
                AccordionItem::new("a11y", "What accessibility guarantees are built in?")
                    .subtitle("WAI-ARIA roles, focus return, and live regions")
                    .leading_icon(IconName::ShieldCheck)
                    .content(
                        Text::new(
                            "Interactive primitives reuse rune-headless state machines for roving focus, modal traps, and Escape dismissal.",
                        )
                        .size(TextSize::Sm)
                        .color(TextColor::Muted)
                        .wrap(true)
                        .build(k),
                    ),
            )
            .item(
                AccordionItem::new("perf", "How is theme switching handled?")
                    .subtitle("Zero global mutable singletons")
                    .leading_icon(IconName::Zap)
                    .content(
                        Text::new(
                            "Accent presets build fresh Theme values inside pure view construction.",
                        )
                        .size(TextSize::Sm)
                        .color(TextColor::Muted)
                        .wrap(true)
                        .build(k),
                    ),
            )
            .on_toggle(|st: &mut GalleryState, id: &str| {
                if let Some(pos) = st.nav_accordion_open.iter().position(|k| k == id) {
                    st.nav_accordion_open.remove(pos);
                } else {
                    st.nav_accordion_open.push(id.to_owned());
                }
            })
            .build(k),
    )
}

fn breadcrumbs_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-breadcrumbs-demo")
        .gap(12.0)
        .items_center()
        .child(
            Breadcrumbs::new("focused-breadcrumbs")
                .label("Repository path")
                .is_disabled(s.focused_disabled)
                .item(BreadcrumbItem::new("home", "Home").leading_icon(IconName::House))
                .item(BreadcrumbItem::new("crates", "Crates"))
                .item(BreadcrumbItem::new("components", "Components"))
                .item(BreadcrumbItem::new("tabs", "Tabs"))
                .on_select(|st: &mut GalleryState, id: &str| {
                    st.nav_breadcrumb = id.to_owned();
                })
                .build(k),
        )
        .child(
            Text::new(format!("Selected: {}", s.nav_breadcrumb))
                .size(TextSize::Xs)
                .color(TextColor::Muted)
                .build(k),
        )
}

fn disclosure_demo(s: &GalleryState, k: &Kit) -> El {
    col().w(440.0).max_w_full().child(
        Disclosure::new("focused-disclosure", "Show runtime notes")
            .is_expanded(s.nav_disclosure_open)
            .is_disabled(s.focused_disabled)
            .leading_icon(IconName::Info)
            .content(
                Text::new(
                    "Scrollable flex columns require .min_h(0.0) on intermediate containers so Rune clamps the viewport cleanly inside the window.",
                )
                .size(TextSize::Sm)
                .color(TextColor::Muted)
                .wrap(true)
                .build(k),
            )
            .on_toggle(|st: &mut GalleryState| {
                st.nav_disclosure_open = !st.nav_disclosure_open;
            })
            .build(k),
    )
}

fn pagination_demo(s: &GalleryState, k: &Kit) -> El {
    Pagination::new("focused-pagination", s.nav_page, 12)
        .summary(format!("Page {} of 12", s.nav_page))
        .is_disabled(s.focused_disabled)
        .on_change(|st: &mut GalleryState, page: usize| {
            st.nav_page = page;
        })
        .build(k)
}

fn tabs_demo(s: &GalleryState, k: &Kit) -> El {
    let primary_tabs = Tabs::new("focused-tabs-primary")
        .label("Workspace sections")
        .variant(TabsVariant::Primary)
        .is_disabled(s.focused_disabled)
        .selected(&s.nav_tab_primary)
        .tab(
            TabItem::new("overview", "Overview")
                .icon(IconName::LayoutDashboard)
                .panel(
                    Text::new(
                        "Primary tabs use a pill track with an elevated segment indicator backed by OKLCH tokens.",
                    )
                    .size(TextSize::Sm)
                    .color(TextColor::Muted)
                    .wrap(true)
                    .build(k),
                ),
        )
        .tab(
            TabItem::new("metrics", "Metrics")
                .icon(IconName::ChartLine)
                .panel(
                    Text::new("Interactive headless tests validate keyboard selection and tablist roles.")
                        .size(TextSize::Sm)
                        .color(TextColor::Muted)
                        .wrap(true)
                        .build(k),
                ),
        )
        .tab(
            TabItem::new("settings", "Settings")
                .icon(IconName::Settings)
                .panel(
                    Text::new("Tab panels mount strictly when active.")
                        .size(TextSize::Sm)
                        .color(TextColor::Muted)
                        .wrap(true)
                        .build(k),
                ),
        )
        .on_select(|st: &mut GalleryState, id: &str| {
            st.nav_tab_primary = id.to_owned();
        })
        .build(k);

    let secondary_tabs = Tabs::new("focused-tabs-secondary")
        .label("Token groups")
        .variant(TabsVariant::Secondary)
        .is_disabled(s.focused_disabled)
        .selected(&s.nav_tab_secondary)
        .tab(
            TabItem::new("tokens", "Color Tokens").panel(
                Text::new("Semantic OKLCH ramps derive hover, soft, and soft-foreground tones.")
                    .size(TextSize::Sm)
                    .color(TextColor::Muted)
                    .wrap(true)
                    .build(k),
            ),
        )
        .tab(
            TabItem::new("layout", "Layout").panel(
                Text::new("Base radius, field radius, surface shadows, and overlay hairlines flow through Kit.")
                    .size(TextSize::Sm)
                    .color(TextColor::Muted)
                    .wrap(true)
                    .build(k),
            ),
        )
        .tab(TabItem::new("disabled", "Disabled").is_disabled(true))
        .on_select(|st: &mut GalleryState, id: &str| {
            st.nav_tab_secondary = id.to_owned();
        })
        .build(k);

    col()
        .key("focused-tabs-demo")
        .w(520.0)
        .max_w_full()
        .gap(20.0)
        .child(primary_tabs)
        .child(secondary_tabs)
}

fn taggroup_demo(s: &GalleryState, k: &Kit) -> El {
    let mut tag_group = TagGroup::new("focused-tag-group")
        .label("Filter tags")
        .selection_mode(SelectionMode::Multiple)
        .color(Color::Accent)
        .is_disabled(s.focused_disabled)
        .selected(&s.nav_selected_tags)
        .on_select(|st: &mut GalleryState, id: &str| {
            if let Some(pos) = st.nav_selected_tags.iter().position(|t| t == id) {
                st.nav_selected_tags.remove(pos);
            } else {
                st.nav_selected_tags.push(id.to_owned());
            }
        })
        .on_remove(|st: &mut GalleryState, id: &str| {
            st.nav_tags.retain(|t| *t != id);
            st.nav_selected_tags.retain(|t| t != id);
        });
    for tag in &s.nav_tags {
        tag_group = tag_group.tag(TagItem::new(*tag, *tag));
    }

    let mut controls = wrap_row("focused-tag-controls", 10.0)
        .justify_center()
        .child(tag_group.build(k));
    if s.nav_tags.len() < DEFAULT_TAGS.len() {
        controls = controls.child(
            Button::new("Restore tags")
                .key("focused-restore-tags")
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .is_disabled(s.focused_disabled)
                .on_press(|st: &mut GalleryState| {
                    st.nav_tags = DEFAULT_TAGS.to_vec();
                })
                .build(k),
        );
    }
    controls
}
