//! HeroUI v3 `Slider` built on `rune_headless::Slider` with HeroUI thick
//! rounded pill track, capsule pill thumb, `Color`, `Size`, medium foreground
//! label/readout, and disabled-safe change callbacks.

use std::ops::RangeInclusive;

use crate::core::{Color, Size, mix_oklab};
use crate::theme::white;
use rune::{El, GridTrack, TextStyle, Tx, col, el, row, spacer, text};
use rune_kit::{Kit, State};

use crate::components::common::{
    apply_focus_ring, control_font, disabled_opacity, hero_tokens, nonblank, scoped_key,
};
use crate::components::forms::active_role_fill;

fn slider_dimensions(size: Size) -> (f32, f32, f32, f32) {
    // (hit_height, knob_width, knob_height, track_height) — matches HeroGPUI `slider/motion.rs:28`.
    match size {
        Size::Sm => (20.0, 20.0, 14.0, 14.0),
        Size::Md => (20.0, 24.0, 16.0, 16.0),
        Size::Lg => (24.0, 28.0, 18.0, 18.0),
    }
}

/// A range slider built on [`rune_headless::Slider`] with HeroUI v3 thick
/// rounded pill track geometry, capsule pill thumb, semantic colors, size
/// scale, optional visible label, and live output readout.
pub struct Slider {
    key: String,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    label: Option<String>,
    hide_label: bool,
    value_label: Option<String>,
    show_output: bool,
    color: Color,
    size: Size,
    width: Option<f32>,
    fill: bool,
    state: State,
    inner: rune_headless::Slider,
}

impl Slider {
    /// Creates a slider keyed `key` displaying numeric `value`.
    ///
    /// Defaults to range `0.0..=100.0`, continuous stepping (`step = 0.0`),
    /// [`Color::Accent`], and [`Size::Md`].
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        let key = nonblank(key).unwrap_or_else(|| "slider".to_owned());
        Self {
            inner: rune_headless::Slider::new(key.clone(), value).range(0.0..=100.0),
            key,
            value,
            min: 0.0,
            max: 100.0,
            step: 0.0,
            label: None,
            hide_label: false,
            value_label: None,
            show_output: false,
            color: Color::Accent,
            size: Size::Md,
            width: None,
            fill: true,
            state: State::Rest,
        }
    }

    /// Sets the inclusive minimum value (default `0.0`).
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// Sets the inclusive maximum value (default `100.0`).
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// Sets both inclusive minimum and maximum values.
    pub fn range(mut self, range: RangeInclusive<f32>) -> Self {
        self.min = *range.start();
        self.max = *range.end();
        self
    }

    /// Sets the quantization step increment (`<= 0.0` drags continuously).
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Sets the visible and accessible label for the slider.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Keeps [`Self::label`] for accessibility while hiding the visible label text.
    pub fn hide_label(mut self) -> Self {
        self.hide_label = true;
        self
    }

    /// Sets an explicit formatted readout string (also exposed as `aria-valuetext`).
    pub fn value_label(mut self, text: impl Into<String>) -> Self {
        self.value_label = nonblank(text);
        self.show_output = true;
        self
    }

    /// Formats the current numeric value for display and `aria-valuetext`.
    pub fn format_value(mut self, f: impl FnOnce(f32) -> String) -> Self {
        self.value_label = Some(f(self.value));
        self.show_output = true;
        self
    }

    /// Shows or hides the numeric output readout beside the label.
    pub fn show_output(mut self, show: bool) -> Self {
        self.show_output = show;
        self
    }

    /// Sets the active fill color role (default [`Color::Accent`]).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets an explicit track width in logical points instead of filling the parent.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self.fill = false;
        self
    }

    /// Forces a visual state (`State::Rest` uses live interaction).
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Disables the slider, dimming it and dropping all input handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        if disabled {
            self.state = State::Disabled;
        } else if self.state == State::Disabled {
            self.state = State::Rest;
        }
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Called whenever the slider value changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.inner = self
            .inner
            .on_change(move |s: &mut S, val: f32, _done: bool| f(s, val));
        self
    }

    /// Called whenever the slider value changes, including the `done` commit flag.
    pub fn on_change_commit<S: 'static>(mut self, f: impl Fn(&mut S, f32, bool) + 'static) -> Self {
        self.inner = self.inner.on_change(f);
        self
    }

    /// [`Self::on_change_commit`] with access to [`Tx`].
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, f32, bool, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_change_tx(f);
        self
    }

    /// Builds the slider element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.state == State::Disabled;
        let fill_color = active_role_fill(theme, self.color);
        let track_color = mix_oklab(theme.colors.default.color, theme.colors.foreground, 0.06);
        let (hit_h, knob_w, knob_h, track_h) = slider_dimensions(self.size);

        let formatted = self.value_label.clone().unwrap_or_else(|| {
            if self.step >= 1.0 {
                format!("{:.0}", self.value)
            } else {
                format!("{:.1}", self.value)
            }
        });

        let mut h = self
            .inner
            .range(self.min..=self.max)
            .step(self.step)
            .knob_size(knob_w)
            .disabled(disabled);
        let spec = h.spec();
        let frac = spec.frac(spec.value);
        // Scale fractional shares above 1.0 so CSS Grid always distributes 100%
        // of the travel width even under f32 rounding of `frac + (1.0 - frac)`.
        let lead_share = frac * 2.0;
        let trail_share = (1.0 - frac).max(0.0) * 2.0;
        let track_y = (hit_h - track_h) * 0.5;

        let track = el()
            .key("track")
            .grid_place(0, 3, 0, 1)
            .h(track_h)
            .mt(track_y)
            .radius(track_h * 0.5)
            .fill(track_color)
            .a11y_hidden();

        let fill = el()
            .key("fill")
            .grid_place(0, 2, 0, 1)
            .h(track_h)
            .mt(track_y)
            .mr(knob_w * 0.5)
            .radius(track_h * 0.5)
            .fill(fill_color)
            .a11y_hidden();

        let knob_fill = if theme.is_dark() && self.color == Color::Default {
            theme.colors.background
        } else {
            white()
        };
        let (eff_kw, eff_kh, knob_border) = match self.state {
            State::Hover => (
                (knob_w * 1.06).round(),
                (knob_h * 1.06).round(),
                mix_oklab(fill_color, white(), 0.14),
            ),
            State::Pressed => (
                (knob_w * 0.95).round(),
                (knob_h * 0.95).round(),
                mix_oklab(fill_color, rune::Color::BLACK, 0.24),
            ),
            _ => (knob_w, knob_h, fill_color),
        };
        let eff_knob_y = (hit_h - eff_kh) * 0.5;
        let mut knob = el()
            .key("knob")
            .grid_place(1, 1, 0, 1)
            .size(eff_kw, eff_kh)
            .mt(eff_knob_y)
            .radius(eff_kh * 0.5)
            .fill(knob_fill)
            .border_layout()
            .border(2.0, knob_border)
            .a11y_hidden();
        if !k.elevation.knob.is_empty() {
            knob = k.elevate(knob, &k.elevation.knob);
        }
        if self.state == State::Rest && !disabled {
            knob = knob
                .hover_scale(1.06)
                .press_scale(0.95)
                .press_scale_snap_reduced_motion(true);
        }
        knob = apply_focus_ring(k, knob, eff_kh * 0.5, self.state == State::Focus);

        let mut visual = el()
            .min_w(knob_w)
            .h(hit_h)
            .grid_columns(&[
                GridTrack::new(0.0, lead_share),
                GridTrack::fixed(knob_w),
                GridTrack::new(0.0, trail_share),
            ])
            .motion(k.motion.control)
            .child(track)
            .child(fill)
            .child(knob);
        visual = match self.width {
            Some(w) => visual.w(if w.is_finite() { w.max(knob_w) } else { 180.0 }),
            None if self.fill => visual.w_full().shrink(),
            None => visual.w(180.0),
        };
        visual = disabled_opacity(k, visual, disabled);

        if let Some(label) = &self.label {
            h = h.label(label.clone());
        }
        if self.show_output || self.value_label.is_some() {
            h = h.value_text(formatted.clone());
        }
        let mut control = h.content(visual).build();
        if !disabled {
            control = control.cursor(theme.layout.cursor_interactive);
        }

        let show_label = self.label.is_some() && !self.hide_label;
        if !show_label && !self.show_output {
            return control;
        }

        let header_ink = if disabled {
            theme.colors.muted
        } else {
            theme.colors.foreground
        };
        let label_font = TextStyle {
            weight: 500.0,
            ..control_font(k, self.size)
        };
        let output_font = TextStyle {
            weight: 600.0,
            ..control_font(k, self.size)
        };

        let mut header = row()
            .key(scoped_key(&self.key, "header"))
            .w_full()
            .gap(8.0)
            .center_y()
            .a11y_hidden();
        if show_label && let Some(label) = &self.label {
            header = header.child(
                text(label.clone())
                    .key("label")
                    .font(label_font)
                    .color(header_ink),
            );
        }
        header = header.child(spacer());
        if self.show_output {
            header = header.child(
                text(formatted)
                    .key("output")
                    .font(output_font)
                    .color(header_ink),
            );
        }

        col()
            .key(scoped_key(&self.key, "field"))
            .w_full()
            .gap(4.0)
            .child(header)
            .child(control)
    }
}
