# RuneHeroUI

[![CI](https://github.com/Porabuild/RuneHeroUI/actions/workflows/ci.yml/badge.svg)](https://github.com/Porabuild/RuneHeroUI/actions/workflows/ci.yml)
[![Docs](https://img.shields.io/badge/docs-porabuild.com-5EE6E0)](https://porabuild.com/runeheroui/docs/getting-started)
[![API Docs](https://img.shields.io/badge/rustdoc-GitHub%20Pages-0485F7)](https://porabuild.github.io/RuneHeroUI/)
[![Release](https://img.shields.io/github/v/release/Porabuild/RuneHeroUI)](https://github.com/Porabuild/RuneHeroUI/releases)

Hybrid [HeroUI v3.2.7](https://www.heroui.com) design system built on [`anomalyco/rune`](https://github.com/anomalyco/rune) (`rune-kit` + `rune-headless`).

RuneHeroUI `0.20.3` ships as a **single Rust crate** (`rune-heroui`, edition `2024`, `rust-version = "1.101"`, `unsafe_code = "deny"`) with **66 HeroUI v3.2.7 component tiles** (plus `HeroIcon`, `HoverCard`, and `CommandPalette`), OKLCH/OKLab theme tokens, 245 embedded Lucide icons (`lucide-static` v1.31.0), and unmodified `rune-kit` interop under a single `Kit`. All Rune crates are pinned to `https://github.com/anomalyco/rune` at revision `cd842ba4d8ebfe06e99ce02c7d44a562d170eea7` with zero `[patch.crates-io]` entries.

- **Website & docs:** <https://porabuild.com/runeheroui> · [Documentation](https://porabuild.com/runeheroui/docs/getting-started) · [Components](https://porabuild.com/runeheroui/docs/components)
- **AI agent files:** [`llms.txt`](llms.txt) ([raw on main](https://raw.githubusercontent.com/Porabuild/RuneHeroUI/main/llms.txt)) · [`AGENTS.md`](AGENTS.md) / [`CLAUDE.md`](CLAUDE.md) · [`docs/agents/`](docs/agents/workflow.md)
- **API docs (rustdoc):** <https://porabuild.github.io/RuneHeroUI/> (auto-deployed from `main` via `.github/workflows/docs.yml`)
- **CI:** parallel Linux (full gates, accessibility, keyboard and reduced-motion tests, state captures and focused layout audits), macOS, and Windows jobs (`.github/workflows/ci.yml`)
- **Releases:** tag-driven `v*` or manual `workflow_dispatch` workflow publishing Linux (x64, ARM64), macOS, and Windows gallery binaries plus the WebAssembly bundle (`wasm32-web.tar.gz`) with `SHA256SUMS.txt` and build provenance attestations (`.github/workflows/release.yml`, prepared via `.github/workflows/prepare-release.yml`)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/gallery-dark.png">
  <img alt="RuneHeroUI component gallery overview" src="docs/images/gallery-light.png" width="100%">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/states-dark.png">
  <img alt="RuneHeroUI open overlays and interactive states" src="docs/images/states-light.png" width="100%">
</picture>

## Quickstart

Add `rune-heroui` and `rune` (matching the pinned revision) to your `Cargo.toml` (optionally pinning `tag = "v0.20.3"`):

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "cd842ba4d8ebfe06e99ce02c7d44a562d170eea7" }
rune-heroui = { git = "https://github.com/Porabuild/RuneHeroUI" }
# Or pin a release tag:
# rune-heroui = { git = "https://github.com/Porabuild/RuneHeroUI", tag = "v0.20.3" }
```

Minimal app using `Card`, `Switch`, `Button`, and `theme::kit`:

```rust
use rune::{AppSpec, Cx, El, col, row, spacer};
use rune_heroui::{
    Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Color, Switch,
    Text, TextColor, TextSize, Variant, root, theme,
};

#[derive(Default)]
struct State {
    on: bool,
    presses: usize,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = theme::kit(cx.system_dark());
    let layer = Vec::new();

    let card = Card::new()
        .w(360.0)
        .padding(20.0)
        .gap(16.0)
        .header(
            CardHeader::new()
                .child(CardTitle::new("RuneHeroUI").build(k))
                .child(CardDescription::new("HeroUI v3 components on Rune.").build(k))
                .build(k),
        )
        .content(
            CardContent::new()
                .child(
                    Switch::new(s.on)
                        .label("Studio lights")
                        .description("Toggle ambient illumination.")
                        .color(Color::Success)
                        .on_toggle(|s: &mut State| s.on = !s.on)
                        .build(k),
                )
                .build(k),
        )
        .footer(
            CardFooter::new()
                .child(
                    Text::new(format!("Presses: {}", s.presses))
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(spacer())
                .child(
                    Button::new("Toggle")
                        .variant(Variant::Primary)
                        .on_press(|s: &mut State| {
                            s.on = !s.on;
                            s.presses += 1;
                        })
                        .build(k),
                )
                .build(k),
        )
        .build(k);

    root(row().w_full().h_full().center().fill(k.c.page).child(col().child(card)), layer)
}

fn main() {
    rune::run(AppSpec::new("Hello — RuneHeroUI", (460.0, 340.0), State::default, view));
}
```

## Architecture

RuneHeroUI keeps `rune-kit` intact and attaches HeroUI tokens via `Kit::with_ext` so HeroUI components and native `rune-kit` widgets read from the same `Kit`:

| Module / Path | Role |
| --- | --- |
| `rune_heroui::core` (`src/core/`) | Pure HeroUI v3 enums, OKLCH/OKLab color helpers on linear-sRGB `rune::Color`, formatting, validation (`ValidationErrors`), selection, and filtering |
| `rune_heroui::theme` (`src/theme/`) | `Theme` / `ThemeBuilder`, semantic/layout tokens, live OKLab hover/soft mixes, blend-mode adaptation (`rune::theme::for_blend`), optional `serde` `ThemeDocument`, `kit` / `to_kit` / `kit_theme` / `kit_theme_pair`, skins, and 245 Lucide icons |
| `rune_heroui::components` (`src/components/`) | Hybrid components grouped into `display`, `buttons`, `forms`, `overlays`, `colors`, and `dates` (re-exported at the crate root under `components`) |
| `rune_heroui::kit` | Re-export of `rune_kit` (`kit::Callout`, `kit::Table`, `kit::Badge`, `kit::Keybind`, `kit::Tree`, etc.) |
| `rune_heroui::headless` | Re-export of `rune_headless` |
| `rune_heroui::kit_core` | Re-export of `rune_kit_core` (under `theme`) |

## Feature Flags

| Feature | Default | Enables | Purpose |
| --- | --- | --- | --- |
| `components` | Yes | `theme`, `dep:rune-headless`, `dep:rune-kit` | All components, `kit`, `headless`, root re-exports, gallery binary, and examples |
| `theme` | via `components` | `core`, `dep:rune-kit-core` | `Theme` / `ThemeBuilder`, `kit_adapter`, `HeroTokens`, skins, and Lucide icons |
| `core` | via `theme` | — | Pure vocabularies, OKLCH/OKLab math, formatting, validation, selection, and filtering (no `rune-kit` / `rune-headless`) |
| `serde` | No | `theme`, `dep:serde`, `dep:serde_json` | JSON `ThemeDocument` serialization/deserialization |
| `keys-overlay` | No | `rune/keys-overlay` | Keycap and click-ripple overlays (`--keys`, `--pointer`) for headless video recording |

## Component Inventory

All **66 HeroUI v3.2.7 parity tiles** (alphabetical slugs in `gallery/tiles/mod.rs`) grouped by module, plus module extras `HeroIcon`, `HoverCard`, and `CommandPalette`. Overlays and picker popovers follow Rune's two-part layer contract: `.build(k, &mut layer) -> El` returns the trigger (or placeholder) in place and pushes scrims and floating surfaces into `layer`, which the root view mounts with `rune_heroui::root(body, layer)`.

### `display` (`src/components/display/`) — 11 tiles + `HeroIcon`

| Component | Public types |
| --- | --- |
| Alert | `Alert`, `AlertStatus` |
| Avatar | `Avatar`, `AvatarGroup`, `AvatarGroupCount`, `AvatarGroupOverlap`, `AvatarSize`, `AvatarVariant` |
| Card | `Card`, `CardContent`, `CardDescription`, `CardFooter`, `CardHeader`, `CardTitle`, `CardVariant` |
| HeroIcon *(extra)* | `HeroIcon`, `HeroIconSize` |
| ProgressCircle | `ProgressCircle` |
| ScrollShadow | `ScrollShadow`, `ScrollShadowVisibility` |
| Separator | `Separator`, `SeparatorVariant` |
| Skeleton | `Skeleton` |
| Spinner | `Spinner`, `SpinnerSize` |
| Surface | `Surface`, `SurfaceVariant` |
| Table | `Table`, `TableAlign`, `TableCell`, `TableColumn`, `TableRow`, `TableSort`, `TableSortDirection`, `TableVariant` |
| Typography | `Code`, `Heading`, `HeadingLevel`, `Text`, `TextAlign`, `TextColor`, `TextSize`, `TextWeight` |

### `buttons` (`src/components/buttons/`) — 15 tiles

| Component | Public types |
| --- | --- |
| Accordion | `Accordion`, `AccordionItem`, `AccordionVariant` |
| Badge | `Badge`, `BadgeAnchor`, `BadgePlacement`, `BadgeVariant` |
| Breadcrumbs | `BreadcrumbItem`, `Breadcrumbs` |
| Button | `Button` |
| ButtonGroup | `ButtonGroup` |
| Chip | `Chip`, `ChipVariant` |
| CloseButton | `CloseButton` |
| Disclosure | `Disclosure` |
| Kbd | `Kbd`, `KbdKey`, `KbdVariant` |
| Link | `Link`, `LinkUnderline` |
| Pagination | `Pagination` |
| Tabs | `TabItem`, `Tabs`, `TabsVariant` |
| TagGroup | `TagGroup`, `TagItem` |
| ToggleButton | `ToggleButton`, `ToggleVariant` |
| Toolbar | `Toolbar`, `ToolbarSeparator` |

### `forms` (`src/components/forms/`) — 18 tiles

| Component | Public types |
| --- | --- |
| Checkbox | `Checkbox` |
| CheckboxGroup | `CheckboxGroup`, `CheckboxItem` |
| Field *(textfield)* | `Field` |
| Fieldset | `Fieldset`, `FieldsetActions`, `FieldsetDescription`, `FieldsetFieldGroup`, `FieldsetLegend` |
| Form | `Form` |
| Input | `Input` |
| InputGroup | `InputGroup` |
| InputOtp | `InputOtp` |
| Label & Messages *(label-messages)* | `Description`, `FieldError`, `Label` |
| ListBox | `ListBox`, `ListBoxItem`, `ListBoxSection` |
| Meter | `Meter` |
| NumberField | `NumberField`, `NumberFieldState` |
| ProgressBar | `ProgressBar` |
| RadioGroup | `RadioGroup`, `RadioItem` |
| SearchField | `SearchField` |
| Slider | `Slider` |
| Switch | `Switch` |
| TextArea | `TextArea` |

### `overlays` (`src/components/overlays/`) — 10 tiles + `HoverCard` & `CommandPalette`

| Component | Public types |
| --- | --- |
| AlertDialog | `AlertDialog` |
| Autocomplete | `Autocomplete`, `AutocompleteOption` |
| ComboBox | `ComboBox`, `ComboBoxOption` |
| CommandPalette *(extra)* | `CommandGroup`, `CommandItem`, `CommandPalette` |
| Drawer | `Drawer`, `DrawerSide` |
| Dropdown | `Dropdown`, `DropdownItem`, `DropdownSection` |
| HoverCard *(extra)* | `HoverCard` |
| Modal | `Modal`, `ModalSize` |
| Popover | `Popover` |
| Select | `Select`, `SelectOption` |
| Toast | `Toast`, `ToastItem`, `ToastPlacement`, `ToastRegion` |
| Tooltip | `Tooltip` |

### `colors` (`src/components/colors/`) — 6 tiles

| Component | Public types |
| --- | --- |
| ColorArea | `ColorArea` |
| ColorField | `ColorField` |
| ColorPicker | `ColorPicker` |
| ColorSlider | `ColorSlider` |
| ColorSwatch | `ColorSwatch`, `ColorSwatchShape` |
| ColorSwatchPicker | `ColorSwatchLayout`, `ColorSwatchPicker`, `ColorSwatchPickerItemState` |

Shared color types and helpers: `ColorChannel`, `ColorSpace`, `HsbCoordinates`, `PickerColor`, `format_channel_value`, `parse_color_input`.

### `dates` (`src/components/dates/`) — 6 tiles

| Component | Public types |
| --- | --- |
| Calendar | `Calendar` |
| DateField | `DateField` |
| DatePicker | `DatePicker` |
| DateRangePicker | `DateRangePicker`, `DateRangePickerState` |
| RangeCalendar | `RangeCalendar` |
| TimeField | `TimeField` |

Re-exported civil date/time primitives and helpers from `rune_headless::date_time`: `CalendarDay`, `CalendarDayState`, `CalendarMonth`, `CalendarNavAction`, `CalendarNavState`, `CalendarRangeState`, `CalendarWeekdayState`, `DateFieldFormat`, `DateFieldState`, `DateLabels`, `DateOrder`, `DatePickerEffect`, `DatePickerEvent`, `DatePickerPhase`, `DatePickerState`, `DatePopoverPhase`, `DateRange`, `DateSegment`, `DateSelectionMode`, `DateSep`, `DateTimeValue`, `DateValue`, `HourCycle`, `MonthGrid`, `ParseDateTimeError`, `RangeRole`, `SegmentEditPhase`, `TimeFieldState`, `TimeSegment`, `TimeSeparator`, `TimeValue`, `Weekday`, `add_days`, `add_months`, `add_years`, `en_us_calendar_labels`, `en_us_date_format`, `format_date_range`, `format_short_date`.

## `rune-kit` Interop & Name Collisions

Both HeroUI components and native `rune-kit` widgets read from the same `Kit`:

```rust
use rune_heroui::rune::{Cx, El, col};
use rune_heroui::{Button, Color, RgbaColor, Variant, kit, root, theme};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let k = theme::kit(cx.system_dark());
    let layer = Vec::new();
    let _role: Color = Color::Accent;
    let _ink: RgbaColor = RgbaColor::WHITE;

    let body = col()
        .padding(16.0)
        .gap(12.0)
        .fill(k.c.page)
        .child(Button::new("Save").variant(Variant::Primary).build(k))
        .child(
            kit::Callout::info()
                .title("Shared tokens")
                .description("HeroUI and native rune-kit widgets switch themes together.")
                .build(k),
        );
    root(body, layer)
}
```

- `Color` at the `rune_heroui` root is the HeroUI semantic role enum (`Default | Accent | Success | Warning | Danger`). Use `RgbaColor` (re-export of `rune::Color`) for linear-sRGB RGBA colors.
- Native `rune-kit` controls live under `rune_heroui::kit::*` (e.g., `kit::Button`, `kit::Card`, `kit::Callout`, `kit::Table`, `kit::Badge`, `kit::Keybind`), avoiding collisions with HeroUI builders at the crate root.
- In Rust's namespaces, `rune_heroui::kit` is the `rune_kit` crate in path position (`kit::Callout`) and the default HeroUI kit helper in call position (`kit(dark)`). Prefer `rune_heroui::theme::kit(dark)` for clarity.

## Gallery & Examples

- **Gallery** Run `cargo run -- --list-scenes` for shell scenes, `tile:<slug>` parity and extra tiles, `state:<name>` interaction states and `focused:<slug>` embeds. See the [headless guide](docs/agents/headless-gallery.md) for capture sizes and the WebAssembly bridge.
- **`examples/hello.rs` (`hello`):** Minimal card, switch, button, chip, icon, and typography app (`--scene on`).
- **`examples/form.rs` (`form`):** Validated sign-up form with `Input`, `InputGroup`, `Select`, `Checkbox`, `Switch`, `Alert`, and `Form` (`--scene error|filled|submitted`).
- **`examples/theme_switch.rs` (`theme_switch`):** Live Light/Dark and OKLCH preset switcher driving HeroUI and native `rune-kit` widgets (`Callout`, `Badge`, `Keybind`, `Table`) side by side (`--scene dark|emerald|rose|amber-dark`).
- **`examples/workspace.rs` (`workspace`):** Multi-view Release & Workspace Console combining sidebar navigation, `Tabs`, `SearchField`, `Select`, `Drawer`, `Modal`, `ToastRegion`, `CommandPalette`, and `kit::Table` (`--scene deployments|settings|drawer-open|modal-open|palette-open|dark`).

```sh
cargo run
cargo run --example hello
cargo run --example form
cargo run --example theme_switch
cargo run --example workspace
```

Every Rune app supports headless inspection and capture flags after `--`:

```sh
# List all registered scenes
cargo run -- --list-scenes
cargo run --example form -- --list-scenes

# Render a named scene in dark mode to a PNG snapshot
cargo run --example theme_switch -- --scene emerald --theme dark --snap out.png

# Dump the rendered element/accessibility tree to JSON
cargo run --example hello -- --scene on --theme light --tree tree.json

# Inspect the same interactive stage used by the WebAssembly embed
cargo run -- --scene focused:button --theme dark --size 726x420 --scale 1 --settle --snap button.png --tree button.json
```

## Verification & Parity Tooling

```sh
# Formatting, feature matrix, lint, tests, and docs
cargo fmt --all -- --check
cargo check --no-default-features --features core
cargo check --no-default-features --features theme
cargo check --no-default-features --features theme,serde
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --doc --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features

# Compare the generated icon table with the sibling HeroGPUI assets
# Pass --lucide-dir if the Lucide SVGs live elsewhere
python3 scripts/sync_lucide.py --check

# Build gallery with optional keycap/pointer overlays for video capture
# (CARGO_TARGET_DIR keeps the binary in this checkout, where the commands below expect it)
export CARGO_TARGET_DIR=target
cargo build --bin rune-heroui-gallery --features keys-overlay

# Pixel parity needs Pillow and the HeroGPUI reference files
python3 scripts/pixel_parity.py \
  --bin target/debug/rune-heroui-gallery \
  --ref-dir /path/to/HeroGPUI/.shots \
  --out-dir target/parity/tiles \
  --check-min-iou 0.84 \
  --baseline-floors /path/to/baseline/scorecard.json \
  --max-drop 0.03

# Capture all 36 interactive/open/forced state sheets (18 state:* scenes × light & dark)
python3 scripts/pixel_parity.py \
  --mode states \
  --bin target/debug/rune-heroui-gallery \
  --out-dir target/parity/states

# Record scripted 60 fps parity videos, strips, and animation frames (requires ffmpeg + keys-overlay)
python3 scripts/record_parity_videos.py record \
  --phase after \
  --bin target/debug/rune-heroui-gallery \
  --out-dir target/parity/video/after
```

## License & Attribution

Licensed under the [Apache License, Version 2.0](LICENSE) (with Lucide icon notices under ISC / MIT; Cargo SPDX expression `Apache-2.0 AND ISC AND MIT`). See [NOTICE](NOTICE) for full HeroUI / HeroGPUI Apache-2.0 attribution and Lucide (`lucide-static` v1.31.0, ISC License) / Feather (MIT License) icon notices.