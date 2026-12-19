//! HeroUI v3 `Fieldset` layout primitives (`Fieldset`, `FieldsetLegend`,
//! `FieldsetDescription`, `FieldsetFieldGroup`, and `FieldsetActions`) matching
//! HeroGPUI `field.rs:270-458`.

use crate::components::common::{hero_tokens, nonblank};
use rune::{El, TextStyle, col, row, text};
use rune_kit::Kit;

/// A semantic fieldset container (`role="group"`) grouping related form
/// controls, legend caption, description, and action buttons.
pub struct Fieldset {
    key: Option<String>,
    label: Option<String>,
    gap: f32,
    surface: bool,
    is_disabled: bool,
    children: Vec<El>,
}

impl Fieldset {
    /// Creates an empty plain fieldset with HeroUI v3's `24 pt` section gap.
    pub fn new() -> Self {
        Self {
            key: None,
            label: None,
            gap: 24.0,
            surface: false,
            is_disabled: false,
            children: Vec::new(),
        }
    }

    /// Sets an explicit element key on the fieldset root (blank keys are ignored).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the accessible group name (`aria-label`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets vertical spacing in logical points between top-level sections (default `24.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Renders the fieldset inside a rounded padded surface card when `true`.
    pub fn surface(mut self, surface: bool) -> Self {
        self.surface = surface;
        self
    }

    /// Marks the fieldset disabled (`aria-disabled` and reduced opacity).
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Appends a child element (typically legend, field group, or actions row).
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements to the fieldset.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the fieldset element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let mut root = col()
            .role("group")
            .w_full()
            .gap(self.gap)
            .items_start()
            .disabled(self.is_disabled)
            .children(self.children);

        if let Some(key) = self.key {
            root = root.key(key);
        }
        if let Some(label) = self.label {
            root = root.label(label);
        }
        if self.surface {
            let radius = theme.layout.capped(theme.layout.radius_xl());
            root = root
                .padding(20.0)
                .radius(radius)
                .fill(theme.colors.surface.background);
            if theme.layout.surface_shadow.is_empty() {
                root = root
                    .border_layout()
                    .border(theme.layout.border_width, theme.colors.border);
            } else {
                root = k.elevate(root, &theme.layout.surface_shadow);
            }
        }
        if self.is_disabled {
            root = crate::components::common::disabled_opacity(k, root, true);
        }
        root
    }
}

impl Default for Fieldset {
    fn default() -> Self {
        Self::new()
    }
}

/// Caption heading for a [`Fieldset`] (`16 pt / 24 pt`, weight `500`).
pub struct FieldsetLegend {
    key: Option<String>,
    text: String,
}

impl FieldsetLegend {
    /// Creates a fieldset legend displaying `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            key: None,
            text: text.into(),
        }
    }

    /// Sets an explicit element key on the legend text.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Builds the legend element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let style = TextStyle::new(16.0, 500.0).lh(24.0);
        let mut out = text(self.text)
            .font(style)
            .color(tokens.theme.colors.foreground)
            .wrap();
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

/// Supporting description copy for a [`Fieldset`].
pub struct FieldsetDescription {
    key: Option<String>,
    text: String,
}

impl FieldsetDescription {
    /// Creates a fieldset description displaying `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            key: None,
            text: text.into(),
        }
    }

    /// Sets an explicit element key on the description text.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Builds the description element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let mut out = text(self.text)
            .font(k.ty.small)
            .color(tokens.theme.colors.muted)
            .wrap();
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

/// Vertical stack for grouped fields inside a [`Fieldset`] (default `16 pt` gap).
pub struct FieldsetFieldGroup {
    key: Option<String>,
    gap: f32,
    children: Vec<El>,
}

impl FieldsetFieldGroup {
    /// Creates an empty field group with `16 pt` vertical spacing.
    pub fn new() -> Self {
        Self {
            key: None,
            gap: 16.0,
            children: Vec::new(),
        }
    }

    /// Sets an explicit element key on the group container.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the vertical spacing in logical points between fields (default `16.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Appends a field child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple field child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the field group element.
    pub fn build(self, _k: &Kit) -> El {
        let mut out = col().w_full().gap(self.gap).children(self.children);
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

impl Default for FieldsetFieldGroup {
    fn default() -> Self {
        Self::new()
    }
}

/// Trailing horizontal row for submit/cancel buttons inside a [`Fieldset`]
/// (`gap: 8 pt`, `pt: 4 pt`).
pub struct FieldsetActions {
    key: Option<String>,
    gap: f32,
    children: Vec<El>,
}

impl FieldsetActions {
    /// Creates an empty actions row with `8 pt` spacing.
    pub fn new() -> Self {
        Self {
            key: None,
            gap: 8.0,
            children: Vec::new(),
        }
    }

    /// Sets an explicit element key on the actions row.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the horizontal spacing in logical points between actions (default `8.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Appends an action control (typically a `Button`).
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple action controls.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the actions row element.
    pub fn build(self, _k: &Kit) -> El {
        let mut out = row()
            .w_full()
            .pt(4.0)
            .gap(self.gap)
            .center_y()
            .children(self.children);
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

impl Default for FieldsetActions {
    fn default() -> Self {
        Self::new()
    }
}
