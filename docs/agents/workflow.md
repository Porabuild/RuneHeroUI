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
  (`[profile.wasm-release]`), `release.py`, `seed_worktree.py`,
  `sync_lucide.py`, and `test_hot_paths.py`.
- `.cargo/config.toml` — keeps each checkout's compiled intermediates private.
- `.github/workflows/` — `ci.yml`, `docs.yml`, `prepare-release.yml`,
  `release.yml`, weekly non-blocking `rune-canary.yml`, and
  `dependency-audit.yml` (weekly and on dependency changes, not a required check).

## Working in several worktrees

- Run `python3 scripts/seed_worktree.py` once before the first build in a new
  worktree. It copies compiled dependencies from a sibling built with the same
  `rustc`, never this crate. Without a sibling build, Cargo compiles everything
  once.
- Never point two checkouts at one build directory (`CARGO_BUILD_BUILD_DIR`, or
  a changed `build-dir` in `.cargo/config.toml`). Cargo can then run the other
  checkout's code without an error.
- `CARGO_TARGET_DIR` still decides where finished binaries go. When it names a
  shared folder, the last worktree to build owns `rune-heroui-gallery`. Set
  `CARGO_TARGET_DIR=target` for a build whose binary you run by path. `doc/` is
  shared the same way, and `cargo clean` deletes the whole shared folder,
  including other projects' output.
- A script that builds into a clean temporary folder must set
  `CARGO_BUILD_BUILD_DIR` as well as `CARGO_TARGET_DIR`.

## Project invariants

1. Every Rune crate dependency in `Cargo.toml` shares the exact pinned git URL
   and `rev = "cd842ba4d8ebfe06e99ce02c7d44a562d170eea7"`, with zero
   `[patch.crates-io]` entries.
2. Crate-wide `#![deny(unsafe_code)]` (via `[lints.rust]`), strict Clippy lints
   (`-D warnings`), and `#![warn(missing_docs)]` (`RUSTDOCFLAGS="-D warnings"`).
3. Feature tiers remain clean: `core` builds without `rune-kit` or
   `rune-headless`; `theme` builds without `components`; `serde` is optional.
4. Only `main` saves CI caches (`save-if` on every `rust-cache` step in
   `ci.yml`); pull requests read them.
5. Keep `rune-kit` unmodified — attach custom tokens through
   `Kit::with_ext(HeroTokens)` instead of forking upstream widgets.

## Verification by change type

| Change | Iterate with | Before handoff |
| --- | --- | --- |
| `src/core/` logic | `cargo check --no-default-features --features core` | `cargo fmt --all -- --check`, feature checks (`core`, `theme`, `theme,serde`), `cargo test --lib --all-features` |
| `src/theme/` tokens or `serde` | `cargo check --no-default-features --features theme,serde` | Feature matrix, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features` |
| `src/components/` builder or overlay | `cargo test --lib components::<module>` | Full `fmt`, `clippy`, `test --all-targets`, `test --doc`, `doc --no-deps`, and affected state captures |
| `gallery/` or `examples/` | `cargo test --bin rune-heroui-gallery` | Full `fmt`, `clippy`, `test --all-targets`, and `--snap` / `--tree` check for changed scenes |
| Icons (`scripts/sync_lucide.py`) | `python3 -m py_compile scripts/sync_lucide.py` | `python3 scripts/sync_lucide.py --check` (when sibling icon source is present) and `cargo test --lib theme` |
| `.cargo/config.toml`, `scripts/seed_worktree.py`, or `scripts/build_wasm.py` | `python3 scripts/test_worktrees.py` | The same tests, plus `cargo test --all-targets --all-features` |
| Docs, `llms.txt`, or agent guides | Inspect links, paths, and commands against source | Verify code snippets compile or match real exports; no Rust build needed for prose-only changes |

Report exactly which commands ran, which did not, and why. Never claim the full
gate passed after running only a focused check.
