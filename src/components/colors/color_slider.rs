//! HeroUI v3 `ColorSlider` for adjusting a single [`ColorChannel`] along a
//! rounded multi-stop gradient track.

use std::f32::consts::FRAC_PI_2;

use crate::components::common::{apply_focus_ring, disabled_opacity, hero_tokens, nonblank};
use crate::core::Orientation;
use rune::{
    BoolHandler, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase, StateAccess, StepHandler,
    TextStyle, Tx, ValueHandler, col, el, row, text,
};
use rune_headless::color_picker::{clamp_unit, snap_unit};
use rune_kit::Kit;

use super::{
    ColorCallback, ColorChannel, ColorSpace, PickerColor, channel_norm, channel_page_step,
    channel_step, color_thumb, color_track_shadow, format_channel_value, hue_gradient_stops,
    make_color_cb, make_color_cb_tx, transparency_checker,
};

const TRACK_THICKNESS_PX: f32 = 20.0;
const TRACK_RADIUS_PX: f32 = 10.0;
const THUMB_SIZE_PX: f32 = 16.0;
const THUMB_BORDER_PX: f32 = 3.0;

/// Single-channel slider displaying a rounded gradient track (with an alpha
/// checkerboard under [`ColorChannel::Alpha`]), optional label + formatted
/// readout, pointer drag with cancel restoration, and keyboard stepping.
pub struct ColorSlider {
    key: String,
    value: PickerColor,
    channel: ColorChannel,
    color_space: ColorSpace,
    orientation: Orientation,
    length: f32,
    show_label: bool,
    label: Option<String>,
    is_disabled: bool,
    on_change: Option<ColorCallback>,
    on_change_end: Option<ColorCallback>,
}

impl ColorSlider {
    /// Creates a `240` pt horizontal slider keyed `key` editing `channel` of `value`.
    pub fn new(key: impl Into<String>, value: PickerColor, channel: ColorChannel) -> Self {
        Self {
            key: nonblank(key).unwrap_or_else(|| "color-slider".to_owned()),
            value,
            channel,
            color_space: ColorSpace::Hsb,
            orientation: Orientation::Horizontal,
            length: 240.0,
            show_label: true,
            label: None,
            is_disabled: false,
            on_change: None,
            on_change_end: None,
        }
    }

    /// Sets the working color space (distinguishes HSB vs HSL saturation).
    pub fn color_space(mut self, space: ColorSpace) -> Self {
        self.color_space = space;
        self
    }

    /// Sets horizontal or vertical orientation (vertical runs bottom-to-top).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the track length along its active axis in logical points (at least `48`).
    pub fn length(mut self, length: f32) -> Self {
        if length.is_finite() {
            self.length = length.max(48.0);
        }
        self
    }

    /// Shows or hides the label and formatted channel readout row above the track.
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    /// Overrides the visible and accessible channel name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Disables the slider, dimming it and dropping pointer and keyboard handlers.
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

    /// Builds the color slider element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let vertical = !self.orientation.is_horizontal();
        let (track_w, track_h) = if vertical {
            (TRACK_THICKNESS_PX, self.length)
        } else {
            (self.length, TRACK_THICKNESS_PX)
        };
        let (min, max) = self.channel.range();
        let norm = channel_norm(self.value, self.channel, self.color_space);
        let raw = self.value.channel_in(self.channel, self.color_space);
        let inset = (TRACK_RADIUS_PX / self.length.max(1.0)).clamp(0.0, 0.45);
        let angle = if vertical { 0.0 } else { FRAC_PI_2 };

        let display_color = match self.channel {
            ColorChannel::Hue => PickerColor::hsb(self.value.hue, 1.0, 1.0),
            ColorChannel::Alpha => self.value,
            _ => self.value.with_alpha(1.0),
        };

        let mut layers = el()
            .key("track-layers")
            .size(track_w, track_h)
            .absolute(0.0, 0.0)
            .clip_rounded(TRACK_RADIUS_PX)
            .a11y_hidden();

        if self.channel == ColorChannel::Alpha {
            layers = layers.child(
                transparency_checker(track_w, track_h, 10.0, TRACK_RADIUS_PX).absolute(0.0, 0.0),
            );
        }

        let ramp = match self.channel {
            ColorChannel::Hue => el()
                .key("ramp")
                .size(track_w, track_h)
                .absolute(0.0, 0.0)
                .radius(TRACK_RADIUS_PX)
                .linear_gradient(angle, hue_gradient_stops())
                .a11y_hidden(),
            ColorChannel::Lightness => {
                let start = display_color
                    .with_channel_in(ColorChannel::Lightness, self.color_space, min)
                    .to_rune_color();
                let mid = display_color
                    .with_channel_in(ColorChannel::Lightness, self.color_space, (min + max) * 0.5)
                    .to_rune_color();
                let end = display_color
                    .with_channel_in(ColorChannel::Lightness, self.color_space, max)
                    .to_rune_color();
                el().key("ramp")
                    .size(track_w, track_h)
                    .absolute(0.0, 0.0)
                    .radius(TRACK_RADIUS_PX)
                    .linear_gradient(
                        angle,
                        [
                            (0.0, start),
                            (inset, start),
                            (0.5, mid),
                            (1.0 - inset, end),
                            (1.0, end),
                        ],
                    )
                    .a11y_hidden()
            }
            ch => {
                let start = display_color
                    .with_channel_in(ch, self.color_space, min)
                    .to_rune_color();
                let end = display_color
                    .with_channel_in(ch, self.color_space, max)
                    .to_rune_color();
                el().key("ramp")
                    .size(track_w, track_h)
                    .absolute(0.0, 0.0)
                    .radius(TRACK_RADIUS_PX)
                    .linear_gradient(
                        angle,
                        [(0.0, start), (inset, start), (1.0 - inset, end), (1.0, end)],
                    )
                    .a11y_hidden()
            }
        };
        layers = layers.child(ramp);

        let travel = (self.length - TRACK_RADIUS_PX * 2.0).max(0.0);
        let thumb_offset = TRACK_RADIUS_PX + travel * if vertical { 1.0 - norm } else { norm }
            - THUMB_SIZE_PX * 0.5;
        let thumb_fill = if self.is_disabled {
            theme.colors.default.color
        } else {
            self.value.with_alpha(1.0).to_rune_color()
        };
        let (thumb_x, thumb_y) = if vertical {
            (2.0, thumb_offset)
        } else {
            (thumb_offset, 2.0)
        };
        let thumb = color_thumb("thumb", thumb_fill, THUMB_SIZE_PX, THUMB_BORDER_PX)
            .absolute(thumb_x, thumb_y);

        let channel_name = self
            .label
            .unwrap_or_else(|| self.channel.label().to_owned());
        let formatted = format_channel_value(self.value, self.channel, self.color_space);
        let step = channel_step(self.channel);
        let rune_orient = match self.orientation {
            Orientation::Horizontal => rune::Orientation::Horizontal,
            Orientation::Vertical => rune::Orientation::Vertical,
        };

        let mut track = el()
            .key(if self.show_label {
                "track".to_owned()
            } else {
                self.key.clone()
            })
            .size(track_w, track_h)
            .radius(TRACK_RADIUS_PX)
            .box_shadow(color_track_shadow(theme.is_dark()))
            .role("slider")
            .label(channel_name.clone())
            .orientation(rune_orient)
            .range_value(f64::from(raw), f64::from(min), f64::from(max))
            .range_step(f64::from(step))
            .a11y_value(formatted.clone())
            .focusable(!self.is_disabled)
            .disabled(self.is_disabled)
            .child(layers)
            .child(thumb);

        if !self.is_disabled {
            track = apply_focus_ring(k, track, TRACK_RADIUS_PX, false);
            if self.on_change.is_some() || self.on_change_end.is_some() {
                let base = self.value;
                let ch = self.channel;
                let space = self.color_space;
                let on_change = self.on_change.clone();
                let on_end = self.on_change_end.clone();
                track = track.on_drag_handler(DragHandler::from_erased(
                    move |mut s: StateAccess<'_>, drag: &mut Drag, tx: &mut Tx| {
                        let pick = |d: &Drag| -> f32 {
                            let frac = if vertical {
                                if d.h > 0.0 {
                                    1.0 - clamp_unit(
                                        (d.y - TRACK_RADIUS_PX)
                                            / (d.h - TRACK_RADIUS_PX * 2.0).max(1.0),
                                    )
                                } else {
                                    norm
                                }
                            } else if d.w > 0.0 {
                                clamp_unit(
                                    (d.x - TRACK_RADIUS_PX)
                                        / (d.w - TRACK_RADIUS_PX * 2.0).max(1.0),
                                )
                            } else {
                                norm
                            };
                            min + (max - min) * frac
                        };
                        match drag.phase {
                            Phase::Down => {
                                drag.data = raw;
                                let next = base.with_channel_in(ch, space, pick(drag));
                                if let Some(cb) = &on_change {
                                    cb(s.reborrow(), next, tx);
                                }
                            }
                            Phase::Move => {
                                tx.instant();
                                let next = base.with_channel_in(ch, space, pick(drag));
                                if let Some(cb) = &on_change {
                                    cb(s.reborrow(), next, tx);
                                }
                            }
                            Phase::Up if drag.cancelled() => {
                                let restored = base.with_channel_in(ch, space, drag.data);
                                if let Some(cb) = &on_change {
                                    cb(s.reborrow(), restored, tx);
                                }
                            }
                            Phase::Up => {
                                let next = base.with_channel_in(ch, space, pick(drag));
                                if let Some(cb) = &on_change {
                                    cb(s.reborrow(), next, tx);
                                }
                                if let Some(cb) = &on_end {
                                    cb(s.reborrow(), next, tx);
                                }
                            }
                        }
                    },
                ));

                let base_k = self.value;
                let on_change_k = self.on_change.clone();
                let on_end_k = self.on_change_end.clone();
                track = track.on_key_handler(KeyHandler::from_erased(
                    move |mut s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
                        let Some(next) = step_slider_key(ev, base_k, ch, space) else {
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
                track = track.on_step_handler(StepHandler::from_erased(
                    move |mut s: StateAccess<'_>, delta: i32, tx: &mut Tx| {
                        let cur = base_s.channel_in(ch, space);
                        let next_val = (cur + delta as f32 * step).clamp(min, max);
                        let next = base_s.with_channel_in(ch, space, next_val);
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
                track = track.on_step_limit_handler(BoolHandler::from_erased(
                    move |mut s: StateAccess<'_>, is_max: bool, tx: &mut Tx| {
                        let next =
                            base_l.with_channel_in(ch, space, if is_max { max } else { min });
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
                track = track.on_set_value_handler(ValueHandler::from_erased(
                    move |mut s: StateAccess<'_>, target: f64, tx: &mut Tx| {
                        let next =
                            base_v.with_channel_in(ch, space, (target as f32).clamp(min, max));
                        if let Some(cb) = &on_change_v {
                            cb(s.reborrow(), next, tx);
                        }
                        if let Some(cb) = &on_end_v {
                            cb(s.reborrow(), next, tx);
                        }
                    },
                ));
            }
        }

        let content = if self.show_label {
            let label_font = TextStyle {
                weight: 500.0,
                ..k.ty.ui
            };
            let header = row()
                .key("header")
                .w(track_w)
                .center_y()
                .justify_between()
                .child(
                    text(channel_name)
                        .key("label")
                        .font(label_font)
                        .color(theme.colors.foreground)
                        .a11y_hidden(),
                )
                .child(
                    text(formatted)
                        .key("output")
                        .font(k.ty.ui)
                        .color(theme.colors.muted)
                        .a11y_hidden(),
                );
            col()
                .key(self.key)
                .gap(2.0)
                .items_start()
                .child(header)
                .child(track)
        } else {
            track
        };

        if self.is_disabled {
            disabled_opacity(k, content, true)
        } else {
            content
        }
    }
}

fn step_slider_key(
    ev: &KeyEvent,
    cur: PickerColor,
    channel: ColorChannel,
    space: ColorSpace,
) -> Option<PickerColor> {
    if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt {
        return None;
    }
    let (min, max) = channel.range();
    let step = if ev.mods.shift {
        channel_page_step(channel)
    } else {
        channel_step(channel)
    };
    let page = channel_page_step(channel);
    let now = cur.channel_in(channel, space);

    let next_raw = match ev.key {
        Key::Right | Key::Up => now + step,
        Key::Left | Key::Down => now - step,
        Key::PageUp => now + page,
        Key::PageDown => now - page,
        Key::Home => min,
        Key::End => max,
        _ => return None,
    };
    let clamped = if max - min > 2.0 {
        next_raw.clamp(min, max)
    } else {
        snap_unit(next_raw)
    };
    Some(cur.with_channel_in(channel, space, clamped))
}
