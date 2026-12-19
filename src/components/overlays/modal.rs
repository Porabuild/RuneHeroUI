//! HeroUI v3 [`Modal`] dialog built on `rune_headless::Dialog`.

use crate::core::{Backdrop, DialogRole};
use rune::{El, KeyEvent, KeyHandler, ScrollSpec, TextStyle, Tx, TxHandler, col, el, row, text};
use rune_kit::Kit;
use rune_kit::headless::{Dialog as HeadlessDialog, anchor_trigger, trigger_key};

use crate::components::common::{hero_tokens, nonblank};

use super::{apply_overlay_surface, backdrop_scrim, close_button_el};

/// Width preset for [`Modal`] and [`super::AlertDialog`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ModalSize {
    /// Extra small (`320` pt max width).
    Xs,
    /// Small (`384` pt max width).
    Sm,
    /// Medium (`448` pt max width, the default).
    #[default]
    Md,
    /// Large (`512` pt max width).
    Lg,
    /// Nearly fills the viewport while retaining an outer margin.
    Cover,
    /// Fills the viewport edge to edge with square corners.
    Full,
}

impl ModalSize {
    /// Every width preset in display order.
    pub const ALL: [ModalSize; 6] = [
        ModalSize::Xs,
        ModalSize::Sm,
        ModalSize::Md,
        ModalSize::Lg,
        ModalSize::Cover,
        ModalSize::Full,
    ];

    /// Maximum panel width in logical points, or `None` for [`Self::Cover`] and [`Self::Full`].
    pub const fn max_width(self) -> Option<f32> {
        match self {
            ModalSize::Xs => Some(320.0),
            ModalSize::Sm => Some(384.0),
            ModalSize::Md => Some(448.0),
            ModalSize::Lg => Some(512.0),
            ModalSize::Cover | ModalSize::Full => None,
        }
    }

    /// Human-readable label for this modal size.
    pub const fn label(self) -> &'static str {
        match self {
            ModalSize::Xs => "Xs",
            ModalSize::Sm => "Sm",
            ModalSize::Md => "Md",
            ModalSize::Lg => "Lg",
            ModalSize::Cover => "Cover",
            ModalSize::Full => "Full",
        }
    }
}

/// Modal dialog surface with HeroUI [`Backdrop`], [`DialogRole`], and [`ModalSize`] styling.
///
/// Pushes the scrim and modal panel into `layer` when open and returns the
/// optional trigger (or an empty placeholder element) in place.
pub struct Modal {
    key: String,
    open: bool,
    title: Option<String>,
    description: Option<String>,
    body: Vec<El>,
    footer: Option<El>,
    trigger: Option<El>,
    size: ModalSize,
    width: Option<f32>,
    backdrop: Backdrop,
    role: DialogRole,
    dismissible: bool,
    click_outside: Option<bool>,
    keyboard_dismiss_disabled: Option<bool>,
    close_button: bool,
    close_label: Option<String>,
    scrollable: bool,
    focus_return: Option<String>,
    on_close: Option<TxHandler>,
    on_key: Option<KeyHandler>,
}

impl Modal {
    /// Creates a closed modal keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            open: false,
            title: None,
            description: None,
            body: Vec::new(),
            footer: None,
            trigger: None,
            size: ModalSize::Md,
            width: None,
            backdrop: Backdrop::Opaque,
            role: DialogRole::Dialog,
            dismissible: true,
            click_outside: None,
            keyboard_dismiss_disabled: None,
            close_button: true,
            close_label: None,
            scrollable: false,
            focus_return: None,
            on_close: None,
            on_key: None,
        }
    }

    /// Controls whether the modal scrim and panel are mounted into `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the dialog heading and default accessible name.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = nonblank(title);
        self
    }

    /// Sets supporting text shown below the title and exposed as `aria-description`.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Replaces body content with a single element.
    pub fn body(mut self, content: El) -> Self {
        self.body = vec![content];
        self
    }

    /// Appends one element to the dialog body.
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    /// Appends multiple elements to the dialog body.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.body.extend(children);
        self
    }

    /// Sets the footer action row rendered below the body.
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Supplies an optional trigger element returned in place and targeted by focus return.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Sets the modal width preset (default [`ModalSize::Md`]).
    pub fn size(mut self, size: ModalSize) -> Self {
        self.size = size;
        self
    }

    /// Overrides the panel maximum width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = Some(width);
        }
        self
    }

    /// Sets the scrim style (`Opaque`, `Blur`, or `Transparent`).
    pub fn backdrop(mut self, backdrop: Backdrop) -> Self {
        self.backdrop = backdrop;
        self
    }

    /// Sets the ARIA landmark role (`Dialog` or `AlertDialog`).
    pub fn role(mut self, role: DialogRole) -> Self {
        self.role = role;
        self
    }

    /// Controls default outside-click and `Escape` dismissal (`true` by default).
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Overrides whether clicking the backdrop scrim requests dismissal.
    pub fn click_outside(mut self, close: bool) -> Self {
        self.click_outside = Some(close);
        self
    }

    /// Overrides whether `Escape` dismissal is suppressed.
    pub fn keyboard_dismiss_disabled(mut self, disabled: bool) -> Self {
        self.keyboard_dismiss_disabled = Some(disabled);
        self
    }

    /// Shows or hides the header close button (`true` by default).
    pub fn close_button(mut self, shown: bool) -> Self {
        self.close_button = shown;
        self
    }

    /// Overrides the accessible label on the header close button.
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = nonblank(label);
        self
    }

    /// Enables vertical scrolling inside the body while keeping header and footer pinned.
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// Overrides the element key receiving keyboard focus when the modal closes.
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.focus_return = nonblank(key);
        self
    }

    /// Called when the modal requests dismissal (close button, backdrop click, or `Escape`).
    pub fn on_close<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the modal requests dismissal.
    pub fn on_close_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased dismissal [`TxHandler`].
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    /// Chains a keyboard handler onto the dialog panel.
    pub fn on_key<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.on_key = Some(KeyHandler::new(f));
        self
    }

    /// Mounts the modal into `layer` when open and returns the trigger (or an empty placeholder).
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        self.build_inner(k, layer, true)
    }

    pub(crate) fn build_inner(mut self, k: &Kit, layer: &mut Vec<El>, render_header: bool) -> El {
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
        let radius = if self.size == ModalSize::Full {
            0.0
        } else {
            theme.layout.capped(theme.layout.radius_2xl())
        };
        let layer_margin = if self.size == ModalSize::Full {
            0.0
        } else {
            16.0
        };
        let role = match self.role {
            DialogRole::Dialog => "dialog",
            DialogRole::AlertDialog => "alertdialog",
        };
        let click_outside = self.click_outside.unwrap_or(self.dismissible);
        let close_disabled = self.keyboard_dismiss_disabled.unwrap_or(!self.dismissible);
        let show_close = render_header && self.close_button && self.on_close.is_some();
        let has_header =
            render_header && (self.title.is_some() || self.description.is_some() || show_close);

        let mut panel = col()
            .w_full()
            .shrink()
            .min_h(0.0)
            .child(HeadlessDialog::focus_shield());

        if let Some(max_w) = self.width.or_else(|| self.size.max_width()) {
            panel = panel.max_w(max_w);
        } else {
            panel = panel.h_full();
        }

        if has_header {
            let mut text_col = col().grow(1.0).shrink().min_w(0.0).gap(4.0);
            if let Some(ref title) = self.title {
                let title_font = TextStyle::new(16.0, 500.0).lh(24.0);
                text_col = text_col.child(
                    text(title.clone())
                        .key("title")
                        .font(title_font)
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
                .pt(pad)
                .pl(pad)
                .pr(if self.close_button && self.on_close.is_some() {
                    48.0
                } else {
                    pad
                })
                .pb(if self.body.is_empty() && self.footer.is_none() {
                    pad
                } else {
                    8.0
                })
                .gap(12.0)
                .items_start()
                .child(text_col);
            panel = panel.child(header);
        }

        if !self.body.is_empty() {
            let body_pt = if has_header { 0.0 } else { pad };
            let body_pb = if self.footer.is_some() { 12.0 } else { pad };
            let mut body_col = col()
                .key("body")
                .w_full()
                .shrink()
                .min_h(0.0)
                .px(pad)
                .pt(body_pt)
                .pb(body_pb)
                .gap(12.0);
            if matches!(self.size, ModalSize::Cover | ModalSize::Full) {
                body_col = body_col.grow(1.0);
            }
            if self.scrollable {
                body_col = body_col.scroll(ScrollSpec {
                    stick_bottom: false,
                });
            }
            panel = panel.child(body_col.children(self.body));
        }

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

        if show_close || (!render_header && self.close_button && self.on_close.is_some()) {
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

        let styled = apply_overlay_surface(k, panel, radius).token_motion(k.motion.overlay);
        let scrim = backdrop_scrim(&theme, self.backdrop).token_motion(k.motion.overlay);

        let mut dialog = HeadlessDialog::new(self.key)
            .open(true)
            .modal(true)
            .role(role)
            .click_outside(click_outside)
            .close_disabled(close_disabled)
            .scrim(scrim)
            .layer_box(col().padding(layer_margin).center())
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
        if let Some(on_key) = self.on_key {
            dialog = dialog.on_key_handler(on_key);
        }
        dialog.build(layer);
        trigger_el
    }
}
