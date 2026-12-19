//! Hybrid HeroUI v3.2.7 design system for [Rune](https://github.com/anomalyco/rune).
//!
//! `rune-heroui` is a single crate bundling HeroUI v3 prop vocabularies and
//! OKLCH/OKLab math, design tokens and 245 Lucide icons, 66 hybrid components,
//! and native `rune-kit` interop under one `Kit`.
//!
//! # Feature flags
//!
//! - `components` *(default)* — enables `theme`, `core`, `headless`, `kit`, and
//!   re-exports every HeroUI v3 component at the crate root alongside `Kit`,
//!   `KitCx`, `KitEnv`, `KitExt`, `KitTheme`, `State`, and `root`.
//! - `theme` — enables `core`, `kit_core`, and `theme` (`Theme`, `ThemeBuilder`,
//!   `HeroTokens`, `kit_theme`, `kit_theme_pair`, `to_kit`, and 245 Lucide
//!   icons).
//! - `core` — enables `core` (HeroUI v3 enums, OKLCH/OKLab color math,
//!   formatting, validation, selection, and filtering).
//! - `serde` — enables `theme` plus JSON `ThemeDocument` serialization.
//!
//! # Coexisting with `rune::Color` and `rune-kit`
//!
//! - `Color` (from `core`, re-exported at the root under `components`) is the
//!   HeroUI semantic role enum (`Default | Accent | Success | Warning | Danger`).
//! - [`RgbaColor`] (an alias for [`rune::Color`]) is a linear-sRGB RGBA color.
//! - Under `components`, `kit` re-exports the full `rune_kit` crate so native
//!   controls such as `kit::Callout`, `kit::Table`, `kit::Badge`, `kit::Keybind`,
//!   `kit::Button`, or `kit::Card` stay accessible without colliding with HeroUI
//!   components at the crate root.
//! - When `components` is enabled, `kit` also resolves to the default theme
//!   helper function `theme::kit(dark)` in value/call position (Rust separates
//!   module and function namespaces). Prefer `rune_heroui::theme::kit(dark)`
//!   for readability.
//!
//! # Example
//!
//! ```
//! # #[cfg(feature = "components")]
//! # {
//! use rune_heroui::rune::col;
//! use rune_heroui::{
//!     Button, Card, CardContent, CardHeader, CardTitle, Color, RgbaColor,
//!     Select, SelectOption, Variant, kit, root, theme,
//! };
//!
//! let k = theme::kit(false);
//! let mut layer = Vec::new();
//! let selector = Select::new("accent")
//!     .placeholder("Choose accent")
//!     .option(SelectOption::new("blue", "Default Blue"))
//!     .option(SelectOption::new("emerald", "Emerald"))
//!     .build(k, &mut layer);
//! let card = Card::new()
//!     .header(
//!         CardHeader::new()
//!             .child(CardTitle::new("RuneHeroUI").build(k))
//!             .build(k),
//!     )
//!     .content(
//!         CardContent::new()
//!             .gap(12.0)
//!             .child(selector)
//!             .child(Button::new("Continue").variant(Variant::Primary).build(k))
//!             .child(kit::Badge::new("rune-kit").build(k))
//!             .build(k),
//!     )
//!     .build(k);
//! let _view = root(col().child(card), layer);
//!
//! // Semantic role enum vs. linear-sRGB RGBA color.
//! let _role: Color = Color::Accent;
//! let _rgba: RgbaColor = RgbaColor::WHITE;
//! # }
//! ```

#![warn(missing_docs)]

pub use rune;
pub use rune::Color as RgbaColor;
#[cfg(feature = "components")]
pub use rune_headless as headless;
#[cfg(feature = "components")]
pub use rune_kit as kit;
#[cfg(feature = "theme")]
pub use rune_kit_core as kit_core;

/// Pure HeroUI v3 vocabularies, OKLCH/OKLab color helpers, formatting,
/// validation, selection, and string filtering.
#[cfg(feature = "core")]
pub mod core;

/// HeroUI v3.2.7 design tokens, `ThemeBuilder`, `rune-kit` theme adapters, and
/// embedded Lucide icons.
#[cfg(feature = "theme")]
pub mod theme;

/// Hybrid HeroUI v3 components grouped into `display`, `buttons`, `forms`,
/// `overlays`, `colors`, `dates`, and shared `common` helpers.
#[cfg(feature = "components")]
pub mod components;

#[cfg(feature = "components")]
pub use components::*;

#[cfg(feature = "components")]
pub use rune_kit::{Kit, KitCx, KitEnv, KitExt, KitTheme, State, root};
