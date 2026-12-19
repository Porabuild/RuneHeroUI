//! HeroUI v3 [`Toast`], [`ToastRegion`], [`ToastItem`], and [`ToastPlacement`].

use crate::core::{Color, Size, Variant};
use rune::{El, LiveRegion, Transition, Tx, TxHandler, col, el, icon, row, text};
use rune_kit::Kit;
use rune_kit::headless::{Toast as HeadlessToast, ToastRegion as HeadlessToastRegion};

use crate::components::common::{hero_tokens, nonblank};

use super::{
    ActionFn, action_button_el, apply_overlay_surface, close_button_el, make_action_fn,
    make_action_fn_tx, status_presentation,
};

/// Corner or edge where a [`ToastRegion`] stacks notifications.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastPlacement {
    /// Top-left corner of the window.
    TopStart,
    /// Top center of the window.
    Top,
    /// Top-right corner of the window.
    TopEnd,
    /// Bottom-left corner of the window.
    BottomStart,
    /// Bottom center of the window.
    Bottom,
    /// Bottom-right corner of the window (the default).
    #[default]
    BottomEnd,
}

impl ToastPlacement {
    /// Every toast placement in declaration order.
    pub const ALL: [ToastPlacement; 6] = [
        ToastPlacement::TopStart,
        ToastPlacement::Top,
        ToastPlacement::TopEnd,
        ToastPlacement::BottomStart,
        ToastPlacement::Bottom,
        ToastPlacement::BottomEnd,
    ];

    /// Human-readable label for this placement.
    pub const fn label(self) -> &'static str {
        match self {
            ToastPlacement::TopStart => "Top start",
            ToastPlacement::Top => "Top",
            ToastPlacement::TopEnd => "Top end",
            ToastPlacement::BottomStart => "Bottom start",
            ToastPlacement::Bottom => "Bottom",
            ToastPlacement::BottomEnd => "Bottom end",
        }
    }

    const fn is_top(self) -> bool {
        matches!(
            self,
            ToastPlacement::TopStart | ToastPlacement::Top | ToastPlacement::TopEnd
        )
    }

    const fn is_center(self) -> bool {
        matches!(self, ToastPlacement::Top | ToastPlacement::Bottom)
    }

    const fn pin_edges(self, inset: f32) -> [Option<f32>; 4] {
        match self {
            ToastPlacement::TopStart => [Some(inset), Some(inset), None, None],
            ToastPlacement::Top => [Some(inset), Some(inset), Some(inset), None],
            ToastPlacement::TopEnd => [None, Some(inset), Some(inset), None],
            ToastPlacement::BottomStart => [Some(inset), None, None, Some(inset)],
            ToastPlacement::Bottom => [Some(inset), None, Some(inset), Some(inset)],
            ToastPlacement::BottomEnd => [None, None, Some(inset), Some(inset)],
        }
    }
}

/// Data model describing one notification rendered by [`ToastRegion`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastItem {
    id: String,
    title: String,
    description: Option<String>,
    color: Color,
    action_label: Option<String>,
    closable: bool,
}

impl ToastItem {
    /// Creates a neutral, dismissible toast item with `id` and `title`.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            color: Color::Default,
            action_label: None,
            closable: true,
        }
    }

    /// Sets supporting description text under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets the semantic status [`Color`] role.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets an optional inline action button label.
    pub fn action_label(mut self, label: impl Into<String>) -> Self {
        self.action_label = nonblank(label);
        self
    }

    /// Controls whether a dismiss button is rendered (default `true`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Returns this toast's stable identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns this toast's headline.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns this toast's optional description.
    pub fn description_text(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Returns this toast's semantic [`Color`] role.
    pub fn status_color(&self) -> Color {
        self.color
    }

    /// Returns this toast's optional action button label.
    pub fn action_text(&self) -> Option<&str> {
        self.action_label.as_deref()
    }

    /// Returns whether this toast displays a dismiss button.
    pub fn is_closable(&self) -> bool {
        self.closable
    }
}

/// Single notification card wrapping `rune_headless::Toast` with HeroUI status styling.
pub struct Toast {
    key: String,
    title: String,
    description: Option<String>,
    color: Color,
    width: f32,
    closable: bool,
    action_label: Option<String>,
    on_action: Option<TxHandler>,
    on_dismiss: Option<TxHandler>,
}

/// Default toast card width in logical points.
const DEFAULT_TOAST_WIDTH: f32 = 368.0;

impl Toast {
    /// Creates a neutral toast keyed `key` with headline `title`.
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            color: Color::Default,
            width: DEFAULT_TOAST_WIDTH,
            closable: true,
            action_label: None,
            on_action: None,
            on_dismiss: None,
        }
    }

    /// Creates a toast builder pre-populated from a [`ToastItem`].
    pub fn from_item(item: &ToastItem) -> Self {
        Self {
            key: item.id.clone(),
            title: item.title.clone(),
            description: item.description.clone(),
            color: item.color,
            width: DEFAULT_TOAST_WIDTH,
            closable: item.closable,
            action_label: item.action_label.clone(),
            on_action: None,
            on_dismiss: None,
        }
    }

    /// Sets supporting text under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets the semantic status [`Color`] role.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Fixes the toast width in points (default `340.0`).
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = width;
        }
        self
    }

    /// Shows or hides the trailing close button (default `true`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Adds a compact secondary action button label.
    pub fn action_label(mut self, label: impl Into<String>) -> Self {
        self.action_label = nonblank(label);
        self
    }

    /// Called when the toast action button is pressed.
    pub fn on_action<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_action_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the toast action button is pressed.
    pub fn on_action_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_action_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased action [`TxHandler`].
    pub fn on_action_handler(mut self, handler: TxHandler) -> Self {
        self.on_action = Some(handler);
        self
    }

    /// Called when the dismiss close button is pressed.
    pub fn on_dismiss<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_dismiss_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the dismiss close button is pressed.
    pub fn on_dismiss_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_dismiss_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased dismiss [`TxHandler`].
    pub fn on_dismiss_handler(mut self, handler: TxHandler) -> Self {
        self.on_dismiss = Some(handler);
        self
    }

    /// Builds the toast card element for mounting inside a [`ToastRegion`].
    pub fn build(self, k: &Kit) -> El {
        let theme = hero_tokens(k).theme.clone();
        let (disc_bg, glyph_color, status_glyph) = status_presentation(&theme, self.color);
        let radius = theme.layout.capped(theme.layout.radius_xl());
        let (role, live) = match self.color {
            Color::Danger | Color::Warning => ("alert", LiveRegion::Assertive),
            _ => ("status", LiveRegion::Polite),
        };

        let icon_disc = row()
            .key("icon")
            .size(28.0, 28.0)
            .center()
            .radius(14.0)
            .fill(disc_bg)
            .a11y_hidden()
            .child(icon(status_glyph, 16.0).color(glyph_color));

        let mut text_col = col().grow(1.0).shrink().min_w(0.0).gap(2.0).a11y_hidden();
        text_col = text_col.child(
            text(self.title.clone())
                .key("title")
                .font(k.ty.ui_medium)
                .color(theme.colors.overlay.foreground)
                .wrap()
                .w_full(),
        );
        if let Some(ref desc) = self.description {
            text_col = text_col.child(
                text(desc.clone())
                    .key("description")
                    .font(k.ty.small)
                    .color(theme.colors.muted)
                    .wrap()
                    .w_full(),
            );
        }

        let mut top = row()
            .w_full()
            .gap(10.0)
            .items_start()
            .child(icon_disc)
            .child(text_col);
        if self.closable {
            top = top.child(close_button_el(
                k,
                &format!("{}-dismiss", self.key),
                "Dismiss notification",
                self.on_dismiss,
            ));
        }

        let mut body = col().w(self.width).padding(12.0).gap(10.0).child(top);
        if let Some(action_label) = self.action_label {
            let btn = action_button_el(
                k,
                &action_label,
                Variant::Secondary,
                Size::Sm,
                false,
                self.on_action,
            )
            .key(format!("{}-action", self.key));
            body = body.child(row().pl(38.0).child(btn));
        }

        let surface = apply_overlay_surface(k, body, radius);
        let mut toast = HeadlessToast::new(self.key)
            .role(role)
            .live_region(live)
            .label(self.title)
            .content(surface);
        if let Some(desc) = self.description {
            toast = toast.description(desc);
        }
        toast
            .build()
            .transition(Transition::move_edge(rune::Edge::Bottom))
            .token_motion(k.motion.overlay)
    }
}

/// Pinned overlay container mounting a stack of [`Toast`] notifications into `layer`.
pub struct ToastRegion {
    key: String,
    placement: ToastPlacement,
    inset: f32,
    gap: f32,
    items: Vec<ToastItem>,
    toasts: Vec<El>,
    on_dismiss: Option<ActionFn>,
    on_action: Option<ActionFn>,
}

impl Default for ToastRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastRegion {
    /// Creates a toast region pinned to [`ToastPlacement::BottomEnd`].
    pub fn new() -> Self {
        Self {
            key: "toast-region".to_owned(),
            placement: ToastPlacement::BottomEnd,
            inset: 24.0,
            gap: 12.0,
            items: Vec::new(),
            toasts: Vec::new(),
            on_dismiss: None,
            on_action: None,
        }
    }

    /// Overrides the region element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Sets which window edge or corner the toast stack anchors to.
    pub fn placement(mut self, placement: ToastPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the outer distance in points from the pinned window edges (default `24.0`).
    pub fn inset(mut self, inset: f32) -> Self {
        if inset.is_finite() && inset >= 0.0 {
            self.inset = inset;
        }
        self
    }

    /// Sets vertical spacing between stacked toasts in points (default `12.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        if gap.is_finite() && gap >= 0.0 {
            self.gap = gap;
        }
        self
    }

    /// Appends one [`ToastItem`] to be built with the region's callbacks.
    pub fn item(mut self, item: ToastItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`ToastItem`] entries.
    pub fn items(mut self, items: impl IntoIterator<Item = ToastItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Appends a pre-built toast element from [`Toast::build`].
    pub fn toast(mut self, toast: El) -> Self {
        self.toasts.push(toast);
        self
    }

    /// Called with `(state, toast_id)` when a [`ToastItem`]'s dismiss button is pressed.
    pub fn on_dismiss<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_dismiss = Some(make_action_fn(f));
        self
    }

    /// Called with `(state, toast_id, tx)` when a [`ToastItem`]'s dismiss button is pressed.
    pub fn on_dismiss_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_dismiss = Some(make_action_fn_tx(f));
        self
    }

    /// Called with `(state, toast_id)` when a [`ToastItem`]'s action button is pressed.
    pub fn on_action<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_action = Some(make_action_fn(f));
        self
    }

    /// Called with `(state, toast_id, tx)` when a [`ToastItem`]'s action button is pressed.
    pub fn on_action_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_action = Some(make_action_fn_tx(f));
        self
    }

    /// Pushes the toast stack region into `layer` (when non-empty) and returns an empty placeholder.
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        let mut built = self.toasts;
        for item in &self.items {
            let mut toast = Toast::from_item(item);
            if let Some(ref on_dismiss) = self.on_dismiss {
                let cb = on_dismiss.clone();
                let id = item.id.clone();
                toast = toast.on_dismiss_handler(TxHandler::from_erased(move |state, tx| {
                    cb(state, &id, tx);
                }));
            }
            if let Some(ref on_action) = self.on_action {
                let cb = on_action.clone();
                let id = item.id.clone();
                toast = toast.on_action_handler(TxHandler::from_erased(move |state, tx| {
                    cb(state, &id, tx);
                }));
            }
            built.push(toast.build(k));
        }

        if built.is_empty() {
            return el();
        }

        if self.placement.is_top() {
            built.reverse();
        }

        let [left, top, right, bottom] = self.placement.pin_edges(self.inset);
        let mut region = HeadlessToastRegion::new()
            .key(self.key)
            .pin(left, top, right, bottom)
            .gap(self.gap)
            .toasts(built)
            .build();
        if self.placement.is_center() {
            region = region.items_center();
        }
        layer.push(region);
        el()
    }
}
