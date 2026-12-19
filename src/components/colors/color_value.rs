//! Shared color value model ([`PickerColor`], [`ColorChannel`], [`ColorSpace`]),
//! hex/channel parsing and formatting, and interop with [`rune::Color`] and
//! [`rune_headless::color_picker`] (`Hsv` / `Hsva`).

use std::ops::Deref;

use rune::Color as Rgba;
use rune::color::{srgb_decode, srgb_encode};
use rune_headless::color_picker::{Hsv, Hsva, clamp_unit};

/// The color space a channel belongs to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorSpace {
    /// Hue, saturation, and brightness (default working space).
    #[default]
    Hsb,
    /// Hue, saturation, and lightness.
    Hsl,
    /// Red, green, and blue.
    Rgb,
}

impl ColorSpace {
    /// Every color space, in display order.
    pub const ALL: [ColorSpace; 3] = [ColorSpace::Hsb, ColorSpace::Hsl, ColorSpace::Rgb];

    /// Uppercase display label (`"HSB"`, `"HSL"`, or `"RGB"`).
    pub fn label(self) -> &'static str {
        match self {
            ColorSpace::Hsb => "HSB",
            ColorSpace::Hsl => "HSL",
            ColorSpace::Rgb => "RGB",
        }
    }

    /// The two channels edited along `(x, y)` by a [`crate::components::colors::ColorArea`].
    pub fn area_channels(self) -> (ColorChannel, ColorChannel) {
        match self {
            ColorSpace::Hsb => (ColorChannel::Saturation, ColorChannel::Brightness),
            ColorSpace::Hsl => (ColorChannel::Saturation, ColorChannel::Lightness),
            ColorSpace::Rgb => (ColorChannel::Red, ColorChannel::Green),
        }
    }
}

/// A single editable channel of a [`PickerColor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorChannel {
    /// Hue in degrees (`0.0..=360.0`).
    Hue,
    /// Saturation (`0.0..=1.0`), interpreted according to [`ColorSpace`].
    Saturation,
    /// HSB value / brightness (`0.0..=1.0`).
    Brightness,
    /// HSL lightness (`0.0..=1.0`).
    Lightness,
    /// Straight alpha opacity (`0.0..=1.0`).
    Alpha,
    /// Red sRGB channel (`0.0..=255.0`).
    Red,
    /// Green sRGB channel (`0.0..=255.0`).
    Green,
    /// Blue sRGB channel (`0.0..=255.0`).
    Blue,
}

impl ColorChannel {
    /// English display label for this channel.
    pub fn label(self) -> &'static str {
        match self {
            ColorChannel::Hue => "Hue",
            ColorChannel::Saturation => "Saturation",
            ColorChannel::Brightness => "Brightness",
            ColorChannel::Lightness => "Lightness",
            ColorChannel::Alpha => "Alpha",
            ColorChannel::Red => "Red",
            ColorChannel::Green => "Green",
            ColorChannel::Blue => "Blue",
        }
    }

    /// Inclusive numeric range `(min, max)` for this channel.
    pub fn range(self) -> (f32, f32) {
        match self {
            ColorChannel::Hue => (0.0, 360.0),
            ColorChannel::Saturation
            | ColorChannel::Brightness
            | ColorChannel::Lightness
            | ColorChannel::Alpha => (0.0, 1.0),
            ColorChannel::Red | ColorChannel::Green | ColorChannel::Blue => (0.0, 255.0),
        }
    }
}

/// HSB coordinates plus straight alpha backing [`PickerColor`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HsbCoordinates {
    /// Hue in degrees (`0.0..=360.0`, preserving `360.0` as a distinct slider endpoint).
    pub hue: f32,
    /// Saturation (`0.0..=1.0`).
    pub saturation: f32,
    /// Brightness / value (`0.0..=1.0`).
    pub brightness: f32,
    /// Straight alpha (`0.0..=1.0`).
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ColorModel {
    Hsb,
    Hsl { saturation: f32, lightness: f32 },
}

/// Color value shared by every RuneHeroUI color component.
///
/// Stores HSB coordinates and straight alpha (matching HeroUI v3 and React Aria)
/// while preserving HSL saturation/lightness across achromatic endpoints and
/// interoperating directly with [`rune::Color`], [`Hsv`], and [`Hsva`].
#[derive(Clone, Copy, Debug)]
pub struct PickerColor {
    coordinates: HsbCoordinates,
    model: ColorModel,
}

impl Deref for PickerColor {
    type Target = HsbCoordinates;

    fn deref(&self) -> &Self::Target {
        &self.coordinates
    }
}

impl PartialEq for PickerColor {
    fn eq(&self, other: &Self) -> bool {
        self.coordinates == other.coordinates
    }
}

impl Default for PickerColor {
    fn default() -> Self {
        Self::hsb(210.0, 1.0, 1.0)
    }
}

impl PickerColor {
    /// Creates an opaque color from `hue` (wrapped into `0.0..360.0`, preserving `360.0`),
    /// `saturation`, and `brightness` (clamped to `0.0..=1.0`).
    pub fn hsb(hue: f32, saturation: f32, brightness: f32) -> Self {
        Self {
            coordinates: HsbCoordinates {
                hue: normalize_hue(hue),
                saturation: clamp_unit(saturation),
                brightness: clamp_unit(brightness),
                alpha: 1.0,
            },
            model: ColorModel::Hsb,
        }
    }

    /// Creates an opaque color from HSL `hue` (`0.0..=360.0`), `saturation`, and `lightness`
    /// (`0.0..=1.0`).
    pub fn hsl(hue: f32, saturation: f32, lightness: f32) -> Self {
        let s = clamp_unit(saturation);
        let l = clamp_unit(lightness);
        Self::hsb(hue, 0.0, 0.0).with_hsl_channels(s, l)
    }

    /// Returns a copy with straight `alpha` clamped to `0.0..=1.0`.
    pub fn with_alpha(mut self, alpha: f32) -> Self {
        self.coordinates.alpha = clamp_unit(alpha);
        self
    }

    /// Parses `#rgb`, `#rgba`, `#rrggbb`, or `#rrggbbaa` (leading `#` optional, case-insensitive).
    pub fn from_hex(text: &str) -> Option<Self> {
        let hsva = Hsva::from_hex(text)?;
        Some(Self::from_hsva(hsva))
    }

    /// Builds an opaque color from normalized sRGB-encoded channels (`0.0..=1.0`).
    pub fn from_rgb(r: f32, g: f32, b: f32) -> Self {
        Self::from_hsv(Hsv::from_srgb([r, g, b]))
    }

    /// Returns normalized sRGB-encoded channels `(r, g, b)` in `0.0..=1.0`.
    pub fn to_rgb(self) -> (f32, f32, f32) {
        let [r, g, b] = self.to_hsv().to_srgb();
        (r, g, b)
    }

    /// Builds a color from a linear sRGB [`rune::Color`], preserving straight alpha.
    pub fn from_rune_color(color: Rgba) -> Self {
        Self::from_hsva(Hsva::from_color(color))
    }

    /// Converts this color to a linear sRGB [`rune::Color`], preserving straight alpha.
    pub fn to_rune_color(self) -> Rgba {
        let [r, g, b] = self.to_hsv().to_srgb().map(srgb_decode);
        Rgba {
            r,
            g,
            b,
            a: clamp_unit(self.alpha),
        }
    }

    /// Builds an opaque color from a [`rune_headless::color_picker::Hsv`] value.
    pub fn from_hsv(hsv: Hsv) -> Self {
        Self {
            coordinates: HsbCoordinates {
                hue: normalize_hue(hsv.h),
                saturation: clamp_unit(hsv.s),
                brightness: clamp_unit(hsv.v),
                alpha: 1.0,
            },
            model: ColorModel::Hsb,
        }
    }

    /// Converts this color to [`rune_headless::color_picker::Hsv`], dropping alpha.
    pub fn to_hsv(self) -> Hsv {
        Hsv {
            h: self.hue,
            s: self.saturation,
            v: self.brightness,
        }
    }

    /// Builds a color from [`rune_headless::color_picker::Hsva`], preserving straight alpha.
    pub fn from_hsva(hsva: Hsva) -> Self {
        Self::from_hsv(hsva.hsv()).with_alpha(hsva.a)
    }

    /// Converts this color to [`rune_headless::color_picker::Hsva`], preserving straight alpha.
    pub fn to_hsva(self) -> Hsva {
        Hsva::from_hsv(self.to_hsv(), self.alpha)
    }

    /// Formats uppercase `#RRGGBB`, or `#RRGGBBAA` when `alpha < 1.0`.
    pub fn to_hex(self) -> String {
        let [r, g, b, a] = self.to_hsva().to_srgba8();
        if self.alpha >= 1.0 {
            format!("#{r:02X}{g:02X}{b:02X}")
        } else {
            format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
        }
    }

    /// Returns the HSL saturation (`0.0..=1.0`).
    pub fn hsl_saturation(self) -> f32 {
        if let ColorModel::Hsl { saturation, .. } = self.model {
            return saturation;
        }
        let l = self.brightness * (1.0 - self.saturation / 2.0);
        let denom = l.min(1.0 - l);
        if denom <= f32::EPSILON {
            0.0
        } else {
            ((self.brightness - l) / denom).clamp(0.0, 1.0)
        }
    }

    /// Returns the HSL lightness (`0.0..=1.0`).
    pub fn hsl_lightness(self) -> f32 {
        match self.model {
            ColorModel::Hsl { lightness, .. } => lightness,
            ColorModel::Hsb => self.brightness * (1.0 - self.saturation / 2.0),
        }
    }

    /// Returns a copy with HSL saturation replaced, preserving hue and HSL lightness.
    pub fn with_hsl_saturation(self, s: f32) -> Self {
        self.with_hsl_channels(clamp_unit(s), self.hsl_lightness())
    }

    /// Returns a copy with HSL lightness replaced, preserving hue and HSL saturation.
    pub fn with_hsl_lightness(self, l: f32) -> Self {
        self.with_hsl_channels(self.hsl_saturation(), clamp_unit(l))
    }

    fn with_hsl_channels(self, s: f32, l: f32) -> Self {
        let v = l + s * l.min(1.0 - l);
        let sv = if v <= f32::EPSILON {
            0.0
        } else {
            (2.0 * (1.0 - l / v)).clamp(0.0, 1.0)
        };
        Self {
            coordinates: HsbCoordinates {
                saturation: sv,
                brightness: v,
                ..self.coordinates
            },
            model: ColorModel::Hsl {
                saturation: s,
                lightness: l,
            },
        }
    }

    /// Reads `channel` in `space`.
    pub fn channel_in(self, channel: ColorChannel, space: ColorSpace) -> f32 {
        match (channel, space) {
            (ColorChannel::Saturation, ColorSpace::Hsl) => self.hsl_saturation(),
            (ColorChannel::Lightness, ColorSpace::Hsl) => self.hsl_lightness(),
            _ => self.channel(channel),
        }
    }

    /// Replaces `channel` in `space`, preserving the active color model on achromatic endpoints.
    pub fn with_channel_in(self, channel: ColorChannel, space: ColorSpace, value: f32) -> Self {
        match (channel, space) {
            (ColorChannel::Saturation, ColorSpace::Hsl) => self.with_hsl_saturation(value),
            (ColorChannel::Lightness, ColorSpace::Hsl) => self.with_hsl_lightness(value),
            (ColorChannel::Hue, ColorSpace::Hsl) => Self {
                coordinates: HsbCoordinates {
                    hue: normalize_hue(value),
                    ..self.coordinates
                },
                ..self
            },
            (ColorChannel::Alpha, ColorSpace::Hsl) => self.with_alpha(value),
            _ => self.with_channel(channel, value),
        }
    }

    /// Reads `channel` using its native range (hue `0..=360`, RGB `0..=255`, others `0..=1`).
    pub fn channel(self, channel: ColorChannel) -> f32 {
        let (r, g, b) = self.to_rgb();
        match channel {
            ColorChannel::Hue => self.hue,
            ColorChannel::Saturation => self.saturation,
            ColorChannel::Brightness => self.brightness,
            ColorChannel::Lightness => self.hsl_lightness(),
            ColorChannel::Alpha => self.alpha,
            ColorChannel::Red => r * 255.0,
            ColorChannel::Green => g * 255.0,
            ColorChannel::Blue => b * 255.0,
        }
    }

    /// Returns a copy with `channel` replaced (clamped to [`ColorChannel::range`]).
    pub fn with_channel(self, channel: ColorChannel, value: f32) -> Self {
        let (min, max) = channel.range();
        let value = if value.is_finite() {
            value.clamp(min, max)
        } else {
            min
        };
        let (r, g, b) = self.to_rgb();
        match channel {
            ColorChannel::Hue => Self {
                coordinates: HsbCoordinates {
                    hue: normalize_hue(value),
                    ..self.coordinates
                },
                model: ColorModel::Hsb,
            },
            ColorChannel::Saturation => Self {
                coordinates: HsbCoordinates {
                    saturation: value,
                    ..self.coordinates
                },
                model: ColorModel::Hsb,
            },
            ColorChannel::Brightness => Self {
                coordinates: HsbCoordinates {
                    brightness: value,
                    ..self.coordinates
                },
                model: ColorModel::Hsb,
            },
            ColorChannel::Lightness => self.with_hsl_lightness(value),
            ColorChannel::Alpha => Self {
                coordinates: HsbCoordinates {
                    alpha: value,
                    ..self.coordinates
                },
                ..self
            },
            ColorChannel::Red => Self::from_rgb(value / 255.0, g, b).with_alpha(self.alpha),
            ColorChannel::Green => Self::from_rgb(r, value / 255.0, b).with_alpha(self.alpha),
            ColorChannel::Blue => Self::from_rgb(r, g, value / 255.0).with_alpha(self.alpha),
        }
    }

    /// Preserves `previous`'s hue on grays/black and saturation on black.
    pub fn keep_hue(self, previous: Self) -> Self {
        let hsv = self.to_hsv().keep_hue(previous.to_hsv());
        Self::from_hsv(hsv).with_alpha(self.alpha)
    }

    /// Converts linear sRGB channels directly into sRGB-encoded `u8` triples.
    pub fn to_srgb8(self) -> [u8; 3] {
        self.to_hsv().to_srgb8()
    }

    /// Constructs an opaque color from 8-bit sRGB channels.
    pub fn from_srgb8(rgb: [u8; 3]) -> Self {
        Self::from_hsv(Hsv::from_srgb8(rgb))
    }

    /// Returns the sRGB-encoded representation of a linear [`rune::Color`].
    pub fn rune_color_to_hex(color: Rgba) -> String {
        let r = (srgb_encode(clamp_unit(color.r)) * 255.0).round() as u8;
        let g = (srgb_encode(clamp_unit(color.g)) * 255.0).round() as u8;
        let b = (srgb_encode(clamp_unit(color.b)) * 255.0).round() as u8;
        let a = (clamp_unit(color.a) * 255.0).round() as u8;
        if color.a >= 1.0 {
            format!("#{r:02X}{g:02X}{b:02X}")
        } else {
            format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
        }
    }
}

impl From<Rgba> for PickerColor {
    fn from(color: Rgba) -> Self {
        Self::from_rune_color(color)
    }
}

impl From<PickerColor> for Rgba {
    fn from(color: PickerColor) -> Self {
        color.to_rune_color()
    }
}

impl From<Hsv> for PickerColor {
    fn from(hsv: Hsv) -> Self {
        Self::from_hsv(hsv)
    }
}

impl From<PickerColor> for Hsv {
    fn from(color: PickerColor) -> Self {
        color.to_hsv()
    }
}

impl From<Hsva> for PickerColor {
    fn from(hsva: Hsva) -> Self {
        Self::from_hsva(hsva)
    }
}

impl From<PickerColor> for Hsva {
    fn from(color: PickerColor) -> Self {
        color.to_hsva()
    }
}

#[expect(
    clippy::float_cmp,
    reason = "preserves 360.0 as a distinct hue slider endpoint"
)]
fn normalize_hue(hue: f32) -> f32 {
    if !hue.is_finite() {
        0.0
    } else if hue == 360.0 {
        hue
    } else {
        hue.rem_euclid(360.0)
    }
}

/// Formats `channel` of `color` in `space` for slider readouts and channel fields
/// (`"207°"`, `"85%"`, `"245"`).
pub fn format_channel_value(
    color: PickerColor,
    channel: ColorChannel,
    space: ColorSpace,
) -> String {
    let raw = color.channel_in(channel, space);
    match channel {
        ColorChannel::Hue => format!("{}°", raw.round()),
        ColorChannel::Red | ColorChannel::Green | ColorChannel::Blue => {
            format!("{}", raw.round())
        }
        ColorChannel::Saturation
        | ColorChannel::Brightness
        | ColorChannel::Lightness
        | ColorChannel::Alpha => format!("{}%", (raw * 100.0).round()),
    }
}

/// Parses a hex string (when `channel` is `None`) or a channel numeric string
/// (accepting optional trailing `°` for hue or `%` for normalized channels).
pub fn parse_color_input(
    base: PickerColor,
    channel: Option<ColorChannel>,
    space: ColorSpace,
    text: &str,
) -> Option<PickerColor> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let Some(channel) = channel else {
        return PickerColor::from_hex(trimmed);
    };
    let parsed: f32 = match channel {
        ColorChannel::Hue => {
            let num = trimmed.strip_suffix('°').unwrap_or(trimmed).trim();
            num.parse().ok()?
        }
        ColorChannel::Red | ColorChannel::Green | ColorChannel::Blue => trimmed.parse().ok()?,
        ColorChannel::Saturation
        | ColorChannel::Brightness
        | ColorChannel::Lightness
        | ColorChannel::Alpha => {
            let num = trimmed.strip_suffix('%').unwrap_or(trimmed).trim();
            num.parse::<f32>().ok()? / 100.0
        }
    };
    if !parsed.is_finite() {
        return None;
    }
    let (min, max) = channel.range();
    Some(base.with_channel_in(channel, space, parsed.clamp(min, max)))
}
