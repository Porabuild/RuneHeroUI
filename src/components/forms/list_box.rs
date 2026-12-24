//! HeroUI v3 `ListBox`, `ListBoxItem`, and `ListBoxSection` supporting single
//! and multiple selection via `crate::core::SelectionMode`, keyboard
//! navigation, sections, icons, descriptions, shortcuts, and `aria-selected`.

use std::rc::Rc;

use crate::core::{
    Color, SelectionBehavior, SelectionMode, SharedString, next_selection_with_behavior,
};
use crate::theme::IconName;
use rune::{
    El, Key, KeyEvent, KeyHandler, Orientation, StateAccess, Tx, TxHandler, col, el, icon, row,
    spacer, text,
};
use rune_kit::Kit;

use crate::components::common::{
    SelectedKeys, hero_tokens, nonblank, scoped_key, soft_bg_for_role, soft_fg_for_role,
};
use crate::components::forms::danger_ink;

type SelectionCb = Rc<dyn Fn(StateAccess<'_>, Vec<SharedString>, &mut Tx)>;
type KeyCb = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

struct RowCtx<'a> {
    selection_mode: SelectionMode,
    selection_behavior: SelectionBehavior,
    disallow_empty: bool,
    selected_keys: &'a Rc<[SharedString]>,
    on_select: &'a Option<KeyCb>,
    on_selection_change: &'a Option<SelectionCb>,
}

/// One selectable option inside a [`ListBox`] or [`ListBoxSection`].
pub struct ListBoxItem {
    id: SharedString,
    label: String,
    description: Option<String>,
    shortcut: Option<String>,
    icon: Option<IconName>,
    color: Color,
    is_disabled: bool,
}

impl ListBoxItem {
    /// Creates an option with stable identifier `id` and visible `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            shortcut: None,
            icon: None,
            color: Color::Default,
            is_disabled: false,
        }
    }

    /// Sets secondary description text displayed beneath the item label.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets a keyboard shortcut hint displayed at the trailing edge.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = nonblank(shortcut);
        self
    }

    /// Sets a leading Lucide icon.
    pub fn icon(mut self, icon_name: IconName) -> Self {
        self.icon = Some(icon_name);
        self
    }

    /// Sets the semantic color role (use [`Color::Danger`] for destructive items).
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Marks the item as destructive (alias for `.color(Color::Danger)`).
    pub fn is_destructive(mut self, destructive: bool) -> Self {
        if destructive {
            self.color = Color::Danger;
        }
        self
    }

    /// Disables this option so it cannot be focused or selected.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }
}

/// A titled group of [`ListBoxItem`] options inside a [`ListBox`].
pub struct ListBoxSection {
    title: Option<String>,
    items: Vec<ListBoxItem>,
    show_divider: bool,
}

impl ListBoxSection {
    /// Creates a section with an optional visible header `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: nonblank(title),
            items: Vec::new(),
            show_divider: false,
        }
    }

    /// Creates an untitled section.
    pub fn untitled() -> Self {
        Self {
            title: None,
            items: Vec::new(),
            show_divider: false,
        }
    }

    /// Appends a [`ListBoxItem`] to this section.
    pub fn item(mut self, item: ListBoxItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`ListBoxItem`]s to this section.
    pub fn items(mut self, items: impl IntoIterator<Item = ListBoxItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Draws a horizontal separator line below this section.
    pub fn show_divider(mut self, show: bool) -> Self {
        self.show_divider = show;
        self
    }
}

enum ListBoxEntry {
    Item(ListBoxItem),
    Section(ListBoxSection),
}

struct NavItem {
    id: SharedString,
    el_key: String,
    disabled: bool,
}

/// A HeroUI v3 listbox built on `rune` and `rune-headless` ARIA primitives.
///
/// Supports [`SelectionMode::None`], [`SelectionMode::Single`], and
/// [`SelectionMode::Multiple`], [`SelectionBehavior`], `disallow_empty_selection`,
/// [`ListBoxSection`] headers, Up/Down/Home/End/Enter/Space keyboard
/// navigation, and explicit `aria-selected` exposure.
pub struct ListBox {
    key: String,
    label: Option<String>,
    selection_mode: SelectionMode,
    selection_behavior: SelectionBehavior,
    disallow_empty_selection: bool,
    selected_keys: Vec<SharedString>,
    active_key: Option<SharedString>,
    entries: Vec<ListBoxEntry>,
    on_select: Option<KeyCb>,
    on_selection_change: Option<SelectionCb>,
}

impl ListBox {
    /// Creates an empty listbox keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: nonblank(key).unwrap_or_else(|| "listbox".to_owned()),
            label: None,
            selection_mode: SelectionMode::Single,
            selection_behavior: SelectionBehavior::Toggle,
            disallow_empty_selection: false,
            selected_keys: Vec::new(),
            active_key: None,
            entries: Vec::new(),
            on_select: None,
            on_selection_change: None,
        }
    }

    /// Sets the accessible name of the listbox (`aria-label`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets how many items may be selected (`None`, `Single`, or `Multiple`).
    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets multi-select activation behavior (`Toggle` or `Replace`).
    pub fn selection_behavior(mut self, behavior: SelectionBehavior) -> Self {
        self.selection_behavior = behavior;
        self
    }

    /// Prevents clearing the last remaining selected item when `true`.
    pub fn disallow_empty_selection(mut self, disallow: bool) -> Self {
        self.disallow_empty_selection = disallow;
        self
    }

    /// Sets the currently selected item identifiers.
    pub fn selected_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.selected_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the active keyboard focus stop by item identifier.
    pub fn active_key(mut self, key: impl Into<SharedString>) -> Self {
        self.active_key = Some(key.into());
        self
    }

    /// Appends a top-level [`ListBoxItem`].
    pub fn item(mut self, item: ListBoxItem) -> Self {
        self.entries.push(ListBoxEntry::Item(item));
        self
    }

    /// Appends multiple top-level [`ListBoxItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = ListBoxItem>) -> Self {
        self.entries
            .extend(items.into_iter().map(ListBoxEntry::Item));
        self
    }

    /// Appends a [`ListBoxSection`].
    pub fn section(mut self, section: ListBoxSection) -> Self {
        self.entries.push(ListBoxEntry::Section(section));
        self
    }

    /// Called with the activated item's identifier on click, Enter, or Space.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, id, _tx| {
            if let Some(s) = s.cast::<S>() {
                f(s, id);
            }
        }));
        self
    }

    /// Called with the updated ordered selection list computed by
    /// [`crate::core::next_selection_with_behavior`].
    pub fn on_selection_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<SharedString>) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(move |s, next, _tx| {
            if let Some(s) = s.cast::<S>() {
                f(s, next);
            }
        }));
        self
    }

    fn build_row(
        item: ListBoxItem,
        el_key: String,
        pos: (usize, usize),
        is_selected: bool,
        is_active: bool,
        ctx: &RowCtx<'_>,
        k: &Kit,
    ) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let is_danger = item.color == Color::Danger;

        let fg = if is_danger {
            danger_ink(theme)
        } else if is_selected && item.color != Color::Default {
            soft_fg_for_role(theme, item.color)
        } else {
            theme.colors.foreground
        };
        let bg = if is_selected {
            let role = if item.color == Color::Default {
                Color::Accent
            } else {
                item.color
            };
            soft_bg_for_role(theme, role)
        } else {
            rune::Color::TRANSPARENT
        };
        let radius = theme.layout.capped(theme.layout.radius_lg());

        let mut row_el = row()
            .key(el_key)
            .w_full()
            .px(10.0)
            .py(8.0)
            .gap(10.0)
            .radius(radius)
            .fill(bg)
            .center_y()
            .focusable(!item.is_disabled);
        if !item.is_disabled {
            row_el = k
                .interactive(row_el.hit())
                .cursor(theme.layout.cursor_interactive);
        } else {
            row_el = k.disabled_dim_alpha(row_el, true, theme.layout.disabled_opacity);
        }

        if let Some(icon_name) = item.icon {
            let icon_color = if is_danger {
                danger_ink(theme)
            } else if is_selected {
                fg
            } else {
                theme.colors.muted
            };
            row_el = row_el.child(
                icon(icon_name.to_rune_icon(), 16.0)
                    .color(icon_color)
                    .a11y_hidden(),
            );
        }

        let mut text_col = col().gap(2.0).grow(1.0).shrink().min_w(0.0).a11y_hidden();
        text_col = text_col.child(text(item.label.clone()).font(k.ty.ui).color(fg));
        if let Some(desc) = &item.description {
            text_col = text_col.child(
                text(desc.clone())
                    .font(k.ty.small)
                    .color(theme.colors.muted)
                    .wrap(),
            );
        }
        row_el = row_el.child(text_col);
        row_el = row_el.child(spacer());

        if let Some(shortcut) = &item.shortcut {
            row_el = row_el.child(
                text(shortcut.clone())
                    .font(k.ty.small)
                    .color(theme.colors.muted)
                    .a11y_hidden(),
            );
        }

        if is_selected && ctx.selection_mode != SelectionMode::None {
            row_el = row_el.child(
                icon(IconName::Check.to_rune_icon(), 16.0)
                    .color(if is_danger {
                        danger_ink(theme)
                    } else {
                        theme.colors.accent.color
                    })
                    .a11y_hidden(),
            );
        }

        let mut option = rune_headless::aria_option(
            row_el,
            Some(&item.label),
            is_selected,
            is_active,
            item.is_disabled,
            Some(pos),
        );
        if let Some(desc) = item.description {
            option = option.description(desc);
        }
        if let Some(shortcut) = item.shortcut {
            option = option.shortcut_hint(shortcut);
        }

        if !item.is_disabled && ctx.selection_mode != SelectionMode::None {
            let item_id = item.id;
            let current = Rc::clone(ctx.selected_keys);
            let mode = ctx.selection_mode;
            let behavior = ctx.selection_behavior;
            let disallow_empty = ctx.disallow_empty;
            let select_cb = ctx.on_select.clone();
            let change_cb = ctx.on_selection_change.clone();
            option = option.on_press(TxHandler::from_erased(move |mut s, tx| {
                if let Some(cb) = &select_cb {
                    cb(s.reborrow(), &item_id, tx);
                }
                if let Some(cb) = &change_cb {
                    let next = next_selection_with_behavior(
                        &current,
                        &item_id,
                        mode,
                        behavior,
                        disallow_empty,
                    );
                    cb(s, next, tx);
                }
            }));
        } else if !item.is_disabled
            && let Some(select_cb) = ctx.on_select.clone()
        {
            let item_id = item.id;
            option = option.on_press(TxHandler::from_erased(move |s, tx| {
                select_cb(s, &item_id, tx);
            }));
        }

        option
    }

    /// Builds the listbox element using HeroUI tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;

        let total_items: usize = self
            .entries
            .iter()
            .map(|entry| match entry {
                ListBoxEntry::Item(_) => 1,
                ListBoxEntry::Section(sec) => sec.items.len(),
            })
            .sum();

        let selected_keys: Rc<[SharedString]> = self.selected_keys.into();
        let selected = SelectedKeys::new(selected_keys.iter().map(|key| &**key));

        let mut nav: Vec<NavItem> = Vec::with_capacity(total_items);
        let mut active_el_key: Option<String> = None;
        let mut first_enabled: Option<String> = None;

        for entry in &self.entries {
            let items: &[ListBoxItem] = match entry {
                ListBoxEntry::Item(it) => std::slice::from_ref(it),
                ListBoxEntry::Section(sec) => &sec.items,
            };
            for it in items {
                let el_key = scoped_key(&self.key, &format!("item-{}", it.id));
                if !it.is_disabled && first_enabled.is_none() {
                    first_enabled = Some(el_key.clone());
                }
                if !it.is_disabled
                    && self
                        .active_key
                        .as_deref()
                        .is_some_and(|active| active == &*it.id)
                {
                    active_el_key = Some(el_key.clone());
                }
                nav.push(NavItem {
                    id: it.id.clone(),
                    el_key,
                    disabled: it.is_disabled,
                });
            }
        }
        if active_el_key.is_none() {
            active_el_key = nav
                .iter()
                .find(|n| !n.disabled && selected.contains(&n.id))
                .map(|n| n.el_key.clone())
                .or(first_enabled);
        }

        let mut root = rune_headless::aria_listbox(
            col().key(self.key.clone()).w_full().gap(2.0).padding(4.0),
            self.label.as_deref(),
            Some(Orientation::Vertical),
            self.selection_mode == SelectionMode::Multiple,
            active_el_key.as_deref(),
        );

        let ctx = RowCtx {
            selection_mode: self.selection_mode,
            selection_behavior: self.selection_behavior,
            disallow_empty: self.disallow_empty_selection,
            selected_keys: &selected_keys,
            on_select: &self.on_select,
            on_selection_change: &self.on_selection_change,
        };

        let mut flat_idx = 0usize;
        for (sec_idx, entry) in self.entries.into_iter().enumerate() {
            match entry {
                ListBoxEntry::Item(item) => {
                    let is_selected = selected.contains(&item.id);
                    let el_key = nav[flat_idx].el_key.clone();
                    let is_active = active_el_key.as_deref() == Some(el_key.as_str());
                    root = root.child(Self::build_row(
                        item,
                        el_key,
                        (flat_idx + 1, total_items),
                        is_selected,
                        is_active,
                        &ctx,
                        k,
                    ));
                    flat_idx += 1;
                }
                ListBoxEntry::Section(sec) => {
                    let mut group = col()
                        .key(scoped_key(&self.key, &format!("section-{sec_idx}")))
                        .w_full()
                        .gap(2.0);
                    if let Some(title) = sec.title {
                        group = group.child(
                            text(title)
                                .key("heading")
                                .px(10.0)
                                .pt(6.0)
                                .pb(2.0)
                                .font(k.ty.small_medium)
                                .color(theme.colors.muted),
                        );
                    }
                    for item in sec.items {
                        let is_selected = selected.contains(&item.id);
                        let el_key = nav[flat_idx].el_key.clone();
                        let is_active = active_el_key.as_deref() == Some(el_key.as_str());
                        group = group.child(Self::build_row(
                            item,
                            el_key,
                            (flat_idx + 1, total_items),
                            is_selected,
                            is_active,
                            &ctx,
                            k,
                        ));
                        flat_idx += 1;
                    }
                    if sec.show_divider {
                        group = group.child(
                            el().key("divider")
                                .w_full()
                                .h(theme.layout.border_width)
                                .fill(theme.colors.separator)
                                .a11y_hidden(),
                        );
                    }
                    root = root.child(group);
                }
            }
        }

        let enabled_nav: Rc<[(SharedString, String)]> = nav
            .into_iter()
            .filter(|n| !n.disabled)
            .map(|n| (n.id, n.el_key))
            .collect();
        if !enabled_nav.is_empty() {
            let current_selected = Rc::clone(&selected_keys);
            let mode = self.selection_mode;
            let behavior = self.selection_behavior;
            let disallow_empty = self.disallow_empty_selection;
            let select_cb = self.on_select;
            let change_cb = self.on_selection_change;
            root = root.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                let len = enabled_nav.len();
                let focused = tx.focused();
                let cur_idx = enabled_nav
                    .iter()
                    .position(|(_, k)| focused == Some(k.as_str()))
                    .unwrap_or(0);
                let move_to = match &ev.key {
                    Key::Down => Some((cur_idx + 1) % len),
                    Key::Up => Some((cur_idx + len - 1) % len),
                    Key::Home => Some(0),
                    Key::End => Some(len - 1),
                    _ => None,
                };
                if let Some(target) = move_to {
                    tx.focus(enabled_nav[target].1.clone(), true);
                    return true;
                }
                if ev.key == Key::Enter || matches!(&ev.key, Key::Text(t) if t == " ") {
                    let id = &enabled_nav[cur_idx].0;
                    if let Some(cb) = &select_cb {
                        cb(s.reborrow(), id, tx);
                    }
                    if mode != SelectionMode::None
                        && let Some(cb) = &change_cb
                    {
                        let next = next_selection_with_behavior(
                            &current_selected,
                            id,
                            mode,
                            behavior,
                            disallow_empty,
                        );
                        cb(s, next, tx);
                    }
                    return true;
                }
                false
            }));
        }

        root
    }
}
