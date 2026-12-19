//! HeroUI v3 [`AlertDialog`] built on [`Modal`] for critical confirmations.

use crate::core::{Backdrop, Color, DialogRole, Size, Variant};
use rune::{El, TextStyle, Tx, TxHandler, col, icon, row, text};
use rune_kit::Kit;

use crate::components::common::{hero_tokens, nonblank};

use super::modal::{Modal, ModalSize};
use super::{action_button_el, status_presentation};

/// Interrupting confirmation dialog with a status icon, title, description, and
/// cancel / confirm action buttons (`role="alertdialog"`).
///
/// Outside-click dismissal is disabled by default per WAI-ARIA APG; `Escape`
/// invokes [`Self::on_cancel`] unless [`Self::keyboard_dismiss_disabled`] is set.
pub struct AlertDialog {
    key: String,
    open: bool,
    color: Color,
    title: Option<String>,
    description: Option<String>,
    extra: Vec<El>,
    cancel_label: String,
    confirm_label: String,
    confirm_variant: Option<Variant>,
    size: ModalSize,
    backdrop: Backdrop,
    dismissible: bool,
    keyboard_dismiss_disabled: bool,
    close_button: bool,
    trigger: Option<El>,
    focus_return: Option<String>,
    on_cancel: Option<TxHandler>,
    on_confirm: Option<TxHandler>,
}

impl AlertDialog {
    /// Creates a closed destructive alert dialog keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            open: false,
            color: Color::Danger,
            title: None,
            description: None,
            extra: Vec::new(),
            cancel_label: "Cancel".to_owned(),
            confirm_label: "Confirm".to_owned(),
            confirm_variant: None,
            size: ModalSize::Md,
            backdrop: Backdrop::Blur,
            dismissible: false,
            keyboard_dismiss_disabled: false,
            close_button: false,
            trigger: None,
            focus_return: None,
            on_cancel: None,
            on_confirm: None,
        }
    }

    /// Controls whether the alert dialog is mounted into `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the semantic [`Color`] role driving the status icon and default confirm button style.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the alert heading text.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = nonblank(title);
        self
    }

    /// Sets the explanatory body text below the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Appends additional content beneath the title and description.
    pub fn child(mut self, child: El) -> Self {
        self.extra.push(child);
        self
    }

    /// Overrides the cancel button text (default `"Cancel"`).
    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// Overrides the confirm button text (default `"Confirm"`).
    pub fn confirm_label(mut self, label: impl Into<String>) -> Self {
        self.confirm_label = label.into();
        self
    }

    /// Overrides the confirm button visual [`Variant`].
    pub fn confirm_variant(mut self, variant: Variant) -> Self {
        self.confirm_variant = Some(variant);
        self
    }

    /// Sets the dialog width preset (default [`ModalSize::Md`]).
    pub fn size(mut self, size: ModalSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the scrim style (`Opaque`, `Blur`, or `Transparent`).
    pub fn backdrop(mut self, backdrop: Backdrop) -> Self {
        self.backdrop = backdrop;
        self
    }

    /// Enables or disables outside-click dismissal (default `false` per WAI-ARIA APG).
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Suppresses `Escape` dismissal when `true`.
    pub fn keyboard_dismiss_disabled(mut self, disabled: bool) -> Self {
        self.keyboard_dismiss_disabled = disabled;
        self
    }

    /// Shows or hides the header close button (default `false`).
    pub fn close_button(mut self, shown: bool) -> Self {
        self.close_button = shown;
        self
    }

    /// Supplies an optional trigger element returned in place.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Overrides the element key receiving keyboard focus when closed.
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.focus_return = nonblank(key);
        self
    }

    /// Called when the user presses Cancel, presses `Escape`, or dismisses the dialog.
    pub fn on_cancel<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_cancel_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the alert dialog is cancelled or dismissed.
    pub fn on_cancel_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased cancellation [`TxHandler`].
    pub fn on_cancel_handler(mut self, handler: TxHandler) -> Self {
        self.on_cancel = Some(handler);
        self
    }

    /// Called when the user presses the confirm button.
    pub fn on_confirm<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_confirm_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the user presses the confirm button.
    pub fn on_confirm_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased confirmation [`TxHandler`].
    pub fn on_confirm_handler(mut self, handler: TxHandler) -> Self {
        self.on_confirm = Some(handler);
        self
    }

    /// Mounts the alert dialog into `layer` when open and returns the trigger (or an empty placeholder).
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        let theme = hero_tokens(k).theme.clone();
        let (disc_bg, glyph_color, status_glyph) = status_presentation(&theme, self.color);
        let confirm_variant = self.confirm_variant.unwrap_or(match self.color {
            Color::Danger => Variant::Danger,
            _ => Variant::Primary,
        });

        let icon_disc = row()
            .key("status-icon")
            .size(40.0, 40.0)
            .center()
            .radius(20.0)
            .fill(disc_bg)
            .a11y_hidden()
            .child(icon(status_glyph, 20.0).color(glyph_color));

        let mut header_text = col().grow(1.0).shrink().min_w(0.0).gap(4.0);
        if let Some(ref title) = self.title {
            header_text = header_text.child(
                text(title.clone())
                    .key("title")
                    .font(TextStyle::new(16.0, 500.0).lh(24.0))
                    .color(theme.colors.overlay.foreground)
                    .wrap()
                    .w_full(),
            );
        }
        if let Some(ref description) = self.description {
            header_text = header_text.child(
                text(description.clone())
                    .key("description")
                    .font(k.ty.ui)
                    .color(theme.colors.muted)
                    .wrap()
                    .w_full(),
            );
        }

        let top_row = row()
            .w_full()
            .pr(if self.close_button && self.on_cancel.is_some() {
                24.0
            } else {
                0.0
            })
            .gap(14.0)
            .items_start()
            .child(icon_disc)
            .child(header_text);

        let mut content = col().w_full().gap(12.0).child(top_row);
        if !self.extra.is_empty() {
            content = content.children(self.extra);
        }

        let cancel_btn = action_button_el(
            k,
            &self.cancel_label,
            Variant::Tertiary,
            Size::Md,
            false,
            self.on_cancel.clone(),
        )
        .key("cancel");
        let confirm_btn = action_button_el(
            k,
            &self.confirm_label,
            confirm_variant,
            Size::Md,
            false,
            self.on_confirm,
        )
        .key("confirm");

        let footer = row()
            .gap(8.0)
            .items_center()
            .child(cancel_btn)
            .child(confirm_btn);

        let mut modal = Modal::new(self.key)
            .open(self.open)
            .role(DialogRole::AlertDialog)
            .size(self.size)
            .backdrop(self.backdrop)
            .click_outside(self.dismissible)
            .keyboard_dismiss_disabled(self.keyboard_dismiss_disabled)
            .close_button(self.close_button)
            .body(content)
            .footer(footer);
        if let Some(title) = self.title {
            modal = modal.title(title);
        }
        if let Some(description) = self.description {
            modal = modal.description(description);
        }
        if let Some(trigger) = self.trigger {
            modal = modal.trigger(trigger);
        }
        if let Some(focus_return) = self.focus_return {
            modal = modal.focus_return(focus_return);
        }
        if let Some(on_cancel) = self.on_cancel {
            modal = modal.on_close_handler(on_cancel);
        }
        modal.build_inner(k, layer, false)
    }
}
