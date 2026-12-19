//! HeroUI v3 `Link` wrapping [`rune_kit::Link`] with semantic colors and external icon.

use crate::core::{Color, Size};
use crate::theme::{IconName, control_size, role_color};
use rune::{El, IntoPressHandler, Tx, TxHandler};
use rune_kit::{Kit, LinkVariant, State};

pub use rune_kit::LinkUnderline;

use crate::components::common::{hero_tokens, nonblank};

use super::{apply_opt_key, chain_press_handlers};

/// Inline hyperlink control exposing `role="link"`, HeroUI color roles,
/// underline mode, external link indicator, `href`, and disabled-safe press handling.
pub struct Link {
    label: String,
    key: Option<String>,
    href: Option<String>,
    color: Color,
    underline: LinkUnderline,
    size: Size,
    state: State,
    is_external: bool,
    is_disabled: bool,
    aria_disabled: bool,
    leading_icon: Option<IconName>,
    trailing_icon: Option<IconName>,
    help: Option<String>,
    handlers: Vec<TxHandler>,
}

impl Link {
    /// Creates an accent medium link displaying `label` with hover underline.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            key: None,
            href: None,
            color: Color::Accent,
            underline: LinkUnderline::Hover,
            size: Size::Md,
            state: State::Rest,
            is_external: false,
            is_disabled: false,
            aria_disabled: false,
            leading_icon: None,
            trailing_icon: None,
            help: None,
            handlers: Vec::new(),
        }
    }

    /// Sets the element key attached to the built link root.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the destination URL (`href`).
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.href = nonblank(url);
        self
    }

    /// Sets the semantic [`Color`] role (defaults to [`Color::Accent`]).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Controls when the link draws its underline (defaults to [`LinkUnderline::Hover`]).
    pub fn underline(mut self, underline: LinkUnderline) -> Self {
        self.underline = underline;
        self
    }

    /// Sets the link text and icon [`Size`].
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Forces a visual [`State`] for stories and static previews.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Appends the Lucide [`IconName::ExternalLink`] trailing icon when no trailing icon is set.
    pub fn is_external(mut self, external: bool) -> Self {
        self.is_external = external;
        self
    }

    /// Disables the link, dimming it and dropping `href` and press handlers.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Marks the link `aria-disabled` while keeping it focusable and suppressing activation.
    pub fn aria_disabled(mut self, aria_disabled: bool) -> Self {
        self.aria_disabled = aria_disabled;
        self
    }

    /// Places a leading Lucide [`IconName`] before the label.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Places a trailing Lucide [`IconName`] after the label.
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Sets tooltip help text and accessible description.
    pub fn help(mut self, text: impl Into<String>) -> Self {
        self.help = nonblank(text);
        self
    }

    /// Attaches a press handler invoked on click, `Enter`, or `Space` when enabled.
    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.handlers.push(handler.into_tx_handler());
        self
    }

    /// Attaches a press handler receiving `&mut S` and `&mut Tx` when enabled.
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.handlers.push(TxHandler::new(f));
        self
    }

    /// Builds the link element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let disabled = self.is_disabled || self.state == State::Disabled;
        let effective_state = if disabled {
            State::Disabled
        } else {
            self.state
        };

        let mut link = rune_kit::Link::new(self.label)
            .control_size(control_size(self.size))
            .underline(self.underline)
            .state(effective_state)
            .aria_disabled(self.aria_disabled);

        link = match self.color {
            Color::Accent => link.variant(LinkVariant::Accent).color(theme.colors.link),
            Color::Default => link
                .variant(LinkVariant::Neutral)
                .color(theme.colors.foreground),
            role => link.color(role_color(theme, role).soft_foreground(theme.colors.foreground)),
        };

        if let Some(url) = self.href {
            link = link.href(url);
        }
        if let Some(help) = self.help {
            link = link.help(help);
        }
        if let Some(leading) = self.leading_icon {
            link = link.leading_icon(leading.to_rune_icon());
        }
        if let Some(trailing) = self.trailing_icon {
            link = link.trailing_icon(trailing.to_rune_icon());
        } else if self.is_external {
            link = link.trailing_icon(IconName::ExternalLink.to_rune_icon());
        }
        let el = chain_press_handlers(
            link.build(k),
            self.handlers,
            !disabled && !self.aria_disabled,
        );

        apply_opt_key(el, self.key)
    }
}
