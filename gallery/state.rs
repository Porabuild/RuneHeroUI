//! Gallery state, categories, scenes, and OKLCH accent theme presets.

use rune::TextEdit;
use rune_heroui::kit;
use rune_heroui::theme::{Appearance, Theme};
use rune_heroui::{
    DateFieldState, DatePickerState, DateRange, DateRangePickerState, DateValue, DrawerSide,
    IconName, PickerColor, SharedString, TableSort, TimeFieldState, TimeValue, ToastItem,
    ValidationErrors, oklch,
};

/// Top-level gallery navigation categories.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Category {
    /// Hero overview card, quick stats, and live interactive preview.
    #[default]
    Overview,
    /// Buttons, button groups, toggle buttons, toolbar, chips, badges, kbd, and links.
    Buttons,
    /// Surfaces, cards, typography, separators, skeletons, spinners, progress circle, table, icons, alerts, and avatars.
    Surfaces,
    /// Form inputs, toggles, sliders, progress/meter, OTP, number field, search field, fieldset, validation, and listbox.
    Forms,
    /// Tabs, accordion, disclosure, breadcrumbs, pagination, and tag groups.
    Navigation,
    /// Color swatches, swatch picker, color area, sliders, field, and picker.
    Colors,
    /// Calendar, range calendar, date/time fields, and date/range pickers.
    Dates,
    /// Modal, alert dialog, drawer, popover, tooltip, hover card, dropdown, select, combobox, autocomplete, toasts, and palette.
    Overlays,
    /// Forced interaction and validation states matrix.
    States,
    /// Side-by-side native `rune-kit` widgets styled by the exact same HeroUI `Kit`.
    Interop,
}

/// Optional focused sub-view so lower page sections render above the fold in headless scenes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SubView {
    /// Full category page starting at the top.
    #[default]
    Default,
    /// Buttons extras: `Chip`, `Badge`/`BadgeAnchor`, `Kbd`, and `Link`.
    ButtonsExtras,
    /// Surfaces extras: `Separator`, `Skeleton`, `Spinner`, `ScrollShadow`, `HeroIcon`, `Alert`, `Avatar`.
    SurfacesExtras,
    /// Forms inputs: `Field`, `Input`, `TextArea`, `InputGroup`, `InputOtp`, `NumberField`, `Form`, `ListBox`.
    FormsInputs,
    /// Navigation extras: `Breadcrumbs`, `Pagination`, and `TagGroup`.
    NavigationExtras,
}

impl Category {
    /// Every category in sidebar order.
    pub const ALL: [Category; 10] = [
        Category::Overview,
        Category::Buttons,
        Category::Surfaces,
        Category::Forms,
        Category::Navigation,
        Category::Colors,
        Category::Dates,
        Category::Overlays,
        Category::States,
        Category::Interop,
    ];

    /// Stable scene and key identifier.
    pub const fn id(self) -> &'static str {
        match self {
            Category::Overview => "overview",
            Category::Buttons => "buttons",
            Category::Surfaces => "surfaces",
            Category::Forms => "forms",
            Category::Navigation => "navigation",
            Category::Colors => "colors",
            Category::Dates => "dates",
            Category::Overlays => "overlays",
            Category::States => "states",
            Category::Interop => "rune-kit-interop",
        }
    }

    /// Sidebar label.
    pub const fn label(self) -> &'static str {
        match self {
            Category::Overview => "Overview",
            Category::Buttons => "Buttons",
            Category::Surfaces => "Surfaces",
            Category::Forms => "Forms",
            Category::Navigation => "Navigation",
            Category::Colors => "Colors",
            Category::Dates => "Dates",
            Category::Overlays => "Overlays",
            Category::States => "States",
            Category::Interop => "rune-kit Interop",
        }
    }

    /// Short description displayed in the page header and command palette.
    pub const fn subtitle(self) -> &'static str {
        match self {
            Category::Overview => "Native Rust components on Rune and rune-kit.",
            Category::Buttons => "Triggers, groups, toolbars, chips, badges, links.",
            Category::Surfaces => "Surfaces, cards, tables, loaders, icons, avatars.",
            Category::Forms => "Fields, toggles, sliders, search, OTP, validation.",
            Category::Navigation => "Tabs, accordions, breadcrumbs, pagination, tags.",
            Category::Colors => "Swatches, area, channel sliders, hex field, picker.",
            Category::Dates => "Calendars, range grids, date/time fields, pickers.",
            Category::Overlays => "Modals, drawers, menus, pickers, autocomplete.",
            Category::States => "Forced interaction and validation states.",
            Category::Interop => "Native rune-kit widgets sharing one Kit.",
        }
    }

    /// Leading sidebar icon.
    pub const fn icon(self) -> IconName {
        match self {
            Category::Overview => IconName::LayoutDashboard,
            Category::Buttons => IconName::MousePointer,
            Category::Surfaces => IconName::Layers,
            Category::Forms => IconName::SlidersHorizontal,
            Category::Navigation => IconName::Compass,
            Category::Colors => IconName::Palette,
            Category::Dates => IconName::Calendar,
            Category::Overlays => IconName::Maximize2,
            Category::States => IconName::Eye,
            Category::Interop => IconName::Puzzle,
        }
    }
}

/// Four custom OKLCH accent theme presets built with [`Theme::builder`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccentPreset {
    /// Stock HeroUI v3.2.7 blue accent.
    #[default]
    DefaultBlue,
    /// Emerald green accent preset.
    Emerald,
    /// Rose crimson accent preset.
    Rose,
    /// Warm amber accent preset.
    Amber,
}

impl AccentPreset {
    /// Every preset in toolbar display order.
    pub const ALL: [AccentPreset; 4] = [
        AccentPreset::DefaultBlue,
        AccentPreset::Emerald,
        AccentPreset::Rose,
        AccentPreset::Amber,
    ];

    /// Stable identifier.
    pub const fn id(self) -> &'static str {
        match self {
            AccentPreset::DefaultBlue => "default-blue",
            AccentPreset::Emerald => "emerald",
            AccentPreset::Rose => "rose",
            AccentPreset::Amber => "amber",
        }
    }

    /// Short display label.
    pub const fn label(self) -> &'static str {
        match self {
            AccentPreset::DefaultBlue => "Default Blue",
            AccentPreset::Emerald => "Emerald",
            AccentPreset::Rose => "Rose",
            AccentPreset::Amber => "Amber",
        }
    }

    /// Preview swatch color for the toolbar picker.
    pub fn swatch(self, dark: bool) -> rune::Color {
        match (self, dark) {
            (AccentPreset::DefaultBlue, false) => Theme::light().colors.accent.color,
            (AccentPreset::DefaultBlue, true) => Theme::dark().colors.accent.color,
            (AccentPreset::Emerald, false) => oklch(0.52, 0.14, 160.0),
            (AccentPreset::Emerald, true) => oklch(0.70, 0.17, 162.0),
            (AccentPreset::Rose, false) => oklch(0.60, 0.22, 12.0),
            (AccentPreset::Rose, true) => oklch(0.69, 0.20, 12.0),
            (AccentPreset::Amber, false) => oklch(0.68, 0.17, 70.0),
            (AccentPreset::Amber, true) => oklch(0.76, 0.16, 75.0),
        }
    }

    /// Builds a complete HeroUI [`Theme`] for this preset and appearance.
    pub fn build_theme(self, dark: bool) -> Theme {
        let base = if dark { Theme::dark() } else { Theme::light() };
        if self == AccentPreset::DefaultBlue {
            return base;
        }
        let id = format!("{}-{}", self.id(), if dark { "dark" } else { "light" });
        Theme::builder(id, base).accent(self.swatch(dark)).build()
    }
}

/// Default removable chips shown on the Buttons page.
pub const DEFAULT_CHIPS: [&str; 4] = ["Rust 1.100", "Rune", "HeroUI v3", "OKLCH"];

/// Default removable tags shown on the Navigation page.
pub const DEFAULT_TAGS: [&str; 5] = ["Design", "Rust", "Desktop", "A11y", "Themes"];

/// Live custom theme overrides applied by the Theme Studio host bridge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CustomThemeSpec {
    pub l: f32,
    pub c: f32,
    pub h: f32,
    pub radius: f32,
    pub border_width: f32,
    pub vibrant: bool,
}

impl Default for CustomThemeSpec {
    fn default() -> Self {
        Self {
            l: 0.62,
            c: 0.21,
            h: 253.0,
            radius: 8.0,
            border_width: 1.0,
            vibrant: false,
        }
    }
}

impl CustomThemeSpec {
    /// Clamps overrides into finite, visually safe ranges.
    pub fn sanitized(self) -> Self {
        let base = Self::default();
        Self {
            l: if self.l.is_finite() {
                self.l.clamp(0.0, 1.0)
            } else {
                base.l
            },
            c: if self.c.is_finite() {
                self.c.clamp(0.0, 0.4)
            } else {
                base.c
            },
            h: if self.h.is_finite() {
                self.h.rem_euclid(360.0)
            } else {
                base.h
            },
            radius: if self.radius.is_finite() {
                self.radius.clamp(0.0, 32.0)
            } else {
                base.radius
            },
            border_width: if self.border_width.is_finite() {
                self.border_width.clamp(0.0, 8.0)
            } else {
                base.border_width
            },
            vibrant: self.vibrant,
        }
    }
}

/// Complete interactive application state for the RuneHeroUI Gallery.
pub struct GalleryState {
    // Shell & theming
    pub category: Category,
    pub subview: SubView,
    pub tile: Option<&'static str>,
    pub state_tile: Option<&'static str>,
    pub component: Option<&'static str>,
    /// `None` follows `cx.system_dark()` so `--theme light|dark` works automatically.
    pub appearance: Option<Appearance>,
    pub accent: AccentPreset,
    pub custom_theme: Option<CustomThemeSpec>,
    pub focused_disabled: bool,
    pub focused_invalid: bool,
    pub focused_pending: bool,
    pub embedded: bool,

    // Overview
    pub overview_notifications: bool,
    pub overview_clicks: usize,
    pub overview_alert_visible: bool,

    // Buttons
    pub btn_presses: usize,
    pub btn_toggle_bold: bool,
    pub btn_toggle_italic: bool,
    pub btn_toggle_pin: bool,
    pub btn_pending: bool,
    pub btn_chips: Vec<&'static str>,
    pub btn_last_action: String,

    // Surfaces
    pub surfaces_alert_open: [bool; 5],

    // Forms
    pub form_switch_on: bool,
    pub form_switch_beta: bool,
    pub form_cb_terms: bool,
    pub form_cb_newsletter: bool,
    pub form_cb_group: [bool; 3],
    pub form_radio_plan: &'static str,
    pub form_slider: f32,
    pub form_name: TextEdit,
    pub form_email: TextEdit,
    pub form_bio: TextEdit,
    pub form_domain: TextEdit,
    pub form_otp: String,
    pub form_otp_done: bool,
    pub form_qty: kit::NumberFieldState,
    pub form_list_selected: Vec<SharedString>,
    pub form_submitted: bool,
    pub form_errors: Option<ValidationErrors>,

    // Navigation
    pub nav_tab_primary: String,
    pub nav_tab_secondary: String,
    pub nav_accordion_open: Vec<String>,
    pub nav_disclosure_open: bool,
    pub nav_breadcrumb: String,
    pub nav_page: usize,
    pub nav_tags: Vec<&'static str>,
    pub nav_selected_tags: Vec<String>,

    // Overlays
    pub modal_open: bool,
    pub alert_dialog_open: bool,
    pub drawer_open: bool,
    pub drawer_side: DrawerSide,
    pub popover_open: bool,
    pub tooltip_open: bool,
    pub hover_card_open: bool,
    pub dropdown_open: bool,
    pub dropdown_last: String,
    pub dropdown_wrap: bool,
    pub select_open: bool,
    pub select_value: Option<String>,
    pub combobox_open: bool,
    pub combobox_query: TextEdit,
    pub combobox_value: Option<String>,
    pub toasts: Vec<ToastItem>,
    pub next_toast_id: usize,
    pub command_palette_open: bool,
    pub command_query: TextEdit,
    pub overlay_last_event: String,

    // rune-kit interop
    pub interop_table: kit::TableState,
    pub interop_files: kit::TreeModel<kit::FileNode<()>>,
    pub interop_selected_file: String,
    pub interop_switch: bool,
    pub interop_callout_open: bool,

    // States matrix
    pub state_input_edit: TextEdit,
    pub state_group_edit: TextEdit,
    pub state_slider: f32,

    // Colors page
    pub color_value: PickerColor,
    pub color_hex_edit: TextEdit,
    pub color_picker_open: bool,

    // Dates page
    pub date_cal_state: DatePickerState,
    pub date_range_cal_state: DatePickerState,
    pub date_field_state: DateFieldState,
    pub date_picker_field: DateFieldState,
    pub date_range_picker_state: DateRangePickerState,
    pub time_field_state: TimeFieldState,

    // Wave A demos
    pub toolbar_last: String,
    pub progress_circle_val: f32,
    pub table_selected: Option<String>,
    pub table_sort: Option<TableSort>,
    pub search_query: TextEdit,
    pub fieldset_street: TextEdit,
    pub fieldset_city: TextEdit,
    pub autocomplete_query: TextEdit,
    pub autocomplete_open: bool,
    pub autocomplete_value: Option<String>,
}

impl GalleryState {
    /// Creates the default gallery state with `appearance: None` (follows system theme).
    pub fn new() -> Self {
        let mut interop_table = kit::TableState::new()
            .key("interop-crates-table")
            .multi_select(false);
        interop_table.select("crate-0");

        let paths = [
            "Cargo.toml",
            "src/core/color.rs",
            "src/core/enums.rs",
            "src/theme/kit_adapter.rs",
            "src/theme/builder.rs",
            "src/components/display/card.rs",
            "src/components/buttons/button.rs",
            "src/components/forms/form.rs",
            "src/components/overlays/modal.rs",
            "src/lib.rs",
            "gallery/main.rs",
        ];
        let mut interop_files = kit::FileTree::new()
            .key("interop-file-tree")
            .compact_folders(false)
            .build(paths.map(|p| (p, ())));
        interop_files.expand_to("src/theme/kit_adapter.rs");
        interop_files.select("src/theme/kit_adapter.rs");

        Self {
            category: Category::Overview,
            subview: SubView::Default,
            tile: None,
            state_tile: None,
            component: None,
            appearance: None,
            accent: AccentPreset::DefaultBlue,
            custom_theme: None,
            focused_disabled: false,
            focused_invalid: false,
            focused_pending: false,
            embedded: false,

            overview_notifications: true,
            overview_clicks: 0,
            overview_alert_visible: true,

            btn_presses: 0,
            btn_toggle_bold: true,
            btn_toggle_italic: false,
            btn_toggle_pin: false,
            btn_pending: false,
            btn_chips: DEFAULT_CHIPS.to_vec(),
            btn_last_action: "No action triggered yet".to_owned(),

            surfaces_alert_open: [true; 5],

            form_switch_on: true,
            form_switch_beta: false,
            form_cb_terms: true,
            form_cb_newsletter: false,
            form_cb_group: [true, false, true],
            form_radio_plan: "pro",
            form_slider: 64.0,
            form_name: TextEdit::new("Ada Lovelace"),
            form_email: TextEdit::new("ada@example.com"),
            form_bio: TextEdit::new("Exploring hybrid HeroUI v3 components rendered by Rune."),
            form_domain: TextEdit::new("runeheroui"),
            form_otp: "42".to_owned(),
            form_otp_done: false,
            form_qty: kit::NumberFieldState::new(Some(3.0)),
            form_list_selected: vec![SharedString::from("theme")],
            form_submitted: false,
            form_errors: None,

            nav_tab_primary: "overview".to_owned(),
            nav_tab_secondary: "tokens".to_owned(),
            nav_accordion_open: vec!["what".to_owned()],
            nav_disclosure_open: true,
            nav_breadcrumb: "components".to_owned(),
            nav_page: 3,
            nav_tags: DEFAULT_TAGS.to_vec(),
            nav_selected_tags: vec!["Rust".to_owned(), "Themes".to_owned()],

            modal_open: false,
            alert_dialog_open: false,
            drawer_open: false,
            drawer_side: DrawerSide::Right,
            popover_open: false,
            tooltip_open: false,
            hover_card_open: false,
            dropdown_open: false,
            dropdown_last: "None".to_owned(),
            dropdown_wrap: true,
            select_open: false,
            select_value: Some("rust".to_owned()),
            combobox_open: false,
            combobox_query: TextEdit::new(""),
            combobox_value: Some("emerald".to_owned()),
            toasts: Vec::new(),
            next_toast_id: 1,
            command_palette_open: false,
            command_query: TextEdit::new(""),
            overlay_last_event: "Open any overlay trigger to test layer rendering".to_owned(),

            interop_table,
            interop_files,
            interop_selected_file: "src/theme/kit_adapter.rs".to_owned(),
            interop_switch: true,
            interop_callout_open: true,

            state_input_edit: TextEdit::new("Hello"),
            state_group_edit: TextEdit::new("ada"),
            state_slider: 62.0,

            color_value: PickerColor::from_hex("#0085F5").unwrap_or_default(),
            color_hex_edit: TextEdit::new("#0085F5"),
            color_picker_open: false,

            date_cal_state: DatePickerState::for_month(2026, 9),
            date_range_cal_state: {
                let mut st = DatePickerState::for_month_range(2026, 9);
                if let (Some(start), Some(end)) =
                    (DateValue::new(2026, 9, 5), DateValue::new(2026, 9, 12))
                {
                    st.set_selected_range(Some(DateRange::new(start, end)));
                }
                st
            },
            date_field_state: DateFieldState::new(DateValue::new(2025, 12, 25)),
            date_picker_field: DateFieldState::new(DateValue::new(2025, 12, 25)),
            date_range_picker_state: DateRangePickerState::new(
                match (DateValue::new(2025, 12, 8), DateValue::new(2025, 12, 14)) {
                    (Some(start), Some(end)) => Some(DateRange::new(start, end)),
                    _ => None,
                },
            ),
            time_field_state: TimeFieldState::new(TimeValue::hm(9, 30)),

            toolbar_last: "None".to_owned(),
            progress_circle_val: 60.0,
            table_selected: Some("tony".to_owned()),
            table_sort: None,
            search_query: TextEdit::new(""),
            fieldset_street: TextEdit::new("221B Baker Street"),
            fieldset_city: TextEdit::new("London"),
            autocomplete_query: TextEdit::new(""),
            autocomplete_open: false,
            autocomplete_value: Some("rust".to_owned()),
        }
    }

    /// Resolves whether dark mode is active, respecting `--theme` when `appearance` is `None`.
    pub fn is_dark(&self, system_dark: bool) -> bool {
        match self.appearance {
            Some(a) => a.is_dark(),
            None => system_dark,
        }
    }

    /// Explicitly flips the appearance opposite to the currently resolved theme.
    pub fn toggle_appearance(&mut self, currently_dark: bool) {
        self.appearance = Some(if currently_dark {
            Appearance::Light
        } else {
            Appearance::Dark
        });
    }

    /// Pushes a notification toast into the region.
    pub fn push_toast(&mut self, title: &str, description: &str, color: rune_heroui::Color) {
        let id = format!("toast-{}", self.next_toast_id);
        self.next_toast_id += 1;
        let item = ToastItem::new(id, title)
            .description(description)
            .color(color)
            .action_label("Undo");
        self.toasts.push(item);
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
        self.overlay_last_event = format!("Toast pushed: {title}");
    }

    /// Removes a toast by identifier.
    pub fn dismiss_toast(&mut self, id: &str) {
        self.toasts.retain(|t| t.id() != id);
    }

    /// Validates the demo form on the Forms page.
    pub fn validate_and_submit_form(&mut self) {
        let mut errors = ValidationErrors::new();
        if self.form_name.text.trim().is_empty() {
            errors = errors.set("name", "Display name is required.");
        }
        let email = self.form_email.text.trim();
        if email.is_empty() || !email.contains('@') {
            errors = errors.set("email", "Enter a valid email address containing '@'.");
        }
        if !self.form_cb_terms {
            errors = errors.set("terms", "Accept the workspace terms before continuing.");
        }
        if errors.is_empty() {
            self.form_errors = None;
            self.form_submitted = true;
        } else {
            self.form_errors = Some(errors);
            self.form_submitted = false;
        }
    }

    /// Pre-populates representative toasts for the `toast-open` scene.
    pub fn seed_demo_toasts(&mut self) {
        self.toasts.clear();
        self.push_toast(
            "Snapshot captured",
            "Rendered cleanly in 1200×900 headless mode.",
            rune_heroui::Color::Success,
        );
        self.push_toast(
            "Theme contrast check",
            "Verified OKLCH accent foreground parity.",
            rune_heroui::Color::Warning,
        );
    }

    /// Builds the active [`Theme`], applying [`Self::custom_theme`] when present.
    pub fn build_theme(&self, dark: bool) -> Theme {
        if let Some(spec) = self.custom_theme {
            let spec = spec.sanitized();
            let base = if dark { Theme::dark() } else { Theme::light() };
            Theme::builder("custom-studio", base)
                .accent(oklch(spec.l, spec.c, spec.h))
                .radius(spec.radius)
                .border_width(spec.border_width)
                .vibrant_palette(spec.vibrant)
                .build()
        } else {
            self.accent.build_theme(dark)
        }
    }

    /// Applies partial Theme Studio overrides (`runeheroui:set-theme-doc`).
    #[expect(
        clippy::too_many_arguments,
        reason = "mirrors the flat JS postMessage bridge payload without requiring serde"
    )]
    pub fn apply_theme_doc(
        &mut self,
        dark: Option<bool>,
        reset: bool,
        l: Option<f32>,
        c: Option<f32>,
        h: Option<f32>,
        radius: Option<f32>,
        border_width: Option<f32>,
        vibrant: Option<bool>,
    ) {
        if let Some(is_dark) = dark {
            self.appearance = Some(if is_dark {
                Appearance::Dark
            } else {
                Appearance::Light
            });
        }
        if reset {
            self.custom_theme = None;
            return;
        }
        if l.is_some()
            || c.is_some()
            || h.is_some()
            || radius.is_some()
            || border_width.is_some()
            || vibrant.is_some()
        {
            let mut spec = self.custom_theme.unwrap_or_default();
            if let Some(v) = l.filter(|v| v.is_finite()) {
                spec.l = v;
            }
            if let Some(v) = c.filter(|v| v.is_finite()) {
                spec.c = v;
            }
            if let Some(v) = h.filter(|v| v.is_finite()) {
                spec.h = v;
            }
            if let Some(v) = radius.filter(|v| v.is_finite()) {
                spec.radius = v;
            }
            if let Some(v) = border_width.filter(|v| v.is_finite()) {
                spec.border_width = v;
            }
            if let Some(v) = vibrant {
                spec.vibrant = v;
            }
            self.custom_theme = Some(spec.sanitized());
        }
    }

    /// Selects a named accent preset (`runeheroui:set-accent`) and clears any custom theme.
    pub fn apply_accent(&mut self, accent: &str) {
        if let Some(preset) = AccentPreset::ALL.into_iter().find(|p| p.id() == accent) {
            self.custom_theme = None;
            self.accent = preset;
        }
    }

    /// Updates live focused-component state flags (`runeheroui:set-state`).
    pub fn apply_focused_state(
        &mut self,
        disabled: Option<bool>,
        invalid: Option<bool>,
        pending: Option<bool>,
    ) {
        if let Some(v) = disabled {
            self.focused_disabled = v;
        }
        if let Some(v) = invalid {
            self.focused_invalid = v;
        }
        if let Some(v) = pending {
            self.focused_pending = v;
        }
    }

    /// Resets scene-critical overlay, subview, tile, and focused state flags before switching scenes.
    ///
    /// Preserves `accent` and `custom_theme` so switching components keeps the chosen theme.
    pub fn clear_overlays(&mut self) {
        self.subview = SubView::Default;
        self.tile = None;
        self.state_tile = None;
        self.component = None;
        self.focused_disabled = false;
        self.focused_invalid = false;
        self.focused_pending = false;
        self.modal_open = false;
        self.alert_dialog_open = false;
        self.drawer_open = false;
        self.popover_open = false;
        self.tooltip_open = false;
        self.hover_card_open = false;
        self.dropdown_open = false;
        self.select_open = false;
        self.combobox_open = false;
        self.autocomplete_open = false;
        self.color_picker_open = false;
        self.command_palette_open = false;
        self.toasts.clear();
    }

    /// Applies optional theme, category, tile, state-scene, or focused component overrides from query params or a host bridge.
    pub fn apply_query(
        &mut self,
        theme: &str,
        category: &str,
        tile: &str,
        state_slug: &str,
        component: &str,
    ) {
        match theme {
            "dark" => self.appearance = Some(Appearance::Dark),
            "light" => self.appearance = Some(Appearance::Light),
            "system" => self.appearance = None,
            _ => {}
        }

        if !component.is_empty() {
            if component == "theme-preview" {
                self.clear_overlays();
                self.component = Some("theme-preview");
                return;
            }
            if let Some((slug, _, cat)) = crate::pages::match_component(component) {
                self.clear_overlays();
                self.category = cat;
                self.component = Some(slug);
                return;
            }
        }

        if !tile.is_empty() {
            if let Some(matched) = crate::tiles::match_tile_slug(tile) {
                self.clear_overlays();
                self.state_tile = None;
                self.tile = Some(matched);
            }
        } else if !state_slug.is_empty() {
            if let Some(&matched) = crate::tiles::STATE_SLUGS
                .iter()
                .find(|&&slug| slug == state_slug)
            {
                self.clear_overlays();
                self.tile = None;
                self.state_tile = Some(matched);
            }
        } else if !category.is_empty() {
            if let Some(matched) = Category::ALL.into_iter().find(|c| c.id() == category) {
                self.clear_overlays();
                self.tile = None;
                self.state_tile = None;
                self.category = matched;
            }
        }
    }
}

impl Default for GalleryState {
    fn default() -> Self {
        Self::new()
    }
}
