//! HeroUI v3 [`Autocomplete`] and [`AutocompleteOption`] picker overlay.
//!
//! Renders a field-styled trigger button that opens an anchored popover
//! containing an embedded search filter input and filterable listbox,
//! supporting both single and multiple selection.

use std::rc::Rc;

use rune::{
    EditLens, El, HasPopup, ScrollSpec, StateAccess, TextEdit, TextStyle, Tx, TxHandler, col, icon,
    row, spacer, text, text_input,
};
use rune_kit::Kit;
use rune_kit::headless::{
    Dismiss, FloatingPlacement, anchor_trigger, content_key, scrim_key, trigger_key,
};

use crate::components::common::{
    SelectedKeys, apply_focus_ring, control_font, control_gap, control_height, control_icon_size,
    disabled_opacity, hero_tokens, nonblank, soft_bg_for_role,
};
use crate::core::{
    Color, FieldVariant, Filter, FilterQuery, Placement, SelectionMode, Sensitivity, Size,
};
use crate::theme::IconName;

use super::{
    ActionFn, apply_field_trigger_shell, apply_overlay_surface, close_button_el, make_action_fn,
    make_action_fn_tx, separator_line, to_kit_placement,
};

type SelectionFn = Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>;

/// One selectable option inside an [`Autocomplete`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutocompleteOption {
    value: String,
    label: String,
    description: Option<String>,
    icon: Option<IconName>,
    disabled: bool,
}

impl AutocompleteOption {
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

    /// Sets secondary helper text shown below the label and searched by the filter.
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

/// Trigger-button picker opening an anchored popover with an embedded search
/// filter input and filterable listbox (single or multiple selection).
pub struct Autocomplete<'a> {
    key: String,
    query: &'a TextEdit,
    label: Option<String>,
    placeholder: String,
    search_placeholder: String,
    empty_message: String,
    description: Option<String>,
    error_message: Option<String>,
    options: Vec<AutocompleteOption>,
    selected_keys: Vec<String>,
    selection_mode: SelectionMode,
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
    is_required: bool,
    on_edit: Option<EditLens>,
    on_change: Option<TxHandler>,
    on_clear: Option<TxHandler>,
    on_toggle: Option<TxHandler>,
    on_close: Option<TxHandler>,
    on_select: Option<ActionFn>,
    on_selection_change: Option<SelectionFn>,
}

impl<'a> Autocomplete<'a> {
    /// Creates a closed autocomplete keyed `key` reading its filter input from `query`.
    pub fn new(key: impl Into<String>, query: &'a TextEdit) -> Self {
        Self {
            key: key.into(),
            query,
            label: None,
            placeholder: "Select an option".to_owned(),
            search_placeholder: "Search…".to_owned(),
            empty_message: "No matching options".to_owned(),
            description: None,
            error_message: None,
            options: Vec::new(),
            selected_keys: Vec::new(),
            selection_mode: SelectionMode::Single,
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
            is_required: false,
            on_edit: None,
            on_change: None,
            on_clear: None,
            on_toggle: None,
            on_close: None,
            on_select: None,
            on_selection_change: None,
        }
    }

    /// Sets the visible label above the trigger (also used as accessible name).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets placeholder text shown on the trigger when nothing is selected.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets placeholder text inside the embedded popover search input.
    pub fn search_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }

    /// Sets the empty-state message shown when no options match the search query.
    pub fn empty_message(mut self, message: impl Into<String>) -> Self {
        self.empty_message = message.into();
        self
    }

    /// Sets helper description text below the trigger.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets validation error text displayed when [`Self::invalid`] is `true`.
    pub fn error_message(mut self, message: impl Into<String>) -> Self {
        self.error_message = nonblank(message);
        self
    }

    /// Appends one option to the filterable list.
    pub fn option(mut self, option: AutocompleteOption) -> Self {
        self.options.push(option);
        self
    }

    /// Appends multiple options to the filterable list.
    pub fn options(mut self, options: impl IntoIterator<Item = AutocompleteOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Selects a single option value (or clears selection when `None`).
    pub fn selected(mut self, value: Option<impl Into<String>>) -> Self {
        self.selected_keys = value.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the selected option keys (used for single or multiple selection).
    pub fn selected_keys(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.selected_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the [`SelectionMode`] (`Single` by default; `Multiple` toggles items and stays open).
    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Controls whether the search popover is mounted into `layer`.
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

    /// Sets preferred popover placement relative to the trigger.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the gap between trigger and popover in points (default `6.0`).
    pub fn gutter(mut self, gutter: f32) -> Self {
        self.gutter = gutter;
        self
    }

    /// Fixes the trigger width in points (default `256.0`).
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

    /// Sets the maximum scrollable height of the filtered option list (default `240.0`).
    pub fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 {
            self.max_height = height;
        }
        self
    }

    /// Disables the trigger and keeps the popover closed.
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

    /// Binds edits from the embedded search input to the app's [`TextEdit`] field.
    pub fn on_edit<S: 'static>(
        mut self,
        lens: impl for<'s> Fn(&'s mut S) -> &'s mut TextEdit + 'static,
    ) -> Self {
        self.on_edit = Some(EditLens::new(lens));
        self
    }

    /// Called after each embedded search input text change.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_change = Some(TxHandler::new(f));
        self
    }

    /// Called when the trailing clear button inside the search input is pressed.
    pub fn on_clear<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_clear_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Installs a pre-erased clear [`TxHandler`].
    pub fn on_clear_handler(mut self, handler: TxHandler) -> Self {
        self.on_clear = Some(handler);
        self
    }

    /// Called when the trigger button is pressed to toggle the popover.
    pub fn on_toggle<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Installs a pre-erased toggle [`TxHandler`].
    pub fn on_toggle_handler(mut self, handler: TxHandler) -> Self {
        self.on_toggle = Some(handler);
        self
    }

    /// Called when the popover dismisses via outside click, `Escape`, or single-select pick.
    pub fn on_close<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Installs a pre-erased close [`TxHandler`].
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    /// Called with `(state, option_value)` when an enabled option is activated.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_select = Some(make_action_fn(f));
        self
    }

    /// Called with `(state, option_value, tx)` when an enabled option is activated.
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(make_action_fn_tx(f));
        self
    }

    /// Called with `(state, next_selected_keys)` whenever selection changes.
    pub fn on_selection_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String]) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(move |state, keys, _tx| {
            if let Some(s) = state.cast::<S>() {
                f(s, keys);
            }
        }));
        self
    }

    /// Called with `(state, next_selected_keys, tx)` whenever selection changes.
    pub fn on_selection_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(move |state, keys, tx| {
            if let Some(s) = state.cast::<S>() {
                f(s, keys, tx);
            }
        }));
        self
    }

    /// Mounts the search popover into `layer` when open and returns the trigger element.
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        let theme = hero_tokens(k).theme.clone();
        let trig_key = trigger_key(&self.key);
        let panel_key = content_key(&self.key);
        let is_open = self.open && !self.disabled;
        let height = control_height(self.size);
        let icon_size = control_icon_size(self.size);
        let gap = control_gap(self.size);
        let font = control_font(k, self.size);
        let field_radius = theme.layout.capped(theme.layout.field_radius);
        let menu_radius = theme.layout.capped(theme.layout.radius_xl());
        let row_radius = theme.layout.capped(theme.layout.radius_lg());
        let resolved_w = self.width.unwrap_or(256.0);

        let selected = SelectedKeys::new(self.selected_keys.iter().map(String::as_str));
        let selected_labels: Vec<&str> = self
            .options
            .iter()
            .filter(|opt| selected.contains(&opt.value))
            .map(|opt| opt.label.as_str())
            .collect();
        let has_selection = !selected_labels.is_empty();
        let display_text = if has_selection {
            selected_labels.join(", ")
        } else {
            self.placeholder.clone()
        };
        let display_color = if has_selection {
            theme.colors.field.foreground
        } else {
            theme.colors.field.placeholder
        };

        let chevron_icon = if is_open {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        };
        let mut trigger_btn = row()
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
        trigger_btn = if self.full_width {
            trigger_btn.w_full().shrink().min_w(0.0)
        } else {
            trigger_btn.w(resolved_w)
        };
        if is_open {
            trigger_btn = trigger_btn.controls(panel_key.clone());
        }
        if self.selection_mode == SelectionMode::Single
            && let Some(first_key) = self.selected_keys.first()
            && let Some(opt) = self.options.iter().find(|opt| &opt.value == first_key)
            && let Some(ic) = opt.icon
        {
            trigger_btn = trigger_btn.child(
                icon(ic.to_rune_icon(), icon_size)
                    .color(theme.colors.muted)
                    .a11y_hidden(),
            );
        }
        trigger_btn = trigger_btn
            .child(
                text(display_text)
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
        trigger_btn = apply_field_trigger_shell(
            k,
            &theme,
            trigger_btn,
            self.variant,
            field_radius,
            is_open,
            self.invalid && !self.disabled,
        );
        if self.disabled {
            trigger_btn = disabled_opacity(k, trigger_btn.disabled(true), true);
        } else {
            trigger_btn = trigger_btn
                .focusable(true)
                .cursor(theme.layout.cursor_interactive);
            trigger_btn = apply_focus_ring(k, trigger_btn, field_radius, false);
            if let Some(toggle) = self.on_toggle {
                trigger_btn = trigger_btn.on_press(toggle);
            }
        }

        let anchor = anchor_trigger(trig_key.clone(), Some(trigger_btn));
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

        let popup_w = rune::memo::layout_with(&trig_key, |r| {
            if r[2].is_finite() && r[2] > 0.0 {
                r[2].to_bits()
            } else {
                0
            }
        })
        .filter(|&bits| bits != 0)
        .map_or(resolved_w, f32::from_bits);

        let mut search_input = text_input(self.query, k.ty.ui)
            .key(format!("{}-search", self.key))
            .single_line()
            .autofocus()
            .label("Filter options")
            .color(theme.colors.overlay.foreground)
            .placeholder(self.search_placeholder, theme.colors.field.placeholder)
            .caret(theme.colors.overlay.foreground, k.selection())
            .grow(1.0)
            .shrink()
            .min_w(0.0);
        if let Some(lens) = self.on_edit {
            search_input = search_input.on_edit_handler(lens);
        }
        if let Some(change) = self.on_change {
            search_input = search_input.on_input_change_handler(change);
        }
        if let Some(ref close) = self.on_close {
            search_input = search_input.on_escape_handler(close.clone());
        }

        let mut search_row = row()
            .key(format!("{}-search-row", self.key))
            .w_full()
            .px(10.0)
            .py(8.0)
            .gap(8.0)
            .items_center()
            .child(
                icon(IconName::Search.to_rune_icon(), 16.0)
                    .color(theme.colors.muted)
                    .a11y_hidden(),
            )
            .child(search_input);
        if !self.query.text.is_empty() && self.on_clear.is_some() {
            search_row = search_row.child(close_button_el(
                k,
                &format!("{}-clear", self.key),
                "Clear search",
                self.on_clear,
            ));
        }

        let query = Filter::new(self.sensitivity).query(&self.query.text);
        let filtered: Vec<&AutocompleteOption> = self
            .options
            .iter()
            .filter(|opt| opt.matches_query(&query))
            .collect();

        let mut rows = col().w_full().padding(6.0).gap(2.0).items_stretch();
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
            let selection_mode = self.selection_mode;
            let current: Rc<[String]> = self.selected_keys.as_slice().into();
            for opt in filtered {
                let is_selected = selected.contains(&opt.value);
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
                if is_selected && selection_mode != SelectionMode::None {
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
                            .opacity(if is_selected && selection_mode != SelectionMode::None {
                                1.0
                            } else {
                                0.0
                            })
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
                    let current = Rc::clone(&current);
                    let on_select = self.on_select.clone();
                    let on_selection_change = self.on_selection_change.clone();
                    let on_close = (selection_mode == SelectionMode::Single)
                        .then(|| self.on_close.clone())
                        .flatten();
                    opt_row = opt_row.on_press(TxHandler::from_erased(move |mut state, tx| {
                        if selection_mode == SelectionMode::None {
                            return;
                        }
                        let next = match selection_mode {
                            SelectionMode::None => return,
                            SelectionMode::Single => vec![val.clone()],
                            SelectionMode::Multiple => {
                                let mut next = current.to_vec();
                                if let Some(pos) = next.iter().position(|k| k == &val) {
                                    next.remove(pos);
                                } else {
                                    next.push(val.clone());
                                }
                                next
                            }
                        };
                        if let Some(ref cb) = on_select {
                            cb(state.reborrow(), &val, tx);
                        }
                        if let Some(ref cb) = on_selection_change {
                            cb(state.reborrow(), &next, tx);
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
            .role("listbox")
            .w_full()
            .max_h(self.max_height)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            });
        let popover_body = col()
            .w(popup_w)
            .shrink()
            .min_h(0.0)
            .child(search_row)
            .child(separator_line(&theme))
            .child(listbox);
        let mut surface = apply_overlay_surface(k, popover_body, menu_radius)
            .key(panel_key)
            .role("dialog")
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
