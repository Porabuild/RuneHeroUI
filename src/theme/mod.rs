//! HeroUI v3.2.7 design tokens, `rune-kit` theme adapter, and embedded Lucide
//! icon set for RuneHeroUI.
//!
//! All colors use [`rune::Color`] in linear sRGB with straight alpha; derived
//! shades (`hover`, `soft`, `soft_foreground`, secondary/tertiary surfaces,
//! borders, and separators) are computed live via OKLab mixing.

mod builder;
pub mod icons;
mod kit_adapter;
mod layout;
mod semantic;
mod skins;
#[cfg(feature = "serde")]
mod theme_document;

pub use builder::{Appearance, Theme, ThemeBuilder};
pub use icons::{IconName, LUCIDE_VERSION, kit_glyphs};
pub use kit_adapter::{HeroTokens, kit, kit_theme, kit_theme_pair, to_kit};
pub use layout::{LayoutTheme, SkeletonAnimation};
pub use semantic::{
    FieldColors, RoleColor, SoftForeground, SurfaceColor, ThemeColors, black, eclipse, snow, white,
};
pub use skins::{
    button_skin, chip_colors, control_size, field_bg, role_color, surface_bg, surface_fg,
};
#[cfg(feature = "serde")]
pub use theme_document::{
    ColorPair, RoleOverride, Roles, SurfaceLevels, ThemeDocument, ThemeDocumentError,
};
