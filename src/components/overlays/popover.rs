//! HeroUI v3 [`Popover`] wrapping `rune_kit::Popover` with HeroUI header close pill.

use crate::core::Placement;
use rune::{Color as Rgba, El, Shadow, Tx, TxHandler, col, row, text};
use rune_kit::{Kit, Popover as KitPopover};

use crate::components::common::{hero_tokens, nonblank};

use super::{close_button_el, to_kit_placement};

/// Anchored floating popover card styled with HeroUI v3 overlay tokens.
///
/// Returns the keyed trigger in place and pushes the scrim and floating card
/// into `layer` when open.
pub struct Popover {
    inner: KitPopover,
    title: Option<String>,
    label: Option<String>,
    description: Option<String>,
    body: Vec<El>,
    padding: f32,
    on_close: Option<TxHandler>,
}

impl Popover {
    /// Creates a closed popover keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            inner: KitPopover::new(key)
                .placement(to_kit_placement(Placement::Bottom))
                .gutter(8.0)
                .padding(0.0),
            title: None,
            label: None,
            description: None,
            body: Vec::new(),
            padding: 16.0,
            on_close: None,
        }
    }

    /// Sets the trigger element anchored by this popover.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.inner = self.inner.trigger(trigger);
        self
    }

    /// Sets the header title (renders a circular HeroUI close pill when `on_close` is set).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = nonblank(title);
        self
    }

    /// Sets the accessible name when no visible [`Self::title`] is rendered.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets supporting text rendered under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Appends one element to the popover body.
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    /// Appends multiple elements to the popover body.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.body.extend(children);
        self
    }

    /// Controls whether the floating popover is mounted into `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.inner = self.inner.open(open);
        self
    }

    /// Sets the preferred placement relative to the trigger (default [`Placement::Bottom`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.inner = self.inner.placement(to_kit_placement(placement));
        self
    }

    /// Sets the gap between trigger and popover surface in points (default `8.0`).
    pub fn gutter(mut self, gutter: f32) -> Self {
        self.inner = self.inner.gutter(gutter);
        self
    }

    /// Sets the inner body padding in points (default `16.0`).
    pub fn padding(mut self, padding: f32) -> Self {
        if padding.is_finite() && padding >= 0.0 {
            self.padding = padding;
        }
        self
    }

    /// Fixes the popover surface width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.inner = self.inner.width(width);
        self
    }

    /// Sets the minimum popover surface width in points.
    pub fn min_width(mut self, width: f32) -> Self {
        self.inner = self.inner.min_width(width);
        self
    }

    /// Sets the maximum popover surface width in points.
    pub fn max_width(mut self, width: f32) -> Self {
        self.inner = self.inner.max_width(width);
        self
    }

    /// Enables or disables the decorative pointer arrow facing the trigger.
    pub fn arrow(mut self, enabled: bool) -> Self {
        self.inner = self.inner.arrow(enabled);
        self
    }

    /// Sets the pointer arrow height in points (default `6.0`).
    pub fn arrow_size(mut self, size: f32) -> Self {
        self.inner = self.inner.arrow_size(size);
        self
    }

    /// Overrides whether `Escape` dismisses the open popover.
    pub fn close_on_escape(mut self, enabled: bool) -> Self {
        self.inner = self.inner.close_on_escape(enabled);
        self
    }

    /// Overrides the element key focus returns to when this popover closes.
    pub fn focus_return_key(mut self, key: impl Into<String>) -> Self {
        self.inner = self.inner.focus_return_key(key);
        self
    }

    /// Uses a passive outside-press observer instead of a blocking scrim when `true`.
    pub fn non_blocking_dismiss(mut self, enabled: bool) -> Self {
        self.inner = self.inner.non_blocking_dismiss(enabled);
        self
    }

    /// Called when the popover is dismissed via outside click, `Escape`, or close button.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        let close_copy = f.clone();
        self.on_close = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| close_copy(s)));
        self.inner = self.inner.on_close(f);
        self
    }

    /// Called with [`Tx`] when the popover is dismissed.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = std::rc::Rc::new(f);
        let for_btn = std::rc::Rc::clone(&f);
        self.on_close = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            for_btn(s, tx);
        }));
        self.inner = self
            .inner
            .on_close_tx(move |s: &mut S, tx: &mut Tx| f(s, tx));
        self
    }

    /// Mounts the popover overlay into `layer` when open and returns the keyed trigger element.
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

        let mut popover = self
            .inner
            .surface_fill(theme.colors.overlay.background)
            .shadows(shadows);

        if let Some(title) = self.title {
            // Omit `KitPopover::title` so the header close button renders as HeroUI's circular
            // pill (`close_button_el`) rather than `rune-kit`'s bare ghost glyph.
            popover = popover.label(self.label.unwrap_or_else(|| title.clone()));
            let mut content = col().w_full().shrink().min_h(0.0);
            let mut header = row()
                .key("header")
                .w_full()
                .px(self.padding)
                .pt(self.padding)
                .gap(8.0)
                .center_y()
                .justify_between()
                .child(
                    text(title)
                        .key("title")
                        .font(k.ty.body_medium)
                        .color(theme.colors.overlay.foreground)
                        .truncate(),
                );
            if self.on_close.is_some() {
                header = header.child(close_button_el(k, "close", "Close", self.on_close));
            }
            content = content.child(header);
            if let Some(ref desc) = self.description {
                content = content.child(
                    row().key("description").px(self.padding).pt(4.0).child(
                        text(desc.clone())
                            .font(k.ty.text_small)
                            .color(theme.colors.muted)
                            .wrap()
                            .shrink(),
                    ),
                );
            }
            content = content.child(
                col()
                    .w_full()
                    .px(self.padding)
                    .pt(if self.description.is_some() { 8.0 } else { 6.0 })
                    .pb(self.padding)
                    .shrink()
                    .min_h(0.0)
                    .children(self.body),
            );
            popover = popover.child(content);
        } else {
            if let Some(label) = self.label {
                popover = popover.label(label);
            }
            if let Some(desc) = self.description {
                popover = popover.description(desc);
            }
            popover = popover.padding(self.padding);
            for child in self.body {
                popover = popover.child(child);
            }
        }

        let mut pop_k = k.clone();
        pop_k.radius.md = theme.layout.capped(theme.layout.radius_3xl());
        popover.build(&pop_k, layer)
    }
}
