//! HeroUI v3 [`HoverCard`] wrapping `rune_kit::HoverCard`.

use crate::core::Placement;
use rune::{El, Tx, col};
use rune_kit::{HoverCard as KitHoverCard, Kit};

use crate::components::common::hero_tokens;

use super::to_kit_placement;

/// Rich preview card anchored beside its trigger and styled with HeroUI overlay tokens.
///
/// Returns the keyed trigger in place and pushes the card surface into `layer`
/// when open.
pub struct HoverCard {
    trigger: Option<El>,
    body: Vec<El>,
    open: bool,
    placement: Placement,
    gutter: f32,
    width: Option<f32>,
    min_width: f32,
    max_width: f32,
    padding: f32,
    label: Option<String>,
    inner: KitHoverCard,
}

impl HoverCard {
    /// Creates a closed hover card keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            inner: KitHoverCard::new(key),
            trigger: None,
            body: Vec::new(),
            open: false,
            placement: Placement::Bottom,
            gutter: 8.0,
            width: None,
            min_width: 220.0,
            max_width: 340.0,
            padding: 12.0,
            label: None,
        }
    }

    /// Sets the trigger element anchored by this hover card.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Appends one element to the card body.
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    /// Appends multiple elements to the card body.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.body.extend(children);
        self
    }

    /// Controls whether the hover card is mounted into `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the preferred placement relative to the trigger (default [`Placement::Bottom`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the gap between trigger and card in points (default `8.0`).
    pub fn gutter(mut self, gutter: f32) -> Self {
        self.gutter = gutter;
        self
    }

    /// Fixes the card width in points.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = Some(width);
        }
        self
    }

    /// Sets the minimum card width in points (default `220.0`).
    pub fn min_width(mut self, width: f32) -> Self {
        if width.is_finite() && width >= 0.0 {
            self.min_width = width;
        }
        self
    }

    /// Sets the maximum card width in points (default `340.0`).
    pub fn max_width(mut self, width: f32) -> Self {
        if width.is_finite() && width >= 0.0 {
            self.max_width = width;
        }
        self
    }

    /// Sets the inner body padding in points (default `12.0`).
    pub fn padding(mut self, padding: f32) -> Self {
        if padding.is_finite() && padding >= 0.0 {
            self.padding = padding;
        }
        self
    }

    /// Sets the accessible name for the open hover card surface.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Called with `true` when the pointer enters the card and `false` when it leaves.
    pub fn on_hover<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.inner = self.inner.on_hover(f);
        self
    }

    /// Called with `true`/`false` and [`Tx`] when pointer hover changes over the card.
    pub fn on_hover_tx<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_hover_tx(f);
        self
    }

    /// Called when keyboard focus enters or leaves the trigger or card subtree.
    pub fn on_trigger_focus<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.inner = self.inner.on_trigger_focus(f);
        self
    }

    /// Called when `Escape` is pressed while the card is open.
    pub fn on_escape<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_escape(f);
        self
    }

    /// Mounts the hover card into `layer` when open and returns the keyed trigger element.
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        let theme = hero_tokens(k).theme.clone();
        let mut card = self
            .inner
            .open(self.open)
            .placement(to_kit_placement(self.placement))
            .gutter(self.gutter)
            .min_width(self.min_width)
            .max_width(self.max_width)
            .surface_fill(theme.colors.overlay.background);
        if let Some(width) = self.width {
            card = card.width(width);
        }
        if let Some(label) = self.label {
            card = card.label(label);
        }
        if let Some(trigger) = self.trigger {
            card = card.trigger(trigger);
        }
        if !self.body.is_empty() {
            let content = col()
                .w_full()
                .padding(self.padding)
                .gap(6.0)
                .children(self.body);
            card = card.child(content);
        }
        card.build(k, layer)
    }
}
