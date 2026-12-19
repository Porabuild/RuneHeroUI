//! HeroUI v3 `Toolbar` and `ToolbarSeparator` with roving arrow-key navigation.

use crate::core::Orientation;
use rune::{El, FocusGroupAxis, col, el, row};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

use super::{apply_opt_key, to_rune_orientation};

/// Divider rule rendered inside a [`Toolbar`], crossed relative to the toolbar's axis.
pub struct ToolbarSeparator {
    key: Option<String>,
    orientation: Orientation,
    length: f32,
}

impl Default for ToolbarSeparator {
    fn default() -> Self {
        Self::new()
    }
}

impl ToolbarSeparator {
    /// Creates a vertical `16 pt` hairline divider (matching a horizontal [`Toolbar`]).
    pub fn new() -> Self {
        Self {
            key: None,
            orientation: Orientation::Vertical,
            length: 16.0,
        }
    }

    /// Sets the element key attached to the separator element.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets whether the divider draws vertically or horizontally.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the divider length along its own axis in logical points (default `16.0`).
    pub fn length(mut self, length: f32) -> Self {
        self.length = length.max(0.0);
        self
    }

    /// Builds the toolbar divider element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let thickness = theme.layout.border_width.max(1.0);
        let line = if self.orientation.is_horizontal() {
            el().w(self.length).h(thickness)
        } else {
            el().w(thickness).h(self.length)
        }
        .fill(theme.colors.separator)
        .radius(thickness * 0.5)
        .self_center()
        .role("separator")
        .orientation(to_rune_orientation(self.orientation));

        apply_opt_key(line, self.key)
    }
}

enum ToolbarItem {
    Child(El),
    Separator(ToolbarSeparator),
}

/// Container for interactive controls exposing `role="toolbar"` and React Aria-style
/// roving arrow-key navigation via [`El::focus_group`].
///
/// Arrow keys move strictly along the toolbar's [`Orientation`] without wrapping at
/// either end; `Tab` leaves the toolbar in one press and remembers the last focused
/// control when focus returns.
pub struct Toolbar {
    key: Option<String>,
    label: Option<String>,
    orientation: Orientation,
    is_attached: bool,
    full_width: bool,
    gap: f32,
    items: Vec<ToolbarItem>,
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

impl Toolbar {
    /// Creates a horizontal unattached toolbar with `8 pt` spacing.
    pub fn new() -> Self {
        Self {
            key: None,
            label: None,
            orientation: Orientation::Horizontal,
            is_attached: false,
            full_width: false,
            gap: 8.0,
            items: Vec::new(),
        }
    }

    /// Sets the element key attached to the toolbar container.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the accessible label (`aria-label`) on the toolbar container.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets whether controls lay out horizontally or stack vertically.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Renders the toolbar as a pill-rounded elevated `surface` hugging its controls.
    pub fn is_attached(mut self, attached: bool) -> Self {
        self.is_attached = attached;
        self
    }

    /// Expands the toolbar to fill its parent's width without redistributing children.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Sets spacing between toolbar children in logical points (default `8.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Appends a divider rule crossed relative to this toolbar's orientation.
    pub fn separator(mut self) -> Self {
        let crossed = if self.orientation.is_horizontal() {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        };
        self.items.push(ToolbarItem::Separator(
            ToolbarSeparator::new().orientation(crossed),
        ));
        self
    }

    /// Appends an arbitrary element inside the toolbar.
    pub fn child(mut self, child: El) -> Self {
        self.items.push(ToolbarItem::Child(child));
        self
    }

    /// Appends an iterator of elements inside the toolbar.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        for child in children {
            self.items.push(ToolbarItem::Child(child));
        }
        self
    }

    /// Builds the toolbar element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let horizontal = self.orientation.is_horizontal();
        let axis = if horizontal {
            FocusGroupAxis::Horizontal
        } else {
            FocusGroupAxis::Vertical
        };

        let mut root = if horizontal {
            row().center_y()
        } else {
            col().items_start()
        }
        .gap(self.gap)
        .role("toolbar")
        .orientation(to_rune_orientation(self.orientation))
        .focus_group()
        .focus_group_axis(axis)
        .focus_group_wrap(false)
        .focus_group_memory(true);

        if let Some(label) = self.label {
            root = root.label(label);
        }
        if self.full_width {
            root = root.w_full();
        }
        if self.is_attached {
            let radius = theme.layout.capped(theme.layout.radius_3xl());
            root = root
                .padding(4.0)
                .radius(radius)
                .fill(theme.colors.surface.background);
            if let Some(hairline) = theme.layout.overlay_hairline {
                root = root
                    .border(theme.layout.border_width.max(1.0), hairline)
                    .border_layout();
            }
            root = k.elevate(root, &theme.layout.overlay_shadow);
        }

        for item in self.items {
            let el = match item {
                ToolbarItem::Child(child) => child,
                ToolbarItem::Separator(sep) => sep.build(k),
            };
            root = root.child(el);
        }

        apply_opt_key(root, self.key)
    }
}
