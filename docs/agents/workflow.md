# Workflow and architecture

Read this guide before every implementation task.

## Repository map

- `src/core/` — pure vocabularies, OKLCH/OKLab color math, formatting,
  selection, validation, and string filtering (`core` feature).
- `src/theme/` — `Theme` / `ThemeBuilder`, `HeroTokens`, `kit_adapter`, skins,
  245 embedded Lucide icons (`icons.rs`), and sparse JSON `ThemeDocument`
  (`serde` feature).
- `src/components/` — six modules (`display`, `buttons`, `forms`, `overlays`,
  `colors`, `dates`) plus shared `common.rs` helpers (`components` feature).
- `gallery/` — `rune-heroui-gallery` binary with 25 shell scenes, 69
  `tile:<slug>` scenes, 18 `state:<name>` scenes, 70 `focused:<slug>` scenes,
  and headless runtime tests.
- `examples/` — runnable `hello`, `form`, `theme_switch`, and `workspace` examples.
- `scripts/` — `pixel_parity.py`, `record_parity_videos.py`, `build_wasm.py`
  (`[profile.wasm-release]`), `release.py`, and `sync_lucide.py`.
- `.github/workflows/` — `ci.yml`, `docs.yml`, `prepare-release.yml`,
  `release.yml`, and weekly non-blocking `rune-canary.yml`.

## Project invariants

1. Every Rune crate dependency in `Cargo.toml` shares the exact pinned git URL
   and `rev = "cd842ba4d8ebfe06e99ce02c7d44a562d170eea7"`, with zero
   `[patch.crates-io]` entries.
2. Crate-wide `#![deny(unsafe_code)]` (via `[lints.rust]`), strict Clippy lints
   (`-D warnings`), and `#![warn(missing_docs)]` (`RUSTDOCFLAGS="-D warnings"`).
3. Feature tiers remain clean: `core` builds without `rune-kit` or
   `rune-headless`; `theme` builds without `components`; `serde` is optional.
4. Keep `rune-kit` unmodified — attach custom tokens through
   `Kit::with_ext(HeroTokens)` instead of forking upstream widgets.

## Verification by change type

| Change | Iterate with | Before handoff |
| --- | --- | --- |
| `src/core/` logic | `cargo check --no-default-features --features core` | `cargo fmt --all -- --check`, feature checks (`core`, `theme`, `theme,serde`), `cargo test --lib --all-features` |
| `src/theme/` tokens or `serde` | `cargo check --no-default-features --features theme,serde` | Feature matrix, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features` |
| `src/components/` builder or overlay | `cargo test --lib components::<module>` | Full `fmt`, `clippy`, `test --all-targets`, `test --doc`, `doc --no-deps`, and affected state captures |
| `gallery/` or `examples/` | `cargo test --bin rune-heroui-gallery` | Full `fmt`, `clippy`, `test --all-targets`, and `--snap` / `--tree` check for changed scenes |
| Icons (`scripts/sync_lucide.py`) | `python3 -m py_compile scripts/sync_lucide.py` | `python3 scripts/sync_lucide.py --check` (when sibling icon source is present) and `cargo test --lib theme` |
| Docs, `llms.txt`, or agent guides | Inspect links, paths, and commands against source | Verify code snippets compile or match real exports; no Rust build needed for prose-only changes |

Report exactly which commands ran, which did not, and why. Never claim the full
gate passed after running only a focused check.
