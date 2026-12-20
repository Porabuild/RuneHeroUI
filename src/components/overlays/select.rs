//! HeroUI v3 [`Select`] and [`SelectOption`] dropdown picker overlay.

use crate::core::{Color, FieldVariant, Placement, Size};
use crate::theme::IconName;
use rune::{El, HasPopup, ScrollSpec, TextStyle, Tx, TxHandler, col, icon, row, spacer, text};
use rune_kit::Kit;
use rune_kit::headless::{
    Dismiss, FloatingPlacement, anchor_trigger, content_key, scrim_key, trigger_key,
};

use crate::components::common::{
    apply_focus_ring, control_font, control_gap, control_height, control_icon_size,
    disabled_opacity, hero_tokens, nonblank, soft_bg_for_role,
};

use super::{
    ActionFn, apply_field_trigger_shell, apply_overlay_surface, make_action_fn, make_action_fn_tx,
    to_kit_placement,
};

/// One selectable option inside a [`Select`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    value: String,
    label: String,
    description: Option<String>,
    icon: Option<IconName>,
    disabled: bool,
}

impl SelectOption {
    /// Creates an enabled option with stable `value` and display `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            icon: None,
            disabled: false,
        }
    }

    /// Sets secondary helper text under the option label.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets a leading Lucide icon for this option.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks this option disabled so it cannot be picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns the option's stable value identifier.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Returns the option's display label.
    pub fn label(&self) -> &str {
        &self.label
    }
}

/// Form select control styled with HeroUI [`FieldVariant`] and [`Size`] tokens.
///
/// Returns the field trigger in place and pushes the scrim and floating listbox
/// into `layer` when open.
pub struct Select {
    key: String,
    label: Option<String>,
    placeholder: String,
    description: Option<String>,
    error_message: Option<String>,
    options: Vec<SelectOption>,
    selected: Option<String>,
    open: bool,
    variant: FieldVariant,
    size: Size,
    placement: Placement,
    gutter: f32,
    width: Option<f32>,
    full_width: bool,
    max_height: f32,
    disabled: bool,
    invalid: bool,
    is_required: bool,
    on_toggle: Option<TxHandler>,
    on_close: Option<TxHandler>,
    on_select: Option<ActionFn>,
}

impl Select {
    /// Creates a closed select keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: None,
            placeholder: "Select an option".to_owned(),
            description: None,
            error_message: None,
            options: Vec::new(),
            selected: None,
            open: false,
            variant: FieldVariant::Primary,
            size: Size::Md,
            placement: Placement::BottomStart,
            gutter: 6.0,
            width: None,
            full_width: false,
            max_height: 240.0,
            disabled: false,
            invalid: false,
            is_required: false,
            on_toggle: None,
            on_close: None,
            on_select: None,
        }
    }

    /// Sets the visible label above the trigger (also used as accessible name).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets placeholder text shown when nothing is selected.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets helper description text below the field.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets validation error text displayed when [`Self::invalid`] is `true`.
    pub fn error_message(mut self, message: impl Into<String>) -> Self {
        self.error_message = nonblank(message);
        self
    }

    /// Appends one option to the listbox.
    pub fn option(mut self, option: SelectOption) -> Self {
        self.options.push(option);
        self
    }

    /// Appends multiple options to the listbox.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Sets the currently selected option value.
    pub fn selected(mut self, value: Option<impl Into<String>>) -> Self {
        self.selected = value.map(Into::into);
        self
    }

    /// Controls whether the floating listbox is mounted into `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the HeroUI [`FieldVariant`] (`Primary` or `Secondary`).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the control size (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the preferred listbox placement relative to the trigger.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the gap between trigger and listbox in points (default `6.0`).
    pub fn gutter(mut self, gutter: f32) -> Self {
        self.gutter = gutter;
        self
    }

    /// Fixes the trigger width in points (default `260.0`).
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = Some(width);
        }
        self
    }

    /// Stretches the trigger to fill its parent width.
    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    /// Sets the maximum scrollable height of the listbox in points (default `240.0`).
    pub fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 {
            self.max_height = height;
        }
        self
    }

    /// Disables interaction and applies HeroUI disabled opacity.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the field invalid with a danger border and optional error text.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Appends a required asterisk indicator styled in `--danger` beside the label.
    pub fn is_required(mut self, is_required: bool) -> Self {
        self.is_required = is_required;
        self
    }

    /// Called when the trigger is pressed to open or close the listbox.
    pub fn on_toggle<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the trigger is pressed.
    pub fn on_toggle_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_toggle_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased toggle [`TxHandler`].
    pub fn on_toggle_handler(mut self, handler: TxHandler) -> Self {
        self.on_toggle = Some(handler);
        self
    }

    /// Called when the listbox closes via outside click, `Escape`, or selection.
    pub fn on_close<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the listbox closes.
    pub fn on_close_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased close [`TxHandler`].
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    /// Called when an enabled option is picked with `(state, option_value)`.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_select = Some(make_action_fn(f));
        self
    }

    /// Called with [`Tx`] when an enabled option is picked.
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(make_action_fn_tx(f));
        self
    }

    /// Mounts the listbox overlay into `layer` when open and returns the field trigger element.
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        let theme = hero_tokens(k).theme.clone();
        let trig_key = trigger_key(&self.key);
        let list_key = content_key(&self.key);
        let is_open = self.open && !self.disabled;
        let height = control_height(self.size);
        let icon_size = control_icon_size(self.size);
        let gap = control_gap(self.size);
        let font = control_font(k, self.size);
        let field_radius = theme.layout.capped(theme.layout.field_radius);
        let menu_radius = theme.layout.capped(theme.layout.radius_xl());
        let row_radius = theme.layout.capped(theme.layout.radius_lg());
        let resolved_w = self.width.unwrap_or(260.0);

        let selected_opt = self
            .selected
            .as_deref()
            .and_then(|val| self.options.iter().find(|opt| opt.value == val));
        let display_text = selected_opt.map_or(self.placeholder.as_str(), |opt| opt.label.as_str());
        let display_color = if selected_opt.is_some() {
            theme.colors.field.foreground
        } else {
            theme.colors.field.placeholder
        };

        let chevron_icon = if is_open {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        };
        let mut button = row()
            .key(format!("{}-field", self.key))
            .role("combobox")
            .label(
                self.label
                    .clone()
                    .unwrap_or_else(|| self.placeholder.clone()),
            )
            .expanded(is_open)
            .has_popup(HasPopup::Listbox)
            .h(height)
            .px(12.0)
            .gap(gap)
            .items_center();
        button = if self.full_width {
            button.w_full().shrink().min_w(0.0)
        } else {
            button.w(resolved_w)
        };
        if is_open {
            button = button.controls(list_key.clone());
        }
        if let Some(opt) = selected_opt
            && let Some(ic) = opt.icon
        {
            button = button.child(
                icon(ic.to_rune_icon(), icon_size)
                    .color(theme.colors.muted)
                    .a11y_hidden(),
            );
        }
        button = button
            .child(
                text(display_text.to_owned())
                    .font(font)
                    .color(display_color)
                    .shrink()
                    .truncate()
                    .a11y_hidden(),
            )
            .child(spacer().a11y_hidden())
            .child(
                icon(chevron_icon.to_rune_icon(), icon_size)
                    .color(theme.colors.muted)
                    .a11y_hidden(),
            );
        button = apply_field_trigger_shell(
            k,
            &theme,
            button,
            self.variant,
            field_radius,
            is_open,
            self.invalid && !self.disabled,
        );
        if self.disabled {
            button = disabled_opacity(k, button.disabled(true), true);
        } else {
            button = button
                .focusable(true)
                .cursor(theme.layout.cursor_interactive);
            button = apply_focus_ring(k, button, field_radius, false);
            if let Some(toggle) = self.on_toggle {
                button = button.on_press(toggle);
            }
        }

        let anchor = anchor_trigger(trig_key.clone(), Some(button));
        let anchor = if self.full_width {
            anchor.w_full().shrink()
        } else {
            anchor
        };

        let mut wrapper = col().gap(4.0);
        if self.full_width {
            wrapper = wrapper.w_full().shrink();
        }
        if let Some(ref label) = self.label {
            let label_font = TextStyle {
                weight: 500.0,
                line_height: 16.0,
                ..control_font(k, Size::Md)
            };
            let label_color = if self.disabled {
                theme.colors.muted
            } else {
                theme.colors.foreground
            };
            let mut label_row = row().gap(2.0).center_y().child(
                text(label.clone())
                    .key("label-text")
                    .font(label_font)
                    .color(label_color),
            );
            if self.is_required {
                label_row = label_row.child(
                    text("*")
                        .key("required")
                        .font(label_font)
                        .color(theme.colors.danger.color)
                        .a11y_hidden(),
                );
            }
            wrapper = wrapper.child(label_row);
        }
        wrapper = wrapper.child(anchor);
        if self.invalid
            && !self.disabled
            && let Some(err) = self.error_message
        {
            wrapper = wrapper.child(
                text(err)
                    .font(k.ty.small)
                    .color(theme.colors.danger.color)
                    .wrap(),
            );
        } else if let Some(desc) = self.description {
            wrapper = wrapper.child(text(desc).font(k.ty.small).color(theme.colors.muted).wrap());
        }

        if !is_open {
            return wrapper;
        }

        let mut rows = col().w_full().padding(6.0).gap(2.0).items_stretch();
        for opt in &self.options {
            let is_selected = self.selected.as_deref() == Some(opt.value.as_str());
            let mut label_col = col().shrink().min_w(0.0).gap(1.0).child(
                text(opt.label.clone())
                    .font(k.ty.ui)
                    .color(theme.colors.overlay.foreground)
                    .truncate()
                    .a11y_hidden(),
            );
            if let Some(ref desc) = opt.description {
                label_col = label_col.child(
                    text(desc.clone())
                        .font(k.ty.small)
                        .color(theme.colors.muted)
                        .wrap()
                        .shrink()
                        .a11y_hidden(),
                );
            }
            let mut opt_row = row()
                .key(format!("{}-option-{}", self.key, opt.value))
                .role("option")
                .label(opt.label.clone())
                .a11y_selected(is_selected)
                .w_full()
                .min_h(34.0)
                .px(10.0)
                .py(6.0)
                .gap(8.0)
                .items_center()
                .radius(row_radius);
            if is_selected {
                opt_row = opt_row.fill(soft_bg_for_role(&theme, Color::Accent));
            }
            if let Some(ic) = opt.icon {
                opt_row = opt_row.child(
                    icon(ic.to_rune_icon(), 16.0)
                        .color(theme.colors.muted)
                        .a11y_hidden(),
                );
            }
            opt_row = opt_row
                .child(label_col)
                .child(spacer().a11y_hidden())
                .child(
                    icon(IconName::Check.to_rune_icon(), 15.0)
                        .color(theme.colors.accent.color)
                        .opacity(if is_selected { 1.0 } else { 0.0 })
                        .a11y_hidden(),
                );
            if opt.disabled {
                opt_row = disabled_opacity(k, opt_row.disabled(true), true);
            } else {
                opt_row = opt_row
                    .focusable(true)
                    .press_on_return()
                    .cursor(theme.layout.cursor_interactive);
                opt_row = k.interactive(opt_row);
                opt_row = apply_focus_ring(k, opt_row, row_radius, false);
                let val = opt.value.clone();
                let on_select = self.on_select.clone();
                let on_close = self.on_close.clone();
                opt_row = opt_row.on_press(TxHandler::from_erased(move |mut state, tx| {
                    if let Some(ref cb) = on_select {
                        cb(state.reborrow(), &val, tx);
                    }
                    if let Some(ref close) = on_close {
                        close.call(state, tx);
                    }
                }));
            }
            rows = rows.child(opt_row);
        }

        let popup_w = rune::memo::layout_with(&trig_key, |r| {
            if r[2].is_finite() && r[2] > 0.0 {
                r[2].to_bits()
            } else {
                0
            }
        })
        .filter(|&bits| bits != 0)
        .map_or(resolved_w, f32::from_bits);
        let listbox = rows
            .w(popup_w)
            .max_h(self.max_height)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            });
        let mut surface = apply_overlay_surface(k, listbox, menu_radius)
            .key(list_key)
            .role("listbox")
            .focus_return(trig_key.clone())
            .token_motion(k.motion.overlay);
        if let Some(label) = self.label {
            surface = surface.label(label);
        }

        if let Some(on_close) = self.on_close {
            surface = Dismiss::modal_handler(scrim_key(&self.key), on_close)
                .mount_anchored(surface, &trig_key, layer);
        }

        let placed = FloatingPlacement::new(to_kit_placement(self.placement))
            .gap(self.gutter)
            .apply(surface, &trig_key);
        layer.push(placed);
        wrapper
    }
}
