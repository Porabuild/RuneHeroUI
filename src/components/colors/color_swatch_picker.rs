//! HeroUI v3 `ColorSwatchPicker` for selecting from a predefined palette with
//! roving keyboard focus, selection ring, and checkmark indicator.

use std::collections::HashSet;

use crate::components::common::{apply_focus_ring, disabled_opacity, hero_tokens, nonblank};
use crate::core::SizeXl;
use crate::theme::IconName;
use rune::{Color as Rgba, El, FocusGroupAxis, StateAccess, Tx, TxHandler, col, el, icon, row};
use rune_kit::Kit;

use super::{
    ColorCallback, ColorSwatchShape, PickerColor, color_surface_edge, make_color_cb,
    make_color_cb_tx, transparency_checker,
};

/// Layout direction of a [`ColorSwatchPicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorSwatchLayout {
    /// Swatches wrapped across horizontal rows (default).
    #[default]
    Grid,
    /// Swatches stacked in a single vertical column.
    Stack,
}

/// Render state describing a single palette item inside [`ColorSwatchPicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ColorSwatchPickerItemState {
    /// The item's palette color.
    pub color: PickerColor,
    /// Whether this item matches the selected value.
    pub is_selected: bool,
    /// Whether this item or the entire picker is disabled.
    pub is_disabled: bool,
}

/// Selectable palette of [`PickerColor`] swatches with roving arrow-key focus,
/// outer selection ring, and contrast-aware checkmark indicator.
pub struct ColorSwatchPicker {
    key: String,
    swatches: Vec<PickerColor>,
    value: Option<PickerColor>,
    size: SizeXl,
    shape: ColorSwatchShape,
    layout: ColorSwatchLayout,
    width: Option<f32>,
    gap: f32,
    label: Option<String>,
    is_disabled: bool,
    disabled_indices: HashSet<usize>,
    on_change: Option<ColorCallback>,
}

impl ColorSwatchPicker {
    /// Creates a swatch picker keyed `key` offering `swatches`.
    pub fn new(key: impl Into<String>, swatches: impl IntoIterator<Item = PickerColor>) -> Self {
        Self {
            key: nonblank(key).unwrap_or_else(|| "color-swatch-picker".to_owned()),
            swatches: swatches.into_iter().collect(),
            value: None,
            size: SizeXl::Md,
            shape: ColorSwatchShape::Circle,
            layout: ColorSwatchLayout::Grid,
            width: None,
            gap: 8.0,
            label: None,
            is_disabled: false,
            disabled_indices: HashSet::new(),
            on_change: None,
        }
    }

    /// Sets the currently selected color (matched by canonical hex string).
    pub fn value(mut self, value: impl Into<Option<PickerColor>>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the swatch edge scale (`Xs = 16`, `Sm = 24`, `Md = 32`, `Lg = 36`, `Xl = 40`).
    pub fn size(mut self, size: SizeXl) -> Self {
        self.size = size;
        self
    }

    /// Sets the swatch shape ([`ColorSwatchShape::Circle`] or [`ColorSwatchShape::Square`]).
    pub fn shape(mut self, shape: ColorSwatchShape) -> Self {
        self.shape = shape;
        self
    }

    /// Sets grid wrapping or single-column stacking.
    pub fn layout(mut self, layout: ColorSwatchLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Sets an explicit container width in logical points (controls grid wrapping).
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = Some(width);
        }
        self
    }

    /// Sets the gap between swatches in logical points (default `8.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        if gap.is_finite() && gap >= 0.0 {
            self.gap = gap;
        }
        self
    }

    /// Sets the accessible name of the swatch radio group.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Disables the entire palette, dimming it and dropping press handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Marks specific palette indices disabled and removed from keyboard traversal.
    pub fn disabled_indices(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.disabled_indices = indices.into_iter().collect();
        self
    }

    /// Called with the selected [`PickerColor`] when an enabled swatch is activated.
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

    /// Builds the swatch picker element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let edge = self.size.swatch_px();
        let cell_edge = edge + 4.0;
        let inner_base = (edge - 2.0).max(8.0);
        let ring_width = match self.size {
            SizeXl::Xs => 1.5,
            SizeXl::Sm | SizeXl::Md => 2.5,
            SizeXl::Lg | SizeXl::Xl => 3.0,
        };
        let outer_radius = match self.shape {
            ColorSwatchShape::Circle => cell_edge * 0.5,
            ColorSwatchShape::Square => theme.layout.radius_md() + 2.0,
        };
        let base_inner_radius = match (self.shape, self.size) {
            (ColorSwatchShape::Circle, _) => inner_base * 0.5,
            (ColorSwatchShape::Square, SizeXl::Xs | SizeXl::Sm) => 6.0,
            (ColorSwatchShape::Square, _) => 8.0,
        };

        let selected_hex = self.value.map(PickerColor::to_hex);
        let count = self.swatches.len();
        let (axis, mut container) = match self.layout {
            ColorSwatchLayout::Grid => (
                FocusGroupAxis::Both,
                row().key(self.key).gap(self.gap).center_y().flex_wrap(),
            ),
            ColorSwatchLayout::Stack => (
                FocusGroupAxis::Vertical,
                col().key(self.key).gap(self.gap).items_start(),
            ),
        };
        if let Some(width) = self.width {
            container = container.w(width);
        }
        container = container
            .role("radiogroup")
            .label(self.label.unwrap_or_else(|| "Color swatches".to_owned()))
            .focus_group()
            .focus_group_axis(axis)
            .focus_group_wrap(true)
            .disabled(self.is_disabled);

        for (index, swatch) in self.swatches.into_iter().enumerate() {
            let code = swatch.to_hex();
            let selected = selected_hex.as_deref() == Some(code.as_str());
            let item_disabled = self.is_disabled || self.disabled_indices.contains(&index);
            let scale = if selected { 0.77 } else { 1.0 };
            let inner_edge = inner_base * scale;
            let inner_radius = base_inner_radius * scale;
            let rgba = swatch.to_rune_color();
            let translucent = rgba.a < 1.0;

            let mut visual = el()
                .size(inner_edge, inner_edge)
                .clip_rounded(inner_radius)
                .a11y_hidden();
            if translucent {
                let cell = match self.size {
                    SizeXl::Xs => 4.0,
                    SizeXl::Sm => 6.0,
                    SizeXl::Md | SizeXl::Lg | SizeXl::Xl => 8.0,
                };
                visual = visual.child(
                    transparency_checker(inner_edge, inner_edge, cell, inner_radius)
                        .absolute(0.0, 0.0),
                );
            }
            visual = visual.child(
                el().size(inner_edge, inner_edge)
                    .absolute(0.0, 0.0)
                    .radius(inner_radius)
                    .fill(rgba)
                    .a11y_hidden(),
            );
            if !selected {
                visual = visual.child(
                    el().size(inner_edge, inner_edge)
                        .absolute(0.0, 0.0)
                        .radius(inner_radius)
                        .border(1.0, color_surface_edge(theme.is_dark()))
                        .a11y_hidden(),
                );
            }

            let mut cell = row()
                .key(format!("swatch-{index}"))
                .size(cell_edge, cell_edge)
                .center()
                .radius(outer_radius)
                .role("radio")
                .label(code)
                .position_in_set(index + 1, count)
                .focusable(!item_disabled)
                .focus_selected(selected)
                .checked(selected)
                .disabled(item_disabled)
                .child(visual);

            if selected {
                cell = cell
                    .child(
                        el().size(cell_edge, cell_edge)
                            .absolute(0.0, 0.0)
                            .radius(outer_radius)
                            .border(ring_width, rgba)
                            .a11y_hidden(),
                    )
                    .child(
                        row()
                            .size(cell_edge, cell_edge)
                            .absolute(0.0, 0.0)
                            .center()
                            .a11y_hidden()
                            .child(
                                icon(
                                    IconName::Check.to_rune_icon(),
                                    (edge / 3.0).round().max(8.0),
                                )
                                .color(swatch_indicator_color(swatch))
                                .a11y_hidden(),
                            ),
                    );
            }

            if item_disabled {
                if !self.is_disabled {
                    cell = disabled_opacity(k, cell, true);
                }
            } else {
                cell = cell.cursor(theme.layout.cursor_interactive);
                cell = apply_focus_ring(k, cell, outer_radius, false);
                if let Some(cb) = self.on_change.clone() {
                    cell = cell.on_press(TxHandler::from_erased(
                        move |state: StateAccess<'_>, tx: &mut Tx| cb(state, swatch, tx),
                    ));
                }
            }
            container = container.child(cell);
        }

        if self.is_disabled {
            container = disabled_opacity(k, container, true);
        }
        container
    }
}

/// Computes the checkmark ink color using sRGB-encoded luminance, matching
/// HeroGPUI's `color_swatch_indicator_color` (white on `#0085F5`).
fn swatch_indicator_color(swatch: PickerColor) -> Rgba {
    let (r, g, b) = swatch.to_rgb();
    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if luminance > 0.5 {
        Rgba::BLACK
    } else {
        Rgba::WHITE
    }
}
