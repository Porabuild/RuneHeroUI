//! HeroUI v3 [`ComboBox`] and [`ComboBoxOption`] filterable input + dropdown overlay.

use crate::core::{Color, FieldVariant, Filter, FilterQuery, Placement, Sensitivity, Size};
use crate::theme::IconName;
use rune::{
    AnyPressHandler, EditLens, El, HasPopup, ScrollSpec, TextEdit, Tx, TxHandler, col, el, icon,
    row, spacer, text, text_input,
};
use rune_kit::Kit;
use rune_kit::headless::{Dismiss, FloatingPlacement, anchor_trigger, content_key, trigger_key};

use crate::components::common::{
    apply_focus_ring, control_font, control_gap, control_height, control_icon_size,
    disabled_opacity, hero_tokens, nonblank, soft_bg_for_role,
};

use super::{
    ActionFn, apply_field_trigger_shell, apply_overlay_surface, make_action_fn, make_action_fn_tx,
    to_kit_placement,
};

/// One filterable option inside a [`ComboBox`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboBoxOption {
    value: String,
    label: String,
    description: Option<String>,
    icon: Option<IconName>,
    disabled: bool,
}

impl ComboBoxOption {
    /// Creates an enabled combo-box option with stable `value` and display `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            icon: None,
            disabled: false,
        }
    }

    /// Sets secondary helper text shown below the label and matched by the filter.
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

    /// Returns whether this option matches `query` under `filter`.
    pub fn matches(&self, filter: &Filter, query: &str) -> bool {
        self.matches_query(&filter.query(query))
    }

    fn matches_query(&self, query: &FilterQuery) -> bool {
        query.matches(&self.label)
            || self
                .description
                .as_deref()
                .is_some_and(|desc| query.matches(desc))
    }
}

/// Filterable input with anchored option listbox styled with HeroUI [`FieldVariant`]
/// and [`Size`] tokens, backed by `&rune::TextEdit` and `crate::core::Filter`.
///
/// Uses non-blocking outside dismissal so the input stays editable while the
/// dropdown is open.
pub struct ComboBox<'a> {
    key: String,
    query: &'a TextEdit,
    label: Option<String>,
    placeholder: String,
    empty_message: String,
    options: Vec<ComboBoxOption>,
    selected: Option<String>,
    open: bool,
    variant: FieldVariant,
    size: Size,
    sensitivity: Sensitivity,
    placement: Placement,
    gutter: f32,
    width: Option<f32>,
    full_width: bool,
    max_height: f32,
    disabled: bool,
    invalid: bool,
    on_edit: Option<EditLens>,
    on_change: Option<TxHandler>,
    on_toggle: Option<TxHandler>,
    on_close: Option<TxHandler>,
    on_select: Option<ActionFn>,
}

impl<'a> ComboBox<'a> {
    /// Creates a combo box keyed `key` reading its filter input from `query`.
    pub fn new(key: impl Into<String>, query: &'a TextEdit) -> Self {
        Self {
            key: key.into(),
            query,
            label: None,
            placeholder: "Search…".to_owned(),
            empty_message: "No matching options".to_owned(),
            options: Vec::new(),
            selected: None,
            open: false,
            variant: FieldVariant::Primary,
            size: Size::Md,
            sensitivity: Sensitivity::Base,
            placement: Placement::BottomStart,
            gutter: 6.0,
            width: None,
            full_width: false,
            max_height: 240.0,
            disabled: false,
            invalid: false,
            on_edit: None,
            on_change: None,
            on_toggle: None,
            on_close: None,
            on_select: None,
        }
    }

    /// Sets the visible label above the input (also used as accessible name).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets placeholder text shown when `query` is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the empty-state message shown when no options match the query.
    pub fn empty_message(mut self, message: impl Into<String>) -> Self {
        self.empty_message = message.into();
        self
    }

    /// Appends one option to the list.
    pub fn option(mut self, option: ComboBoxOption) -> Self {
        self.options.push(option);
        self
    }

    /// Appends multiple options to the list.
    pub fn options(mut self, options: impl IntoIterator<Item = ComboBoxOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Sets the currently selected option value.
    pub fn selected(mut self, value: Option<impl Into<String>>) -> Self {
        self.selected = value.map(Into::into);
        self
    }

    /// Controls whether the filtered dropdown listbox is mounted into `layer`.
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

    /// Sets the ECMA-402 matching [`Sensitivity`] (default [`Sensitivity::Base`]).
    pub fn sensitivity(mut self, sensitivity: Sensitivity) -> Self {
        self.sensitivity = sensitivity;
        self
    }

    /// Sets preferred dropdown placement relative to the input.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the gap between input and dropdown in points (default `6.0`).
    pub fn gutter(mut self, gutter: f32) -> Self {
        self.gutter = gutter;
        self
    }

    /// Fixes the input width in points (default `280.0`).
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = Some(width);
        }
        self
    }

    /// Stretches the input to fill its parent width.
    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    /// Sets the maximum scrollable height of the dropdown in points (default `240.0`).
    pub fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 {
            self.max_height = height;
        }
        self
    }

    /// Disables the input and chevron button and keeps the dropdown closed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the input invalid with a danger border.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Binds edits from the filter input to the app's [`TextEdit`] field.
    pub fn on_edit<S: 'static>(
        mut self,
        lens: impl for<'s> Fn(&'s mut S) -> &'s mut TextEdit + 'static,
    ) -> Self {
        self.on_edit = Some(EditLens::new(lens));
        self
    }

    /// Called after each filter input text change.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_change = Some(TxHandler::new(f));
        self
    }

    /// Called when the trailing chevron button is pressed to toggle the dropdown.
    pub fn on_toggle<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Installs a pre-erased toggle [`TxHandler`].
    pub fn on_toggle_handler(mut self, handler: TxHandler) -> Self {
        self.on_toggle = Some(handler);
        self
    }

    /// Called when the dropdown dismisses on outside click, `Escape`, or selection.
    pub fn on_close<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Installs a pre-erased close [`TxHandler`].
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    /// Called when an enabled option is chosen with `(state, option_value)`.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_select = Some(make_action_fn(f));
        self
    }

    /// Called with [`Tx`] when an enabled option is chosen.
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(make_action_fn_tx(f));
        self
    }

    /// Mounts the filtered dropdown into `layer` when open and returns the input trigger element.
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
        let resolved_w = self.width.unwrap_or(280.0);

        let mut input = text_input(self.query, font)
            .key(format!("{}-input", self.key))
            .single_line()
            .role("combobox")
            .label(
                self.label
                    .clone()
                    .unwrap_or_else(|| self.placeholder.clone()),
            )
            .expanded(is_open)
            .has_popup(HasPopup::Listbox)
            .color(theme.colors.field.foreground)
            .placeholder(self.placeholder, theme.colors.field.placeholder)
            .caret(theme.colors.field.foreground, k.selection())
            .grow(1.0)
            .shrink()
            .min_w(0.0);
        if is_open {
            input = input.controls(list_key.clone());
        }
        if self.disabled {
            input = input.disabled(true);
        } else {
            if let Some(lens) = self.on_edit {
                input = input.on_edit_handler(lens);
            }
            if let Some(change) = self.on_change {
                input = input.on_input_change_handler(change);
            }
            if let Some(ref close) = self.on_close {
                input = input.on_escape_handler(close.clone());
            }
        }

        let chevron_icon = if is_open {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        };
        let mut toggle_btn = row()
            .key(format!("{}-toggle", self.key))
            .role("button")
            .label(if is_open {
                "Close options"
            } else {
                "Open options"
            })
            .size(24.0, 24.0)
            .center()
            .radius(theme.layout.radius_sm())
            .child(
                icon(chevron_icon.to_rune_icon(), icon_size)
                    .color(theme.colors.muted)
                    .a11y_hidden(),
            );
        if !self.disabled {
            toggle_btn = toggle_btn.cursor(theme.layout.cursor_interactive);
            toggle_btn = k.interactive(toggle_btn);
            if let Some(toggle) = self.on_toggle {
                toggle_btn = toggle_btn.on_press(toggle);
            }
        }

        let mut field = row()
            .key(format!("{}-field", self.key))
            .h(height)
            .pl(12.0)
            .pr(8.0)
            .gap(gap)
            .items_center()
            .child(input)
            .child(toggle_btn);
        field = if self.full_width {
            field.w_full().shrink().min_w(0.0)
        } else {
            field.w(resolved_w)
        };
        field = apply_field_trigger_shell(
            k,
            &theme,
            field,
            self.variant,
            field_radius,
            is_open,
            self.invalid && !self.disabled,
        );
        if self.disabled {
            field = disabled_opacity(k, field, true);
        }

        let anchor = anchor_trigger(trig_key.clone(), Some(field));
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
            let label_font = rune::TextStyle {
                weight: 500.0,
                line_height: 16.0,
                ..control_font(k, Size::Md)
            };
            wrapper = wrapper.child(
                text(label.clone())
                    .font(label_font)
                    .color(theme.colors.foreground),
            );
        }
        wrapper = wrapper.child(anchor);

        if !is_open {
            return wrapper;
        }

        let query = Filter::new(self.sensitivity).query(&self.query.text);
        let filtered: Vec<&ComboBoxOption> = self
            .options
            .iter()
            .filter(|opt| opt.matches_query(&query))
            .collect();

        let mut rows = col().w_full().padding(6.0).gap(2.0).items_stretch();
        let observer = self.on_close.as_ref().map(|close| {
            let close_cb = close.clone();
            let excluded_key = trig_key.clone();
            el().key("dismiss-observer")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .a11y_hidden()
                .on_any_press_handler(AnyPressHandler::from_erased(move |_s, _btn, p, tx| {
                    if p.x < 0.0 || p.y < 0.0 || p.x > p.w || p.y > p.h {
                        tx.live_only();
                        let close_cb = close_cb.clone();
                        let excluded_key = excluded_key.clone();
                        tx.elements_at_erased(p.window_x, p.window_y, move |state, stack, tx| {
                            let hit_trigger = stack.iter().any(|picked| {
                                picked.key() == Some(excluded_key.as_str())
                                    || picked.path().split('/').any(|seg| seg == excluded_key)
                            });
                            if hit_trigger {
                                tx.live_only();
                                return;
                            }
                            close_cb.call(state, tx);
                        });
                    } else {
                        tx.live_only();
                    }
                }))
        });

        if filtered.is_empty() {
            rows = rows.child(
                row()
                    .key(format!("{}-empty", self.key))
                    .w_full()
                    .px(10.0)
                    .py(16.0)
                    .center()
                    .child(
                        text(self.empty_message)
                            .font(k.ty.small)
                            .color(theme.colors.muted),
                    ),
            );
        } else {
            for opt in filtered {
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
        }

        let listbox = rows
            .w_full()
            .max_h(self.max_height)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            });
        let mut inner = col().w(resolved_w).shrink().min_h(0.0);
        if let Some(observer) = observer {
            inner = inner.child(observer);
        }
        inner = inner.child(listbox);
        let mut surface = apply_overlay_surface(k, inner, menu_radius)
            .key(list_key)
            .role("listbox")
            .token_motion(k.motion.overlay);
        if let Some(label) = self.label {
            surface = surface.label(label);
        }
        if let Some(on_close) = self.on_close {
            surface = Dismiss::escape_only_handler(on_close).mount(surface, layer);
        }

        let placed = FloatingPlacement::new(to_kit_placement(self.placement))
            .gap(self.gutter)
            .apply(surface, &trig_key);
        layer.push(placed);
        wrapper
    }
}
