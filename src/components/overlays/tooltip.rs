//! HeroUI v3 [`Tooltip`] wrapping `rune_kit::Tooltip` with a dark inverse surface.

use crate::core::Placement;
use rune::{Color as Rgba, El, Shadow, Shape, Side, Transition, Tx, TxHandler, el, row, text};
use rune_kit::headless::{FloatingPlacement, Tooltip as HeadlessTooltip, tooltip_key};
use rune_kit::{Kit, Tooltip as KitTooltip, TooltipAppearance, TooltipStyle};

use crate::components::common::hero_tokens;

use super::to_kit_placement;

/// Pointer arrow height in logical points when [`Tooltip::show_arrow`] is enabled.
const TOOLTIP_ARROW_SIZE: f32 = 5.0;

/// Anchored tooltip with HeroUI's inverse surface, concise label, and optional arrow/content.
///
/// Returns the keyed trigger in place and pushes the tooltip surface into
/// `layer` when open.
pub struct Tooltip {
    key: String,
    trigger: Option<El>,
    label: Option<String>,
    children: Vec<El>,
    open: bool,
    placement: Placement,
    gutter: f32,
    show_arrow: bool,
    on_escape: Option<TxHandler>,
}

impl Tooltip {
    /// Creates a closed tooltip keyed `key` defaulting to [`Placement::Top`].
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            trigger: None,
            label: None,
            children: Vec::new(),
            open: false,
            placement: Placement::Top,
            gutter: 6.0,
            show_arrow: false,
            on_escape: None,
        }
    }

    /// Sets the trigger element described by this tooltip.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Sets concise tooltip label text rendered in the inverse foreground ink.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Appends custom tooltip content (for example a shortcut badge).
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Controls whether the tooltip is shown in `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the preferred placement relative to the trigger (default [`Placement::Top`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the gap between trigger and tooltip in points (default `6.0`).
    pub fn gutter(mut self, gutter: f32) -> Self {
        self.gutter = gutter;
        self
    }

    /// Shows or hides a decorative pointer arrow facing the trigger (`false` by default).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Called when `Escape` is pressed while the tooltip is open (WCAG 1.4.13).
    pub fn on_escape<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_escape = Some(TxHandler::new(f));
        self
    }

    /// Renders the tooltip surface into `layer` when open and returns the keyed trigger element.
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        let theme = hero_tokens(k).theme.clone();
        let solve = |c: Rgba| rune::theme::for_blend(c, theme.colors.surface.background);
        let shadows: Vec<Shadow> = theme
            .layout
            .overlay_shadow
            .iter()
            .map(|s| Shadow {
                color: solve(s.color),
                ..*s
            })
            .collect();
        let radius = theme.layout.capped(theme.layout.radius_md());
        let kit_placement = to_kit_placement(self.placement);
        let fill = theme.colors.background_inverse();
        let ink = theme.colors.background;

        if !self.show_arrow {
            let mut tip = KitTooltip::new(self.key)
                .appearance(TooltipAppearance::Standard)
                .placement(kit_placement)
                .gutter(self.gutter)
                .open(self.open);
            if let Some(trigger) = self.trigger {
                tip = tip.trigger(trigger);
            }
            if let Some(label) = self.label {
                tip = tip.label(label);
            }
            for child in self.children {
                tip = tip.child(child);
            }
            if let Some(on_escape) = self.on_escape {
                tip = tip.on_escape_handler(on_escape);
            }
            let style = TooltipStyle::from_kit(k, TooltipAppearance::Standard)
                .fill(fill)
                .ink(ink)
                .border(0.0, Rgba::TRANSPARENT)
                .radius(radius)
                .padding(10.0, 5.0)
                .max_width(320.0)
                .font(k.ty.small_medium)
                .shadows(shadows);
            return tip.render(&style, layer);
        }

        let panel_key = tooltip_key(&self.key);
        let (side, _) =
            rune::memo::anchor_placement(&panel_key).unwrap_or_else(|| kit_placement.split());
        let mut tip = HeadlessTooltip::new(self.key)
            .open(self.open)
            .floating(FloatingPlacement::new(kit_placement).gap(self.gutter + TOOLTIP_ARROW_SIZE));
        if let Some(trigger) = self.trigger {
            tip = tip.trigger(trigger);
        }
        if let Some(label) = self.label.clone() {
            tip = tip.label(label);
        }
        if let Some(on_escape) = self.on_escape {
            tip = tip.on_escape_handler(on_escape);
        }
        if !self.open {
            return tip.build(layer);
        }

        let mut body = row()
            .px(10.0)
            .py(5.0)
            .gap(6.0)
            .center_y()
            .max_w(320.0)
            .radius(radius)
            .fill(fill);
        if let Some(label) = self.label {
            body = body.child(
                text(label)
                    .font(k.ty.small_medium)
                    .color(ink)
                    .wrap()
                    .shrink()
                    .a11y_hidden(),
            );
        }
        for child in self.children {
            body = body.child(child);
        }
        body = body.child(tooltip_arrow_el(side, fill));
        let surface = k
            .elevate(body, &shadows)
            .transition(Transition::scale(0.96))
            .token_motion(k.motion.overlay);
        tip.content(surface).build(layer)
    }
}

fn tooltip_arrow_el(side: Side, fill: Rgba) -> El {
    let s = TOOLTIP_ARROW_SIZE;
    let strip =
        el().key("arrow")
            .unmirrored()
            .a11y_hidden()
            .shape_with(move |[w, h], _| match side {
                Side::Top => {
                    let cx = w * 0.5;
                    Shape::new().fill(vec![[cx - s, 0.0], [cx, s], [cx + s, 0.0]], fill)
                }
                Side::Bottom => {
                    let cx = w * 0.5;
                    Shape::new().fill(vec![[cx - s, s], [cx, 0.0], [cx + s, s]], fill)
                }
                Side::Left => {
                    let cy = h * 0.5;
                    Shape::new().fill(vec![[0.0, cy - s], [s, cy], [0.0, cy + s]], fill)
                }
                Side::Right => {
                    let cy = h * 0.5;
                    Shape::new().fill(vec![[s, cy - s], [0.0, cy], [s, cy + s]], fill)
                }
            });
    match side {
        Side::Top => strip.pin(Some(0.0), None, Some(0.0), Some(-s)).h(s),
        Side::Bottom => strip.pin(Some(0.0), Some(-s), Some(0.0), None).h(s),
        Side::Left => strip.pin(None, Some(0.0), Some(-s), Some(0.0)).w(s),
        Side::Right => strip.pin(Some(-s), Some(0.0), None, Some(0.0)).w(s),
    }
}
