//! HeroGPUI pixel-parity tile scenes for the 6 color components.

use rune::{El, TextEdit, col, text};
use rune_heroui::components::common::hero_tokens;
use rune_heroui::{
    ColorArea, ColorChannel, ColorField, ColorPicker, ColorSlider, ColorSwatch, ColorSwatchPicker,
    FieldVariant, PickerColor,
};
use rune_kit::Kit;

use crate::state::GalleryState;

const TILE_PALETTE: [&str; 8] = [
    "#0085F5", "#17C964", "#F5A524", "#F31260", "#7828C8", "#0E8AAA", "#71717A", "#18181B",
];

/// Renders a bare, centered HeroUI v3 color tile matching HeroGPUI's
/// `.shots/<slug>-tile-{v3|dark-v3}.png` reference.
pub fn render(
    slug: &str,
    s: &GalleryState,
    k: &Kit,
    dark: bool,
    layer: &mut Vec<El>,
) -> Option<El> {
    let _ = (s, dark);
    let accent = PickerColor::from_hex("#0085F5").unwrap_or_default();
    let el = match slug {
        "colorswatch" => ColorSwatch::new(accent).key("tile-colorswatch").build(k),
        "colorswatchpicker" => {
            let tokens = hero_tokens(k);
            let swatches = TILE_PALETTE.into_iter().filter_map(PickerColor::from_hex);
            col()
                .gap(16.0)
                .items_start()
                .child(
                    ColorSwatchPicker::new("tile-colorswatchpicker", swatches)
                        .value(accent)
                        .width(260.0)
                        .label("Colors")
                        .build(k),
                )
                .child(
                    text(format!("Selected: {}", accent.to_hex()))
                        .font(k.ty.ui)
                        .color(tokens.theme.colors.foreground),
                )
        }
        "colorarea" => ColorArea::new("tile-colorarea", accent)
            .size(224.0, 224.0)
            .build(k),
        "colorslider" => ColorSlider::new("tile-colorslider", accent, ColorChannel::Hue)
            .length(240.0)
            .show_label(true)
            .build(k),
        "colorfield" => {
            let hex_edit = TextEdit::new("#0085F5");
            col().w(256.0).child(
                ColorField::new(&hex_edit)
                    .key("tile-colorfield")
                    .label("Color")
                    .value(accent)
                    .variant(FieldVariant::Primary)
                    .build(k),
            )
        }
        "colorpicker" => ColorPicker::new("tile-colorpicker", accent)
            .label("Accent")
            .open(false)
            .build(k, layer),
        _ => return None,
    };
    Some(el)
}
