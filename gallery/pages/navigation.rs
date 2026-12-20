//! Navigation page: Tabs, Accordion, Disclosure, Breadcrumbs, Pagination, TagGroup.

use rune::{El, col};
use rune_heroui::kit::Kit;
use rune_heroui::{
    Accordion, AccordionItem, AccordionVariant, BreadcrumbItem, Breadcrumbs, Button, Color,
    Disclosure, IconName, Pagination, SelectionMode, Separator, Size, TabItem, Tabs, TabsVariant,
    TagGroup, TagItem, Text, TextColor, TextSize, TextWeight, Variant,
};

use crate::state::{DEFAULT_TAGS, GalleryState};
use crate::ui::{page_header, section_card, wrap_row};

pub fn render_component(slug: &str, s: &GalleryState, k: &Kit) -> Option<El> {
    match slug {
        "tabs" => Some(tabs_card(s, k)),
        "accordion" | "disclosure" => Some(accordions_card(s, k)),
        "breadcrumbs" | "pagination" | "taggroup" => Some(wayfinding_card(s, k)),
        _ => None,
    }
}

pub fn view(s: &GalleryState, k: &Kit) -> El {
    let tabs_card = tabs_card(s, k);
    let accordions_card = accordions_card(s, k);
    let wayfinding_card = wayfinding_card(s, k);

    col()
        .key("page-navigation")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "navigation-header",
            "Navigation & Collections",
            "Tabs, accordions, disclosures, breadcrumbs, pagination, and interactive tags.",
            k,
        ))
        .child(tabs_card)
        .child(accordions_card)
        .child(wayfinding_card)
}

fn tabs_card(s: &GalleryState, k: &Kit) -> El {
    let primary_tabs = Tabs::new("nav-tabs-primary")
        .label("Workspace sections")
        .variant(TabsVariant::Primary)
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
                    Text::new("47 component modules implemented with zero unsafe code and 41 passing component unit/doc tests.")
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
                    Text::new("Tab panels mount strictly when active and expose WAI-ARIA tablist/tab/tabpanel roles.")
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

    let secondary_tabs = Tabs::new("nav-tabs-secondary")
        .label("Token groups")
        .variant(TabsVariant::Secondary)
        .selected(&s.nav_tab_secondary)
        .tab(
            TabItem::new("tokens", "Color Tokens").panel(
                Text::new("Semantic OKLCH ramps derive hover, soft, and soft-foreground tones automatically.")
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

    section_card(
        "nav-tabs-card",
        "Tabs",
        "Primary pill-track and Secondary underline tabs built on rune_headless::Tabs.",
        col()
            .w_full()
            .gap(18.0)
            .child(primary_tabs)
            .child(secondary_tabs),
        k,
    )
}

fn accordions_card(s: &GalleryState, k: &Kit) -> El {
    let accordion = Accordion::new("nav-accordion")
        .variant(AccordionVariant::Surface)
        .multiple(true)
        .expanded_keys(&s.nav_accordion_open)
        .item(
            AccordionItem::new("what", "How does hybrid rune-kit theming work?")
                .subtitle("Single Kit carries both Rune and RuneHeroUI tokens")
                .leading_icon(IconName::Palette)
                .content(
                    Text::new(
                        "to_kit(&theme) populates rune-kit Palette, Elevation, Glyphs, Metrics, and attaches HeroTokens via Kit::with_ext so RuneHeroUI and native rune-kit widgets match effortlessly.",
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
                        "Interactive primitives reuse rune-headless state machines for roving focus, modal traps, Escape dismissal, and screen-reader state annotations.",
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
                        "Accent presets construct fresh Theme values with Theme::builder inside pure view construction, working identically on desktop and headless snapshots.",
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
        .build(k);

    let disclosure = Disclosure::new("nav-disclosure", "Show runtime notes")
        .is_expanded(s.nav_disclosure_open)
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
        .build(k);

    section_card(
        "nav-accordion-card",
        "Accordion & Disclosure",
        "Multi-expand surface accordion alongside a standalone collapsible disclosure.",
        col()
            .w_full()
            .gap(16.0)
            .child(accordion)
            .child(Separator::new().key("nav-disclosure-separator").build(k))
            .child(
                col()
                    .w_full()
                    .gap(10.0)
                    .child(
                        Text::new("Standalone Disclosure")
                            .size(TextSize::Xs)
                            .weight(TextWeight::Semibold)
                            .color(TextColor::Muted)
                            .build(k),
                    )
                    .child(disclosure),
            ),
        k,
    )
}

/// Above-the-fold view showing `Breadcrumbs`, `Pagination`, and `TagGroup`.
pub fn view_extras(s: &GalleryState, k: &Kit) -> El {
    let wayfinding_card = wayfinding_card(s, k);

    col()
        .key("page-navigation-extras")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "navigation-extras-header",
            "Breadcrumbs, Pagination & Tags",
            "Hierarchical path links, windowed pagination, and removable tag groups.",
            k,
        ))
        .child(wayfinding_card)
}

fn wayfinding_card(s: &GalleryState, k: &Kit) -> El {
    let breadcrumbs = Breadcrumbs::new("nav-breadcrumbs")
        .label("Repository path")
        .item(BreadcrumbItem::new("home", "Home").leading_icon(IconName::House))
        .item(BreadcrumbItem::new("crates", "Crates"))
        .item(BreadcrumbItem::new("components", "Components"))
        .item(BreadcrumbItem::new("tabs", "Tabs"))
        .on_select(|st: &mut GalleryState, id: &str| {
            st.nav_breadcrumb = id.to_owned();
        })
        .build(k);

    let pagination = Pagination::new("nav-pagination", s.nav_page, 12)
        .summary(format!("Page {} of 12", s.nav_page))
        .on_change(|st: &mut GalleryState, page: usize| {
            st.nav_page = page;
        })
        .build(k);

    let mut tag_group = TagGroup::new("nav-tag-group")
        .label("Filter tags")
        .selection_mode(SelectionMode::Multiple)
        .color(Color::Accent)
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

    let mut tag_controls = wrap_row("nav-tag-controls", 10.0).child(tag_group.build(k));
    if s.nav_tags.len() < DEFAULT_TAGS.len() {
        tag_controls = tag_controls.child(
            Button::new("Restore tags")
                .key("nav-restore-tags")
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .on_press(|st: &mut GalleryState| {
                    st.nav_tags = DEFAULT_TAGS.to_vec();
                })
                .build(k),
        );
    }

    section_card(
        "nav-wayfinding-card",
        "Breadcrumbs, Pagination & TagGroup",
        "Hierarchical navigation, windowed page controls, and multi-select removable tags.",
        col()
            .w_full()
            .gap(16.0)
            .child(breadcrumbs)
            .child(
                Text::new(format!("Last selected breadcrumb: {}", s.nav_breadcrumb))
                    .size(TextSize::Xs)
                    .color(TextColor::Muted)
                    .build(k),
            )
            .child(pagination)
            .child(tag_controls),
        k,
    )
}
