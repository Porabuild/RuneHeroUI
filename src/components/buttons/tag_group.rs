//! HeroUI v3 `TagGroup` and `TagItem` for selectable and removable chip collections.

use std::rc::Rc;

use crate::core::{Color, SelectionMode, Size};
use crate::theme::{IconName, role_color};
use rune::{Cursor, El, StateAccess, TextStyle, Tx, TxHandler, icon, row, text};
use rune_kit::Kit;

use crate::components::common::{
    apply_focus_ring, disabled_opacity, hero_tokens, nonblank, scoped_key, soft_bg_for_role,
    soft_fg_for_role,
};

type IdHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Single tag entry inside a [`TagGroup`].
pub struct TagItem {
    id: String,
    label: String,
    color: Option<Color>,
    leading_icon: Option<IconName>,
    is_disabled: bool,
}

impl TagItem {
    /// Creates a tag item with stable `id` and visible `label`.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            color: None,
            leading_icon: None,
            is_disabled: false,
        }
    }

    /// Overrides the semantic [`Color`] role for this tag.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Places a leading Lucide [`IconName`] inside the tag.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Disables selection and removal for this tag.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }
}

/// Wrapping collection of selectable and/or removable tag pills.
///
/// Select triggers and remove buttons render as siblings inside each tag pill so
/// interactive controls never nest. Keys follow `"{key}/tag-{id}"`,
/// `"{key}/tag-{id}/select"`, and `"{key}/tag-{id}/remove"`.
pub struct TagGroup {
    key: String,
    label: Option<String>,
    selection_mode: SelectionMode,
    color: Color,
    size: Size,
    is_disabled: bool,
    empty_text: Option<String>,
    selected: Vec<String>,
    tags: Vec<TagItem>,
    on_select: Option<IdHandler>,
    on_remove: Option<IdHandler>,
}

impl TagGroup {
    /// Creates a non-selectable neutral medium tag group keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: None,
            selection_mode: SelectionMode::None,
            color: Color::Default,
            size: Size::Md,
            is_disabled: false,
            empty_text: None,
            selected: Vec::new(),
            tags: Vec::new(),
            on_select: None,
            on_remove: None,
        }
    }

    /// Sets the accessible label (`aria-label`) on the tag group container.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = nonblank(label);
        self
    }

    /// Sets whether tags allow no selection, single selection, or multiple selection.
    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets the default semantic [`Color`] role for tags in this group.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the tag pill [`Size`].
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Disables selection and removal on every tag in the group.
    pub fn is_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Displays fallback muted text when the group contains no tags.
    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = nonblank(text);
        self
    }

    /// Marks every tag whose id appears in `keys` as selected.
    pub fn selected<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.selected = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Appends a [`TagItem`].
    pub fn tag(mut self, tag: TagItem) -> Self {
        self.tags.push(tag);
        self
    }

    /// Appends an iterator of [`TagItem`]s.
    pub fn tags(mut self, tags: impl IntoIterator<Item = TagItem>) -> Self {
        self.tags.extend(tags);
        self
    }

    /// Attaches a callback receiving the clicked tag's `id` when `selection_mode != None`.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, id, _tx| f(s.downcast::<S>(), id)));
        self
    }

    /// Attaches a selection callback receiving `&mut S`, the tag's `id`, and `&mut Tx`.
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// Adds a trailing remove button (`IconName::X`) invoking `f` with the removed tag's `id`.
    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_remove = Some(Rc::new(move |s, id, _tx| f(s.downcast::<S>(), id)));
        self
    }

    /// Adds a trailing remove button receiving `&mut S`, the removed tag's `id`, and `&mut Tx`.
    pub fn on_remove_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_remove = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// Builds the tag group element using HeroUI v3 tokens from `k`.
    pub fn build(self, k: &Kit) -> El {
        let tokens = hero_tokens(k);
        let theme = &tokens.theme;
        let selectable = self.selection_mode != SelectionMode::None;
        let removable = self.on_remove.is_some();

        let (pad_x, pad_y, font_size, lh, icon_px, remove_box) = match self.size {
            Size::Sm => (8.0, 2.0, 12.0, 16.0, 12.0, 16.0),
            Size::Md => (8.0, 4.0, 12.0, 16.0, 13.0, 16.0),
            Size::Lg => (10.0, 6.0, 14.0, 20.0, 14.0, 18.0),
        };
        let font = TextStyle::new(font_size, 500.0).lh(lh);
        let radius = 999.0;

        let mut root = row()
            .key(self.key.clone())
            .role("group")
            .flex_wrap()
            .gap(6.0);
        if let Some(label) = self.label {
            root = root.label(label);
        }

        if self.tags.is_empty() {
            if let Some(empty) = self.empty_text {
                root = root.child(
                    text(empty)
                        .font(TextStyle::new(font_size, 400.0).lh(lh))
                        .color(theme.colors.muted),
                );
            }
            return root;
        }

        for tag in self.tags {
            let role = tag.color.unwrap_or(self.color);
            let is_selected = selectable && self.selected.iter().any(|s| s == &tag.id);
            let disabled = self.is_disabled || tag.is_disabled;
            let pill_key = scoped_key(&self.key, &format!("tag-{}", tag.id));

            let (bg, fg) = if is_selected {
                let target_role = if role == Color::Default {
                    Color::Accent
                } else {
                    role
                };
                let colors = role_color(theme, target_role);
                (colors.color, colors.foreground)
            } else if role == Color::Default {
                (theme.colors.default.color, theme.colors.default.foreground)
            } else {
                (soft_bg_for_role(theme, role), soft_fg_for_role(theme, role))
            };

            let mut label_row = row().center_y().gap(4.0);
            if let Some(name) = tag.leading_icon {
                label_row =
                    label_row.child(icon(name.to_rune_icon(), icon_px).color(fg).a11y_hidden());
            }
            label_row = label_row.child(text(tag.label.clone()).font(font).color(fg));

            let mut pill = row()
                .key(pill_key.clone())
                .pl(pad_x)
                .pr(if removable {
                    (pad_x * 0.5).max(4.0)
                } else {
                    pad_x
                })
                .py(pad_y)
                .center_y()
                .gap(4.0)
                .radius(radius)
                .fill(bg);

            if selectable {
                let select_key = scoped_key(&pill_key, "select");
                let mut trigger = row()
                    .key(select_key)
                    .role("button")
                    .label(tag.label.clone())
                    .checked(is_selected)
                    .center_y()
                    .min_h(lh)
                    .radius(radius)
                    .focusable(!disabled)
                    .disabled(disabled)
                    .child(label_row.a11y_hidden());
                trigger = apply_focus_ring(k, trigger, radius, false);
                if !disabled {
                    trigger = trigger.cursor(Cursor::Pointer).press_on_return();
                    if let Some(cb) = &self.on_select {
                        let cb = Rc::clone(cb);
                        let id = tag.id.clone();
                        trigger = trigger.on_press(TxHandler::from_erased(move |s, tx| {
                            cb(s, &id, tx);
                        }));
                    }
                }
                pill = pill.child(trigger);
            } else {
                pill = pill.child(label_row);
            }

            if let Some(cb) = &self.on_remove {
                let remove_key = scoped_key(&pill_key, "remove");
                let mut remove_btn = row()
                    .key(remove_key)
                    .role("button")
                    .label(format!("Remove {}", tag.label))
                    .size(remove_box, remove_box)
                    .center()
                    .radius(999.0)
                    .focusable(!disabled)
                    .disabled(disabled)
                    .child(
                        icon(IconName::X.to_rune_icon(), (icon_px - 1.0).max(10.0))
                            .color(fg)
                            .opacity(0.75)
                            .a11y_hidden(),
                    );
                remove_btn = apply_focus_ring(k, remove_btn, 999.0, false);
                if !disabled {
                    let hover_bg = rune::theme::for_blend(fg.alpha(0.16), bg);
                    let cb = Rc::clone(cb);
                    let id = tag.id;
                    remove_btn = remove_btn
                        .cursor(Cursor::Pointer)
                        .press_on_return()
                        .hover(hover_bg)
                        .on_press(TxHandler::from_erased(move |s, tx| {
                            cb(s, &id, tx);
                        }));
                }
                pill = pill.child(remove_btn);
            }

            pill = disabled_opacity(k, pill, disabled);
            root = root.child(pill);
        }

        root
    }
}
