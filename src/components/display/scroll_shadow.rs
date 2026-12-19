//! ScrollShadow — HeroUI v3 scrollable container with edge fade hints.
//!
//! In [`ScrollShadowVisibility::Auto`] mode (the default), uses Rune's native
//! [`El::scroll_fade`] alpha-mask fade so edges fade dynamically only while
//! content is hidden past them on any background color. For explicit fixed
//! visibility (`Both`, `Top`, `Bottom`, `Left`, `Right`), overlays linear
//! gradients using `fade_color` (defaulting to `theme.colors.background`).
//!
//! Always applies `.min_h(0.0)` on vertical viewports and `.min_w(0.0)` on
//! horizontal viewports so flex ancestors cannot collapse scrolling.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::core::Orientation;
use rune::{El, ScrollFade, ScrollSpec, col, el, row};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

const DEFAULT_FADE_SIZE: f32 = 40.0;
const DEFAULT_MAX_HEIGHT: f32 = 240.0;

/// Which edges display a scroll fade hint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollShadowVisibility {
    /// Derived automatically from live scroll position (`El::scroll_fade`).
    #[default]
    Auto,
    /// Fixed fade on both edges of the scroll axis (all four when [`ScrollShadow::both_axes`] is set).
    Both,
    /// Fixed fade at the top edge only.
    Top,
    /// Fixed fade at the bottom edge only.
    Bottom,
    /// Fixed fade at the left edge only.
    Left,
    /// Fixed fade at the right edge only.
    Right,
    /// No fade hints.
    None,
}

impl ScrollShadowVisibility {
    /// Every visibility option, in declaration order.
    pub const ALL: [ScrollShadowVisibility; 7] = [
        ScrollShadowVisibility::Auto,
        ScrollShadowVisibility::Both,
        ScrollShadowVisibility::Top,
        ScrollShadowVisibility::Bottom,
        ScrollShadowVisibility::Left,
        ScrollShadowVisibility::Right,
        ScrollShadowVisibility::None,
    ];
}

/// HeroUI v3 scrollable container with soft edge fade hints.
pub struct ScrollShadow {
    key: Option<String>,
    orientation: Orientation,
    both_axes: bool,
    size: f32,
    offset: f32,
    enabled: bool,
    visibility: ScrollShadowVisibility,
    fade_color: Option<rune::Color>,
    height: Option<f32>,
    max_h: Option<f32>,
    width: Option<f32>,
    max_w: Option<f32>,
    gap: f32,
    padding: f32,
    children: Vec<El>,
}

impl ScrollShadow {
    /// Creates a vertical scroll shadow capped at `240.0` pt high with a `40.0` pt fade.
    pub fn new() -> Self {
        Self {
            key: None,
            orientation: Orientation::Vertical,
            both_axes: false,
            size: DEFAULT_FADE_SIZE,
            offset: 0.0,
            enabled: true,
            visibility: ScrollShadowVisibility::Auto,
            fade_color: None,
            height: None,
            max_h: Some(DEFAULT_MAX_HEIGHT),
            width: None,
            max_w: None,
            gap: 8.0,
            padding: 0.0,
            children: Vec::new(),
        }
    }

    /// Sets the element key (applied to the outer container; the scroll viewport
    /// uses `"{key}/viewport"` when keyed).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the primary scroll axis (`Vertical` by default).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self.both_axes = false;
        self
    }

    /// Enables two-axis scrolling (`scroll_xy`) with fades on all four edges.
    pub fn both_axes(mut self, both: bool) -> Self {
        self.both_axes = both;
        self
    }

    /// Sets the fade ramp depth in logical points (defaults to `40.0`).
    pub fn size(mut self, size: f32) -> Self {
        self.size = if size.is_finite() { size.max(0.0) } else { 0.0 };
        self
    }

    /// Sets the hidden-scroll distance (points) at which an `Auto` fade reaches
    /// full strength (`ScrollFade::full_at`). Zero uses Rune's default `15.0` pt ramp.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = if offset.is_finite() {
            offset.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// Enables or disables edge fade hints while keeping scroll behavior intact.
    pub fn is_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Selects automatic or fixed edge visibility.
    pub fn visibility(mut self, visibility: ScrollShadowVisibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// Surface color used by fixed-visibility gradient overlays (defaults to
    /// `theme.colors.background`).
    pub fn fade_color(mut self, color: rune::Color) -> Self {
        self.fade_color = Some(color);
        self
    }

    /// Sets a fixed viewport height in logical points (clears default `max_h`).
    pub fn h(mut self, height: f32) -> Self {
        self.height = Some(if height.is_finite() {
            height.max(0.0)
        } else {
            0.0
        });
        self.max_h = None;
        self
    }

    /// Sets the maximum viewport height in logical points (defaults to `240.0`).
    pub fn max_h(mut self, max_h: f32) -> Self {
        self.max_h = Some(if max_h.is_finite() {
            max_h.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Removes the default `240.0` pt height cap so a bounded flex parent can drive height.
    pub fn unbounded_h(mut self) -> Self {
        self.max_h = None;
        self
    }

    /// Sets a fixed viewport width in logical points.
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(if width.is_finite() {
            width.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Sets the maximum viewport width in logical points.
    pub fn max_w(mut self, max_w: f32) -> Self {
        self.max_w = Some(if max_w.is_finite() {
            max_w.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Sets the gap between children inside the scroll area (defaults to `8.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
        self
    }

    /// Sets uniform inner padding inside the scroll viewport.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = if padding.is_finite() {
            padding.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// Appends a child element to the scrollable content.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements to the scrollable content.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the scroll shadow element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let bg = self.fade_color.unwrap_or(tokens.theme.colors.background);
        let clear = bg.alpha(0.0);
        let depth = self.size;
        let horizontal = !self.both_axes && self.orientation.is_horizontal();

        let mut viewport = if horizontal {
            row().scroll_x().min_w(0.0).w_full()
        } else if self.both_axes {
            col().scroll_xy().min_w(0.0).min_h(0.0).w_full()
        } else {
            col().scroll(ScrollSpec::default()).min_h(0.0).w_full()
        };

        viewport = viewport.gap(self.gap).padding(self.padding);
        if let Some(h) = self.height {
            viewport = viewport.h(h);
        } else if let Some(max_h) = self.max_h {
            viewport = viewport.max_h(max_h);
        }
        if let Some(w) = self.width {
            viewport = viewport.w(w);
        } else if let Some(max_w) = self.max_w {
            viewport = viewport.max_w(max_w);
        }

        let fade_active =
            self.enabled && self.visibility != ScrollShadowVisibility::None && depth > 0.0;
        if fade_active && self.visibility == ScrollShadowVisibility::Auto {
            let mut fade = ScrollFade::strength(depth).linear();
            if self.offset > 0.0 {
                fade = fade.full_at(self.offset);
            }
            viewport = viewport.scroll_fade(fade);
        }

        viewport = viewport.children(self.children);

        let needs_overlay = fade_active && self.visibility != ScrollShadowVisibility::Auto;
        if !needs_overlay {
            if let Some(key) = self.key {
                viewport = viewport.key(key);
            }
            return viewport;
        }

        let mut wrapper = col().min_h(0.0).min_w(0.0);
        if let Some(w) = self.width {
            wrapper = wrapper.w(w);
        } else {
            wrapper = wrapper.w_full();
        }
        if let Some(h) = self.height {
            wrapper = wrapper.h(h);
        } else if let Some(max_h) = self.max_h {
            wrapper = wrapper.max_h(max_h);
        }
        if let Some(max_w) = self.max_w {
            wrapper = wrapper.max_w(max_w);
        }
        if let Some(key) = self.key {
            wrapper = wrapper.key(key);
        }

        wrapper = wrapper.child(viewport.key("viewport"));

        let show_top = self.visibility == ScrollShadowVisibility::Top
            || (self.visibility == ScrollShadowVisibility::Both && (!horizontal || self.both_axes));
        let show_bottom = self.visibility == ScrollShadowVisibility::Bottom
            || (self.visibility == ScrollShadowVisibility::Both && (!horizontal || self.both_axes));
        let show_left = self.visibility == ScrollShadowVisibility::Left
            || (self.visibility == ScrollShadowVisibility::Both && (horizontal || self.both_axes));
        let show_right = self.visibility == ScrollShadowVisibility::Right
            || (self.visibility == ScrollShadowVisibility::Both && (horizontal || self.both_axes));

        if show_top {
            wrapper = wrapper.child(
                el().key("fade-top")
                    .pin(Some(0.0), Some(0.0), Some(0.0), None)
                    .h(depth)
                    .linear_gradient(PI, [(0.0, bg), (1.0, clear)])
                    .a11y_hidden(),
            );
        }
        if show_bottom {
            wrapper = wrapper.child(
                el().key("fade-bottom")
                    .pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(depth)
                    .linear_gradient(0.0, [(0.0, bg), (1.0, clear)])
                    .a11y_hidden(),
            );
        }
        if show_left {
            wrapper = wrapper.child(
                el().key("fade-left")
                    .pin(Some(0.0), Some(0.0), None, Some(0.0))
                    .w(depth)
                    .linear_gradient(FRAC_PI_2, [(0.0, bg), (1.0, clear)])
                    .a11y_hidden(),
            );
        }
        if show_right {
            wrapper = wrapper.child(
                el().key("fade-right")
                    .pin(None, Some(0.0), Some(0.0), Some(0.0))
                    .w(depth)
                    .linear_gradient(-FRAC_PI_2, [(0.0, bg), (1.0, clear)])
                    .a11y_hidden(),
            );
        }
        wrapper
    }
}

impl Default for ScrollShadow {
    fn default() -> Self {
        Self::new()
    }
}
