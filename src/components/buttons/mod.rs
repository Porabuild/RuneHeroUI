//! Action, navigation, disclosure, chip, badge, and shortcut components.
//!
//! All builders follow `rune-kit` conventions (`.key(...)`, `.state(State)`,
//! callbacks mutating `&mut S`, disabled controls dropping handlers, and
//! `.build(&k) -> El`) while resolving HeroUI v3.2.7 tokens through
//! [`crate::components::common::hero_tokens`].

mod accordion;
mod badge;
mod breadcrumbs;
mod button;
mod button_group;
mod chip;
mod close_button;
mod disclosure;
mod kbd;
mod link;
mod pagination;
mod tabs;
mod tag_group;
mod toggle_button;
mod toolbar;

#[cfg(test)]
mod tests;

pub use accordion::{Accordion, AccordionItem, AccordionVariant};
pub use badge::{Badge, BadgeAnchor, BadgePlacement, BadgeVariant};
pub use breadcrumbs::{BreadcrumbItem, Breadcrumbs};
pub use button::Button;
pub use button_group::ButtonGroup;
pub use chip::{Chip, ChipVariant};
pub use close_button::CloseButton;
pub use disclosure::Disclosure;
pub use kbd::{Kbd, KbdKey, KbdVariant};
pub use link::{Link, LinkUnderline};
pub use pagination::Pagination;
pub use tabs::{TabItem, Tabs, TabsVariant};
pub use tag_group::{TagGroup, TagItem};
pub use toggle_button::{ToggleButton, ToggleVariant};
pub use toolbar::{Toolbar, ToolbarSeparator};

use crate::core::Orientation;
use rune::El;

/// Converts a HeroUI [`Orientation`] into Rune's accessibility/layout orientation.
pub(crate) const fn to_rune_orientation(orientation: Orientation) -> rune::Orientation {
    match orientation {
        Orientation::Horizontal => rune::Orientation::Horizontal,
        Orientation::Vertical => rune::Orientation::Vertical,
    }
}

/// Attaches `key` onto `el` when non-blank.
pub(crate) fn apply_opt_key(el: El, key: Option<String>) -> El {
    match key {
        Some(key) => el.key(key),
        None => el,
    }
}

/// Attaches every queued press handler via [`El::chain_on_press`] when `enabled`.
///
/// Avoids `rune_headless::Acts::apply` overwriting earlier handlers when callers
/// chain multiple `.on_press*` or `.on_toggle*` callbacks.
pub(crate) fn chain_press_handlers(
    mut el: El,
    handlers: Vec<rune::TxHandler>,
    enabled: bool,
) -> El {
    if enabled {
        for handler in handlers {
            el = el.chain_on_press(handler);
        }
    }
    el
}
