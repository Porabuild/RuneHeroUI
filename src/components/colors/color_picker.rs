//! HeroUI v3 `ColorPicker` combining a swatch + hex trigger with a floating
//! [`Popover`] hosting [`ColorArea`], [`ColorSlider`]s, optional [`ColorField`],
//! and optional [`ColorSwatchPicker`].

use crate::components::common::{
    apply_focus_ring, disabled_opacity, hero_tokens, nonblank, scoped_key,
};
use crate::components::forms::Label;
use crate::components::overlays::Popover;
use crate::core::{FieldVariant, Placement, SizeXl};
use rune::{El, HasPopup, TextEdit, TextStyle, Tx, TxHandler, col, row, text};
use rune_kit::Kit;

use super::{
    ColorArea, ColorCallback, ColorChannel, ColorField, ColorSlider, ColorSwatch,
    ColorSwatchPicker, PickerColor, make_color_cb, make_color_cb_tx,
};

type PopoverCloseWire = Box<dyn FnOnce(Popover) -> Popover>;
type HexFieldWire = Box<dyn FnOnce(ColorField) -> ColorField>;

/// Color picker trigger (`ColorSwatch` + hex readout) that opens a floating
/// [`Popover`] composing [`ColorArea`], hue (and optional alpha) [`ColorSlider`]s,
/// optional [`ColorField`], and optional [`ColorSwatchPicker`].
///
/// Follows Rune's two-part overlay contract: `.build(&k, &mut layer) -> El`
/// returns the keyed trigger in place and pushes the floating panel into `layer`
/// when `open` is `true`.
pub struct ColorPicker<'a> {
    key: String,
    value: PickerColor,
    open: bool,
    label: Option<String>,
    placement: Placement,
    show_alpha: bool,
    swatches: Vec<PickerColor>,
    hex_edit: Option<&'a TextEdit>,
    hex_wire: Option<HexFieldWire>,
    field_variant: FieldVariant,
    is_disabled: bool,
    on_change: Option<ColorCallback>,
    on_toggle: Option<TxHandler>,
    on_close: Option<PopoverCloseWire>,
    popover_content: Option<El>,
}

impl<'a> ColorPicker<'a> {
    /// Creates a closed color picker keyed `key` displaying `value`.
    pub fn new(key: impl Into<String>, value: PickerColor) -> Self {
        Self {
            key: nonblank(key).unwrap_or_else(|| "color-picker".to_owned()),
            value,
            open: false,
            label: None,
            placement: Placement::BottomStart,
            show_alpha: false,
            swatches: Vec::new(),
            hex_edit: None,
            hex_wire: None,
            field_variant: FieldVariant::Primary,
            is_disabled: false,
            on_change: None,
            on_toggle: None,
            on_close: None,
            popover_content: None,
        }
    }

    /// Controls whether the floating picker popover is mounted into `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the label rendered above the swatch + hex trigger.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets the preferred popover placement (default [`Placement::BottomStart`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Includes an alpha [`ColorSlider`] beneath the hue slider inside the popover.
    pub fn show_alpha(mut self, show: bool) -> Self {
        self.show_alpha = show;
        self
    }

    /// Displays a selectable palette of swatches inside the popover.
    pub fn swatches(mut self, swatches: impl IntoIterator<Item = PickerColor>) -> Self {
        self.swatches = swatches.into_iter().collect();
        self
    }

    /// Displays an editable hex [`ColorField`] inside the popover bound to `edit`.
    pub fn hex_field(mut self, edit: &'a TextEdit) -> Self {
        self.hex_edit = Some(edit);
        self
    }

    /// Connects the mutable [`TextEdit`] lens for the embedded hex [`ColorField`].
    pub fn on_hex_edit<S: 'static>(
        mut self,
        f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
    ) -> Self {
        self.hex_wire = Some(Box::new(move |field| field.on_edit(f)));
        self
    }

    /// Sets the [`FieldVariant`] used by the optional embedded [`ColorField`].
    pub fn field_variant(mut self, variant: FieldVariant) -> Self {
        self.field_variant = variant;
        self
    }

    /// Replaces the default popover body with custom caller-provided content.
    pub fn popover_content(mut self, content: El) -> Self {
        self.popover_content = Some(content);
        self
    }

    /// Disables the picker trigger and prevents the popover from opening.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Called when the user picks or adjusts a color inside the popover.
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

    /// Called when the trigger is pressed to toggle the popover.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(TxHandler::new(move |s: &mut S, _tx: &mut Tx| f(s)));
        self
    }

    /// [`Self::on_toggle`] with access to [`Tx`].
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_toggle = Some(TxHandler::new(f));
        self
    }

    /// Called when the popover is dismissed via outside click or `Escape`.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        self.on_close = Some(Box::new(move |popover| popover.on_close(f)));
        self
    }

    /// [`Self::on_close`] with access to [`Tx`].
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(Box::new(move |popover| popover.on_close_tx(f)));
        self
    }

    /// Builds the trigger element and pushes the floating popover into `layer` when open.
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled;
        let open = self.open && !disabled;
        let hex = self.value.to_hex();

        let mut trigger = row()
            .key(scoped_key(&self.key, "trigger"))
            .gap(12.0)
            .center_y()
            .radius(6.0)
            .role("button")
            .label(match &self.label {
                Some(label) => format!("{label}, {hex}"),
                None => hex.clone(),
            })
            .expanded(open)
            .has_popup(HasPopup::Dialog)
            .focusable(!disabled)
            .disabled(disabled)
            .child(ColorSwatch::new(self.value).size(SizeXl::Sm).build(k))
            .child(
                text(hex.clone())
                    .key("hex")
                    .font(k.ty.ui)
                    .color(theme.colors.foreground)
                    .a11y_hidden(),
            );

        if !disabled {
            trigger = trigger.cursor(theme.layout.cursor_interactive);
            trigger = apply_focus_ring(k, trigger, 6.0, false);
            if let Some(toggle) = self.on_toggle {
                trigger = trigger.on_press(toggle);
            }
        } else {
            trigger = disabled_opacity(k, trigger, true);
        }

        let mut popover = Popover::new(scoped_key(&self.key, "popover"))
            .open(open)
            .placement(self.placement)
            .gutter(8.0)
            .width(248.0)
            .padding(12.0)
            .arrow(false)
            .trigger(trigger);

        if let Some(wire_close) = self.on_close {
            popover = wire_close(popover);
        }

        let body = if let Some(custom) = self.popover_content {
            custom
        } else {
            let mut panel = col().w(224.0).gap(12.0).items_start();

            let mut area =
                ColorArea::new(scoped_key(&self.key, "area"), self.value).size(224.0, 224.0);
            let mut hue =
                ColorSlider::new(scoped_key(&self.key, "hue"), self.value, ColorChannel::Hue)
                    .length(224.0)
                    .show_label(false);

            if let Some(cb) = self.on_change.clone() {
                area = area.on_change_cb(cb.clone());
                hue = hue.on_change_cb(cb);
            }

            panel = panel.child(area.build(k)).child(hue.build(k));

            if self.show_alpha {
                let mut alpha = ColorSlider::new(
                    scoped_key(&self.key, "alpha"),
                    self.value,
                    ColorChannel::Alpha,
                )
                .length(224.0)
                .show_label(false);
                if let Some(cb) = self.on_change.clone() {
                    alpha = alpha.on_change_cb(cb);
                }
                panel = panel.child(alpha.build(k));
            }

            if let Some(edit) = self.hex_edit {
                let mut field = ColorField::new(edit)
                    .key(scoped_key(&self.key, "field"))
                    .value(self.value)
                    .variant(self.field_variant)
                    .width(224.0);
                if let Some(wire_hex) = self.hex_wire {
                    field = wire_hex(field);
                }
                panel = panel.child(field.build(k));
            } else {
                panel = panel.child(
                    row()
                        .key("readout")
                        .gap(8.0)
                        .center_y()
                        .child(ColorSwatch::new(self.value).size(SizeXl::Xs).build(k))
                        .child(
                            text(hex)
                                .font(TextStyle {
                                    weight: 500.0,
                                    ..k.ty.small
                                })
                                .color(theme.colors.muted),
                        ),
                );
            }

            if !self.swatches.is_empty() {
                let mut picker =
                    ColorSwatchPicker::new(scoped_key(&self.key, "swatches"), self.swatches)
                        .value(self.value)
                        .size(SizeXl::Sm)
                        .width(224.0)
                        .gap(6.0);
                if let Some(cb) = self.on_change {
                    picker = picker.on_change_cb(cb);
                }
                panel = panel.child(picker.build(k));
            }

            panel
        };

        let trigger_el = popover.child(body).build(k, layer);

        if let Some(label) = self.label {
            col()
                .key(self.key)
                .gap(6.0)
                .items_start()
                .child(Label::new(label).is_disabled(disabled).build(k))
                .child(trigger_el)
        } else {
            col().key(self.key).items_start().child(trigger_el)
        }
    }
}
