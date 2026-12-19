//! HeroUI v3 color selection components: [`ColorSwatch`],
//! [`ColorSwatchPicker`], [`ColorArea`], [`ColorSlider`], [`ColorField`], and
//! [`ColorPicker`], all sharing [`PickerColor`], [`ColorChannel`], and
//! [`ColorSpace`].

mod color_area;
mod color_field;
mod color_picker;
mod color_slider;
mod color_swatch;
mod color_swatch_picker;
mod color_value;

#[cfg(test)]
mod tests;

pub use color_area::ColorArea;
pub use color_field::ColorField;
pub use color_picker::ColorPicker;
pub use color_slider::ColorSlider;
pub use color_swatch::{ColorSwatch, ColorSwatchShape};
pub use color_swatch_picker::{ColorSwatchLayout, ColorSwatchPicker, ColorSwatchPickerItemState};
pub use color_value::{
    ColorChannel, ColorSpace, HsbCoordinates, PickerColor, format_channel_value, parse_color_input,
};

use std::rc::Rc;

use rune::color::srgb_decode;
use rune::{Color as Rgba, El, Shadow, StateAccess, Tx, col, el, row};

/// Light checkerboard cell value (`#F7F7F7`), matching HeroUI v3.
const CHECKER_LIGHT_U8: u8 = 0xF7;
/// Dark checkerboard cell value (`#EFEFEF`), matching HeroUI v3.
const CHECKER_DARK_U8: u8 = 0xEF;

/// Type-erased callback fired when a color component emits a [`PickerColor`].
pub(crate) type ColorCallback = Rc<dyn Fn(StateAccess<'_>, PickerColor, &mut Tx)>;

/// Wraps a typed `Fn(&mut S, PickerColor)` callback into a [`ColorCallback`].
pub(crate) fn make_color_cb<S: 'static>(
    f: impl Fn(&mut S, PickerColor) + 'static,
) -> ColorCallback {
    Rc::new(
        move |state: StateAccess<'_>, color: PickerColor, _tx: &mut Tx| {
            if let Some(s) = state.cast::<S>() {
                f(s, color);
            }
        },
    )
}

/// Wraps a typed `Fn(&mut S, PickerColor, &mut Tx)` callback into a [`ColorCallback`].
pub(crate) fn make_color_cb_tx<S: 'static>(
    f: impl Fn(&mut S, PickerColor, &mut Tx) + 'static,
) -> ColorCallback {
    Rc::new(
        move |state: StateAccess<'_>, color: PickerColor, tx: &mut Tx| {
            if let Some(s) = state.cast::<S>() {
                f(s, color, tx);
            }
        },
    )
}

/// Converts 8-bit sRGB channels to a linear [`rune::Color`].
pub(crate) fn srgb_u8(r: u8, g: u8, b: u8, a: f32) -> Rgba {
    Rgba {
        r: srgb_decode(f32::from(r) / 255.0),
        g: srgb_decode(f32::from(g) / 255.0),
        b: srgb_decode(f32::from(b) / 255.0),
        a: a.clamp(0.0, 1.0),
    }
}

/// Light checkerboard fill color in linear sRGB.
pub(crate) fn checker_light() -> Rgba {
    srgb_u8(CHECKER_LIGHT_U8, CHECKER_LIGHT_U8, CHECKER_LIGHT_U8, 1.0)
}

/// Dark checkerboard fill color in linear sRGB.
pub(crate) fn checker_dark() -> Rgba {
    srgb_u8(CHECKER_DARK_U8, CHECKER_DARK_U8, CHECKER_DARK_U8, 1.0)
}

/// Subtle hairline border color for swatches, areas, and slider tracks.
pub(crate) fn color_surface_edge(dark: bool) -> Rgba {
    if dark {
        Rgba::WHITE.alpha(0.16)
    } else {
        Rgba::BLACK.alpha(0.1)
    }
}

/// Builds a rounded-clipped alpha checkerboard background of size `width x height`.
pub(crate) fn transparency_checker(width: f32, height: f32, cell: f32, radius: f32) -> El {
    let cell = cell.max(2.0);
    let cols = (width / cell).ceil().max(1.0) as usize;
    let rows = (height / cell).ceil().max(1.0) as usize;
    let light = checker_light();
    let dark = checker_dark();
    let mut grid = col()
        .size(width, height)
        .fill(light)
        .clip_rounded(radius)
        .a11y_hidden();
    for r in 0..rows {
        let mut line = row().w(width).h(cell);
        for c in 0..cols {
            let color = if (r + c) % 2 == 1 { dark } else { light };
            line = line.child(el().size(cell, cell).fill(color));
        }
        grid = grid.child(line);
    }
    grid
}

/// Builds the white-ringed circular thumb shared by [`ColorArea`] and [`ColorSlider`].
pub(crate) fn color_thumb(key: &str, fill: Rgba, size: f32, border_width: f32) -> El {
    el().key(key.to_owned())
        .size(size, size)
        .radius(size * 0.5)
        .fill(fill)
        .border(border_width, Rgba::WHITE)
        .box_shadow(Shadow {
            blur: 1.5,
            spread: 1.0,
            color: Rgba::BLACK.alpha(0.14),
            ..Shadow::default()
        })
        .box_shadow(Shadow {
            y: 1.0,
            blur: 2.0,
            color: Rgba::BLACK.alpha(0.22),
            ..Shadow::default()
        })
        .a11y_hidden()
}

/// Builds the subtle inset hairline shadow for color slider tracks.
pub(crate) fn color_track_shadow(dark: bool) -> Shadow {
    Shadow {
        spread: 1.0,
        color: color_surface_edge(dark),
        inset: true,
        ..Shadow::default()
    }
}

/// Builds a 13-stop saturated hue ramp (`0°..=360°`, every `30°`) across the
/// full track width so Rune's linear sRGB interpolation closely matches
/// HeroGPUI's gamma-encoded sRGB hue slider.
pub(crate) fn hue_gradient_stops() -> [(f32, Rgba); 13] {
    std::array::from_fn(|i| {
        let t = i as f32 / 12.0;
        (t, PickerColor::hsb(t * 360.0, 1.0, 1.0).to_rune_color())
    })
}

/// Returns the rounded whole-unit step size for `channel`.
pub(crate) fn channel_step(channel: ColorChannel) -> f32 {
    let (min, max) = channel.range();
    if max - min > 2.0 { 1.0 } else { 0.01 }
}

/// Returns the page step size (10% of the range) for `channel`.
pub(crate) fn channel_page_step(channel: ColorChannel) -> f32 {
    let (min, max) = channel.range();
    ((max - min) / 10.0).max(channel_step(channel))
}

/// Normalizes `value` within `channel`'s inclusive range into `0.0..=1.0`.
pub(crate) fn channel_norm(color: PickerColor, channel: ColorChannel, space: ColorSpace) -> f32 {
    let (min, max) = channel.range();
    ((color.channel_in(channel, space) - min) / (max - min)).clamp(0.0, 1.0)
}
