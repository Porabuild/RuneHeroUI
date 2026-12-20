//! Focused 1-to-1 single-component interactive demos for `?component=<slug>` embeds.

mod buttons;
mod colors;
mod dates;
mod forms;
mod navigation;
mod overlays;
mod surfaces;
mod theme_preview;

use rune::El;
use rune_heroui::kit::Kit;

use crate::state::GalleryState;

/// Vertical placement hint for the focused demo stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageAlign {
    /// Centered vertically and horizontally inside the embed viewport.
    Center,
    /// Anchored near the upper-center so downward popovers and menus have room to open.
    UpperCenter,
}

/// Standalone interactive component demo paired with its stage alignment.
pub struct FocusedDemo {
    pub body: El,
    pub align: StageAlign,
}

impl FocusedDemo {
    /// Creates a centered focused demo.
    pub fn center(body: El) -> Self {
        Self {
            body,
            align: StageAlign::Center,
        }
    }

    /// Creates an upper-center focused demo suited for downward floating panels.
    pub fn upper_center(body: El) -> Self {
        Self {
            body,
            align: StageAlign::UpperCenter,
        }
    }
}

/// Renders strictly the single component matching `slug`, without gallery chrome or sibling cards.
pub fn render(
    slug: &str,
    s: &GalleryState,
    k: &Kit,
    _dark: bool,
    layer: &mut Vec<El>,
) -> Option<FocusedDemo> {
    if slug == "theme-preview" {
        return Some(theme_preview::render(s, k));
    }
    surfaces::render(slug, s, k)
        .or_else(|| buttons::render(slug, s, k))
        .or_else(|| navigation::render(slug, s, k))
        .or_else(|| forms::render(slug, s, k))
        .or_else(|| overlays::render(slug, s, k, layer))
        .or_else(|| colors::render(slug, s, k, layer))
        .or_else(|| dates::render(slug, s, k, layer))
}
