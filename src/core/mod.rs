//! Core utilities and shared types for RuneHeroUI.
//!
//! This crate holds the pure HeroUI v3 prop vocabularies, OKLCH/OKLab color
//! helpers targeting [`rune::Color`], number/date formatting options,
//! validation state machines, selection semantics, and string filtering.

mod color;
mod enums;
mod filter;
mod format;
mod selection;
mod validation;

pub use color::*;
pub use enums::*;
pub use filter::*;
pub use format::*;
pub use selection::*;
pub use validation::*;

/// Cheaply cloneable UTF-8 string shared across props, selections, and validation messages.
pub type SharedString = std::sync::Arc<str>;
