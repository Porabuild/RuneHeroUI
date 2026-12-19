//! HeroUI v3 `Tabs` built on [`rune_headless::Tabs`] with pill or underline indicators.

use std::rc::Rc;

use crate::core::{Orientation, Size};
use crate::theme::IconName;
use rune::{Cursor, El, TextStyle, col, icon, row, text};
use rune_headless::{ItemHandler, TabActivation, TabItem as HeadlessTabItem, TabState};
use rune_kit::Kit;

use crate::components::common::{
    apply_focus_ring, control_font, control_icon_size, disabled_opacity, hero_tokens, nonblank,
    scoped_key,
};

use super::to_rune_orientation;

/// Visual style of a [`Tabs`] bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsVariant {
    /// Segmented pill track (`default` background with elevated `segment` indicator).
    #[default]
    Primary,
    /// Flat tab bar with an `accent` underline (or side bar when vertical).
    Secondary,
}

impl TabsVariant {
    /// Every tabs variant in declaration order.
    pub const ALL: [TabsVariant; 2] = [TabsVariant::Primary, TabsVariant::Secondary];

    /// Human-readable label for this variant.
    pub const fn label(self) -> &'static str {
        match self {
            TabsVariant::Primary => "Primary",
            TabsVariant::Secondary => "Secondary",
        }
    }
}

/// One tab trigger and optional associated panel inside [`Tabs`].
pub struct TabItem {
    id: String,
    label: String,
    icon: Option<IconName>,
    is_disabled: bool,
    panel: Option<El>,
}

impl TabItem {
    /// Creates a tab item with stable `id` and visible `label`.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            is_disabled: false,
            panel: None,
        }
    }

    /// Places a leading Lucide [`IconName`] inside the tab trigger.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disables this individual tab item.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Attaches the panel content rendered when this tab is selected.
    pub fn panel(mut self, panel: El) -> Self {
        self.panel = Some(panel);
        self
    }
}

/// Tabbed navigation delegating WAI-ARIA `tablist`/`tab`/`tabpanel`, roving
/// keyboard focus, and disabled skipping to [`rune_headless::Tabs`].
///
/// Each tab trigger is keyed `"{key}-tab-{id}"` and the active panel is keyed
/// `"{key}-panel-{index}"`.
pub struct Tabs {
    key: String,
    label: Option<String>,
    variant: TabsVariant,
    orientation: Orientation,
    size: Size,
    activation: TabActivation,
    selected: Option<String>,
    full_width: bool,
    is_disabled: bool,
    tabs: Vec<TabItem>,
    on_select: Option<ItemHandler>,
}

impl Tabs {
    /// Creates a horizontal primary medium tabs group keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: None,
            variant: TabsVariant::Primary,
            orientation: Orientation::Horizontal,
            size: Size::Md,
            activation: TabActivation::Automatic,
            selected: None,
            full_width: false,
            is_disabled: false,
            tabs: Vec::new(),
            on_select: None,
        }
    }

    /// Sets the accessible label (`aria-label`) on the `tablist`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets the visual [`TabsVariant`] (`Primary` pill track or `Secondary` underline).
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets horizontal or vertical tab orientation.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the tab text, height, and icon [`Size`].
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets automatic (select on focus) or manual (select on Enter/Space) keyboard activation.
    pub fn activation(mut self, activation: TabActivation) -> Self {
        self.activation = activation;
        self
    }

    /// Sets the currently selected tab id (defaults to the first enabled tab).
    pub fn selected(mut self, id: impl Into<String>) -> Self {
        self.selected = nonblank(id);
        self
    }

    /// Expands the tablist to fill its container width (distributing horizontal tabs evenly).
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Disables every tab item in the group.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Appends a [`TabItem`].
    pub fn tab(mut self, tab: TabItem) -> Self {
        self.tabs.push(tab);
        self
    }

    /// Appends an iterator of [`TabItem`]s.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = TabItem>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    /// Attaches a callback receiving the newly selected tab's `id`.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, _idx, id, _tx| f(s.downcast::<S>(), id)));
        self
    }

    /// Attaches a callback receiving `&mut S`, the selected tab's `id`, and `&mut Tx`.
    pub fn on_select_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut rune::Tx) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(move |s, _idx, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// Builds the `tablist` and optional active `tabpanel` separately.
    pub fn build_parts(self, k: &Kit) -> (El, Option<El>) {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let horizontal = self.orientation.is_horizontal();
        let font = control_font(k, self.size);
        let icon_px = (control_icon_size(self.size) - 2.0).max(12.0);
        let (tab_h, tab_px) = match self.size {
            Size::Sm => (28.0, 12.0),
            Size::Md => (32.0, 16.0),
            Size::Lg => (36.0, 18.0),
        };

        let selected_index = self
            .selected
            .as_deref()
            .and_then(|id| self.tabs.iter().position(|t| t.id == id))
            .unwrap_or(0);

        let icons: Rc<[Option<IconName>]> = self.tabs.iter().map(|t| t.icon).collect();
        let base_key = self.key.clone();
        let list_key = scoped_key(&base_key, "tablist");
        let indicator_key = format!("{base_key}-indicator");
        let variant = self.variant;
        let full_width = self.full_width;
        let track_radius = if horizontal {
            999.0
        } else {
            theme.layout.capped(theme.layout.radius_2xl())
        };
        let pill_radius = 999.0;
        let border_w = theme.layout.border_width.max(1.0);

        let effective_selected = if self.is_disabled {
            None
        } else {
            let count = self.tabs.len();
            if selected_index < count && !self.tabs[selected_index].is_disabled {
                Some(selected_index)
            } else {
                self.tabs.iter().position(|t| !t.is_disabled)
            }
        };
        let selected_tab_key =
            effective_selected.map(|idx| format!("{base_key}-tab-{}", self.tabs[idx].id));
        let sliding_rect = selected_tab_key.as_deref().and_then(|tab_key| {
            let lr = read_layout_rect(&list_key)?;
            let tr = read_layout_rect(tab_key)?;
            (tr[2] > 0.0 && tr[3] > 0.0).then_some((lr, tr))
        });
        let has_sliding_indicator = sliding_rect.is_some();

        let mut list_el = if horizontal {
            row().center_y()
        } else {
            col().items_stretch()
        }
        .key(list_key);

        match variant {
            TabsVariant::Primary => {
                list_el = list_el
                    .padding(4.0)
                    .gap(2.0)
                    .radius(track_radius)
                    .fill(theme.colors.default.color);
                if full_width {
                    list_el = list_el.w_full();
                }
            }
            TabsVariant::Secondary => {
                let sides = if horizontal {
                    [0.0, 0.0, border_w, 0.0]
                } else {
                    [0.0, border_w, 0.0, 0.0]
                };
                list_el = list_el
                    .gap(4.0)
                    .border_sides(sides, theme.colors.separator)
                    .border_layout();
                if horizontal || full_width {
                    list_el = list_el.w_full();
                }
            }
        }

        if let Some((lr, tr)) = sliding_rect {
            let indicator = match variant {
                TabsVariant::Primary => {
                    let lx = tr[0] - lr[0];
                    let ly = tr[1] - lr[1];
                    let pill = rune::el()
                        .key(indicator_key)
                        .absolute(lx, ly)
                        .size(tr[2], tr[3])
                        .radius(pill_radius)
                        .fill(theme.colors.segment.background)
                        .token_motion(k.motion.control)
                        .a11y_hidden()
                        .inert();
                    k.elevate(pill, &theme.layout.field_shadow)
                }
                TabsVariant::Secondary => {
                    let thickness = 2.0;
                    let (lx, ly, lw, lh) = if horizontal {
                        (
                            tr[0] - lr[0],
                            (tr[1] - lr[1] + tr[3] - thickness).max(0.0),
                            tr[2],
                            thickness,
                        )
                    } else {
                        (
                            (tr[0] - lr[0] + tr[2] - thickness).max(0.0),
                            tr[1] - lr[1],
                            thickness,
                            tr[3],
                        )
                    };
                    rune::el()
                        .key(indicator_key)
                        .absolute(lx, ly)
                        .size(lw, lh)
                        .radius(1.0)
                        .fill(theme.colors.accent.color)
                        .token_motion(k.motion.control)
                        .a11y_hidden()
                        .inert()
                }
            };
            list_el = list_el.child(indicator);
        }

        let mut headless = rune_headless::Tabs::new(self.key)
            .orientation(to_rune_orientation(self.orientation))
            .activation(self.activation)
            .selected(selected_index)
            .tablist(list_el);

        if let Some(label) = self.label {
            headless = headless.label(label);
        }
        if let Some(cb) = self.on_select {
            headless = headless.on_select_handler(cb);
        }

        for tab in self.tabs {
            let mut item = HeadlessTabItem::new(tab.id, tab.label)
                .disabled(self.is_disabled || tab.is_disabled);
            if let Some(panel) = tab.panel {
                item = item.panel(panel);
            }
            headless = headless.tab(item);
        }

        let theme_clone = theme.clone();
        let kit_clone = k.clone();
        let tab_base_key = base_key;
        headless = headless.render_tab(move |state: TabState<'_>| {
            let ink = if state.selected {
                match variant {
                    TabsVariant::Primary => theme_clone.colors.segment.foreground,
                    TabsVariant::Secondary => theme_clone.colors.foreground,
                }
            } else {
                theme_clone.colors.muted
            };
            let label_style = TextStyle {
                weight: if state.selected { 500.0 } else { 400.0 },
                ..font
            };

            let mut tab_el = row()
                .key(format!("{tab_base_key}-tab-{}", state.id))
                .h(tab_h)
                .px(tab_px)
                .gap(6.0)
                .center_y()
                .justify_center();

            if full_width && horizontal {
                tab_el = tab_el.grow(1.0).min_w(0.0);
            }

            match variant {
                TabsVariant::Primary => {
                    tab_el = tab_el.radius(pill_radius);
                    if state.selected && !has_sliding_indicator {
                        tab_el = tab_el.fill(theme_clone.colors.segment.background);
                        tab_el = kit_clone.elevate(tab_el, &theme_clone.layout.field_shadow);
                    } else if !state.selected && !state.disabled {
                        let hover = rune::theme::for_blend(
                            theme_clone.colors.foreground.alpha(0.05),
                            theme_clone.colors.default.color,
                        );
                        tab_el = kit_clone.apply_hover_motion(tab_el.hover(hover));
                    }
                    tab_el = apply_focus_ring(&kit_clone, tab_el, pill_radius, false);
                }
                TabsVariant::Secondary => {
                    if state.selected && !has_sliding_indicator {
                        let sides = if horizontal {
                            [0.0, 0.0, 2.0, 0.0]
                        } else {
                            [0.0, 2.0, 0.0, 0.0]
                        };
                        tab_el = tab_el.border_sides(sides, theme_clone.colors.accent.color);
                    } else if !state.selected && !state.disabled {
                        tab_el = kit_clone
                            .apply_hover_motion(tab_el.hover(theme_clone.colors.default.color));
                    }
                    tab_el =
                        apply_focus_ring(&kit_clone, tab_el, theme_clone.layout.radius_sm(), false);
                }
            }

            if !state.disabled {
                tab_el = tab_el.cursor(Cursor::Pointer);
            }
            if let Some(icon_name) = icons.get(state.index).copied().flatten() {
                tab_el = tab_el.child(
                    icon(icon_name.to_rune_icon(), icon_px)
                        .color(ink)
                        .a11y_hidden(),
                );
            }
            tab_el = tab_el.child(
                text(state.label.to_owned())
                    .font(label_style)
                    .color(ink)
                    .a11y_hidden(),
            );
            disabled_opacity(&kit_clone, tab_el, state.disabled)
        });

        headless.build_parts()
    }

    /// Builds the combined `tablist` and active `tabpanel` container.
    pub fn build(self, k: &Kit) -> El {
        let key = self.key.clone();
        let horizontal = self.orientation.is_horizontal();
        let stretch_list =
            self.full_width || (horizontal && self.variant == TabsVariant::Secondary);
        let (list, panel) = self.build_parts(k);
        let mut root = if horizontal {
            if stretch_list {
                col().gap(16.0).items_stretch()
            } else {
                col().gap(16.0).items_start()
            }
        } else {
            row().gap(16.0).items_start()
        }
        .key(key)
        .child(list);

        if let Some(mut panel) = panel {
            if horizontal && !stretch_list {
                panel = panel.w_full();
            }
            root = root.child(panel);
        }
        root
    }
}

fn read_layout_rect(key: &str) -> Option<[f32; 4]> {
    rune::memo::layout_with(key, |r| r.map(f32::to_bits)).map(|bits| bits.map(f32::from_bits))
}
