//! Parity tiles for the 14 button, navigation, disclosure, badge, chip, and kbd components.

use rune::{El, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::theme::Theme;
use rune_heroui::{
    Accordion, AccordionItem, AccordionVariant, Avatar, AvatarSize, Badge, BadgeAnchor,
    BadgePlacement, BreadcrumbItem, Breadcrumbs, Button, ButtonGroup, Chip, ChipVariant,
    CloseButton, Color, Disclosure, IconName, Kbd, Link, LinkUnderline, Pagination, Size, TabItem,
    Tabs, TabsVariant, TagGroup, TagItem, Text, TextColor, TextSize, TextWeight, ToggleButton,
    ToggleVariant, Toolbar, Variant,
};

use crate::state::GalleryState;

/// Renders the bare HeroGPUI v3 parity tile for any button/navigation `slug`.
pub fn render(
    slug: &str,
    _s: &GalleryState,
    k: &Kit,
    dark: bool,
    _layer: &mut Vec<El>,
) -> Option<El> {
    let theme = if dark { Theme::dark() } else { Theme::light() };
    let el = match slug {
        "accordion" => Accordion::new("tile-accordion")
            .variant(AccordionVariant::Default)
            .width(310.0)
            .expanded("1")
            .item(
                AccordionItem::new("1", "What is RuneHeroUI?").content(
                    Text::new("A Rust component library built on Rune and rune-kit.")
                        .size(TextSize::Sm)
                        .color(TextColor::Muted)
                        .wrap(true)
                        .build(k),
                ),
            )
            .item(
                AccordionItem::new("2", "Does it support dark mode?").content(
                    Text::new("Yes — every token has a light and dark value.")
                        .size(TextSize::Sm)
                        .color(TextColor::Muted)
                        .wrap(true)
                        .build(k),
                ),
            )
            .item(
                AccordionItem::new("3", "Is it production ready?")
                    .subtitle("Short answer")
                    .content(
                        Text::new("The component set is complete; the API is settling.")
                            .size(TextSize::Sm)
                            .color(TextColor::Muted)
                            .wrap(true)
                            .build(k),
                    ),
            )
            .build(k),

        "badge" => {
            let page_bg = theme.colors.background;
            row()
                .key("tile-badge")
                .center_y()
                .gap(12.0)
                .child(
                    BadgeAnchor::new(
                        Avatar::new()
                            .key("tile-badge-jd")
                            .name("John Doe")
                            .size(AvatarSize::Md)
                            .build(k),
                    )
                    .cutout_color(page_bg)
                    .badge(
                        Badge::count(5)
                            .size(Size::Sm)
                            .color(Color::Danger)
                            .placement(BadgePlacement::TopRight),
                    )
                    .build(k),
                )
                .child(
                    BadgeAnchor::new(
                        Avatar::new()
                            .key("tile-badge-ab")
                            .name("Alex Brown")
                            .size(AvatarSize::Md)
                            .build(k),
                    )
                    .cutout_color(page_bg)
                    .badge(
                        Badge::new("New")
                            .size(Size::Sm)
                            .color(Color::Accent)
                            .placement(BadgePlacement::TopRight),
                    )
                    .build(k),
                )
                .child(
                    BadgeAnchor::new(
                        Avatar::new()
                            .key("tile-badge-cd")
                            .name("Chris Davis")
                            .size(AvatarSize::Md)
                            .build(k),
                    )
                    .cutout_color(page_bg)
                    .badge(
                        Badge::dot()
                            .size(Size::Lg)
                            .color(Color::Success)
                            .placement(BadgePlacement::BottomRight),
                    )
                    .build(k),
                )
        }

        "breadcrumbs" => col()
            .key("tile-breadcrumbs-wrap")
            .items_start()
            .gap(10.0)
            .child(
                Breadcrumbs::new("tile-breadcrumbs")
                    .size(Size::Md)
                    .item(BreadcrumbItem::new("home", "Home").href("#"))
                    .item(BreadcrumbItem::new("components", "Components").href("#"))
                    .item(BreadcrumbItem::new("breadcrumbs", "Breadcrumbs"))
                    .build(k),
            )
            .child(
                Text::new(
                    "The current page is \"Breadcrumbs\" -- inert, no tab stop. Last navigation: none yet",
                )
                .size(TextSize::Sm)
                .color(TextColor::Default)
                .build(k),
            ),

        "button" => Button::new("Click me")
            .key("tile-button")
            .variant(Variant::Primary)
            .size(Size::Md)
            .build(k),

        "buttongroup" => ButtonGroup::new()
            .key("tile-buttongroup")
            .variant(Variant::Primary)
            .size(Size::Md)
            .separators(true)
            .button(Button::new("Merge pull request").key("tile-bgu-merge"))
            .button(
                Button::icon_only(IconName::ChevronDown, "More options").key("tile-bgu-more"),
            )
            .build(k),

        "chip" => Chip::new("Chip")
            .key("tile-chip")
            .variant(ChipVariant::Secondary)
            .color(Color::Default)
            .size(Size::Md)
            .build(k),

        "closebutton" => CloseButton::new().key("tile-closebutton").build(k),

        "disclosure" => Disclosure::new("tile-disclosure", "Shipping details")
            .size(Size::Md)
            .is_expanded(false)
            .content(
                Text::new("Ships in 2-4 business days.")
                    .size(TextSize::Sm)
                    .color(TextColor::Muted)
                    .build(k),
            )
            .build(k),

        "kbd" => row()
            .key("tile-kbd-wrap")
            .center_y()
            .gap(6.0)
            .child(Text::new("Press").size(TextSize::Sm).build(k))
            .child(
                Kbd::new()
                    .key("tile-kbd")
                    .size(Size::Lg)
                    .text("Ctrl")
                    .text("K")
                    .build(k),
            )
            .child(
                Text::new("to open the command palette.")
                    .size(TextSize::Sm)
                    .build(k),
            ),

        "link" => Link::new("Hover to see the underline")
            .key("tile-link")
            .color(Color::Default)
            .underline(LinkUnderline::Hover)
            .href("#")
            .build(k),

        "pagination" => Pagination::new("tile-pagination", 1, 10)
            .size(Size::Md)
            .build(k),

        "tabs" => Tabs::new("tile-tabs")
            .variant(TabsVariant::Primary)
            .size(Size::Md)
            .selected("photos")
            .tab(
                TabItem::new("photos", "Photos").panel(
                    col().pt(16.0).child(
                        Text::new("Your photo library.")
                            .size(TextSize::Sm)
                            .build(k),
                    ),
                ),
            )
            .tab(
                TabItem::new("music", "Music").panel(
                    col().pt(16.0).child(
                        Text::new("Playlists and albums.")
                            .size(TextSize::Sm)
                            .build(k),
                    ),
                ),
            )
            .tab(
                TabItem::new("videos", "Videos").panel(
                    col().pt(16.0).child(
                        Text::new("Everything you have filmed.")
                            .size(TextSize::Sm)
                            .build(k),
                    ),
                ),
            )
            .build(k),

        "taggroup" => col()
            .key("tile-taggroup-wrap")
            .items_start()
            .gap(1.0)
            .child(
                Text::new("Skills")
                    .size(TextSize::Sm)
                    .weight(TextWeight::Medium)
                    .build(k),
            )
            .child(
                TagGroup::new("tile-taggroup")
                    .label("Skills")
                    .size(Size::Md)
                    .color(Color::Default)
                    .tag(TagItem::new("design", "Design"))
                    .tag(TagItem::new("engineering", "Engineering"))
                    .tag(TagItem::new("product", "Product"))
                    .tag(TagItem::new("research", "Research"))
                    .build(k),
            ),

        "togglebutton" => ToggleButton::new("Bold")
            .key("tile-togglebutton")
            .variant(ToggleVariant::Default)
            .size(Size::Md)
            .is_selected(false)
            .build(k),

        "toolbar" => Toolbar::new()
            .key("tile-toolbar")
            .label("Edit actions")
            .child(
                Button::new("Cut")
                    .key("tile-toolbar-cut")
                    .variant(Variant::Tertiary)
                    .size(Size::Sm)
                    .build(k),
            )
            .child(
                Button::new("Copy")
                    .key("tile-toolbar-copy")
                    .variant(Variant::Tertiary)
                    .size(Size::Sm)
                    .build(k),
            )
            .child(
                Button::new("Paste")
                    .key("tile-toolbar-paste")
                    .variant(Variant::Tertiary)
                    .size(Size::Sm)
                    .build(k),
            )
            .build(k),

        _ => return None,
    };
    Some(el)
}
