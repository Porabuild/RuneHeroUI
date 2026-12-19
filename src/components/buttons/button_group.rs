//! HeroUI v3 `ButtonGroup` joining adjacent buttons with outer pill radii and dividers.

use crate::core::{Orientation, Size, Variant};
use crate::theme::{button_skin, control_size};
use rune::{Color, El, col, el, row};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

use super::{apply_opt_key, button::Button, to_rune_orientation};

enum GroupMember {
    Button(Box<Button>),
    Custom(El),
}

/// Joins sibling [`Button`]s along a horizontal or vertical axis with shared
/// defaults, outer pill corners, flat inner seams, and hairline dividers.
pub struct ButtonGroup {
    key: Option<String>,
    label: Option<String>,
    variant: Variant,
    size: Size,
    orientation: Orientation,
    is_disabled: bool,
    full_width: bool,
    separators: bool,
    members: Vec<GroupMember>,
}

impl Default for ButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl ButtonGroup {
    /// Creates an empty horizontal primary medium button group with dividers.
    pub fn new() -> Self {
        Self {
            key: None,
            label: None,
            variant: Variant::Primary,
            size: Size::Md,
            orientation: Orientation::Horizontal,
            is_disabled: false,
            full_width: false,
            separators: true,
            members: Vec::new(),
        }
    }

    /// Sets the element key attached to the group container.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the accessible label (`aria-label`) on the group container.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets the default [`Variant`] inherited by member buttons without an explicit override.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the default [`Size`] inherited by member buttons without an explicit override.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets whether buttons lay out horizontally or stack vertically.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Disables every member button unless a member explicitly overrides `is_disabled(false)`.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Expands the group to fill its parent's width (distributing width across horizontal members).
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Controls whether 1 pt hairline dividers appear between adjacent members (default `true`).
    pub fn separators(mut self, show: bool) -> Self {
        self.separators = show;
        self
    }

    /// Appends a [`Button`] member that inherits group defaults and receives joined corner radii.
    pub fn button(mut self, button: Button) -> Self {
        self.members.push(GroupMember::Button(Box::new(button)));
        self
    }

    /// Appends an arbitrary child element inside the group.
    pub fn child(mut self, child: El) -> Self {
        self.members.push(GroupMember::Custom(child));
        self
    }

    /// Builds the joined button group element.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let radius = k.metrics.button.map_or_else(
            || self.size.control_height() * 0.5,
            |b| b.get(control_size(self.size)).radius,
        );
        let horizontal = self.orientation.is_horizontal();
        let count = self.members.len();

        let button_h = self.size.control_height();
        let mut root = if horizontal {
            row().items_center()
        } else {
            col().items_stretch()
        }
        .role("group")
        .orientation(to_rune_orientation(self.orientation))
        .radius(radius);

        if let Some(label) = self.label {
            root = root.label(label);
        }
        if self.full_width {
            root = root.w_full();
        }

        let divider_color = |variant: Variant| -> Color {
            match variant {
                Variant::Outline | Variant::Ghost => theme.colors.border,
                Variant::Secondary | Variant::Tertiary => theme.colors.separator,
                Variant::Primary | Variant::Danger | Variant::DangerSoft => {
                    let skin = button_skin(theme, variant);
                    rune::theme::for_blend(skin.ink.alpha(0.15), skin.fill)
                }
            }
        };

        for (index, member) in self.members.into_iter().enumerate() {
            let first = index == 0;
            let last = index + 1 == count;
            let corners = joined_corners(radius, horizontal, first, last);

            let (member_el, sep_variant) = match member {
                GroupMember::Button(btn) => {
                    let btn = (*btn)
                        .with_group_defaults(
                            self.variant,
                            self.size,
                            self.is_disabled,
                            self.full_width && !horizontal,
                        )
                        .group_corners(corners);
                    let variant = btn.resolved_variant();
                    let mut built = btn.build(k);
                    if self.full_width && horizontal {
                        built = built.grow(1.0).min_w(0.0);
                    }
                    (built, variant)
                }
                GroupMember::Custom(custom) => {
                    let mut wrapped = custom.corners(corners);
                    if self.full_width && horizontal {
                        wrapped = wrapped.grow(1.0).min_w(0.0);
                    }
                    (wrapped, self.variant)
                }
            };

            if self.separators && index > 0 {
                let thickness = theme.layout.border_width.max(1.0);
                let color = divider_color(sep_variant);
                let divider = if horizontal {
                    el().w(thickness)
                        .h(button_h * 0.5)
                        .self_center()
                        .fill(color)
                        .a11y_hidden()
                } else {
                    el().h(thickness).fill(color).a11y_hidden()
                };
                root = root.child(divider);
            }

            root = root.child(member_el);
        }

        apply_opt_key(root, self.key)
    }
}

/// Computes `[top_left, top_right, bottom_right, bottom_left]` radii for a member slot.
const fn joined_corners(radius: f32, horizontal: bool, first: bool, last: bool) -> [f32; 4] {
    match (horizontal, first, last) {
        (_, true, true) => [radius; 4],
        (true, true, false) => [radius, 0.0, 0.0, radius],
        (true, false, true) => [0.0, radius, radius, 0.0],
        (false, true, false) => [radius, radius, 0.0, 0.0],
        (false, false, true) => [0.0, 0.0, radius, radius],
        (_, false, false) => [0.0; 4],
    }
}
