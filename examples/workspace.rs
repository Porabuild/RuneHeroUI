//! Multi-view Release & Workspace Console demonstrating RuneHeroUI navigation,
//! `Tabs`, `SearchField`, `Select`, `Drawer`, `Modal`, `ToastRegion`,
//! `CommandPalette`, and shared `rune-kit` widgets under a single `KitTheme`.
//!
//! `cargo run --example workspace` opens the window;
//! `-- --list-scenes` lists `deployments`, `settings`, `drawer-open`,
//! `modal-open`, `palette-open`, and `dark`.

use std::borrow::Cow;

use rune::{Align, AppSpec, Cx, El, ScrollSpec, TextEdit, col, el, row, spacer};
use rune_heroui::core::oklch;
use rune_heroui::theme::{Appearance, Theme, kit_theme, kit_theme_pair};
use rune_heroui::{
    Button, ButtonGroup, Card, CardContent, CardDescription, CardHeader, CardTitle, Chip,
    ChipVariant, Color, CommandGroup, CommandItem, CommandPalette, Drawer, DrawerSide, Heading,
    HeroIcon, HeroIconSize, IconName, Input, KitCx, KitTheme, Modal, ModalSize, ProgressBar,
    SearchField, Select, SelectOption, Separator, Size, Switch, TabItem, Tabs, TabsVariant, Text,
    TextColor, TextSize, ToastItem, ToastPlacement, ToastRegion, Variant, kit, root,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum NavView {
    #[default]
    Overview,
    Deployments,
    Settings,
}

impl NavView {
    const ALL: [NavView; 3] = [NavView::Overview, NavView::Deployments, NavView::Settings];

    const fn key(self) -> &'static str {
        match self {
            NavView::Overview => "nav-overview",
            NavView::Deployments => "nav-deployments",
            NavView::Settings => "nav-settings",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            NavView::Overview => "Overview",
            NavView::Deployments => "Deployments",
            NavView::Settings => "Settings",
        }
    }

    const fn subtitle(self) -> &'static str {
        match self {
            NavView::Overview => "Active releases, health metrics, and shared rune-kit status.",
            NavView::Deployments => "Filter environments, inspect rollouts, or stage a release.",
            NavView::Settings => "Configure appearance, OKLCH accents, and rollout defaults.",
        }
    }

    const fn icon(self) -> IconName {
        match self {
            NavView::Overview => IconName::LayoutDashboard,
            NavView::Deployments => IconName::Rocket,
            NavView::Settings => IconName::Settings,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum AccentPreset {
    #[default]
    Blue,
    Emerald,
    Rose,
}

impl AccentPreset {
    const ALL: [AccentPreset; 3] = [
        AccentPreset::Blue,
        AccentPreset::Emerald,
        AccentPreset::Rose,
    ];

    const fn key(self) -> &'static str {
        match self {
            AccentPreset::Blue => "accent-blue",
            AccentPreset::Emerald => "accent-emerald",
            AccentPreset::Rose => "accent-rose",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            AccentPreset::Blue => "Blue",
            AccentPreset::Emerald => "Emerald",
            AccentPreset::Rose => "Rose",
        }
    }

    fn theme(self, dark: bool) -> Theme {
        let base = if dark { Theme::dark() } else { Theme::light() };
        match self {
            AccentPreset::Blue => base,
            AccentPreset::Emerald => Theme::builder("emerald", base)
                .accent(if dark {
                    oklch(0.68, 0.17, 156.0)
                } else {
                    oklch(0.52, 0.12, 156.0)
                })
                .build(),
            AccentPreset::Rose => Theme::builder("rose", base)
                .accent(if dark {
                    oklch(0.68, 0.20, 12.0)
                } else {
                    oklch(0.58, 0.22, 12.0)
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

#[derive(Clone, Debug)]
struct Deployment {
    id: String,
    service: String,
    version: String,
    env: &'static str,
    status: &'static str,
    active: bool,
    notes: String,
}

fn seed_deployments() -> Vec<Deployment> {
    vec![
        Deployment {
            id: "dep-gateway".to_owned(),
            service: "edge-gateway".to_owned(),
            version: "v2.14.0".to_owned(),
            env: "production",
            status: "Healthy",
            active: true,
            notes: "Canary promoted to 100% traffic with p99 at 18 ms.".to_owned(),
        },
        Deployment {
            id: "dep-worker".to_owned(),
            service: "build-worker".to_owned(),
            version: "v1.9.3".to_owned(),
            env: "staging",
            status: "Verifying",
            active: true,
            notes: "Smoke suite running on Linux ARM64 and x86_64 pools.".to_owned(),
        },
        Deployment {
            id: "dep-docs".to_owned(),
            service: "docs-site".to_owned(),
            version: "v0.19.0".to_owned(),
            env: "production",
            status: "Healthy",
            active: true,
            notes: "Published static docs and WebAssembly gallery bundle.".to_owned(),
        },
        Deployment {
            id: "dep-billing".to_owned(),
            service: "billing-api".to_owned(),
            version: "v3.2.1".to_owned(),
            env: "production",
            status: "Completed",
            active: false,
            notes: "Previous release retained for instant rollback.".to_owned(),
        },
    ]
}

struct State {
    view: NavView,
    appearance: Option<Appearance>,
    preset: AccentPreset,
    kit_theme: KitTheme,
    overview_tab: String,
    search: TextEdit,
    env_filter: String,
    env_open: bool,
    deployments: Vec<Deployment>,
    table: kit::TableState,
    inspector_id: Option<String>,
    release_modal_open: bool,
    release_service: TextEdit,
    release_version: TextEdit,
    palette_open: bool,
    palette_query: TextEdit,
    auto_rollback: bool,
    notify_slack: bool,
    toasts: Vec<ToastItem>,
    next_toast: usize,
}

impl Default for State {
    fn default() -> Self {
        let preset = AccentPreset::default();
        Self {
            view: NavView::Overview,
            appearance: None,
            preset,
            kit_theme: preset.kit_theme(None),
            overview_tab: "active".to_owned(),
            search: TextEdit::new(""),
            env_filter: "all".to_owned(),
            env_open: false,
            deployments: seed_deployments(),
            table: kit::TableState::new().key("overview-table"),
            inspector_id: None,
            release_modal_open: false,
            release_service: TextEdit::new("web-console"),
            release_version: TextEdit::new("v1.0.0"),
            palette_open: false,
            palette_query: TextEdit::new(""),
            auto_rollback: true,
            notify_slack: false,
            toasts: Vec::new(),
            next_toast: 1,
        }
    }
}

impl State {
    fn resolved_dark(&self, system_dark: bool) -> bool {
        self.appearance.map_or(system_dark, Appearance::is_dark)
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

    fn set_preset(&mut self, preset: AccentPreset) {
        self.preset = preset;
        self.kit_theme = preset.kit_theme(self.appearance);
    }

    fn push_toast(&mut self, title: impl Into<String>, desc: impl Into<String>, color: Color) {
        let id = format!("toast-{}", self.next_toast);
        self.next_toast += 1;
        self.toasts
            .push(ToastItem::new(id, title).description(desc).color(color));
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
    }

    fn dismiss_toast(&mut self, id: &str) {
        self.toasts.retain(|t| t.id() != id);
    }

    fn filtered_deployments(&self) -> Vec<&Deployment> {
        let q = self.search.text.trim().to_ascii_lowercase();
        self.deployments
            .iter()
            .filter(|d| self.env_filter == "all" || d.env == self.env_filter)
            .filter(|d| {
                q.is_empty()
                    || d.service.to_ascii_lowercase().contains(&q)
                    || d.version.to_ascii_lowercase().contains(&q)
                    || d.status.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    fn stage_release(&mut self) {
        let service = self.release_service.text.trim();
        let version = self.release_version.text.trim();
        if service.is_empty() || version.is_empty() {
            return;
        }
        let id = format!("dep-custom-{}", self.next_toast);
        self.deployments.insert(
            0,
            Deployment {
                id,
                service: service.to_owned(),
                version: version.to_owned(),
                env: "staging",
                status: "Verifying",
                active: true,
                notes: "Queued from the Workspace Console release modal.".to_owned(),
            },
        );
        let desc = format!("Staged {service} {version} to staging.");
        self.release_modal_open = false;
        self.view = NavView::Deployments;
        self.push_toast("Release staged", desc, Color::Success);
    }

    fn run_command(&mut self, cmd: &str, system_dark: bool) {
        match cmd {
            "go-overview" => self.view = NavView::Overview,
            "go-deployments" => self.view = NavView::Deployments,
            "go-settings" => self.view = NavView::Settings,
            "toggle-theme" => self.toggle_appearance(system_dark),
            "new-release" => self.release_modal_open = true,
            _ => {}
        }
    }
}

fn status_color(status: &str) -> Color {
    match status {
        "Healthy" => Color::Success,
        "Verifying" => Color::Warning,
        _ => Color::Default,
    }
}

fn overview_page(s: &State, k: &rune_heroui::Kit) -> El {
    let active_count = s.deployments.iter().filter(|d| d.active).count();
    let healthy_count = s
        .deployments
        .iter()
        .filter(|d| d.status == "Healthy")
        .count();

    let metrics = row()
        .w_full()
        .gap(12.0)
        .child(
            Card::new()
                .padding(16.0)
                .gap(6.0)
                .child(
                    Text::new("Active rollouts")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(Heading::h3(active_count.to_string()).build(k))
                .child(
                    ProgressBar::new(75.0)
                        .label("Canary progress")
                        .show_value_label(true)
                        .color(Color::Accent)
                        .build(k),
                )
                .build(k)
                .grow(1.0)
                .shrink()
                .min_w(0.0),
        )
        .child(
            Card::new()
                .padding(16.0)
                .gap(6.0)
                .child(
                    Text::new("Healthy services")
                        .size(TextSize::Xs)
                        .color(TextColor::Muted)
                        .build(k),
                )
                .child(Heading::h3(healthy_count.to_string()).build(k))
                .child(
                    Chip::new("All checks passing")
                        .variant(ChipVariant::Soft)
                        .color(Color::Success)
                        .size(Size::Sm)
                        .build(k),
                )
                .build(k)
                .grow(1.0)
                .shrink()
                .min_w(0.0),
        );

    let tabs_rows: Vec<&Deployment> = s
        .deployments
        .iter()
        .filter(|d| (s.overview_tab == "active") == d.active)
        .collect();
    let mut tab_body = col().w_full().gap(8.0).pt(8.0);
    for dep in tabs_rows {
        tab_body = tab_body.child(
            row()
                .w_full()
                .px(12.0)
                .py(10.0)
                .gap(10.0)
                .items_center()
                .radius(10.0)
                .fill(k.c.layer_02)
                .child(
                    col()
                        .shrink()
                        .min_w(0.0)
                        .gap(2.0)
                        .child(Text::new(dep.service.clone()).build(k))
                        .child(
                            Text::new(format!("{} · {}", dep.version, dep.env))
                                .size(TextSize::Xs)
                                .color(TextColor::Muted)
                                .build(k),
                        ),
                )
                .child(spacer())
                .child(
                    Chip::new(dep.status)
                        .variant(ChipVariant::Soft)
                        .color(status_color(dep.status))
                        .size(Size::Sm)
                        .build(k),
                ),
        );
    }

    let tabs_card = Card::new()
        .w_full()
        .padding(16.0)
        .gap(10.0)
        .child(
            Tabs::new("overview-tabs")
                .label("Deployment feed")
                .variant(TabsVariant::Secondary)
                .selected(s.overview_tab.clone())
                .tab(TabItem::new("active", "Active").panel(tab_body.clone()))
                .tab(TabItem::new("history", "History").panel(tab_body))
                .on_select(|s: &mut State, id| s.overview_tab = id.to_owned())
                .build(k),
        )
        .build(k);

    let table = kit::Table::new(
        |s: &State| &s.table,
        |s: &mut State| &mut s.table,
        |s: &State| s.deployments.len(),
        |s: &State, i| Cow::Owned(s.deployments[i].id.clone()),
    )
    .column(
        kit::TableColumn::new("service", "Service")
            .flex(1.4)
            .min(120.0),
    )
    .column(
        kit::TableColumn::new("version", "Version")
            .flex(0.9)
            .min(80.0),
    )
    .column(kit::TableColumn::new("env", "Env").flex(0.9).min(90.0))
    .column(
        kit::TableColumn::new("status", "Status")
            .flex(0.9)
            .min(90.0)
            .align(Align::End),
    )
    .cell(|s: &State, i, col| {
        let dep = &s.deployments[i];
        match col {
            "service" => kit::Cell::text(dep.service.clone()),
            "version" => kit::Cell::text(dep.version.clone()).mono(),
            "env" => kit::Cell::text(dep.env).muted(),
            _ => kit::Cell::text(dep.status),
        }
    })
    .zebra(true)
    .build(s, k)
    .w_full()
    .h(180.0);

    let kit_card = Card::new()
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .header(
            CardHeader::new()
                .gap(2.0)
                .child(CardTitle::new("Shared rune-kit table").build(k))
                .child(
                    CardDescription::new("Native rune-kit widgets track the same KitTheme.")
                        .build(k),
                )
                .build(k),
        )
        .content(
            CardContent::new()
                .gap(10.0)
                .child(
                    kit::Callout::info()
                        .title("Unified tokens")
                        .description("HeroUI cards, tabs, and overlays share tokens with rune-kit.")
                        .build(k),
                )
                .child(col().w_full().h(180.0).min_h(0.0).child(table))
                .build(k),
        )
        .build(k);

    col()
        .w_full()
        .gap(14.0)
        .child(metrics)
        .child(tabs_card)
        .child(kit_card)
}

fn deployments_page(s: &State, k: &rune_heroui::Kit, layer: &mut Vec<El>) -> El {
    let filtered = s.filtered_deployments();
    let toolbar = row()
        .w_full()
        .gap(10.0)
        .items_end()
        .child(
            col().grow(1.0).shrink().min_w(0.0).child(
                SearchField::new(&s.search)
                    .key("dep-search")
                    .label("Filter services")
                    .hide_label(true)
                    .placeholder("Search service, version, or status…")
                    .on_edit(|s: &mut State| &mut s.search)
                    .build(k),
            ),
        )
        .child(
            Select::new("env-select")
                .label("Environment")
                .width(170.0)
                .open(s.env_open)
                .selected(Some(s.env_filter.as_str()))
                .options([
                    SelectOption::new("all", "All environments"),
                    SelectOption::new("production", "Production"),
                    SelectOption::new("staging", "Staging"),
                ])
                .on_toggle(|s: &mut State| s.env_open = !s.env_open)
                .on_close(|s: &mut State| s.env_open = false)
                .on_select(|s: &mut State, val| s.env_filter = val.to_owned())
                .build(k, layer),
        )
        .child(
            Button::new("New release")
                .key("new-release-btn")
                .variant(Variant::Primary)
                .leading_icon(IconName::Plus)
                .on_press(|s: &mut State| s.release_modal_open = true)
                .build(k),
        );

    let mut list = col().w_full().gap(10.0);
    if filtered.is_empty() {
        list = list.child(
            Card::new()
                .key("deployments-empty")
                .w_full()
                .padding(24.0)
                .child(
                    row().w_full().center().child(
                        Text::new("No deployments match the current filter.")
                            .color(TextColor::Muted)
                            .build(k),
                    ),
                )
                .build(k),
        );
    } else {
        for dep in filtered {
            let id = dep.id.clone();
            let row_card = Card::new()
                .key(format!("row-{}", dep.id))
                .w_full()
                .padding(14.0)
                .child(
                    row()
                        .w_full()
                        .gap(12.0)
                        .items_center()
                        .child(
                            col()
                                .shrink()
                                .min_w(0.0)
                                .gap(2.0)
                                .child(Text::new(dep.service.clone()).build(k))
                                .child(
                                    Text::new(format!("{} · {}", dep.version, dep.env))
                                        .size(TextSize::Xs)
                                        .color(TextColor::Muted)
                                        .build(k),
                                ),
                        )
                        .child(spacer())
                        .child(
                            Chip::new(dep.status)
                                .variant(ChipVariant::Soft)
                                .color(status_color(dep.status))
                                .size(Size::Sm)
                                .build(k),
                        )
                        .child(
                            Button::new("Inspect")
                                .key(format!("inspect-{}", dep.id))
                                .variant(Variant::Secondary)
                                .size(Size::Sm)
                                .on_press(move |s: &mut State| s.inspector_id = Some(id.clone()))
                                .build(k),
                        ),
                )
                .build(k);
            list = list.child(row_card);
        }
    }

    col().w_full().gap(14.0).child(toolbar).child(list)
}

fn settings_page(s: &State, k: &rune_heroui::Kit) -> El {
    let mut preset_group = ButtonGroup::new()
        .key("workspace-preset-group")
        .label("Accent preset")
        .size(Size::Sm)
        .variant(Variant::Secondary);
    for preset in AccentPreset::ALL {
        let selected = s.preset == preset;
        preset_group = preset_group.button(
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

    let card = Card::new()
        .w_full()
        .padding(20.0)
        .gap(16.0)
        .header(
            CardHeader::new()
                .gap(2.0)
                .child(CardTitle::new("Workspace preferences").build(k))
                .child(
                    CardDescription::new("Changes apply immediately to HeroUI and rune-kit.")
                        .build(k),
                )
                .build(k),
        )
        .content(
            CardContent::new()
                .gap(14.0)
                .child(preset_group.build(k))
                .child(Separator::new().build(k))
                .child(
                    Switch::new(s.auto_rollback)
                        .key("auto-rollback-sw")
                        .label("Automatic rollback")
                        .description("Revert traffic if error rates exceed threshold.")
                        .color(Color::Success)
                        .on_toggle(|s: &mut State| s.auto_rollback = !s.auto_rollback)
                        .build(k),
                )
                .child(
                    Switch::new(s.notify_slack)
                        .key("notify-sw")
                        .label("Release notifications")
                        .description("Emit status summaries when rollouts complete.")
                        .color(Color::Accent)
                        .on_toggle(|s: &mut State| s.notify_slack = !s.notify_slack)
                        .build(k),
                )
                .child(
                    row().w_full().justify_end().child(
                        Button::new("Save preferences")
                            .key("save-settings-btn")
                            .variant(Variant::Primary)
                            .on_press(|s: &mut State| {
                                s.push_toast(
                                    "Preferences saved",
                                    "Workspace defaults updated.",
                                    Color::Success,
                                );
                            })
                            .build(k),
                    ),
                )
                .build(k),
        )
        .build(k);

    col().w_full().child(card)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let system_dark = cx.system_dark();
    let dark = s.resolved_dark(system_dark);
    let active_theme = s.kit_theme.clone();

    cx.with_kit(&active_theme, |cx| {
        let k_rc = cx.kit();
        let k = &*k_rc;
        let mut layer = Vec::new();

        let mut sidebar = col()
            .w(212.0)
            .h_full()
            .px(12.0)
            .py(16.0)
            .gap(6.0)
            .fill(k.c.layer_01)
            .child(
                row()
                    .w_full()
                    .px(8.0)
                    .pb(10.0)
                    .gap(8.0)
                    .items_center()
                    .child(
                        HeroIcon::new(IconName::Layers)
                            .size(HeroIconSize::Md)
                            .role_color(Color::Accent)
                            .build(k),
                    )
                    .child(Heading::h5("Console").build(k)),
            );

        for nav in NavView::ALL {
            let active = s.view == nav;
            sidebar = sidebar.child(
                Button::new(nav.label())
                    .key(nav.key())
                    .variant(if active {
                        Variant::Secondary
                    } else {
                        Variant::Ghost
                    })
                    .leading_icon(nav.icon())
                    .full_width(true)
                    .on_press(move |s: &mut State| s.view = nav)
                    .build(k),
            );
        }

        let topbar = row()
            .w_full()
            .px(24.0)
            .py(14.0)
            .gap(12.0)
            .items_center()
            .child(
                col()
                    .shrink()
                    .min_w(0.0)
                    .gap(2.0)
                    .child(Heading::h4(s.view.label()).build(k))
                    .child(
                        Text::new(s.view.subtitle())
                            .size(TextSize::Xs)
                            .color(TextColor::Muted)
                            .build(k),
                    ),
            )
            .child(spacer())
            .child(
                Button::new("Commands ⌘K")
                    .key("open-palette-btn")
                    .variant(Variant::Outline)
                    .size(Size::Sm)
                    .leading_icon(IconName::Search)
                    .on_press(|s: &mut State| s.palette_open = true)
                    .build(k),
            )
            .child(
                Switch::new(dark)
                    .key("workspace-theme-switch")
                    .label(if dark { "Dark" } else { "Light" })
                    .color(Color::Accent)
                    .on_toggle(move |s: &mut State| s.toggle_appearance(system_dark))
                    .build(k),
            );

        let page_body = match s.view {
            NavView::Overview => overview_page(s, k),
            NavView::Deployments => deployments_page(s, k, &mut layer),
            NavView::Settings => settings_page(s, k),
        };

        let content_area = col()
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .padding(24.0)
            .child(page_body);

        let main_col = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .h_full()
            .fill(k.c.page)
            .child(topbar)
            .child(el().w_full().h(1.0).fill(k.c.border_muted).a11y_hidden())
            .child(content_area);

        // Inspector Drawer for selected deployment.
        let inspected = s
            .inspector_id
            .as_deref()
            .and_then(|id| s.deployments.iter().find(|d| d.id == id));
        if let Some(dep) = inspected {
            let service_name = dep.service.clone();
            let trigger_ret = format!("inspect-{}", dep.id);
            Drawer::new("inspector-drawer")
                .open(true)
                .side(DrawerSide::Right)
                .focus_return(trigger_ret)
                .title(service_name.clone())
                .description(format!("{} · {}", dep.version, dep.env))
                .child(
                    Chip::new(dep.status)
                        .variant(ChipVariant::Soft)
                        .color(status_color(dep.status))
                        .size(Size::Sm)
                        .build(k),
                )
                .child(Text::new(dep.notes.clone()).build(k))
                .footer(
                    row()
                        .gap(8.0)
                        .child(
                            Button::new("Close")
                                .key("drawer-close-btn")
                                .variant(Variant::Secondary)
                                .on_press(|s: &mut State| s.inspector_id = None)
                                .build(k),
                        )
                        .child(
                            Button::new("Promote")
                                .key("drawer-promote-btn")
                                .variant(Variant::Primary)
                                .on_press(move |s: &mut State| {
                                    s.inspector_id = None;
                                    s.push_toast(
                                        "Promotion queued",
                                        format!("{service_name} promoted to production."),
                                        Color::Success,
                                    );
                                })
                                .build(k),
                        ),
                )
                .on_close(|s: &mut State| s.inspector_id = None)
                .build(k, &mut layer);
        }

        // New release Modal.
        Modal::new("release-modal")
            .open(s.release_modal_open)
            .size(ModalSize::Sm)
            .title("Stage new release")
            .description("Adds a verifying rollout entry to the staging environment.")
            .child(
                col()
                    .w_full()
                    .gap(12.0)
                    .child(
                        Input::new(&s.release_service)
                            .key("release-service-input")
                            .label("Service")
                            .on_edit(|s: &mut State| &mut s.release_service)
                            .build(k),
                    )
                    .child(
                        Input::new(&s.release_version)
                            .key("release-version-input")
                            .label("Version")
                            .on_edit(|s: &mut State| &mut s.release_version)
                            .build(k),
                    ),
            )
            .footer(
                row()
                    .gap(8.0)
                    .child(
                        Button::new("Cancel")
                            .key("release-cancel-btn")
                            .variant(Variant::Secondary)
                            .on_press(|s: &mut State| s.release_modal_open = false)
                            .build(k),
                    )
                    .child(
                        Button::new("Stage")
                            .key("release-stage-btn")
                            .variant(Variant::Primary)
                            .on_press(State::stage_release)
                            .build(k),
                    ),
            )
            .on_close(|s: &mut State| s.release_modal_open = false)
            .build(k, &mut layer);

        // Global CommandPalette.
        CommandPalette::new("workspace-cmd", &s.palette_query)
            .open(s.palette_open)
            .group(CommandGroup::new(
                "Navigation",
                [
                    CommandItem::new("go-overview", "Go to Overview")
                        .icon(IconName::LayoutDashboard),
                    CommandItem::new("go-deployments", "Go to Deployments").icon(IconName::Rocket),
                    CommandItem::new("go-settings", "Go to Settings").icon(IconName::Settings),
                ],
            ))
            .group(CommandGroup::new(
                "Actions",
                [
                    CommandItem::new("new-release", "Stage new release").icon(IconName::Plus),
                    CommandItem::new("toggle-theme", "Toggle Light / Dark").icon(IconName::Palette),
                ],
            ))
            .on_edit(|s: &mut State| &mut s.palette_query)
            .on_select(move |s: &mut State, id| s.run_command(id, system_dark))
            .on_close(|s: &mut State| s.palette_open = false)
            .build(k, &mut layer);

        // Notification toasts.
        ToastRegion::new()
            .placement(ToastPlacement::BottomEnd)
            .items(s.toasts.clone())
            .on_dismiss(|s: &mut State, id| s.dismiss_toast(id))
            .build(k, &mut layer);

        let shell = row()
            .key("workspace-shell")
            .w_full()
            .h_full()
            .child(sidebar)
            .child(el().w(1.0).h_full().fill(k.c.border_muted).a11y_hidden())
            .child(main_col);

        root(shell, layer)
    })
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("deployments", |s| s.view = NavView::Deployments),
            ("settings", |s| s.view = NavView::Settings),
            ("drawer-open", |s| {
                s.view = NavView::Deployments;
                s.inspector_id = Some("dep-gateway".to_owned());
            }),
            ("modal-open", |s| {
                s.view = NavView::Deployments;
                s.release_modal_open = true;
            }),
            ("palette-open", |s| s.palette_open = true),
            ("dark", |s| s.set_appearance(Some(Appearance::Dark))),
        ],
        ..AppSpec::new(
            "Workspace Console — RuneHeroUI",
            (1080.0, 720.0),
            State::default,
            view,
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Key, KeyEvent, Mods, Runtime};

    fn settle(rt: &mut Runtime<State>) {
        rt.frame(0.0);
        rt.settle_all();
        rt.frame(1.0 / 60.0);
    }

    fn click_key(rt: &mut Runtime<State>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("element `{key}` not found"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    fn press_key(rt: &mut Runtime<State>, key: Key) {
        rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        settle(rt);
    }

    #[test]
    fn switching_views_and_filtering_deployments_works() {
        for dark in [false, true] {
            let mut rt = Runtime::new(State::default(), view, (1080.0, 720.0), Env::new(dark, 1.0));
            settle(&mut rt);

            assert_eq!(rt.state.view, NavView::Overview);
            assert!(rt.find("overview-table").is_some());

            click_key(&mut rt, "nav-deployments");
            assert_eq!(rt.state.view, NavView::Deployments);
            assert!(rt.find("row-dep-gateway").is_some());
            assert!(rt.find("row-dep-worker").is_some());

            click_key(&mut rt, "env-select-field");
            click_key(&mut rt, "env-select-option-staging");
            assert_eq!(rt.state.env_filter, "staging");
            assert!(rt.find("row-dep-worker").is_some());
            assert!(rt.find("row-dep-gateway").is_none());

            click_key(&mut rt, "nav-settings");
            assert_eq!(rt.state.view, NavView::Settings);
            click_key(&mut rt, "accent-emerald");
            assert_eq!(rt.state.preset, AccentPreset::Emerald);
        }
    }

    #[test]
    fn drawer_and_modal_workflows_emit_toasts_and_escape_dismisses() {
        let mut rt = Runtime::new(
            State::default(),
            view,
            (1080.0, 720.0),
            Env::new(false, 1.0),
        );
        settle(&mut rt);

        click_key(&mut rt, "nav-deployments");
        click_key(&mut rt, "inspect-dep-gateway");
        assert_eq!(rt.state.inspector_id.as_deref(), Some("dep-gateway"));
        assert!(rt.find("inspector-drawer-drawer").is_some());

        press_key(&mut rt, Key::Escape);
        assert!(rt.state.inspector_id.is_none());
        assert!(rt.find("inspector-drawer-drawer").is_none());

        click_key(&mut rt, "new-release-btn");
        assert!(rt.state.release_modal_open);
        assert!(rt.find("release-modal-dialog").is_some());

        click_key(&mut rt, "release-stage-btn");
        assert!(!rt.state.release_modal_open);
        assert_eq!(rt.state.deployments.len(), 5);
        assert_eq!(rt.state.toasts.len(), 1);
        assert!(rt.find("toast-region").is_some());
    }

    #[test]
    fn command_palette_switches_view_and_toggles_theme() {
        let mut rt = Runtime::new(
            State::default(),
            view,
            (1080.0, 720.0),
            Env::new(false, 1.0),
        );
        settle(&mut rt);

        click_key(&mut rt, "open-palette-btn");
        assert!(rt.state.palette_open);
        assert!(rt.find("workspace-cmd-dialog").is_some());

        click_key(&mut rt, "workspace-cmd-item-go-settings");
        assert!(!rt.state.palette_open);
        assert_eq!(rt.state.view, NavView::Settings);

        click_key(&mut rt, "open-palette-btn");
        click_key(&mut rt, "workspace-cmd-item-toggle-theme");
        assert!(rt.state.resolved_dark(false));
    }
}
