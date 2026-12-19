//! Shared enums for RuneHeroUI — the HeroUI v3 prop vocabularies.
//!
//! HeroUI v3 uses a small number of distinct vocabularies rather than one
//! catch-all variant enum, each modelled separately so invalid combinations
//! cannot be expressed:
//!
//! * [`Variant`] — button emphasis (`primary | secondary | … | danger`)
//! * [`FieldVariant`] — form-control emphasis (`primary | secondary`)
//! * [`Prominence`] — container prominence (`transparent | default | …`)
//! * [`Backdrop`] — overlay scrim style (`opaque | blur | transparent`)
//! * [`Color`] — semantic color role (`default | accent | … | danger`)

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::FromStr;

/// Semantic color roles — HeroUI v3.
///
/// `Accent` is the brand color (v2 `primary`). `Secondary` as a *color* was
/// removed in v3; the `secondary` *variant* uses `default`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Color {
    #[default]
    /// The neutral role.
    Default,
    /// The brand role (v2 `primary`).
    Accent,
    /// The success role.
    Success,
    /// The warning role.
    Warning,
    /// The danger role.
    Danger,
}

impl Color {
    /// Every color role, in declaration order.
    pub const ALL: [Color; 5] = [
        Color::Default,
        Color::Accent,
        Color::Success,
        Color::Warning,
        Color::Danger,
    ];

    /// The v3 token name of this role.
    pub fn token(self) -> &'static str {
        match self {
            Color::Default => "default",
            Color::Accent => "accent",
            Color::Success => "success",
            Color::Warning => "warning",
            Color::Danger => "danger",
        }
    }

    /// A human-readable label for this role, e.g. `"Accent"`.
    pub fn label(self) -> &'static str {
        match self {
            Color::Default => "Default",
            Color::Accent => "Accent",
            Color::Success => "Success",
            Color::Warning => "Warning",
            Color::Danger => "Danger",
        }
    }

    /// Parses a v3 token name (`"default"`, `"accent"`, `"success"`,
    /// `"warning"`, `"danger"`), the inverse of [`Color::token`].
    ///
    /// Exact and case-sensitive, like the CSS variable names it mirrors. An
    /// unknown name is `None`; nothing falls back to `accent`.
    pub fn from_token(token: &str) -> Option<Color> {
        Color::ALL.into_iter().find(|c| c.token() == token)
    }
}

/// The error [`Color`]'s [`FromStr`] returns for a name that is not one of the
/// five v3 role tokens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownColorError {
    /// The rejected name.
    pub name: String,
}

impl Display for UnknownColorError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(
            f,
            "unknown color role {:?} (expected default, accent, success, warning or danger)",
            self.name
        )
    }
}

impl Error for UnknownColorError {}

/// `"success".parse::<Color>()`; see [`Color::from_token`].
impl FromStr for Color {
    type Err = UnknownColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Color::from_token(s).ok_or_else(|| UnknownColorError { name: s.to_owned() })
    }
}

/// Button emphasis variant — `Button`, and the vocabulary `ButtonGroup`
/// inherits to its direct children.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Variant {
    /// Filled with `accent`.
    #[default]
    Primary,
    /// Filled with `default`, accent-tinted label.
    Secondary,
    /// Transparent until hovered.
    Tertiary,
    /// Bordered, transparent fill.
    Outline,
    /// No border, no fill; soft hover only.
    Ghost,
    /// Filled with `danger`.
    Danger,
    /// `danger` at 15% over the surface, with danger-colored text.
    DangerSoft,
}

impl Variant {
    /// Every button variant, in declaration order.
    pub const ALL: [Variant; 7] = [
        Variant::Primary,
        Variant::Secondary,
        Variant::Tertiary,
        Variant::Outline,
        Variant::Ghost,
        Variant::Danger,
        Variant::DangerSoft,
    ];

    /// Every button variant can be inherited by `ButtonGroup` members.
    pub const GROUP: [Variant; 7] = Self::ALL;

    /// A human-readable label for this variant.
    pub fn label(self) -> &'static str {
        match self {
            Variant::Primary => "Primary",
            Variant::Secondary => "Secondary",
            Variant::Tertiary => "Tertiary",
            Variant::Outline => "Outline",
            Variant::Ghost => "Ghost",
            Variant::Danger => "Danger",
            Variant::DangerSoft => "Danger Soft",
        }
    }
}

/// Visual variant of a `ToggleButton`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToggleVariant {
    /// Filled when unselected (the default).
    #[default]
    Default,
    /// Transparent when unselected.
    Ghost,
}

impl ToggleVariant {
    /// Every toggle button variant, in declaration order.
    pub const ALL: [ToggleVariant; 2] = [ToggleVariant::Default, ToggleVariant::Ghost];

    /// A human-readable label for this variant.
    pub fn label(self) -> &'static str {
        match self {
            ToggleVariant::Default => "Default",
            ToggleVariant::Ghost => "Ghost",
        }
    }
}

/// Chip visual style (`primary | secondary | tertiary | soft`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChipVariant {
    /// Filled with the role color, labelled in the role foreground.
    Primary,
    /// The base chip: filled with `default`, labelled in the color class's foreground.
    #[default]
    Secondary,
    /// Transparent fill.
    Tertiary,
    /// Filled with `--{role}-soft` (the default role mixes at 50%), labelled in the soft foreground.
    Soft,
}

impl ChipVariant {
    /// Every chip variant, in display order.
    pub const ALL: [ChipVariant; 4] = [
        ChipVariant::Primary,
        ChipVariant::Secondary,
        ChipVariant::Tertiary,
        ChipVariant::Soft,
    ];

    /// The human-readable name of this variant.
    pub fn label(self) -> &'static str {
        match self {
            ChipVariant::Primary => "Primary",
            ChipVariant::Secondary => "Secondary",
            ChipVariant::Tertiary => "Tertiary",
            ChipVariant::Soft => "Soft",
        }
    }
}

/// Form-control emphasis — `primary` carries the field shadow, `secondary` is
/// the flat low-emphasis style for use inside a `Surface`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FieldVariant {
    #[default]
    /// Carries the field shadow.
    Primary,
    /// Flat low-emphasis style, for use inside a `Surface`.
    Secondary,
}

impl FieldVariant {
    /// Every field variant, in declaration order.
    pub const ALL: [FieldVariant; 2] = [FieldVariant::Primary, FieldVariant::Secondary];

    /// A human-readable label for this variant.
    pub fn label(self) -> &'static str {
        match self {
            FieldVariant::Primary => "Primary",
            FieldVariant::Secondary => "Secondary",
        }
    }
}

/// Container prominence — `Surface` and `Card`. `Separator` uses the same
/// ladder minus `transparent`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Prominence {
    /// No background — for overlays and custom-painted containers.
    Transparent,
    /// `bg-surface`
    #[default]
    Default,
    /// `bg-surface-secondary`
    Secondary,
    /// `bg-surface-tertiary`
    Tertiary,
}

impl Prominence {
    /// Every prominence level, in declaration order.
    pub const ALL: [Prominence; 4] = [
        Prominence::Transparent,
        Prominence::Default,
        Prominence::Secondary,
        Prominence::Tertiary,
    ];

    /// A human-readable label for this prominence.
    pub fn label(self) -> &'static str {
        match self {
            Prominence::Transparent => "Transparent",
            Prominence::Default => "Default",
            Prominence::Secondary => "Secondary",
            Prominence::Tertiary => "Tertiary",
        }
    }
}

/// Overlay scrim style — `Modal`, `Drawer` and `AlertDialog`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Backdrop {
    #[default]
    /// A solid, opaque scrim.
    Opaque,
    /// A blurred scrim.
    Blur,
    /// No visible scrim.
    Transparent,
}

impl Backdrop {
    /// Every backdrop style, in declaration order.
    pub const ALL: [Backdrop; 3] = [Backdrop::Opaque, Backdrop::Blur, Backdrop::Transparent];

    /// A human-readable label for this backdrop.
    pub fn label(self) -> &'static str {
        match self {
            Backdrop::Opaque => "Opaque",
            Backdrop::Blur => "Blur",
            Backdrop::Transparent => "Transparent",
        }
    }
}

/// Dialog landmark role (`role` on `Modal`, `Drawer`, `Sheet`, `AlertDialog`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DialogRole {
    /// Standard dialog landmark (`role="dialog"`).
    #[default]
    Dialog,
    /// Interrupting alert or confirmation dialog (`role="alertdialog"`).
    AlertDialog,
}

impl DialogRole {
    /// Every dialog role, in declaration order.
    pub const ALL: [DialogRole; 2] = [DialogRole::Dialog, DialogRole::AlertDialog];
}

/// Container role for `InputGroup` (`role="group" | "region" | "presentation"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputGroupRole {
    /// Composite field group (`role="group"`).
    #[default]
    Group,
    /// Landmark region (`role="region"`).
    Region,
    /// Presentational container with no accessible group node.
    Presentation,
}

impl InputGroupRole {
    /// Every input group role, in declaration order.
    pub const ALL: [InputGroupRole; 3] = [
        InputGroupRole::Group,
        InputGroupRole::Region,
        InputGroupRole::Presentation,
    ];
}

/// The `sm | md | lg` scale used by most components.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Size {
    /// Small.
    Sm,
    #[default]
    /// Medium.
    Md,
    /// Large.
    Lg,
}

impl Size {
    /// Every size, in declaration order.
    pub const ALL: [Size; 3] = [Size::Sm, Size::Md, Size::Lg];

    /// Desktop control height in logical pixels: sm 32px, md 36px, lg 40px.
    pub fn control_height(self) -> f32 {
        match self {
            Size::Sm => 32.0,
            Size::Md => 36.0,
            Size::Lg => 40.0,
        }
    }

    /// Icon-only controls are square at the control height.
    pub fn icon_control_size(self) -> f32 {
        self.control_height()
    }

    /// The `text-xs`/`text-sm`/`text-base` ladder in logical pixels: sm 12px, md 14px, lg 16px.
    pub fn text_size(self) -> f32 {
        match self {
            Size::Sm => 12.0,
            Size::Md => 14.0,
            Size::Lg => 16.0,
        }
    }

    /// A human-readable label for this size, e.g. `"Small"`.
    pub fn label(self) -> &'static str {
        match self {
            Size::Sm => "Small",
            Size::Md => "Medium",
            Size::Lg => "Large",
        }
    }
}

/// The `xs | sm | md | lg | xl` scale used by `Spinner`, `ColorSwatch`, and
/// `ColorSwatchPicker`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SizeXl {
    /// Extra small.
    Xs,
    /// Small.
    Sm,
    #[default]
    /// Medium.
    Md,
    /// Large.
    Lg,
    /// Extra large.
    Xl,
}

impl SizeXl {
    /// Every size, in declaration order.
    pub const ALL: [SizeXl; 5] = [SizeXl::Xs, SizeXl::Sm, SizeXl::Md, SizeXl::Lg, SizeXl::Xl];

    /// A color swatch's edge in logical pixels: `size-4 / 6 / 8 / 9 / 10` -> 16 / 24 / 32 / 36 / 40.
    pub fn swatch_px(self) -> f32 {
        match self {
            SizeXl::Xs => 16.0,
            SizeXl::Sm => 24.0,
            SizeXl::Md => 32.0,
            SizeXl::Lg => 36.0,
            SizeXl::Xl => 40.0,
        }
    }

    /// A human-readable label for this size.
    pub fn label(self) -> &'static str {
        match self {
            SizeXl::Xs => "Xs",
            SizeXl::Sm => "Sm",
            SizeXl::Md => "Md",
            SizeXl::Lg => "Lg",
            SizeXl::Xl => "Xl",
        }
    }
}

/// Orientation for separators, toolbars, sliders, and groups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    #[default]
    /// Laid out along the horizontal axis.
    Horizontal,
    /// Laid out along the vertical axis.
    Vertical,
}

impl Orientation {
    /// Every orientation, in declaration order.
    pub const ALL: [Orientation; 2] = [Orientation::Horizontal, Orientation::Vertical];

    /// Whether this is `Horizontal`.
    pub fn is_horizontal(self) -> bool {
        matches!(self, Orientation::Horizontal)
    }

    /// A human-readable label for this orientation.
    pub fn label(self) -> &'static str {
        match self {
            Orientation::Horizontal => "Horizontal",
            Orientation::Vertical => "Vertical",
        }
    }
}

/// How many items a collection lets the user select.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectionMode {
    /// No item can be selected.
    None,
    #[default]
    /// At most one item can be selected.
    Single,
    /// Any number of items can be selected.
    Multiple,
}

/// How a multi-select collection changes selection when an item is activated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectionBehavior {
    /// Add or remove the activated key while preserving other selected keys.
    #[default]
    Toggle,
    /// Replace the current multi-selection with the activated key.
    Replace,
}

impl SelectionBehavior {
    /// Every selection behavior, in declaration order.
    pub const ALL: [SelectionBehavior; 2] = [SelectionBehavior::Toggle, SelectionBehavior::Replace];

    /// A human-readable label for this behavior.
    pub fn label(self) -> &'static str {
        match self {
            SelectionBehavior::Toggle => "Toggle",
            SelectionBehavior::Replace => "Replace",
        }
    }
}

/// `placement` — where a floating panel sits relative to its trigger.
///
/// The full 22-value React Aria union forwarded by HeroUI v3, including both
/// physical spellings (`"bottom left"`, `"bottom right"`) and logical aliases
/// (`"start"`, `"end top"`, …).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Placement {
    /// `"bottom"` — below the trigger, centred.
    Bottom,
    /// `"bottom start"` — below the trigger, flush with its start edge.
    #[default]
    BottomStart,
    /// `"bottom left"` — below the trigger, flush with its left edge.
    BottomLeft,
    /// `"bottom end"` — below the trigger, flush with its end edge.
    BottomEnd,
    /// `"bottom right"` — below the trigger, flush with its right edge.
    BottomRight,
    /// `"top"` — above the trigger, centred.
    Top,
    /// `"top start"` — above the trigger, flush with its start edge.
    TopStart,
    /// `"top left"` — above the trigger, flush with its left edge.
    TopLeft,
    /// `"top end"` — above the trigger, flush with its end edge.
    TopEnd,
    /// `"top right"` — above the trigger, flush with its right edge.
    TopRight,
    /// `"left"` — beside the trigger's left edge, vertically centred.
    Left,
    /// `"left top"` — beside the left edge, flush with the trigger's top.
    LeftTop,
    /// `"left bottom"` — beside the left edge, flush with the trigger's bottom.
    LeftBottom,
    /// `"right"` — beside the trigger's right edge, vertically centred.
    Right,
    /// `"right top"` — beside the right edge, flush with the trigger's top.
    RightTop,
    /// `"right bottom"` — beside the right edge, flush with the trigger's bottom.
    RightBottom,
    /// `"start"` — logical alias of [`Placement::Left`] in LTR layout.
    Start,
    /// `"start top"` — logical alias of [`Placement::LeftTop`] in LTR layout.
    StartTop,
    /// `"start bottom"` — logical alias of [`Placement::LeftBottom`] in LTR layout.
    StartBottom,
    /// `"end"` — logical alias of [`Placement::Right`] in LTR layout.
    End,
    /// `"end top"` — logical alias of [`Placement::RightTop`] in LTR layout.
    EndTop,
    /// `"end bottom"` — logical alias of [`Placement::RightBottom`] in LTR layout.
    EndBottom,
}

/// How a panel lines up along the trigger's cross axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlacementAlign {
    /// Aligned to the start edge.
    Start,
    /// Centred on the trigger.
    Center,
    /// Aligned to the end edge.
    End,
}

impl Placement {
    /// Every placement, in declaration order.
    pub const ALL: [Placement; 22] = [
        Placement::Bottom,
        Placement::BottomStart,
        Placement::BottomLeft,
        Placement::BottomEnd,
        Placement::BottomRight,
        Placement::Top,
        Placement::TopStart,
        Placement::TopLeft,
        Placement::TopEnd,
        Placement::TopRight,
        Placement::Left,
        Placement::LeftTop,
        Placement::LeftBottom,
        Placement::Right,
        Placement::RightTop,
        Placement::RightBottom,
        Placement::Start,
        Placement::StartTop,
        Placement::StartBottom,
        Placement::End,
        Placement::EndTop,
        Placement::EndBottom,
    ];

    /// A human-readable label for this placement.
    pub fn label(self) -> &'static str {
        match self {
            Placement::Bottom => "Bottom",
            Placement::BottomStart => "Bottom start",
            Placement::BottomLeft => "Bottom left",
            Placement::BottomEnd => "Bottom end",
            Placement::BottomRight => "Bottom right",
            Placement::Top => "Top",
            Placement::TopStart => "Top start",
            Placement::TopLeft => "Top left",
            Placement::TopEnd => "Top end",
            Placement::TopRight => "Top right",
            Placement::Left => "Left",
            Placement::LeftTop => "Left top",
            Placement::LeftBottom => "Left bottom",
            Placement::Right => "Right",
            Placement::RightTop => "Right top",
            Placement::RightBottom => "Right bottom",
            Placement::Start => "Start",
            Placement::StartTop => "Start top",
            Placement::StartBottom => "Start bottom",
            Placement::End => "End",
            Placement::EndTop => "End top",
            Placement::EndBottom => "End bottom",
        }
    }

    /// Whether the panel opens upward.
    pub fn is_above(self) -> bool {
        matches!(
            self,
            Placement::Top
                | Placement::TopStart
                | Placement::TopLeft
                | Placement::TopEnd
                | Placement::TopRight
        )
    }

    /// Whether the panel sits beside the trigger rather than above or below.
    pub fn is_side(self) -> bool {
        matches!(
            self,
            Placement::Left
                | Placement::LeftTop
                | Placement::LeftBottom
                | Placement::Right
                | Placement::RightTop
                | Placement::RightBottom
                | Placement::Start
                | Placement::StartTop
                | Placement::StartBottom
                | Placement::End
                | Placement::EndTop
                | Placement::EndBottom
        )
    }

    /// Whether the panel opens on the trigger's start side (left in LTR).
    pub fn is_start_side(self) -> bool {
        matches!(
            self,
            Placement::Left
                | Placement::LeftTop
                | Placement::LeftBottom
                | Placement::Start
                | Placement::StartTop
                | Placement::StartBottom
        )
    }

    /// The alignment along the trigger's cross axis.
    pub fn align(self) -> PlacementAlign {
        match self {
            Placement::BottomStart
            | Placement::BottomLeft
            | Placement::TopStart
            | Placement::TopLeft
            | Placement::LeftTop
            | Placement::RightTop
            | Placement::StartTop
            | Placement::EndTop => PlacementAlign::Start,
            Placement::BottomEnd
            | Placement::BottomRight
            | Placement::TopEnd
            | Placement::TopRight
            | Placement::LeftBottom
            | Placement::RightBottom
            | Placement::StartBottom
            | Placement::EndBottom => PlacementAlign::End,
            _ => PlacementAlign::Center,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_round_trips_through_its_token() {
        for color in Color::ALL {
            assert_eq!(Color::from_token(color.token()), Some(color));
            assert_eq!(color.token().parse::<Color>(), Ok(color));
            assert!(!color.label().is_empty());
        }
    }

    #[test]
    fn a_misspelt_role_is_an_error_not_accent() {
        assert_eq!(Color::from_token("sucess"), None);
        assert_eq!(Color::from_token("Accent"), None);
        let err = "primary".parse::<Color>().unwrap_err();
        assert_eq!(err.name, "primary");
        assert!(err.to_string().contains("\"primary\""), "{err}");
    }

    #[test]
    fn sizes_match_heroui_v3_desktop_metrics() {
        assert!((Size::Sm.control_height() - 32.0).abs() < f32::EPSILON);
        assert!((Size::Md.control_height() - 36.0).abs() < f32::EPSILON);
        assert!((Size::Lg.control_height() - 40.0).abs() < f32::EPSILON);
        assert!((Size::Md.icon_control_size() - Size::Md.control_height()).abs() < f32::EPSILON);
        assert!((Size::Sm.text_size() - 12.0).abs() < f32::EPSILON);
        assert!((Size::Md.text_size() - 14.0).abs() < f32::EPSILON);
        assert!((Size::Lg.text_size() - 16.0).abs() < f32::EPSILON);

        let expected = [16.0_f32, 24.0, 32.0, 36.0, 40.0];
        for (size, px) in SizeXl::ALL.into_iter().zip(expected) {
            assert!((size.swatch_px() - px).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn placements_classify_side_above_start_and_align() {
        assert_eq!(Placement::ALL.len(), 22);
        assert!(Placement::Top.is_above());
        assert!(!Placement::Top.is_side());
        assert!(!Placement::Bottom.is_above());
        assert!(Placement::StartTop.is_side());
        assert!(Placement::StartTop.is_start_side());
        assert_eq!(Placement::StartTop.align(), PlacementAlign::Start);
        assert!(Placement::EndBottom.is_side());
        assert!(!Placement::EndBottom.is_start_side());
        assert_eq!(Placement::EndBottom.align(), PlacementAlign::End);
        assert_eq!(Placement::Bottom.align(), PlacementAlign::Center);
        for p in Placement::ALL {
            assert!(!p.label().is_empty());
        }
    }

    #[test]
    fn vocabulary_defaults_and_labels_are_consistent() {
        assert_eq!(Variant::default(), Variant::Primary);
        assert_eq!(Variant::GROUP, Variant::ALL);
        assert_eq!(ToggleVariant::default(), ToggleVariant::Default);
        assert_eq!(ChipVariant::default(), ChipVariant::Secondary);
        assert_eq!(FieldVariant::default(), FieldVariant::Primary);
        assert_eq!(Prominence::default(), Prominence::Default);
        assert_eq!(Backdrop::default(), Backdrop::Opaque);
        assert_eq!(DialogRole::default(), DialogRole::Dialog);
        assert_eq!(InputGroupRole::default(), InputGroupRole::Group);
        assert!(Orientation::Horizontal.is_horizontal());
        assert!(!Orientation::Vertical.is_horizontal());
        assert_eq!(SelectionBehavior::ALL.len(), 2);
    }
}
