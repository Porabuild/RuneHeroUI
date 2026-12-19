//! HeroUI v3 edge-anchored [`Drawer`] overlay built on `rune_headless::Dialog`.

use crate::core::{Backdrop, DialogRole};
use rune::{Edge, El, ScrollSpec, TextStyle, Transition, Tx, TxHandler, col, el, row, text};
use rune_kit::Kit;
use rune_kit::headless::{Dialog as HeadlessDialog, anchor_trigger, drawer_key, trigger_key};

use crate::components::common::{hero_tokens, nonblank};

use super::{apply_overlay_corners, backdrop_scrim, close_button_el};

/// Window edge to which a [`Drawer`] is anchored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerSide {
    /// Slides in from the leading (left in LTR) edge.
    Left,
    /// Slides in from the trailing (right in LTR) edge (the default).
    #[default]
    Right,
    /// Slides down from the top edge.
    Top,
    /// Slides up from the bottom edge.
    Bottom,
}

impl DrawerSide {
    /// Every drawer edge in declaration order.
    pub const ALL: [DrawerSide; 4] = [
        DrawerSide::Left,
        DrawerSide::Right,
        DrawerSide::Top,
        DrawerSide::Bottom,
    ];

    /// Human-readable name for this drawer side.
    pub const fn label(self) -> &'static str {
        match self {
            DrawerSide::Left => "Left",
            DrawerSide::Right => "Right",
            DrawerSide::Top => "Top",
            DrawerSide::Bottom => "Bottom",
        }
    }

    const fn edge(self) -> Edge {
        match self {
            DrawerSide::Left => Edge::Leading,
            DrawerSide::Right => Edge::Trailing,
            DrawerSide::Top => Edge::Top,
            DrawerSide::Bottom => Edge::Bottom,
        }
    }

    const fn is_vertical_edge(self) -> bool {
        matches!(self, DrawerSide::Top | DrawerSide::Bottom)
    }
}

/// Edge-anchored drawer / sheet overlay supporting all four window edges and HeroUI [`Backdrop`].
///
/// Pushes the backdrop scrim and edge-anchored panel into `layer` when open and
/// returns the optional trigger (or an empty placeholder) in place.
pub struct Drawer {
    key: String,
    open: bool,
    side: DrawerSide,
    extent: Option<f32>,
    backdrop: Backdrop,
    role: DialogRole,
    title: Option<String>,
    description: Option<String>,
    body: Vec<El>,
    footer: Option<El>,
    trigger: Option<El>,
    dismissible: bool,
    close_button: bool,
    close_label: Option<String>,
    grabber: Option<bool>,
    scrollable: bool,
    focus_return: Option<String>,
    on_close: Option<TxHandler>,
}

impl Drawer {
    /// Creates a closed drawer keyed `key` anchored to [`DrawerSide::Right`].
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            open: false,
            side: DrawerSide::Right,
            extent: None,
            backdrop: Backdrop::Opaque,
            role: DialogRole::Dialog,
            title: None,
            description: None,
            body: Vec::new(),
            footer: None,
            trigger: None,
            dismissible: true,
            close_button: true,
            close_label: None,
            grabber: None,
            scrollable: true,
            focus_return: None,
            on_close: None,
        }
    }

    /// Controls whether the drawer is mounted into `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Chooses which window edge the drawer slides from.
    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    /// Sets the drawer width (for `Left`/`Right`, default `384` pt) or height
    /// (for `Top`/`Bottom`, default `320` pt).
    pub fn extent(mut self, extent: f32) -> Self {
        if extent.is_finite() && extent > 0.0 {
            self.extent = Some(extent);
        }
        self
    }

    /// Sets the scrim style (`Opaque`, `Blur`, or `Transparent`).
    pub fn backdrop(mut self, backdrop: Backdrop) -> Self {
        self.backdrop = backdrop;
        self
    }

    /// Sets the ARIA role (`Dialog` or `AlertDialog`).
    pub fn role(mut self, role: DialogRole) -> Self {
        self.role = role;
        self
    }

    /// Sets the drawer header title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = nonblank(title);
        self
    }

    /// Sets supporting text below the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Appends one element to the drawer body.
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    /// Appends multiple elements to the drawer body.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.body.extend(children);
        self
    }

    /// Sets the pinned footer row.
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Supplies an optional trigger element returned in place and used for focus return.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Controls outside-click and `Escape` dismissal (default `true`).
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Shows or hides the header close button (default `true`).
    pub fn close_button(mut self, shown: bool) -> Self {
        self.close_button = shown;
        self
    }

    /// Overrides the accessible label on the close button.
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = nonblank(label);
        self
    }

    /// Shows or hides the decorative grabber pill (shown by default on `Top`/`Bottom` drawers).
    pub fn grabber(mut self, shown: bool) -> Self {
        self.grabber = Some(shown);
        self
    }

    /// Enables or disables vertical scrolling in the drawer body (default `true`).
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// Overrides the element key receiving focus when the drawer closes.
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.focus_return = nonblank(key);
        self
    }

    /// Called when the drawer requests dismissal.
    pub fn on_close<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the drawer requests dismissal.
    pub fn on_close_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased dismissal [`TxHandler`].
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    /// Mounts the drawer into `layer` when open and returns the trigger (or an empty placeholder).
    pub fn build(mut self, k: &Kit, layer: &mut Vec<El>) -> El {
        let trig_key = trigger_key(&self.key);
        let has_trigger = self.trigger.is_some();
        let trigger_el = match self.trigger.take() {
            Some(t) => anchor_trigger(trig_key.clone(), Some(t)),
            None => el(),
        };
        if !self.open {
            return trigger_el;
        }

        let theme = hero_tokens(k).theme.clone();
        let pad = 24.0;
        let r = theme.layout.capped(theme.layout.radius_2xl());
        let (extent, corners, layer_box) = match self.side {
            DrawerSide::Left => (
                self.extent.unwrap_or(384.0),
                [0.0, r, r, 0.0],
                col().items_start().justify_start(),
            ),
            DrawerSide::Right => (
                self.extent.unwrap_or(384.0),
                [r, 0.0, 0.0, r],
                col().items_end().justify_start(),
            ),
            DrawerSide::Top => (
                self.extent.unwrap_or(320.0),
                [0.0, 0.0, r, r],
                col().items_stretch().justify_start(),
            ),
            DrawerSide::Bottom => (
                self.extent.unwrap_or(320.0),
                [r, r, 0.0, 0.0],
                col().items_stretch().justify_end(),
            ),
        };

        let mut panel = col()
            .min_w(0.0)
            .min_h(0.0)
            .child(HeadlessDialog::focus_shield());
        panel = if self.side.is_vertical_edge() {
            panel.w_full().h(extent)
        } else {
            panel.w(extent).h_full()
        };

        let show_grabber = self.grabber.unwrap_or(self.side.is_vertical_edge());
        let grabber_el = || {
            row()
                .key("grabber")
                .w_full()
                .pt(16.0)
                .pb(0.0)
                .center()
                .a11y_hidden()
                .child(
                    el().size(36.0, 4.0)
                        .radius(theme.layout.radius_xs())
                        .fill(theme.colors.separator),
                )
        };
        if show_grabber && self.side != DrawerSide::Top {
            panel = panel.child(grabber_el());
        }

        let show_close = self.close_button && self.on_close.is_some();
        let has_header = self.title.is_some() || self.description.is_some();
        if has_header {
            let mut text_col = col().grow(1.0).shrink().min_w(0.0).gap(4.0);
            if let Some(ref title) = self.title {
                text_col = text_col.child(
                    text(title.clone())
                        .key("title")
                        .font(TextStyle::new(16.0, 500.0).lh(24.0))
                        .color(theme.colors.overlay.foreground)
                        .wrap()
                        .w_full(),
                );
            }
            if let Some(ref description) = self.description {
                text_col = text_col.child(
                    text(description.clone())
                        .key("description")
                        .font(k.ty.ui)
                        .color(theme.colors.muted)
                        .wrap()
                        .w_full(),
                );
            }
            let header = row()
                .key("header")
                .w_full()
                .pl(pad)
                .pr(if show_close { 48.0 } else { pad })
                .pt(if show_grabber && self.side != DrawerSide::Top {
                    16.0
                } else {
                    pad
                })
                .pb(0.0)
                .gap(12.0)
                .items_start()
                .child(text_col);
            panel = panel.child(header);
        }

        let mut body_col = col()
            .key("body")
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .px(pad)
            .pt(if has_header { 8.0 } else { pad })
            .pb(16.0)
            .gap(12.0);
        if self.scrollable {
            body_col = body_col.scroll(ScrollSpec {
                stick_bottom: false,
            });
        }
        panel = panel.child(body_col.children(self.body));

        if let Some(footer) = self.footer {
            panel = panel.child(
                row()
                    .key("footer")
                    .w_full()
                    .px(pad)
                    .pb(pad)
                    .pt(8.0)
                    .gap(8.0)
                    .items_center()
                    .justify_end()
                    .child(footer),
            );
        }

        if show_grabber && self.side == DrawerSide::Top {
            panel = panel.child(grabber_el());
        }

        if show_close {
            let close_label = self.close_label.as_deref().unwrap_or("Close");
            panel = panel.child(
                close_button_el(k, "close", close_label, self.on_close.clone()).pin(
                    None,
                    Some(16.0),
                    Some(16.0),
                    None,
                ),
            );
        }

        let styled = apply_overlay_corners(k, panel, corners)
            .transition(Transition::move_edge(self.side.edge()))
            .token_motion(k.motion.disclosure);
        let scrim = backdrop_scrim(&theme, self.backdrop).token_motion(k.motion.disclosure);

        let role = match self.role {
            DialogRole::Dialog => "dialog",
            DialogRole::AlertDialog => "alertdialog",
        };
        let mut dialog = HeadlessDialog::new(self.key.clone())
            .content_key(drawer_key(&self.key))
            .open(true)
            .modal(true)
            .role(role)
            .click_outside(self.dismissible)
            .close_disabled(!self.dismissible)
            .scrim(scrim)
            .layer_box(layer_box)
            .content(styled);
        if let Some(title) = self.title {
            dialog = dialog.label(title);
        }
        if let Some(description) = self.description {
            dialog = dialog.description(description);
        }
        if let Some(ret) = self
            .focus_return
            .or_else(|| has_trigger.then_some(trig_key))
        {
            dialog = dialog.focus_return(ret);
        }
        if let Some(on_close) = self.on_close {
            dialog = dialog.on_close_handler(on_close);
        }
        dialog.build(layer);
        trigger_el
    }
}
