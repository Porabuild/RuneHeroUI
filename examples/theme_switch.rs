//! Live Light/Dark and OKLCH accent theme switcher driving both HeroUI v3
//! components and native `rune-kit` widgets from a single shared `Kit`.
//!
//! `cargo run --example theme_switch` opens the window;
//! `-- --scene emerald` or `-- --scene rose --theme dark` renders presets headless.

use std::borrow::Cow;

use rune::{Align, AppSpec, Cx, El, ScrollSpec, col, row, spacer};
use rune_heroui::core::oklch;
use rune_heroui::theme::{Appearance, Theme, kit_theme, kit_theme_pair};
use rune_heroui::{
    Alert, AlertStatus, Button, ButtonGroup, Card, CardContent, CardDescription, CardHeader,
    CardTitle, Chip, ChipVariant, Color, Heading, HeroIcon, HeroIconSize, IconName, KitCx,
    KitTheme, ProgressBar, Separator, Size, Switch, Text, TextColor, TextSize, Variant, kit, root,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Preset {
    #[default]
    Blue,
    Emerald,
    Rose,
    Amber,
}

impl Preset {
    const ALL: [Preset; 4] = [Preset::Blue, Preset::Emerald, Preset::Rose, Preset::Amber];

    const fn key(self) -> &'static str {
        match self {
            Preset::Blue => "preset-blue",
            Preset::Emerald => "preset-emerald",
            Preset::Rose => "preset-rose",
            Preset::Amber => "preset-amber",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Preset::Blue => "Default Blue",
            Preset::Emerald => "Emerald",
            Preset::Rose => "Rose",
            Preset::Amber => "Amber",
        }
    }

    const fn oklch_label(self) -> &'static str {
        match self {
            Preset::Blue => "default",
            Preset::Emerald => "0.52 0.12 156",
            Preset::Rose => "0.58 0.22 12",
            Preset::Amber => "0.68 0.17 65",
        }
    }

    fn theme(self, dark: bool) -> Theme {
        let base = if dark { Theme::dark() } else { Theme::light() };
        match self {
            Preset::Blue => base,
            Preset::Emerald => Theme::builder("emerald", base)
                .accent(if dark {
                    oklch(0.68, 0.17, 156.0)
                } else {
                    oklch(0.52, 0.12, 156.0)
                })
                .build(),
            Preset::Rose => Theme::builder("rose", base)
                .accent(if dark {
                    oklch(0.68, 0.20, 12.0)
                } else {
                    oklch(0.58, 0.22, 12.0)
                })
                .build(),
            Preset::Amber => Theme::builder("amber", base)
                .accent(if dark {
                    oklch(0.76, 0.16, 65.0)
                } else {
                    oklch(0.68, 0.17, 65.0)
                })
                .build(),
        }
    }

    fn kit_theme(self, appearance: Option<Appearance>) -> KitTheme {
        match appearance {
            Some(Appearance::Light) => kit_theme(self.theme(false)),
            Some(Appearance::Dark) => kit_theme(self.theme(true)),
            None => kit_theme_pair(self.theme(false), self.theme(true)),
        }
    }
}

struct TokenRow {
    id: &'static str,
    name: &'static str,
    layer: &'static str,
    accent: &'static str,
}

struct State {
    preset: Preset,
    appearance: Option<Appearance>,
    kit_theme: KitTheme,
    feature_on: bool,
    table: kit::TableState,
    rows: Vec<TokenRow>,
}

impl Default for State {
    fn default() -> Self {
        let preset = Preset::default();
        let rows = Preset::ALL
            .into_iter()
            .map(|p| TokenRow {
                id: p.key(),
                name: p.label(),
                layer: "HeroTokens + Kit",
                accent: p.oklch_label(),
            })
            .collect();
        Self {
            preset,
            appearance: None,
            kit_theme: preset.kit_theme(None),
            feature_on: true,
            table: kit::TableState::new().key("kit-table"),
            rows,
        }
    }
}

impl State {
    fn resolved_dark(&self, system_dark: bool) -> bool {
        self.appearance.map_or(system_dark, Appearance::is_dark)
    }

    fn set_preset(&mut self, preset: Preset) {
        self.preset = preset;
        self.kit_theme = preset.kit_theme(self.appearance);
    }

    fn set_appearance(&mut self, appearance: Option<Appearance>) {
        self.appearance = appearance;
        self.kit_theme = self.preset.kit_theme(appearance);
    }

    fn toggle_appearance(&mut self, system_dark: bool) {
        let next = if self.resolved_dark(system_dark) {
            Appearance::Light
        } else {
            Appearance::Dark
        };
        self.set_appearance(Some(next));
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let system_dark = cx.system_dark();
    let dark = s.resolved_dark(system_dark);
    let active_theme = s.kit_theme.clone();

    cx.with_kit(&active_theme, |cx| {
        let k_rc = cx.kit();
        let k = &*k_rc;
        let layer = Vec::new();

        let mut presets = ButtonGroup::new()
            .key("preset-group")
            .label("Accent theme presets")
            .size(Size::Sm)
            .variant(Variant::Secondary);
        for preset in Preset::ALL {
            let selected = s.preset == preset;
            presets = presets.button(
                Button::new(preset.label())
                    .key(preset.key())
                    .variant(if selected {
                        Variant::Primary
                    } else {
                        Variant::Secondary
                    })
                    .on_press(move |s: &mut State| s.set_preset(preset)),
            );
        }

        let top_bar = Card::new()
            .key("controls-card")
            .w_full()
            .padding(16.0)
            .gap(12.0)
            .child(
                row()
                    .w_full()
                    .items_center()
                    .gap(12.0)
                    .child(
                        HeroIcon::new(IconName::Palette)
                            .size(HeroIconSize::Lg)
                            .role_color(Color::Accent)
                            .build(k),
                    )
                    .child(
                        col()
                            .shrink()
                            .min_w(0.0)
                            .gap(2.0)
                            .child(Heading::h4("Shared Theme Switcher").build(k))
                            .child(
                                Text::new(
                                    "One OKLCH KitTheme drives HeroUI v3 and native rune-kit widgets.",
                                )
                                .size(TextSize::Sm)
                                .color(TextColor::Muted)
                                .build(k),
                            ),
                    )
                    .child(spacer())
                    .child(
                        Switch::new(dark)
                            .key("appearance-switch")
                            .label(if dark { "Dark" } else { "Light" })
                            .color(Color::Accent)
                            .on_toggle(move |s: &mut State| s.toggle_appearance(system_dark))
                            .build(k),
                    ),
            )
            .child(Separator::new().build(k))
            .child(
                row()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .flex_wrap()
                    .child(presets.build(k))
                    .child(spacer())
                    .child(
                        Chip::new(format!(
                            "{} / {}",
                            s.preset.label(),
                            if dark { "Dark" } else { "Light" }
                        ))
                        .key("active-theme-chip")
                        .variant(ChipVariant::Soft)
                        .color(Color::Accent)
                        .size(Size::Sm)
                        .build(k),
                    ),
            )
            .build(k);

        let heroui_card = Card::new()
            .key("heroui-card")
            .padding(20.0)
            .gap(14.0)
            .header(
                CardHeader::new()
                    .gap(2.0)
                    .child(CardTitle::new("HeroUI Components").build(k))
                    .child(
                        CardDescription::new("Reads full HeroTokens attached to the active Kit.")
                            .build(k),
                    )
                    .build(k),
            )
            .content(
                CardContent::new()
                    .gap(14.0)
                    .child(
                        row()
                            .w_full()
                            .gap(8.0)
                            .flex_wrap()
                            .child(Button::new("Primary").variant(Variant::Primary).build(k))
                            .child(
                                Button::new("Secondary")
                                    .variant(Variant::Secondary)
                                    .build(k),
                            )
                            .child(Button::new("Outline").variant(Variant::Outline).build(k)),
                    )
                    .child(
                        row()
                            .w_full()
                            .gap(8.0)
                            .flex_wrap()
                            .child(
                                Chip::new("Brand Accent")
                                    .key("accent-chip")
                                    .variant(ChipVariant::Primary)
                                    .color(Color::Accent)
                                    .build(k),
                            )
                            .child(
                                Chip::new("Soft Role")
                                    .variant(ChipVariant::Soft)
                                    .color(Color::Accent)
                                    .build(k),
                            )
                            .child(
                                Chip::new("Healthy")
                                    .variant(ChipVariant::Soft)
                                    .color(Color::Success)
                                    .build(k),
                            ),
                    )
                    .child(
                        Switch::new(s.feature_on)
                            .key("feature-switch")
                            .label("Live OKLab mixing")
                            .description("Derives hover and soft shades automatically.")
                            .color(Color::Accent)
                            .on_toggle(|s: &mut State| s.feature_on = !s.feature_on)
                            .build(k),
                    )
                    .child(
                        ProgressBar::new(if s.feature_on { 72.0 } else { 28.0 })
                            .key("accent-progress")
                            .label("Token coverage")
                            .show_value_label(true)
                            .color(Color::Accent)
                            .build(k),
                    )
                    .child(
                        Alert::new("HeroUI Alert")
                            .key("heroui-alert")
                            .status(AlertStatus::Accent)
                            .description("Indicator and title track the active accent role.")
                            .build(k),
                    )
                    .build(k),
            )
            .build(k)
            .grow(1.0)
            .shrink()
            .min_w(0.0);

        let table = kit::Table::new(
            |s: &State| &s.table,
            |s: &mut State| &mut s.table,
            |s: &State| s.rows.len(),
            |s: &State, i| Cow::Borrowed(s.rows[i].id),
        )
        .column(kit::TableColumn::new("name", "Preset").flex(1.2).min(96.0))
        .column(kit::TableColumn::new("layer", "Source").flex(1.0).min(110.0))
        .column(
            kit::TableColumn::new("accent", "OKLCH")
                .flex(1.0)
                .min(100.0)
                .align(Align::End),
        )
        .cell(|s: &State, i, col| match col {
            "name" => kit::Cell::text(s.rows[i].name),
            "layer" => kit::Cell::text(s.rows[i].layer).muted(),
            _ => kit::Cell::text(s.rows[i].accent).mono(),
        })
        .zebra(true)
        .build(s, k)
        .w_full()
        .h(200.0);

        let kit_card = Card::new()
            .key("kit-card")
            .padding(20.0)
            .gap(14.0)
            .header(
                CardHeader::new()
                    .gap(2.0)
                    .child(CardTitle::new("Native rune-kit Widgets").build(k))
                    .child(
                        CardDescription::new("Unmodified rune-kit controls sharing the same &Kit.")
                            .build(k),
                    )
                    .build(k),
            )
            .content(
                CardContent::new()
                    .gap(14.0)
                    .child(
                        kit::Callout::info()
                            .title("Shared Kit tokens")
                            .description(
                                "Callout, Badge, Keybind, and Table follow every accent and appearance switch.",
                            )
                            .build(k)
                            .key("kit-callout"),
                    )
                    .child(
                        row()
                            .w_full()
                            .items_center()
                            .gap(8.0)
                            .flex_wrap()
                            .child(
                                kit::Badge::new("Accent")
                                    .variant(kit::BadgeVariant::Accent)
                                    .build(k),
                            )
                            .child(
                                kit::Badge::new("Success")
                                    .variant(kit::BadgeVariant::Success)
                                    .build(k),
                            )
                            .child(
                                kit::Badge::new("Neutral")
                                    .variant(kit::BadgeVariant::Neutral)
                                    .build(k),
                            )
                            .child(spacer())
                            .child(kit::Keybind::new(&["Cmd", "K"]).build(k)),
                    )
                    .child(
                        col()
                            .key("kit-table-frame")
                            .w_full()
                            .h(200.0)
                            .min_h(0.0)
                            .child(table),
                    )
                    .build(k),
            )
            .build(k)
            .grow(1.0)
            .shrink()
            .min_w(0.0);

        let body = col()
            .key("page")
            .w_full()
            .h_full()
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .padding(24.0)
            .gap(16.0)
            .fill(k.c.page)
            .child(top_bar)
            .child(
                row()
                    .w_full()
                    .gap(16.0)
                    .items_stretch()
                    .child(heroui_card)
                    .child(kit_card),
            );

        root(body, layer)
    })
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("dark", |s| s.set_appearance(Some(Appearance::Dark))),
            ("emerald", |s| s.set_preset(Preset::Emerald)),
            ("rose", |s| s.set_preset(Preset::Rose)),
            ("amber-dark", |s| {
                s.set_preset(Preset::Amber);
                s.set_appearance(Some(Appearance::Dark));
            }),
        ],
        ..AppSpec::new(
            "Theme Switch — RuneHeroUI",
            (980.0, 660.0),
            State::default,
            view,
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn settle<S: 'static>(rt: &mut Runtime<S>) {
        rt.frame(0.0);
        rt.settle_all();
        rt.frame(1.0 / 60.0);
    }

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("element `{key}` not found"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    fn fill_of<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::Color {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("element `{key}` not found"))
            .fill
    }

    #[test]
    fn appearance_switch_updates_heroui_and_kit_surfaces() {
        let mut rt = Runtime::new(State::default(), view, (980.0, 660.0), Env::new(false, 1.0));
        settle(&mut rt);

        assert!(!rt.state.resolved_dark(false));
        let light_page = fill_of(&rt, "page");
        assert!(rt.find("kit-callout").is_some());
        assert!(rt.find("kit-table").is_some());

        click_key(&mut rt, "appearance-switch");
        assert!(rt.state.resolved_dark(false));
        let dark_page = fill_of(&rt, "page");
        assert_ne!(light_page, dark_page);

        let table_vp = rt
            .elements()
            .into_iter()
            .find(|e| e.path.contains("kit-table") && e.key.as_deref() == Some("viewport"))
            .expect("kit-table viewport");
        assert!(
            table_vp.rect[3] >= 100.0,
            "kit-table viewport collapsed to {} pt",
            table_vp.rect[3]
        );
    }

    #[test]
    fn accent_presets_update_shared_kit_accent_color() {
        let mut rt = Runtime::new(State::default(), view, (980.0, 660.0), Env::new(false, 1.0));
        settle(&mut rt);

        let blue_accent = fill_of(&rt, "accent-chip");

        click_key(&mut rt, "preset-emerald");
        assert_eq!(rt.state.preset, Preset::Emerald);
        let emerald_accent = fill_of(&rt, "accent-chip");
        assert_ne!(blue_accent, emerald_accent);
        assert_eq!(
            Preset::Emerald.theme(false).colors.accent.foreground,
            rune::Color::WHITE,
            "Emerald light accent matches rune-kit Badge white contrast ink"
        );

        click_key(&mut rt, "preset-rose");
        assert_eq!(rt.state.preset, Preset::Rose);
        let rose_accent = fill_of(&rt, "accent-chip");
        assert_ne!(emerald_accent, rose_accent);

        click_key(&mut rt, "preset-amber");
        assert_eq!(rt.state.preset, Preset::Amber);
        let amber_accent = fill_of(&rt, "accent-chip");
        assert_ne!(rose_accent, amber_accent);
    }

    #[test]
    fn system_dark_is_followed_until_overridden() {
        let mut rt = Runtime::new(State::default(), view, (980.0, 660.0), Env::new(true, 1.0));
        settle(&mut rt);

        assert_eq!(rt.state.appearance, None);
        assert!(rt.state.resolved_dark(true));
        assert!(rt.find("heroui-alert").is_some());
        assert!(rt.find("kit-callout").is_some());
        assert!(rt.find("kit-table-frame").is_some());

        let expected_dark = Theme::dark().colors.background;
        let actual_dark = fill_of(&rt, "page");
        assert!((actual_dark.r - expected_dark.r).abs() < 1e-3);
        assert!((actual_dark.g - expected_dark.g).abs() < 1e-3);
        assert!((actual_dark.b - expected_dark.b).abs() < 1e-3);
    }
}
