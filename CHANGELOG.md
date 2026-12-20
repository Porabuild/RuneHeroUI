# Changelog

All notable changes to RuneHeroUI are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.19.0] - 2026-12-20

### Changed

- feat: upgrade Rune to 4e60bc86, add keyboard/focus tests, workspace example, and optional website release dispatch (#11) (d997dd6)
- chore(deps): group Dependabot updates by ecosystem (#10) (ca272f5)
- ci: pin dtolnay/rust-toolchain master SHA with Rust 1.100.1 and ignore future refs in Dependabot (#8) (1589680)
- polish: responsive embedded gallery topbar, clean copy, v2d290c8 footer, and WASM bundle polish (#9) (86d3708)
- feat: wasm32 gallery bundle, CI check, Dependabot, and demo copy fixes (#7) (29d5b46)

## [0.18.0] - 2026-12-19

### Changed

- chore: upgrade Rune to 2d290c88 and add portable ARM64 attested releases (#5) (a688044)

## [0.17.1] - 2026-12-19

### Changed

- chore: align site metadata, README links, and release workflows (#3) (d887069)
- docs: add llms.txt, AGENTS.md, CLAUDE.md, and docs/agents task guides (#2) (fe2edc3)
- ci: fix actions/deploy-pages v5.0.1 commit SHA in docs.yml (#1) (8d420f0)
- ci: pin upload-pages-artifact and deploy-pages to v5.0.1 (Node 24) (9c756b7)

## [0.17.0] - 2026-12-19

### Added

- Single-crate `rune-heroui` library (edition `2024`, MSRV `1.100`, `unsafe_code = "deny"`) pinned to `anomalyco/rune` rev `30eb8ce4f3965912c540d740fb3c599c7a5e50e8` with zero `[patch.crates-io]` entries.
- 66 component tiles across six modules (`display`, `buttons`, `forms`, `overlays`, `colors`, `dates`) plus `HeroIcon`, `HoverCard`, and `CommandPalette`.
- OKLCH/OKLab theme engine (`Theme`, `ThemeBuilder`, `HeroTokens`, `Kit::with_ext` adapter), optional `serde` `ThemeDocument`, and 245 embedded Lucide icons (`lucide-static` v1.31.0).
- Headless component gallery (`rune-heroui-gallery`) with 109 scenes, runnable examples (`hello`, `form`, `theme_switch`), 3-OS release binaries, `SHA256SUMS.txt`, and GitHub Pages rustdoc.

[Unreleased]: https://github.com/Porabuild/RuneHeroUI/compare/v0.19.0...HEAD
[0.19.0]: https://github.com/Porabuild/RuneHeroUI/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/Porabuild/RuneHeroUI/compare/v0.17.1...v0.18.0
[0.17.1]: https://github.com/Porabuild/RuneHeroUI/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/Porabuild/RuneHeroUI/releases/tag/v0.17.0
