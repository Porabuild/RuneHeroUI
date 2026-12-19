# Changelog

All notable changes to RuneHeroUI are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.17.0] - 2026-12-19

### Added

- Single-crate `rune-heroui` library (edition `2024`, MSRV `1.100`, `unsafe_code = "deny"`) pinned to `anomalyco/rune` rev `30eb8ce4f3965912c540d740fb3c599c7a5e50e8` with zero `[patch.crates-io]` entries.
- 66 component tiles across six modules (`display`, `buttons`, `forms`, `overlays`, `colors`, `dates`) plus `HeroIcon`, `HoverCard`, and `CommandPalette`.
- OKLCH/OKLab theme engine (`Theme`, `ThemeBuilder`, `HeroTokens`, `Kit::with_ext` adapter), optional `serde` `ThemeDocument`, and 245 embedded Lucide icons (`lucide-static` v1.31.0).
- Headless component gallery (`rune-heroui-gallery`) with 109 scenes, runnable examples (`hello`, `form`, `theme_switch`), 3-OS release binaries, `SHA256SUMS.txt`, and GitHub Pages rustdoc.

[Unreleased]: https://github.com/Porabuild/RuneHeroUI/compare/v0.17.0...HEAD
[0.17.0]: https://github.com/Porabuild/RuneHeroUI/releases/tag/v0.17.0
