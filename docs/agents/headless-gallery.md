# Headless and gallery

Read this guide when working on gallery scenes, examples, headless captures, or
parity scripts.

## Gallery scenes and examples

- **Gallery binary (`rune-heroui-gallery`, `gallery/main.rs`):** 109 registered
  scenes total:
  - 25 shell scenes (`overview`, `buttons`, `buttons-extras`, `surfaces`,
    `surfaces-extras`, `forms`, `forms-inputs`, `navigation`,
    `navigation-extras`, `colors`, `dates`, `overlays`, `states`,
    `rune-kit-interop`, and 11 `*-open` overlay scenes)
  - 66 `tile:<slug>` scenes (`gallery/tiles/mod.rs`)
  - 18 `state:<name>` scenes for open overlays and forced interactive states
- **Examples:** `examples/hello.rs`, `examples/form.rs`,
  `examples/theme_switch.rs`, and `examples/workspace.rs`.
- **WebAssembly embed query params (`gallery/web.rs`):** `?theme=dark|light`,
  `?embed=1`, `?category=<id>`, `?component=<slug>` (focused single-card view
  with a `Full category` switch), `?tile=<slug>`, and `?state=<name>`.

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

- **Interactive state sheets (36 captures across 18 `state:*` scenes × light &
  dark):**
  ```sh
  cargo build --bin rune-heroui-gallery --all-features
  python3 scripts/pixel_parity.py --mode states \
    --bin target/debug/rune-heroui-gallery \
    --out-dir /tmp/runeheroui-states \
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
