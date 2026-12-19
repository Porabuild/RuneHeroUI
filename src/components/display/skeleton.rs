//! Skeleton — HeroUI v3 loading placeholder supporting shimmer, pulse, and static modes.
//!
//! Defaults to `theme.layout.skeleton_animation` (`SkeletonAnimation::Shimmer`),
//! using HeroUI's `surface-tertiary` fill at 70% alpha solved for the current
//! blend mode. Shimmer sweeps a linear gradient band inside a rounded clip;
//! pulse rides a shared wall-clock opacity [`Cycle`]. All bars are hidden from
//! assistive technology.

use std::f32::consts::FRAC_PI_2;

use crate::theme::SkeletonAnimation;
use rune::{Beat, Cycle, Easing, El, LoopSpec, Sequence, col, el};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

/// Tailwind `animate-pulse` stops (`1.0 -> 0.5 -> 1.0`) sampled smoothly over 2 s.
const SKELETON_PULSE_STOPS: &[(f32, f32)] = &[
    (0.0, 1.0),
    (0.0625, 0.981),
    (0.125, 0.927),
    (0.1875, 0.846),
    (0.25, 0.75),
    (0.3125, 0.654),
    (0.375, 0.573),
    (0.4375, 0.519),
    (0.5, 0.5),
    (0.5625, 0.519),
    (0.625, 0.573),
    (0.6875, 0.654),
    (0.75, 0.75),
    (0.8125, 0.846),
    (0.875, 0.927),
    (0.9375, 0.981),
    (1.0, 1.0),
];

/// Repeating opacity gate for the shimmer sheen. `LoopSpec::slide` parks at its
/// midpoint (`0.5`) under reduced motion, whereas a repeating `Sequence` holds
/// its first beat (`opacity: 0.0`), leaving the skeleton completely flat.
const SHIMMER_GATE: &[Beat] = &[
    Beat::new(0.0).opacity(0.0),
    Beat::new(0.04).opacity(1.0).easing(Easing::LINEAR),
    Beat::new(1.96).opacity(1.0).easing(Easing::LINEAR),
    Beat::new(2.0).opacity(0.0).easing(Easing::LINEAR),
];

const SKELETON_DEFAULT_HEIGHT: f32 = 24.0;
const SKELETON_LINE_HEIGHT: f32 = 14.0;
const SKELETON_LINE_GAP: f32 = 8.0;
const SKELETON_LAST_LINE_FRAC: f32 = 0.6;
const SKELETON_DEFAULT_FPS: f32 = 30.0;
const SKELETON_PERIOD_SECS: f64 = 2.0;

fn non_neg(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// HeroUI v3 loading skeleton placeholder.
pub struct Skeleton {
    key: Option<String>,
    width: Option<f32>,
    height: Option<f32>,
    radius: Option<f32>,
    color: Option<rune::Color>,
    animation: Option<SkeletonAnimation>,
    lines: Option<usize>,
    fps: f32,
    children: Vec<El>,
}

impl Skeleton {
    /// Creates a skeleton placeholder inheriting `theme.layout.skeleton_animation`.
    pub fn new() -> Self {
        Self {
            key: None,
            width: None,
            height: None,
            radius: None,
            color: None,
            animation: None,
            lines: None,
            fps: SKELETON_DEFAULT_FPS,
            children: Vec::new(),
        }
    }

    /// Sets the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets a fixed width in logical points (stretches to parent width when unset).
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(non_neg(width));
        self
    }

    /// Sets a fixed height in logical points (defaults to `24.0` for a leaf block
    /// or `14.0` per bar when [`Self::lines`] is set).
    pub fn h(mut self, height: f32) -> Self {
        self.height = Some(non_neg(height));
        self
    }

    /// Sets both width and height in logical points.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = Some(non_neg(width));
        self.height = Some(non_neg(height));
        self
    }

    /// Configures a circular placeholder of `diameter` points (`d × d`, radius `d / 2`).
    pub fn circle(mut self, diameter: f32) -> Self {
        let d = non_neg(diameter);
        self.width = Some(d);
        self.height = Some(d);
        self.radius = Some(d * 0.5);
        self.lines = None;
        self
    }

    /// Overrides the corner radius (defaults to `theme.layout.radius_md()`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(non_neg(radius));
        self
    }

    /// Overrides the placeholder base fill color.
    pub fn color(mut self, color: rune::Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the animation mode (`Shimmer`, `Pulse`, or `None`).
    pub fn animation(mut self, animation: SkeletonAnimation) -> Self {
        self.animation = Some(animation);
        self
    }

    /// Renders `count` stacked text placeholder bars, shortening the last bar
    /// to 60% width when `count > 1`.
    pub fn lines(mut self, count: usize) -> Self {
        self.lines = Some(count);
        self
    }

    /// Sets the animation sampling frequency in Hz (`30.0` by default; `0.0`
    /// uses display rate).
    pub fn fps(mut self, fps: f32) -> Self {
        self.fps = if fps.is_finite() && fps > 0.0 {
            fps.max(1.0)
        } else {
            Cycle::DISPLAY_RATE
        };
        self
    }

    /// Appends a child element inside a composed skeleton wrapper.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements inside a composed skeleton wrapper.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the skeleton element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let animation = self.animation.unwrap_or(theme.layout.skeleton_animation);
        let radius = self
            .radius
            .unwrap_or_else(|| theme.layout.capped(theme.layout.radius_md()));
        let base_fill = self.color.unwrap_or_else(|| {
            rune::theme::for_blend(
                theme.colors.surface_tertiary.alpha(0.7),
                theme.colors.surface.background,
            )
        });
        let shimmer_peak = rune::theme::for_blend(
            rune::Color::WHITE.alpha(if k.dark { 0.16 } else { 0.92 }),
            base_fill,
        );
        let shimmer_clear = shimmer_peak.alpha(0.0);
        let fps = self.fps;

        let make_block = |mut node: El, block_h: Option<f32>| -> El {
            if let Some(h) = block_h {
                node = node.h(h);
            }
            node = node.radius(radius).fill(base_fill).a11y_hidden();
            match animation {
                SkeletonAnimation::None => node,
                SkeletonAnimation::Pulse => node.cycle(Cycle {
                    period: SKELETON_PERIOD_SECS as f32,
                    phase: 0.0,
                    stops: SKELETON_PULSE_STOPS,
                    still: 1.0,
                    fps,
                }),
                SkeletonAnimation::Shimmer => {
                    let sheen = el()
                        .key("sheen")
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .linear_gradient(
                            FRAC_PI_2,
                            [
                                (0.0, shimmer_clear),
                                (0.5, shimmer_peak),
                                (1.0, shimmer_clear),
                            ],
                        )
                        .looping(
                            LoopSpec::slide(SKELETON_PERIOD_SECS, [-1.0, 0.0], [1.0, 0.0])
                                .easing(Easing::LINEAR)
                                .fps(fps),
                        )
                        .a11y_hidden();
                    let sheen_gate = el()
                        .key("sheen-gate")
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .sequence(Sequence::new(SHIMMER_GATE).repeating().fps(fps))
                        .a11y_hidden()
                        .child(sheen);
                    node.clip_rounded(radius).child(sheen_gate)
                }
            }
        };

        if let Some(count) = self.lines {
            let line_h = self.height.unwrap_or(SKELETON_LINE_HEIGHT);
            let mut stack = col().gap(SKELETON_LINE_GAP).a11y_hidden();
            if let Some(key) = self.key {
                stack = stack.key(key);
            }
            stack = match self.width {
                Some(w) => stack.w(w),
                None => stack.w_full(),
            };
            for i in 0..count {
                let line = el().key(format!("line-{i}"));
                let line = if count > 1 && i + 1 == count {
                    line.w_frac(SKELETON_LAST_LINE_FRAC)
                } else {
                    line.w_full()
                };
                stack = stack.child(make_block(line, Some(line_h)));
            }
            return stack;
        }

        let has_children = !self.children.is_empty();
        let mut root = match self.width {
            Some(w) => el().w(w),
            None => el().w_full(),
        };
        if let Some(key) = self.key {
            root = root.key(key);
        }
        let block_h = self
            .height
            .or_else(|| (!has_children).then_some(SKELETON_DEFAULT_HEIGHT));
        if has_children {
            root = root.children(self.children);
        }
        make_block(root, block_h)
    }
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}
