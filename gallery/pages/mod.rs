//! Category page renderers and global overlay helpers.

mod buttons;
mod colors;
mod dates;
mod forms;
mod interop;
mod navigation;
mod overlays;
mod overview;
mod states;
mod surfaces;

use rune::El;
use rune_heroui::kit::Kit;
use rune_heroui::{
    Backdrop, CommandGroup, CommandItem, CommandPalette, IconName, ToastPlacement, ToastRegion,
};

use crate::state::{AccentPreset, Category, GalleryState, SubView};

/// Renders the active category page body and appends page-owned overlays to `layer`.
pub fn render_category(s: &GalleryState, k: &Kit, dark: bool, layer: &mut Vec<El>) -> El {
    match (s.category, s.subview) {
        (Category::Overview, _) => overview::view(s, k, dark),
        (Category::Buttons, SubView::ButtonsExtras) => buttons::view_extras(s, k),
        (Category::Buttons, _) => buttons::view(s, k),
        (Category::Surfaces, SubView::SurfacesExtras) => surfaces::view_extras(s, k),
        (Category::Surfaces, _) => surfaces::view(s, k),
        (Category::Forms, SubView::FormsInputs) => forms::view_inputs(s, k),
        (Category::Forms, _) => forms::view(s, k),
        (Category::Navigation, SubView::NavigationExtras) => navigation::view_extras(s, k),
        (Category::Navigation, _) => navigation::view(s, k),
        (Category::Colors, _) => colors::view(s, k, layer),
        (Category::Dates, _) => dates::view(s, k, layer),
        (Category::Overlays, _) => overlays::view(s, k, layer),
        (Category::States, _) => states::view(s, k),
        (Category::Interop, _) => interop::view(s, k),
    }
}

/// Mounts the global `Cmd/Ctrl+K` command palette and live toast region into `layer`.
pub fn mount_global_overlays(s: &GalleryState, k: &Kit, dark: bool, layer: &mut Vec<El>) {
    let mut nav_group = CommandGroup::new("Navigate", []);
    for cat in Category::ALL {
        nav_group = nav_group.item(
            CommandItem::new(format!("nav:{}", cat.id()), cat.label())
                .description(cat.subtitle())
                .icon(cat.icon())
                .keywords([cat.id(), "page", "section"]),
        );
    }

    let mut theme_group = CommandGroup::new("Themes", []).item(
        CommandItem::new("theme:toggle", "Toggle Light / Dark Mode")
            .description("Switch light and dark mode")
            .icon(IconName::SunMoon)
            .keywords(["appearance", "dark", "light", "mode"]),
    );
    for preset in AccentPreset::ALL {
        theme_group = theme_group.item(
            CommandItem::new(
                format!("accent:{}", preset.id()),
                format!("Accent: {}", preset.label()),
            )
            .description("Switch OKLCH accent preset")
            .icon(IconName::Palette)
            .keywords(["accent", "color", "theme", "oklch"]),
        );
    }

    let _ = CommandPalette::new("gallery-command-palette", &s.command_query)
        .open(s.command_palette_open)
        .backdrop(Backdrop::Blur)
        .placeholder("Jump to a category or switch theme…")
        .group(nav_group)
        .group(theme_group)
        .on_edit(|st: &mut GalleryState| &mut st.command_query)
        .on_select(move |st: &mut GalleryState, id: &str| {
            st.command_palette_open = false;
            st.overlay_last_event = format!("Command palette picked: {id}");
            if let Some(cat_id) = id.strip_prefix("nav:") {
                if let Some(cat) = Category::ALL.into_iter().find(|c| c.id() == cat_id) {
                    st.category = cat;
                }
            } else if id == "theme:toggle" {
                st.toggle_appearance(dark);
            } else if let Some(preset_id) = id.strip_prefix("accent:") {
                if let Some(preset) = AccentPreset::ALL.into_iter().find(|p| p.id() == preset_id) {
                    st.accent = preset;
                }
            }
        })
        .on_close(|st: &mut GalleryState| {
            st.command_palette_open = false;
        })
        .build(k, layer);

    if !s.toasts.is_empty() {
        let _ = ToastRegion::new()
            .key("gallery-toast-region")
            .placement(ToastPlacement::BottomEnd)
            .items(s.toasts.clone())
            .on_dismiss(|st: &mut GalleryState, id: &str| {
                st.dismiss_toast(id);
            })
            .on_action(|st: &mut GalleryState, id: &str| {
                st.overlay_last_event = format!("Toast action clicked on {id}");
                st.dismiss_toast(id);
            })
            .build(k, layer);
    }
}
