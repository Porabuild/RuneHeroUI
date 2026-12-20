//! HeroUI v3 [`Dropdown`], [`DropdownItem`], and [`DropdownSection`] menu overlay.

use crate::core::{Color, Placement, Size, Variant};
use crate::theme::IconName;
use rune::{El, HasPopup, Tx, TxHandler, col, icon, row, spacer, text};
use rune_kit::Kit;
use rune_kit::headless::{
    Dismiss, FloatingPlacement, anchor_trigger, content_key, scrim_key, trigger_key,
};

use crate::components::common::{
    apply_focus_ring, disabled_opacity, hero_tokens, nonblank, soft_bg_for_role, soft_fg_for_role,
};

use super::{
    ActionFn, action_button_el, apply_overlay_surface, make_action_fn, make_action_fn_tx,
    separator_line, shortcut_chip, to_kit_placement,
};

/// A single actionable item inside a [`Dropdown`] or [`DropdownSection`].
#[derive(Clone, Debug)]
pub struct DropdownItem {
    id: String,
    label: String,
    description: Option<String>,
    icon: Option<IconName>,
    shortcut: Option<String>,
    danger: bool,
    disabled: bool,
    selected: bool,
    checked: Option<bool>,
}

impl DropdownItem {
    /// Creates an enabled dropdown item with stable `id` and display `label`.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            icon: None,
            shortcut: None,
            danger: false,
            disabled: false,
            selected: false,
            checked: None,
        }
    }

    /// Sets secondary helper text displayed under the label.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets a leading Lucide icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets a trailing keyboard shortcut hint (for example `"⌘K"`).
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = nonblank(shortcut);
        self
    }

    /// Marks this item as a destructive danger action.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// Disables pointer and keyboard interaction for this item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Applies persistent selected styling to this item row.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Turns this item into a checkbox menu item showing a check mark when `true`.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Returns this item's stable identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns this item's visible label.
    pub fn label(&self) -> &str {
        &self.label
    }
}

/// A logical group of [`DropdownItem`] entries with an optional heading and divider.
#[derive(Clone, Debug)]
pub struct DropdownSection {
    title: Option<String>,
    items: Vec<DropdownItem>,
    show_divider: bool,
}

impl DropdownSection {
    /// Creates a section containing `items` (divided from a preceding section by default).
    pub fn new(items: impl IntoIterator<Item = DropdownItem>) -> Self {
        Self {
            title: None,
            items: items.into_iter().collect(),
            show_divider: true,
        }
    }

    /// Sets a muted heading displayed above the section items.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = nonblank(title);
        self
    }

    /// Appends one item to this section.
    pub fn item(mut self, item: DropdownItem) -> Self {
        self.items.push(item);
        self
    }

    /// Controls whether a hairline divider is rendered before this section.
    pub fn show_divider(mut self, show: bool) -> Self {
        self.show_divider = show;
        self
    }
}

enum DropdownEntry {
    Item(DropdownItem),
    Separator,
    Section(DropdownSection),
}

/// Anchored action menu with a trigger button, sections, Lucide icons, shortcuts,
/// destructive danger styling, and dividers.
///
/// Returns the keyed trigger in place and pushes the scrim and menu surface into
/// `layer` when open.
pub struct Dropdown {
    key: String,
    label: Option<String>,
    trigger: Option<El>,
    entries: Vec<DropdownEntry>,
    open: bool,
    placement: Placement,
    gutter: f32,
    min_width: f32,
    max_width: Option<f32>,
    disabled: bool,
    close_on_action: bool,
    on_toggle: Option<TxHandler>,
    on_close: Option<TxHandler>,
    on_action: Option<ActionFn>,
}

impl Dropdown {
    /// Creates a closed dropdown keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: None,
            trigger: None,
            entries: Vec::new(),
            open: false,
            placement: Placement::BottomStart,
            gutter: 6.0,
            min_width: 196.0,
            max_width: Some(320.0),
            disabled: false,
            close_on_action: true,
            on_toggle: None,
            on_close: None,
            on_action: None,
        }
    }

    /// Sets the default trigger button label and the menu's accessible name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Replaces the default HeroUI trigger button with a custom element.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Appends a single menu item.
    pub fn item(mut self, item: DropdownItem) -> Self {
        self.entries.push(DropdownEntry::Item(item));
        self
    }

    /// Inserts a horizontal divider line between entries.
    pub fn separator(mut self) -> Self {
        self.entries.push(DropdownEntry::Separator);
        self
    }

    /// Appends a grouped section of menu items.
    pub fn section(mut self, section: DropdownSection) -> Self {
        self.entries.push(DropdownEntry::Section(section));
        self
    }

    /// Appends multiple grouped sections.
    pub fn sections(mut self, sections: impl IntoIterator<Item = DropdownSection>) -> Self {
        for section in sections {
            self.entries.push(DropdownEntry::Section(section));
        }
        self
    }

    /// Controls whether the floating menu is mounted into `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the preferred menu placement relative to the trigger.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the gap between trigger and menu in points (default `6.0`).
    pub fn gutter(mut self, gutter: f32) -> Self {
        self.gutter = gutter;
        self
    }

    /// Sets the minimum menu width in points (default `196.0`).
    pub fn min_width(mut self, width: f32) -> Self {
        if width.is_finite() && width >= 0.0 {
            self.min_width = width;
        }
        self
    }

    /// Sets the maximum menu width in points.
    pub fn max_width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.max_width = Some(width);
        }
        self
    }

    /// Disables the dropdown trigger and keeps the menu closed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether activating an item also calls [`Self::on_close`] (default `true`).
    pub fn close_on_action(mut self, close: bool) -> Self {
        self.close_on_action = close;
        self
    }

    /// Called when the built-in trigger button is pressed.
    pub fn on_toggle<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the built-in trigger button is pressed.
    pub fn on_toggle_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_toggle_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased toggle [`TxHandler`].
    pub fn on_toggle_handler(mut self, handler: TxHandler) -> Self {
        self.on_toggle = Some(handler);
        self
    }

    /// Called when the menu dismisses via outside click, `Escape`, or item activation.
    pub fn on_close<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the menu dismisses.
    pub fn on_close_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased close [`TxHandler`].
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    /// Called when an enabled item is activated with `(state, item_id)`.
    pub fn on_action<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_action = Some(make_action_fn(f));
        self
    }

    /// Called with [`Tx`] when an enabled item is activated.
    pub fn on_action_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_action = Some(make_action_fn_tx(f));
        self
    }

    /// Mounts the menu overlay into `layer` when open and returns the keyed trigger element.
    pub fn build(mut self, k: &Kit, layer: &mut Vec<El>) -> El {
        let theme = hero_tokens(k).theme.clone();
        let trig_key = trigger_key(&self.key);
        let menu_key = content_key(&self.key);
        let is_open = self.open && !self.disabled;

        let mut trigger_inner = match self.trigger.take() {
            Some(custom) => {
                if !self.disabled
                    && let Some(toggle) = self.on_toggle.take()
                {
                    custom.chain_on_press(toggle)
                } else {
                    custom
                }
            }
            None => {
                let text_label = self.label.as_deref().unwrap_or("Actions");
                let toggle = (!self.disabled).then(|| self.on_toggle.take()).flatten();
                action_button_el(
                    k,
                    text_label,
                    Variant::Secondary,
                    Size::Md,
                    self.disabled,
                    toggle,
                )
                .key(format!("{}-button", self.key))
            }
        };
        trigger_inner = trigger_inner.expanded(is_open).has_popup(HasPopup::Menu);
        if is_open {
            trigger_inner = trigger_inner.controls(menu_key.clone());
        }
        let trigger_el = anchor_trigger(trig_key.clone(), Some(trigger_inner));

        if !is_open {
            return trigger_el;
        }

        let row_radius = theme.layout.capped(theme.layout.radius_lg());
        let menu_radius = theme.layout.capped(theme.layout.radius_xl());
        let mut list = col().w_full().padding(6.0).gap(2.0).items_stretch();
        let mut rendered_any = false;

        for entry in self.entries {
            match entry {
                DropdownEntry::Separator => {
                    if rendered_any {
                        list = list.child(col().w_full().py(4.0).child(separator_line(&theme)));
                    }
                }
                DropdownEntry::Item(item) => {
                    list = list.child(render_item(
                        k,
                        &theme,
                        &self.key,
                        &item,
                        row_radius,
                        self.on_action.clone(),
                        self.close_on_action
                            .then(|| self.on_close.clone())
                            .flatten(),
                    ));
                    rendered_any = true;
                }
                DropdownEntry::Section(section) => {
                    if rendered_any && section.show_divider {
                        list = list.child(col().w_full().py(4.0).child(separator_line(&theme)));
                    }
                    if let Some(title) = section.title {
                        list = list.child(
                            row().w_full().px(10.0).pt(6.0).pb(4.0).child(
                                text(title)
                                    .font(k.ty.small_medium)
                                    .color(theme.colors.muted),
                            ),
                        );
                    }
                    for item in section.items {
                        list = list.child(render_item(
                            k,
                            &theme,
                            &self.key,
                            &item,
                            row_radius,
                            self.on_action.clone(),
                            self.close_on_action
                                .then(|| self.on_close.clone())
                                .flatten(),
                        ));
                        rendered_any = true;
                    }
                }
            }
        }

        let mut container = list.min_w(self.min_width);
        if let Some(max_w) = self.max_width {
            container = container.max_w(max_w);
        }

        let mut surface = apply_overlay_surface(k, container, menu_radius)
            .key(menu_key)
            .role("menu")
            .focus_return(trig_key.clone())
            .token_motion(k.motion.overlay);
        if let Some(label) = self.label {
            surface = surface.label(label);
        }

        if let Some(on_close) = self.on_close {
            surface = Dismiss::modal_handler(scrim_key(&self.key), on_close)
                .mount_anchored(surface, &trig_key, layer);
        }

        let placed = FloatingPlacement::new(to_kit_placement(self.placement))
            .gap(self.gutter)
            .apply(surface, &trig_key);
        layer.push(placed);
        trigger_el
    }
}

fn render_item(
    k: &Kit,
    theme: &crate::theme::Theme,
    menu_key: &str,
    item: &DropdownItem,
    radius: f32,
    on_action: Option<ActionFn>,
    on_close: Option<TxHandler>,
) -> El {
    let fg = if item.danger {
        soft_fg_for_role(theme, Color::Danger)
    } else {
        theme.colors.overlay.foreground
    };
    let icon_fg = if item.danger { fg } else { theme.colors.muted };
    let hover_bg = if item.danger {
        soft_bg_for_role(theme, Color::Danger)
    } else {
        k.c.hover
    };
    let pressed_bg = if item.danger {
        rune::theme::for_blend(
            theme.colors.danger.soft_hover(),
            theme.colors.overlay.background,
        )
    } else {
        k.c.pressed
    };

    let mut label_col = col().shrink().min_w(0.0).gap(1.0).child(
        text(item.label.clone())
            .font(k.ty.ui)
            .color(fg)
            .truncate()
            .a11y_hidden(),
    );
    if let Some(ref desc) = item.description {
        label_col = label_col.child(
            text(desc.clone())
                .font(k.ty.small)
                .color(theme.colors.muted)
                .wrap()
                .shrink()
                .a11y_hidden(),
        );
    }

    let mut row_el = row()
        .key(format!("{menu_key}-item-{}", item.id))
        .role(if item.checked.is_some() {
            "menuitemcheckbox"
        } else {
            "menuitem"
        })
        .label(item.label.clone())
        .w_full()
        .min_h(34.0)
        .px(10.0)
        .py(6.0)
        .gap(8.0)
        .items_center()
        .radius(radius);

    if let Some(checked) = item.checked {
        row_el = row_el.checked(checked);
    }
    if item.selected && !item.danger {
        row_el = row_el.fill(soft_bg_for_role(theme, Color::Default));
    }
    if let Some(ic) = item.icon {
        row_el = row_el.child(icon(ic.to_rune_icon(), 16.0).color(icon_fg).a11y_hidden());
    }
    row_el = row_el.child(label_col).child(spacer().a11y_hidden());
    if let Some(ref shortcut) = item.shortcut {
        row_el = row_el.child(shortcut_chip(k, theme, shortcut));
    }
    if let Some(checked) = item.checked {
        row_el = row_el.child(
            icon(IconName::Check.to_rune_icon(), 15.0)
                .color(fg)
                .opacity(if checked { 1.0 } else { 0.0 })
                .a11y_hidden(),
        );
    }

    if item.disabled {
        row_el = disabled_opacity(k, row_el.disabled(true), true);
    } else {
        row_el = row_el
            .focusable(true)
            .press_on_return()
            .cursor(theme.layout.cursor_interactive);
        row_el = k.interactive_with(row_el, hover_bg, pressed_bg);
        row_el = apply_focus_ring(k, row_el, radius, false);
        let id = item.id.clone();
        row_el = row_el.on_press(TxHandler::from_erased(move |mut state, tx| {
            if let Some(ref cb) = on_action {
                cb(state.reborrow(), &id, tx);
            }
            if let Some(ref close) = on_close {
                close.call(state, tx);
            }
        }));
    }
    row_el
}
