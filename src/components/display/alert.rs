//! Alert — HeroUI v3 status alert banner (`role="alert"` by default).
//!
//! Matches `@heroui/alert` v3.2.7 styling: the container always paints
//! `theme.colors.surface.background` with `theme.layout.surface_shadow`, while
//! the semantic status tints only the indicator icon and title text
//! (`theme.colors.foreground` for [`AlertStatus::Default`], and
//! `soft_fg_for_role` for `Accent`, `Success`, `Warning`, and `Danger`).
//!
//! Adds optional Rune-Kit style `.on_dismiss` / `.on_dismiss_tx` affordance
//! rendering a keyboard-focusable Lucide `X` close button.

use crate::core::Color;
use crate::theme::IconName;
use rune::{El, TextStyle, Tx, col, el, icon, row, text};
use rune_headless::Acts;
use rune_kit::Kit;

use crate::components::common::{apply_focus_ring, hero_tokens, nonblank, soft_fg_for_role};
use crate::components::display::surface::apply_shadows;

/// Semantic status tone for [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertStatus {
    /// Neutral informational alert (`theme.colors.foreground` accent).
    #[default]
    Default,
    /// Brand accent alert.
    Accent,
    /// Positive confirmation alert.
    Success,
    /// Caution / warning alert.
    Warning,
    /// Error / destructive alert.
    Danger,
}

impl AlertStatus {
    /// Every alert status, in declaration order.
    pub const ALL: [AlertStatus; 5] = [
        AlertStatus::Default,
        AlertStatus::Accent,
        AlertStatus::Success,
        AlertStatus::Warning,
        AlertStatus::Danger,
    ];

    /// Converts this status to the corresponding HeroUI semantic [`Color`] role.
    pub const fn to_color(self) -> Color {
        match self {
            AlertStatus::Default => Color::Default,
            AlertStatus::Accent => Color::Accent,
            AlertStatus::Success => Color::Success,
            AlertStatus::Warning => Color::Warning,
            AlertStatus::Danger => Color::Danger,
        }
    }

    /// A human-readable label for this status.
    pub fn label(self) -> &'static str {
        self.to_color().label()
    }

    fn default_icon(self) -> IconName {
        match self {
            AlertStatus::Default | AlertStatus::Accent => IconName::Info,
            AlertStatus::Success => IconName::CircleCheck,
            AlertStatus::Warning => IconName::TriangleAlert,
            AlertStatus::Danger => IconName::CircleAlert,
        }
    }
}

impl From<Color> for AlertStatus {
    fn from(color: Color) -> Self {
        match color {
            Color::Default => AlertStatus::Default,
            Color::Accent => AlertStatus::Accent,
            Color::Success => AlertStatus::Success,
            Color::Warning => AlertStatus::Warning,
            Color::Danger => AlertStatus::Danger,
        }
    }
}

impl From<AlertStatus> for Color {
    fn from(status: AlertStatus) -> Self {
        status.to_color()
    }
}

enum Indicator {
    Default,
    Icon(IconName),
    Custom(El),
    Hidden,
}

/// HeroUI v3 alert banner exposing `role="alert"` by default.
pub struct Alert {
    key: Option<String>,
    status: AlertStatus,
    title: Option<String>,
    description: Option<String>,
    description_content: Option<El>,
    indicator: Indicator,
    actions: Vec<El>,
    children: Vec<El>,
    dismiss: Option<Acts>,
    dismiss_label: Option<String>,
    radius: Option<f32>,
    role: &'static str,
    label: Option<String>,
}

impl Alert {
    /// Creates an alert with the given title and [`AlertStatus::Default`].
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            key: None,
            status: AlertStatus::Default,
            title: Some(title.into()),
            description: None,
            description_content: None,
            indicator: Indicator::Default,
            actions: Vec::new(),
            children: Vec::new(),
            dismiss: None,
            dismiss_label: None,
            radius: None,
            role: "alert",
            label: None,
        }
    }

    /// Creates an alert with no initial title (for description-only notices).
    pub fn empty() -> Self {
        Self {
            key: None,
            status: AlertStatus::Default,
            title: None,
            description: None,
            description_content: None,
            indicator: Indicator::Default,
            actions: Vec::new(),
            children: Vec::new(),
            dismiss: None,
            dismiss_label: None,
            radius: None,
            role: "alert",
            label: None,
        }
    }

    /// Sets the element key (inner nodes are keyed `indicator`, `content`,
    /// `title`, `description`, `actions`, and `close` beneath it).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = nonblank(key);
        self
    }

    /// Sets the semantic status (`AlertStatus` or `Color`).
    pub fn status(mut self, status: impl Into<AlertStatus>) -> Self {
        self.status = status.into();
        self
    }

    /// Sets or replaces the alert title line.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = nonblank(title);
        self
    }

    /// Sets the muted description copy under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Appends rich custom content inside the content column beneath the description.
    pub fn description_content(mut self, content: El) -> Self {
        self.description_content = Some(content);
        self
    }

    /// Overrides the status indicator with a Lucide [`IconName`].
    pub fn icon(mut self, name: IconName) -> Self {
        self.indicator = Indicator::Icon(name);
        self
    }

    /// Replaces the status indicator with a custom element inside the padded box.
    pub fn indicator(mut self, content: El) -> Self {
        self.indicator = Indicator::Custom(content);
        self
    }

    /// Hides the leading status indicator slot.
    pub fn hide_icon(mut self) -> Self {
        self.indicator = Indicator::Hidden;
        self
    }

    /// Appends an action element to the wrapping actions row inside the alert.
    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    /// Appends multiple action elements to the wrapping actions row.
    pub fn actions(mut self, actions: impl IntoIterator<Item = El>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// Appends a trailing composed child after the content column.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple trailing composed children.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Shows a dismiss button using Lucide `X` that invokes `f(&mut S)`.
    pub fn on_dismiss<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let mut acts = Acts::default();
        acts.press(f);
        self.dismiss = Some(acts);
        self
    }

    /// Shows a dismiss button using Lucide `X` that invokes `f(&mut S, &mut Tx)`.
    pub fn on_dismiss_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let mut acts = Acts::default();
        acts.press_tx(f);
        self.dismiss = Some(acts);
        self
    }

    /// Overrides the dismiss button's accessible label (defaults to `"Close"`).
    pub fn dismiss_label(mut self, label: impl Into<String>) -> Self {
        self.dismiss_label = nonblank(label);
        self
    }

    /// Overrides the container corner radius (defaults to `theme.layout.radius_xl()`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(if radius.is_finite() {
            radius.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Overrides the accessibility role (defaults to `"alert"`).
    pub fn role(mut self, role: &'static str) -> Self {
        self.role = role;
        self
    }

    /// Overrides the accessible name (defaults to the title when set).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Builds the alert element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let bg = theme.colors.surface.background;
        let role_fg = match self.status {
            AlertStatus::Default => theme.colors.foreground,
            other => soft_fg_for_role(theme, other.to_color()),
        };
        let radius = self
            .radius
            .unwrap_or_else(|| theme.layout.capped(theme.layout.radius_xl()));
        let title = self.title.and_then(nonblank);
        let accessible_label = self.label.or_else(|| title.clone());

        let mut root = row()
            .role(self.role)
            .w_full()
            .items_start()
            .gap(16.0)
            .px(16.0)
            .py(12.0)
            .radius(radius)
            .fill(bg);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if let Some(label) = accessible_label {
            root = root.label(label);
        }
        if !theme.layout.surface_shadow.is_empty() {
            root = apply_shadows(root, &theme.layout.surface_shadow, bg);
        } else {
            root = root.border(theme.layout.border_width, theme.colors.border);
        }

        let indicator_box = match self.indicator {
            Indicator::Default => Some(
                el().key("indicator")
                    .padding(4.0)
                    .center()
                    .child(
                        icon(self.status.default_icon().to_rune_icon(), 16.0)
                            .color(role_fg)
                            .a11y_hidden(),
                    )
                    .a11y_hidden(),
            ),
            Indicator::Icon(name) => Some(
                el().key("indicator")
                    .padding(4.0)
                    .center()
                    .child(icon(name.to_rune_icon(), 16.0).color(role_fg).a11y_hidden())
                    .a11y_hidden(),
            ),
            Indicator::Custom(content) => {
                Some(el().key("indicator").padding(4.0).center().child(content))
            }
            Indicator::Hidden => None,
        };
        if let Some(ind) = indicator_box {
            root = root.child(ind);
        }

        let mut content = col().key("content").grow(1.0).shrink().min_w(0.0);
        if let Some(title) = title {
            content = content.child(
                text(title)
                    .key("title")
                    .font(TextStyle::new(14.0, 500.0).lh(24.0))
                    .color(role_fg)
                    .wrap()
                    .w_full(),
            );
        }
        if let Some(description) = self.description {
            content = content.child(
                text(description)
                    .key("description")
                    .font(TextStyle::new(14.0, 400.0).lh(20.0))
                    .color(theme.colors.muted)
                    .wrap()
                    .w_full(),
            );
        }
        if let Some(extra) = self.description_content {
            content = content.child(extra);
        }
        if !self.actions.is_empty() {
            content = content.child(
                row()
                    .key("actions")
                    .pt(8.0)
                    .gap(8.0)
                    .flex_wrap()
                    .children(self.actions),
            );
        }
        root = root.child(content);
        root = root.children(self.children);

        if let Some(acts) = self.dismiss {
            let btn_radius = theme.layout.capped(theme.layout.radius_md());
            let dismiss_label = self
                .dismiss_label
                .unwrap_or_else(|| rune::labels::label(rune::Label::Close));
            let btn = k.interactive(apply_focus_ring(
                k,
                row()
                    .key("close")
                    .role("button")
                    .label(dismiss_label)
                    .size(24.0, 24.0)
                    .center()
                    .radius(btn_radius)
                    .focusable(true)
                    .cursor(theme.layout.cursor_interactive)
                    .child(
                        icon(IconName::X.to_rune_icon(), 16.0)
                            .color(theme.colors.muted)
                            .a11y_hidden(),
                    ),
                btn_radius,
                false,
            ));
            root = root.child(acts.apply(btn, true));
        }
        root
    }
}
