//! Hybrid HeroUI v3 component library built on `rune-kit` and `rune-headless`.
//!
//! Components follow `rune-kit` builder conventions (`.key(...)`,
//! `.state(State)`, ending in `.build(&kit) -> El` or
//! `.build(&kit, &mut layer) -> El`) while reading HeroUI v3 semantic tokens
//! through [`common::hero_tokens`].
//!
//! Note: [`crate::core::Color`] (re-exported here) is the HeroUI semantic
//! role enum (`Default | Accent | Success | Warning | Danger`), while
//! [`rune::Color`] is a linear-sRGB RGBA color.

pub mod buttons;
pub mod colors;
pub mod common;
pub mod dates;
pub mod display;
pub mod forms;
pub mod overlays;

pub use crate::core::*;
pub use crate::theme::*;
pub use buttons::*;
pub use colors::*;
pub use dates::*;
pub use display::*;
pub use forms::*;
pub use overlays::*;
