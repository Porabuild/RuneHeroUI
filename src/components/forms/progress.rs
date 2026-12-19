//! HeroUI v3 `ProgressBar` (wrapping `rune_kit::Progress` / `ProgressCircle`)
//! and semantic `Meter` (`role="meter"` with range and threshold colors).

use crate::core::{Color, NumberFormat, Size};
use rune::{El, col, el, row, spacer, text};
use rune_kit::Kit;

use crate::components::common::{control_font, hero_tokens, nonblank};
use crate::components::forms::active_role_fill;

fn bar_height(size: Size) -> f32 {
    match size {
        Size::Sm => 4.0,
        Size::Md => 8.0,
        Size::Lg => 12.0,
    }
}

fn circle_diameter(size: Size) -> f32 {
    match size {
        Size::Sm => 20.0,
        Size::Md => 32.0,
        Size::Lg => 44.0,
    }
}

fn normalize_fraction(value: f32, min: f32, max: f32) -> (f32, f32) {
    let lo = min.min(max);
    let hi = min.max(max);
    let clamped = if value.is_nan() {
        lo
    } else {
        value.clamp(lo, hi)
    };
    let span = hi - lo;
    let frac = if span <= f32::EPSILON {
        0.0
    } else {
        ((clamped - lo) / span).clamp(0.0, 1.0)
    };
    (clamped, frac)
}

fn format_readout(
    explicit: Option<&str>,
    format: Option<&NumberFormat>,
    clamped: f32,
    frac: f32,
) -> String {
    if let Some(label) = explicit {
        return label.to_owned();
    }
    if let Some(fmt) = format {
        return fmt.format(f64::from(clamped));
    }
    format!("{}%", (frac * 100.0).round())
}

/// A HeroUI v3 progress bar wrapping [`rune_kit::Progress`] (or
/// [`rune_kit::ProgressCircle`] when [`Self::circle`] is enabled).
pub struct ProgressBar {
    key: Option<String>,
    value: f32,
    min_value: f32,
    max_value: f32,
    is_indeterminate: bool,
    circle: bool,
    circle_size: Option<f32>,
    label: Option<String>,
    value_label: Option<String>,
    show_value_label: bool,
    format: Option<NumberFormat>,
    color: Color,
    size: Size,
    essential: bool,
}

impl ProgressBar {
    /// Creates a determinate progress bar with `value` in `0.0..=100.0`.
    pub fn new(value: f32) -> Self {
        Self {
            key: None,
            value,
            min_value: 0.0,
            max_value: 100.0,
            is_indeterminate: false,
            circle: false,
            circle_size: None,
            label: None,
            value_label: None,
            show_value_label: false,
            format: None,
            color: Color::Accent,
            size: Size::Md,
            essential: false,
        }
    }

    /// Creates an indeterminate progress bar.
    pub fn indeterminate() -> Self {
        Self::new(0.0).is_indeterminate(true)
    }

    /// Sets an explicit element key on the progress root (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the current numeric value.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// Sets the lower bound of the range (default `0.0`).
    pub fn min_value(mut self, min: f32) -> Self {
        self.min_value = min;
        self
    }

    /// Sets the upper bound of the range (default `100.0`).
    pub fn max_value(mut self, max: f32) -> Self {
        self.max_value = max;
        self
    }

    /// Sets whether the bar displays an indeterminate looping animation.
    pub fn is_indeterminate(mut self, indeterminate: bool) -> Self {
        self.is_indeterminate = indeterminate;
        self
    }

    /// Renders using [`rune_kit::ProgressCircle`] instead of a linear bar.
    pub fn circle(mut self, on: bool) -> Self {
        self.circle = on;
        self
    }

    /// Overrides the diameter in logical points when [`Self::circle`] is active.
    pub fn circle_size(mut self, diameter: f32) -> Self {
        self.circle = true;
        self.circle_size = Some(diameter);
        self
    }

    /// Sets the visible and accessible label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Overrides the formatted value readout and `aria-valuetext`.
    pub fn value_label(mut self, text: impl Into<String>) -> Self {
        self.value_label = nonblank(text);
        self.show_value_label = true;
        self
    }

    /// Controls whether the value readout is drawn next to the label.
    pub fn show_value_label(mut self, show: bool) -> Self {
        self.show_value_label = show;
        self
    }

    /// Formats the numeric value using a HeroUI [`NumberFormat`] when no explicit
    /// [`Self::value_label`] is supplied.
    pub fn format_options(mut self, format: NumberFormat) -> Self {
        self.format = Some(format);
        self
    }

    /// Sets the indicator fill color role (default [`Color::Accent`]).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Keeps indeterminate motion active even when reduced motion is enabled.
    pub fn essential(mut self, on: bool) -> Self {
        self.essential = on;
        self
    }

    /// Builds the progress indicator element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let lo = self.min_value.min(self.max_value);
        let hi = self.min_value.max(self.max_value);
        let (clamped, frac) = normalize_fraction(self.value, lo, hi);
        let fill = active_role_fill(theme, self.color);
        let track = theme.colors.default.color;
        let height = bar_height(self.size);

        let readout = if self.is_indeterminate {
            self.value_label.clone()
        } else {
            Some(format_readout(
                self.value_label.as_deref(),
                self.format.as_ref(),
                clamped,
                frac,
            ))
        };

        let mut out = if self.circle {
            let diameter = self
                .circle_size
                .unwrap_or_else(|| circle_diameter(self.size));
            let mut ring = rune_kit::ProgressCircle::new(frac)
                .size(diameter)
                .thickness((diameter / 8.0).max(2.0))
                .color(fill)
                .track_color(track);
            if let Some(label) = self.label {
                ring = ring.label(label);
            }
            if let Some(vt) = readout {
                ring = ring.value_text(vt);
            }
            ring.build(k)
        } else if self.is_indeterminate {
            let label_font = rune::TextStyle {
                weight: 500.0,
                line_height: 16.0,
                ..control_font(k, self.size)
            };
            let mut root = col().role("progressbar").w_full().gap(4.0);
            if let Some(label) = &self.label {
                root = root.label(label.clone());
                let mut header = row()
                    .key("header")
                    .w_full()
                    .gap(8.0)
                    .center_y()
                    .a11y_hidden();
                header = header.child(
                    text(label.clone())
                        .key("label")
                        .font(label_font)
                        .color(theme.colors.foreground),
                );
                header = header.child(spacer());
                if self.show_value_label
                    && let Some(vt) = &readout
                {
                    header = header.child(
                        text(vt.clone())
                            .key("value")
                            .font(rune::TextStyle {
                                weight: 600.0,
                                line_height: 16.0,
                                ..control_font(k, self.size)
                            })
                            .color(theme.colors.foreground),
                    );
                }
                root = root.child(header);
            }
            if let Some(vt) = readout {
                root = root.a11y_value(vt);
            }
            // Start at `[0.0, 0.0]` so the pill segment is always clearly visible at t=0
            // (unlike `rune_kit::Progress`'s `[-1.0, 0.0]` off-screen start).
            let segment = el()
                .key("fill")
                .h_full()
                .w_frac(0.35)
                .radius(999.0)
                .fill(fill)
                .looping(
                    rune::LoopSpec::slide(1.4, [0.0, 0.0], [1.86, 0.0]).essential(self.essential),
                );
            let track_el = row()
                .key("track")
                .w_full()
                .h(height)
                .radius(999.0)
                .fill(track)
                .clip_rounded(999.0)
                .a11y_hidden()
                .child(segment);
            root.child(track_el)
        } else {
            let mut root = col().role("progressbar").w_full().gap(4.0);
            if let Some(label) = &self.label {
                root = root.label(label.clone());
            }
            if let Some(vt) = &readout {
                root = root.a11y_value(vt.clone());
            }
            if self.label.is_some() || self.show_value_label {
                let mut header = row()
                    .key("header")
                    .w_full()
                    .gap(8.0)
                    .center_y()
                    .a11y_hidden();
                if let Some(label) = self.label {
                    header = header.child(
                        text(label)
                            .key("label")
                            .font(rune::TextStyle {
                                weight: 500.0,
                                line_height: 16.0,
                                ..control_font(k, self.size)
                            })
                            .color(theme.colors.foreground),
                    );
                }
                header = header.child(spacer());
                if self.show_value_label
                    && let Some(vt) = readout
                {
                    header = header.child(
                        text(vt)
                            .key("value")
                            .font(rune::TextStyle {
                                weight: 600.0,
                                line_height: 16.0,
                                ..control_font(k, self.size)
                            })
                            .color(theme.colors.foreground),
                    );
                }
                root = root.child(header);
            }
            let track_el = row()
                .key("track")
                .w_full()
                .h(height)
                .radius(999.0)
                .fill(track)
                .clip_rounded(999.0)
                .a11y_hidden()
                .child(
                    el().key("fill")
                        .h_full()
                        .w_frac(frac)
                        .radius(999.0)
                        .fill(fill),
                );
            root.child(track_el)
        };

        if !self.is_indeterminate {
            out = out.range_value(f64::from(clamped), f64::from(lo), f64::from(hi));
        }
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

/// A semantic measurement meter (`role="meter"`) reporting a static value inside
/// a known range with optional automatic threshold coloring.
pub struct Meter {
    key: Option<String>,
    value: f32,
    min_value: f32,
    max_value: f32,
    label: Option<String>,
    value_label: Option<String>,
    show_value_label: bool,
    format: Option<NumberFormat>,
    color: Option<Color>,
    warning_threshold: f32,
    danger_threshold: f32,
    size: Size,
}

impl Meter {
    /// Creates a meter displaying `value` in `0.0..=100.0`.
    pub fn new(value: f32) -> Self {
        Self {
            key: None,
            value,
            min_value: 0.0,
            max_value: 100.0,
            label: None,
            value_label: None,
            show_value_label: false,
            format: None,
            color: None,
            warning_threshold: 0.6,
            danger_threshold: 0.85,
            size: Size::Md,
        }
    }

    /// Sets an explicit element key on the meter root (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the measured value.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// Sets the lower bound of the measurement range (default `0.0`).
    pub fn min_value(mut self, min: f32) -> Self {
        self.min_value = min;
        self
    }

    /// Sets the upper bound of the measurement range (default `100.0`).
    pub fn max_value(mut self, max: f32) -> Self {
        self.max_value = max;
        self
    }

    /// Sets the visible and accessible label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Overrides the formatted value readout and `aria-valuetext`.
    pub fn value_label(mut self, text: impl Into<String>) -> Self {
        self.value_label = nonblank(text);
        self.show_value_label = true;
        self
    }

    /// Controls whether the readout label is displayed beside the label.
    pub fn show_value_label(mut self, show: bool) -> Self {
        self.show_value_label = show;
        self
    }

    /// Formats the numeric value using a HeroUI [`NumberFormat`] when no explicit
    /// [`Self::value_label`] is supplied.
    pub fn format_options(mut self, format: NumberFormat) -> Self {
        self.format = Some(format);
        self
    }

    /// Explicitly overrides automatic threshold coloring with a semantic [`Color`].
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Configures normalized fraction thresholds `(warning_at, danger_at)` in
    /// `0.0..=1.0` used when [`Self::color`] is unset (defaults to `(0.6, 0.85)`).
    pub fn thresholds(mut self, warning_at: f32, danger_at: f32) -> Self {
        let warn = warning_at.clamp(0.0, 1.0);
        let danger = danger_at.clamp(warn, 1.0);
        self.warning_threshold = warn;
        self.danger_threshold = danger;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    fn resolved_color(&self, frac: f32) -> Color {
        if let Some(color) = self.color {
            return color;
        }
        if frac >= self.danger_threshold {
            Color::Danger
        } else if frac >= self.warning_threshold {
            Color::Warning
        } else {
            Color::Success
        }
    }

    /// Builds the semantic meter element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let lo = self.min_value.min(self.max_value);
        let hi = self.min_value.max(self.max_value);
        let (clamped, frac) = normalize_fraction(self.value, lo, hi);
        let fill = active_role_fill(theme, self.resolved_color(frac));
        let readout = format_readout(
            self.value_label.as_deref(),
            self.format.as_ref(),
            clamped,
            frac,
        );
        let height = bar_height(self.size);

        let mut root = col()
            .role("meter")
            .w_full()
            .gap(4.0)
            .range_value(f64::from(clamped), f64::from(lo), f64::from(hi))
            .a11y_value(readout.clone());
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if let Some(label) = &self.label {
            root = root.label(label.clone());
        }

        if self.label.is_some() || self.show_value_label {
            let mut header = row()
                .key("header")
                .w_full()
                .gap(8.0)
                .center_y()
                .a11y_hidden();
            if let Some(label) = self.label {
                header = header.child(
                    text(label)
                        .key("label")
                        .font(rune::TextStyle {
                            weight: 500.0,
                            line_height: 16.0,
                            ..control_font(k, self.size)
                        })
                        .color(theme.colors.foreground),
                );
            }
            header = header.child(spacer());
            if self.show_value_label {
                header = header.child(
                    text(readout)
                        .key("value")
                        .font(rune::TextStyle {
                            weight: 600.0,
                            line_height: 16.0,
                            ..control_font(k, self.size)
                        })
                        .color(theme.colors.foreground),
                );
            }
            root = root.child(header);
        }

        let track = row()
            .key("track")
            .w_full()
            .h(height)
            .radius(999.0)
            .fill(theme.colors.default.color)
            .clip_rounded(999.0)
            .a11y_hidden()
            .child(
                el().key("fill")
                    .h_full()
                    .w_frac(frac)
                    .radius(999.0)
                    .fill(fill),
            );
        root.child(track)
    }
}
