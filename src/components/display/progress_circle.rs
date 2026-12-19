//! ProgressCircle — HeroUI v3 circular progress indicator (`role="progressbar"`).
//!
//! Renders a circular track and arc matching HeroUI v3's full-diameter
//! `36`-unit viewBox (`Sm` `20` / `Md` `28` / `Lg` `36` pt, `stroke = size * 4 / 36`),
//! with semantic [`Color`] roles, determinate `range_value` reporting, and
//! rotating indeterminate quarter-arcs.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::core::{Color, Size};
use crate::theme::role_color;
use rune::{El, LineCap, LoopSpec, Shape, TextStyle, el, row, text};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

const DEFAULT_STROKE_VIEWBOX: f32 = 4.0;
const INDETERMINATE_PERIOD_SECS: f64 = 0.75;
const RING_SEGMENTS: usize = 64;

fn ring_points(center: [f32; 2], radius: f32, fraction: f32, closed: bool) -> Vec<[f32; 2]> {
    let steps = if closed {
        RING_SEGMENTS
    } else {
        (fraction * RING_SEGMENTS as f32)
            .ceil()
            .clamp(1.0, RING_SEGMENTS as f32) as usize
    };
    let sweep = if closed { TAU } else { fraction * TAU };
    let count = if closed { steps } else { steps + 1 };
    let mut pts = Vec::with_capacity(count);
    for i in 0..count {
        let angle = -FRAC_PI_2 + sweep * (i as f32 / steps as f32);
        let (sin, cos) = angle.sin_cos();
        pts.push([center[0] + radius * cos, center[1] + radius * sin]);
    }
    pts
}

fn progress_ring_shape(
    size: f32,
    thickness: f32,
    fraction: f32,
    color: rune::Color,
    track_color: rune::Color,
) -> Shape {
    let outer = size * 0.5;
    let stroke = thickness.max(0.0).min(outer);
    if size <= 0.0 || stroke <= 0.0 {
        return Shape::new();
    }
    let radius = outer - stroke * 0.5;
    if radius <= 0.0 {
        return Shape::new();
    }
    let center = [outer, outer];
    let mut shape = Shape::with_capacity(2);
    if track_color.a > 0.0 {
        shape = shape.stroke_with(
            ring_points(center, radius, 1.0, true),
            true,
            stroke,
            LineCap::Round,
            track_color,
        );
    }
    let v = fraction.clamp(0.0, 1.0);
    if v > 0.0 && color.a > 0.0 {
        let closed = v >= 1.0;
        shape = shape.stroke_with(
            ring_points(center, radius, v, closed),
            closed,
            stroke,
            LineCap::Round,
            color,
        );
    }
    shape
}

/// HeroUI v3 circular progress indicator (`role="progressbar"`).
pub struct ProgressCircle {
    key: Option<String>,
    value: f32,
    min_value: f32,
    max_value: f32,
    color: Color,
    track_color: Option<rune::Color>,
    size: Size,
    size_px: Option<f32>,
    stroke_width: f32,
    is_indeterminate: bool,
    essential: bool,
    label: Option<String>,
    show_label: bool,
    show_value: bool,
    value_text: Option<String>,
}

impl ProgressCircle {
    /// Creates a medium accent determinate progress circle (`0..=100`, value `0`).
    pub fn new() -> Self {
        Self {
            key: None,
            value: 0.0,
            min_value: 0.0,
            max_value: 100.0,
            color: Color::Accent,
            track_color: None,
            size: Size::Md,
            size_px: None,
            stroke_width: DEFAULT_STROKE_VIEWBOX,
            is_indeterminate: false,
            essential: false,
            label: None,
            show_label: false,
            show_value: false,
            value_text: None,
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the current progress value (clamped to `min_value..=max_value`).
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// Sets the minimum bound (defaults to `0.0`).
    pub fn min_value(mut self, min: f32) -> Self {
        self.min_value = min;
        self
    }

    /// Sets the maximum bound (defaults to `100.0`).
    pub fn max_value(mut self, max: f32) -> Self {
        self.max_value = max;
        self
    }

    /// Sets the semantic [`Color`] role (`Accent` by default).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Overrides the background track ring color (defaults to `theme.colors.default.color`).
    pub fn track_color(mut self, color: rune::Color) -> Self {
        self.track_color = Some(color);
        self
    }

    /// Sets the diameter preset (`Sm` `20`, `Md` `28`, `Lg` `36` pt).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self.size_px = None;
        self
    }

    /// Overrides the outer diameter in logical points.
    pub fn size_px(mut self, px: f32) -> Self {
        self.size_px = Some(if px.is_finite() && px > 0.0 { px } else { 28.0 });
        self
    }

    /// Sets the ring stroke width in the `36`-unit viewBox (values outside `(0, 18]`
    /// fall back to `4.0`).
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = if width.is_finite() && width > 0.0 && width <= 18.0 {
            width
        } else {
            DEFAULT_STROKE_VIEWBOX
        };
        self
    }

    /// Switches to a rotating indeterminate quarter-arc.
    pub fn is_indeterminate(mut self, indeterminate: bool) -> Self {
        self.is_indeterminate = indeterminate;
        self
    }

    /// Keeps indeterminate rotation running under reduced motion when `true`.
    pub fn essential(mut self, essential: bool) -> Self {
        self.essential = essential;
        self
    }

    /// Sets the accessible name (and visible label when [`Self::show_label`] is enabled).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Displays [`Self::label`] beside the ring when `true`.
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    /// Displays the formatted percentage (or [`Self::value_text`]) beside the ring.
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Overrides `aria-valuetext` and the visible readout when [`Self::show_value`] is set.
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.value_text = nonblank(text);
        self
    }

    fn diameter(&self) -> f32 {
        self.size_px.unwrap_or(match self.size {
            Size::Sm => 20.0,
            Size::Md => 28.0,
            Size::Lg => 36.0,
        })
    }

    fn fraction(&self) -> f32 {
        let span = self.max_value - self.min_value;
        if !span.is_finite() || span <= 0.0 || !self.value.is_finite() {
            return 0.0;
        }
        ((self.value - self.min_value) / span).clamp(0.0, 1.0)
    }

    /// Builds the progress circle element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let diameter = self.diameter();
        let thickness = diameter * self.stroke_width / 36.0;
        let ink = match self.color {
            Color::Default => theme.colors.foreground,
            role => role_color(theme, role).color,
        };
        let track = self.track_color.unwrap_or(theme.colors.default.color);
        let frac = self.fraction();
        let value_display = self
            .value_text
            .clone()
            .unwrap_or_else(|| format!("{}%", (frac * 100.0).round()));
        let a11y_label = self
            .label
            .clone()
            .unwrap_or_else(|| rune::labels::label(rune::Label::Loading));

        let ring = if self.is_indeterminate {
            let spinner_arc = el()
                .size(diameter, diameter)
                .shape(progress_ring_shape(diameter, thickness, 0.25, ink, track))
                .a11y_hidden();
            el().role("progressbar")
                .label(a11y_label)
                .size(diameter, diameter)
                .looping(LoopSpec::rotation(INDETERMINATE_PERIOD_SECS).essential(self.essential))
                .child(spinner_arc)
        } else {
            let value_text = self.value_text.unwrap_or_else(|| value_display.clone());
            el().role("progressbar")
                .range_value((f64::from(frac) * 1e4).round() / 1e4, 0.0, 1.0)
                .a11y_value(value_text)
                .label(a11y_label)
                .size(diameter, diameter)
                .shape(progress_ring_shape(diameter, thickness, frac, ink, track))
        };

        let show_meta = (self.show_label && self.label.is_some())
            || (self.show_value && !self.is_indeterminate);
        if !show_meta {
            return match self.key {
                Some(key) => ring.key(key),
                None => ring,
            };
        }

        let mut wrapper = row().items_center().gap(8.0).child(ring);
        if let Some(key) = self.key {
            wrapper = wrapper.key(key);
        }
        if self.show_label
            && let Some(label) = self.label
        {
            wrapper = wrapper.child(
                text(label)
                    .font(TextStyle::new(14.0, 500.0).lh(20.0))
                    .color(theme.colors.foreground),
            );
        }
        if self.show_value && !self.is_indeterminate {
            wrapper = wrapper.child(
                text(value_display)
                    .font(TextStyle::new(14.0, 600.0).lh(20.0))
                    .color(theme.colors.foreground),
            );
        }
        wrapper
    }
}

impl Default for ProgressCircle {
    fn default() -> Self {
        Self::new()
    }
}
