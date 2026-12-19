//! HeroUI v3 `ColorArea` 2D gradient surface for picking two color channels at once.

use std::f32::consts::FRAC_PI_2;

use crate::components::common::{apply_focus_ring, disabled_opacity, hero_tokens, nonblank};
use rune::{
    BoolHandler, Color as Rgba, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase,
    StateAccess, StepHandler, Tx, ValueHandler, col, el, row,
};
use rune_headless::color_picker::{clamp_unit, pack_sv, percent_u8, snap_unit, unpack_sv};
use rune_kit::Kit;

use super::{
    ColorCallback, ColorChannel, ColorSpace, PickerColor, channel_norm, channel_page_step,
    channel_step, color_surface_edge, color_thumb, make_color_cb, make_color_cb_tx,
};

const THUMB_IDLE_PX: f32 = 16.0;
const THUMB_BORDER_PX: f32 = 3.0;
const DOT_GRID_STEP_PX: f32 = 8.0;
const FALLBACK_ROWS: usize = 16;

/// Two-dimensional gradient surface for selecting two channels simultaneously
/// (by default HSB saturation on X and brightness on Y).
///
/// Renders native Rune gradients clipped to HeroUI's `radius-2xl` corner curve,
/// keeping the outer element unclipped so the white-ringed thumb can overhang
/// edges cleanly.
pub struct ColorArea {
    key: String,
    value: PickerColor,
    color_space: ColorSpace,
    x_channel: ColorChannel,
    y_channel: ColorChannel,
    width: f32,
    height: f32,
    show_dots: bool,
    is_disabled: bool,
    label: Option<String>,
    on_change: Option<ColorCallback>,
    on_change_end: Option<ColorCallback>,
}

impl ColorArea {
    /// Creates a `224 x 224` color area keyed `key` displaying `value` in HSB
    /// saturation/brightness coordinates.
    pub fn new(key: impl Into<String>, value: PickerColor) -> Self {
        Self {
            key: nonblank(key).unwrap_or_else(|| "color-area".to_owned()),
            value,
            color_space: ColorSpace::Hsb,
            x_channel: ColorChannel::Saturation,
            y_channel: ColorChannel::Brightness,
            width: 224.0,
            height: 224.0,
            show_dots: false,
            is_disabled: false,
            label: None,
            on_change: None,
            on_change_end: None,
        }
    }

    /// Sets the working color space and selects its default `(x, y)` channel pair.
    pub fn color_space(mut self, space: ColorSpace) -> Self {
        let (x, y) = space.area_channels();
        self.color_space = space;
        self.x_channel = x;
        self.y_channel = y;
        self
    }

    /// Overrides the channel mapped along the horizontal axis (left to right).
    pub fn x_channel(mut self, channel: ColorChannel) -> Self {
        self.x_channel = channel;
        self
    }

    /// Overrides the channel mapped along the vertical axis (bottom to top).
    pub fn y_channel(mut self, channel: ColorChannel) -> Self {
        self.y_channel = channel;
        self
    }

    /// Sets the width and height of the area in logical points (at least `48`).
    pub fn size(mut self, width: f32, height: f32) -> Self {
        let clamp_dim = |v: f32, fallback: f32| if v.is_finite() { v.max(48.0) } else { fallback };
        self.width = clamp_dim(width, 224.0);
        self.height = clamp_dim(height, 224.0);
        self
    }

    /// Overlays a subtle `8` pt translucent dot grid over the surface.
    pub fn show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    /// Sets the accessible name (defaults to `"{x} and {y}"`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Disables the area, dimming it and dropping pointer and keyboard handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Called on every live drag update, keyboard step, or cancel restoration.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, PickerColor) + 'static) -> Self {
        self.on_change = Some(make_color_cb(f));
        self
    }

    /// [`Self::on_change`] with access to [`Tx`].
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, PickerColor, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(make_color_cb_tx(f));
        self
    }

    /// Installs a pre-erased [`ColorCallback`] (used by [`super::ColorPicker`]).
    pub(crate) fn on_change_cb(mut self, cb: ColorCallback) -> Self {
        self.on_change = Some(cb);
        self
    }

    /// Called once when a drag finishes (not on cancel) or a keyboard step runs.
    pub fn on_change_end<S: 'static>(mut self, f: impl Fn(&mut S, PickerColor) + 'static) -> Self {
        self.on_change_end = Some(make_color_cb(f));
        self
    }

    /// [`Self::on_change_end`] with access to [`Tx`].
    pub fn on_change_end_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, PickerColor, &mut Tx) + 'static,
    ) -> Self {
        self.on_change_end = Some(make_color_cb_tx(f));
        self
    }

    /// Builds the color area element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let radius = theme.layout.capped(theme.layout.radius_2xl());
        let (w, h) = (self.width, self.height);
        let space = self.color_space;
        let (x_ch, y_ch) = (self.x_channel, self.y_channel);
        let x_norm = channel_norm(self.value, x_ch, space);
        let y_norm = channel_norm(self.value, y_ch, space);

        let mut layers = el()
            .key("surface")
            .size(w, h)
            .absolute(0.0, 0.0)
            .clip_rounded(radius)
            .a11y_hidden();

        match (space, x_ch, y_ch) {
            (ColorSpace::Hsb, ColorChannel::Saturation, ColorChannel::Brightness) => {
                let pure = PickerColor::hsb(self.value.hue, 1.0, 1.0).to_rune_color();
                layers = layers
                    .child(
                        el().key("hue-base")
                            .size(w, h)
                            .absolute(0.0, 0.0)
                            .radius(radius)
                            .fill(pure)
                            .a11y_hidden(),
                    )
                    .child(
                        el().key("whites")
                            .size(w, h)
                            .absolute(0.0, 0.0)
                            .radius(radius)
                            .linear_gradient(
                                FRAC_PI_2,
                                [(0.0, Rgba::WHITE), (1.0, Rgba::WHITE.alpha(0.0))],
                            )
                            .a11y_hidden(),
                    )
                    .child(
                        el().key("blacks")
                            .size(w, h)
                            .absolute(0.0, 0.0)
                            .radius(radius)
                            .gradient(Rgba::BLACK.alpha(0.0), Rgba::BLACK)
                            .a11y_hidden(),
                    );
            }
            (ColorSpace::Hsl, ColorChannel::Saturation, ColorChannel::Lightness) => {
                let gray = PickerColor::hsl(self.value.hue, 0.0, 0.5).to_rune_color();
                let pure = PickerColor::hsl(self.value.hue, 1.0, 0.5).to_rune_color();
                let half_h = h * 0.5;
                layers = layers
                    .child(
                        el().key("hsl-base")
                            .size(w, h)
                            .absolute(0.0, 0.0)
                            .radius(radius)
                            .linear_gradient(FRAC_PI_2, [(0.0, gray), (1.0, pure)])
                            .a11y_hidden(),
                    )
                    .child(
                        el().key("hsl-top")
                            .size(w, half_h)
                            .absolute(0.0, 0.0)
                            .linear_gradient(
                                std::f32::consts::PI,
                                [(0.0, Rgba::WHITE), (1.0, Rgba::WHITE.alpha(0.0))],
                            )
                            .a11y_hidden(),
                    )
                    .child(
                        el().key("hsl-bottom")
                            .size(w, half_h)
                            .absolute(0.0, half_h)
                            .gradient(Rgba::BLACK.alpha(0.0), Rgba::BLACK)
                            .a11y_hidden(),
                    );
            }
            _ => {
                layers = layers.child(sampled_plane(self.value, space, x_ch, y_ch, w, h));
            }
        }

        if self.show_dots {
            layers = layers.child(dot_grid(w, h));
        }

        let thumb = color_thumb(
            "thumb",
            self.value.to_rune_color(),
            THUMB_IDLE_PX,
            THUMB_BORDER_PX,
        )
        .absolute(
            x_norm * w - THUMB_IDLE_PX * 0.5,
            (1.0 - y_norm) * h - THUMB_IDLE_PX * 0.5,
        );

        let a11y_name = self
            .label
            .unwrap_or_else(|| format!("{} and {}", x_ch.label(), y_ch.label()));
        let value_text = format!(
            "{} {}%, {} {}%",
            x_ch.label(),
            percent_u8(x_norm),
            y_ch.label(),
            percent_u8(y_norm)
        );

        let mut root = el()
            .key(self.key)
            .size(w, h)
            .radius(radius)
            .role("slider")
            .label(a11y_name)
            .range_value(f64::from(percent_u8(x_norm)), 0.0, 100.0)
            .range_step(1.0)
            .a11y_value(value_text)
            .focusable(!self.is_disabled)
            .disabled(self.is_disabled)
            .child(layers)
            .child(
                el().key("edge")
                    .size(w, h)
                    .absolute(0.0, 0.0)
                    .radius(radius)
                    .border(1.0, color_surface_edge(theme.is_dark()))
                    .a11y_hidden(),
            )
            .child(thumb);

        if self.is_disabled {
            return disabled_opacity(k, root, true);
        }

        root = apply_focus_ring(k, root, radius, false);
        let has_cb = self.on_change.is_some() || self.on_change_end.is_some();
        if has_cb {
            let base = self.value;
            let on_change = self.on_change.clone();
            let on_end = self.on_change_end.clone();
            root = root.on_drag_handler(DragHandler::from_erased(
                move |mut s: StateAccess<'_>, drag: &mut Drag, tx: &mut Tx| match drag.phase {
                    Phase::Down => {
                        drag.data = pack_sv(x_norm, y_norm);
                        let nx = if drag.w > 0.0 {
                            clamp_unit(drag.x / drag.w)
                        } else {
                            x_norm
                        };
                        let ny = if drag.h > 0.0 {
                            1.0 - clamp_unit(drag.y / drag.h)
                        } else {
                            y_norm
                        };
                        let next = apply_norms(base, space, x_ch, y_ch, nx, ny);
                        if let Some(cb) = &on_change {
                            cb(s.reborrow(), next, tx);
                        }
                    }
                    Phase::Move => {
                        tx.instant();
                        let nx = if drag.w > 0.0 {
                            clamp_unit(drag.x / drag.w)
                        } else {
                            x_norm
                        };
                        let ny = if drag.h > 0.0 {
                            1.0 - clamp_unit(drag.y / drag.h)
                        } else {
                            y_norm
                        };
                        let next = apply_norms(base, space, x_ch, y_ch, nx, ny);
                        if let Some(cb) = &on_change {
                            cb(s.reborrow(), next, tx);
                        }
                    }
                    Phase::Up if drag.cancelled() => {
                        let (sx, sy) = unpack_sv(drag.data);
                        let restored = apply_norms(base, space, x_ch, y_ch, sx, sy);
                        if let Some(cb) = &on_change {
                            cb(s.reborrow(), restored, tx);
                        }
                    }
                    Phase::Up => {
                        let nx = if drag.w > 0.0 {
                            clamp_unit(drag.x / drag.w)
                        } else {
                            x_norm
                        };
                        let ny = if drag.h > 0.0 {
                            1.0 - clamp_unit(drag.y / drag.h)
                        } else {
                            y_norm
                        };
                        let next = apply_norms(base, space, x_ch, y_ch, nx, ny);
                        if let Some(cb) = &on_change {
                            cb(s.reborrow(), next, tx);
                        }
                        if let Some(cb) = &on_end {
                            cb(s.reborrow(), next, tx);
                        }
                    }
                },
            ));

            let base_k = self.value;
            let on_change_k = self.on_change.clone();
            let on_end_k = self.on_change_end.clone();
            root = root.on_key_handler(KeyHandler::from_erased(
                move |mut s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
                    let Some(next) = step_area_key(ev, base_k, space, x_ch, y_ch) else {
                        return false;
                    };
                    if let Some(cb) = &on_change_k {
                        cb(s.reborrow(), next, tx);
                    }
                    if let Some(cb) = &on_end_k {
                        cb(s.reborrow(), next, tx);
                    }
                    true
                },
            ));

            let base_s = self.value;
            let on_change_s = self.on_change.clone();
            let on_end_s = self.on_change_end.clone();
            root = root.on_step_handler(StepHandler::from_erased(
                move |mut s: StateAccess<'_>, delta: i32, tx: &mut Tx| {
                    let step = channel_step(x_ch);
                    let cur = base_s.channel_in(x_ch, space);
                    let next = base_s.with_channel_in(x_ch, space, cur + delta as f32 * step);
                    if let Some(cb) = &on_change_s {
                        cb(s.reborrow(), next, tx);
                    }
                    if let Some(cb) = &on_end_s {
                        cb(s.reborrow(), next, tx);
                    }
                },
            ));

            let base_l = self.value;
            let on_change_l = self.on_change.clone();
            let on_end_l = self.on_change_end.clone();
            root = root.on_step_limit_handler(BoolHandler::from_erased(
                move |mut s: StateAccess<'_>, is_max: bool, tx: &mut Tx| {
                    let (min, max) = x_ch.range();
                    let next = base_l.with_channel_in(x_ch, space, if is_max { max } else { min });
                    if let Some(cb) = &on_change_l {
                        cb(s.reborrow(), next, tx);
                    }
                    if let Some(cb) = &on_end_l {
                        cb(s.reborrow(), next, tx);
                    }
                },
            ));

            let base_v = self.value;
            let on_change_v = self.on_change;
            let on_end_v = self.on_change_end;
            root = root.on_set_value_handler(ValueHandler::from_erased(
                move |mut s: StateAccess<'_>, pct: f64, tx: &mut Tx| {
                    let (min, max) = x_ch.range();
                    let t = clamp_unit(pct as f32 / 100.0);
                    let next = base_v.with_channel_in(x_ch, space, min + (max - min) * t);
                    if let Some(cb) = &on_change_v {
                        cb(s.reborrow(), next, tx);
                    }
                    if let Some(cb) = &on_end_v {
                        cb(s.reborrow(), next, tx);
                    }
                },
            ));
        }

        root
    }
}

fn apply_norms(
    base: PickerColor,
    space: ColorSpace,
    x_ch: ColorChannel,
    y_ch: ColorChannel,
    x_norm: f32,
    y_norm: f32,
) -> PickerColor {
    let (xmin, xmax) = x_ch.range();
    let (ymin, ymax) = y_ch.range();
    base.with_channel_in(x_ch, space, xmin + (xmax - xmin) * clamp_unit(x_norm))
        .with_channel_in(y_ch, space, ymin + (ymax - ymin) * clamp_unit(y_norm))
}

fn step_area_key(
    ev: &KeyEvent,
    cur: PickerColor,
    space: ColorSpace,
    x_ch: ColorChannel,
    y_ch: ColorChannel,
) -> Option<PickerColor> {
    if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt {
        return None;
    }
    let (xmin, xmax) = x_ch.range();
    let (ymin, ymax) = y_ch.range();
    let x_step = if ev.mods.shift {
        channel_page_step(x_ch)
    } else {
        channel_step(x_ch)
    };
    let y_step = if ev.mods.shift {
        channel_page_step(y_ch)
    } else {
        channel_step(y_ch)
    };
    let x_page = channel_page_step(x_ch);
    let y_page = channel_page_step(y_ch);
    let x_now = cur.channel_in(x_ch, space);
    let y_now = cur.channel_in(y_ch, space);

    let (dx, dy) = match ev.key {
        Key::Left => (-x_step, 0.0),
        Key::Right => (x_step, 0.0),
        Key::Up => (0.0, y_step),
        Key::Down => (0.0, -y_step),
        Key::PageUp => (0.0, y_page),
        Key::PageDown => (0.0, -y_page),
        Key::Home => (-x_page, 0.0),
        Key::End => (x_page, 0.0),
        _ => return None,
    };

    let nx = if xmax - xmin > 2.0 {
        (x_now + dx).clamp(xmin, xmax)
    } else {
        snap_unit(x_now + dx)
    };
    let ny = if ymax - ymin > 2.0 {
        (y_now + dy).clamp(ymin, ymax)
    } else {
        snap_unit(y_now + dy)
    };
    Some(
        cur.with_channel_in(x_ch, space, nx)
            .with_channel_in(y_ch, space, ny),
    )
}

fn sampled_plane(
    base: PickerColor,
    space: ColorSpace,
    x_ch: ColorChannel,
    y_ch: ColorChannel,
    w: f32,
    h: f32,
) -> El {
    let row_h = h / FALLBACK_ROWS as f32;
    let mut stack = col().size(w, h).absolute(0.0, 0.0).a11y_hidden();
    for i in 0..FALLBACK_ROWS {
        let y_norm = 1.0 - (i as f32 + 0.5) / FALLBACK_ROWS as f32;
        let stops: [(f32, Rgba); 5] = std::array::from_fn(|j| {
            let x_norm = j as f32 / 4.0;
            (
                x_norm,
                apply_norms(base, space, x_ch, y_ch, x_norm, y_norm).to_rune_color(),
            )
        });
        stack = stack.child(el().w(w).h(row_h).linear_gradient(FRAC_PI_2, stops));
    }
    stack
}

fn dot_grid(w: f32, h: f32) -> El {
    let cols = (w / DOT_GRID_STEP_PX).floor().max(1.0) as usize;
    let rows = (h / DOT_GRID_STEP_PX).floor().max(1.0) as usize;
    let dot_color = Rgba::WHITE.alpha(0.2);
    let mut grid = col().size(w, h).absolute(0.0, 0.0).a11y_hidden();
    for _ in 0..rows {
        let mut line = row().w(w).h(DOT_GRID_STEP_PX);
        for _ in 0..cols {
            line = line.child(
                row()
                    .size(DOT_GRID_STEP_PX, DOT_GRID_STEP_PX)
                    .center()
                    .child(el().size(2.0, 2.0).radius(1.0).fill(dot_color)),
            );
        }
        grid = grid.child(line);
    }
    grid
}
