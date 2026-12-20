//! Colors page: ColorSwatch, ColorSwatchPicker, ColorArea, ColorSlider, ColorField, and ColorPicker.

use rune::{El, TextEdit, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    ColorArea, ColorChannel, ColorField, ColorPicker, ColorSlider, ColorSwatch, ColorSwatchLayout,
    ColorSwatchPicker, ColorSwatchShape, FieldVariant, PickerColor, SizeXl, Text, TextColor,
    TextSize, TextWeight,
};

use crate::state::GalleryState;
use crate::ui::{page_header, section_card, wrap_row};

const SWATCH_PALETTE: [&str; 8] = [
    "#0085F5", "#17C964", "#F5A524", "#F31260", "#7828C8", "#0E8AAA", "#71717A", "#18181B",
];

fn palette_colors() -> Vec<PickerColor> {
    SWATCH_PALETTE
        .into_iter()
        .filter_map(PickerColor::from_hex)
        .collect()
}

pub fn render_component(slug: &str, s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> Option<El> {
    match slug {
        "colorswatch" | "colorswatchpicker" => Some(swatches_card(s, k)),
        "colorarea" | "colorslider" => Some(area_card(s, k)),
        "colorfield" | "colorpicker" => Some(field_card(s, k, layer)),
        _ => None,
    }
}

pub fn view(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let swatches_card = swatches_card(s, k);
    let area_card = area_card(s, k);
    let field_card = field_card(s, k, layer);

    col()
        .key("page-colors")
        .w_full()
        .gap(20.0)
        .child(page_header(
            "colors-header",
            "Colors",
            "Swatches, 2D color area, channel sliders, hex field, and full popover picker.",
            k,
        ))
        .child(swatches_card)
        .child(area_card)
        .child(field_card)
}

fn swatches_card(s: &GalleryState, k: &Kit) -> El {
    let palette = palette_colors();
    let hex = s.color_value.to_hex();

    let swatch_row = wrap_row("colors-swatches-row", 14.0)
        .child(
            ColorSwatch::new(s.color_value)
                .key("swatch-xs")
                .size(SizeXl::Xs)
                .build(k),
        )
        .child(
            ColorSwatch::new(s.color_value)
                .key("swatch-sm")
                .size(SizeXl::Sm)
                .build(k),
        )
        .child(
            ColorSwatch::new(s.color_value)
                .key("swatch-md")
                .size(SizeXl::Md)
                .build(k),
        )
        .child(
            ColorSwatch::new(s.color_value)
                .key("swatch-lg")
                .size(SizeXl::Lg)
                .shape(ColorSwatchShape::Square)
                .build(k),
        )
        .child(
            ColorSwatch::new(s.color_value)
                .key("swatch-xl")
                .size(SizeXl::Xl)
                .shape(ColorSwatchShape::Circle)
                .build(k),
        )
        .child(
            Text::new(format!("Active: {hex}"))
                .size(TextSize::Xs)
                .weight(TextWeight::Semibold)
                .color(TextColor::Muted)
                .mono(true)
                .build(k),
        );

    let swatch_picker = ColorSwatchPicker::new("colors-swatch-picker", palette)
        .label("Palette swatches")
        .value(s.color_value)
        .layout(ColorSwatchLayout::Stack)
        .width(320.0)
        .on_change(|st: &mut GalleryState, next: PickerColor| {
            st.color_value = next;
            st.color_hex_edit = TextEdit::new(next.to_hex());
        })
        .build(k);

    section_card(
        "colors-swatches-card",
        "ColorSwatch & ColorSwatchPicker",
        "Alpha-aware color chips across SizeXl steps and selectable swatch palettes.",
        col()
            .w_full()
            .gap(16.0)
            .child(swatch_row)
            .child(swatch_picker),
        k,
    )
}

fn area_card(s: &GalleryState, k: &Kit) -> El {
    let picker_controls = row()
        .key("colors-area-sliders-row")
        .w_full()
        .gap(24.0)
        .flex_wrap()
        .child(
            ColorArea::new("colors-area", s.color_value)
                .size(216.0, 216.0)
                .on_change(|st: &mut GalleryState, next: PickerColor| {
                    st.color_value = next;
                    st.color_hex_edit = TextEdit::new(next.to_hex());
                })
                .build(k),
        )
        .child(
            col()
                .w(280.0)
                .gap(14.0)
                .child(
                    ColorSlider::new("colors-slider-hue", s.color_value, ColorChannel::Hue)
                        .length(280.0)
                        .show_label(true)
                        .on_change(|st: &mut GalleryState, next: PickerColor| {
                            st.color_value = next;
                            st.color_hex_edit = TextEdit::new(next.to_hex());
                        })
                        .build(k),
                )
                .child(
                    ColorSlider::new("colors-slider-sat", s.color_value, ColorChannel::Saturation)
                        .length(280.0)
                        .show_label(true)
                        .on_change(|st: &mut GalleryState, next: PickerColor| {
                            st.color_value = next;
                            st.color_hex_edit = TextEdit::new(next.to_hex());
                        })
                        .build(k),
                )
                .child(
                    ColorSlider::new("colors-slider-alpha", s.color_value, ColorChannel::Alpha)
                        .length(280.0)
                        .show_label(true)
                        .on_change(|st: &mut GalleryState, next: PickerColor| {
                            st.color_value = next;
                            st.color_hex_edit = TextEdit::new(next.to_hex());
                        })
                        .build(k),
                ),
        );

    section_card(
        "colors-area-card",
        "ColorArea & ColorSlider",
        "Two-dimensional saturation/brightness drag plane paired with hue, saturation, and alpha channel sliders.",
        picker_controls,
        k,
    )
}

fn field_card(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    let palette = palette_colors();
    let field_and_picker = row()
        .key("colors-field-picker-row")
        .w_full()
        .gap(24.0)
        .flex_wrap()
        .child(
            col().w(260.0).child(
                ColorField::new(&s.color_hex_edit)
                    .key("colors-field-hex")
                    .label("Hex color")
                    .value(s.color_value)
                    .variant(FieldVariant::Primary)
                    .on_edit(|st: &mut GalleryState| &mut st.color_hex_edit)
                    .on_submit_color(
                        |st: &mut GalleryState| &mut st.color_hex_edit,
                        |st: &mut GalleryState, next: Option<PickerColor>| {
                            if let Some(c) = next {
                                st.color_value = c;
                            }
                        },
                    )
                    .build(k),
            ),
        )
        .child(
            ColorPicker::new("colors-popover-picker", s.color_value)
                .label("Accent ColorPicker")
                .open(s.color_picker_open)
                .show_alpha(true)
                .swatches(palette)
                .hex_field(&s.color_hex_edit)
                .on_hex_edit(|st: &mut GalleryState| &mut st.color_hex_edit)
                .on_change(|st: &mut GalleryState, next: PickerColor| {
                    st.color_value = next;
                    st.color_hex_edit = TextEdit::new(next.to_hex());
                })
                .on_toggle(|st: &mut GalleryState| {
                    st.color_picker_open = !st.color_picker_open;
                })
                .on_close(|st: &mut GalleryState| {
                    st.color_picker_open = false;
                })
                .build(k, layer),
        );

    section_card(
        "colors-field-card",
        "ColorField & ColorPicker",
        "Validated hex input with live swatch preview and anchored popover picker with alpha and palette swatches.",
        field_and_picker,
        k,
    )
}
