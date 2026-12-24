# Headless and gallery

Read this guide when working on gallery scenes, examples, headless captures, or
parity scripts.

## Gallery scenes and examples

- **Gallery binary (`rune-heroui-gallery`, `gallery/main.rs`):** 182 registered
  scenes total:
  - 25 shell scenes (`overview`, `buttons`, `buttons-extras`, `surfaces`,
    `surfaces-extras`, `forms`, `forms-inputs`, `navigation`,
    `navigation-extras`, `colors`, `dates`, `overlays`, `states`,
    `rune-kit-interop`, and 11 `*-open` overlay scenes)
  - 69 `tile:<slug>` scenes (`gallery/tiles/mod.rs`: 66 parity + 3 extras:
    `commandpalette`, `heroicon`, `hovercard`)
  - 18 `state:<name>` scenes for open overlays and forced interactive states
  - 70 `focused:<slug>` scenes (69 `COMPONENT_SPECS` slugs + `theme-preview`)
    rendering the chromeless `726×420` interactive embed stage
- **Examples:** `examples/hello.rs`, `examples/form.rs`,
  `examples/theme_switch.rs`, and `examples/workspace.rs`.
- **WebAssembly embed query params (`gallery/web.rs`):** `?theme=dark|light`,
  `?embed=1`, `?category=<id>`, `?component=<slug>` (chromeless 1-to-1
  single-component interactive stage when paired with `?embed=1`, or compact
  standalone header with `Full category` switch when opened directly; includes
  special slug `component=theme-preview` for the live Theme Studio showcase),
  `?tile=<slug>`, and `?state=<name>`.
- **Same-origin `postMessage` bridge (`gallery/web.rs`):**
  - `runeheroui:set-theme`: `{ dark: boolean }` (updates appearance and
    `document.documentElement.dataset.theme`).
  - `runeheroui:set-theme-doc`: `{ dark?, reset?, l?, c?, h?, radius?, borderWidth?, vibrant? }`
    (applies live `CustomThemeSpec` overrides or clears them when `reset: true`).
  - `runeheroui:set-accent`: `{ accent: "default-blue" | "emerald" | "rose" | "amber" }`
    (clears `custom_theme` and selects a preset accent).
  - `runeheroui:set-state`: `{ disabled?, invalid?, pending? }` (toggles live
    focused-demo state flags across supported components).
  - `runeheroui:set-view`: `{ theme?, category?, tile?, state?, component? }`
    (switches active view and clears overlays while preserving `accent` and
    `custom_theme`).

## Headless CLI flags

Every Rune app accepts inspection and capture flags after `--`:

```sh
cargo run -- --list-scenes
cargo run --example form -- --list-scenes
cargo run -- --scene overview --theme dark --snap gallery-dark.png
cargo run -- --scene tile:datepicker --theme light --snap datepicker-light.png
cargo run -- --scene state:dropdown-open --theme dark --snap dropdown-open.png
cargo run --example hello -- --scene on --tree tree.json
```

Use `--theme light` or `--theme dark` explicitly so captures are deterministic
regardless of host OS appearance.

## Capture and icon scripts

`CARGO_TARGET_DIR=target` keeps the gallery binary and its captures inside this
checkout. If your environment points that variable at a shared folder, another
worktree can otherwise replace the binary between the build and the capture.

- **Interactive state sheets (36 captures across 18 `state:*` scenes × light &
  dark):**
  ```sh
  export CARGO_TARGET_DIR=target
  cargo build --bin rune-heroui-gallery --all-features
  python3 scripts/pixel_parity.py --mode states \
    --bin target/debug/rune-heroui-gallery \
    --out-dir target/parity/states \
    --jobs 4
  ```
- **Focused embed sweep (140 captures + `--tree` layout audit across 70
  `focused:*` scenes × light & dark at `726×420`):**
  ```sh
  export CARGO_TARGET_DIR=target
  cargo build --bin rune-heroui-gallery --all-features
  python3 scripts/pixel_parity.py --mode focused \
    --bin target/debug/rune-heroui-gallery \
    --out-dir target/parity/focused \
    --jobs 4
  ```
- **Icon table verification:**
  ```sh
  python3 -m py_compile scripts/sync_lucide.py
  python3 scripts/sync_lucide.py --check
  ```
- **Headless video overlays:** Build with `--features keys-overlay` to enable
  `--keys` and `--pointer` overlays for `scripts/record_parity_videos.py`.

## Evidence discipline

A PNG capture proves rendered pixels; a headless `Runtime` test proves the
exercised event path and accessibility tree. Check both when changing
interactive components or overlays.
