//! HeroUI v3 [`CommandPalette`], [`CommandGroup`], and [`CommandItem`] search dialog.

use crate::core::{Backdrop, Filter, FilterQuery, Sensitivity};
use crate::theme::IconName;
use rune::{
    EditLens, El, ScrollSpec, TextEdit, TextStyle, Tx, TxHandler, col, el, icon, row, spacer, text,
    text_input,
};
use rune_kit::Kit;
use rune_kit::headless::Dialog as HeadlessDialog;

use crate::components::common::{apply_focus_ring, disabled_opacity, hero_tokens, nonblank};

use super::{
    ActionFn, apply_overlay_surface, backdrop_scrim, make_action_fn, make_action_fn_tx,
    separator_line, shortcut_chip,
};

/// One executable command inside a [`CommandGroup`] or [`CommandPalette`].
#[derive(Clone, Debug)]
pub struct CommandItem {
    id: String,
    label: String,
    description: Option<String>,
    icon: Option<IconName>,
    shortcut: Option<String>,
    keywords: Vec<String>,
    disabled: bool,
}

impl CommandItem {
    /// Creates an enabled command item with stable `id` and display `label`.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            icon: None,
            shortcut: None,
            keywords: Vec::new(),
            disabled: false,
        }
    }

    /// Sets secondary helper text under the command label.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = nonblank(description);
        self
    }

    /// Sets a leading Lucide icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets a trailing keyboard shortcut badge (for example `"⌘P"`).
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = nonblank(shortcut);
        self
    }

    /// Adds extra search keywords matched by [`CommandPalette`].
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords.extend(keywords.into_iter().map(Into::into));
        self
    }

    /// Disables execution for this command.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns the command's stable identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns the command's visible label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns whether this command matches `query` (or its `group_title`) under `filter`.
    pub fn matches(&self, filter: &Filter, group_title: &str, query: &str) -> bool {
        let query = filter.query(query);
        query.matches(group_title) || self.matches_query(&query)
    }

    fn matches_query(&self, query: &FilterQuery) -> bool {
        query.matches(&self.label)
            || self
                .description
                .as_deref()
                .is_some_and(|desc| query.matches(desc))
            || self.keywords.iter().any(|kw| query.matches(kw))
    }
}

/// A named section of [`CommandItem`] entries inside a [`CommandPalette`].
#[derive(Clone, Debug)]
pub struct CommandGroup {
    title: String,
    items: Vec<CommandItem>,
}

impl CommandGroup {
    /// Creates a group titled `title` containing `items`.
    pub fn new(title: impl Into<String>, items: impl IntoIterator<Item = CommandItem>) -> Self {
        Self {
            title: title.into(),
            items: items.into_iter().collect(),
        }
    }

    /// Appends one command item to this group.
    pub fn item(mut self, item: CommandItem) -> Self {
        self.items.push(item);
        self
    }
}

/// Modal search-and-execute command palette backed by `&rune::TextEdit` and
/// `crate::core::Filter`.
///
/// Pushes its backdrop scrim and search dialog into `layer` when open and
/// returns an empty placeholder element.
pub struct CommandPalette<'a> {
    key: String,
    query: &'a TextEdit,
    open: bool,
    placeholder: String,
    empty_message: String,
    groups: Vec<CommandGroup>,
    loose_items: Vec<CommandItem>,
    backdrop: Backdrop,
    width: f32,
    max_height: f32,
    sensitivity: Sensitivity,
    on_edit: Option<EditLens>,
    on_change: Option<TxHandler>,
    on_select: Option<ActionFn>,
    on_close: Option<TxHandler>,
}

impl<'a> CommandPalette<'a> {
    /// Creates a closed command palette keyed `key` reading its query from `query`.
    pub fn new(key: impl Into<String>, query: &'a TextEdit) -> Self {
        Self {
            key: key.into(),
            query,
            open: false,
            placeholder: "Type a command or search…".to_owned(),
            empty_message: "No commands found".to_owned(),
            groups: Vec::new(),
            loose_items: Vec::new(),
            backdrop: Backdrop::Opaque,
            width: 560.0,
            max_height: 440.0,
            sensitivity: Sensitivity::Base,
            on_edit: None,
            on_change: None,
            on_select: None,
            on_close: None,
        }
    }

    /// Controls whether the palette dialog is mounted into `layer`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets placeholder text inside the search field.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the empty-state message shown when no commands match the query.
    pub fn empty_message(mut self, message: impl Into<String>) -> Self {
        self.empty_message = message.into();
        self
    }

    /// Appends a named [`CommandGroup`].
    pub fn group(mut self, group: CommandGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Appends multiple [`CommandGroup`] entries.
    pub fn groups(mut self, groups: impl IntoIterator<Item = CommandGroup>) -> Self {
        self.groups.extend(groups);
        self
    }

    /// Appends an ungrouped [`CommandItem`].
    pub fn item(mut self, item: CommandItem) -> Self {
        self.loose_items.push(item);
        self
    }

    /// Sets the modal [`Backdrop`] style (`Opaque`, `Blur`, or `Transparent`).
    pub fn backdrop(mut self, backdrop: Backdrop) -> Self {
        self.backdrop = backdrop;
        self
    }

    /// Sets the maximum dialog width in points (default `560.0`).
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = width;
        }
        self
    }

    /// Sets the maximum scrollable results height in points (default `380.0`).
    pub fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 {
            self.max_height = height;
        }
        self
    }

    /// Sets ECMA-402 matching [`Sensitivity`] (default [`Sensitivity::Base`]).
    pub fn sensitivity(mut self, sensitivity: Sensitivity) -> Self {
        self.sensitivity = sensitivity;
        self
    }

    /// Binds search input edits to the app's [`TextEdit`] field.
    pub fn on_edit<S: 'static>(
        mut self,
        lens: impl for<'s> Fn(&'s mut S) -> &'s mut TextEdit + 'static,
    ) -> Self {
        self.on_edit = Some(EditLens::new(lens));
        self
    }

    /// Called after each query text change.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_change = Some(TxHandler::new(f));
        self
    }

    /// Called with `(state, command_id)` when an enabled command is selected.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_select = Some(make_action_fn(f));
        self
    }

    /// Called with `(state, command_id, tx)` when an enabled command is selected.
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(make_action_fn_tx(f));
        self
    }

    /// Called when the palette dismisses via backdrop click, `Escape`, or selection.
    pub fn on_close<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)))
    }

    /// Called with [`Tx`] when the palette dismisses.
    pub fn on_close_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close_handler(TxHandler::new(f))
    }

    /// Installs a pre-erased close [`TxHandler`].
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    /// Mounts the command palette dialog into `layer` when open and returns an empty placeholder.
    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        if !self.open {
            return el();
        }

        let theme = hero_tokens(k).theme.clone();
        let radius = theme.layout.capped(theme.layout.radius_2xl());
        let row_radius = theme.layout.capped(theme.layout.radius_lg());
        let query = Filter::new(self.sensitivity).query(&self.query.text);

        let mut input = text_input(self.query, TextStyle::new(15.0, 400.0).lh(22.0))
            .key(format!("{}-input", self.key))
            .single_line()
            .autofocus()
            .label("Search commands")
            .color(theme.colors.overlay.foreground)
            .placeholder(self.placeholder, theme.colors.field.placeholder)
            .caret(theme.colors.overlay.foreground, k.selection())
            .grow(1.0)
            .shrink()
            .min_w(0.0);
        if let Some(lens) = self.on_edit {
            input = input.on_edit_handler(lens);
        }
        if let Some(change) = self.on_change {
            input = input.on_input_change_handler(change);
        }
        if let Some(ref close) = self.on_close {
            input = input.on_escape_handler(close.clone());
        }

        let mut esc_chip = row()
            .key(format!("{}-esc", self.key))
            .role("button")
            .label("Close command palette")
            .h(22.0)
            .px(7.0)
            .center()
            .radius(theme.layout.capped(theme.layout.radius_md()))
            .fill(theme.colors.default.color)
            .cursor(theme.layout.cursor_interactive)
            .focusable(true)
            .child(
                text("Esc")
                    .font(k.ty.small_medium)
                    .color(theme.colors.muted),
            );
        esc_chip = k.interactive(esc_chip);
        if let Some(ref close) = self.on_close {
            esc_chip = esc_chip.on_press(close.clone());
        }

        let header = row()
            .key("header")
            .w_full()
            .px(16.0)
            .py(12.0)
            .gap(10.0)
            .items_center()
            .child(
                icon(IconName::Search.to_rune_icon(), 18.0)
                    .color(theme.colors.muted)
                    .a11y_hidden(),
            )
            .child(input)
            .child(esc_chip);

        let mut groups = self.groups;
        if !self.loose_items.is_empty() {
            groups.insert(0, CommandGroup::new("", self.loose_items));
        }

        let mut results = col()
            .key("results")
            .w_full()
            .padding(8.0)
            .gap(2.0)
            .items_stretch();
        let mut total_matches = 0usize;
        let mut first_active_marked = false;

        for (group_idx, group) in groups.iter().enumerate() {
            let title_matches = query.matches(&group.title);
            let matching: Vec<&CommandItem> = group
                .items
                .iter()
                .filter(|item| title_matches || item.matches_query(&query))
                .collect();
            if matching.is_empty() {
                continue;
            }
            if total_matches > 0 {
                results = results.child(col().w_full().py(4.0).child(separator_line(&theme)));
            }
            if !group.title.trim().is_empty() {
                results = results.child(
                    row()
                        .key(format!("{}-group-{group_idx}", self.key))
                        .w_full()
                        .px(10.0)
                        .pt(6.0)
                        .pb(4.0)
                        .child(
                            text(group.title.clone())
                                .font(k.ty.small_medium)
                                .color(theme.colors.muted),
                        ),
                );
            }
            for item in matching {
                total_matches += 1;
                let is_active = !item.disabled && !first_active_marked;
                if is_active {
                    first_active_marked = true;
                }
                let mut label_col = col().shrink().min_w(0.0).gap(1.0).child(
                    text(item.label.clone())
                        .font(k.ty.ui)
                        .color(theme.colors.overlay.foreground)
                        .truncate()
                        .a11y_hidden(),
                );
                if let Some(ref desc) = item.description {
                    label_col = label_col.child(
                        text(desc.clone())
                            .font(k.ty.small)
                            .color(theme.colors.muted)
                            .truncate()
                            .a11y_hidden(),
                    );
                }
                let mut item_row = row()
                    .key(format!("{}-item-{}", self.key, item.id))
                    .role("option")
                    .label(item.label.clone())
                    .a11y_selected(is_active)
                    .w_full()
                    .min_h(38.0)
                    .px(10.0)
                    .py(6.0)
                    .gap(10.0)
                    .items_center()
                    .radius(row_radius);
                if is_active {
                    item_row = item_row.fill(theme.colors.default.color);
                }
                if let Some(ic) = item.icon {
                    item_row = item_row.child(
                        icon(ic.to_rune_icon(), 16.0)
                            .color(if is_active {
                                theme.colors.overlay.foreground
                            } else {
                                theme.colors.muted
                            })
                            .a11y_hidden(),
                    );
                }
                item_row = item_row.child(label_col).child(spacer().a11y_hidden());
                if let Some(ref shortcut) = item.shortcut {
                    item_row = item_row.child(shortcut_chip(k, &theme, shortcut));
                }
                if item.disabled {
                    item_row = disabled_opacity(k, item_row.disabled(true), true);
                } else {
                    item_row = item_row
                        .focusable(true)
                        .press_on_return()
                        .cursor(theme.layout.cursor_interactive);
                    item_row = k.interactive(item_row);
                    item_row = apply_focus_ring(k, item_row, row_radius, false);
                    let id = item.id.clone();
                    let on_select = self.on_select.clone();
                    let on_close = self.on_close.clone();
                    item_row = item_row.on_press(TxHandler::from_erased(move |mut state, tx| {
                        if let Some(ref cb) = on_select {
                            cb(state.reborrow(), &id, tx);
                        }
                        if let Some(ref close) = on_close {
                            close.call(state, tx);
                        }
                    }));
                }
                results = results.child(item_row);
            }
        }

        if total_matches == 0 {
            results = results.child(
                col()
                    .key(format!("{}-empty", self.key))
                    .w_full()
                    .py(28.0)
                    .gap(8.0)
                    .center()
                    .child(
                        icon(IconName::Search.to_rune_icon(), 20.0)
                            .color(theme.colors.muted)
                            .a11y_hidden(),
                    )
                    .child(
                        text(self.empty_message)
                            .font(k.ty.ui)
                            .color(theme.colors.muted),
                    ),
            );
        }

        let scroll_area = results
            .role("listbox")
            .label("Commands")
            .max_h(self.max_height)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .scroll_edge_fade(16.0);

        let panel = col()
            .w_full()
            .max_w(self.width)
            .shrink()
            .min_h(0.0)
            .child(HeadlessDialog::focus_shield())
            .child(header)
            .child(separator_line(&theme))
            .child(scroll_area);

        let styled = apply_overlay_surface(k, panel, radius).token_motion(k.motion.overlay);
        let scrim = backdrop_scrim(&theme, self.backdrop).token_motion(k.motion.overlay);

        let mut dialog = HeadlessDialog::new(self.key)
            .open(true)
            .modal(true)
            .role("dialog")
            .label("Command palette")
            .click_outside(true)
            .scrim(scrim)
            .layer_box(
                col()
                    .px(16.0)
                    .pt(72.0)
                    .pb(24.0)
                    .items_center()
                    .justify_start(),
            )
            .content(styled);
        if let Some(on_close) = self.on_close {
            dialog = dialog.on_close_handler(on_close);
        }
        dialog.build(layer);
        el()
    }
}
