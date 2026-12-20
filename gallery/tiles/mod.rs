//! 66-component pixel-parity tile registry mirroring HeroGPUI's `.shots/*-tile-*.png` grid.

mod buttons;
mod colors;
mod dates;
mod display;
mod forms;
mod overlays;
mod states;

use rune::El;
use rune_heroui::kit::Kit;

use crate::state::GalleryState;

/// All 18 interactive/open/variant state scenes rendered bare at `624×361`.
pub const STATE_SLUGS: &[&str] = &[
    "dropdown-open",
    "select-open",
    "combobox-open",
    "autocomplete-open",
    "tooltip-open",
    "toast-open",
    "colorpicker-open",
    "datepicker-open",
    "daterangepicker-open",
    "button-variants",
    "input-states",
    "checkbox-states",
    "switch-states",
    "tabs-secondary",
    "alert-statuses",
    "badge-variants",
    "chip-variants",
    "slider-states",
];

/// All 66 component slugs with HeroGPUI v3 light and dark tile references (alphabetical).
pub const TILE_SLUGS: &[&str] = &[
    "accordion",
    "alert",
    "alertdialog",
    "autocomplete",
    "avatar",
    "badge",
    "breadcrumbs",
    "button",
    "buttongroup",
    "calendar",
    "card",
    "checkbox",
    "checkboxgroup",
    "chip",
    "closebutton",
    "colorarea",
    "colorfield",
    "colorpicker",
    "colorslider",
    "colorswatch",
    "colorswatchpicker",
    "combobox",
    "datefield",
    "datepicker",
    "daterangepicker",
    "disclosure",
    "drawer",
    "dropdown",
    "fieldset",
    "form",
    "input",
    "inputgroup",
    "inputotp",
    "kbd",
    "label-messages",
    "link",
    "listbox",
    "meter",
    "modal",
    "numberfield",
    "pagination",
    "popover",
    "progressbar",
    "progresscircle",
    "radiogroup",
    "rangecalendar",
    "scrollshadow",
    "searchfield",
    "select",
    "separator",
    "skeleton",
    "slider",
    "spinner",
    "surface",
    "switch",
    "table",
    "tabs",
    "taggroup",
    "textarea",
    "textfield",
    "timefield",
    "toast",
    "togglebutton",
    "toolbar",
    "tooltip",
    "typography",
];

/// Extra RuneHeroUI tile scenes outside the 66 HeroGPUI parity set (alphabetical).
pub const EXTRA_TILE_SLUGS: &[&str] = &["commandpalette", "heroicon", "hovercard"];

/// Resolves a tile slug from either the 66 parity tiles or the 3 extra RuneHeroUI tiles.
pub fn match_tile_slug(slug: &str) -> Option<&'static str> {
    TILE_SLUGS
        .iter()
        .chain(EXTRA_TILE_SLUGS.iter())
        .copied()
        .find(|&id| id == slug)
}

/// Renders the bare component tile for `slug` without gallery shell chrome.
pub fn render_tile(slug: &str, s: &GalleryState, k: &Kit, dark: bool, layer: &mut Vec<El>) -> El {
    buttons::render(slug, s, k, dark, layer)
        .or_else(|| colors::render(slug, s, k, dark, layer))
        .or_else(|| dates::render(slug, s, k, dark, layer))
        .or_else(|| display::render(slug, s, k, dark, layer))
        .or_else(|| forms::render(slug, s, k, dark, layer))
        .or_else(|| overlays::render(slug, s, k, dark, layer))
        .unwrap_or_else(|| panic!("unknown tile slug `{slug}`"))
}

/// Renders one of the 18 interactive/open/variant state scenes without gallery shell chrome.
pub fn render_state_tile(
    slug: &str,
    s: &GalleryState,
    k: &Kit,
    dark: bool,
    layer: &mut Vec<El>,
) -> El {
    states::render(slug, s, k, dark, layer)
        .unwrap_or_else(|| panic!("unknown state tile slug `{slug}`"))
}
