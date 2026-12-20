//! HeroUI v3 `RadioGroup` and `RadioItem` wrapping `rune_kit::RadioGroup` and
//! `rune_kit::RadioItem` with HeroUI `Orientation`, `Color`, `Size`, and invalid
//! state styling.

use crate::core::{Color, Size};
use rune::{El, Orientation, Tx};
use rune_kit::{Kit, RadioLook, State};

use crate::components::common::{hero_tokens, nonblank};
use crate::components::forms::{active_role_fg, active_role_fill, danger_ink};

fn radio_dimensions(size: Size) -> (f32, f32) {
    // (outer_diameter, inner_dot_diameter) — matches HeroGPUI `radio_group.rs:129-131`.
    match size {
        Size::Sm => (14.0, 5.0),
        Size::Md => (16.0, 6.0),
        Size::Lg => (18.0, 7.0),
    }
}

/// One radio option inside a [`RadioGroup`], wrapping [`rune_kit::RadioItem`].
pub struct RadioItem {
    inner: rune_kit::RadioItem,
}

impl RadioItem {
    /// Creates a radio option with visible `label` and selected state `is_selected`.
    pub fn new(label: impl Into<String>, is_selected: bool) -> Self {
        Self {
            inner: rune_kit::RadioItem::new(label, is_selected),
        }
    }

    /// Sets an explicit element key for this radio option.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.inner = self.inner.key(key);
        self
    }

    /// Sets optional secondary description text for this radio option.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.inner = self.inner.description(description);
        self
    }

    /// Keeps the label for accessibility while hiding it visually.
    pub fn hide_label(mut self) -> Self {
        self.inner = self.inner.hide_label();
        self
    }

    /// Forces a visual state (`State::Rest` uses live interaction).
    pub fn state(mut self, state: State) -> Self {
        self.inner = self.inner.state(state);
        self
    }

    /// Disables this radio option.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Called when the user selects this radio option.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.inner = self.inner.on_select(f);
        self
    }

    /// [`Self::on_select`] with access to [`Tx`].
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_select_tx(f);
        self
    }

    /// Builds this option standalone using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        self.inner.build(k)
    }
}

/// A HeroUI v3 radio group wrapping [`rune_kit::RadioGroup`] with semantic
/// `Color`, `Size`, `Orientation`, and invalid styling.
pub struct RadioGroup {
    key: Option<String>,
    label: Option<String>,
    description: Option<String>,
    hide_label: bool,
    orientation: Orientation,
    color: Color,
    size: Size,
    gap: Option<f32>,
    is_disabled: bool,
    is_invalid: bool,
    items: Vec<RadioItem>,
}

impl RadioGroup {
    /// Creates an empty vertical radio group.
    pub fn new() -> Self {
        Self {
            key: None,
            label: None,
            description: None,
            hide_label: false,
            orientation: Orientation::Vertical,
            color: Color::Accent,
            size: Size::Md,
            gap: None,
            is_disabled: false,
            is_invalid: false,
            items: Vec::new(),
        }
    }

    /// Sets an explicit element key on the outer `radiogroup` container.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the group label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets optional help description text for the group.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Keeps [`Self::label`] for accessibility while hiding it visually.
    pub fn hide_label(mut self) -> Self {
        self.hide_label = true;
        self
    }

    /// Sets layout direction and `aria-orientation` (`Vertical` or `Horizontal`).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Convenience alias for `.orientation(Orientation::Horizontal)`.
    pub fn horizontal(mut self) -> Self {
        self.orientation = Orientation::Horizontal;
        self
    }

    /// Sets spacing in logical points between radio options.
    pub fn gap(mut self, points: f32) -> Self {
        self.gap = Some(points);
        self
    }

    /// Sets the selected radio dot/ring color role (default [`Color::Accent`]).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the HeroUI size scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Disables the entire radio group and all of its items.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Alias for [`Self::is_disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        self.is_disabled(disabled)
    }

    /// Marks the radio group invalid (`aria-invalid` and danger styling).
    pub fn is_invalid(mut self, invalid: bool) -> Self {
        self.is_invalid = invalid;
        self
    }

    /// Alias for [`Self::is_invalid`].
    pub fn invalid(self, invalid: bool) -> Self {
        self.is_invalid(invalid)
    }

    /// Appends a [`RadioItem`] option to the group.
    pub fn item(mut self, item: RadioItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`RadioItem`] options to the group.
    pub fn items(mut self, items: impl IntoIterator<Item = RadioItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Builds the radio group element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let (outer, dot) = radio_dimensions(self.size);
        let fill = active_role_fill(theme, self.color);
        let dot_fill = active_role_fg(theme, self.color);

        let mut themed = k.clone();
        themed.c.bg_accent = fill;
        themed.c.text_base = theme.colors.foreground;
        themed.c.text_faint = theme.colors.muted;
        themed.c.text_muted = theme.colors.muted;
        themed.c.danger.fg = danger_ink(theme);
        themed.c.danger.bg =
            rune::theme::for_blend(theme.colors.danger.soft(), theme.colors.surface.background);
        themed.c.border_focus = if self.is_invalid {
            danger_ink(theme)
        } else {
            theme.colors.focus
        };
        themed.ty.ui = rune::TextStyle {
            weight: 500.0,
            ..crate::components::common::control_font(k, self.size)
        };
        let unchecked_fill = if theme.is_dark() {
            theme.colors.default.color
        } else {
            theme.colors.field.background
        };
        let unchecked_border = if self.is_invalid && !self.is_disabled {
            danger_ink(theme)
        } else if theme.is_dark() {
            theme.colors.border_tertiary()
        } else {
            theme.colors.border_secondary()
        };
        themed.metrics.radio_look = Some(RadioLook {
            size: outer,
            dot_size: dot,
            border_width: if self.is_invalid && !self.is_disabled {
                crate::components::forms::INVALID_BORDER_WIDTH
            } else {
                theme.layout.border_width
            },
            unchecked_fill: Some(unchecked_fill),
            unchecked_border: Some(unchecked_border),
            checked_fill: Some(fill),
            checked_border: Some(fill),
            dot_fill: Some(dot_fill),
            ..RadioLook::flat(&themed)
        });

        let show_label = !self.hide_label && self.label.as_deref().is_some_and(|l| !l.is_empty());
        let show_desc = self.description.as_deref().is_some_and(|d| !d.is_empty());
        let header_label = show_label.then(|| self.label.clone()).flatten();
        let header_desc = show_desc.then(|| self.description.clone()).flatten();

        let mut group = rune_kit::RadioGroup::new()
            .orientation(self.orientation)
            .disabled(self.is_disabled)
            .invalid(self.is_invalid)
            .hide_label()
            .hide_description()
            .gap(self.gap.unwrap_or(16.0));
        if let Some(key) = self.key {
            group = group.key(key);
        }
        if let Some(label) = self.label {
            group = group.label(label);
        }
        if let Some(desc) = self.description {
            group = group.description(desc);
        }
        for item in self.items {
            group = group.item(item.inner);
        }
        let mut group_el = group.build(&themed);
        if self.is_invalid {
            group_el = group_el.invalid(true);
        }

        if header_label.is_none() && header_desc.is_none() {
            return group_el;
        }

        let mut wrapper = rune::col().gap(12.0).items_start();
        if header_label.is_some() || header_desc.is_some() {
            let mut header = rune::col().gap(2.0).items_start().a11y_hidden();
            if let Some(label) = header_label {
                header = header.child(
                    rune::text(label)
                        .key("label")
                        .font(rune::TextStyle {
                            weight: 500.0,
                            ..crate::components::common::control_font(k, self.size)
                        })
                        .color(if self.is_disabled {
                            theme.colors.muted
                        } else {
                            theme.colors.foreground
                        }),
                );
            }
            if let Some(desc) = header_desc {
                header = header.child(
                    rune::text(desc)
                        .key("description")
                        .font(k.ty.small)
                        .color(theme.colors.muted)
                        .wrap(),
                );
            }
            wrapper = wrapper.child(header);
        }
        wrapper.child(group_el)
    }
}

impl Default for RadioGroup {
    fn default() -> Self {
        Self::new()
    }
}
