//! Focused 1-to-1 interactive demos for the 6 Color components.

use rune::{El, TextEdit, col, row};
use rune_heroui::kit::Kit;
use rune_heroui::{
    ColorArea, ColorChannel, ColorField, ColorPicker, ColorSlider, ColorSwatch, ColorSwatchLayout,
    ColorSwatchPicker, ColorSwatchShape, FieldVariant, PickerColor, SizeXl, Text, TextColor,
    TextSize, TextWeight,
};

use crate::state::GalleryState;

use super::FocusedDemo;

const SWATCH_PALETTE: [&str; 8] = [
    "#0085F5", "#17C964", "#F5A524", "#F31260", "#7828C8", "#0E8AAA", "#71717A", "#18181B",
];

fn palette_colors() -> Vec<PickerColor> {
    SWATCH_PALETTE
        .into_iter()
        .filter_map(PickerColor::from_hex)
        .collect()
}

pub fn render(slug: &str, s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> Option<FocusedDemo> {
    Some(match slug {
        "colorarea" => FocusedDemo::center(colorarea_demo(s, k)),
        "colorfield" => FocusedDemo::center(colorfield_demo(s, k)),
        "colorpicker" => FocusedDemo::upper_center(colorpicker_demo(s, k, layer)),
        "colorslider" => FocusedDemo::center(colorslider_demo(s, k)),
        "colorswatch" => FocusedDemo::center(colorswatch_demo(s, k)),
        "colorswatchpicker" => FocusedDemo::center(colorswatchpicker_demo(s, k)),
        _ => return None,
    })
}

fn hex_readout(value: PickerColor, k: &Kit) -> El {
    row()
        .gap(8.0)
        .center_y()
        .child(ColorSwatch::new(value).size(SizeXl::Sm).build(k))
        .child(
            Text::new(value.to_hex())
                .size(TextSize::Xs)
                .weight(TextWeight::Semibold)
                .color(TextColor::Muted)
                .mono(true)
                .build(k),
        )
}

fn colorarea_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-colorarea-demo")
        .gap(14.0)
        .items_center()
        .child(
            ColorArea::new("focused-color-area", s.color_value)
                .size(220.0, 220.0)
                .is_disabled(s.focused_disabled)
                .on_change(|st: &mut GalleryState, next: PickerColor| {
                    st.color_value = next;
                    st.color_hex_edit = TextEdit::new(next.to_hex());
                })
                .build(k),
        )
        .child(hex_readout(s.color_value, k))
}

fn colorfield_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-colorfield-demo")
        .w(280.0)
        .max_w_full()
        .gap(12.0)
        .items_center()
        .child(
            ColorField::new(&s.color_hex_edit)
                .key("focused-color-field")
                .label("Hex color")
                .value(s.color_value)
                .variant(FieldVariant::Primary)
                .is_disabled(s.focused_disabled)
                .is_invalid(s.focused_invalid)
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
        )
        .child(hex_readout(s.color_value, k))
}

fn colorpicker_demo(s: &GalleryState, k: &Kit, layer: &mut Vec<El>) -> El {
    ColorPicker::new("focused-color-picker", s.color_value)
        .label("Accent ColorPicker")
        .open(s.color_picker_open)
        .show_alpha(true)
        .is_disabled(s.focused_disabled)
        .swatches(palette_colors())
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
        .build(k, layer)
}

fn colorslider_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-colorslider-demo")
        .w(300.0)
        .max_w_full()
        .gap(14.0)
        .items_center()
        .child(
            ColorSlider::new("focused-cs-hue", s.color_value, ColorChannel::Hue)
                .length(280.0)
                .show_label(true)
                .is_disabled(s.focused_disabled)
                .on_change(|st: &mut GalleryState, next: PickerColor| {
                    st.color_value = next;
                    st.color_hex_edit = TextEdit::new(next.to_hex());
                })
                .build(k),
        )
        .child(
            ColorSlider::new("focused-cs-sat", s.color_value, ColorChannel::Saturation)
                .length(280.0)
                .show_label(true)
                .is_disabled(s.focused_disabled)
                .on_change(|st: &mut GalleryState, next: PickerColor| {
                    st.color_value = next;
                    st.color_hex_edit = TextEdit::new(next.to_hex());
                })
                .build(k),
        )
        .child(
            ColorSlider::new("focused-cs-alpha", s.color_value, ColorChannel::Alpha)
                .length(280.0)
                .show_label(true)
                .is_disabled(s.focused_disabled)
                .on_change(|st: &mut GalleryState, next: PickerColor| {
                    st.color_value = next;
                    st.color_hex_edit = TextEdit::new(next.to_hex());
                })
                .build(k),
        )
        .child(hex_readout(s.color_value, k))
}

fn colorswatch_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-colorswatch-demo")
        .gap(14.0)
        .items_center()
        .child(
            row()
                .gap(14.0)
                .center()
                .child(
                    ColorSwatch::new(s.color_value)
                        .key("fsw-xs")
                        .size(SizeXl::Xs)
                        .is_disabled(s.focused_disabled)
                        .build(k),
                )
                .child(
                    ColorSwatch::new(s.color_value)
                        .key("fsw-sm")
                        .size(SizeXl::Sm)
                        .is_disabled(s.focused_disabled)
                        .build(k),
                )
                .child(
                    ColorSwatch::new(s.color_value)
                        .key("fsw-md")
                        .size(SizeXl::Md)
                        .is_disabled(s.focused_disabled)
                        .build(k),
                )
                .child(
                    ColorSwatch::new(s.color_value)
                        .key("fsw-lg")
                        .size(SizeXl::Lg)
                        .shape(ColorSwatchShape::Square)
                        .is_disabled(s.focused_disabled)
                        .build(k),
                )
                .child(
                    ColorSwatch::new(s.color_value)
                        .key("fsw-xl")
                        .size(SizeXl::Xl)
                        .shape(ColorSwatchShape::Circle)
                        .is_disabled(s.focused_disabled)
                        .build(k),
                ),
        )
        .child(
            Text::new(format!("Active: {}", s.color_value.to_hex()))
                .size(TextSize::Xs)
                .weight(TextWeight::Semibold)
                .color(TextColor::Muted)
                .mono(true)
                .build(k),
        )
}

fn colorswatchpicker_demo(s: &GalleryState, k: &Kit) -> El {
    col()
        .key("focused-colorswatchpicker-demo")
        .gap(14.0)
        .items_center()
        .child(
            ColorSwatchPicker::new("focused-swatch-picker", palette_colors())
                .label("Palette swatches")
                .value(s.color_value)
                .layout(ColorSwatchLayout::Stack)
                .width(320.0)
                .is_disabled(s.focused_disabled)
                .on_change(|st: &mut GalleryState, next: PickerColor| {
                    st.color_value = next;
                    st.color_hex_edit = TextEdit::new(next.to_hex());
                })
                .build(k),
        )
        .child(hex_readout(s.color_value, k))
}
