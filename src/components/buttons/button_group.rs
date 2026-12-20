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

    /// Controls whether 1 pt centered 50% overlay hairline dividers appear between adjacent members (default `true`).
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
            let skin = button_skin(theme, variant);
            let backdrop = if skin.fill.a >= 0.999 {
                skin.fill
            } else {
                theme.colors.surface.background
            };
            rune::theme::for_blend(skin.ink.alpha(0.15), backdrop)
        };

        for (index, member) in self.members.into_iter().enumerate() {
            let first = index == 0;
            let last = index + 1 == count;
            let corners = joined_corners(radius, horizontal, first, last);
            let outline_sides =
                collapsed_outline_borders(theme.layout.border_width, horizontal, first, last);

            let (member_el, sep_variant, member_disabled) = match member {
                GroupMember::Button(btn) => {
                    let mut btn = (*btn)
                        .with_group_defaults(
                            self.variant,
                            self.size,
                            self.is_disabled,
                            self.full_width && !horizontal,
                        )
                        .group_corners(corners);
                    if let Some(sides) = outline_sides {
                        btn = btn.group_border_sides(sides);
                    }
                    let variant = btn.resolved_variant();
                    let member_disabled = btn.resolved_disabled();
                    let mut built = btn.build(k);
                    if self.full_width && horizontal {
                        built = built.grow(1.0).min_w(0.0);
                    }
                    (built, variant, member_disabled)
                }
                GroupMember::Custom(custom) => {
                    let mut wrapped = custom.corners(corners);
                    if self.full_width && horizontal {
                        wrapped = wrapped.grow(1.0).min_w(0.0);
                    }
                    (wrapped, self.variant, self.is_disabled)
                }
            };

            let has_divider = self.separators && index > 0;
            let wrap_full_width = self.full_width && horizontal;
            let item = if has_divider || wrap_full_width {
                let mut slot = if horizontal {
                    let mut s = row().items_stretch().child(member_el);
                    if self.full_width {
                        s = s.grow(1.0).min_w(0.0);
                    }
                    s
                } else {
                    col().items_stretch().child(member_el)
                };
                if has_divider {
                    let color = divider_color(sep_variant);
                    let mut divider = if horizontal {
                        el().pin(Some(0.0), None, None, None)
                            .top_frac(0.25)
                            .bottom_frac(0.25)
                            .w(SEPARATOR_THICKNESS)
                    } else {
                        el().pin(None, Some(0.0), None, None)
                            .left_frac(0.25)
                            .right_frac(0.25)
                            .h(SEPARATOR_THICKNESS)
                    }
                    .radius(SEPARATOR_THICKNESS * 0.5)
                    .fill(color)
                    .a11y_hidden();
                    if member_disabled {
                        divider = divider.opacity(theme.layout.disabled_opacity);
                    }
                    slot = slot.child(divider);
                }
                slot
            } else {
                member_el
            };

            root = root.child(item);
        }

        apply_opt_key(root, self.key)
    }
}

const SEPARATOR_THICKNESS: f32 = 1.0;

/// Computes `[top, right, bottom, left]` border widths for a grouped `Outline` member,
/// collapsing shared inner seams. Returns `None` for a lone member so its perimeter stays intact.
pub(crate) const fn collapsed_outline_borders(
    width: f32,
    horizontal: bool,
    first: bool,
    last: bool,
) -> Option<[f32; 4]> {
    match (horizontal, first, last) {
        (_, true, true) => None,
        (true, true, false) => Some([width, 0.0, width, width]),
        (true, false, true) => Some([width, width, width, 0.0]),
        (true, false, false) => Some([width, 0.0, width, 0.0]),
        (false, true, false) => Some([width, width, 0.0, width]),
        (false, false, true) => Some([0.0, width, width, width]),
        (false, false, false) => Some([0.0, width, 0.0, width]),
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
