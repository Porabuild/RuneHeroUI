//! 48-component pixel-parity tile registry mirroring HeroGPUI's `.shots/*-tile-*.png` grid.

mod buttons;
mod display;
mod forms;
mod overlays;

use rune::El;
use rune_heroui::kit::Kit;

use crate::state::GalleryState;

/// All 48 component slugs with HeroGPUI v3 light and dark tile references.
#[cfg(test)]
pub const TILE_SLUGS: &[&str] = &[
    // buttons (14)
    "accordion",
    "badge",
    "breadcrumbs",
    "button",
    "buttongroup",
    "chip",
    "closebutton",
    "disclosure",
    "kbd",
    "link",
    "pagination",
    "tabs",
    "taggroup",
    "togglebutton",
    // display (9)
    "alert",
    "avatar",
    "card",
    "scrollshadow",
    "separator",
    "skeleton",
    "spinner",
    "surface",
    "typography",
    // forms (16)
    "checkbox",
    "checkboxgroup",
    "form",
    "input",
    "inputgroup",
    "inputotp",
    "label-messages",
    "listbox",
    "meter",
    "numberfield",
    "progressbar",
    "radiogroup",
    "slider",
    "switch",
    "textarea",
    "textfield",
    // overlays (9)
    "alertdialog",
    "combobox",
    "drawer",
    "dropdown",
    "modal",
    "popover",
    "select",
    "toast",
    "tooltip",
];

/// Renders the bare component tile for `slug` without gallery shell chrome.
pub fn render_tile(slug: &str, s: &GalleryState, k: &Kit, dark: bool, layer: &mut Vec<El>) -> El {
    buttons::render(slug, s, k, dark, layer)
        .or_else(|| display::render(slug, s, k, dark, layer))
        .or_else(|| forms::render(slug, s, k, dark, layer))
        .or_else(|| overlays::render(slug, s, k, dark, layer))
        .unwrap_or_else(|| panic!("unknown tile slug `{slug}`"))
}
