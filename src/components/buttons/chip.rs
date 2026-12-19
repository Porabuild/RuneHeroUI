//! HeroUI v3 `Chip` with semantic roles, icons, and optional dismiss trigger.

use crate::core::{Color, Size};
use crate::theme::{IconName, chip_colors};
use rune::{Cursor, El, IntoPressHandler, TextStyle, Tx, TxHandler, icon, row, text};
use rune_kit::Kit;

pub use crate::core::ChipVariant;

use crate::components::common::{
    apply_focus_ring, disabled_opacity, hero_tokens, nonblank, scoped_key,
};

use super::{apply_opt_key, chain_press_handlers};

enum Slot {
    Icon(IconName),
    El(El),
}

/// Compact pill label supporting four [`ChipVariant`]s, semantic [`Color`]
/// roles, leading/trailing icons, and an optional dismiss button.
pub struct Chip {
    label: String,
    key: Option<String>,
    variant: ChipVariant,
    color: Color,
    size: Size,
    radius: Option<f32>,
    is_disabled: bool,
    leading: Option<Slot>,
    trailing: Option<Slot>,
    dismiss_label: Option<String>,
    on_dismiss: Vec<TxHandler>,
}

impl Chip {
    /// Creates a secondary neutral medium chip displaying `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            key: None,
            variant: ChipVariant::Secondary,
            color: Color::Default,
            size: Size::Md,
            radius: None,
            is_disabled: false,
            leading: None,
            trailing: None,
            dismiss_label: None,
            on_dismiss: Vec::new(),
        }
    }

    /// Sets the element key attached to the chip root.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the visual [`ChipVariant`] (defaults to [`ChipVariant::Secondary`]).
    pub fn variant(mut self, variant: ChipVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the semantic [`Color`] role (defaults to [`Color::Default`]).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the chip [`Size`] (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Overrides the corner radius (defaults to a full pill).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Dims the chip and drops any [`Self::on_dismiss`] handler.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Places a leading Lucide [`IconName`] before the label.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading = Some(Slot::Icon(icon));
        self
    }

    /// Places a custom leading [`El`] before the label.
    pub fn leading(mut self, el: El) -> Self {
        self.leading = Some(Slot::El(el));
        self
    }

    /// Places a trailing Lucide [`IconName`] after the label.
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing = Some(Slot::Icon(icon));
        self
    }

    /// Places a custom trailing [`El`] after the label.
    pub fn trailing(mut self, el: El) -> Self {
        self.trailing = Some(Slot::El(el));
        self
    }

    /// Overrides the accessible label on the dismiss button (defaults to `"Remove {label}"`).
    pub fn dismiss_label(mut self, label: impl Into<String>) -> Self {
        self.dismiss_label = nonblank(label);
        self
    }

    /// Adds a trailing dismiss button (`IconName::X`) invoking `handler` when clicked.
    pub fn on_dismiss<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_dismiss.push(handler.into_tx_handler());
        self
    }

    /// Adds a trailing dismiss button receiving `&mut S` and `&mut Tx` when clicked.
    pub fn on_dismiss_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_dismiss.push(TxHandler::new(f));
        self
    }

    /// Builds the chip element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let (bg, fg) = chip_colors(theme, self.variant, self.color);

        let (pad_x, pad_y, font_size, icon_px, dismiss_box) = match self.size {
            Size::Sm => (6.0, 1.0, 12.0, 12.0, 16.0),
            Size::Md => (8.0, 2.0, 12.0, 13.0, 18.0),
            Size::Lg => (12.0, 4.0, 14.0, 14.0, 20.0),
        };
        let radius = self.radius.unwrap_or(999.0);
        let font = TextStyle::new(font_size, 500.0).lh(20.0);

        let mut root = row()
            .center_y()
            .gap(4.0)
            .px(pad_x)
            .py(pad_y)
            .radius(radius)
            .fill(bg);

        if let Some(leading) = self.leading {
            let slot_el = match leading {
                Slot::Icon(name) => icon(name.to_rune_icon(), icon_px).color(fg).a11y_hidden(),
                Slot::El(custom) => custom,
            };
            root = root.child(slot_el);
        }

        if !self.label.is_empty() {
            root = root.child(text(self.label.clone()).px(2.0).font(font).color(fg));
        }

        if let Some(trailing) = self.trailing {
            let slot_el = match trailing {
                Slot::Icon(name) => icon(name.to_rune_icon(), icon_px).color(fg).a11y_hidden(),
                Slot::El(custom) => custom,
            };
            root = root.child(slot_el);
        }

        if !self.on_dismiss.is_empty() {
            let dismiss_name = self.dismiss_label.unwrap_or_else(|| {
                if self.label.is_empty() {
                    "Remove".to_owned()
                } else {
                    format!("Remove {}", self.label)
                }
            });
            let dismiss_key = self.key.as_deref().map(|b| scoped_key(b, "dismiss"));
            let enabled = !self.is_disabled;
            let mut btn = row()
                .role("button")
                .label(dismiss_name)
                .size(dismiss_box, dismiss_box)
                .center()
                .radius(999.0)
                .focusable(enabled)
                .disabled(!enabled)
                .child(
                    icon(IconName::X.to_rune_icon(), (icon_px - 1.0).max(10.0))
                        .color(fg)
                        .opacity(0.75)
                        .a11y_hidden(),
                );
            btn = apply_focus_ring(k, btn, 999.0, false);
            if enabled {
                let hover_bg = rune::theme::for_blend(fg.alpha(0.14), bg);
                btn = btn
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .hover(hover_bg);
                btn = chain_press_handlers(btn, self.on_dismiss, true);
            }
            root = root.child(apply_opt_key(btn, dismiss_key));
        }

        root = disabled_opacity(k, root, self.is_disabled);
        apply_opt_key(root, self.key)
    }
}
