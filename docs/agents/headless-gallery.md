# Headless and gallery

Read this guide when working on gallery scenes, examples, headless captures, or
parity scripts.

## Gallery scenes and examples

Run `cargo run -- --list-scenes` for the registry in `gallery/main.rs`.
See [the scene inventory](../../llms.txt) for counts checked by the gallery tests.

| Scene | Use it to inspect | Source |
| --- | --- | --- |
| `overview`, `dropdown-open` | Full gallery shell and navigation | `gallery/pages/`, `gallery/ui.rs` |
| `tile:datepicker` | A component tile at 624×361 | `TILE_SLUGS` and `EXTRA_TILE_SLUGS` in `gallery/tiles/mod.rs` |
| `state:dropdown-open` | An isolated open overlay or forced state at 624×361 | `STATE_SLUGS` and `gallery/tiles/states.rs` |
| `focused:button` | An interactive embed at 726×420 | `COMPONENT_SPECS` in `gallery/pages/mod.rs`, plus `theme-preview` in `gallery/focused/` |

When adding scenes, update the registry, renderer and corresponding slug lists
in `scripts/pixel_parity.py`. Keep the extra tiles outside the reference parity
set. Check `gallery/tests.rs` and the inventory in `llms.txt` together.

Each example registers its own scenes. See `examples/hello.rs` for interaction
tests, `form.rs` for validation, `theme_switch.rs` for custom themes and
`workspace.rs` for navigation and overlays.

## WebAssembly embeds

Use `?component=button&embed=1&theme=dark` for the interactive stage. Omit
`embed` for the standalone header. Use `component=theme-preview` for Theme
Studio. Pass one of `component`, `tile`, `state` or `category` with a bare slug.
`gallery/state.rs` resolves those selectors in that order.

The iframe sends `runeheroui:ready` to its same-origin parent. Send messages
to the iframe's `contentWindow` with the same target origin. Put `type` and
the fields below on one object. See `gallery/web.rs` for parsing.

| Message type | Fields | Effect |
| --- | --- | --- |
| `runeheroui:set-theme` | `dark` (boolean) | Changes appearance and the document theme attribute |
| `runeheroui:set-theme-doc` | Optional `dark`, `reset`, `l`, `c`, `h`, `radius`, `borderWidth`, `vibrant` | Updates custom tokens or clears overrides with `reset: true` |
| `runeheroui:set-accent` | `accent` set to `default-blue`, `emerald`, `rose` or `amber` | Applies a preset and clears the custom theme |
| `runeheroui:set-view` | Optional `theme`, `component`, `tile`, `state`, `category` | Selecting a view clears overlays and state flags while preserving the accent and custom theme |
| `runeheroui:set-state` | Optional booleans `disabled`, `invalid`, `pending` | Updates supported component states. Send after selecting a view |

## Headless CLI flags

Pass Rune flags after `--`. Include `--snap` or `--tree` for a headless render.

```sh
cargo run -- --list-scenes
cargo run --example form -- --list-scenes
cargo run -- --scene overview --theme dark --snap gallery-dark.png
cargo run -- --scene tile:datepicker --theme light --size 624x361 --scale 1 --settle --snap datepicker-light.png
cargo run -- --scene state:dropdown-open --theme dark --size 624x361 --scale 1 --settle --snap dropdown-open.png
cargo run -- --scene focused:button --theme dark --size 726x420 --scale 1 --settle --snap button.png --tree button.json
cargo run --example hello -- --scene on --theme light --tree tree.json
```

Use `--theme light` or `--theme dark` explicitly so captures are deterministic
regardless of host OS appearance.

## Capture and icon scripts

Set `CARGO_TARGET_DIR=target` so another worktree cannot replace the binary
between build and capture. The parity script requires Python with Pillow.
The state sweep writes contact sheets. The focused sweep also audits layout
using the JSON trees. Both run in light and dark mode.

```sh
export CARGO_TARGET_DIR=target
cargo build --bin rune-heroui-gallery --all-features
python3 scripts/pixel_parity.py --mode states \
  --bin target/debug/rune-heroui-gallery --out-dir target/parity/states --jobs 4
python3 scripts/pixel_parity.py --mode focused \
  --bin target/debug/rune-heroui-gallery --out-dir target/parity/focused --jobs 4
```

For tile comparisons, supply `--ref-dir` pointing to the HeroGPUI `.shots`
directory. For scripted videos, `scripts/record_parity_videos.py` needs
ffmpeg and the `keys-overlay` feature for `--keys` and `--pointer`.

For icon verification, the default source is
`../HeroGPUI/crates/herogpui-components/assets/lucide`. If it lives elsewhere,
pass `--lucide-dir` with the actual directory. Without the SVGs, run the
catalog test and report that the source comparison was unavailable.

```sh
cargo test --lib theme::icons
python3 scripts/sync_lucide.py --check
```

## Evidence discipline

A PNG capture proves rendered pixels; a headless `Runtime` test proves the
exercised event path and accessibility tree. Check both when changing
interactive components or overlays.
