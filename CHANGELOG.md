# Changelog

All notable changes to RuneHeroUI are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.20.3] - 2026-12-24

### Changed

- perf: speed up picker selection and search, save CI caches only from main (#23) (0ad9d9f)
- build: isolate worktree builds and speed up the first build (#22) (9f2431d)

## [0.20.2] - 2026-12-20

### Changed

- fix: resolve 13 UI audit defects and add focused CI sweep (#20) (ac651ca)

## [0.20.1] - 2026-12-20

### Changed

- fix(button-group): overlay flush separators and collapse outline seams (#18) (6fb247d)

## [0.20.0] - 2026-12-20

### Changed

- feat(gallery): bump Rune to cd842ba, add Theme Studio bridge and focused state flags (#16) (686f2a2)

## [0.19.1] - 2026-12-20

### Changed

- feat: chromeless 1-to-1 single-component embeds and 3 extra tiles (#14) (1aea3d0)
- feat: wasm-release profile, ?component= focused embeds, 9 keyboard tests, and Rune canary CI (#13) (d2e183f)

## [0.19.0] - 2026-12-20

### Added

- WebAssembly interactive gallery bundle (`gallery/web.rs`, `scripts/build_wasm.py`, `rune-heroui-gallery-0.19.0-wasm32-web.tar.gz` release asset) with Binaryen `version_133` optimization, externref table-export validation, V8 module validation, `--no-typescript`, preload hints, and pre-paint light-theme support (#7, #9).
- Multi-view `examples/workspace.rs` console demonstrating sidebar navigation, `Tabs`, `SearchField`, `Select`, `Drawer`, `Modal`, `ToastRegion`, `CommandPalette`, and `kit::Table` with 6 scenes and 3 headless tests (#11).
- Headless keyboard navigation and focus trap/return tests for `Modal`, `Drawer`, `Select`, `CommandPalette`, and `Tabs` (automatic, manual, disabled-skip, and vertical roving) (#11).
- Optional `WEBSITE_DISPATCH_TOKEN`-gated `runeheroui-sync` repository dispatch step in `.github/workflows/release.yml` (#11).
- Grouped Dependabot configuration by ecosystem (`github-actions`, `cargo`) with `dtolnay/rust-toolchain` ignored to prevent nonexistent future Rust version bumps (#7, #8, #10).

### Changed

- Upgraded all pinned `anomalyco/rune` dependencies to `4e60bc86483a11f9d4e5e40501b5f5f6413e4e56` (`RUNE_SHORT_REV = "4e60bc8"`) and synced docs and agent guides (#11).
- Enabled `Enter`/`Return` activation (`.press_on_return()`) on enabled option and item rows across `Select`, `CommandPalette`, `Dropdown`, `ComboBox`, and `Autocomplete` while preserving `Space` activation on `Select` triggers inside forms (#11).
- Added responsive compact/narrow gallery shell and `?embed=1` mode, updated footer to `v<pkg> · Rune <rev>` (checked by `scripts/release.py`), cleaned up gallery copy across pages and tiles, and refreshed hero captures (#7, #9).
- Pinned `dtolnay/rust-toolchain` across workflows to `master` SHA `d915a31d3cb64096b97269d1c7dd6373c82e7d31` with explicit `toolchain: "1.100.1"` (#8).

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

[Unreleased]: https://github.com/Porabuild/RuneHeroUI/compare/v0.20.3...HEAD
[0.20.3]: https://github.com/Porabuild/RuneHeroUI/compare/v0.20.2...v0.20.3
[0.20.2]: https://github.com/Porabuild/RuneHeroUI/compare/v0.20.1...v0.20.2
[0.20.1]: https://github.com/Porabuild/RuneHeroUI/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/Porabuild/RuneHeroUI/compare/v0.19.1...v0.20.0
[0.19.1]: https://github.com/Porabuild/RuneHeroUI/compare/v0.19.0...v0.19.1
[0.19.0]: https://github.com/Porabuild/RuneHeroUI/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/Porabuild/RuneHeroUI/compare/v0.17.1...v0.18.0
[0.17.1]: https://github.com/Porabuild/RuneHeroUI/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/Porabuild/RuneHeroUI/releases/tag/v0.17.0
