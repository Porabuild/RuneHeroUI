//! HeroUI v3 `Checkbox`, `CheckboxItem`, and `CheckboxGroup` wrapping
//! `rune_kit::Checkbox` with semantic `Color`, `Size`, indeterminate, and
//! invalid states.

use crate::core::{Color, Size};
use rune::{El, Icon, Orientation, Tx, col, row, text};
use rune_kit::{CheckboxColors, CheckboxMetrics, Kit, State};

use crate::components::common::{control_font, hero_tokens, nonblank, scoped_key};
use crate::components::forms::{active_role_fg, active_role_fill, danger_ink};

type CheckboxOp = Box<dyn FnOnce(rune_kit::Checkbox, bool) -> rune_kit::Checkbox>;

fn checkbox_size_metrics(size: Size) -> (f32, f32, f32) {
    // (box_side, gap, label_line_height) — matches HeroUI v3 `size-4` (16pt) Md
    // with 12pt control-to-label gap.
    match size {
        Size::Sm => (14.0, 10.0, 18.0),
        Size::Md => (16.0, 12.0, 20.0),
        Size::Lg => (18.0, 12.0, 24.0),
    }
}

/// A HeroUI v3 checkbox wrapping [`rune_kit::Checkbox`] with semantic role
/// colors, sizing, indeterminate dash, and invalid border styling.
pub struct Checkbox {
    key: Option<String>,
    is_selected: bool,
    is_indeterminate: bool,
    is_invalid: bool,
    color: Color,
    size: Size,
    label: Option<String>,
    hide_label: bool,
    description: Option<String>,
    icon: Option<&'static Icon>,
    state: State,
    wrap: bool,
    ops: Vec<CheckboxOp>,
}

impl Checkbox {
    /// Creates a checkbox reflecting `is_selected`.
    pub fn new(is_selected: bool) -> Self {
        Self {
            key: None,
            is_selected,
            is_indeterminate: false,
            is_invalid: false,
            color: Color::Accent,
            size: Size::Md,
            label: None,
            hide_label: false,
            description: None,
            icon: None,
            state: State::Rest,
            wrap: false,
            ops: Vec::new(),
        }
    }

    /// Sets an explicit element key on the checkbox root (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the checked state.
    pub fn is_selected(mut self, selected: bool) -> Self {
        self.is_selected = selected;
        self
    }

    /// Displays the checkbox in an indeterminate (`mixed`) state.
    pub fn is_indeterminate(mut self, indeterminate: bool) -> Self {
        self.is_indeterminate = indeterminate;
        self
    }

    /// Marks the checkbox invalid (`aria-invalid` and danger border ring).
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self
    }

    /// Sets the checked fill color role (default [`Color::Accent`]).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the visible and accessible label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Keeps [`Self::label`] for accessibility while hiding it visually.
    pub fn hide_label(mut self) -> Self {
        self.hide_label = true;
        self
    }

    /// Sets optional secondary description text.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Replaces the check mark icon glyph.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Wraps long label text at word boundaries.
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// Forces a visual state (`State::Rest` uses live interaction).
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Disables the checkbox, dimming it and dropping toggle handlers.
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

    /// Called when the user toggles the checkbox.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.ops.push(Box::new(move |cb, _| cb.on_toggle(f)));
        self
    }

    /// [`Self::on_toggle`] with access to [`Tx`].
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.ops.push(Box::new(move |cb, _| cb.on_toggle_tx(f)));
        self
    }

    /// Convenience callback receiving the next selected boolean (`!is_selected`).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.ops.push(Box::new(move |cb, current| {
            let next = !current;
            cb.on_toggle(move |s: &mut S| f(s, next))
        }));
        self
    }

    /// Builds the checkbox element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.state == State::Disabled;
        let (box_side, gap, label_lh) = checkbox_size_metrics(self.size);
        let fill = active_role_fill(theme, self.color);
        let mark = active_role_fg(theme, self.color);
        let on = self.is_selected || self.is_indeterminate;
        let checked_fill = match self.state {
            State::Hover => crate::core::mix_oklab(fill, crate::theme::white(), 0.14),
            State::Pressed => crate::core::mix_oklab(fill, rune::Color::BLACK, 0.24),
            _ => fill,
        };
        let unchecked_base_fill = if theme.is_dark() {
            theme.colors.default.color
        } else {
            theme.colors.field.background
        };
        let unchecked_fill = match self.state {
            State::Hover => {
                crate::core::mix_oklab(unchecked_base_fill, theme.colors.foreground, 0.08)
            }
            State::Pressed => {
                crate::core::mix_oklab(unchecked_base_fill, theme.colors.foreground, 0.18)
            }
            _ => unchecked_base_fill,
        };
        let border_color = if self.is_invalid && !disabled {
            danger_ink(theme)
        } else if theme.is_dark() {
            theme.colors.border_tertiary()
        } else {
            theme.colors.border_secondary()
        };

        let mut themed = k.clone();
        themed.c.std_text = theme.colors.foreground;
        themed.c.text_muted = theme.colors.muted;
        themed.c.text_faint = theme.colors.muted;
        if self.state == State::Hover {
            themed.c.hover = rune::Color::TRANSPARENT;
        }
        themed.c.border_focus = if self.is_invalid {
            danger_ink(theme)
        } else {
            theme.colors.focus
        };
        if disabled {
            if on {
                themed.c.surface_disabled = checked_fill;
                themed.c.border_disabled = checked_fill;
                themed.c.std_icon = mark;
            } else {
                themed.c.surface_disabled = unchecked_fill;
                themed.c.border_disabled = border_color;
                themed.c.std_icon = mark;
            }
        }
        themed.metrics.checkbox = Some(CheckboxColors {
            fill: checked_fill,
            border: if self.is_invalid && !disabled {
                danger_ink(theme)
            } else if on {
                checked_fill
            } else {
                fill
            },
            mark,
            unchecked_fill: Some(unchecked_fill),
            unchecked_border: Some(border_color),
            size: box_side,
            radius: theme.layout.capped(theme.layout.radius_md()),
            border_width: if self.is_invalid && !disabled {
                crate::components::forms::INVALID_BORDER_WIDTH
            } else {
                theme.layout.border_width
            },
        });
        themed.metrics.checkbox_metrics = Some(CheckboxMetrics {
            gap,
            text_gap: 4.0,
            label_line_height: label_lh,
            description_line_height: 16.0,
        });

        let mut cb = rune_kit::Checkbox::new(self.is_selected)
            .indeterminate(self.is_indeterminate)
            .state(self.state);
        for op in self.ops {
            cb = op(cb, self.is_selected);
        }
        let has_desc = self.description.as_deref().is_some_and(|d| !d.is_empty());
        let visible_label = self
            .label
            .as_deref()
            .filter(|l| !self.hide_label && !l.is_empty());
        if let Some(label) = &self.label {
            cb = cb.label(label.clone());
        }
        if self.hide_label {
            cb = cb.hide_label();
        }
        if let Some(desc) = &self.description {
            cb = cb.description(desc.clone());
        }
        // `rune_kit::Checkbox` paints descriptions with `std_text`; supply custom
        // visual content when a description is present so it renders in `muted`.
        if has_desc && let Some(desc) = self.description.as_deref() {
            let mut copy = col().gap(4.0).shrink().min_w(0.0);
            if let Some(lbl) = visible_label {
                let mut l_el = text(lbl)
                    .key("label")
                    .font(rune::TextStyle {
                        weight: 500.0,
                        line_height: label_lh,
                        ..control_font(k, self.size)
                    })
                    .color(theme.colors.foreground);
                if self.wrap {
                    l_el = l_el.wrap();
                }
                copy = copy.child(l_el);
            }
            copy = copy.child(
                text(desc)
                    .key("description")
                    .font(k.ty.small)
                    .color(theme.colors.muted)
                    .wrap(),
            );
            cb = cb.content(copy);
        }
        if let Some(icon) = self.icon {
            cb = cb.icon(icon);
        }
        if self.wrap {
            cb = cb.wrap();
        }
        let mut el = cb.build(&themed);
        if disabled {
            el = crate::components::common::disabled_opacity(k, el, true);
        } else {
            el = el.press_scale(0.97).press_scale_snap_reduced_motion(true);
        }
        if self.is_invalid {
            el = el.invalid(true);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// An item builder used inside [`CheckboxGroup`].
pub struct CheckboxItem {
    key: Option<String>,
    label: String,
    description: Option<String>,
    is_selected: bool,
    is_indeterminate: bool,
    is_disabled: bool,
    ops: Vec<CheckboxOp>,
}

impl CheckboxItem {
    /// Creates a checkbox item with visible `label` and checked state `is_selected`.
    pub fn new(label: impl Into<String>, is_selected: bool) -> Self {
        Self {
            key: None,
            label: label.into(),
            description: None,
            is_selected,
            is_indeterminate: false,
            is_disabled: false,
            ops: Vec::new(),
        }
    }

    /// Sets an explicit element key for this item (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets optional secondary description text.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Displays this item in an indeterminate state.
    pub fn is_indeterminate(mut self, indeterminate: bool) -> Self {
        self.is_indeterminate = indeterminate;
        self
    }

    /// Disables this individual item.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Called when this item is toggled.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.ops.push(Box::new(move |cb, _| cb.on_toggle(f)));
        self
    }

    /// [`Self::on_toggle`] with access to [`Tx`].
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.ops.push(Box::new(move |cb, _| cb.on_toggle_tx(f)));
        self
    }

    /// Convenience callback receiving the next selected boolean (`!is_selected`).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.ops.push(Box::new(move |cb, current| {
            let next = !current;
            cb.on_toggle(move |s: &mut S| f(s, next))
        }));
        self
    }
}

/// A labelled group of [`CheckboxItem`] controls supporting vertical or
/// horizontal layout, shared color/size/disabled/invalid propagation, and
/// accessible group semantics.
pub struct CheckboxGroup {
    key: Option<String>,
    label: Option<String>,
    description: Option<String>,
    error_message: Option<String>,
    orientation: Orientation,
    color: Color,
    size: Size,
    is_disabled: bool,
    is_invalid: bool,
    items: Vec<CheckboxItem>,
}

impl CheckboxGroup {
    /// Creates an empty vertical checkbox group.
    pub fn new() -> Self {
        Self {
            key: None,
            label: None,
            description: None,
            error_message: None,
            orientation: Orientation::Vertical,
            color: Color::Accent,
            size: Size::Md,
            is_disabled: false,
            is_invalid: false,
            items: Vec::new(),
        }
    }

    /// Sets an explicit element key on the group container (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the group label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets optional help description text below the group label.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets a validation error message (marks the group invalid).
    pub fn error_message(mut self, message: impl Into<String>) -> Self {
        self.error_message = nonblank(message);
        self
    }

    /// Sets layout orientation (`Vertical` or `Horizontal`).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Lays items out horizontally.
    pub fn horizontal(mut self) -> Self {
        self.orientation = Orientation::Horizontal;
        self
    }

    /// Sets the shared active color role for items.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the shared HeroUI size scale for items.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Disables every item in the group.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Marks the group and its items invalid.
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self
    }

    /// Appends a [`CheckboxItem`] to the group.
    pub fn item(mut self, item: CheckboxItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`CheckboxItem`]s to the group.
    pub fn items(mut self, items: impl IntoIterator<Item = CheckboxItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Builds the checkbox group element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let invalid = self.is_invalid || self.error_message.is_some();
        let base_key = self.key.as_deref().unwrap_or("checkbox-group");

        let mut root = col()
            .role("group")
            .orientation(self.orientation)
            .gap(16.0)
            .items_start();
        if let Some(key) = &self.key {
            root = root.key(key.clone());
        }
        if let Some(label) = &self.label {
            root = root.label(label.clone());
            root = root.child(
                text(label.clone())
                    .key("label")
                    .font(rune::TextStyle {
                        weight: 500.0,
                        ..control_font(k, self.size)
                    })
                    .color(theme.colors.foreground)
                    .a11y_hidden(),
            );
        }
        if let Some(desc) = &self.description {
            root = root.description(desc.clone());
            root = root.child(
                text(desc.clone())
                    .key("description")
                    .font(k.ty.small)
                    .color(theme.colors.muted)
                    .wrap()
                    .a11y_hidden(),
            );
        }
        if invalid {
            root = root.invalid(true);
        }

        let mut list = match self.orientation {
            Orientation::Horizontal => row().key("items").gap(16.0).flex_wrap().center_y(),
            Orientation::Vertical => col().key("items").gap(16.0).items_start(),
        };
        for (idx, item) in self.items.into_iter().enumerate() {
            let item_key = item
                .key
                .unwrap_or_else(|| scoped_key(base_key, &format!("item{idx}")));
            let mut cb = Checkbox {
                key: Some(item_key),
                is_selected: item.is_selected,
                is_indeterminate: item.is_indeterminate,
                is_invalid: invalid,
                color: self.color,
                size: self.size,
                label: Some(item.label),
                hide_label: false,
                description: item.description,
                icon: None,
                state: if self.is_disabled || item.is_disabled {
                    State::Disabled
                } else {
                    State::Rest
                },
                wrap: false,
                ops: item.ops,
            };
            if self.is_disabled || item.is_disabled {
                cb = cb.is_disabled(true);
            }
            list = list.child(cb.build(k));
        }
        root = root.child(list);

        if let Some(err) = self.error_message {
            root = root.child(rune_headless::TextField::error_live_region(
                text(err)
                    .key("error")
                    .font(k.ty.small_medium)
                    .color(danger_ink(theme))
                    .wrap(),
            ));
        }
        root
    }
}

impl Default for CheckboxGroup {
    fn default() -> Self {
        Self::new()
    }
}
