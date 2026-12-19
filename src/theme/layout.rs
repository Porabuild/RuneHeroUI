//! Layout tokens — a faithful port of HeroUI v3.2.7's non-color custom
//! properties from `packages/styles/themes/default/variables.css`.
//!
//! v3 replaced v2's size-named tokens (`radius-small`, `box-shadow-medium`)
//! with a single `--radius` base plus calculated steps, and with
//! component-semantic shadows (`--surface-shadow`, `--overlay-shadow`,
//! `--field-shadow`). Lengths are stored in logical points (`f32`).

use rune::{Color, Cursor, Shadow};

/// How a skeleton shimmer animates by default (`--skeleton-animation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonAnimation {
    /// Shimmer sweep (the default).
    #[default]
    Shimmer,
    /// Opacity pulse.
    Pulse,
    /// No animation.
    None,
}

/// Spacing, radius, border, shadow, opacity, cursor, and timing tokens shared
/// by all components.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LayoutTheme {
    /// `--spacing: 0.25rem` (`4.0` pt)
    pub spacing: f32,

    /// `--radius: 0.5rem` (`8.0` pt) — the base every other radius is calculated from.
    pub radius: f32,
    /// `--field-radius: calc(var(--radius) * 1.5)`
    pub field_radius: f32,

    /// `--border-width: 1px`
    pub border_width: f32,
    /// `--field-border-width: 0px`
    pub field_border_width: f32,

    /// `--disabled-opacity: 0.5`
    pub disabled_opacity: f32,
    /// `--ring-offset-width: 2px`
    pub ring_offset_width: f32,

    /// `--surface-shadow` — cards, accordions, and other inline containers.
    pub surface_shadow: Vec<Shadow>,
    /// `--overlay-shadow` — tooltips, popovers, modals, and menus.
    pub overlay_shadow: Vec<Shadow>,
    /// `--field-shadow` — inputs and other form controls.
    pub field_shadow: Vec<Shadow>,

    /// `--skeleton-animation`
    pub skeleton_animation: SkeletonAnimation,
    /// `--tooltip-delay: 1500ms`
    pub tooltip_delay_ms: u64,
    /// `--tooltip-close-delay: 500ms`
    pub tooltip_close_delay_ms: u64,
    /// The hairline a floating panel draws in dark mode instead of a drop shadow.
    ///
    /// v3 separates light-mode panels with `--overlay-shadow`, and in dark mode
    /// uses `0 0 1px 0 rgba(255,255,255,.3) inset` — a one-pixel highlight just
    /// inside the edge. `None` in light mode.
    pub overlay_hairline: Option<Color>,

    /// The cursor an interactive control shows while the pointer is over it.
    ///
    /// v3 gives clickable controls `cursor: pointer`, so the default is
    /// [`Cursor::Pointer`].
    pub cursor_interactive: Cursor,

    /// The opacity a hovered `Tabs` item drops to (`0.7` in HeroUI v3).
    pub tabs_hover_opacity: f32,

    /// The warm window (ms) after leaving a tooltip during which the next tip
    /// opens without its delay. React Aria uses `500` ms.
    pub tooltip_cooldown_ms: u64,

    /// How long a long-press trigger waits before opening (`500` ms).
    pub long_press_ms: u64,

    /// Hover background fade duration (`100` ms); `0` resolves immediately.
    pub hover_fade_ms: u64,
}

impl Default for LayoutTheme {
    fn default() -> Self {
        Self::light()
    }
}

impl LayoutTheme {
    /// The light-mode layout tokens, including the three-layer surface,
    /// overlay, and field shadows.
    pub fn light() -> Self {
        Self {
            // `0 2px 4px 0 rgba(0,0,0,.04), 0 1px 2px 0 rgba(0,0,0,.06),
            //  0 0 1px 0 rgba(0,0,0,.06)`
            surface_shadow: vec![
                shadow(0.0, 2.0, 4.0, 0.04),
                shadow(0.0, 1.0, 2.0, 0.06),
                shadow(0.0, 0.0, 1.0, 0.06),
            ],
            // `0 2px 8px 0 rgba(0,0,0,.06), 0 -6px 12px 0 rgba(0,0,0,.03),
            //  0 14px 28px 0 rgba(0,0,0,.08)`
            overlay_shadow: vec![
                shadow(0.0, 2.0, 8.0, 0.06),
                shadow(0.0, -6.0, 12.0, 0.03),
                shadow(0.0, 14.0, 28.0, 0.08),
            ],
            field_shadow: vec![
                shadow(0.0, 2.0, 4.0, 0.04),
                shadow(0.0, 1.0, 2.0, 0.06),
                shadow(0.0, 0.0, 1.0, 0.06),
            ],
            ..Self::common()
        }
    }

    /// The dark-mode layout tokens; v3 drops the surface, overlay, and field
    /// drop shadows in dark mode and keeps only `overlay_hairline`.
    pub fn dark() -> Self {
        Self {
            surface_shadow: Vec::new(),
            overlay_shadow: Vec::new(),
            field_shadow: Vec::new(),
            overlay_hairline: Some(Color::WHITE.alpha(0.3)),
            ..Self::common()
        }
    }

    fn common() -> Self {
        let radius = 8.0;
        Self {
            spacing: 4.0,
            radius,
            field_radius: radius * 1.5,
            border_width: 1.0,
            field_border_width: 0.0,
            disabled_opacity: 0.5,
            ring_offset_width: 2.0,
            surface_shadow: Vec::new(),
            overlay_shadow: Vec::new(),
            field_shadow: Vec::new(),
            skeleton_animation: SkeletonAnimation::Shimmer,
            tooltip_delay_ms: 1500,
            tooltip_close_delay_ms: 500,
            overlay_hairline: None,
            cursor_interactive: Cursor::Pointer,
            tabs_hover_opacity: 0.7,
            tooltip_cooldown_ms: 500,
            long_press_ms: 500,
            hover_fade_ms: 100,
        }
    }

    /// `--radius-xs: calc(var(--radius) * 0.25)`
    pub fn radius_xs(&self) -> f32 {
        self.radius * 0.25
    }

    /// `--radius-sm: calc(var(--radius) * 0.5)`
    pub fn radius_sm(&self) -> f32 {
        self.radius * 0.5
    }

    /// `--radius-md: calc(var(--radius) * 0.75)`
    pub fn radius_md(&self) -> f32 {
        self.radius * 0.75
    }

    /// `--radius-lg: calc(var(--radius) * 1)`
    pub fn radius_lg(&self) -> f32 {
        self.radius
    }

    /// `--radius-xl: calc(var(--radius) * 1.5)`
    pub fn radius_xl(&self) -> f32 {
        self.radius * 1.5
    }

    /// `--radius-2xl: calc(var(--radius) * 2)`
    pub fn radius_2xl(&self) -> f32 {
        self.radius * 2.0
    }

    /// `--radius-3xl: calc(var(--radius) * 3)`
    pub fn radius_3xl(&self) -> f32 {
        self.radius * 3.0
    }

    /// `--radius-4xl: calc(var(--radius) * 4)`
    pub fn radius_4xl(&self) -> f32 {
        self.radius * 4.0
    }

    /// Caps a radius the way v3 caps its own: `min(32.0, radius)`.
    pub fn capped(&self, radius: f32) -> f32 {
        radius.min(32.0)
    }
}

fn shadow(x: f32, y: f32, blur: f32, alpha: f32) -> Shadow {
    Shadow {
        x,
        y,
        blur,
        spread: 0.0,
        color: Color::BLACK.alpha(alpha),
        inset: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_and_dark_shadows_match_heroui_v3() {
        let light = LayoutTheme::light();
        assert_eq!(light.surface_shadow.len(), 3);
        assert_eq!(light.overlay_shadow.len(), 3);
        assert_eq!(light.field_shadow.len(), 3);
        assert_eq!(light.overlay_hairline, None);
        assert!((light.overlay_shadow[1].y - (-6.0)).abs() < f32::EPSILON);

        let dark = LayoutTheme::dark();
        assert!(dark.surface_shadow.is_empty());
        assert!(dark.overlay_shadow.is_empty());
        assert!(dark.field_shadow.is_empty());
        assert_eq!(dark.overlay_hairline, Some(Color::WHITE.alpha(0.3)));
    }

    #[test]
    fn radius_ladder_and_cap_match_heroui_v3() {
        let layout = LayoutTheme::light();
        assert!((layout.radius_xs() - 2.0).abs() < f32::EPSILON);
        assert!((layout.radius_sm() - 4.0).abs() < f32::EPSILON);
        assert!((layout.radius_md() - 6.0).abs() < f32::EPSILON);
        assert!((layout.radius_lg() - 8.0).abs() < f32::EPSILON);
        assert!((layout.radius_xl() - 12.0).abs() < f32::EPSILON);
        assert!((layout.radius_2xl() - 16.0).abs() < f32::EPSILON);
        assert!((layout.radius_3xl() - 24.0).abs() < f32::EPSILON);
        assert!((layout.radius_4xl() - 32.0).abs() < f32::EPSILON);
        assert!((layout.capped(48.0) - 32.0).abs() < f32::EPSILON);
        assert!((layout.capped(12.0) - 12.0).abs() < f32::EPSILON);
    }

    #[test]
    fn defaults_match_heroui_v3_literals() {
        for layout in [LayoutTheme::light(), LayoutTheme::dark()] {
            assert_eq!(layout.cursor_interactive, Cursor::Pointer);
            assert!((layout.tabs_hover_opacity - 0.7).abs() < f32::EPSILON);
            assert_eq!(layout.tooltip_delay_ms, 1500);
            assert_eq!(layout.tooltip_close_delay_ms, 500);
            assert_eq!(layout.tooltip_cooldown_ms, 500);
            assert_eq!(layout.long_press_ms, 500);
            assert_eq!(layout.hover_fade_ms, 100);
            assert_eq!(layout.skeleton_animation, SkeletonAnimation::Shimmer);
        }
    }
}
